mod conversation;
mod input;
use crate::idle::IdleCache;
use crate::{
    data::{self, Prefs},
    model::{self, Catalog},
    motion::{Area, Mode, Motion, Pt, fitted, pt, px, random_id},
    paint::{Cmd, Skin, Switch},
    panel::{self, Panel},
    quota::{self, Quota},
    render::Renderer,
    surface::{self, Bubble, Surface},
    win::{self, Event, Tray, Window},
};
use anyhow::Result;
use chrono::{Local, NaiveDate};
use conversation::Chats;
use std::{path::PathBuf, time::Instant};
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

struct Timers {
    start: Instant,
    next_fs: u64,
    candidate: (bool, u64),
    next_date: u64,
    last_sec: i64,
    bubble_until: u64,
    next_preview: u64,
    save_at: Option<u64>,
}
impl Timers {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            next_fs: 0,
            candidate: (false, 0),
            next_date: 15000,
            last_sec: 0,
            bubble_until: 0,
            next_preview: 0,
            save_at: None,
        }
    }
    fn now(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}
pub struct App {
    root: PathBuf,
    profile: PathBuf,
    offline: bool,
    prefs: Prefs,
    cat: Catalog,
    renderer: Renderer,
    day: NaiveDate,
    style: usize,
    skin: Skin,
    tray: Tray,
    pet: Window,
    card: Surface,
    strip: Window,
    panel: Panel,
    board: Surface,
    quota: Quota,
    motion: Motion,
    t: Timers,
    s: f32,
    running: bool,
    balloon: Option<Bubble>,
    strip_dirty: bool,
    board_active: bool,
    last: Option<(usize, usize, usize, i32, i32)>,
    idle_cache: IdleCache,
    chats: Chats,
}
impl App {
    pub fn run(root: PathBuf, args: &[String]) -> Result<()> {
        let (profile, isolated) = data::profile()?;
        let title = if isolated {
            "白龙桌宠 · 预览"
        } else {
            "白龙桌宠"
        };
        let wardrobe = args.iter().any(|a| a == "--wardrobe");
        let chat = args.iter().any(|a| a == "--chat");
        let lock = win::Lock::take(if isolated {
            r"Local\BailongRustPreview"
        } else {
            r"Local\BailongDesktopPetRust"
        })?;
        if lock.is_none() {
            for _ in 0..20 {
                if win::notify_existing(
                    title,
                    if chat {
                        win::OPEN_CHAT
                    } else if wardrobe {
                        win::PANEL
                    } else {
                        win::REVEAL
                    },
                ) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            return Ok(());
        }
        win::init()?;
        let mut app = Self::new(root, profile, isolated, title, args)?;
        app.draw_pet(0)?;
        app.record_state();
        if chat {
            app.open_chat(false, None, 0);
        } else if wardrobe {
            app.open_panel(0);
        }
        while app.running {
            for event in win::pump() {
                let ms = app.t.now();
                app.event(event, ms)?;
                if !app.running {
                    break;
                }
            }
            if !app.running {
                break;
            }
            let ms = app.t.now();
            app.tick(ms)?;
            let delay = app.wait_time();
            win::wait(delay);
        }
        app.save();
        Ok(())
    }
    fn new(
        root: PathBuf,
        profile: PathBuf,
        isolated: bool,
        title: &str,
        args: &[String],
    ) -> Result<Self> {
        let prefs = Prefs::load(&profile, isolated)?;
        let offline = args.iter().any(|x| x == "--offline");
        let cat = Catalog::read()?;
        let mut renderer = Renderer::new(model::assets(&root)?)?;
        let day = Local::now().date_naive();
        let style = prefs.active(&cat, day);
        let mut pet = Window::new(title, true, false)?;
        let at = args
            .windows(3)
            .find(|x| x[0] == "--at")
            .and_then(|a| Some([a[1].parse().ok()?, a[2].parse().ok()?]));
        // A new HWND begins on the primary monitor. Move it before measuring the initial DPI.
        if let Some([x, y]) = at.or(prefs.position) {
            pet.relocate(pt(x, y));
        }
        let s = win::scale(pet.h);
        let size = px(s, (256 * prefs.size as i32 + 50) / 100);
        let default = win::work_at(pt(0, 0)).center().offset(-size / 2, -size / 2);
        let pos = at
            .or(prefs.position)
            .map(|[x, y]| pt(x, y))
            .unwrap_or(default);
        let pos = win::work_at(pos.offset(size / 2, size / 2)).clamp(pos, size, size);
        let mut motion = Motion::new(&cat, pos, size);
        let skin = Skin::open()?;
        let portrait = renderer.frame(&cat, cat.id("idle"), 0, style)?;
        let tray = Tray::create(pet.h, &portrait);
        let mut idle_cache = IdleCache::default();
        idle_cache.put(
            (motion.clip, 0),
            &portrait,
            &fitted(&portrait, &cat.clips[motion.clip], size),
        );
        let card = Surface::new("白龙娘 · 对话气泡", true)?;
        let strip = Window::new("白龙桌宠 · 常驻额度", true, true)?;
        let board = Surface::new("白龙娘 · 控制面板", false)?;
        let quota = Quota::new(root.clone(), prefs.weekly_cache.clone());
        let chats = Chats::new(&profile, &portrait, isolated)?;
        let t = Timers::new();
        motion.started = t.now();
        Ok(Self {
            root,
            profile,
            offline,
            prefs,
            cat,
            renderer,
            day,
            style,
            skin,
            tray,
            pet,
            card,
            strip,
            panel: Panel::default(),
            board,
            quota,
            motion,
            t,
            s,
            running: true,
            balloon: None,
            strip_dirty: true,
            board_active: false,
            last: None,
            idle_cache,
            chats,
        })
    }
    fn screen(&self) -> Area {
        win::work_at(self.motion.bounds().center())
    }
    fn wait_time(&self) -> u32 {
        let now = self.t.now();
        let mut delay = if self.chats.busy() { 50 } else { 115 };
        if self.motion.visible() {
            let c = &self.cat.clips[self.motion.clip];
            let at = now.saturating_sub(self.motion.started).min(c.duration_ms);
            let frame = (at * c.frames as u64 / c.duration_ms) + 1;
            let next = (frame * c.duration_ms).div_ceil(c.frames as u64);
            delay = delay.min(next.saturating_sub(at));
            if self.motion.flight.is_some() || self.motion.dock.is_some() {
                delay = delay.min(15);
            }
            if let Some(t) = self.motion.click {
                delay = delay.min((t + 250).saturating_sub(now));
            }
        }
        if self.board.open {
            delay = delay.min(self.t.next_preview.saturating_sub(now));
        }
        delay.max(1) as u32
    }
    fn constrain(&mut self) {
        let n = self.motion.size;
        self.motion.pos = self.screen().clamp(self.motion.pos, n, n);
    }
    fn set_size(&mut self) {
        let old = self.motion.bounds();
        let size = px(self.s, (256 * self.prefs.size as i32 + 50) / 100);
        self.motion.pos = pt(old.center().x - size / 2, old.bottom() - size);
        self.motion.size = size;
        if let Some(d) = self.motion.dock {
            let screen = win::work_at(old.center());
            self.motion.pos.x = if d.side < 0 {
                screen.x
            } else {
                screen.right() - size
            };
        }
        self.constrain();
        if let Some((_, start)) = &mut self.motion.press {
            *start = start.offset(self.motion.pos.x - old.x, self.motion.pos.y - old.y);
        }
        self.idle_cache.clear();
        self.last = None;
        self.card.dirty = true;
        self.strip_dirty = true;
    }
    fn record_state(&self) {
        let state = serde_json::json!({
            "version":env!("CARGO_PKG_VERSION"),"runtime":"Rust","pid":std::process::id(),
            "running":self.running,"windowId":self.pet.h as usize,"visible":self.running&&self.pet.shown,
            "manualHidden":self.motion.manual_hide,"fullscreenHidden":self.motion.fullscreen,
            "trayVisible":self.running&&self.tray.live,"position":[self.motion.pos.x,self.motion.pos.y],
            "displaySize":[self.motion.size,self.motion.size],"scale":self.s,"outfit":model::STYLES[self.style],
        });
        let _ = data::write_json(&self.profile.join("rust-state.json"), &state);
    }
    fn save(&mut self) {
        self.record_state();
        self.t.save_at = None;
        self.prefs.position = Some([self.motion.pos.x, self.motion.pos.y]);
        if let Err(e) = self.prefs.save(&self.profile) {
            if self.running {
                self.say("设置未保存", "请检查桌宠数据目录是否可写。", 6000);
            } else {
                win::message("桌宠设置未保存", &e.to_string(), true);
            }
        }
    }
    fn changed(&mut self, now: u64) {
        self.t.save_at = Some(now + 550);
        self.board.dirty = true;
    }
    fn wear(&mut self) -> Result<()> {
        let style = self.prefs.active(&self.cat, self.day);
        if self.style != style {
            let portrait = self
                .renderer
                .frame(&self.cat, self.cat.id("idle"), 0, style)?;
            self.tray.icon(&portrait);
            self.chats.archive.avatar = crate::render::scaled(&portrait, 144, 144);
            self.chats.archive.pane.dirty = true;
            self.chats.archive.text_changed = true;
            self.style = style;
            self.idle_cache.clear();
            self.last = None;
            self.panel.clear();
            self.board.dirty = true;
        }
        Ok(())
    }
    fn draw_pet(&mut self, now: u64) -> Result<()> {
        if !self.motion.visible() {
            return Ok(());
        }
        let id = self.motion.clip;
        let c = &self.cat.clips[id];
        let i = c.index(now.saturating_sub(self.motion.started));
        let n = self.motion.size;
        let dock = self.motion.dock_transform(now);
        let key = (id, i, self.style, n, (dock.tx * 1000.) as i32);
        if self.last == Some(key) && self.pet.shown {
            self.pet.relocate(self.motion.pos);
            return Ok(());
        }
        let paint = if let Some(img) = self.idle_cache.get((id, i), c, n) {
            img
        } else {
            let frame = self.renderer.frame(&self.cat, id, i, self.style)?;
            let f = fitted(&frame, c, n);
            if matches!(c.id.as_str(), "idle" | "idle2") {
                self.idle_cache.put((id, i), &frame, &f);
            }
            f
        };
        if self.motion.dock.is_some() {
            let mut output = Pixmap::new(n as u32, n as u32).unwrap();
            output.draw_pixmap(
                0,
                0,
                paint.as_ref(),
                &PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                dock,
                None,
            );
            self.pet.draw(&output, self.motion.pos)?;
        } else {
            self.pet.draw(&paint, self.motion.pos)?;
        }
        self.last = Some(key);
        Ok(())
    }
    fn open_panel(&mut self, now: u64) {
        self.motion.cancel_move(&self.cat, now);
        self.panel.show(self.style, now);
        let screen = self.screen();
        let z = fit(self.s, screen, panel::W, panel::H);
        let p = screen.adjacent(
            self.motion.bounds(),
            px(z, panel::W),
            px(z, panel::H),
            24,
            &[],
        );
        self.board.show(p, z);
        self.board_active = true;
    }
    fn draw_panel(&mut self, now: u64) -> Result<()> {
        if !self.board.open || (!self.board.dirty && now < self.t.next_preview) {
            return Ok(());
        }
        let sc = win::work_at(self.board.win.pos.offset(90, 60));
        let z = fit(self.board.z, sc, panel::W, panel::H);
        let status = panel::Status {
            now,
            scale: z,
            hot: self.board.hot,
            worn: self.style,
            chat: self.chats.archive.pane.open,
            hidden: self.motion.manual_hide,
            docked: self.motion.dock.is_some(),
            fullscreen: self.motion.fullscreen,
            percent: self.quota.weekly().and_then(|w| w.remaining),
            reset: &self.quota.reset(),
            reading: self.quota.busy,
        };
        let view = self.panel.view(
            &mut self.skin,
            &self.cat,
            &mut self.renderer,
            &self.prefs,
            status,
        )?;
        let at = sc.clamp(
            self.board.win.pos,
            view.image.width() as i32,
            view.image.height() as i32,
        );
        self.board.put(view, at)?;
        let ended = self.panel.tab == 1
            && self
                .panel
                .chosen
                .is_some_and(|id| now >= self.panel.start + self.cat.clips[id].duration_ms);
        self.t.next_preview = if ended { u64::MAX } else { now + 40 };
        if self.board_active {
            win::bring(self.board.win.h);
            self.board_active = false;
        }
        Ok(())
    }
    fn dismiss(&mut self) {
        self.card.hide();
        self.balloon = None;
        self.t.bubble_until = 0;
    }
    fn show_bubble(&mut self, b: Bubble, ms: u64) {
        if !self.motion.visible() {
            return;
        }
        self.balloon = Some(b);
        self.t.bubble_until = self.t.now() + ms;
        self.card.open = true;
        self.card.dirty = true;
    }
    fn say(&mut self, title: &str, msg: &str, ms: u64) {
        if msg.trim().is_empty() {
            self.dismiss()
        } else {
            self.show_bubble(Bubble::short(title, msg), ms)
        }
    }
    fn sound(&self) {
        if self.prefs.sound {
            win::click_sound()
        }
    }
    fn details(&mut self, now: u64) {
        self.motion.note(now);
        self.motion.click = None;
        self.sound();
        if self.motion.dock.is_none() {
            self.motion.play(self.cat.id("quota"), Mode::Quota, now);
        }
        if self.offline {
            self.say("离线模式", "联网启动后，可以查看额度和今日用量。", 6000);
            return;
        }
        self.quota.refresh();
        self.quota.details();
        self.show_bubble(Bubble::Allowance, 60000);
    }
    fn draw_cards(&mut self, unix: i64) -> Result<()> {
        if !self.motion.visible() {
            return Ok(());
        }
        let pet = self.motion.bounds();
        let screen = self.screen();
        if self.prefs.weekly && !self.offline {
            let z = self.s;
            let (w, h) = (px(z, 244), px(z, 48));
            let below = pet.bottom();
            let p = screen.clamp(
                pt(
                    pet.center().x - w / 2,
                    if below + h > screen.bottom() {
                        pet.y - h
                    } else {
                        below
                    },
                ),
                w,
                h,
            );
            if self.strip_dirty || !self.strip.shown {
                let strip = quota::strip(&self.quota, &mut self.skin, z, unix);
                self.strip.draw(&strip.image, p)?;
                self.strip_dirty = false;
            } else {
                self.strip.relocate(p);
            }
        } else {
            self.strip.hide();
        }
        if let Some(b) = &self.balloon {
            let mut other = vec![];
            if self.strip.shown {
                other.push(self.strip.area());
            }
            if self.board.win.shown {
                other.push(self.board.win.area());
            }
            if self.chats.archive.pane.win.shown {
                other.push(self.chats.archive.pane.win.area());
            }
            if self.card.dirty {
                let scale = fit(self.s * self.prefs.bubble as f32 / 100., screen, 370, 413);
                let v = match b {
                    Bubble::Speech {
                        title, body, chat, ..
                    } => surface::speech(
                        &mut self.skin,
                        title,
                        body,
                        chat.is_some(),
                        scale,
                        self.card.hot,
                    ),
                    Bubble::Allowance => {
                        quota::view(&self.quota, &mut self.skin, scale, unix, self.card.hot)
                    }
                };
                let p = screen.adjacent(
                    pet,
                    v.image.width() as i32,
                    v.image.height() as i32,
                    px(self.s, 6),
                    &other,
                );
                self.card.put(v, p)?;
            } else {
                let p = screen.adjacent(
                    pet,
                    self.card.win.size.x,
                    self.card.win.size.y,
                    px(self.s, 6),
                    &other,
                );
                self.card.win.relocate(p);
            }
        }
        Ok(())
    }
    fn visibility(&mut self, now: u64) {
        self.tray
            .update(self.motion.manual_hide, self.motion.fullscreen);
        if self.motion.manual_hide && !self.tray.live {
            self.motion.manual_hide = false;
            self.say(
                "托盘暂不可用",
                "主人，我先留在这里，等托盘恢复后再试。",
                6500,
            );
        }
        self.motion.hold(now);
        self.last = None;
        self.changed(now);
        if !self.motion.visible() {
            self.pet.hide();
            self.strip.hide();
            self.dismiss();
            if self.motion.manual_hide {
                self.idle_cache.clear();
            }
        } else {
            self.constrain();
        }
    }
    fn restore(&mut self, now: u64) {
        self.motion.dock = None;
        self.motion.manual_hide = false;
        self.motion.note(now);
        self.visibility(now);
    }
    fn action(&mut self, id: usize, now: u64) {
        if self.motion.manual_hide || self.motion.dock.is_some() {
            self.restore(now);
        }
        self.motion.note(now);
        self.motion.click = None;
        self.dismiss();
        let c = &self.cat.clips[id];
        if c.group == 3 {
            self.motion.trip(&self.cat, id, self.screen(), now, true);
        } else {
            self.motion.play(id, Mode::Action, now);
            if c.group < 2 {
                let line = c.line.clone();
                self.sound();
                if !line.is_empty() {
                    self.say("白龙娘", &line, 4000)
                }
            }
        }
    }
    fn menu(&mut self, at: Pt, now: u64) -> Result<()> {
        self.motion.click = None;
        self.motion.cancel_move(&self.cat, now);
        let cmd = win::popup(self.pet.h, at, self.motion.manual_hide, &self.skin.icons);
        let t = self.t.now();
        match cmd {
            1 => self.open_panel(t),
            2 => self.open_chat(false, None, t),
            3..=5 => self.action(self.cat.id(["08", "20", "18"][(cmd - 3) as usize]), t),
            6 => self.toggle_visibility(t),
            7 => self.exit(),
            _ => {}
        }
        Ok(())
    }
    fn toggle_visibility(&mut self, now: u64) {
        if self.motion.manual_hide {
            self.restore(now);
        } else {
            self.motion.cancel_move(&self.cat, now);
            self.motion.manual_hide = true;
            self.visibility(now);
        }
    }
    fn exit(&mut self) {
        if self.quit_chats(false) {
            self.running = false;
        }
    }
}
pub fn fit(s: f32, sc: Area, w: i32, h: i32) -> f32 {
    s.min((sc.w - 14) as f32 / w as f32)
        .min((sc.h - 14) as f32 / h as f32)
        .max(0.45)
}
