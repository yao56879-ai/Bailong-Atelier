//! Optional Windows startup mode. Only the explicit enable command changes the user's setting.
use crate::win::{self, Lock};
use anyhow::{Result, ensure};
use std::{
    env,
    mem::{size_of, zeroed},
    path::Path,
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW},
    },
};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE},
};
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "BailongPet Rust";
fn entry(path: &Path) -> String {
    format!(r#""{}" --autostart --registered"#, path.display())
}
fn registered() -> Option<String> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(RUN, KEY_READ)
        .ok()?
        .get_value(NAME)
        .ok()
}
pub fn configure(enabled: bool) -> Result<()> {
    ensure!(
        env::var_os("BAILONG_DATA_DIR").is_none(),
        "预览环境不会改动系统设置"
    );
    let exe = env::current_exe()?;
    let line = entry(&exe);
    if !win::confirm(
        std::ptr::null_mut(),
        "白龙娘 · 随 GPT 启动",
        if enabled {
            "开启后，每次登录 Windows 都会启动一个白龙娘助手。打开桌面 GPT 时，龙娘会自动出现。现在开启吗？"
        } else {
            "要关闭当前安装的随 GPT 启动功能吗？已打开的龙娘会留在桌面。"
        },
    ) {
        return Ok(());
    }
    let other = registered();
    ensure!(
        other.as_ref().is_none_or(|v| v == &line),
        "另一安装目录已开启此功能，请先在原目录关闭。"
    );
    let registry = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_SET_VALUE)?;
    if enabled {
        registry.set_value(NAME, &line)?;
        std::process::Command::new(&exe)
            .args(["--autostart", "--registered"])
            .spawn()?;
    } else if other.is_some() {
        registry.delete_value(NAME)?;
    }
    win::message(
        "白龙娘",
        if enabled {
            "已开启随 GPT 启动。移动文件夹前，请先关闭此功能。"
        } else {
            "已关闭随 GPT 启动。"
        },
        false,
    );
    Ok(())
}
fn matches_app(name: &str, path: &str) -> bool {
    let path = path.to_ascii_lowercase().replace('/', r"\");
    name.eq_ignore_ascii_case("ChatGPT.exe")
        && (path.contains(r"\openai.codex_") || path.contains(r"\openai.chatgpt_"))
}
fn gpt_open() -> bool {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut info = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..zeroed()
        };
        let mut ok = Process32FirstW(snap, &mut info);
        let mut found = false;
        while ok != 0 {
            let n = info
                .szExeFile
                .iter()
                .position(|v| *v == 0)
                .unwrap_or(info.szExeFile.len());
            let name = String::from_utf16_lossy(&info.szExeFile[..n]);
            if name.eq_ignore_ascii_case("ChatGPT.exe") {
                let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, info.th32ProcessID);
                if !proc.is_null() {
                    let mut buf = [0u16; 2048];
                    let mut size = buf.len() as u32;
                    let read = QueryFullProcessImageNameW(proc, 0, buf.as_mut_ptr(), &mut size);
                    CloseHandle(proc);
                    if read != 0
                        && matches_app(&name, &String::from_utf16_lossy(&buf[..size as usize]))
                    {
                        found = true;
                        break;
                    }
                }
            }
            ok = Process32NextW(snap, &mut info);
        }
        CloseHandle(snap);
        found
    }
}
pub fn watch(registered_only: bool) -> Result<()> {
    let Some(_lock) = Lock::take(r"Local\BailongPetAutostartV1")? else {
        return Ok(());
    };
    let path = env::current_exe()?;
    let command = entry(&path);
    let mut was_open = false;
    while !registered_only || registered().as_deref() == Some(command.as_str()) {
        let now = gpt_open();
        if now && !was_open && !win::pet_present("白龙桌宠") {
            std::process::Command::new(&path).spawn()?;
        }
        was_open = now;
        thread::sleep(Duration::from_secs(2));
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_only() {
        assert!(matches_app(
            "ChatGPT.exe",
            r"C:\Program Files\WindowsApps\OpenAI.Codex_1\app\ChatGPT.exe"
        ));
        assert!(!matches_app(
            "codex.exe",
            r"C:\Program Files\WindowsApps\OpenAI.Codex_1\app\resources\codex.exe"
        ));
        assert!(!matches_app("ChatGPT.exe", r"C:\temp\ChatGPT.exe"));
        assert_eq!(
            entry(Path::new(r"E:\白龙 娘\BailongPet.exe")),
            r#""E:\白龙 娘\BailongPet.exe" --autostart --registered"#
        );
    }
}
