use crate::{
    motion::{Pt, area, px},
    paint::{Canvas, Cmd, INK, LINE, PURPLE, Skin, View, WHITE},
    win::{self, Event, Window},
};
use anyhow::Result;
use tiny_skia::Transform;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub struct Surface {
    pub win: Window,
    pub view: Option<View>,
    pub hot: Option<Cmd>,
    pub dirty: bool,
    pub open: bool,
    pub pressed: Option<Cmd>,
    pub z: f32,
}
impl Surface {
    pub fn new(name: &str, alpha: bool) -> Result<Self> {
        Ok(Self::from_window(Window::new(name, alpha, false)?))
    }
    pub fn from_window(win: Window) -> Self {
        Self {
            win,
            view: None,
            hot: None,
            dirty: false,
            open: false,
            pressed: None,
            z: 1.,
        }
    }
    pub fn show(&mut self, pos: Pt, scale: f32) {
        self.win.relocate(pos);
        self.z = scale;
        self.dirty = true;
        self.open = true;
    }
    pub fn hide(&mut self) {
        self.open = false;
        self.win.hide();
        self.pressed = None;
        self.hot = None;
        self.view = None;
    }
    pub fn put(&mut self, v: View, pos: Pt) -> Result<()> {
        self.win.draw(&v.image, pos)?;
        self.z = v.scale;
        self.view = Some(v);
        self.dirty = false;
        Ok(())
    }
    pub fn event(&mut self, e: Event, can_move: bool) -> Option<Cmd> {
        if !self.open {
            return None;
        }
        let hit = self.view.as_ref().and_then(|v| v.hit(e.local));
        match e.msg {
            WM_CLOSE | win::ESCAPE => return Some(Cmd::Close),
            WM_PAINT => self.win.paint(),
            WM_EXITSIZEMOVE => self.win.pos = win::position(e.h),
            WM_DPICHANGED if can_move => {
                self.z = win::scale(e.h);
                self.dirty = true;
            }
            WM_MOUSEMOVE => {
                win::hand(hit.is_some());
                if hit != self.hot {
                    self.hot = hit;
                    self.dirty = true;
                }
                if matches!(self.pressed, Some(Cmd::Size | Cmd::BubbleSize)) {
                    return self.pressed;
                }
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                if hit.is_none() && can_move {
                    win::move_window(e.h);
                    self.win.pos = win::position(e.h);
                } else if hit.is_some() {
                    self.pressed = hit;
                    win::capture(e.h);
                    if matches!(hit, Some(Cmd::Size | Cmd::BubbleSize)) {
                        return hit;
                    }
                }
            }
            WM_LBUTTONUP => {
                let pressed = self.pressed.take();
                if pressed.is_some() {
                    win::release();
                }
                if hit == pressed || matches!(pressed, Some(Cmd::Size | Cmd::BubbleSize)) {
                    return pressed;
                }
            }
            WM_CAPTURECHANGED => self.pressed = None,
            WM_MOUSEWHEEL => return Some(Cmd::Scroll(if (e.w >> 16) as i16 > 0 { -3 } else { 3 })),
            WM_KEYDOWN if can_move => {
                let actions = self
                    .view
                    .as_ref()?
                    .hits
                    .iter()
                    .map(|(_, a)| *a)
                    .collect::<Vec<_>>();
                if actions.is_empty() {
                    return None;
                }
                match e.w {
                    13 | 32 => return self.hot,
                    9 | 37..=40 => {
                        let index = self
                            .hot
                            .and_then(|h| actions.iter().position(|a| *a == h))
                            .map(|i| {
                                if matches!(e.w, 37 | 38) {
                                    (i + actions.len() - 1) % actions.len()
                                } else {
                                    (i + 1) % actions.len()
                                }
                            })
                            .unwrap_or(0);
                        self.hot = Some(actions[index]);
                        self.dirty = true;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        None
    }
}
pub enum Bubble {
    Speech {
        title: String,
        body: String,
        chat: Option<usize>,
        direct: bool,
    },
    Allowance,
}
impl Bubble {
    pub fn short(title: &str, msg: &str) -> Self {
        Self::Speech {
            title: title.into(),
            body: msg.into(),
            chat: None,
            direct: false,
        }
    }
}
pub fn speech(
    skin: &mut Skin,
    title: &str,
    body: &str,
    has_details: bool,
    scale: f32,
    hot: Option<Cmd>,
) -> View {
    let width = if has_details { 312 } else { 276 };
    let body = body.chars().take(96).collect::<String>();
    let msg = skin.label(&body, px(scale, 14), false, px(scale, width - 40), INK);
    let h = (msg.height() as f32 / scale).ceil() as i32 + if has_details { 96 } else { 61 };
    let mut u = Canvas::new(skin, width, h, scale, hot);
    u.frame(area(3, 3, width - 6, h - 6), 16, 0xd1c4e5, WHITE);
    u.icon("spark", 17, 15, 17);
    u.left(area(40, 8, width - 78, 30), title, 14, true, PURPLE);
    u.close(width - 35, 7);
    u.v.image.draw_pixmap(
        px(scale, 20),
        px(scale, 41),
        msg.as_ref().as_ref(),
        &Default::default(),
        Transform::identity(),
        None,
    );
    if has_details {
        u.fill(area(17, h - 44, width - 34, 1), 0, LINE);
        u.link(area(width - 99, h - 39, 82, 30), "详情  ›", Cmd::Details);
    }
    u.v
}
