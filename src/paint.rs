//! Shared drawing primitives and hit boxes in 96-dpi units.
use crate::{
    motion::{Area, Pt, area, px},
    render, win,
};
use anyhow::Result;
use std::{collections::HashMap, rc::Rc};
use tiny_skia::{FillRule, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, Transform};

pub const INK: u32 = 0x37294b;
pub const PURPLE: u32 = 0x67439e;
pub const MUTED: u32 = 0x665a79;
pub const LILAC: u32 = 0xf0ebf9;
pub const WHITE: u32 = 0xffffff;
pub const LINE: u32 = 0xebe5f3;
pub const RED: u32 = 0xa33150;
pub const ACCENT: u32 = 0x7050ae;
pub const SOFT: u32 = 0xf9f7fd;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Outfit,
    Walk,
    Sound,
    Notice,
    Quota,
    Fullscreen,
    Sync,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Close,
    Tab(usize),
    Style(usize),
    Wear,
    Group(usize),
    Play(usize),
    Replay,
    Switch(Switch),
    Size,
    BubbleSize,
    Reset,
    Visibility,
    About,
    Exit,
    Chat,
    History,
    Details,
    Refresh,
    Daily,
    Website,
    Submit,
    New,
    Folder,
    Recover,
    ChatAt(usize),
    Drawer,
    ListSync(bool),
    ReturnChat,
    Activity,
    Latest,
    Copy(usize),
    Scroll(i32),
    Accept,
    Decline,
    Option(usize),
}
pub struct View {
    pub image: Pixmap,
    pub hits: Vec<(Area, Cmd)>,
    pub scale: f32,
}
impl View {
    pub fn hit(&self, p: Pt) -> Option<Cmd> {
        let p = crate::motion::pt(
            (p.x as f32 / self.scale).floor() as i32,
            (p.y as f32 / self.scale).floor() as i32,
        );
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| r.contains(p))
            .map(|(_, c)| *c)
    }
}
pub struct Skin {
    pub icons: HashMap<String, Pixmap>,
    text: HashMap<(String, i32, bool, i32, u32), Rc<Pixmap>>,
}
impl Skin {
    pub fn open() -> Result<Self> {
        Ok(Self {
            icons: render::icons()?,
            text: HashMap::new(),
        })
    }
    pub fn label(&mut self, s: &str, em: i32, bold: bool, width: i32, color: u32) -> Rc<Pixmap> {
        let key = (s.to_owned(), em, bold, width, color);
        if let Some(p) = self.text.get(&key) {
            return p.clone();
        }
        let (w, h, a) = win::lettering(s, em, bold, width).unwrap_or((1, 1, vec![0]));
        let mut pix = Pixmap::new(w as u32, h as u32).unwrap();
        let [_, r, g, b] = color.to_be_bytes();
        for (p, a) in pix.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(a) {
            let m = |c: u8| ((a as u16 * c as u16 + 127) / 255) as u8;
            p.copy_from_slice(&[m(r), m(g), m(b), a]);
        }
        let p = Rc::new(pix);
        if self.text.len() >= 320 {
            self.text.clear()
        }
        self.text.insert(key, p.clone());
        p
    }
}
pub struct Canvas<'a> {
    pub v: View,
    pub skin: &'a mut Skin,
    pub hot: Option<Cmd>,
    pub s: f32,
}
impl<'a> Canvas<'a> {
    pub fn new(skin: &'a mut Skin, w: i32, h: i32, s: f32, hot: Option<Cmd>) -> Self {
        Self {
            v: View {
                image: Pixmap::new(px(s, w) as u32, px(s, h) as u32).unwrap(),
                hits: vec![],
                scale: s,
            },
            skin,
            hot,
            s,
        }
    }
    pub fn bind(&mut self, r: Area, a: Cmd) {
        self.v.hits.push((r, a));
    }
    pub fn fill(&mut self, r: Area, radius: i32, color: u32) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.w as f32, r.h as f32);
        let mut style = Paint::default();
        let [_, red, g, b] = color.to_be_bytes();
        style.set_color_rgba8(red, g, b, 255);
        let t = Transform::from_scale(self.s, self.s);
        if radius <= 0 {
            self.v.image.fill_rect(
                tiny_skia::Rect::from_xywh(x, y, w, h).unwrap(),
                &style,
                t,
                None,
            );
            return;
        }
        let a = (radius as f32).min(w / 2.).min(h / 2.);
        let b = a * 0.448;
        let u = x + w;
        let v = y + h;
        let mut pb = PathBuilder::new();
        pb.move_to(x + a, y);
        pb.line_to(u - a, y);
        pb.cubic_to(u - b, y, u, y + b, u, y + a);
        pb.line_to(u, v - a);
        pb.cubic_to(u, v - b, u - b, v, u - a, v);
        pb.line_to(x + a, v);
        pb.cubic_to(x + b, v, x, v - b, x, v - a);
        pb.line_to(x, y + a);
        pb.cubic_to(x, y + b, x + b, y, x + a, y);
        pb.close();
        if let Some(p) = pb.finish() {
            self.v
                .image
                .fill_path(&p, &style, FillRule::Winding, t, None)
        }
    }
    pub fn frame(&mut self, r: Area, radius: i32, stroke: u32, bg: u32) {
        self.fill(r, radius, stroke);
        self.fill(area(r.x + 1, r.y + 1, r.w - 2, r.h - 2), radius - 1, bg);
    }
    pub fn image(&mut self, image: &Pixmap, r: Area) {
        let t =
            Transform::from_translate((self.s * r.x as f32).round(), (self.s * r.y as f32).round())
                .pre_scale(
                    self.s * r.w as f32 / image.width() as f32,
                    self.s * r.h as f32 / image.height() as f32,
                );
        self.v.image.draw_pixmap(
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
    }
    pub fn icon(&mut self, name: &str, x: i32, y: i32, width: i32) {
        if let Some(im) = self.skin.icons.get(name) {
            let f = self.s * width as f32 / im.width() as f32;
            self.v.image.draw_pixmap(
                0,
                0,
                im.as_ref(),
                &PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                Transform::from_translate(px(self.s, x) as f32, px(self.s, y) as f32)
                    .pre_scale(f, f),
                None,
            );
        }
    }
    pub fn text(&mut self, r: Area, s: &str, em: i32, bold: bool, color: u32, align: i32) {
        if s.is_empty() || r.w < 1 || r.h < 1 {
            return;
        }
        let size = px(self.s, em);
        let w = px(self.s, r.w);
        let h = px(self.s, r.h);
        let mut p = self.skin.label(s, size, bold, 0, color);
        if p.width() as i32 > w {
            let mut len = (s.chars().count() as f32 * w as f32 / p.width() as f32) as usize;
            loop {
                let part = format!("{}…", s.chars().take(len).collect::<String>());
                p = self.skin.label(&part, size, bold, 0, color);
                if p.width() as i32 <= w || len == 0 {
                    break;
                }
                len -= 1;
            }
        }
        let x = px(self.s, r.x) + (w - p.width() as i32) * (align + 1) / 2;
        let y = px(self.s, r.y) + (h - p.height() as i32) / 2;
        self.v.image.draw_pixmap(
            x,
            y,
            p.as_ref().as_ref(),
            &Default::default(),
            Transform::identity(),
            None,
        );
    }
    pub fn left(&mut self, r: Area, s: &str, em: i32, bold: bool, color: u32) {
        self.text(r, s, em, bold, color, -1);
    }
    pub fn right(&mut self, r: Area, s: &str, em: i32, bold: bool, color: u32) {
        self.text(r, s, em, bold, color, 1);
    }
    pub fn center(&mut self, r: Area, s: &str, em: i32, bold: bool, color: u32) {
        self.text(r, s, em, bold, color, 0);
    }
    pub fn close(&mut self, x: i32, y: i32) {
        let r = area(x, y, 28, 28);
        self.bind(r, Cmd::Close);
        if self.hot == Some(Cmd::Close) {
            self.fill(r, 9, LILAC)
        }
        self.icon("close", x + 6, y + 6, 16);
    }
    pub fn button(&mut self, r: Area, title: &str, a: Cmd, primary: bool) {
        self.bind(r, a);
        let hot = self.hot == Some(a);
        let bg = match (primary, hot) {
            (true, true) => 0x573984,
            (true, false) => ACCENT,
            (false, true) => 0xe3d9f5,
            _ => LILAC,
        };
        self.fill(r, 9, bg);
        self.center(
            r,
            title,
            if r.h > 35 { 15 } else { 13 },
            primary,
            if primary { WHITE } else { PURPLE },
        );
    }
    pub fn link(&mut self, r: Area, title: &str, a: Cmd) {
        self.bind(r, a);
        if self.hot == Some(a) {
            self.fill(r, 7, if a == Cmd::Exit { 0xfbe9ef } else { LILAC })
        }
        self.center(
            r,
            title,
            13,
            false,
            if a == Cmd::Exit { RED } else { PURPLE },
        );
    }
    pub fn meter(&mut self, r: Area, value: f32) {
        self.fill(r, r.h, LINE);
        self.fill(
            area(r.x, r.y, px(value.clamp(0., 1.), r.w), r.h),
            r.h,
            if value <= 0.1 { RED } else { 0x8867c7 },
        );
    }
    pub fn switch(&mut self, r: Area, s: &str, value: bool, switch: Switch) {
        let cmd = Cmd::Switch(switch);
        self.bind(r, cmd);
        if self.hot == Some(cmd) {
            self.fill(r, 8, SOFT)
        }
        self.left(area(r.x + 2, r.y, r.w - 45, r.h), s, 14, false, INK);
        let y = r.y + (r.h - 20) / 2;
        self.fill(
            area(r.right() - 40, y, 38, 20),
            10,
            if value { ACCENT } else { 0x9e94af },
        );
        self.fill(
            area(r.right() - if value { 20 } else { 38 }, y + 2, 16, 16),
            8,
            WHITE,
        );
    }
}
