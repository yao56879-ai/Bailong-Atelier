# 从源码构建 · Build from source

[中文安装教程](quickstart.zh-CN.md) · [English setup](quickstart.en.md) · [Credits](../NOTICE.md)

## Windows x64

桌宠使用 Rust 2024 和原生 Win32。以下为 Windows 上的 GNU 工具链构建步骤。`cargo`、`rustc` 和 GNU `windres.exe` 需要在 PATH 内。另需 Python 3.12 和 Windows 随附的 .NET Framework 4.x C# 编译器来打包安装助手。运行桌宠本身不依赖这些开发工具。

Use a current Rust stable GNU toolchain with the `x86_64-pc-windows-gnu` host, MinGW-w64 binutils including `windres.exe` on PATH, and PowerShell. Building setup additionally uses Python 3.12 and the .NET Framework C# compiler at `%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe`.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
cargo test --locked --release
cargo build --locked --release
python -B build.py
python -B -m unittest discover -s tests -v
```

`dist` contains the Rust app, the installer and SHA256SUMS.txt. The installer embeds only the explicit list in [build.py](../build.py). The [models](../models/README.md) are used during local import, never for chat. For missing art, follow the setup guide. A bare Cargo build cannot supply the character.

## 本机验收 · Offline verification

在完成安装的目录里用 PowerShell 执行。Run this from an installed folder with a complete `app` directory.

```powershell
.\BailongPet.exe --self-test --offline --show-result
```

检查 35 段动画和七套外观的 245 个组合。普通单元测试无需动画、账号或网络。下列可选测试仅在本机已有导入素材时运行，指向已安装的 `app` 目录，在源码根目录执行。

The smoke test checks 245 combinations. For a full render of all 30,982 outfit frames, set the following variable to the imported app folder, then run the named test at the repository root. Other ignored tests can require private local fixtures or a live account.

```powershell
$env:BAILONG_ASSETS = "D:\Apps\BailongAtelier\1.1.0\app"
cargo test --locked --release verify_all_frames -- --ignored --nocapture
Remove-Item Env:BAILONG_ASSETS
```

## 可选配置 · Optional integration

| Option | 用途 / Purpose |
| --- | --- |
| `--chat` | 打开聊天 / Open the chat window. |
| `--wardrobe` | 打开控制面板 / Open the control panel. |
| `--offline` | 启动时禁用模型、额度查询和任务同步 / Start without online integrations. Exit any running instance first. |
| `BAILONG_CODEX` | 可选的本机 `codex.exe` 绝对路径 / Override CLI discovery with an absolute path to a trusted local Codex executable. |
| `BAILONG_DATA_DIR` | 用独立目录隔离测试数据 / Isolate the profile for tests. No import of the ordinary profile. |
| `tools/codex-usage.path` | 可选。写入受信任的本机 `codex-usage-windows-amd64.exe` 的绝对路径，UTF-8 单行，不加引号。The optional tool must support `summary --json --since today`, `scan --json` and `portable`. |

聊天使用用户已经登录的 Codex app-server。只有自己选定的聊天才会用于续接。启用同步后，桌宠从本机 Codex 记录读取任务状态，在本地保存同步摘要。不会随源代码或安装包发布本机数据。

Do not commit work folders, imported motion data, model training examples, logs or user profiles. Release the two EXEs from `dist` with their checksums. Never redistribute a ready-to-run directory containing imported art.
