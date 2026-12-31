//! Public JSON-RPC over the installed Codex app-server's stdio.
//! No access tokens, login files or diagnostics are stored in the pet.
use crate::win::wide;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    env,
    ffi::OsString,
    io::{BufRead, BufReader, Write},
    os::windows::{ffi::OsStringExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    ptr::null_mut,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::ERROR_INSUFFICIENT_BUFFER,
    Storage::Packaging::Appx::{GetPackagePathByFullName, GetPackagesByPackageFamily},
    System::Threading::CREATE_NO_WINDOW,
};

pub type Stop = Arc<AtomicBool>;
pub fn stopped(s: &Stop) -> bool {
    s.load(Ordering::Acquire)
}
pub fn request_stop(s: &Stop) {
    s.store(true, Ordering::Release)
}
pub fn hidden(file: &Path) -> Command {
    let mut cmd = Command::new(file);
    cmd.creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}
fn store_install() -> Option<PathBuf> {
    unsafe {
        let family = wide("OpenAI.Codex_2p2nqsd0c76g0");
        let (mut n, mut len) = (0, 0);
        if GetPackagesByPackageFamily(family.as_ptr(), &mut n, null_mut(), &mut len, null_mut())
            != ERROR_INSUFFICIENT_BUFFER
        {
            return None;
        }
        let mut names = vec![null_mut(); n as usize];
        let mut pool = vec![0u16; len as usize];
        if GetPackagesByPackageFamily(
            family.as_ptr(),
            &mut n,
            names.as_mut_ptr(),
            &mut len,
            pool.as_mut_ptr(),
        ) != 0
        {
            return None;
        }
        for name in names.into_iter().take(n as usize) {
            let mut size = 0;
            if GetPackagePathByFullName(name, &mut size, null_mut()) != ERROR_INSUFFICIENT_BUFFER {
                continue;
            }
            let mut buf = vec![0u16; size as usize];
            if GetPackagePathByFullName(name, &mut size, buf.as_mut_ptr()) == 0 && size > 1 {
                let p = PathBuf::from(OsString::from_wide(&buf[..size as usize - 1]))
                    .join("app/resources/codex.exe");
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }
}
pub fn codex() -> Result<PathBuf> {
    if let Some(x) = env::var_os("BAILONG_CODEX") {
        let p = PathBuf::from(x);
        ensure!(p.is_absolute() && p.is_file(), "指定的 Codex 路径不可用");
        return Ok(p);
    }
    if let Some(p) = store_install() {
        return Ok(p);
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        let folder = PathBuf::from(local).join("OpenAI/Codex/bin");
        let direct = folder.join("codex.exe");
        if direct.is_file() {
            return Ok(direct);
        }
        if let Ok(paths) = folder.read_dir()
            && let Some(p) = paths
                .flatten()
                .map(|d| d.path().join("codex.exe"))
                .filter(|p| p.is_file())
                .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
        {
            return Ok(p);
        }
    }
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        .filter(|d| d.is_absolute())
        .map(|d| d.join("codex.exe"))
        .find(|p| p.is_file())
        .context("没有找到 Codex，请先安装或打开 Codex。")
}
pub fn friendly(error: &str) -> &'static str {
    let raw = error.to_lowercase();
    let has = |terms: &[&str]| terms.iter().any(|t| raw.contains(t));
    if has(&["没有找到 codex", "路径不可用"]) {
        "未找到 Codex，请检查安装位置。"
    } else if raw.contains("thread")
        && has(&[
            "already",
            "not found",
            "active",
            "rollout",
            "resume mismatch",
        ])
    {
        "原对话暂时无法接续。消息还在，请稍后重试，或手动新建对话。"
    } else if has(&[
        "unauthorized",
        "401",
        "log in",
        "sign in",
        "not authenticated",
        "login",
        "登录",
        "认证",
    ]) {
        "请先在 Codex 里确认已登录，再试一次。"
    } else if has(&["429", "usage limit", "quota", "rate limit"]) {
        "Codex 已达到使用限制，请查看剩余额度。"
    } else if has(&["timed out", "timeout", "超时"]) {
        "等回复超时了。请查看进展，确认状态后再发送。"
    } else if has(&["未返回文字"]) {
        "没收到最终回复。已保留原消息和本次进展。"
    } else if has(&["network", "connect", "dns", "tls", "503", "502", "504"]) {
        "网络连接暂时失败，请检查网络或代理。"
    } else {
        "与 Codex 的连接中断。请先确认任务状态再重试。"
    }
}
pub struct Rpc {
    child: Child,
    rx: Receiver<Value>,
    seq: u64,
    stop: Stop,
}
impl Rpc {
    pub fn start(cwd: &Path, stop: Stop, timeout: u64) -> Result<Self> {
        let mut child = hidden(&codex()?)
            .current_dir(cwd)
            .arg("app-server")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let out = child.stdout.take().context("Codex 没有提供输出通道")?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Ok(value) = serde_json::from_str(&line)
                    && tx.send(value).is_err()
                {
                    break;
                }
            }
        });
        let mut rpc = Self {
            child,
            rx,
            seq: 0,
            stop,
        };
        rpc.call("initialize",json!({"clientInfo":{"name":"bailong_pet","title":"GPT白龙娘桌宠","version":env!("CARGO_PKG_VERSION")}}),timeout,&mut |_|None)?;
        rpc.send(json!({"method":"initialized"}))?;
        Ok(rpc)
    }
    pub fn send(&mut self, value: Value) -> Result<()> {
        let pipe = self.child.stdin.as_mut().context("Codex 输入通道已关闭")?;
        serde_json::to_writer(&mut *pipe, &value)?;
        pipe.write_all(b"\n")?;
        pipe.flush()?;
        Ok(())
    }
    pub fn recv(
        &mut self,
        end: Instant,
        interact: &mut dyn FnMut(&Value) -> Option<Value>,
    ) -> Result<Value> {
        loop {
            if stopped(&self.stop) {
                bail!("任务已停止")
            }
            let now = Instant::now();
            ensure!(now < end, "Codex 响应超时");
            let msg = match self
                .rx
                .recv_timeout((end - now).min(Duration::from_millis(100)))
            {
                Ok(v) => v,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => bail!("Codex 连接结束，未确认任务完成"),
            };
            if msg.get("method").is_some()
                && let Some(id) = msg.get("id")
            {
                if let Some(value) = interact(&msg) {
                    self.send(json!({"id":id,"result":value}))?;
                } else {
                    self.send(
                        json!({"id":id,"error":{"code":-32601,"message":"桌宠暂不支持此请求。"}}),
                    )?;
                }
                continue;
            }
            return Ok(msg);
        }
    }
    pub fn call(
        &mut self,
        method: &str,
        params: Value,
        timeout: u64,
        interact: &mut dyn FnMut(&Value) -> Option<Value>,
    ) -> Result<(Value, Vec<Value>)> {
        self.seq += 1;
        let mut request = json!({"id":self.seq,"method":method});
        if !params.is_null() {
            request["params"] = params
        }
        self.send(request)?;
        let end = Instant::now() + Duration::from_secs(timeout);
        let mut pending = vec![];
        loop {
            let mut v = self.recv(end, interact)?;
            if v["id"].as_u64() == Some(self.seq) {
                if let Some(err) = v.get("error") {
                    bail!("{}", err["message"].as_str().unwrap_or("Codex 请求未成功"))
                }
                return Ok((v["result"].take(), pending));
            }
            if method == "turn/start" {
                pending.push(v);
            }
        }
    }
}
impl Drop for Rpc {
    fn drop(&mut self) {
        self.child.stdin.take();
        for _ in 0..10 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            thread::sleep(Duration::from_millis(15));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
