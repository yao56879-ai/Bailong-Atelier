//! Keep the established conversations.json schema, including unrecognized fields from older builds.
use crate::data::{stage_json, stamp};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

pub fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}
pub fn synced(v: &Value) -> bool {
    v["desktopSync"] == true
}
pub fn last(v: &Value) -> Option<&Value> {
    v["turns"].as_array()?.last()
}
pub fn status(t: &Value) -> &'static str {
    match text(t, "status") {
        "running" => "进行中",
        "completed" => "已完成",
        "interrupted" => "已停止",
        "failed" => "未完成",
        _ => "对话",
    }
}
fn draft(cwd: &Path, chosen: bool) -> Value {
    let mut v = json!({"id":format!("{:032x}",fastrand::u128(..)),"title":"新的对话","created":stamp(),
        "cwd":cwd,"threadId":null,"turns":[],"mode":"work"});
    if chosen {
        v["folderChosen"] = true.into()
    }
    v
}
pub struct History {
    pub entries: Vec<Value>,
    pub active: Option<usize>,
    pub viewing: Option<usize>,
    pub default_dir: PathBuf,
    pub dirty: bool,
    path: PathBuf,
    previous: Option<(SystemTime, u64)>,
}
fn fingerprint(path: &Path) -> Result<Option<(SystemTime, u64)>> {
    if !path.try_exists()? {
        return Ok(None);
    }
    let meta = fs::metadata(path)?;
    Ok(Some((meta.modified()?, meta.len())))
}
impl History {
    pub fn open(dir: &Path, isolated: bool) -> Result<Self> {
        let path = dir.join("conversations.json");
        let previous = fingerprint(&path)?;
        // First launch may import legacy records. Leave the original file untouched.
        let legacy = dir.parent().map(|d| d.join("conversations.json"));
        let import = !isolated
            && previous.is_none()
            && legacy
                .as_ref()
                .map(|p| p.try_exists())
                .transpose()?
                .unwrap_or(false);
        let mut entries: Vec<Value> = if previous.is_some() || import {
            let source = if import {
                legacy.as_ref().unwrap()
            } else {
                &path
            };
            let buf = fs::read(source)?;
            let v: Vec<Value> = serde_json::from_slice(&buf)?;
            ensure!(
                v.iter().all(|c| c.is_object()
                    && c["turns"]
                        .as_array()
                        .is_some_and(|a| a.iter().all(Value::is_object))),
                "历史结构异常"
            );
            let backup = dir.join("conversations.before-rust.json");
            if isolated && !backup.try_exists()? {
                use std::io::Write;
                let mut f = fs::File::create_new(&backup)?;
                f.write_all(&buf)?;
                f.sync_all()?;
            }
            v
        } else {
            vec![]
        };
        let mut dirty = import;
        for chat in &mut entries {
            for turn in chat["turns"].as_array_mut().unwrap() {
                if turn["status"] == "running" {
                    turn["status"] = "interrupted".into();
                    turn["error"] = "上次桌宠退出时未确认任务完成。".into();
                    dirty = true;
                }
            }
        }
        // Only an explicit selection moves the resume point. Legacy files have no marker.
        let active = entries
            .iter()
            .position(|c| !synced(c) && c["rustActive"] == true)
            .or_else(|| {
                entries.iter().rposition(|c| !synced(c)).filter(|&i| {
                    let c = &entries[i];
                    !text(c, "cwd").is_empty()
                        && (!text(c, "threadId").is_empty()
                            || last(c).is_some()
                            || c["folderChosen"] == true
                            || !entries
                                .iter()
                                .any(|old| synced(old) && old["cwd"] == c["cwd"]))
                })
            });
        Ok(Self {
            path,
            entries,
            previous,
            dirty,
            active,
            viewing: None,
            default_dir: dir.join("任务文件"),
        })
    }
    pub fn save(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        ensure!(
            self.previous == fingerprint(&self.path)?,
            "历史文件已被其他程序修改，未覆盖"
        );
        let stage = stage_json(&self.path, &self.entries)?;
        // A reader without FILE_SHARE_DELETE can briefly block replacement on Windows.
        // Recheck the version after staging and on each retry to preserve other edits.
        for attempt in 0..=4 {
            ensure!(
                self.previous == fingerprint(&self.path)?,
                "历史文件已被其他程序修改，未覆盖"
            );
            match fs::rename(&stage, &self.path) {
                Ok(()) => break,
                Err(e) if matches!(e.raw_os_error(), Some(5 | 32)) && attempt < 4 => {
                    std::thread::sleep(std::time::Duration::from_millis(12));
                }
                Err(e) => return Err(e.into()),
            }
        }
        self.previous = fingerprint(&self.path)?;
        self.dirty = false;
        Ok(())
    }
    pub fn selected(&self) -> Option<usize> {
        self.viewing.or(self.active)
    }
    pub fn select(&mut self, i: usize) {
        if synced(&self.entries[i]) {
            self.viewing = Some(i)
        } else {
            if self.entries[i]["rustActive"] != true {
                if let Some(old) = self.active {
                    self.entries[old]
                        .as_object_mut()
                        .unwrap()
                        .remove("rustActive");
                }
                self.entries[i]["rustActive"] = true.into();
                self.dirty = true;
            }
            self.active = Some(i);
            self.viewing = None
        }
    }
    pub fn open_new(&mut self, folder: Option<PathBuf>) -> usize {
        let mut cwd = self.default_dir.clone();
        let mut chosen = false;
        if let Some(p) = folder {
            cwd = p;
            chosen = true;
        } else if self.viewing.is_none()
            && let Some(i) = self.active
        {
            cwd = PathBuf::from(text(&self.entries[i], "cwd"));
            chosen = self.entries[i]["folderChosen"] == true;
        }
        let i = self.entries.len();
        self.entries.push(draft(&cwd, chosen));
        self.select(i);
        self.dirty = true;
        i
    }
    pub fn current_draft(&self) -> &str {
        self.active
            .map(|i| text(&self.entries[i], "rustDraft"))
            .unwrap_or_default()
    }
    pub fn stash(&mut self, value: &str) {
        if self.viewing.is_some() || self.current_draft() == value {
            return;
        }
        let i = self.active.unwrap_or_else(|| self.open_new(None));
        if value.is_empty() {
            self.entries[i].as_object_mut().unwrap().remove("rustDraft");
        } else {
            self.entries[i]["rustDraft"] = value.into();
        }
        self.dirty = true;
    }
    pub fn choose_folder(&mut self, folder: PathBuf) {
        let i = self.active.unwrap_or_else(|| self.open_new(None));
        self.entries[i]["cwd"] = json!(folder);
        self.entries[i]["folderChosen"] = true.into();
        self.dirty = true;
    }
    pub fn prepare(&mut self) -> Result<(usize, PathBuf)> {
        ensure!(self.viewing.is_none(), "同步记录只读");
        let i = self.active.unwrap_or_else(|| self.open_new(None));
        self.select(i);
        let cwd = PathBuf::from(text(&self.entries[i], "cwd"));
        ensure!(cwd.is_absolute(), "未指定任务目录");
        if cwd == self.default_dir {
            fs::create_dir_all(&cwd)?;
        }
        ensure!(cwd.is_dir(), "任务目录不存在");
        Ok((i, cwd))
    }
    pub fn begin(&mut self, i: usize, prompt: &str) -> Result<()> {
        let chat = &mut self.entries[i];
        ensure!(!synced(chat), "同步记录只读");
        let label = chat["title"].clone();
        let unsent = chat.as_object_mut().unwrap().remove("rustDraft");
        if last(chat).is_none() {
            chat["title"] = prompt
                .replace(['\n', '\r'], " ")
                .chars()
                .take(28)
                .collect::<String>()
                .into();
        }
        chat["turns"].as_array_mut().unwrap().push(json!({"prompt":prompt,"created":stamp(),"status":"running","output":"","result":"","events":[]}));
        self.dirty = true;
        if let Err(e) = self.save() {
            let chat = &mut self.entries[i];
            chat["turns"].as_array_mut().unwrap().pop();
            chat["title"] = label;
            if let Some(draft) = unsent {
                chat["rustDraft"] = draft;
            }
            return Err(e);
        }
        Ok(())
    }
    pub fn updating(&mut self, i: usize) -> &mut Value {
        self.dirty = true;
        self.entries[i]["turns"]
            .as_array_mut()
            .unwrap()
            .last_mut()
            .expect("a reply always owns a turn")
    }
    pub fn recover(&self) -> Option<&str> {
        let c = &self.entries[self.selected()?];
        let t = last(c)?;
        if synced(c) && c["turns"].as_array()?.len() == 1 {
            return None;
        }
        matches!(text(t, "status"), "failed" | "interrupted")
            .then(|| text(t, "prompt"))
            .filter(|s| !s.is_empty())
    }
    pub fn desktop(
        &mut self,
        key: &str,
        thread: &str,
        folder: &str,
        title: &str,
    ) -> (usize, &mut Value) {
        let i = self
            .entries
            .iter()
            .position(|c| synced(c) && c["desktopTurnKey"] == key)
            .unwrap_or_else(|| {
                let mut c = draft(Path::new(folder), false);
                c["desktopSync"] = true.into();
                c["desktopTurnKey"] = key.into();
                self.entries.push(c);
                self.entries.len() - 1
            });
        let c = &mut self.entries[i];
        c["threadId"] = thread.into();
        c["title"] = format!("Codex同步 · {}", title.chars().take(45).collect::<String>()).into();
        let turns = c["turns"].as_array_mut().unwrap();
        if turns.is_empty() {
            turns.push(
                json!({"prompt":format!("来自 Codex：{title}"),"created":stamp(),"events":[]}),
            );
        }
        self.dirty = true;
        (i, &mut turns[0])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::write_json;
    #[test]
    fn save_survives_a_short_read_lock() -> Result<()> {
        use std::os::windows::fs::OpenOptionsExt;
        let root = std::env::temp_dir().join(format!("读取-{}", fastrand::u64(..)));
        let mut h = History::open(&root, true)?;
        h.stash("草稿");
        h.save()?;
        let guard = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&h.path)?;
        h.stash("更新草稿");
        let reader = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(20));
            drop(guard);
        });
        h.save()?;
        reader.join().unwrap();
        assert_eq!(History::open(&root, true)?.current_draft(), "更新草稿");
        Ok(())
    }
    #[test]
    fn first_open_copies_without_replacing_original() -> Result<()> {
        let p = std::env::temp_dir().join(format!("双版本-{}", fastrand::u64(..)));
        let native = p.join("Rust");
        let original = p.join("conversations.json");
        let mut source = draft(&p, true);
        source["tag"] = "original".into();
        write_json(&original, &vec![source])?;
        let before = fs::read(&original)?;
        let mut h = History::open(&native, false)?;
        assert_eq!(h.entries[0]["tag"], "original");
        h.entries[0]["tag"] = "Rust".into();
        h.save()?;
        assert_eq!(fs::read(&original)?, before);
        assert_eq!(History::open(&native, false)?.entries[0]["tag"], "Rust");
        Ok(())
    }
    #[test]
    fn preserves_legacy_history_and_sync_boundaries() -> Result<()> {
        let p = std::env::temp_dir().join(format!("对话-{}", fastrand::u64(..)));
        let file = p.join("conversations.json");
        let mut local = draft(&p, false);
        local["extra"] = 17.into();
        let mut sync = draft(&p, false);
        sync["desktopSync"] = true.into();
        sync["desktopTurnKey"] = "a:b".into();
        sync["turns"] = json!([{"status":"running"},{"prompt":"旧消息","status":"completed"}]);
        let old = json!([sync, local]);
        write_json(&file, &old)?;
        let mut h = History::open(&p, true)?;
        assert_eq!(h.active, None);
        h.select(0);
        assert!(h.begin(0, "不应写入").is_err());
        assert!(h.prepare().is_err());
        assert_eq!(h.entries.len(), 2);
        h.open_new(None);
        let (i, dir) = h.prepare()?;
        assert_eq!(i, 2);
        assert_eq!(dir, p.join("任务文件"));
        h.begin(i, "一条消息")?;
        h.updating(i)["status"] = "failed".into();
        assert_eq!(h.recover(), Some("一条消息"));
        h.desktop("a:b", "a", "c", "同步").1["status"] = "completed".into();
        h.save()?;
        assert_eq!(h.entries[0]["turns"][1], old[0]["turns"][1]);
        assert_eq!(h.entries[1]["extra"], 17);
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(p.join("conversations.before-rust.json"))?)?,
            old
        );
        fs::write(&file, b"{")?;
        h.dirty = true;
        assert!(h.save().is_err());
        assert!(History::open(&p, true).is_err());
        assert_eq!(fs::read(&file)?, b"{");
        Ok(())
    }

    #[test]
    fn manual_drafts_stay_in_their_own_thread() -> Result<()> {
        let root = std::env::temp_dir().join(format!("草稿-{}", fastrand::u64(..)));
        let mut h = History::open(&root, true)?;
        h.stash("第一条草稿");
        h.entries[0]["threadId"] = "original".into();
        h.open_new(None);
        assert_eq!(h.current_draft(), "");
        h.stash("另一份");
        h.select(0);
        h.choose_folder(std::env::temp_dir());
        h.save()?;
        let mut h = History::open(&root, true)?;
        assert_eq!(h.current_draft(), "第一条草稿");
        let (i, cwd) = h.prepare()?;
        assert_eq!(cwd, std::env::temp_dir());
        assert_eq!(h.entries[i]["threadId"], "original");
        h.begin(i, "第一条草稿")?;
        assert_eq!(h.current_draft(), "");
        h.select(1);
        assert_eq!(h.current_draft(), "另一份");
        Ok(())
    }
    #[test]
    fn resume_selected_chat_even_when_newer_records_exist() -> Result<()> {
        let root = std::env::temp_dir().join(format!("续聊-{}", fastrand::u64(..)));
        let mut h = History::open(&root, true)?;
        let first = h.open_new(None);
        h.begin(first, "早些时候")?;
        h.updating(first)["status"] = "completed".into();
        h.entries[first]["threadId"] = "local-A".into();
        let other = h.open_new(None);
        h.entries[other]["threadId"] = "local-B".into();
        h.select(first);
        let (sync, turn) = h.desktop("separate:1", "external", "unused", "同步事件");
        turn["status"] = "completed".into();
        h.select(sync);
        h.save()?;
        let h = History::open(&root, true)?;
        assert_eq!(h.active, Some(first));
        assert_eq!(h.selected(), Some(first));
        assert_eq!(h.entries[first]["threadId"], "local-A");
        Ok(())
    }
}
