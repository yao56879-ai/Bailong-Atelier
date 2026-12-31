//! A clipped scroll area with native, selectable message text. Keep HWNDs only for visible rows.
use crate::{
    history::{History, last, status, synced, text},
    motion::{Area, area, pt, px},
    paint::{Canvas, Cmd, INK, MUTED, PURPLE, RED, Skin, WHITE},
    surface::Surface,
    win::{self, Edit, Event, Window},
};
use anyhow::Result;
use std::{borrow::Cow, rc::Rc};
use tiny_skia::Pixmap;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

pub const WIDTH: i32 = 536;
pub const TOP: i32 = 68;
const WRAP: i32 = 394;
const BACK: u32 = 0xf8f7fc;

struct Row {
    top: i32,
    w: i32,
    h: i32,
    mine: bool,
    label: String,
    time: String,
    content: String,
    original: Option<Rc<str>>,
    error: bool,
}

fn timestamp(s: &str) -> String {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    if s.starts_with(&today) {
        s.get(11..16).unwrap_or("").into()
    } else {
        s.get(5..16).unwrap_or("").replace('T', " ")
    }
}

// A very long turn may exceed the native edit control's coordinate range.
fn segments(mut s: &str) -> Vec<&str> {
    let mut out = vec![];
    while !s.is_empty() {
        let mut lines = 0;
        let end = s
            .char_indices()
            .enumerate()
            .find_map(|(n, (i, ch))| {
                if ch == '\n' {
                    lines += 1;
                }
                (lines > 220 || n >= 5000).then_some(i)
            })
            .unwrap_or(s.len());
        let cut = if end < s.len() {
            s[..end]
                .rfind('\n')
                .filter(|i| *i > end / 2)
                .map_or(end, |i| i + 1)
        } else {
            end
        };
        out.push(&s[..cut]);
        s = &s[cut..];
    }
    out
}

// Hide heading markers in prose. Leave commands and fenced code exactly as written.
fn readable(s: &str) -> Cow<'_, str> {
    if !s.contains("**") && !s.contains("# ") {
        return Cow::Borrowed(s);
    }
    let mut fence = None;
    let mut out = String::with_capacity(s.len());
    for line in s.split_inclusive('\n') {
        let trim = line.trim_start();
        if let Some(marker) = ["```", "~~~"].into_iter().find(|m| trim.starts_with(m)) {
            if fence.is_none() {
                fence = Some(marker);
            } else if fence == Some(marker) {
                fence = None;
            }
            out.push_str(line);
        } else if fence.is_some() || line.starts_with([' ', '\t']) {
            out.push_str(line);
        } else {
            let mut body = line.trim_end();
            let trailing = &line[body.len()..];
            if let Some((prefix, rest)) = body.split_once(' ')
                && (1..=6).contains(&prefix.len())
                && prefix.bytes().all(|b| b == b'#')
            {
                body = rest;
            }
            if let Some(label) = body.strip_prefix("**").and_then(|v| v.strip_suffix("**"))
                && !label.is_empty()
                && !label.contains("**")
            {
                body = label;
            }
            out.push_str(body);
            out.push_str(trailing);
        }
    }
    Cow::Owned(out)
}

pub fn activity(t: &serde_json::Value) -> bool {
    let stream = text(t, "output");
    let answer = text(t, "result");
    t["events"].as_array().is_some_and(|a| !a.is_empty())
        || (!answer.is_empty() && !stream.is_empty() && stream != answer)
}
pub fn caption(v: &serde_json::Value) -> String {
    let title = text(v, "title").trim_start_matches("Codex同步 · ").trim();
    let guess = if !title.is_empty() {
        title
    } else if let Some(t) = last(v) {
        text(t, "prompt").trim()
    } else {
        ""
    };
    if guess.is_empty() {
        return if synced(v) {
            "Codex 任务"
        } else {
            "新对话"
        }
        .into();
    }
    guess
        .chars()
        .take(90)
        .collect::<String>()
        .replace(['\r', '\n'], " ")
}

pub struct Feed {
    pub pane: Surface,
    probe: Edit,
    cells: Vec<(Edit, String, bool)>,
    rows: Vec<Row>,
    scroll: i32,
    limit: i32,
    height: i32,
    seen_scale: f32,
    thumb: Area,
    drag: Option<i32>,
    copied: Option<usize>,
}
impl Feed {
    pub fn new(parent: HWND) -> Result<Self> {
        let viewport = Window::viewport(parent)?;
        let probe = Edit::message_body(viewport.h)?;
        let mut pane = Surface::from_window(viewport);
        pane.open = true;
        Ok(Self {
            pane,
            probe,
            cells: vec![],
            rows: vec![],
            scroll: 0,
            limit: 0,
            height: 0,
            seen_scale: 0.,
            thumb: Area::default(),
            drag: None,
            copied: None,
        })
    }
    pub fn latest(&mut self) {
        self.scroll = self.limit;
        self.pane.dirty = true;
    }
    pub fn behind(&self) -> bool {
        self.scroll + 6 < self.limit
    }
    pub fn shift(&mut self, delta: i32) {
        self.scroll = self.scroll.saturating_add(delta).clamp(0, self.limit);
        self.pane.dirty = true;
        self.copied = None;
    }
    pub fn event(&mut self, e: Event) {
        let x = (e.local.x as f32 / self.pane.z).round() as i32;
        let y = (e.local.y as f32 / self.pane.z).round() as i32;
        if self.limit > 0 && e.msg == WM_LBUTTONDOWN && x >= WIDTH - 14 {
            self.drag = Some(if self.thumb.contains(pt(self.thumb.x, y)) {
                y - self.thumb.y
            } else {
                self.thumb.h / 2
            });
            win::capture(e.h);
        }
        if let Some(offset) = self.drag {
            if matches!(e.msg, WM_MOUSEMOVE | WM_LBUTTONDOWN) {
                let travel = (self.height - 12 - self.thumb.h).max(1);
                self.scroll = ((y - 6 - offset).clamp(0, travel) as i64 * self.limit as i64
                    / travel as i64) as i32;
                self.pane.dirty = true;
                return;
            }
            if matches!(e.msg, WM_LBUTTONUP | WM_CAPTURECHANGED) {
                self.drag = None;
                if e.msg == WM_LBUTTONUP {
                    win::release();
                }
                return;
            }
        }
        match self.pane.event(e, false) {
            Some(Cmd::Scroll(n)) => self.shift(n * 22),
            Some(Cmd::Copy(i)) => {
                if let Some(row) = self.rows.get(i) {
                    self.probe
                        .set(row.original.as_deref().unwrap_or(&row.content));
                    self.probe.copy_all();
                    self.copied = Some(i);
                    self.pane.dirty = true;
                }
            }
            _ => {}
        }
    }
    fn layout(&mut self, h: &History, expanded: bool, reset: bool, s: f32, height: i32) {
        let follow = reset || !self.behind();
        let mut old = std::mem::take(&mut self.rows).into_iter();
        let reuse = self.seen_scale == s;
        self.height = height;
        self.seen_scale = s;
        let mut y = 16;
        let mut add = |mine: bool, label: &str, time: &str, part: &str, error: bool| {
            let display = if mine || error || expanded {
                Cow::Borrowed(part)
            } else {
                readable(part)
            };
            let pieces = segments(display.trim_end());
            // A single click copies the full original, even when a long message spans many views.
            let original =
                (pieces.len() > 1 || display.trim_end() != part).then(|| Rc::<str>::from(part));
            for body in pieces {
                if body.trim().is_empty() {
                    continue;
                }
                let cell = old.next().filter(|row| reuse && row.content == body);
                let (w, bh, content) = if let Some(c) = cell {
                    (c.w, c.h, c.content)
                } else {
                    let (w, bh) = self.probe.measure(body, s, WRAP);
                    (w, bh, body.to_owned())
                };
                self.rows.push(Row {
                    top: y,
                    w,
                    h: bh,
                    content,
                    original: original.clone(),
                    mine,
                    label: label.into(),
                    time: timestamp(time),
                    error,
                });
                y += bh + 61;
            }
        };
        if let Some(i) = h.selected() {
            let c = &h.entries[i];
            for (k, t) in c["turns"].as_array().unwrap().iter().enumerate() {
                let date = text(t, "created");
                let remote = synced(c) && k == 0;
                add(
                    true,
                    if remote { "Codex" } else { "我" },
                    date,
                    text(t, "prompt"),
                    false,
                );
                if expanded && let Some(events) = t["events"].as_array() {
                    let events = events
                        .iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join("\n");
                    add(false, "任务进展", "", &events, false);
                }
                let answer = text(t, "result");
                let all = text(t, "output");
                let body = if answer.is_empty() || expanded && all.contains(answer) {
                    all
                } else {
                    answer
                };
                if expanded && !answer.is_empty() && !all.is_empty() && !all.contains(answer) {
                    add(false, "任务进展", "", all, false);
                }
                let public = body.split("<oai-mem-citation>").next().unwrap_or(body);
                if !public.trim().is_empty() {
                    add(
                        false,
                        if remote { "Codex 回复" } else { "白龙娘" },
                        text(t, "answeredAt"),
                        public,
                        false,
                    );
                }
                let error = text(t, "error");
                if !error.is_empty() {
                    add(false, status(t), "", error, true);
                } else if body.is_empty() {
                    add(
                        false,
                        if remote { "Codex" } else { "白龙娘" },
                        "",
                        if t["status"] == "running" {
                            "正在回复…"
                        } else {
                            status(t)
                        },
                        false,
                    );
                }
            }
        }
        self.limit = (y - height).max(0);
        self.scroll = if follow {
            self.limit
        } else {
            self.scroll.min(self.limit)
        };
        self.copied = None;
        self.pane.hot = None;
        self.pane.dirty = true;
    }
    pub fn prepare(
        &mut self,
        h: &History,
        height: i32,
        s: f32,
        expanded: bool,
        reset: bool,
        changed: bool,
    ) {
        if changed || self.seen_scale != s || height != self.height {
            self.layout(h, expanded, reset, s, height);
        }
    }
    pub fn draw(
        &mut self,
        skin: &mut Skin,
        avatar: &Pixmap,
        area_on_parent: Area,
        s: f32,
    ) -> Result<()> {
        let height = area_on_parent.h;
        let pos = pt(px(s, area_on_parent.x), px(s, area_on_parent.y));
        if !self.pane.dirty {
            self.pane.win.relocate(pos);
            return Ok(());
        }
        let mut u = Canvas::new(skin, WIDTH, height, s, self.pane.hot);
        u.fill(area(0, 0, WIDTH, height), 0, BACK);
        if self.rows.is_empty() {
            let mid = height / 2;
            u.image(avatar, area(WIDTH / 2 - 54, mid - 92, 108, 108));
            u.center(
                area(0, mid + 23, WIDTH, 32),
                "主人，今天想聊点什么？",
                18,
                true,
                INK,
            );
            u.center(
                area(0, mid + 60, WIDTH, 24),
                "关掉窗口，下次还可以接着聊。",
                13,
                false,
                MUTED,
            );
        }
        let mut used = 0;
        let from = self
            .rows
            .partition_point(|r| r.top + r.h + 46 <= self.scroll);
        for row in &self.rows[from..] {
            let y = row.top - self.scroll;
            if y >= height {
                break;
            }
            let width = row.w + 26;
            let x = if row.mine { WIDTH - 22 - width } else { 61 };
            let label = if row.time.is_empty() {
                row.label.clone()
            } else {
                format!("{}   {}", row.label, row.time)
            };
            let em = px(s, 12);
            let width_label = (u.skin.label(&label, em, !row.mine, 0, MUTED).width() as f32 / s)
                .ceil() as i32
                + 2;
            let left = if row.mine {
                WIDTH - 23 - width_label
            } else {
                62
            };
            if !row.mine {
                u.image(avatar, area(14, y + 17, 40, 40));
            }
            u.left(
                area(left, y, width_label, 19),
                &label,
                12,
                !row.mine,
                if row.error {
                    RED
                } else if row.mine {
                    MUTED
                } else {
                    PURPLE
                },
            );
            let copy = area(
                if row.mine {
                    left - 55
                } else {
                    left + width_label + 6
                },
                y - 1,
                49,
                21,
            );
            let cmd = Cmd::Copy(from + used);
            u.bind(copy, cmd);
            let hovering = u.hot == Some(cmd);
            if hovering {
                u.fill(copy, 6, 0xe8ddfa);
            }
            u.center(
                copy,
                if self.copied == Some(from + used) {
                    "已复制"
                } else {
                    "复制"
                },
                12,
                false,
                if hovering { PURPLE } else { 0x766985 },
            );
            let bg = if row.mine { win::MY_COLOR } else { WHITE };
            u.fill(area(x, y + 23, width, row.h + 20), 13, bg);
            if self.cells.len() == used {
                self.cells
                    .push((Edit::message_body(self.pane.win.h)?, String::new(), false));
            }
            let (edit, old, role) = &mut self.cells[used];
            let update = *old != row.content || *role != row.mine;
            edit.body(
                area(x + 13, y + 33, row.w, row.h),
                s,
                row.mine,
                &row.content,
                update,
            );
            if update {
                old.clone_from(&row.content);
                *role = row.mine;
            }
            used += 1;
        }
        self.cells.truncate(used);
        if self.limit > 0 {
            let length = height - 12;
            let bar = ((length as i64 * height as i64 / (height + self.limit) as i64) as i32)
                .clamp(30, length);
            let y = 6 + ((length - bar) as i64 * self.scroll as i64 / self.limit as i64) as i32;
            self.thumb = area(WIDTH - 8, y, 4, bar);
            u.fill(self.thumb, 2, 0xcac0da);
        }
        self.pane.put(u.v, pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tidy_headings_preserve_code() {
        let input = "### **小结**\n**已完成**\n```sh\n# 保留注释\n**原样**\n```\n    # 命令\n";
        assert_eq!(
            readable(input),
            "小结\n已完成\n```sh\n# 保留注释\n**原样**\n```\n    # 命令\n"
        );
    }
    #[test]
    fn long_unicode_and_code_lose_no_text() {
        let sample = "你好♡  测试\n".repeat(1000) + "网址\n" + &"拼".repeat(15000);
        let pieces = segments(&sample);
        assert_eq!(pieces.concat(), sample);
        assert!(pieces.iter().all(|p| p.chars().count() <= 5000));
    }
}
