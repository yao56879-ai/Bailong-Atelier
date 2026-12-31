//! Desktop geometry uses physical Windows pixels. Action times and interpolation use a monotonic clock in ms.
use crate::model::{Catalog, Clip};
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}
pub fn pt(x: i32, y: i32) -> Pt {
    Pt { x, y }
}
impl Pt {
    pub fn offset(self, x: i32, y: i32) -> Self {
        pt(self.x + x, self.y + y)
    }
    pub fn delta(self, b: Pt) -> Pt {
        pt(self.x - b.x, self.y - b.y)
    }
    pub fn dist(self, b: Pt) -> i32 {
        (self.x - b.x).abs() + (self.y - b.y).abs()
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
pub fn area(x: i32, y: i32, w: i32, h: i32) -> Area {
    Area { x, y, w, h }
}
impl Area {
    pub fn pos(self) -> Pt {
        pt(self.x, self.y)
    }
    pub fn right(self) -> i32 {
        self.x + self.w
    }
    pub fn bottom(self) -> i32 {
        self.y + self.h
    }
    pub fn center(self) -> Pt {
        self.pos().offset(self.w / 2, self.h / 2)
    }
    pub fn contains(self, p: Pt) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.right() && p.y < self.bottom()
    }
    pub fn clamp(self, p: Pt, w: i32, h: i32) -> Pt {
        pt(
            p.x.clamp(self.x, (self.right() - w).max(self.x)),
            p.y.clamp(self.y, (self.bottom() - h).max(self.y)),
        )
    }
    pub fn overlap(self, b: Area) -> i32 {
        (self.right().min(b.right()) - self.x.max(b.x)).max(0)
            * (self.bottom().min(b.bottom()) - self.y.max(b.y)).max(0)
    }
    pub fn adjacent(self, anchor: Area, w: i32, h: i32, gap: i32, avoid: &[Area]) -> Pt {
        let (cx, cy) = (anchor.center().x - w / 2, anchor.center().y - h / 2);
        [
            pt(cx, anchor.y - h - gap),
            pt(anchor.x - w - gap, cy),
            pt(anchor.right() + gap, cy),
            pt(cx, anchor.bottom() + gap),
        ]
        .map(|p| self.clamp(p, w, h))
        .into_iter()
        .min_by_key(|p| {
            let r = area(p.x, p.y, w, h);
            r.overlap(anchor) * 4 + avoid.iter().map(|&a| a.overlap(r)).sum::<i32>()
        })
        .unwrap()
    }
}
pub fn px(s: f32, n: i32) -> i32 {
    (s * n as f32).round() as i32
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Idle,
    Action,
    Travel,
    Work,
    Drag,
    Quota,
}
#[derive(Clone, Copy, Debug)]
pub struct Dock {
    pub side: i32,
    start: u64,
    exit: Option<(u64, f32)>,
}
impl Dock {
    fn fraction(&self, now: u64) -> f32 {
        let smooth = |t| (1. - (now.saturating_sub(t) as f32 / 300.).min(1.)).powi(3);
        if let Some((t, v)) = self.exit {
            v * smooth(t)
        } else {
            1. - smooth(self.start)
        }
    }
}
pub struct Motion {
    pub clip: usize,
    pub mode: Mode,
    pub started: u64,
    pub pos: Pt,
    pub size: i32,
    pub dock: Option<Dock>,
    pub task: bool,
    pub flight: Option<(Pt, Pt)>,
    pub click: Option<u64>,
    pub press: Option<(Pt, Pt)>,
    pub manual_hide: bool,
    pub fullscreen: bool,
    paused: Option<u64>,
    last_user: u64,
    next_idle: u64,
    wants_trip: bool,
}
impl Motion {
    pub fn new(cat: &Catalog, pos: Pt, size: i32) -> Self {
        Self {
            clip: cat.id("idle"),
            mode: Mode::Idle,
            started: 0,
            pos,
            size,
            dock: None,
            task: false,
            flight: None,
            click: None,
            press: None,
            manual_hide: false,
            fullscreen: false,
            paused: None,
            last_user: 0,
            next_idle: 15000,
            wants_trip: false,
        }
    }
    pub fn visible(&self) -> bool {
        !self.manual_hide && !self.fullscreen
    }
    pub fn bounds(&self) -> Area {
        area(self.pos.x, self.pos.y, self.size, self.size)
    }
    pub fn hold(&mut self, now: u64) {
        if self.visible() {
            if let Some(t) = self.paused.take() {
                self.started += now.saturating_sub(t);
                self.note(now);
            }
        } else {
            self.paused.get_or_insert(now);
            self.press = None;
            self.click = None;
        }
    }
    pub fn note(&mut self, now: u64) {
        self.last_user = now;
        self.next_idle = now + 15000;
        self.wants_trip = false;
    }
    pub fn play(&mut self, id: usize, mode: Mode, now: u64) {
        self.clip = id;
        self.started = now;
        self.mode = mode;
        self.flight = None;
        if self.paused.is_some() {
            self.paused = Some(now)
        }
    }
    pub fn cancel_move(&mut self, cat: &Catalog, now: u64) {
        self.note(now);
        if self.mode == Mode::Travel {
            self.play(cat.id("idle"), Mode::Idle, now);
        }
    }
    pub fn trip(&mut self, cat: &Catalog, id: usize, limits: Area, now: u64, manual: bool) -> bool {
        if let Some(dest) =
            route(&cat.clips[id], limits, self.pos, self.size).or(manual.then_some(self.pos))
        {
            self.play(id, Mode::Travel, now);
            self.flight = Some((self.pos, dest));
            true
        } else {
            false
        }
    }
    pub fn dock_at(&mut self, screen: Area, threshold: i32, now: u64, cat: &Catalog) -> bool {
        let dl = (self.pos.x - screen.x).abs();
        let dr = (screen.right() - self.pos.x - self.size).abs();
        if dl.min(dr) > threshold {
            return false;
        }
        let left = dl <= dr;
        self.dock = Some(Dock {
            side: if left { -1 } else { 1 },
            start: now,
            exit: None,
        });
        self.pos.x = if left {
            screen.x
        } else {
            screen.right() - self.size
        };
        self.play(cat.id("idle"), Mode::Idle, now);
        true
    }
    pub fn undock(&mut self, now: u64) {
        if let Some(d) = &mut self.dock {
            d.exit = Some((now, d.fraction(now)));
        }
        self.note(now);
    }
    pub fn task_change(&mut self, active: bool, cat: &Catalog, now: u64) {
        if self.task == active {
            return;
        }
        self.task = active;
        if self.dock.is_some() || self.press.is_some() || self.mode == Mode::Quota {
            return;
        }
        if active {
            self.note(now);
            self.play(cat.id("work01"), Mode::Work, now);
        } else if self.mode == Mode::Work {
            self.play(cat.id("idle"), Mode::Idle, now);
        }
    }
    pub fn tick(&mut self, cat: &Catalog, now: u64, limits: Area, interactive: bool, walk: bool) {
        if !self.visible() {
            return;
        }
        if self
            .dock
            .is_some_and(|d| d.exit.is_some_and(|(t, _)| now >= t + 300))
        {
            self.dock = None;
        }
        let c = &cat.clips[self.clip];
        let ms = now.saturating_sub(self.started);
        if let Some((a, b)) = self.flight {
            let stop = c.move_stop_ms.max(c.move_start_ms + 1);
            let p = ms.clamp(c.move_start_ms, stop) - c.move_start_ms;
            let k = p as f32 / (stop - c.move_start_ms) as f32;
            self.pos = limits.clamp(
                a.offset(px(k, b.x - a.x), px(k, b.y - a.y)),
                self.size,
                self.size,
            );
        }
        if ms < c.duration_ms {
            return;
        }
        if self.mode == Mode::Drag {
            self.started = now;
            return;
        }
        let idle = cat.id(if fastrand::u8(0..5) == 0 {
            "idle2"
        } else {
            "idle"
        });
        if self.dock.is_none() && self.task {
            if c.id == "work01" || fastrand::u8(0..100) < 35 {
                let id = random_id(
                    cat.group(1)
                        .filter(|&i| i != self.clip && cat.clips[i].id != "work01"),
                )
                .unwrap_or(idle);
                self.play(id, Mode::Work, now);
                return;
            }
        } else if self.dock.is_none()
            && now >= self.next_idle
            && now >= self.last_user + 15000
            && !interactive
            && self.press.is_none()
            && self.click.is_none()
        {
            self.next_idle = now + 15000;
            if self.wants_trip && walk {
                let mut trips: Vec<_> = cat.group(3).collect();
                fastrand::shuffle(&mut trips);
                for i in trips {
                    if self.trip(cat, i, limits, now, false) {
                        self.wants_trip = false;
                        return;
                    }
                }
            }
            self.wants_trip = walk;
            let id = random_id(cat.group(2).skip(2)).unwrap_or(idle);
            self.play(id, Mode::Idle, now);
            return;
        }
        self.play(idle, Mode::Idle, now);
    }
    pub fn dock_transform(&self, now: u64) -> Transform {
        let Some(d) = self.dock else {
            return Transform::identity();
        };
        let n = self.size as f32;
        let t = d.fraction(now);
        Transform::from_translate(n / 2. + t * (n * 0.45 * d.side as f32), n / 2.)
            .pre_rotate(-45. * t * d.side as f32)
            .pre_translate(-n / 2., -n / 2.)
    }
}
pub fn random_id(group: impl Iterator<Item = usize>) -> Option<usize> {
    let v: Vec<_> = group.collect();
    if v.is_empty() {
        None
    } else {
        Some(v[fastrand::usize(..v.len())])
    }
}
fn route(c: &Clip, a: Area, o: Pt, size: i32) -> Option<Pt> {
    let dir = if c.source_facing == "left" { -1. } else { 1. };
    let margin = size as f32 * 0.65;
    let (top, bottom, left, right) = (
        (o.y - a.y) as f32,
        (a.bottom() - o.y - size) as f32,
        (o.x - a.x) as f32,
        (a.right() - o.x - size) as f32,
    );
    if (dir < 0. && left < margin && right > left) || (dir > 0. && right < margin && left > right) {
        return None;
    }
    let dist = (0.65 + fastrand::f32() * 0.6)
        * size as f32
        * ((c.move_stop_ms - c.move_start_ms) as f32 / 2583.).max(0.25)
        * c.movement_speed;
    for _ in 0..48 {
        let down = if top < margin && bottom > top {
            true
        } else if bottom < margin && top > bottom {
            false
        } else {
            fastrand::bool()
        };
        let angle = if let Some([min, max]) = c.movement_angle_range {
            let max = if down { 65. } else { max };
            min + 1. + fastrand::f32() * (max - min - 2.)
        } else {
            45. * fastrand::f32()
        };
        let (dy, dx) = (angle * if down { 1. } else { -1. }).to_radians().sin_cos();
        let dx = dir * dx;
        let max_x = if dx < 0. { -left / dx } else { right / dx };
        let max_y = if dy < 0. {
            -top / dy
        } else if dy > 0. {
            bottom / dy
        } else {
            f32::INFINITY
        };
        let travel = dist.min(max_x).min(max_y);
        if travel >= (size as f32 * 0.2).min(48.) {
            return Some(a.clamp(
                o.offset((dx * travel).round() as i32, (dy * travel).round() as i32),
                size,
                size,
            ));
        }
    }
    None
}
pub fn fitted(src: &Pixmap, c: &Clip, w: i32) -> Pixmap {
    let reduced;
    let src = if w <= 256 {
        reduced = crate::render::scaled(src, w as u32, w as u32);
        &reduced
    } else {
        src
    };
    let mut img = Pixmap::new(w as u32, w as u32).unwrap();
    let [x, y] = c.render_offset;
    let n = w as f32;
    let size = n * c.render_scale;
    let transform = Transform::from_translate((n - size) * 0.5 + n * x, n - size + n * y)
        .pre_scale(size / src.width() as f32, size / src.height() as f32);
    img.draw_pixmap(
        0,
        0,
        src.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        },
        transform,
        None,
    );
    img
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn movement_and_pausing() {
        let cat = Catalog::read().unwrap();
        let a = area(-1920, -50, 1920, 1080);
        let mut m = Motion::new(&cat, pt(-1100, 450), 256);
        for id in cat.group(3) {
            m.pos = pt(-1100, 450);
            assert!(m.trip(&cat, id, a, 0, false));
            m.tick(&cat, 10, a, false, true);
            assert_eq!(m.pos, pt(-1100, 450));
            let c = &cat.clips[id];
            m.tick(&cat, c.move_stop_ms, a, false, true);
            assert_eq!(m.pos.x < -1100, c.source_facing == "left");
            assert_eq!(a.clamp(m.pos, 256, 256), m.pos);
        }
        m.manual_hide = true;
        m.hold(9000);
        m.fullscreen = true;
        m.manual_hide = false;
        m.hold(12000);
        assert!(!m.visible());
        m.fullscreen = false;
        m.hold(14000);
        assert_eq!(m.started, 5000);
    }
    #[test]
    fn edge_and_bubble() {
        let c = Catalog::read().unwrap();
        let a = area(0, 0, 1200, 900);
        let mut m = Motion::new(&c, pt(15, 20), 256);
        assert!(m.dock_at(a, 24, 0, &c));
        assert_eq!(m.pos.x, 0);
        m.undock(350);
        m.tick(&c, 700, a, false, false);
        assert!(m.dock.is_none());
        let p = a.adjacent(m.bounds(), 360, 300, 12, &[]);
        assert_eq!(area(p.x, p.y, 360, 300).overlap(m.bounds()), 0);
    }
}
