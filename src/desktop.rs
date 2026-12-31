//! Read-only observer for public Codex desktop messages and coarse tool statuses.
//! No command lines, tool output, internal reasoning or credentials are selected.
use crate::{
    chat::step_name,
    history::{History, synced, text},
};
use anyhow::{Result, bail, ensure};
use chrono::Utc;
use std::{
    collections::{HashMap, HashSet},
    env,
    ffi::{CStr, CString, c_char, c_void},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver, Sender},
    thread,
};
type DbPtr = *mut c_void;
#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "C" {
    fn sqlite3_open_v2(name: *const c_char, db: *mut DbPtr, flags: i32, vfs: *const c_char) -> i32;
    fn sqlite3_close(db: DbPtr) -> i32;
    fn sqlite3_busy_timeout(db: DbPtr, ms: i32) -> i32;
    fn sqlite3_prepare_v2(
        db: DbPtr,
        sql: *const c_char,
        bytes: i32,
        out: *mut DbPtr,
        tail: *mut *const c_char,
    ) -> i32;
    fn sqlite3_bind_text(
        stmt: DbPtr,
        index: i32,
        value: *const c_char,
        bytes: i32,
        release: Option<unsafe extern "C" fn(DbPtr)>,
    ) -> i32;
    fn sqlite3_step(stmt: DbPtr) -> i32;
    fn sqlite3_column_text(stmt: DbPtr, col: i32) -> *const c_char;
    fn sqlite3_column_count(stmt: DbPtr) -> i32;
    fn sqlite3_finalize(stmt: DbPtr) -> i32;
}
struct Db(DbPtr);
struct Statement(DbPtr);
impl Drop for Db {
    fn drop(&mut self) {
        unsafe {
            sqlite3_close(self.0);
        }
    }
}
impl Drop for Statement {
    fn drop(&mut self) {
        unsafe {
            sqlite3_finalize(self.0);
        }
    }
}
impl Db {
    fn read_only(path: &Path) -> Result<Self> {
        let name = CString::new(path.to_string_lossy().as_bytes())?;
        let mut handle = null_mut();
        // SQLITE_OPEN_READONLY. No CREATE, URI or writable flag.
        let code = unsafe { sqlite3_open_v2(name.as_ptr(), &mut handle, 1, null()) };
        ensure!(!handle.is_null(), "未读到 Codex 数据库");
        let db = Self(handle);
        ensure!(code == 0, "无法只读打开 Codex 数据库");
        unsafe {
            sqlite3_busy_timeout(db.0, 150);
        }
        Ok(db)
    }
    fn read<const N: usize>(&self, sql: &str, params: &[&str]) -> Result<Vec<[String; N]>> {
        let q = CString::new(sql)?;
        let mut p = null_mut();
        // Parameters borrowed below remain alive until the statement is finalized on return.
        unsafe {
            ensure!(
                sqlite3_prepare_v2(self.0, q.as_ptr(), -1, &mut p, null_mut()) == 0 && !p.is_null(),
                "Codex 记录格式无法识别"
            );
            let s = Statement(p);
            ensure!(sqlite3_column_count(s.0) == N as i32, "记录列数错误");
            for (i, value) in params.iter().enumerate() {
                ensure!(
                    sqlite3_bind_text(
                        s.0,
                        (i + 1) as i32,
                        value.as_ptr().cast(),
                        value.len().try_into()?,
                        None
                    ) == 0,
                    "记录参数错误"
                );
            }
            let mut rows = Vec::new();
            loop {
                match sqlite3_step(s.0) {
                    100 => rows.push(std::array::from_fn(|i| {
                        let v = sqlite3_column_text(s.0, i as i32);
                        if v.is_null() {
                            String::new()
                        } else {
                            CStr::from_ptr(v).to_string_lossy().into_owned()
                        }
                    })),
                    101 => break,
                    _ => bail!("Codex 记录暂时不可用"),
                }
            }
            Ok(rows)
        }
    }
}
pub fn home() -> Option<PathBuf> {
    if let Some(p) = env::var_os("CODEX_HOME").filter(|s| !s.is_empty()) {
        return Some(p.into());
    }
    Some(PathBuf::from(env::var_os("USERPROFILE")?).join(".codex"))
}
fn actual_id<'a>(path: &'a str, fallback: &'a str) -> &'a str {
    path.as_bytes()
        .windows(36)
        .rev()
        .find(|w| {
            w.iter().enumerate().all(|(i, c)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    *c == b'-'
                } else {
                    c.is_ascii_hexdigit()
                }
            })
        })
        .and_then(|w| std::str::from_utf8(w).ok())
        .unwrap_or(fallback)
}
#[derive(Default, Debug, PartialEq, Eq, Clone)]
pub struct Snapshot {
    pub key: String,
    pub thread: String,
    pub actual: String,
    pub cwd: String,
    pub title: String,
    pub state: String,
    pub answer: String,
    pub notes: Vec<String>,
    pub alert: String,
    pub step: String,
    pub started: i64,
}
impl Snapshot {
    pub fn active(&self) -> bool {
        matches!(
            self.state.as_str(),
            "inProgress" | "running" | "pending" | "waitingForApproval" | "waitingForInput"
        )
    }
    pub fn status(&self) -> &'static str {
        if self.active() {
            "running"
        } else {
            match self.state.as_str() {
                "completed" => "completed",
                "interrupted" => "interrupted",
                _ => "failed",
            }
        }
    }
    pub fn detail(&self) -> &str {
        if !self.active() {
            return match self.status() {
                "completed" if !self.answer.is_empty() => &self.answer,
                "completed" => "Codex 已报告完成，点「详情」查看记录。",
                "interrupted" => "任务已中断，请到 Codex 查看。",
                _ => "这次任务还没有完成，请到 Codex 查看。",
            };
        }
        if !self.alert.is_empty() {
            &self.alert
        } else if let Some(last) = self.notes.last() {
            last
        } else if !self.step.is_empty() {
            &self.step
        } else {
            "主人，我收到啦！这就开始处理。"
        }
    }
    pub fn apply(&self, h: &mut History) -> usize {
        let (i, t) = h.desktop(&self.key, &self.thread, &self.cwd, &self.title);
        let mut events = self.notes.clone();
        if !self.alert.is_empty() {
            events.push(self.alert.clone());
        }
        t["events"] = events.into();
        t["output"] = self.answer.as_str().into();
        t["result"] = self.answer.as_str().into();
        t["status"] = self.status().into();
        if matches!(self.status(), "failed" | "interrupted") {
            t["error"] = self.detail().into();
        } else {
            t.as_object_mut().unwrap().remove("error");
        }
        i
    }
}
const THREADS:&str="SELECT id,rollout_path,title,cwd FROM threads WHERE archived=0 AND updated_at>=CAST(? AS INTEGER)
    AND (thread_source='user' OR thread_source IS NULL) AND source NOT LIKE '%subagent%' ORDER BY updated_at DESC LIMIT 40";
const TURNS: &str = "SELECT turn_id,status,started_at FROM thread_turns WHERE thread_id=? ORDER BY started_at DESC LIMIT 3";
const ITEMS:&str="SELECT item_type,json_extract(item_json,'$.phase'),
    CASE WHEN item_type='agentMessage' AND (json_extract(item_json,'$.phase') IS NULL OR json_extract(item_json,'$.phase') IN ('commentary','final_answer','final')) THEN json_extract(item_json,'$.text') END,
    json_extract(item_json,'$.status'),json_extract(item_json,'$.exitCode'),
    json_array_length(item_json,'$.questions'),json_type(item_json,'$.error')
    FROM thread_items WHERE thread_id=? AND turn_id=? AND item_type IN
    ('agentMessage','commandExecution','fileChange','mcpToolCall','webSearch','imageGeneration','imageView')
    ORDER BY rollout_ordinal DESC LIMIT 200";
const ASK: &str = "主人，这一步需要你选择或确认，请到 Codex 查看。";
fn scan(
    dir: &Path,
    since: i64,
    exclude: &HashSet<String>,
    previous: &mut HashMap<String, Snapshot>,
) -> Result<Vec<Snapshot>> {
    let state = Db::read_only(&dir.join("state_5.sqlite"))?;
    let history = Db::read_only(&dir.join("thread_history_1.sqlite"))?;
    let day = Utc::now().timestamp() - 86400;
    let mut changed = vec![];
    for [logical, path, title, cwd] in state.read(THREADS, &[&day.to_string()])? {
        let id = actual_id(&path, &logical);
        if exclude.contains(&logical) || exclude.contains(id) {
            continue;
        }
        for [tid, status, ts] in history.read(TURNS, &[id])? {
            let mut started = ts.parse::<i64>().unwrap_or(0);
            if started > 10_000_000_000 {
                started /= 1000;
            }
            let key = format!("{id}:{tid}");
            let mut s = Snapshot {
                key,
                thread: logical.clone(),
                actual: id.into(),
                cwd: cwd.clone(),
                title: title.clone(),
                state: status,
                started,
                ..Default::default()
            };
            if let Some(old) = previous.get(&s.key) {
                if !old.active() && s.state == old.state && !old.answer.is_empty() {
                    continue;
                }
            } else if started < if s.active() { day } else { since } {
                continue;
            }
            for [kind, phase, msg, status, exit, questions, err] in
                history.read(ITEMS, &[id, &tid])?.into_iter().rev()
            {
                if kind == "agentMessage" {
                    if !msg.trim().is_empty() {
                        if matches!(phase.as_str(), "final" | "final_answer") {
                            s.answer = msg;
                        } else {
                            s.notes.push(msg);
                            s.alert.clear();
                        }
                    }
                    if questions.parse::<usize>().unwrap_or_default() > 0 {
                        s.alert = ASK.into();
                    }
                } else if matches!(
                    status.as_str(),
                    "waitingForApproval" | "waitingForInput" | "requiresApproval"
                ) {
                    s.alert = ASK.into();
                } else if status == "failed"
                    || !matches!(exit.as_str(), "" | "0")
                    || !matches!(err.as_str(), "" | "null")
                {
                    s.alert = "这一步遇到了问题，任务还在处理。具体原因请到 Codex 查看。".into();
                } else if matches!(status.as_str(), "inProgress" | "running") {
                    s.step = step_name(&kind).unwrap_or("正在处理").into();
                }
            }
            if matches!(s.state.as_str(), "waitingForApproval" | "waitingForInput") {
                s.alert = ASK.into();
            }
            if !s.active() {
                s.alert.clear();
            }
            if s.notes.len() > 100 {
                s.notes.drain(..s.notes.len() - 100);
            }
            if previous.get(&s.key) != Some(&s) {
                changed.push(s);
            }
        }
    }
    changed.sort_by_key(|s| s.started);
    previous.retain(|_, s| s.started >= day);
    for s in &changed {
        previous.insert(s.key.clone(), s.clone());
    }
    Ok(changed)
}
pub struct Observer {
    tx: Sender<HashSet<String>>,
    rx: Receiver<Result<Vec<Snapshot>>>,
    pending: bool,
    next: u64,
    pub active: HashSet<String>,
    pub errors: u32,
}
impl Observer {
    pub fn new(dir: PathBuf) -> Self {
        let (tx, requests) = mpsc::channel();
        let (updates, rx) = mpsc::channel();
        let start = Utc::now().timestamp();
        thread::spawn(move || {
            let mut previous = HashMap::new();
            let mut since = i64::MAX;
            while let Ok(skip) = requests.recv() {
                let result = scan(&dir, since, &skip, &mut previous);
                if result.is_ok() {
                    since = start;
                }
                if updates.send(result).is_err() {
                    break;
                }
            }
        });
        Self {
            tx,
            rx,
            pending: false,
            next: 0,
            active: HashSet::new(),
            errors: 0,
        }
    }
    pub fn poll(&mut self, h: &History, now: u64) -> Vec<Snapshot> {
        if now >= self.next && !self.pending {
            self.next = now + if self.errors > 3 { 5000 } else { 1500 };
            let skip = h
                .entries
                .iter()
                .filter(|c| !synced(c))
                .map(|c| text(c, "threadId"))
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .collect();
            self.pending = self.tx.send(skip).is_ok();
        }
        if let Ok(result) = self.rx.try_recv() {
            self.pending = false;
            if let Ok(mut rows) = result {
                self.errors = 0;
                rows.retain(|s| {
                    !h.entries.iter().any(|c| {
                        !synced(c)
                            && (text(c, "threadId") == s.thread || text(c, "threadId") == s.actual)
                    })
                });
                for s in &rows {
                    if s.active() {
                        self.active.insert(s.key.clone());
                    } else {
                        self.active.remove(&s.key);
                    }
                }
                return rows;
            }
            self.errors += 1;
        }
        vec![]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;
    #[test]
    fn thread_id_from_metadata() {
        let s = "01234567-89ab-cdef-0123-456789abcdef";
        assert_eq!(actual_id(&format!("本机-rollout-{s}.jsonl"), "other"), s);
        assert_eq!(actual_id("", "other"), "other");
    }
    #[test]
    #[ignore]
    fn live_desktop_readonly() -> Result<()> {
        let path = home().context("Codex home absent")?;
        let mut previous = HashMap::new();
        let updates = scan(&path, i64::MAX, &HashSet::new(), &mut previous)?;
        ensure!(
            updates.iter().all(|s| s.active() && !s.key.is_empty()),
            "初次读取不应重放旧任务"
        );
        let db = Db::read_only(&path.join("thread_history_1.sqlite"))?;
        db.read::<7>(ITEMS, &["unused", "unused"])?;
        println!("read-only desktop query validated (no chat text recorded)");
        Ok(())
    }
}
