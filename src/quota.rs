//! Three independent sources. A public bulletin never changes personal allowance.
use crate::{
    motion::area,
    paint::*,
    rpc::{self, Stop, stopped},
    win::wide,
};
use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    ffi::c_void,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Stdio,
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;
pub const SITE: &str = "https://codex-resets.com/zh-CN";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub name: String,
    pub remaining: Option<f32>,
    pub resets_at: Option<i64>,
}
fn limits(v: &Value) -> Result<Vec<Limit>> {
    let bucket = &v["rateLimitsByLimitId"]["codex"];
    let bucket = if bucket.is_object() && !bucket.as_object().unwrap().is_empty() {
        bucket
    } else {
        &v["rateLimits"]
    };
    let mut result = vec![];
    for name in ["primary", "secondary"] {
        let w = &bucket[name];
        if !w.is_object() {
            continue;
        }
        let label = match w["windowDurationMins"].as_i64() {
            Some(300) => "5 小时".into(),
            Some(10080) => "一周".into(),
            Some(n) => format!("{n} 分钟"),
            _ => "额度".into(),
        };
        result.push(Limit {
            name: label,
            remaining: w["usedPercent"]
                .as_f64()
                .map(|n| (100. - n).clamp(0., 100.) as f32),
            resets_at: w["resetsAt"].as_i64(),
        });
    }
    ensure!(!result.is_empty(), "暂无额度窗口");
    Ok(result)
}
pub fn account(root: &Path, stop: Stop) -> Result<Vec<Limit>> {
    let mut rpc = rpc::Rpc::start(root, stop, 15)?;
    let (v, _) = rpc.call("account/rateLimits/read", Value::Null, 20, &mut |_| None)?;
    limits(&v)
}
#[derive(Debug, Default)]
pub struct Bulletin {
    pub scheduled: bool,
    pub banked: bool,
    pub deadline: Option<i64>,
    pub last: Option<i64>,
}
impl Bulletin {
    fn parse(data: &Value) -> Result<Self> {
        let d = &data["data"];
        let next = d.get("scheduled_reset").context("缺少公告")?;
        let last = d.get("latest_reset").context("缺少上次重置")?;
        let timestamp = |v: &Value| -> Result<Option<i64>> {
            if v.is_null() {
                return Ok(None);
            }
            Ok(Some(
                DateTime::parse_from_rfc3339(v.as_str().context("时间格式异常")?)?.timestamp(),
            ))
        };
        ensure!(
            next.is_null()
                || (next["status"] == "scheduled"
                    && matches!(next["reset_type"].as_str(), Some("regular" | "banked"))),
            "不识别的预告"
        );
        Ok(Self {
            scheduled: !next.is_null(),
            banked: next["reset_type"] == "banked",
            deadline: timestamp(&next["scheduled_for"])?,
            last: timestamp(&last["announced_at"])?,
        })
    }
}
struct Internet(*mut c_void);
impl Drop for Internet {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}
pub fn public() -> Result<Bulletin> {
    // A fixed HTTPS endpoint, no credentials, query parameters or personal statistics.
    unsafe {
        let session = Internet(WinHttpOpen(
            wide("BailongPet/1.0").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ));
        ensure!(
            !session.0.is_null() && WinHttpSetTimeouts(session.0, 5500, 6000, 6000, 8000) != 0,
            "无法建立连接"
        );
        let host = Internet(WinHttpConnect(
            session.0,
            wide("codex-resets.com").as_ptr(),
            443,
            0,
        ));
        ensure!(!host.0.is_null(), "无法连接公告站点");
        let req = Internet(WinHttpOpenRequest(
            host.0,
            wide("GET").as_ptr(),
            wide("/api/v1/status").as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ));
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        ensure!(
            !req.0.is_null()
                && WinHttpSetOption(
                    req.0,
                    WINHTTP_OPTION_REDIRECT_POLICY,
                    (&policy as *const u32).cast(),
                    4
                ) != 0,
            "公告请求设置失败"
        );
        let a = wide("Accept: application/json\r\n");
        ensure!(
            WinHttpSendRequest(req.0, a.as_ptr(), (a.len() - 1) as u32, null(), 0, 0, 0) != 0
                && WinHttpReceiveResponse(req.0, null_mut()) != 0,
            "公告请求失败"
        );
        let mut code = 0u32;
        let mut size = 4u32;
        ensure!(
            WinHttpQueryHeaders(
                req.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                (&mut code as *mut u32).cast(),
                &mut size,
                null_mut()
            ) != 0
                && code == 200,
            "公告服务暂不可用"
        );
        let mut content = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let mut n = 0;
            ensure!(
                WinHttpReadData(req.0, chunk.as_mut_ptr().cast(), chunk.len() as u32, &mut n) != 0,
                "公告读取中断"
            );
            if n == 0 {
                break;
            }
            ensure!(content.len() + n as usize <= 131072, "公告过大");
            content.extend_from_slice(&chunk[..n as usize]);
        }
        Bulletin::parse(&serde_json::from_slice(&content)?)
    }
}
#[derive(Default, Debug)]
pub struct Daily {
    pub day: NaiveDate,
    pub total: u64,
    pub input: u64,
    pub output: u64,
    pub cached: u64,
    pub sessions: u64,
    pub events: u64,
    pub incomplete: bool,
}
impl Daily {
    fn parse(v: &Value, day: NaiveDate) -> Result<Self> {
        let num = |v: &Value| v.as_u64().context("每日汇总格式错误");
        let a = &v["usage"];
        let d = Self {
            day,
            total: num(&a["total"])?,
            input: num(&a["input"])?,
            output: num(&a["output"])?,
            cached: num(&a["cached_input"])?,
            sessions: num(&v["session_count"])?,
            events: num(&v["event_count"])?,
            incomplete: v["coverage_incomplete"]
                .as_bool()
                .context("未提供统计范围")?,
        };
        ensure!(d.cached <= d.input, "缓存统计异常");
        Ok(d)
    }
    pub fn hit(&self) -> String {
        if self.input == 0 {
            "—".into()
        } else {
            format!("{:.1}%", 100. * self.cached as f64 / self.input as f64)
        }
    }
}
pub fn configured_usage(root: &Path) -> Option<PathBuf> {
    let s = fs::read_to_string(root.join("tools/codex-usage.path")).ok()?;
    let p = PathBuf::from(s.trim_start_matches('\u{feff}').trim());
    (p.is_absolute()
        && p.file_name()?
            .to_str()?
            .eq_ignore_ascii_case("codex-usage-windows-amd64.exe")
        && p.is_file())
    .then_some(p)
}
pub fn usage(p: &Path, scan: bool, stop: &Stop) -> Result<Option<Daily>> {
    let day = Local::now().date_naive();
    let mut cmd = rpc::hidden(p);
    cmd.current_dir(p.parent().context("看板位置不正确")?);
    if scan {
        cmd.args(["scan", "--json"]);
    } else {
        cmd.args(["summary", "--json", "--since", "today"])
            .stdout(Stdio::piped());
    }
    let mut child = cmd.spawn()?;
    let reader = child.stdout.take().map(|out| {
        thread::spawn(move || {
            let mut bytes = Vec::new();
            out.take(1024 * 1024).read_to_end(&mut bytes).map(|_| bytes)
        })
    });
    let end = Instant::now() + Duration::from_secs(if scan { 45 } else { 12 });
    loop {
        if let Some(s) = child.try_wait()? {
            ensure!(s.success(), "看板统计失败");
            break;
        }
        if stopped(stop) || Instant::now() > end {
            let _ = child.kill();
            let _ = child.wait();
            bail!("看板统计已取消或超时")
        }
        thread::sleep(Duration::from_millis(50));
    }
    let Some(reader) = reader else {
        return Ok(None);
    };
    let raw = reader
        .join()
        .map_err(|_| anyhow::anyhow!("读取汇总失败"))??;
    ensure!(Local::now().date_naive() == day, "日期变化");
    Ok(Some(Daily::parse(&serde_json::from_slice(&raw)?, day)?))
}
pub fn dashboard(root: &Path) -> Result<()> {
    let p = configured_usage(root).context("没有找到本机的 Codex Usage")?;
    rpc::hidden(&p)
        .current_dir(p.parent().unwrap())
        .arg("portable")
        .spawn()?;
    Ok(())
}
enum Update {
    Personal(Result<Vec<Limit>>),
    Public(Result<Bulletin>),
    Preview(Daily),
    Summary(Option<Daily>, bool),
}
pub struct Quota {
    pub windows: Vec<Limit>,
    pub cached: bool,
    pub busy: bool,
    pub error: Option<&'static str>,
    pub bulletin: Option<Bulletin>,
    pub public_failed: bool,
    pub daily: Option<Daily>,
    pub daily_failed: bool,
    public_busy: bool,
    daily_busy: bool,
    public_time: i64,
    daily_time: i64,
    next_refresh: i64,
    root: PathBuf,
    stop: Stop,
    tx: Sender<Update>,
    rx: Receiver<Update>,
    workers: Vec<JoinHandle<()>>,
}
impl Quota {
    pub fn new(root: PathBuf, cache: Option<Value>) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            windows: cache
                .and_then(|v| serde_json::from_value::<Limit>(v).ok())
                .into_iter()
                .collect(),
            cached: true,
            busy: false,
            error: None,
            bulletin: None,
            public_failed: false,
            daily: None,
            daily_failed: false,
            public_busy: false,
            daily_busy: false,
            public_time: 0,
            daily_time: 0,
            next_refresh: Local::now().timestamp() + 2,
            root,
            stop: Stop::default(),
            tx,
            rx,
            workers: vec![],
        }
    }
    pub fn weekly(&self) -> Option<&Limit> {
        self.windows.iter().find(|w| w.name == "一周")
    }
    pub fn reset(&self) -> String {
        if self.busy && self.weekly().is_none() {
            return "正在读取个人额度…".into();
        }
        if let Some(w) = self.weekly() {
            if self.cached {
                return "上次记录 · 等待刷新".into();
            }
            if let Some(t) = w.resets_at {
                return format!("{} 重置", local_time(t));
            }
            return "重置时间未公布".into();
        }
        self.error.unwrap_or("暂未提供周额度").to_string()
    }
    pub fn refresh(&mut self) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.next_refresh = Local::now().timestamp() + 120;
        let (root, tx, stop) = (self.root.clone(), self.tx.clone(), self.stop.clone());
        self.workers.push(thread::spawn(move || {
            let mut result = account(&root, stop.clone());
            if let Err(e) = &result
                && rpc::friendly(&e.to_string()).contains("网络")
                && !stopped(&stop)
            {
                result = account(&root, stop);
            }
            let _ = tx.send(Update::Personal(result));
        }));
    }
    pub fn details(&mut self) {
        let now = Local::now().timestamp();
        let crossed = self
            .bulletin
            .as_ref()
            .and_then(|b| b.deadline)
            .is_some_and(|t| self.public_time < t && t <= now);
        if !self.public_busy && (!(0..120).contains(&(now - self.public_time)) || crossed) {
            self.public_busy = true;
            let tx = self.tx.clone();
            thread::spawn(move || {
                let _ = tx.send(Update::Public(public()));
            });
        }
        if self
            .daily
            .as_ref()
            .is_some_and(|d| d.day != Local::now().date_naive())
        {
            self.daily = None;
            self.daily_time = 0;
        }
        if !self.daily_busy && !(0..30).contains(&(now - self.daily_time)) {
            if let Some(exe) = configured_usage(&self.root) {
                self.daily_busy = true;
                let (tx, stop, preview) =
                    (self.tx.clone(), self.stop.clone(), self.daily.is_none());
                self.workers.push(thread::spawn(move || {
                    if preview
                        && let Ok(Some(daily)) = usage(&exe, false, &stop)
                        && daily.total > 0
                    {
                        let _ = tx.send(Update::Preview(daily));
                    }
                    if stopped(&stop) {
                        return;
                    }
                    let scanned = usage(&exe, true, &stop).is_ok();
                    if stopped(&stop) {
                        return;
                    }
                    let daily = usage(&exe, false, &stop)
                        .ok()
                        .flatten()
                        .filter(|d| scanned || d.total > 0);
                    let _ = tx.send(Update::Summary(daily, scanned));
                }));
            } else {
                self.daily_failed = true;
            }
        }
    }
    pub fn poll(&mut self, auto: bool) -> bool {
        let now = Local::now().timestamp();
        if auto && !self.busy && now >= self.next_refresh {
            self.refresh();
        }
        let mut changed = false;
        while let Ok(update) = self.rx.try_recv() {
            changed = true;
            match update {
                Update::Personal(v) => {
                    self.busy = false;
                    match v {
                        Ok(w) => {
                            self.windows = w;
                            self.cached = false;
                            self.error = None
                        }
                        Err(e) => {
                            self.cached = true;
                            let hint = rpc::friendly(&e.to_string());
                            self.error = Some(if hint.contains("连接未能完成") {
                                "未读到额度，点刷新重试"
                            } else {
                                hint
                            });
                        }
                    }
                }
                Update::Public(r) => {
                    self.public_busy = false;
                    self.public_failed = r.is_err();
                    if let Ok(b) = r {
                        self.bulletin = Some(b);
                        self.public_time = now;
                    }
                }
                Update::Preview(d) => self.daily = Some(d),
                Update::Summary(d, scanned) => {
                    self.daily_busy = false;
                    self.daily_failed = d.is_none() || !scanned;
                    if let Some(item) = d {
                        self.daily = Some(item);
                        self.daily_time = now;
                    }
                }
            }
        }
        self.workers.retain(|w| !w.is_finished());
        changed
    }
}
impl Drop for Quota {
    fn drop(&mut self) {
        rpc::request_stop(&self.stop);
        for j in self.workers.drain(..) {
            let _ = j.join();
        }
    }
}
pub fn local_time(t: i64) -> String {
    DateTime::from_timestamp(t, 0)
        .map(|v| v.with_timezone(&Local).format("%m/%d %H:%M").to_string())
        .unwrap_or_else(|| "时间未公布".into())
}
pub fn countdown(t: Option<i64>, now: i64) -> String {
    let Some(t) = t else {
        return "时间未公布".into();
    };
    if t <= now {
        return "已到时间，待确认".into();
    }
    let n = t - now;
    let days = n / 86400;
    let d = if days > 0 {
        format!("{days}天 ")
    } else {
        String::new()
    };
    format!(
        "还有 {d}{:02}:{:02}:{:02}",
        n / 3600 % 24,
        n / 60 % 60,
        n % 60
    )
}
fn number(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn limits_and_time() {
        let a=limits(&json!({"rateLimitsByLimitId":{"codex":{"primary":{"windowDurationMins":300,"usedPercent":3.5},"secondary":{"windowDurationMins":10080,"usedPercent":200}}}})).unwrap();
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].remaining, Some(96.5));
        assert_eq!(a[1].remaining, Some(0.));
        assert!(limits(&Value::Null).is_err());
        assert_eq!(countdown(Some(90000), 0), "还有 1天 01:00:00");
        assert_eq!(countdown(Some(9), 10), "已到时间，待确认");
        assert_eq!(number(32145678), "32,145,678");
    }
    #[test]
    fn bulletin_only_when_officially_scheduled() {
        let mut raw = json!({"data":{"scheduled_reset":null,"latest_reset":null,"watch":{"predicted_at":"later"}}});
        let b = Bulletin::parse(&raw).unwrap();
        assert!(!b.scheduled && b.deadline.is_none());
        raw["data"]["scheduled_reset"] = json!({"status":"scheduled","reset_type":"banked","scheduled_for":"2027-02-06T00:00:00+08:00"});
        let b = Bulletin::parse(&raw).unwrap();
        assert!(b.scheduled && b.banked && b.deadline.is_some());
    }
    #[test]
    fn daily_counts_are_not_doubled() {
        let raw = json!({"usage":{"input":120,"cached_input":90,"output":8,"total":128},"event_count":3,"session_count":1,"coverage_incomplete":false});
        let d = Daily::parse(&raw, Local::now().date_naive()).unwrap();
        assert_eq!(d.hit(), "75.0%");
        assert_eq!(d.total, 128);
    }
    #[test]
    #[ignore = "accesses the installed account adapter, public bulletin and local usage dashboard"]
    fn live_integrations() {
        let app = std::path::PathBuf::from(std::env::var_os("BAILONG_ASSETS").unwrap());
        let root = app.parent().unwrap();
        let stop = Stop::default();
        let available = rpc::codex().is_ok();
        let personal = account(root, stop.clone());
        let bulletin = public();
        let location = configured_usage(root);
        let daily = location
            .as_ref()
            .is_some_and(|p| usage(p, false, &stop).ok().flatten().is_some());
        println!(
            "cli={available} personal={} public={} dashboard={} summary={daily}",
            personal.is_ok(),
            bulletin.is_ok(),
            location.is_some()
        );
        if let Err(e) = &personal {
            println!("account status {}", rpc::friendly(&e.to_string()));
        }
        if let Err(e) = &bulletin {
            println!("public status {e}");
        }
        assert!(personal.is_ok() && daily && bulletin.is_ok());
    }
}

fn percent(n: Option<f32>) -> String {
    match n {
        Some(v) if v.fract().abs() < 0.001 => format!("{v:.0}%"),
        Some(v) => format!("{v:.1}%"),
        None => "—".to_owned(),
    }
}
pub fn strip(q: &Quota, skin: &mut Skin, s: f32, now: i64) -> View {
    let mut u = Canvas::new(skin, 244, 48, s, None);
    u.frame(area(3, 2, 238, 42), 14, 0xd1c3e6, 0xfffeff);
    let record = q.weekly();
    let remaining = record.and_then(|w| w.remaining);
    u.icon("spark", 13, 10, 15);
    u.left(area(33, 6, 57, 23), "本周剩余", 12, false, MUTED);
    u.left(
        area(90, 4, 61, 26),
        &percent(remaining),
        16,
        true,
        if remaining.is_some_and(|n| n <= 10.) && !q.cached {
            RED
        } else {
            PURPLE
        },
    );
    let hint = match record {
        None => if q.busy || q.error.is_none() {
            "读取中…"
        } else {
            "暂未读到"
        }
        .into(),
        Some(_) if q.cached => "上次记录 · 缓存".into(),
        Some(w) => match w.resets_at {
            None => "时间未提供".into(),
            Some(t) if t <= now => "等待重置确认".into(),
            Some(t) => {
                let minutes = (t - now + 59) / 60;
                let (d, h, m) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
                if d > 0 {
                    format!("{d}天{h}时后重置")
                } else if h > 0 {
                    format!("{h}时{m}分后重置")
                } else {
                    format!("{m}分后重置")
                }
            }
        },
    };
    u.right(area(141, 4, 89, 26), &hint, 11, false, MUTED);
    u.meter(area(16, 31, 212, 4), remaining.unwrap_or(0.) / 100.);
    u.v
}
pub fn view(q: &Quota, skin: &mut Skin, s: f32, now: i64, hot: Option<Cmd>) -> View {
    let total = q.windows.len().clamp(1, 2) as i32;
    let base = 50 + total * 68;
    let d = q
        .daily
        .as_ref()
        .filter(|d| d.day == Local::now().date_naive());
    let hint = if q.daily_busy {
        "正在更新本机记录…"
    } else if q.daily_failed && d.is_some() {
        "未能刷新，显示上次统计"
    } else if q.daily_failed {
        "今日统计暂不可用，请检查本机 Codex Usage"
    } else if d.is_some_and(|x| x.incomplete) {
        "部分记录可能未计入，详情见看板"
    } else {
        ""
    };
    let h = base + 184 + if hint.is_empty() { 0 } else { 21 };
    let mut u = Canvas::new(skin, 370, h, s, hot);
    u.frame(area(3, 3, 364, h - 6), 18, 0xd1c3e6, 0xfffeff);
    u.icon("spark", 19, 17, 18);
    u.left(area(43, 11, 151, 30), "额度与用量", 16, true, INK);
    u.link(
        area(240, 11, 85, 28),
        if q.busy { "读取中…" } else { "刷新" },
        Cmd::Refresh,
    );
    u.close(332, 10);
    if q.windows.is_empty() {
        u.left(area(21, 52, 330, 25), "个人额度", 14, true, INK);
        u.left(
            area(21, 78, 332, 26),
            if q.busy {
                "正在向 Codex 查询…"
            } else {
                q.error.unwrap_or("未提供个人额度")
            },
            13,
            false,
            MUTED,
        );
    }
    for (i, window) in q.windows.iter().take(2).enumerate() {
        let y = 44 + 68 * i as i32;
        let name = match window.name.as_str() {
            "一周" => "本周额度".to_string(),
            "额度" => "个人额度".to_string(),
            a => format!("{a}额度"),
        };
        let title = if q.cached {
            format!("{name} · 缓存")
        } else {
            name
        };
        u.left(area(20, y, 175, 26), &title, 15, true, INK);
        u.right(
            area(190, y, 159, 27),
            &format!("剩余 {}", percent(window.remaining)),
            18,
            true,
            if window.remaining.is_some_and(|n| n <= 10.) {
                RED
            } else {
                PURPLE
            },
        );
        u.meter(
            area(21, y + 30, 328, 6),
            window.remaining.unwrap_or(0.) / 100.,
        );
        let stamp = window
            .resets_at
            .map(|t| format!("{} 重置", local_time(t)))
            .unwrap_or_else(|| "重置时间未知".into());
        u.left(area(21, y + 39, 146, 24), &stamp, 12, false, MUTED);
        u.right(
            area(159, y + 39, 190, 24),
            &countdown(window.resets_at, now),
            13,
            true,
            PURPLE,
        );
    }
    u.fill(area(20, base, 329, 1), 0, LINE);
    let mut title = "公开重置".to_owned();
    let (left, right) = if let Some(b) = &q.bulletin {
        if b.banked {
            title = "预存重置".into()
        }
        if q.public_failed {
            title.push_str(" · 缓存")
        }
        if b.scheduled {
            (
                b.deadline
                    .map(|t| format!("最晚 {}", local_time(t)))
                    .unwrap_or_else(|| "已预告".into()),
                countdown(b.deadline, now),
            )
        } else {
            (
                b.last
                    .map(|t| format!("上次 {}", local_time(t)))
                    .unwrap_or_default(),
                "尚无下次预告".into(),
            )
        }
    } else if q.public_failed {
        ("暂时读不到公告".into(), "点上方链接查看".into())
    } else {
        ("正在查询公告…".into(), String::new())
    };
    u.left(area(20, base + 8, 175, 26), &title, 15, true, INK);
    u.button(
        area(218, base + 7, 132, 26),
        "Codex Resets  ›",
        Cmd::Website,
        false,
    );
    u.left(area(21, base + 35, 151, 24), &left, 12, false, MUTED);
    u.right(area(160, base + 35, 189, 24), &right, 13, true, PURPLE);
    u.fill(area(20, base + 64, 329, 1), 0, LINE);
    u.left(area(20, base + 69, 151, 30), "今日 Token", 15, true, INK);
    u.right(
        area(166, base + 69, 183, 30),
        &d.map(|v| number(v.total)).unwrap_or_else(|| "—".into()),
        18,
        true,
        PURPLE,
    );
    let figures = d
        .map(|v| [number(v.input), number(v.output), v.hit()])
        .unwrap_or_else(|| std::array::from_fn(|_| "—".into()));
    for (i, (x, w, txt, align)) in [
        (20, 133, "输入", -1),
        (153, 100, "输出", 0),
        (254, 95, "缓存命中", 1),
    ]
    .iter()
    .enumerate()
    {
        u.text(area(*x, base + 98, *w, 20), txt, 12, false, MUTED, *align);
        u.text(
            area(*x, base + 117, *w, 22),
            &figures[i],
            14,
            true,
            INK,
            *align,
        );
    }
    let events = d
        .map(|v| {
            format!(
                "{} 条记录  ·  {} 个会话",
                number(v.events),
                number(v.sessions)
            )
        })
        .unwrap_or_else(|| {
            if q.daily_busy {
                "正在统计…"
            } else {
                "暂无今日数据"
            }
            .into()
        });
    u.left(area(20, base + 141, 222, 26), &events, 12, false, MUTED);
    u.link(area(249, base + 141, 105, 26), "每日统计  ›", Cmd::Daily);
    u.left(area(20, base + 167, 330, 23), hint, 12, false, 0x86511a);
    u.v
}

#[cfg(test)]
mod visual {
    use super::*;
    #[test]
    #[ignore = "local screenshot destination"]
    fn presentation() -> Result<()> {
        let root =
            std::path::PathBuf::from(std::env::var_os("BAILONG_REFERENCE").context("QA folder")?);
        let mut skin = Skin::open()?;
        let mut q = Quota::new(root.clone(), None);
        let now = DateTime::parse_from_rfc3339("2026-12-29T16:01:18+08:00")?.timestamp();
        q.windows = vec![Limit {
            name: "一周".into(),
            remaining: Some(78.),
            resets_at: Some(now + 436122),
        }];
        q.cached = false;
        q.bulletin = Some(Bulletin {
            scheduled: true,
            deadline: Some(now + 93124),
            ..Default::default()
        });
        q.daily = Some(Daily {
            day: Local::now().date_naive(),
            total: 12867450,
            input: 12740830,
            output: 126620,
            cached: 11950720,
            sessions: 12,
            events: 356,
            incomplete: true,
        });
        for s in [1., 1.5] {
            strip(&q, &mut skin, s, now)
                .image
                .save_png(root.join(format!("week-{s}.png")))?;
            let a = view(&q, &mut skin, s, now, None);
            assert_eq!(a.hits.len(), 4);
            a.image.save_png(root.join(format!("quota-{s}.png")))?;
        }
        q.windows.insert(
            0,
            Limit {
                name: "5 小时".into(),
                remaining: Some(9.),
                resets_at: Some(now + 7233),
            },
        );
        q.bulletin = Some(Bulletin::default());
        view(&q, &mut skin, 1., now, None)
            .image
            .save_png(root.join("quota-2rows.png"))?;
        Ok(())
    }
}
