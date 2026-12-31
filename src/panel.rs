//! Wardrobe, actions and preferences share a live preview, never a second pet process.
use crate::{
    data::Prefs,
    model::{Catalog, GROUPS, STYLES},
    motion::{area, px},
    paint::*,
    render::{Renderer, scaled},
};
use anyhow::Result;
use chrono::{Datelike, Local};
use std::collections::HashMap;
use tiny_skia::{
    Color, GradientStop, Paint, Pixmap, Point, RadialGradient, Rect, SpreadMode, Transform,
};
pub const W: i32 = 738;
pub const H: i32 = 548;
pub const SLIDE_X: i32 = 392;
pub const SLIDE_W: i32 = 316;

#[derive(Default)]
pub struct Panel {
    pub tab: usize,
    pub selected: usize,
    pub group: usize,
    pub chosen: Option<usize>,
    pub start: u64,
    samples: HashMap<(usize, usize), Pixmap>,
    preview: Option<((usize, usize, usize), Pixmap)>,
}
pub struct Status<'a> {
    pub worn: usize,
    pub chat: bool,
    pub hidden: bool,
    pub docked: bool,
    pub fullscreen: bool,
    pub now: u64,
    pub scale: f32,
    pub hot: Option<Cmd>,
    pub percent: Option<f32>,
    pub reset: &'a str,
    pub reading: bool,
}
impl Panel {
    pub fn show(&mut self, worn: usize, now: u64) {
        self.tab = 0;
        self.selected = worn;
        self.chosen = None;
        self.start = now;
    }
    pub fn clear(&mut self) {
        self.samples.clear();
        self.preview = None;
    }
    fn sample(
        &mut self,
        r: &mut Renderer,
        c: &Catalog,
        id: usize,
        style: usize,
    ) -> Result<&Pixmap> {
        let key = (id, style);
        if let std::collections::hash_map::Entry::Vacant(e) = self.samples.entry(key) {
            let info = &c.clips[id];
            let index = match info.id.as_str() {
                "idle" => 0,
                "20" => 40,
                "18" => 45,
                "08" => 45,
                "move03left" | "move03right" => 140,
                _ => info.frames / 2,
            };
            e.insert(scaled(&r.frame(c, id, index, style)?, 96, 96));
        }
        Ok(&self.samples[&key])
    }
    pub fn view(
        &mut self,
        skin: &mut Skin,
        c: &Catalog,
        r: &mut Renderer,
        p: &Prefs,
        status: Status<'_>,
    ) -> Result<View> {
        let (now, s, hot) = (status.now, status.scale, status.hot);
        let mut u = Canvas::new(skin, W, H, s, hot);
        let style = if self.tab == 0 {
            self.selected
        } else {
            status.worn
        };
        let name = STYLES[style];
        let look = &c.outfits[name];
        u.fill(area(0, 0, W, H), 0, WHITE);
        stage(&mut u, style);
        let mut title = look[1].as_str();
        let mut subtitle = format!(
            "{}  ·  {}",
            look[0],
            if status.worn == style {
                "正在穿着"
            } else {
                "试穿中"
            }
        );
        let mut preview_id = c.id("idle");
        if self.tab == 1 {
            title = "动作预览";
            subtitle = "点选右边的动作，龙娘也会跟着动".into();
            if let Some(i) = self.chosen {
                title = &c.clips[i].name;
                subtitle = "动作预览".into();
                preview_id = i;
            }
        } else if self.tab == 2 {
            title = "白龙娘";
            subtitle = format!(
                "{}  ·  {}",
                look[1],
                if status.hidden {
                    "已最小化"
                } else if status.fullscreen {
                    "全屏时暂时隐藏"
                } else if status.docked {
                    "正在贴边"
                } else {
                    "正在陪伴"
                }
            );
        }
        u.center(area(15, 24, 333, 38), title, 24, true, INK);
        u.center(area(8, 62, 347, 25), &subtitle, 13, false, MUTED);
        let dt = now.saturating_sub(self.start);
        let preview = &c.clips[preview_id];
        let i = if self.tab == 1 && self.chosen.is_some() {
            preview.index(dt.min(preview.duration_ms - 1))
        } else {
            preview.index(dt)
        };
        let key = (preview_id, i, style);
        if self.preview.as_ref().is_none_or(|(k, _)| k != &key) {
            self.preview = Some((key, r.frame(c, preview_id, i, style)?));
        }
        let preview_size = if self.tab == 2 { 282 } else { 318 };
        let y = if self.tab == 2 { 104 } else { 114 };
        let pic = &self.preview.as_ref().unwrap().1;
        u.image(
            pic,
            area((363 - preview_size) / 2, y, preview_size, preview_size),
        );
        let mut action = match self.tab {
            0 => Some(("穿上这套", Cmd::Wear)),
            1 => self.chosen.map(|_| ("再播一次", Cmd::Replay)),
            _ => None,
        };
        if self.tab != 2 && (status.hidden || status.docked) {
            action = Some((
                if status.hidden {
                    "还原桌宠"
                } else {
                    "展开桌宠"
                },
                Cmd::Visibility,
            ));
        }
        if let Some((label, cmd)) = action {
            let r = area(82, 473, 199, 43);
            if cmd == Cmd::Wear && style == status.worn {
                u.fill(r, 11, 0xe5def3);
                u.center(r, "已穿上", 14, true, 0x5c4a78);
            } else {
                u.button(r, label, cmd, true);
            }
        }
        if self.tab == 2 {
            u.left(area(23, 402, 89, 30), "本周剩余", 14, false, INK);
            let text = status
                .percent
                .map(|x| format!("{}%", x))
                .unwrap_or_else(|| "—".into());
            u.left(area(112, 398, 116, 36), &text, 21, true, PURPLE);
            u.link(
                area(258, 401, 86, 28),
                if status.reading {
                    "读取中…"
                } else {
                    "刷新额度"
                },
                Cmd::Refresh,
            );
            u.meter(area(23, 440, 317, 6), status.percent.unwrap_or(0.) / 100.);
            u.left(area(23, 450, 317, 26), status.reset, 12, false, MUTED);
            u.fill(area(22, 484, 320, 1), 0, 0xded7e9);
            u.link(
                area(12, 494, 122, 38),
                if status.hidden {
                    "还原桌宠"
                } else if status.docked {
                    "展开桌宠"
                } else {
                    "最小化桌宠"
                },
                Cmd::Visibility,
            );
            u.link(area(144, 494, 70, 38), "关于", Cmd::About);
            u.link(area(245, 494, 102, 38), "退出桌宠", Cmd::Exit);
        }
        u.fill(area(385, 59, 326, 1), 0, LINE);
        for (i, (text, icon)) in [("衣橱", "coat"), ("动作", "play"), ("设置", "sliders")]
            .iter()
            .enumerate()
        {
            let a = area(384 + i as i32 * 101, 16, 100, 43);
            let active = i == self.tab;
            if hot == Some(Cmd::Tab(i)) {
                u.fill(a, 7, SOFT);
            }
            u.bind(a, Cmd::Tab(i));
            u.icon(icon, a.x + 20, a.y + 13, 17);
            u.left(
                area(a.x + 42, a.y, 53, a.h),
                text,
                15,
                true,
                if active { PURPLE } else { MUTED },
            );
            if active {
                u.fill(area(a.x + 2, 58, a.w - 4, 2), 1, ACCENT);
            }
        }
        u.close(W - 36, 18);
        match self.tab {
            0 => {
                let idle = c.id("idle");
                for (j, k) in STYLES.iter().enumerate() {
                    let a = area(385, 68 + 53 * j as i32, 327, 51);
                    let selected = j == style;
                    let cmd = Cmd::Style(j);
                    u.bind(a, cmd);
                    if selected {
                        u.frame(a, 11, 0xd0bced, 0xf2edf9)
                    } else if hot == Some(cmd) {
                        u.fill(a, 11, SOFT)
                    }
                    u.image(self.sample(r, c, idle, j)?, area(393, a.y + 1, 48, 48));
                    let descr = &c.outfits[*k];
                    u.left(
                        area(450, a.y, 76, 51),
                        &descr[0],
                        14,
                        true,
                        if selected { PURPLE } else { INK },
                    );
                    u.left(area(526, a.y, 154, 51), &descr[2], 13, false, MUTED);
                    if j == status.worn {
                        u.fill(area(683, a.y + 16, 19, 19), 10, ACCENT);
                        u.center(area(683, a.y + 15, 19, 20), "✓", 13, true, WHITE);
                    }
                }
                u.fill(area(386, 450, 324, 1), 0, LINE);
                u.switch(
                    area(389, 457, 319, 39),
                    "节日自动换装",
                    p.auto_outfit,
                    Switch::Outfit,
                );
                let mut hint = "开启后节日自动换装，节后恢复日常选择。".to_string();
                if p.auto_outfit
                    && let Some((date, next)) = c.next_change(Local::now().date_naive())
                {
                    let future = next
                        .map(|j| c.outfits[STYLES[j]][1].as_str())
                        .unwrap_or("日常装扮");
                    let verb = if next.is_some() { "换上" } else { "恢复" };
                    hint = format!("{} 月 {} 日{verb}「{}」", date.month(), date.day(), future);
                }
                u.left(area(391, 496, 319, 31), &hint, 12, false, MUTED);
            }
            1 => {
                for (i, g) in GROUPS.iter().enumerate() {
                    let a = area(386 + i as i32 * 82, 70, 78, 30);
                    let selected = i == self.group;
                    u.bind(a, Cmd::Group(i));
                    if selected || hot == Some(Cmd::Group(i)) {
                        u.fill(a, 9, if selected { LILAC } else { SOFT });
                    }
                    u.center(a, g, 13, selected, if selected { PURPLE } else { MUTED });
                }
                for (j, id) in c.group(self.group).enumerate() {
                    let x = 385 + (j % 3) as i32 * 111;
                    let y = 108 + (j / 3) as i32 * 86;
                    let a = area(x, y, 104, 83);
                    let cmd = Cmd::Play(id);
                    u.bind(a, cmd);
                    if self.chosen == Some(id) {
                        u.frame(a, 10, 0xd5c2ed, 0xf3edf9);
                    } else if hot == Some(cmd) {
                        u.fill(a, 10, SOFT);
                    }
                    let item = &c.clips[id];
                    let label = item.name.split('/').next().unwrap_or(&item.name);
                    u.image(self.sample(r, c, id, style)?, area(x + 22, y, 60, 60));
                    u.center(area(x + 1, y + 59, 102, 22), label, 13, false, INK);
                }
            }
            _ => {
                for (i, (title, value, max, cmd)) in [
                    ("桌宠大小", p.size, 200, Cmd::Size),
                    ("对话气泡大小", p.bubble, 150, Cmd::BubbleSize),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 75 + 68 * i as i32;
                    u.left(area(392, y, 200, 25), title, 14, false, INK);
                    u.right(
                        area(575, y, 133, 25),
                        &format!("{value}%"),
                        14,
                        true,
                        PURPLE,
                    );
                    let n = (value - 50) as f32 / (max - 50) as f32;
                    u.fill(area(SLIDE_X, y + 40, SLIDE_W, 5), 3, 0xece7f4);
                    u.fill(area(SLIDE_X, y + 40, px(n, SLIDE_W), 5), 3, 0x8d6ccb);
                    u.frame(
                        area(SLIDE_X - 8 + px(n, SLIDE_W), y + 34, 17, 17),
                        9,
                        ACCENT,
                        WHITE,
                    );
                    u.bind(area(SLIDE_X - 10, y + 25, SLIDE_W + 20, 34), cmd);
                }
                u.link(area(586, 203, 130, 30), "恢复默认大小", Cmd::Reset);
                u.fill(area(389, 240, 320, 1), 0, LINE);
                for (i, (title, value, switch)) in [
                    ("自由移动", p.movement, Switch::Walk),
                    ("互动音效", p.sound, Switch::Sound),
                    ("任务气泡提醒", p.notices, Switch::Notice),
                    ("在桌宠旁显示周额度", p.weekly, Switch::Quota),
                    ("全屏时自动隐藏", p.auto_hide, Switch::Fullscreen),
                    ("同步 Codex 任务", p.sync, Switch::Sync),
                ]
                .into_iter()
                .enumerate()
                {
                    u.switch(
                        area(389, 245 + i as i32 * 38, 320, 38),
                        title,
                        value,
                        switch,
                    );
                }
                u.fill(area(389, 483, 320, 1), 0, LINE);
                u.button(
                    area(389, 495, 155, 36),
                    if status.chat {
                        "回到聊天"
                    } else {
                        "打开聊天"
                    },
                    Cmd::Chat,
                    false,
                );
                u.button(area(554, 495, 155, 36), "聊天记录", Cmd::History, false);
            }
        }
        Ok(u.v)
    }
}
fn stage(u: &mut Canvas, style: usize) {
    let base = [
        0xf3effc, 0xfff0f2, 0xffeee7, 0xeaf6fb, 0xf4eefa, 0xeef5fc, 0xffefe6,
    ][style];
    let [_, r, g, b] = (base as u32).to_be_bytes();
    let center = Point::from_xy(182., 252.);
    let p = Paint {
        shader: RadialGradient::new(
            center,
            center,
            272.,
            vec![
                GradientStop::new(0., Color::WHITE),
                GradientStop::new(1., Color::from_rgba8(r, g, b, 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap(),
        ..Default::default()
    };
    u.v.image.fill_rect(
        Rect::from_xywh(0., 0., 363., H as f32).unwrap(),
        &p,
        Transform::from_scale(u.s, u.s),
        None,
    );
    let color = if matches!(style, 1 | 2 | 6) {
        0xe8b099
    } else {
        0xc6b9e1
    };
    for (x, y, n) in [
        (47, 128, 19),
        (74, 101, 9),
        (304, 154, 13),
        (322, 179, 7),
        (40, 327, 10),
        (319, 328, 18),
    ] {
        u.center(
            area(x - n / 2, y - n / 2, n + 5, n + 6),
            "✦",
            n,
            false,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;
    #[test]
    #[ignore = "requires local art archives and Windows fonts"]
    fn panel_render() -> Result<()> {
        let folder = std::path::PathBuf::from(
            std::env::var_os("BAILONG_REFERENCE").context("missing QA path")?,
        );
        let cat = Catalog::read()?;
        let mut renderer = Renderer::new(crate::model::assets(&folder)?)?;
        let mut skin = Skin::open()?;
        let mut panel = Panel::default();
        panel.show(1, 0);
        let prefs = Prefs::default();
        for tab in 0..3 {
            panel.tab = tab;
            for scale in [1., 1.5] {
                let status = Status {
                    now: 600,
                    scale,
                    hot: None,
                    worn: 1,
                    chat: false,
                    hidden: false,
                    docked: false,
                    fullscreen: false,
                    percent: Some(78.),
                    reading: false,
                    reset: "01 月 03 日  17:29 重置",
                };
                let view = panel.view(&mut skin, &cat, &mut renderer, &prefs, status)?;
                for (r, cmd) in &view.hits {
                    assert!(
                        r.x >= 0 && r.y >= 0 && r.right() <= W && r.bottom() <= H,
                        "clipped {cmd:?}"
                    );
                    let a = crate::motion::pt(px(scale, r.center().x), px(scale, r.center().y));
                    assert_eq!(view.hit(a), Some(*cmd));
                }
                view.image
                    .save_png(folder.join(format!("panel-{tab}-{scale}.png")))?;
            }
        }
        Ok(())
    }
}
