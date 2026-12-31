use super::*;
impl App {
    pub(super) fn event(&mut self, e: Event, now: u64) -> Result<()> {
        if e.h == self.pet.h {
            match e.msg {
                WM_CLOSE => self.exit(),
                WM_ENDSESSION if e.w != 0 => {
                    self.quit_chats(true);
                    self.running = false;
                }
                win::PANEL => self.open_panel(now),
                win::OPEN_CHAT => self.open_chat(false, None, now),
                win::REVEAL => {
                    self.motion.cancel_move(&self.cat, now);
                    let n = self.motion.size;
                    self.motion.pos = win::work_at(pt(0, 0)).center().offset(-n / 2, -n / 2);
                    self.restore(now);
                    self.changed(now);
                }
                win::TASKBAR => {
                    self.tray.live = false;
                    self.visibility(now);
                }
                win::TRAY => match e.l as u32 {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_USER => {
                        if self.motion.manual_hide || self.motion.dock.is_some() {
                            self.restore(now)
                        }
                    }
                    WM_RBUTTONUP | WM_CONTEXTMENU => self.menu(win::cursor(), now)?,
                    _ => {}
                },
                WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
                    self.constrain();
                    self.board.dirty = true;
                    self.card.dirty = true;
                }
                WM_DPICHANGED => {
                    let z = win::scale(e.h);
                    if self.s != z {
                        self.s = z;
                        self.set_size();
                        self.changed(now);
                        let avatar =
                            self.renderer
                                .frame(&self.cat, self.cat.id("idle"), 0, self.style)?;
                        self.tray.icon(&avatar);
                    }
                }
                WM_RBUTTONUP => self.menu(e.screen, now)?,
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                    if !self.motion.visible() {
                        return Ok(());
                    }
                    self.motion.cancel_move(&self.cat, now);
                    if e.msg == WM_LBUTTONDBLCLK || self.motion.click.is_some_and(|t| now < t + 250)
                    {
                        self.motion.press = None;
                        win::release();
                        self.details(now);
                    } else {
                        self.motion.click = None;
                        self.motion.press = Some((e.screen, self.motion.pos));
                        win::capture(e.h);
                    }
                }
                WM_MOUSEMOVE => {
                    win::hand(true);
                    if let Some((from, p)) = self.motion.press {
                        if self.motion.mode != Mode::Drag && e.screen.dist(from) > px(self.s, 7) {
                            self.motion.dock = None;
                            self.dismiss();
                            self.motion.play(self.cat.id("drag"), Mode::Drag, now);
                        }
                        if self.motion.mode == Mode::Drag {
                            let d = e.screen.delta(from);
                            let n = self.motion.size;
                            self.motion.pos =
                                win::work_at(e.screen).clamp(p.offset(d.x, d.y), n, n);
                        }
                    }
                }
                WM_LBUTTONUP | WM_CAPTURECHANGED => {
                    if self.motion.press.take().is_some() {
                        if e.msg == WM_LBUTTONUP {
                            win::release();
                        }
                        self.motion.note(now);
                        if self.motion.mode == Mode::Drag {
                            let screen = self.screen();
                            if self.chats.archive.pane.open
                                || !self.motion.dock_at(screen, px(self.s, 24), now, &self.cat)
                            {
                                self.motion.play(self.cat.id("landing"), Mode::Action, now);
                            }
                            self.changed(now);
                        } else if e.msg == WM_LBUTTONUP {
                            self.motion.click = Some(now);
                        }
                    }
                }
                _ => {}
            }
        } else if e.h == self.board.win.h {
            if let Some(cmd) = self.board.event(e, true) {
                self.board.dirty = true;
                self.panel_command(cmd, e, now)?;
            }
        } else if e.h == self.card.win.h {
            if let Some(cmd) = self.card.event(e, false) {
                match cmd {
                    Cmd::Close => self.dismiss(),
                    Cmd::Refresh if !self.offline => {
                        self.quota.refresh();
                        self.quota.details();
                        self.card.dirty = true;
                        self.t.bubble_until = now + 60000;
                    }
                    Cmd::Daily => {
                        if quota::dashboard(&self.root).is_err() {
                            win::message(
                                "每日统计",
                                "请在 tools 目录中配置本机的 Codex Usage。",
                                false,
                            );
                        }
                    }
                    Cmd::Details => {
                        if let Some(Bubble::Speech { chat, .. }) = &self.balloon {
                            self.open_chat(false, *chat, now);
                        }
                    }
                    Cmd::Website => win::open_url(quota::SITE),
                    _ => {}
                }
            }
        } else {
            self.chat_event(e, now)?;
        }
        Ok(())
    }
    fn panel_command(&mut self, cmd: Cmd, e: Event, now: u64) -> Result<()> {
        match cmd {
            Cmd::Close => {
                self.board.hide();
                self.panel.clear();
            }
            Cmd::Tab(i) => {
                self.panel.tab = i;
                self.panel.start = now;
                self.board.hot = None;
            }
            Cmd::Style(j) => {
                self.panel.selected = j;
                self.panel.start = now;
            }
            Cmd::Wear => {
                self.prefs.wear(&self.cat, self.panel.selected, self.day);
                self.wear()?;
                self.changed(now);
                self.sound();
            }
            Cmd::Group(i) => {
                self.panel.group = i;
                self.panel.chosen = None;
                self.panel.start = now;
            }
            Cmd::Play(id) => {
                self.panel.chosen = Some(id);
                self.panel.start = now;
                self.action(id, now);
            }
            Cmd::Replay => {
                if let Some(id) = self.panel.chosen {
                    self.panel.start = now;
                    self.action(id, now);
                }
            }
            Cmd::Refresh if !self.offline => self.quota.refresh(),
            Cmd::Visibility => {
                if self.motion.dock.is_some() {
                    self.restore(now)
                } else {
                    self.toggle_visibility(now)
                }
            }
            Cmd::Size | Cmd::BubbleSize => {
                let frac = ((e.local.x as f32 / self.board.z - panel::SLIDE_X as f32)
                    / panel::SLIDE_W as f32)
                    .clamp(0., 1.);
                if cmd == Cmd::Size {
                    self.prefs.size = 50 + (frac * 150.).round() as u32;
                    self.set_size();
                } else {
                    self.prefs.bubble = 50 + (frac * 100.).round() as u32;
                    self.card.dirty = true;
                    if !matches!(self.balloon, Some(Bubble::Speech { direct: true, .. })) {
                        self.say("预览", "主人，这个大小看得清楚吗？♡", 3200);
                    }
                }
                self.changed(now);
            }
            Cmd::Reset => {
                self.prefs.size = 100;
                self.prefs.bubble = 100;
                self.set_size();
                self.changed(now);
            }
            Cmd::Switch(sw) => {
                let p = &mut self.prefs;
                match sw {
                    Switch::Outfit => {
                        p.auto_outfit = !p.auto_outfit;
                        p.override_day.clear();
                        self.wear()?;
                        self.panel.selected = self.style;
                    }
                    Switch::Walk => {
                        p.movement = !p.movement;
                        if !p.movement {
                            self.motion.cancel_move(&self.cat, now);
                        }
                    }
                    Switch::Sound => {
                        p.sound = !p.sound;
                        self.sound();
                    }
                    Switch::Notice => {
                        p.notices = !p.notices;
                        if !p.notices
                            && matches!(self.balloon, Some(Bubble::Speech { chat: Some(_), .. }))
                        {
                            self.dismiss();
                        }
                    }
                    Switch::Sync => p.sync = !p.sync,
                    Switch::Quota => {
                        p.weekly = !p.weekly;
                        if p.weekly && !self.offline {
                            self.quota.refresh();
                        }
                        self.strip_dirty = true;
                    }
                    Switch::Fullscreen => {
                        p.auto_hide = !p.auto_hide;
                        if !p.auto_hide {
                            self.motion.fullscreen = false;
                            self.visibility(now);
                        }
                        self.t.next_fs = 0;
                    }
                }
                self.changed(now);
            }
            Cmd::Chat | Cmd::History => self.open_chat(cmd == Cmd::History, None, now),
            Cmd::Exit => self.exit(),
            Cmd::About => win::message(
                "关于白龙娘",
                "白龙娘桌宠  1.1.0  ·  Rust 版\n\n左键互动，双击看额度，右键可直接打开聊天。\n拖到屏幕左右边缘可以贴边休息。\n最小化后单击系统托盘里的龙娘图标即可还原。\n\n原作者与素材说明见安装目录中的说明文档。",
                false,
            ),
            _ => {}
        }
        Ok(())
    }
    pub(super) fn tick(&mut self, now: u64) -> Result<()> {
        self.chat_tick(now);
        if now >= self.t.next_fs {
            self.t.next_fs = now + 300;
            let candidate = self.prefs.auto_hide && win::covers_screen();
            if self.t.candidate.0 != candidate {
                self.t.candidate = (candidate, now);
            }
            if self.motion.fullscreen != candidate
                && now >= self.t.candidate.1 + if candidate { 250 } else { 750 }
            {
                self.motion.fullscreen = candidate;
                self.visibility(now);
            }
        }
        if now >= self.t.next_date {
            self.t.next_date = now + 15000;
            let day = Local::now().date_naive();
            if day != self.day {
                self.day = day;
                self.wear()?;
                self.panel.selected = self.style;
                self.board.dirty = true;
                if matches!(self.balloon, Some(Bubble::Allowance)) {
                    self.quota.details();
                }
            }
            if !self.tray.live {
                self.tray.update(false, self.motion.fullscreen);
            }
        }
        let unix = chrono::Utc::now().timestamp();
        if self
            .quota
            .poll(!self.offline && self.prefs.weekly && self.motion.visible())
        {
            self.strip_dirty = true;
            self.board.dirty = true;
            self.card.dirty = true;
            if !self.quota.cached {
                let cache = self
                    .quota
                    .weekly()
                    .and_then(|l| serde_json::to_value(l).ok());
                if cache != self.prefs.weekly_cache {
                    self.prefs.weekly_cache = cache;
                    self.changed(now);
                }
            }
        }
        if unix != self.t.last_sec {
            self.t.last_sec = unix;
            self.strip_dirty = true;
            if matches!(self.balloon, Some(Bubble::Allowance)) {
                self.card.dirty = true;
            }
        }
        if self.t.bubble_until != 0 && now >= self.t.bubble_until {
            self.dismiss();
        }
        if self.motion.click.is_some_and(|t| now >= t + 250) {
            self.motion.click = None;
            if self.motion.dock.is_some() {
                self.motion.undock(now);
                self.board.dirty = true;
            } else if let Some(id) = random_id(
                self.cat
                    .group(0)
                    .chain(self.cat.group(1))
                    .filter(|&i| i != self.motion.clip),
            ) {
                self.action(id, now);
            }
        }
        if self.motion.visible() {
            let interactive = self.board.open || self.card.open || self.chats.archive.pane.open;
            let limits = self.screen();
            self.motion
                .tick(&self.cat, now, limits, interactive, self.prefs.movement);
        }
        if self.t.save_at.is_some_and(|t| now >= t) {
            self.save();
        }
        self.draw_pet(now)?;
        self.draw_panel(now)?;
        self.chat_paint()?;
        self.draw_cards(unix)?;
        Ok(())
    }
}
