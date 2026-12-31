//! One chat window. The list opens alongside the conversation, never over a second editor.
use crate::{
    app::fit,
    chat::Request,
    history::{History, last, status, synced, text},
    messages::{Feed, TOP, WIDTH, activity, caption},
    motion::{Area, area, px},
    paint::*,
    render::scaled,
    surface::Surface,
    win::{self, Edit},
};
use anyhow::Result;
use serde_json::{Value, json};
use std::path::Path;
use tiny_skia::Pixmap;

pub const LOG_H: i32 = 568;
const SIDE: i32 = 225;
const ROWS: usize = 7;
pub struct Archive {
    pub input: Edit,
    pub feed: Feed,
    pub pane: Surface,
    pub avatar: Pixmap,
    pub focus: bool,
    pub text_changed: bool,
    was_blank: bool,
    reset: bool,
    pub drawer: bool,
    pub tasks: bool,
    pub expanded: bool,
    offset: usize,
}
fn drawer_ids(h: &History, tasks: bool) -> Vec<usize> {
    let mut ids: Vec<_> = h
        .entries
        .iter()
        .enumerate()
        .filter_map(|(id, c)| (synced(c) == tasks).then_some(id))
        .collect();
    ids.reverse();
    let when = |i: usize| {
        let c = &h.entries[i];
        text(last(c).unwrap_or(c), "created")
    };
    ids.sort_by(|a, b| when(*b).cmp(when(*a)));
    ids
}
fn action(u: &mut Canvas, r: Area, icon: &str, title: &str, cmd: Cmd, active: bool) {
    u.bind(r, cmd);
    if active || u.hot == Some(cmd) {
        u.fill(r, 9, if active { 0xebe3fb } else { LILAC });
    }
    u.icon(icon, r.x + 9, r.y + (r.h - 16) / 2, 16);
    u.left(
        area(r.x + 32, r.y, r.w - 35, r.h),
        title,
        13,
        active,
        PURPLE,
    );
}
impl Archive {
    pub fn new(avatar: &Pixmap) -> Result<Self> {
        let pane = Surface::new("白龙娘 · 聊天", false)?;
        Ok(Self {
            input: Edit::chat(pane.win.h)?,
            feed: Feed::new(pane.win.h)?,
            avatar: scaled(avatar, 144, 144),
            pane,
            focus: false,
            text_changed: true,
            was_blank: true,
            reset: true,
            drawer: false,
            tasks: false,
            expanded: false,
            offset: 0,
        })
    }
    pub fn width(&self) -> i32 {
        WIDTH + if self.drawer { SIDE } else { 0 }
    }
    pub fn set_drawer(&mut self, open: bool) {
        let before = self.width();
        self.drawer = open;
        if self.pane.open {
            // Size the drawer against the current monitor before a move can change our DPI.
            let sc = win::work_at(self.pane.win.area().center());
            let z = fit(win::scale(self.pane.win.h), sc, self.width(), LOG_H);
            let p = self
                .pane
                .win
                .pos
                .offset(px(self.pane.z, before) - px(z, self.width()), 0);
            self.pane
                .win
                .relocate(sc.clamp(p, px(z, self.width()), px(z, LOG_H)));
        }
        self.pane.dirty = true;
    }
    pub fn set_list(&mut self, tasks: bool) {
        self.tasks = tasks;
        self.offset = 0;
        self.pane.dirty = true;
    }
    pub fn select(&mut self, h: &History) {
        self.tasks = h.viewing.is_some();
        let items = drawer_ids(h, self.tasks);
        self.offset = h
            .selected()
            .and_then(|i| items.iter().position(|x| *x == i))
            .unwrap_or(0)
            / ROWS
            * ROWS;
        self.reset = true;
        self.expanded = false;
        self.pane.dirty = true;
        self.text_changed = true;
        self.focus = h.viewing.is_none();
    }
    pub fn scroll(&mut self, n: i32, h: &History) {
        let count = drawer_ids(h, self.tasks).len();
        let end = count.saturating_sub(1) / ROWS * ROWS;
        self.offset = self
            .offset
            .saturating_add_signed((n.signum() as isize) * ROWS as isize)
            .min(end);
        self.pane.dirty = true;
    }
    fn sidebar(&self, u: &mut Canvas, h: &History) {
        u.fill(area(0, 0, SIDE, LOG_H), 0, 0xfbfafe);
        u.fill(area(SIDE - 1, 0, 1, LOG_H), 0, LINE);
        u.left(area(19, 11, 188, 36), "聊天记录", 17, true, INK);
        for (on, x, w, title) in [(false, 13, 88, "我的对话"), (true, 102, 110, "Codex 同步")]
        {
            let r = area(x, 51, w, 34);
            let c = Cmd::ListSync(on);
            let active = self.tasks == on;
            u.bind(r, c);
            if active || u.hot == Some(c) {
                u.fill(r, 8, if active { 0xece5f8 } else { LILAC });
            }
            u.center(r, title, 13, active, if active { PURPLE } else { MUTED });
        }
        let items = drawer_ids(h, self.tasks);
        for (j, i) in items
            .iter()
            .skip(self.offset)
            .take(ROWS)
            .copied()
            .enumerate()
        {
            let c = &h.entries[i];
            let top = 96 + j as i32 * 61;
            let picked = h.selected() == Some(i);
            let r = area(11, top, SIDE - 22, 56);
            let cmd = Cmd::ChatAt(i);
            u.bind(r, cmd);
            if picked || u.hot == Some(cmd) {
                u.fill(r, 10, if picked { 0xece4fa } else { 0xf2eff8 });
            }
            u.left(
                area(22, top + 3, SIDE - 44, 27),
                &caption(c),
                14,
                picked,
                if picked { PURPLE } else { INK },
            );
            let turn = last(c);
            let when = text(turn.unwrap_or(c), "created");
            let date = when.get(5..16).unwrap_or_default().replace('T', " ");
            u.left(area(22, top + 28, 109, 22), &date, 12, false, MUTED);
            let hint = if !text(c, "rustDraft").is_empty() {
                "草稿"
            } else if self.tasks {
                turn.map(status).unwrap_or("同步")
            } else {
                ""
            };
            let count = c["turns"].as_array().unwrap().len();
            let line = if hint.is_empty() {
                if count == 0 {
                    "新对话".into()
                } else {
                    format!("{count} 轮")
                }
            } else {
                hint.to_owned()
            };
            u.right(area(137, top + 28, 65, 22), &line, 12, false, MUTED);
        }
        if items.is_empty() {
            u.center(
                area(8, 134, SIDE - 16, 30),
                if self.tasks {
                    "暂无同步任务"
                } else {
                    "还没有聊天记录"
                },
                13,
                false,
                MUTED,
            );
        }
        if items.len() > ROWS {
            if self.offset > 0 {
                u.link(area(11, 527, 67, 30), "上一页", Cmd::Scroll(-1));
            }
            if self.offset + ROWS < items.len() {
                u.link(area(145, 527, 67, 30), "下一页", Cmd::Scroll(1));
            }
            u.center(
                area(75, 527, 74, 30),
                &format!(
                    "{} / {}",
                    self.offset / ROWS + 1,
                    items.len().div_ceil(ROWS)
                ),
                12,
                false,
                MUTED,
            );
        }
    }
    pub fn draw(
        &mut self,
        skin: &mut Skin,
        h: &History,
        job: Option<usize>,
        notice: &str,
    ) -> Result<()> {
        if !self.pane.open {
            return Ok(());
        }
        // A multiline Windows edit may receive WM_SETTEXT without an EN_CHANGE notification.
        let blank = self.input.empty();
        if blank != self.was_blank {
            self.pane.dirty = true;
            self.was_blank = blank;
        }
        if !self.pane.dirty && !self.text_changed && !self.feed.pane.dirty {
            return Ok(());
        }
        let sc = win::work_at(self.pane.win.pos.offset(65, 50));
        let s = fit(win::scale(self.pane.win.h), sc, self.width(), LOG_H);
        let x = self.width() - WIDTH;
        let busy = job.is_some();
        let here = job.is_some() && job == h.selected();
        let remote = h.viewing.is_some();
        let selected = h.selected().map(|i| &h.entries[i]);
        let can_expand =
            selected.is_some_and(|c| c["turns"].as_array().unwrap().iter().any(activity));
        let foot = if remote { 84 } else { 140 };
        let feed_area = area(x, TOP, WIDTH, LOG_H - TOP - foot);
        self.feed.prepare(
            h,
            feed_area.h,
            s,
            self.expanded,
            self.reset,
            self.text_changed,
        );
        self.text_changed = false;
        self.reset = false;
        let mut u = Canvas::new(skin, self.width(), LOG_H, s, self.pane.hot);
        u.v.image.fill(tiny_skia::Color::WHITE);
        if self.drawer {
            self.sidebar(&mut u, h);
        }
        u.image(&self.avatar, area(x + 14, 9, 49, 49));
        u.left(
            area(x + 71, 7, 173, 29),
            if remote {
                "Codex 同步记录"
            } else {
                "白龙娘"
            },
            17,
            true,
            INK,
        );
        let subtitle = if here || !remote && !notice.is_empty() {
            notice.to_owned()
        } else if let Some(item) = selected {
            caption(item)
        } else {
            "新对话".into()
        };
        u.left(
            area(x + 71, 34, 173, 24),
            &subtitle,
            12,
            false,
            if here { PURPLE } else { MUTED },
        );
        action(
            &mut u,
            area(x + 253, 16, 101, 36),
            "history",
            "聊天记录",
            Cmd::Drawer,
            self.drawer,
        );
        action(
            &mut u,
            area(x + 359, 16, 94, 36),
            "plus",
            "新对话",
            Cmd::New,
            false,
        );
        u.fill(area(x + 470, 23, 1, 22), 0, LINE);
        u.close(x + 489, 20);
        u.fill(area(x, TOP - 1, WIDTH, 1), 0, LINE);
        let bottom = LOG_H - foot;
        u.fill(area(x, bottom, WIDTH, foot), 0, 0xf8f7fc);
        if remote {
            self.input.hide();
            u.fill(area(x, bottom, WIDTH, 1), 0, LINE);
            u.fill(area(x, bottom + 1, WIDTH, foot - 1), 0, WHITE);
            u.left(
                area(x + 20, bottom + 11, 360, 29),
                "这是来自 Codex 的只读记录",
                14,
                true,
                INK,
            );
            u.left(
                area(x + 20, bottom + 40, 375, 27),
                "回到聊天后，仍会接着你选的对话。",
                13,
                false,
                MUTED,
            );
            u.button(
                area(x + 396, bottom + 22, 119, 39),
                "返回聊天",
                Cmd::ReturnChat,
                true,
            );
            if can_expand {
                u.link(
                    area(x + 257, bottom + 11, 112, 29),
                    if self.expanded {
                        "收起过程"
                    } else {
                        "查看过程"
                    },
                    Cmd::Activity,
                );
            }
        } else {
            let empty = self.input.text().trim().is_empty();
            let box_ = area(x + 16, bottom + 2, WIDTH - 32, 122);
            u.frame(box_, 15, if empty { 0xdad3e8 } else { 0xbca6e4 }, WHITE);
            self.input
                .place(area(x + 31, bottom + 15, WIDTH - 64, 56), s, 15);
            let line = bottom + 76;
            let folder = selected.map_or(&h.default_dir as &Path, |c| Path::new(text(c, "cwd")));
            let dir = if folder == h.default_dir {
                "任务文件夹"
            } else {
                folder
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("任务文件夹")
            };
            action(
                &mut u,
                area(x + 22, line, 106, 36),
                "folder",
                dir,
                Cmd::Folder,
                false,
            );
            let recover = !busy && empty && h.recover().is_some();
            if recover {
                u.link(area(x + 130, line, 85, 36), "恢复原消息", Cmd::Recover);
            } else if can_expand {
                u.link(
                    area(x + 130, line, 77, 36),
                    if self.expanded {
                        "收起过程"
                    } else {
                        "查看过程"
                    },
                    Cmd::Activity,
                );
            }
            let hint = area(x + 215, line, 183, 36);
            if self.feed.behind() {
                u.link(hint, "回到最新", Cmd::Latest);
            } else if !busy {
                u.right(hint, "Enter 发送 · Shift+Enter 换行", 12, false, MUTED);
            } else if !here {
                u.right(hint, "其他对话正在回复", 12, false, MUTED);
            }
            let send = area(x + 413, line - 1, 94, 38);
            if here {
                u.frame(
                    send,
                    9,
                    0xefc2cd,
                    if u.hot == Some(Cmd::Submit) {
                        0xffdfe6
                    } else {
                        0xfff2f4
                    },
                );
                u.bind(send, Cmd::Submit);
                u.center(send, "停止", 14, true, RED);
            } else if empty || busy {
                u.fill(send, 9, 0xeee9f7);
                u.center(send, "发送", 14, true, MUTED);
            } else {
                u.button(send, "发送", Cmd::Submit, true);
            }
        }
        let p = sc.clamp(self.pane.win.pos, px(s, self.width()), px(s, LOG_H));
        self.pane.put(u.v, p)?;
        self.feed.draw(skin, &self.avatar, feed_area, s)?;
        if self.focus {
            win::bring(self.pane.win.h);
            if !remote {
                self.input.focus();
            }
            self.focus = false;
        }
        Ok(())
    }
}

const ASK_W: i32 = 548;
const ASK_H: i32 = 424;
/// Approval and user input stay separate from the transcript. Closing always denies the request.
pub struct Question {
    body: Edit,
    answer: Option<Edit>,
    pub pane: Surface,
    request: Request,
    index: usize,
    answers: Value,
    focus: bool,
}
impl Question {
    pub fn open(request: Request, screen: Area, scale: f32) -> Result<Self> {
        let s = fit(scale, screen, ASK_W, ASK_H);
        let input = request.method == "item/tool/requestUserInput";
        let mut pane = Surface::new(
            if input {
                "白龙娘 · 等待你的选择"
            } else {
                "白龙娘 · 任务确认"
            },
            false,
        )?;
        let body = Edit::new(pane.win.h, "请求详情", true, false)?;
        let p = screen.center().offset(-px(s, ASK_W) / 2, -px(s, ASK_H) / 2);
        pane.show(p, s);
        let mut q = Self {
            body,
            answer: None,
            pane,
            request,
            index: 0,
            answers: json!({}),
            focus: true,
        };
        q.prepare()?;
        Ok(q)
    }
    fn question(&self) -> &Value {
        &self.request.params["questions"][self.index]
    }
    fn prepare(&mut self) -> Result<()> {
        self.pane.dirty = true;
        self.focus = true;
        let p = &self.request.params;
        if self.request.method == "item/tool/requestUserInput" {
            let q = self.question();
            anyhow::ensure!(
                !text(q, "id").is_empty() && !text(q, "question").is_empty(),
                "缺少问题"
            );
            let mut content = text(q, "question").to_owned();
            if let Some(options) = q["options"].as_array() {
                for (i, o) in options.iter().enumerate() {
                    content += &format!(
                        "\n\n{}. {}   {}",
                        i + 1,
                        text(o, "label"),
                        text(o, "description")
                    );
                }
            }
            self.body.set(&content);
            self.answer = Some(Edit::new(
                self.pane.win.h,
                "输入回答",
                false,
                q["isSecret"] == true,
            )?);
        } else {
            let reason = text(p, "reason");
            let cmd = text(p, "command");
            let dir = text(p, "cwd");
            let mut info = if !reason.is_empty() {
                format!("{reason}\n\n")
            } else {
                String::new()
            };
            if !dir.is_empty() {
                info += &format!("工作目录\n{dir}\n\n");
            }
            if !cmd.is_empty() {
                info += &format!("将执行以下命令\n{cmd}");
            }
            if let Some(root) = p["grantRoot"].as_str() {
                info += &format!("允许访问的目录\n{root}\n");
            }
            if info.trim().is_empty() {
                info = "没有收到完整的操作说明。请拒绝并在 Codex 中检查。".into();
            }
            self.body.set(&info);
        }
        Ok(())
    }
    pub fn draw(&mut self, skin: &mut Skin) -> Result<()> {
        if !self.pane.dirty {
            return Ok(());
        }
        let s = self.pane.z;
        let mut u = Canvas::new(skin, ASK_W, ASK_H, s, self.pane.hot);
        u.fill(area(0, 0, ASK_W, ASK_H), 0, WHITE);
        let title = if self.answer.is_some() {
            "主人，请补充一点信息"
        } else if self.request.method.contains("fileChange") {
            "允许这次文件修改吗？"
        } else {
            "允许执行这条命令吗？"
        };
        u.left(area(22, 10, 470, 40), title, 18, true, INK);
        u.close(506, 14);
        u.fill(area(20, 57, 508, 1), 0, LINE);
        let h = if self.answer.is_some() { 161 } else { 284 };
        self.body.place(area(24, 72, 504, h), s, 14);
        if let Some(answer) = &mut self.answer {
            if let Some(opts) = self.request.params["questions"][self.index]["options"].as_array() {
                for (i, _o) in opts.iter().take(6).enumerate() {
                    u.link(
                        area(20 + 84 * i as i32, 245, 73, 31),
                        &format!("选项 {}", i + 1),
                        Cmd::Option(i),
                    );
                }
            }
            u.frame(area(21, 284, 506, 70), 9, 0xd8cdea, WHITE);
            answer.place(area(33, 295, 479, 47), s, 15);
            u.button(area(286, 370, 100, 36), "取消", Cmd::Decline, false);
            u.button(area(398, 370, 128, 36), "提交回答", Cmd::Accept, true);
        } else {
            u.button(area(286, 370, 100, 36), "拒绝", Cmd::Decline, true);
            u.button(area(398, 370, 128, 36), "允许这一次", Cmd::Accept, false);
        }
        self.pane.put(u.v, self.pane.win.pos)?;
        if self.focus {
            win::bring(self.pane.win.h);
            if let Some(a) = &self.answer {
                a.focus();
            }
            self.focus = false;
        }
        Ok(())
    }
    pub fn process(&mut self, cmd: Cmd) -> Result<bool> {
        let result = match cmd {
            Cmd::Option(i) => {
                if let Some(a) = &self.answer {
                    a.set(text(&self.question()["options"][i], "label"));
                    a.focus();
                }
                return Ok(false);
            }
            Cmd::Close | Cmd::Decline => None,
            Cmd::Accept | Cmd::Submit if self.answer.is_some() => {
                let value = self.answer.as_ref().unwrap().text();
                if value.trim().is_empty() {
                    return Ok(false);
                }
                let id = text(self.question(), "id").to_owned();
                self.answers[&id] = json!({"answers":[value]});
                self.index += 1;
                if self.index < self.request.params["questions"].as_array().unwrap().len() {
                    self.prepare()?;
                    return Ok(false);
                }
                Some(json!({"answers":self.answers}))
            }
            Cmd::Accept => Some(json!({"decision":"accept"})),
            _ => return Ok(false),
        };
        let _ = self.request.response.send(result);
        Ok(true)
    }
}
