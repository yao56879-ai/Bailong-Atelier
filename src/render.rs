//! The original 512 px drawings, garment fields and pose tables are read in place.
//! All animation, foreground masking and accessory transforms happen here, without Qt.
use crate::model::{Catalog, STYLES};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Cursor, Read, Seek},
    path::{Path, PathBuf},
};
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, LineCap, LinearGradient, Mask, Paint,
    PathBuilder, Pixmap, PixmapPaint, Point, SpreadMode, Stroke, Transform as T,
};
use zip::ZipArchive;

type Archive = ZipArchive<BufReader<File>>;
type Sprites = ZipArchive<Cursor<&'static [u8]>>;
type ColorTable = [[u8; 3]; 113];

fn open(path: &Path) -> Result<Archive> {
    ZipArchive::new(BufReader::new(
        File::open(path).with_context(|| format!("无法打开 {}", path.display()))?,
    ))
    .context("动画数据损坏")
}
fn bytes<R: Read + Seek>(file: &mut ZipArchive<R>, name: &str) -> Result<Vec<u8>> {
    let mut entry = file
        .by_name(name)
        .with_context(|| format!("缺少素材 {name}"))?;
    ensure!(entry.size() <= 8 * 1024 * 1024, "动画分层大小异常");
    let mut content = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut content)?;
    Ok(content)
}
fn sprite_file() -> Result<Sprites> {
    Ok(ZipArchive::new(Cursor::new(
        include_bytes!("../assets/ornaments.zip").as_slice(),
    ))?)
}
pub fn icons() -> Result<HashMap<String, Pixmap>> {
    let mut z = sprite_file()?;
    let mut out = HashMap::new();
    let names: Vec<_> = z
        .file_names()
        .filter(|n| n.starts_with("icons/"))
        .map(str::to_owned)
        .collect();
    for n in names {
        let name = n.trim_start_matches("icons/").trim_end_matches(".png");
        out.insert(name.to_owned(), Pixmap::decode_png(&bytes(&mut z, &n)?)?);
    }
    Ok(out)
}
#[derive(Deserialize)]
struct Pose {
    x: f32,
    y: f32,
    roll: f32,
    yaw: f32,
    pin_x: f32,
    pin_y: f32,
    pin_alpha: f32,
    pin_width: f32,
    collar_x: f32,
    collar_y: f32,
    collar_alpha: f32,
    sash_x: f32,
    sash_y: f32,
    sash_alpha: f32,
    tilt: f32,
    body: f32,
    scale: f32,
    source: usize,
    room: f32,
    sleeve: Option<Vec<[f32; 2]>>,
}
struct Animation {
    frames: Archive,
    fabric: Archive,
    poses: Vec<Pose>,
    bounds: Vec<[u32; 4]>,
}
impl Animation {
    fn new(dir: &Path, motion: &mut Archive, id: &str, count: usize) -> Result<Self> {
        let frames = open(&dir.join("silk").join(format!("{id}.zip")))?;
        let mut fabric = open(&dir.join("atelier").join(format!("{id}.loom")))?;
        let poses: Vec<Pose> = serde_json::from_slice(&bytes(motion, id)?)?;
        let tracks: Vec<([u32; 4], serde::de::IgnoredAny)> =
            serde_json::from_slice(&bytes(&mut fabric, "anchors")?)?;
        ensure!(
            poses.len() == count
                && frames.len() == count
                && tracks.len() == count
                && poses.iter().all(|p| p.source < count),
            "动画和服装定位数据不一致 {id}"
        );
        let bounds = tracks.into_iter().map(|(rect, _)| rect).collect();
        Ok(Self {
            frames,
            fabric,
            poses,
            bounds,
        })
    }
}
struct Pass {
    shadow: bool,
    over: bool,
}
struct Part {
    rect: [f32; 4],
    front: Pixmap,
    shadow: Option<Pixmap>,
}
struct Outfit {
    parts: HashMap<String, Part>,
    colors: ColorTable,
}
fn palette(weave: &[String; 8]) -> Result<ColorTable> {
    let mut table = [[0; 3]; 113];
    fn parse(s: &str) -> Result<[u8; 3]> {
        let v = u32::from_str_radix(s, 16)?.to_be_bytes();
        Ok([v[1], v[2], v[3]])
    }
    for (i, pair) in weave[..7].iter().enumerate() {
        let (a, b) = pair.split_once(' ').context("衣料色卡格式错误")?;
        let (a, b) = (parse(a)?, parse(b)?);
        for k in 0..16 {
            table[i * 16 + k + 1] = std::array::from_fn(|j| {
                ((a[j] as usize * (15 - k) + b[j] as usize * k + 7) / 15) as u8
            });
        }
    }
    table[112] = parse(&weave[7])?;
    Ok(table)
}
impl Outfit {
    fn new(cat: &Catalog, style: &str) -> Result<Self> {
        let mut z = sprite_file()?;
        let mut parts = HashMap::new();
        for (key, &rect) in &cat.rects {
            let Some(name) = key.strip_prefix(&format!("{style}/")) else {
                continue;
            };
            let front = Pixmap::decode_png(&bytes(&mut z, &format!("{key}.png"))?)?;
            let shadow = if name == "badge" {
                None
            } else {
                Some(Pixmap::decode_png(&bytes(
                    &mut z,
                    &format!("{key}.shadow.png"),
                )?)?)
            };
            parts.insert(
                name.to_owned(),
                Part {
                    front,
                    shadow,
                    rect,
                },
            );
        }
        Ok(Self {
            parts,
            colors: palette(&cat.weaves[style])?,
        })
    }
    fn layer(
        &self,
        canvas: &mut Pixmap,
        name: &str,
        pose: T,
        alpha: f32,
        clip: Option<&Mask>,
        pass: Pass,
    ) {
        let Pass { shadow, over } = pass;
        if alpha < 0.06 {
            return;
        }
        let Some(part) = self.parts.get(name) else {
            return;
        };
        let image = if shadow {
            let Some(img) = &part.shadow else { return };
            img
        } else {
            &part.front
        };
        let [x, y, w, h] = part.rect;
        let transform = pose
            .pre_translate(x, y)
            .pre_scale(w / image.width() as f32, h / image.height() as f32);
        let paint = PixmapPaint {
            opacity: alpha.clamp(0., 1.),
            quality: FilterQuality::Bilinear,
            blend_mode: if over {
                BlendMode::SourceOver
            } else {
                BlendMode::SourceAtop
            },
        };
        canvas.draw_pixmap(0, 0, image.as_ref(), &paint, transform, clip);
    }
    fn pair(&self, canvas: &mut Pixmap, name: &str, pose: T, alpha: f32, clip: Option<&Mask>) {
        for shade in [true, false] {
            self.layer(
                canvas,
                name,
                pose,
                alpha,
                clip,
                Pass {
                    shadow: shade,
                    over: name == "sash",
                },
            );
        }
    }
    fn headdress(&self, frame: &mut Pixmap, head: &Pose, style: &str, base: T) {
        let (s, c) = head.yaw.to_radians().sin_cos();
        let mut t = base
            .pre_translate(head.x, head.y)
            .pre_rotate(head.roll)
            .pre_scale(head.scale, head.scale);
        let layers = if style == "spring" {
            [
                (
                    "comb",
                    -34. * c - 3. * s,
                    5. - 3. * s.abs(),
                    (0.86 + s) / 0.23,
                    0.68 + 0.32 * c.abs(),
                ),
                (
                    "blossom",
                    33. * c - 3. * s,
                    5. - 2. * s.abs(),
                    (0.86 - s) / 0.23,
                    0.80 + 0.20 * c.abs(),
                ),
            ]
        } else {
            let depth = if matches!(style, "moon" | "national") {
                t = t
                    .pre_translate(8. * s, 2. * s.abs())
                    .pre_scale(0.67 + 0.33 * c.abs(), 1.);
                11.
            } else {
                let f = match style {
                    "halloween" => 0.87,
                    "christmas" => 0.94,
                    _ => 1.,
                };
                t = t
                    .pre_translate(0., if style == "labor" { 0. } else { 2.5 })
                    .pre_scale(f * (1. - 0.085 * s.abs()), f);
                if style == "labor" { 21. } else { 15. }
            };
            [
                ("hat", 0., 0., 1., 1.),
                (
                    "badge",
                    s * depth,
                    0.,
                    (c - 0.025) / 0.4,
                    0.35 + 0.65 * c.max(0.),
                ),
            ]
        };
        for shade in [true, false] {
            for (name, x, y, alpha, aspect) in layers {
                self.layer(
                    frame,
                    name,
                    t.pre_translate(x, y).pre_scale(aspect, 1.),
                    alpha,
                    None,
                    Pass {
                        shadow: shade,
                        over: !shade,
                    },
                );
            }
        }
    }
}
struct Lighting([[u8; 4]; 64]);
impl Lighting {
    fn new() -> Self {
        Self(std::array::from_fn(|i| {
            let v = i as f64 / 0.28 + 28.;
            if v < 225. {
                [
                    50,
                    32,
                    74,
                    (255. * ((225. - v) / 159.).min(1.).powf(1.04)) as u8,
                ]
            } else {
                [
                    255,
                    250,
                    231,
                    (146. * ((v - 225.) / 30.).min(1.).powf(1.65)).round() as u8,
                ]
            }
        }))
    }
}
fn mul(a: u8, b: u8) -> u8 {
    ((a as u16 * b as u16 + 127) / 255) as u8
}
fn source(buf: &[u8]) -> Result<Pixmap> {
    let mut d = image_webp::WebPDecoder::new(Cursor::new(buf))?;
    ensure!(
        d.dimensions() == (512, 512) && d.has_alpha(),
        "原画尺寸或透明通道错误"
    );
    let mut img = Pixmap::new(512, 512).unwrap();
    d.read_image(img.data_mut())?;
    for p in img.data_mut().as_chunks_mut::<4>().0 {
        let a = p[3];
        if a != 255 {
            for c in &mut p[..3] {
                *c = mul(*c, a);
            }
        }
    }
    Ok(img)
}
fn sleeve_clip(width: u32, height: u32, path: &[[f32; 2]], t: T) -> Option<Mask> {
    let (&[x, y], rest) = path.split_first()?;
    let mut pb = PathBuilder::new();
    pb.move_to(x, y);
    for &[a, b] in rest {
        pb.line_to(a, b)
    }
    pb.close();
    let mut m = Mask::new(width, height)?;
    m.fill_path(&pb.finish()?, FillRule::EvenOdd, true, t);
    m.invert();
    Some(m)
}
fn close_tail(img: &mut Pixmap, [upper, lower, tip]: [f32; 3]) {
    for y in 290..425 {
        img.data_mut()[(y * 512 + 496) * 4..(y * 512 + 512) * 4].fill(0)
    }
    let mut pb = PathBuilder::new();
    pb.move_to(495.25, upper + 1.4);
    pb.cubic_to(
        501.,
        upper + (tip - upper) * 0.28,
        508.5,
        tip - 5.,
        509.,
        tip,
    );
    pb.cubic_to(
        509.5,
        tip + 4.5,
        503.,
        lower + (tip - lower) * 0.18,
        495.25,
        lower - 0.45,
    );
    let path = pb.finish().unwrap();
    let mut paint = Paint {
        shader: LinearGradient::new(
            Point::from_xy(497., upper),
            Point::from_xy(497., lower),
            vec![
                GradientStop::new(0., Color::from_rgba8(249, 245, 255, 255)),
                GradientStop::new(0.52, Color::from_rgba8(240, 235, 251, 255)),
                GradientStop::new(1., Color::from_rgba8(207, 197, 233, 255)),
            ],
            SpreadMode::Pad,
            T::identity(),
        )
        .unwrap(),
        ..Default::default()
    };
    img.fill_path(&path, &paint, FillRule::Winding, T::identity(), None);
    paint.set_color_rgba8(59, 46, 83, 255);
    let stroke = Stroke {
        width: 2.8,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    img.stroke_path(&path, &paint, &stroke, T::identity(), None);
}

fn dress(
    img: &mut Pixmap,
    animation: &mut Animation,
    idx: usize,
    style: &str,
    kit: &Outfit,
    light: &Lighting,
) -> Result<()> {
    let pose = &animation.poses[idx];
    let fabric = &mut animation.fabric;
    let [x, y, w, h] = animation.bounds[idx];
    ensure!(
        w > 0 && h > 0 && w <= 512 && h <= 512 && x <= 512 - w && y <= 512 - h,
        "衣料边界错误"
    );
    let n = (w * h) as usize;
    let values = bytes(fabric, &idx.to_string())?;
    let pattern = bytes(fabric, &format!("{idx}/{style}"))?;
    ensure!(values.len() == 2 * n && pattern.len() == n, "衣料通道损坏");
    let (alpha, glow) = values.split_at(n);
    let mut cloth = Pixmap::new(w, h).unwrap();
    let room = (2.
        * pose.room
        * match style {
            "labor" => 0.48,
            "halloween" => 1.,
            "christmas" => 0.95,
            _ => 0.,
        })
    .round_ties_even() as usize;
    if room > 0 {
        ensure!(room < 512, "头饰偏移异常");
        let offset = room * 512 * 4;
        let a = img.data_mut();
        a.copy_within(..a.len() - offset, offset);
        a[..offset].fill(0);
    }
    for ((p, &ink), &level) in cloth
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(&pattern)
        .zip(glow)
    {
        let color = kit.colors.get(ink as usize).context("衣料色号越界")?;
        let l = light.0.get(level as usize).context("衣料明度越界")?;
        for j in 0..3 {
            p[j] = mul(color[j], 255 - l[3]).saturating_add(mul(l[j], l[3]));
        }
        p[3] = if ink == 0 { l[3] } else { 255 };
    }
    let local = T::from_translate(-(x as f32), -(y as f32)).pre_scale(2., 2.);
    let sleeve = pose.sleeve.as_deref();
    let hole = sleeve.and_then(|path| sleeve_clip(w, h, path, local));
    let scale = 0.82 * pose.body;
    kit.pair(
        &mut cloth,
        "sash",
        local
            .pre_translate(pose.sash_x, pose.sash_y)
            .pre_rotate(pose.tilt)
            .pre_scale(scale, scale),
        pose.sash_alpha,
        hole.as_ref(),
    );
    for (p, &a) in cloth
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(alpha)
    {
        if a != 255 {
            for c in p {
                *c = mul(*c, a);
            }
        }
    }
    img.draw_pixmap(
        x as i32,
        y as i32 + room as i32,
        cloth.as_ref(),
        &PixmapPaint {
            blend_mode: BlendMode::SourceAtop,
            ..Default::default()
        },
        T::identity(),
        None,
    );
    let base = T::from_translate(0., room as f32).pre_scale(2., 2.);
    let hole = sleeve.and_then(|path| sleeve_clip(512, 512, path, base));
    let scale = 0.83 * pose.body;
    kit.pair(
        img,
        "collar",
        base.pre_translate(pose.collar_x, pose.collar_y)
            .pre_rotate(pose.tilt)
            .pre_scale(scale, scale),
        pose.collar_alpha,
        hole.as_ref(),
    );
    let scale = 0.92 * pose.scale;
    kit.pair(
        img,
        "pin",
        base.pre_translate(pose.pin_x, pose.pin_y)
            .pre_rotate(pose.roll * 0.85)
            .pre_scale(scale * pose.pin_width, scale),
        pose.pin_alpha,
        None,
    );
    kit.headdress(img, pose, style, base);
    Ok(())
}

pub struct Renderer {
    dir: PathBuf,
    motion: Archive,
    clips: HashMap<usize, Animation>,
    outfits: HashMap<usize, Outfit>,
    lighting: Lighting,
}
impl Renderer {
    pub fn new(dir: PathBuf) -> Result<Self> {
        let motion = open(&dir.join("costume.motion"))?;
        Ok(Self {
            dir,
            motion,
            clips: HashMap::new(),
            outfits: HashMap::new(),
            lighting: Lighting::new(),
        })
    }
    pub fn frame(
        &mut self,
        cat: &Catalog,
        clip: usize,
        index: usize,
        style: usize,
    ) -> Result<Pixmap> {
        let c = cat.clips.get(clip).context("未知动作")?;
        let name = *STYLES.get(style).context("未知服装")?;
        if let std::collections::hash_map::Entry::Vacant(e) = self.clips.entry(clip) {
            e.insert(Animation::new(
                &self.dir,
                &mut self.motion,
                &c.id,
                c.frames,
            )?);
        }
        let a = self.clips.get_mut(&clip).unwrap();
        ensure!(index < a.poses.len(), "动画帧越界");
        let i = if style == 0 {
            index
        } else {
            a.poses[index].source
        };
        let mut img = source(&bytes(&mut a.frames, &format!("{i}.webp"))?)?;
        if c.id == "20" && (33..49).contains(&i) {
            close_tail(&mut img, cat.heart_tip[i - 33]);
        }
        if style != 0 {
            if let std::collections::hash_map::Entry::Vacant(e) = self.outfits.entry(style) {
                e.insert(Outfit::new(cat, name)?);
            }
            dress(&mut img, a, i, name, &self.outfits[&style], &self.lighting)?;
        }
        Ok(img)
    }
}
pub fn scaled(image: &Pixmap, w: u32, h: u32) -> Pixmap {
    // Average premultiplied pixels before an aggressive reduction. Sampling a single
    // bilinear pixel per output dot makes the fine outlines in small icons shimmer.
    let (sw, sh) = (image.width(), image.height());
    if sw >= 2 * w && sh >= 2 * h && sw.is_multiple_of(2) && sh.is_multiple_of(2) {
        let mut half = Pixmap::new(sw / 2, sh / 2).unwrap();
        let pitch = sw as usize * 4;
        for (row, dst) in image
            .data()
            .chunks_exact(pitch * 2)
            .zip(half.data_mut().chunks_exact_mut(pitch / 2))
        {
            let (a, b) = row.split_at(pitch);
            for ((pa, pb), out) in a
                .as_chunks::<8>()
                .0
                .iter()
                .zip(b.as_chunks::<8>().0)
                .zip(dst.as_chunks_mut::<4>().0)
            {
                for k in 0..4 {
                    out[k] =
                        ((pa[k] as u16 + pb[k] as u16 + pa[k + 4] as u16 + pb[k + 4] as u16 + 2)
                            / 4) as u8;
                }
            }
        }
        if (sw / 2, sh / 2) == (w, h) {
            return half;
        }
        return scaled(&half, w, h);
    }
    let mut out = Pixmap::new(w, h).unwrap();
    let t = T::from_scale(
        w as f32 / image.width() as f32,
        h as f32 / image.height() as f32,
    );
    out.draw_pixmap(
        0,
        0,
        image.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        },
        t,
        None,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs};
    #[test]
    fn embedded_design() {
        let c = Catalog::read().unwrap();
        for style in &STYLES[1..] {
            assert_eq!(Outfit::new(&c, style).unwrap().parts.len(), 5);
        }
        assert!(icons().unwrap().contains_key("power"));
    }
    #[test]
    #[ignore = "requires the user's original frames; set BAILONG_ASSETS and BAILONG_REFERENCE"]
    fn differential() -> Result<()> {
        let root = PathBuf::from(env::var_os("BAILONG_REFERENCE").context("missing references")?);
        let cat = Catalog::read()?;
        let mut r = Renderer::new(crate::model::assets(Path::new("."))?)?;
        let keys: Vec<(String, usize, usize)> =
            serde_json::from_slice(&fs::read(root.join("samples.json"))?)?;
        let mut worst = (0., String::new());
        let mut total = 0.;
        let mut changed = 0.;
        let mut peak = 0.;
        for (clip, i, j) in &keys {
            let name = format!("{clip}-{i}-{j}");
            let a = r.frame(&cat, cat.id(clip), *i, *j)?;
            let b = fs::read(root.join("reference").join(format!("{name}.rgba")))?;
            assert_eq!(a.data().len(), b.len());
            let mut sum = 0usize;
            let mut n = 0;
            let mut large = 0;
            for (pa, pb) in a.data().as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
                if pa[3] | pb[3] == 0 {
                    continue;
                }
                let mut dev = 0;
                for k in 0..4 {
                    let v = pa[k].abs_diff(pb[k]);
                    dev = dev.max(v);
                    sum += v as usize;
                }
                n += 1;
                if dev > 25 {
                    large += 1;
                }
            }
            let mae = sum as f64 / (n * 4) as f64;
            let portion = large as f64 / n as f64;
            total += mae;
            changed += portion;
            if mae > worst.0 {
                worst = (mae, name.clone());
            }
            if portion > peak {
                peak = portion;
            }
            if (clip == "idle" && *i == 0)
                || (clip == "move03left" && *i == 205)
                || name == "20-41-1"
            {
                a.save_png(root.join(format!("rs-{name}.png")))?;
            }
        }
        let n = keys.len() as f64;
        println!(
            "{} checked. Visible pixels MAE {:.4}, worst {:.4} on {}. >25 fraction mean {:.6}, peak {:.6}",
            keys.len(),
            total / n,
            worst.0,
            worst.1,
            changed / n,
            peak
        );
        assert!(worst.0 < 3.0 && peak < 0.03, "color or placement drift");
        Ok(())
    }
}

#[cfg(test)]
mod integration {
    use super::*;
    use std::{thread, time::Instant};
    #[test]
    #[ignore = "requires the user's 35 local animation archives. Set BAILONG_ASSETS."]
    fn verify_all_frames() -> Result<()> {
        let cat = Catalog::read()?;
        let dir = crate::model::assets(Path::new("."))?;
        let start = Instant::now();
        let mut test = Renderer::new(dir.clone())?;
        for style in [0, 1] {
            let begin = Instant::now();
            for i in 0..48 {
                let _ = test.frame(&cat, cat.id("idle"), i, style)?;
            }
            println!(
                "style {style} pipeline {:.2} ms per 512px frame (single thread, cold)",
                begin.elapsed().as_secs_f64() / 0.048
            );
        }
        let (total, edge, holds) = thread::scope(|scope| -> Result<(usize, usize, usize)> {
            let mut handles = vec![];
            for offset in 0..3 {
                let (cat, dir) = (&cat, dir.clone());
                handles.push(scope.spawn(move || -> Result<(usize, usize, usize)> {
                    let mut renderer = Renderer::new(dir)?;
                    let (mut count, mut edges, mut held) = (0, 0, 0);
                    for (id, c) in cat.clips.iter().enumerate().skip(offset).step_by(3) {
                        let mut prev: Vec<Vec<u8>> = vec![vec![]; 7];
                        for i in 0..c.frames {
                            let mut white = [0; 4];
                            for style in 0..STYLES.len() {
                                let frame = scaled(&renderer.frame(cat, id, i, style)?, 256, 256);
                                let p = frame.data();
                                let pose = &renderer.clips[&id].poses[i];
                                let alpha = |x: usize, y: usize| p[4 * (x + 256 * y) + 3];
                                let sides = [
                                    (0..256).map(|x| alpha(x, 0)).max().unwrap(),
                                    (0..256).map(|x| alpha(x, 255)).max().unwrap(),
                                    (0..256).map(|y| alpha(0, y)).max().unwrap(),
                                    (0..256).map(|y| alpha(255, y)).max().unwrap(),
                                ];
                                if style == 0 {
                                    white = sides;
                                    ensure!(
                                        alpha(
                                            pose.x.round_ties_even() as usize,
                                            (pose.y + 8.).round_ties_even() as usize
                                        ) >= 64,
                                        "crown detached {} {i}",
                                        c.id
                                    );
                                    if pose.pin_alpha > 0.58 {
                                        ensure!(
                                            alpha(
                                                pose.pin_x.round_ties_even() as usize,
                                                pose.pin_y.round_ties_even() as usize
                                            ) >= 60,
                                            "pin detached {} {i}",
                                            c.id
                                        );
                                    }
                                } else {
                                    if sides.iter().zip(white).any(|(&s, w)| s > 52 && w < 32) {
                                        edges += 1;
                                        if edges <= 3 {
                                            println!("new edge {} {i} {style}", c.id);
                                        }
                                    }
                                    if pose.source != i {
                                        ensure!(
                                            prev[style] == p,
                                            "hold drift {} {i} {style}",
                                            c.id
                                        );
                                        held += 1;
                                    }
                                    ensure!(
                                        prev[..style].iter().all(|s| s != p),
                                        "outfits identical {} {i} {style}",
                                        c.id
                                    );
                                }
                                prev[style] = frame.take();
                                count += 1;
                            }
                        }
                        println!("{} x {} frames verified", c.id, c.frames);
                    }
                    Ok((count, edges, held))
                }));
            }
            let mut total = (0, 0, 0);
            for h in handles {
                let (c, e, j) = h.join().unwrap()?;
                total.0 += c;
                total.1 += e;
                total.2 += j;
            }
            Ok(total)
        })?;
        println!(
            "drawn={total}, new edge contacts={edge}, held={holds}, time={:.2}s",
            start.elapsed().as_secs_f64()
        );
        assert_eq!((total, edge, holds), (30982, 0, 1692));
        Ok(())
    }
}
