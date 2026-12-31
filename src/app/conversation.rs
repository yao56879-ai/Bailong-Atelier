use super::*;
use crate::{
    chat::{Job, Update},
    desktop::{Observer, home},
    history::{History, text},
    preview::summary,
    rpc,
    talk_ui::{Archive, LOG_H, Question},
};
use serde_json::Value;
use std::{collections::VecDeque, path::Path, sync::mpsc::TryRecvError};
use tiny_skia::Pixmap;

struct Notice {
    id: usize,
    label: &'static str,
    body: String,
    done: bool,
    success: bool,
}
pub(super) struct Chats {
    storage: Option<History>,
    job: Option<Job>,
    pub archive: Archive,
    question: Option<Question>,
    watcher: Option<Observer>,
    queue: VecDeque<Notice>,
    status: &'static str,
    next_save: u64,
    next_notice: u64,
    next_progress: u64,
    save_error: bool,
    isolated: bool,
}
impl Chats {
    pub(super) fn new(dir: &Path, avatar: &Pixmap, isolated: bool) -> Result<Self> {
        let storage = History::open(dir, isolated).ok();
        let archive = Archive::new(avatar)?;
        if let Some(h) = &storage {
            archive.input.set(h.current_draft());
        }
        Ok(Self {
            storage,
            job: None,
            archive,
            question: None,
            watcher: None,
            queue: VecDeque::new(),
            status: "",
            next_save: 0,
            next_notice: 0,
            next_progress: 0,
            save_error: false,
            isolated,
        })
    }
    pub(super) fn busy(&self) -> bool {
        self.job.is_some()
    }
    fn edited(&mut self) {
        self.archive.pane.dirty = true;
        self.archive.text_changed = true;
    }
    fn notice(&mut self, body: &'static str) {
        self.status = body;
        self.archive.pane.dirty = true;
    }
    fn save(&mut self) {
        let Some(h) = self.storage.as_mut() else {
            return;
        };
        if !h.dirty {
            return;
        }
        if h.save().is_err() {
            self.notice("记录未保存，请检查数据目录");
            if !self.save_error {
                self.save_error = true;
                win::message(
                    "白龙娘 · 记录未保存",
                    "本机的历史文件不可写，或被其他窗口改过。桌宠已停止覆盖，请保留当前窗口并检查数据目录。",
                    true,
                );
            }
        } else {
            self.save_error = false;
        }
    }
}
impl App {
    fn history_ok(&self) -> bool {
        if self.chats.storage.is_none() {
            win::message(
                "白龙娘 · 历史对话",
                "历史文件无法读取或无法备份。为保护已有内容，本次没有写入对话。请检查本机数据目录后重启桌宠。",
                true,
            );
            return false;
        }
        true
    }
    pub(super) fn open_chat(&mut self, drawer: bool, which: Option<usize>, now: u64) {
        if !self.history_ok() {
            return;
        }
        self.board.hide();
        self.panel.clear();
        self.restore(now);
        self.motion.cancel_move(&self.cat, now);
        self.dismiss();
        let sc = self.screen();
        let pet = self.motion.bounds();
        let h = self.chats.storage.as_mut().unwrap();
        let a = &mut self.chats.archive;
        let previous = h.selected();
        // Reading a notification never changes the conversation used by the editor.
        if let Some(i) = which.filter(|i| *i < h.entries.len()) {
            if h.active != Some(i) {
                h.stash(&a.input.text());
            }
            h.select(i);
            if h.viewing.is_none() && previous != Some(i) {
                a.input.set(h.current_draft());
            }
        } else {
            h.viewing = None;
        }
        let was_open = a.pane.open;
        if !was_open || drawer {
            a.set_drawer(drawer);
        }
        if previous != h.selected() || !was_open || drawer {
            a.select(h);
        }
        if !was_open {
            let w = a.width();
            let z = fit(self.s, sc, w, LOG_H);
            let p = sc.adjacent(pet, px(z, w), px(z, LOG_H), px(z, 12), &[]);
            a.pane.show(p, z);
        }
        a.focus = true;
        a.pane.dirty = true;
        if !self.chats.busy() {
            self.chats.notice("");
        }
        self.chats.save();
        self.board.dirty = true;
    }
    fn submit(&mut self, now: u64) {
        if self.chats.job.is_some() {
            return;
        }
        let value = self.chats.archive.input.text();
        let prompt = value.trim();
        if prompt.is_empty() {
            return;
        }
        if self.offline || rpc::codex().is_err() {
            self.chats.notice("未发送，请检查本机 Codex");
            self.say(
                "未发送",
                "请确认 Codex 已安装，并用联网模式打开龙娘。消息还在输入框里。",
                9000,
            );
            return;
        }
        let Some(h) = self.chats.storage.as_mut() else {
            return;
        };
        if h.viewing.is_some() {
            return;
        }
        let Ok((id, cwd)) = h.prepare() else {
            self.chats.notice("请重新选择任务文件夹");
            self.say("未发送", "任务文件夹不可用，原消息已保留。", 9000);
            return;
        };
        let existing = text(&h.entries[id], "threadId").to_owned();
        if existing.is_empty()
            && h.entries[id]["turns"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["status"] == "completed")
        {
            self.chats.notice("原对话缺少连接标识，未发送");
            self.say(
                "未发送",
                "原对话缺少连接标识，已保留消息。可手动新建对话。",
                9000,
            );
            return;
        }
        if h.begin(id, prompt).is_err() {
            self.chats.notice("记录无法保存，未发送");
            self.say("未发送", "请检查对话目录，原消息保留在输入框中。", 9000);
            return;
        }
        self.chats.archive.input.set("");
        self.chats.archive.input.focus();
        self.chats.job = Some(Job::start(id, cwd, existing, prompt.to_owned()));
        self.chats.archive.select(h);
        self.chats.notice("正在等回复…");
        self.chats.next_progress = now + 2200;
        self.motion.task_change(true, &self.cat, now);
        self.reply(id, "白龙娘", "主人，我收到啦！", true, 4800);
    }
    fn reply(&mut self, id: usize, label: &str, msg: &str, direct: bool, ms: u64) {
        if !self.prefs.notices {
            return;
        }
        if !self.motion.visible() {
            return;
        }
        self.show_bubble(
            Bubble::Speech {
                title: label.into(),
                body: summary(msg),
                chat: Some(id),
                direct,
            },
            ms,
        );
    }
    pub(super) fn chat_event(&mut self, e: Event, now: u64) -> Result<()> {
        if let Some(q) = self.chats.question.as_mut()
            && e.h == q.pane.win.h
        {
            let input = if e.msg == win::SUBMIT {
                Some(Cmd::Submit)
            } else {
                q.pane.event(e, true)
            };
            if let Some(cmd) = input
                && q.process(cmd).unwrap_or(true)
            {
                self.chats.question = None;
                self.chats.notice("正在等回复…");
            }
            return Ok(());
        }
        let a = &mut self.chats.archive;
        if e.h == a.feed.pane.win.h {
            let before = a.feed.behind();
            a.feed.event(e);
            if a.feed.behind() != before {
                a.pane.dirty = true;
            }
            return Ok(());
        }
        if e.h != a.pane.win.h {
            return Ok(());
        }
        let Some(h) = self.chats.storage.as_mut() else {
            return Ok(());
        };
        if e.msg == WM_COMMAND
            && (e.w >> 16) as u32 == EN_CHANGE
            && e.l as usize == a.input.h as usize
        {
            a.pane.dirty = true;
            return Ok(());
        }
        if !a.pane.open {
            return Ok(());
        }
        let busy = self.chats.job.is_some();
        let cmd = match e.msg {
            win::SUBMIT if !busy && h.viewing.is_none() => Some(Cmd::Submit),
            win::FOLDER => Some(Cmd::Folder),
            win::NEW_CHAT => Some(Cmd::New),
            win::DRAWER => Some(Cmd::Drawer),
            win::PAGE => {
                a.feed.shift(if e.w == 33 { -284 } else { 284 });
                a.pane.dirty = true;
                None
            }
            WM_MOUSEWHEEL if !a.drawer || e.local.x >= px(a.pane.z, 225) => {
                a.feed.shift(if (e.w >> 16) as i16 > 0 { -66 } else { 66 });
                a.pane.dirty = true;
                None
            }
            _ => a.pane.event(e, true),
        };
        let Some(cmd) = cmd else {
            return Ok(());
        };
        match cmd {
            Cmd::Close => {
                h.stash(&a.input.text());
                h.viewing = None;
                a.pane.hide();
                self.board.dirty = true;
                self.chats.save();
            }
            Cmd::Drawer => {
                a.set_drawer(!a.drawer);
                a.focus = true;
            }
            Cmd::ListSync(tasks) => a.set_list(tasks),
            Cmd::Scroll(n) => a.scroll(n, h),
            Cmd::Latest => {
                a.feed.latest();
                a.pane.dirty = true;
                a.input.focus();
            }
            Cmd::Activity => {
                a.expanded = !a.expanded;
                a.text_changed = true;
                a.pane.dirty = true;
            }
            Cmd::ReturnChat => {
                h.viewing = None;
                a.select(h);
                self.chats.notice(if busy { "正在回复…" } else { "" });
            }
            Cmd::ChatAt(i) if i < h.entries.len() => {
                h.stash(&a.input.text());
                h.select(i);
                if h.viewing.is_none() {
                    a.input.set(h.current_draft());
                }
                a.select(h);
                self.chats.notice(if busy { "正在回复…" } else { "" });
                self.chats.save();
            }
            Cmd::New | Cmd::Folder => {
                if busy {
                    self.say("正在回复", "请先等这次回复结束，或点「停止」。", 4800);
                    return Ok(());
                }
                h.stash(&a.input.text());
                if cmd == Cmd::Folder {
                    if h.viewing.is_some() {
                        return Ok(());
                    }
                    let Some(f) = win::directory(e.h) else {
                        return Ok(());
                    };
                    h.choose_folder(f);
                } else {
                    let blank = h.active.is_some_and(|i| {
                        h.entries[i]["turns"].as_array().unwrap().is_empty()
                            && h.current_draft().is_empty()
                    });
                    if !blank || h.viewing.is_some() {
                        h.open_new(None);
                    }
                    a.input.set(h.current_draft());
                }
                a.select(h);
                self.chats.notice("");
                self.chats.save();
            }
            Cmd::Recover if !busy && a.input.text().trim().is_empty() && h.viewing.is_none() => {
                if let Some(msg) = h.recover() {
                    a.input.set(msg);
                    a.input.focus();
                }
            }
            Cmd::Submit if h.viewing.is_none() => {
                if let Some(job) = self.chats.job.as_ref() {
                    if Some(job.id) == h.active && e.msg != win::SUBMIT {
                        job.stop();
                        self.chats.question = None;
                        self.chats.notice("正在停止…");
                    }
                } else {
                    self.submit(now);
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn chat_paint(&mut self) -> Result<()> {
        let a = &mut self.chats.archive;
        if a.pane.open && !self.motion.visible() {
            a.pane.win.hide();
            a.pane.dirty = true;
            a.feed.pane.dirty = true;
        } else if let Some(h) = self.chats.storage.as_ref() {
            a.draw(
                &mut self.skin,
                h,
                self.chats.job.as_ref().map(|j| j.id),
                self.chats.status,
            )?;
        }
        if let Some(q) = &mut self.chats.question {
            q.draw(&mut self.skin)?;
        }
        Ok(())
    }
}

impl App {
    fn handle_reply(&mut self, u: Update, now: u64) {
        let Some(job) = self.chats.job.as_ref() else {
            return;
        };
        let id = job.id;
        let Some(h) = self.chats.storage.as_mut() else {
            return;
        };
        let selected = h.selected() == Some(id);
        match u {
            Update::Thread(thread) => {
                h.entries[id]["threadId"] = thread.into();
                h.dirty = true;
                self.chats.save();
            }
            Update::Output(out) => {
                h.updating(id)["output"] = out.into();
                if selected {
                    self.chats.edited();
                }
                self.chats.notice("白龙娘正在回复…");
            }
            Update::Progress(info) => {
                let events = h.updating(id)["events"].as_array_mut().unwrap();
                if events.last().and_then(Value::as_str) != Some(info) {
                    events.push(info.into());
                    if events.len() > 250 {
                        events.remove(0);
                    }
                    if selected {
                        self.chats.edited();
                    }
                    self.chats.notice(info);
                    if now >= self.chats.next_progress
                        && !matches!(self.balloon, Some(Bubble::Allowance))
                    {
                        self.chats.next_progress = now + 6000;
                        self.reply(id, "正在处理", info, true, 5000);
                    }
                }
            }
            Update::Request(q) => {
                if !rpc::stopped(&job.stop) {
                    self.chats.question = Question::open(q, self.screen(), self.s).ok();
                    self.chats.notice(if self.chats.question.is_some() {
                        "等待你的确认"
                    } else {
                        "无法显示请求，已拒绝"
                    });
                }
            }
            Update::Done(answer, transcript) => {
                let t = h.updating(id);
                t["status"] = "completed".into();
                t["answeredAt"] = crate::data::stamp().into();
                t["result"] = answer.as_str().into();
                t["output"] = transcript.into();
                self.finish_job("");
                self.motion.task_change(false, &self.cat, now);
                self.celebrate(now);
                self.reply(id, "白龙娘", &answer, true, 20000);
            }
            Update::Failed(reason, cancelled) => {
                let active = h.active == Some(id);
                let t = h.updating(id);
                t["error"] = reason.into();
                t["status"] = if cancelled { "interrupted" } else { "failed" }.into();
                let editor = &self.chats.archive.input;
                let restored = !cancelled && active && editor.text().is_empty();
                if restored {
                    editor.set(text(t, "prompt"));
                }
                self.finish_job(if cancelled {
                    "已停止"
                } else if restored {
                    "未回复，原文已保留"
                } else {
                    "未收到回复，请查看消息"
                });
                self.reply(
                    id,
                    if cancelled {
                        "已停止"
                    } else {
                        "这次没收到回复"
                    },
                    reason,
                    true,
                    18000,
                );
            }
        }
    }
    fn celebrate(&mut self, now: u64) {
        if self.motion.visible() && self.motion.press.is_none() && self.motion.dock.is_none() {
            self.motion.play(self.cat.id("18"), Mode::Action, now);
            self.sound();
        }
    }
    fn finish_job(&mut self, status: &'static str) {
        self.chats.question = None;
        self.chats.job = None;
        self.chats.edited();
        self.chats.notice(status);
        self.chats.save();
    }
    fn desktop_tick(&mut self, now: u64) {
        if self.offline || !self.prefs.sync {
            self.chats.watcher = None;
            self.chats.queue.clear();
            return;
        }
        let Some(h) = self.chats.storage.as_mut() else {
            return;
        };
        if self.chats.watcher.is_none() {
            let dir = if self.chats.isolated {
                std::env::var_os("BAILONG_SYNC_FIXTURE").map(PathBuf::from)
            } else {
                home()
            };
            self.chats.watcher = dir.map(Observer::new);
        }
        let Some(w) = self.chats.watcher.as_mut() else {
            return;
        };
        let rows = w.poll(h, now);
        if w.errors == 10 && !w.active.is_empty() {
            w.errors += 1;
            self.chats.notice("同步暂时不可用，请到 Codex 查看");
            return;
        }
        for snapshot in rows {
            let i = snapshot.apply(h);
            self.chats.archive.pane.dirty = true;
            if h.selected() == Some(i) {
                self.chats.archive.text_changed = true;
            }
            let t = &mut h.entries[i]["turns"][0];
            let msg = summary(snapshot.detail());
            if t["rustNotice"] == msg {
                continue;
            }
            t["rustNotice"] = msg.as_str().into();
            self.chats.queue.retain(|n| n.id != i);
            if !self.prefs.notices {
                continue;
            }
            let label = match snapshot.status() {
                "completed" => "白龙娘",
                "running" if snapshot.alert.is_empty() => "正在处理",
                "running" => "需要你看看",
                _ => "任务未完成",
            };
            let note = Notice {
                id: i,
                label,
                body: msg,
                done: !snapshot.active(),
                success: snapshot.status() == "completed",
            };
            if note.done {
                self.chats.queue.push_front(note);
            } else {
                self.chats.queue.push_back(note);
            }
        }
        if !self.prefs.notices {
            self.chats.queue.clear();
        }
        if self.motion.visible()
            && !self.chats.busy()
            && !matches!(
                self.balloon,
                Some(Bubble::Allowance | Bubble::Speech { direct: true, .. })
            )
            && (now >= self.chats.next_notice
                || self.chats.queue.front().is_some_and(|n| n.done)
                    && self.chats.next_notice <= now + 3000)
            && let Some(n) = self.chats.queue.pop_front()
        {
            let duration = if n.done { 17000 } else { 6200 };
            if n.success {
                self.celebrate(now);
            }
            self.reply(n.id, n.label, &n.body, false, duration);
            self.chats.next_notice = now + duration;
        }
    }
    pub(super) fn chat_tick(&mut self, now: u64) {
        while let Some(job) = &self.chats.job {
            let update = match job.rx.try_recv() {
                Ok(u) => u,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    Update::Failed("连接已中断，未确认任务完成。", false)
                }
            };
            self.handle_reply(update, now);
        }
        self.desktop_tick(now);
        let working = self.chats.busy()
            || self
                .chats
                .watcher
                .as_ref()
                .is_some_and(|w| !w.active.is_empty());
        self.motion.task_change(working, &self.cat, now);
        if now >= self.chats.next_save {
            self.chats.next_save = now + 1000;
            self.chats.save();
        }
    }
    pub(super) fn quit_chats(&mut self, session_ending: bool) -> bool {
        if let Some(job) = self.chats.job.as_ref() {
            if !session_ending
                && !win::confirm(
                    self.pet.h,
                    "退出桌宠",
                    "对话还在进行。要停止当前对话并退出桌宠吗？",
                )
            {
                return false;
            }
            job.stop();
            if let Some(h) = self.chats.storage.as_mut() {
                let turn = h.updating(job.id);
                turn["status"] = "interrupted".into();
                turn["error"] = "程序退出，任务未确认完成。".into();
            }
            self.chats.question = None;
            self.chats.job = None;
        }
        if let Some(h) = self.chats.storage.as_mut() {
            h.viewing = None;
            h.stash(&self.chats.archive.input.text());
        }
        self.chats.save();
        true
    }
}
