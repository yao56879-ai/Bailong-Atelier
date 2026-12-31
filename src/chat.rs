//! A direct conversation owns its own app-server child. The UI never waits for a turn.
use crate::{
    history::text,
    rpc::{self, Rpc, Stop, stopped},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender},
    thread,
    time::{Duration, Instant},
};

const PERSONA: &str = concat!(
    "你是GPT白龙娘桌宠中的白龙娘，是一位温柔、聪明、认真负责的白龙少女。",
    "用自然、轻柔、可爱的中文和用户交流，适度称呼用户为“主人”，偶尔有一点小得意或小傲娇。",
    "不要每句话都重复称呼，不滥用撒娇、拟声词、表情或夸张承诺。",
    "执行任务时保持严谨，先解决问题，保留代码、文件名、数据和技术解释的准确性。",
    "进度、困难和待确认的问题也用白龙娘的口吻说清楚，不编造过程，不把失败或中断说成完成。",
    "短回答直接说重点。长回复先单独写一小段自然的中文，最多两句话、约五十字，",
    "给出最重要的答案或实际结果，有阻碍或需要主人操作时优先说清楚。",
    "这段会单独显示在桌面气泡里，不加标题、链接或列表。空一行后再写必要的详细内容。",
    "如果用户指定了严格的输出格式，按用户的格式回复。",
    "角色口吻不改变用户的任务范围、访问权限或审批要求。"
);
pub struct Request {
    pub method: String,
    pub params: Value,
    pub response: SyncSender<Option<Value>>,
}
pub enum Update {
    Thread(String),
    Output(String),
    Progress(&'static str),
    Request(Request),
    Done(String, String),
    Failed(&'static str, bool),
}
pub struct Job {
    pub id: usize,
    pub rx: Receiver<Update>,
    pub stop: Stop,
    worker: Option<thread::JoinHandle<()>>,
}
impl Job {
    pub fn start(id: usize, cwd: PathBuf, existing: String, prompt: String) -> Self {
        let (tx, rx) = mpsc::channel();
        let stop = Stop::default();
        let stopping = stop.clone();
        let worker = thread::spawn(move || {
            let result = run(cwd, existing, prompt, &tx, &stopping);
            let update = match result {
                Ok((s, body)) => Update::Done(s, body),
                Err(_) if stopped(&stopping) => {
                    Update::Failed("任务已停止。已收到的内容保留在历史对话中。", true)
                }
                Err(e) => Update::Failed(rpc::friendly(&e.to_string()), false),
            };
            let _ = tx.send(update);
        });
        Self {
            id,
            rx,
            stop,
            worker: Some(worker),
        }
    }
    pub fn stop(&self) {
        rpc::request_stop(&self.stop);
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.stop();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
fn interact(msg: &Value, tx: &Sender<Update>, stop: &Stop) -> Option<Value> {
    let method = text(msg, "method");
    if method == "item/permissions/requestApproval" {
        return Some(json!({"permissions":{},"scope":"turn"}));
    }
    let command = matches!(
        method,
        "item/commandExecution/requestApproval" | "item/fileChange/requestApproval"
    );
    if !command && method != "item/tool/requestUserInput" {
        return None;
    }
    let (answer, rx) = mpsc::sync_channel(1);
    let request = Request {
        method: method.into(),
        params: msg["params"].clone(),
        response: answer,
    };
    if !stopped(stop) && tx.send(Update::Request(request)).is_ok() {
        loop {
            if stopped(stop) {
                break;
            }
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Some(reply)) if !stopped(stop) => return Some(reply),
                Err(RecvTimeoutError::Timeout) => continue,
                _ => break,
            }
        }
    }
    if command {
        Some(json!({"decision":"decline"}))
    } else {
        rpc::request_stop(stop);
        Some(json!({"answers":{}}))
    }
}
#[derive(Default)]
struct Message {
    id: String,
    body: String,
    phase: String,
}
#[derive(Default)]
struct Stream {
    messages: Vec<Message>,
    finished: Option<Value>,
    thread: String,
    turn: String,
    changed: bool,
}
impl Stream {
    fn part(&mut self, key: &str) -> &mut Message {
        self.changed = true;
        let id = if key.is_empty() { "message" } else { key };
        let i = self
            .messages
            .iter()
            .position(|m| m.id == id)
            .unwrap_or_else(|| {
                self.messages.push(Message {
                    id: id.to_owned(),
                    ..Default::default()
                });
                self.messages.len() - 1
            });
        &mut self.messages[i]
    }
    fn item(&mut self, v: &Value) {
        let item = self.part(text(v, "id"));
        if let Some(body) = v["text"].as_str().filter(|x| !x.is_empty()) {
            item.body = body.into();
        }
        if let Some(phase) = v["phase"].as_str() {
            item.phase = phase.into();
        }
    }
    fn transcript(&self) -> String {
        self.messages
            .iter()
            .map(|m| m.body.as_str())
            .filter(|b| !b.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
    fn done(&mut self) -> Result<(String, String)> {
        let turn = self.finished.take().context("未完成")?;
        if text(&turn, "status") != "completed" {
            bail!(
                "{}",
                turn["error"]["message"].as_str().unwrap_or("Codex 未完成")
            )
        }
        if let Some(items) = turn["items"].as_array() {
            for msg in items {
                if msg["type"] == "agentMessage" {
                    self.item(msg);
                }
            }
        }
        let by_phase = |m: &&Message| {
            matches!(m.phase.as_str(), "final" | "final_answer") && !m.body.trim().is_empty()
        };
        let mut result = self
            .messages
            .iter()
            .filter(by_phase)
            .map(|m| m.body.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");
        if result.is_empty()
            && let Some(m) = self
                .messages
                .iter()
                .rev()
                .find(|m| m.phase.is_empty() && !m.body.trim().is_empty())
        {
            result = m.body.clone();
        }
        ensure!(!result.trim().is_empty(), "未返回文字");
        Ok((result, self.transcript()))
    }
    fn event(&mut self, v: Value, tx: &Sender<Update>) -> Result<bool> {
        let p = &v["params"];
        let method = text(&v, "method");
        if self.finished.is_some() || p["threadId"].as_str().is_some_and(|id| id != self.thread) {
            return Ok(false);
        }
        let turn = p["turnId"].as_str().or(p["turn"]["id"].as_str());
        if let Some(id) = turn {
            if !self.turn.is_empty() && self.turn != id {
                return Ok(false);
            }
            if self.turn.is_empty() && method == "turn/started" {
                self.turn = id.into();
            }
        }
        match method {
            "turn/started" => {}
            "item/agentMessage/delta" => {
                self.part(text(p, "itemId")).body.push_str(text(p, "delta"))
            }
            "item/started" | "item/completed" => {
                let item = &p["item"];
                if item["type"] == "agentMessage" {
                    self.item(item);
                } else if method == "item/started"
                    && let Some(step) = step_name(text(item, "type"))
                {
                    let _ = tx.send(Update::Progress(step));
                }
            }
            "turn/plan/updated" => {
                let _ = tx.send(Update::Progress("正在安排步骤"));
            }
            "turn/completed" if turn.is_some() || self.turn.is_empty() => {
                self.finished = Some(p["turn"].clone())
            }
            "error" if p["willRetry"] == true => {
                let _ = tx.send(Update::Progress("连接暂时中断，Codex 正在重试。"));
            }
            "error" => bail!(
                "{}",
                p["error"]["message"].as_str().unwrap_or("Codex 任务失败")
            ),
            _ => return Ok(false),
        }
        Ok(true)
    }
}
pub fn step_name(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "commandExecution" => "正在执行操作",
        "fileChange" => "正在修改文件",
        "mcpToolCall" => "正在调用工具",
        "webSearch" => "正在查阅资料",
        "imageGeneration" => "正在生成图片",
        "imageView" => "正在查看图片",
        _ => return None,
    })
}
fn run(
    cwd: PathBuf,
    existing: String,
    prompt: String,
    tx: &Sender<Update>,
    stop: &Stop,
) -> Result<(String, String)> {
    let mut server = Rpc::start(&cwd, stop.clone(), 30)?;
    let mut ask = |v: &Value| interact(v, tx, stop);
    let mut settings = json!({"cwd":cwd,"sandbox":"workspace-write","approvalPolicy":"on-request",
        "approvalsReviewer":"user","developerInstructions":PERSONA});
    let op = if existing.is_empty() {
        "thread/start"
    } else {
        settings["threadId"] = json!(existing);
        "thread/resume"
    };
    let (v, _) = server.call(op, settings, 60, &mut ask)?;
    let thread = v["thread"]["id"]
        .as_str()
        .context("Codex 没有确认对话")?
        .to_owned();
    ensure!(
        !thread.is_empty() && (existing.is_empty() || existing == thread),
        "thread resume mismatch"
    );
    tx.send(Update::Thread(thread.clone()))
        .ok()
        .context("窗口已关闭")?;
    ensure!(!stopped(stop), "已停止");
    let request = json!({"threadId":thread,"input":[{"type":"text","text":prompt}],"cwd":cwd,
        "approvalPolicy":"on-request","approvalsReviewer":"user","summary":"concise",
        "sandboxPolicy":{"type":"workspaceWrite","writableRoots":[cwd],"networkAccess":false}});
    let (response, early) = server.call("turn/start", request, 60, &mut ask)?;
    let turn = &response["turn"];
    let mut stream = Stream {
        thread,
        turn: text(turn, "id").into(),
        ..Default::default()
    };
    let mut push_at = Instant::now();
    let result = (|| {
        for v in early {
            stream.event(v, tx)?;
        }
        if matches!(text(turn, "status"), "completed" | "failed" | "interrupted") {
            stream.finished = Some(turn.clone());
        }
        let mut deadline = Instant::now() + Duration::from_secs(900);
        while stream.finished.is_none() {
            if stream.changed && Instant::now() >= push_at {
                let _ = tx.send(Update::Output(stream.transcript()));
                stream.changed = false;
                push_at = Instant::now() + Duration::from_millis(125);
            }
            let v = server.recv(deadline, &mut ask)?;
            if stream.event(v, tx)? {
                deadline = Instant::now() + Duration::from_secs(900);
            }
        }
        if stream
            .finished
            .as_ref()
            .is_some_and(|t| t["status"] == "interrupted")
        {
            rpc::request_stop(stop);
        }
        stream.done()
    })();
    if result.is_err() {
        if stream.changed {
            let _ = tx.send(Update::Output(stream.transcript()));
        }
        if stopped(stop) && !stream.turn.is_empty() {
            let _=server.send(json!({"id":8001,"method":"turn/interrupt","params":{"threadId":stream.thread,"turnId":stream.turn}}));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_progress_and_final() -> Result<()> {
        let mut s = Stream {
            thread: "here".into(),
            turn: "t".into(),
            ..Default::default()
        };
        let (tx, _rx) = mpsc::channel();
        assert!(!s.event(
            json!({"method":"turn/completed","params":{"turn":{"id":"old","status":"completed"}}}),
            &tx
        )?);
        assert!(!s.event(json!({"method":"turn/completed","params":{"threadId":"elsewhere","turn":{"id":"t","status":"failed"}}}),&tx)?);
        s.event(json!({"method":"item/agentMessage/delta","params":{"turnId":"t","itemId":"a","delta":"收到"}}),&tx)?;
        s.event(json!({"method":"item/completed","params":{"item":{"type":"agentMessage","phase":"commentary","id":"a","text":"收到了"}}}),&tx)?;
        s.event(
            json!({"method":"item/agentMessage/delta","params":{"itemId":"b","delta":"答"}}),
            &tx,
        )?;
        s.event(json!({"method":"turn/completed","params":{"turn":{"id":"t","status":"completed","items":[
            {"id":"a","type":"agentMessage","text":"收到了","phase":"commentary"},
            {"id":"b","type":"agentMessage","text":"答复","phase":"final_answer"}
        ]}}}),&tx)?;
        assert_eq!(s.done()?, ("答复".into(), "收到了\n\n答复".into()));
        assert_eq!(s.messages.len(), 2);
        Ok(())
    }
    #[test]
    fn no_fake_success_or_approval() {
        let mut s = Stream::default();
        s.item(&json!({"id":"msg","text":"稍等","phase":"commentary"}));
        s.finished = Some(json!({"status":"completed"}));
        assert!(s.done().is_err());
        let (tx, _rx) = mpsc::channel();
        let stop = Stop::default();
        rpc::request_stop(&stop);
        assert_eq!(
            interact(
                &json!({"method":"item/commandExecution/requestApproval"}),
                &tx,
                &stop
            ),
            Some(json!({"decision":"decline"}))
        );
        assert_eq!(
            interact(
                &json!({"method":"item/permissions/requestApproval"}),
                &tx,
                &stop
            ),
            Some(json!({"permissions":{},"scope":"turn"}))
        );
        assert_eq!(
            interact(&json!({"method":"other/approval"}), &tx, &stop),
            None
        );
    }
}
