# 构建与检查 · Build and test

[中文说明](../README.md) · [English guide](../README.en.md)

## 在 Windows 上构建

普通用户只需下载成品。要修改代码，先在 Windows x64 上准备 Python 3.12 和系统的 .NET Framework 4.8 C# 编译器。构建脚本默认寻找 `%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe`。进入项目根目录，在 PowerShell 依次运行以下命令。

```powershell
py -3.12 build.py
py -3.12 -m unittest discover -s tests -v
```

成品是 `dist\BailongAtelier-Setup.exe` 与 `dist\SHA256SUMS.txt`。构建和基础测试都不读取原版文件，也不需要安装 PySide6 或训练模型。编译器可能会给不同构建写入不同的时间戳或标识，发布页的摘要只用于核对对应的下载文件。

手动验收时，使用原作者的两个指定压缩包，在新的安装目录中进行。安装器会逐项比对 SHA-256，初始化本地运行库和原版副本，再为每个动作生成缓存。完成前会用离屏窗口检查 35 个动作的七种装扮、控制面板、对话和退出。检查使用隔离设置，不连接 Codex。安装后也可以在版本目录中手动运行离线检查。

```powershell
.\runtime\python.exe -B -X utf8 .\app\pet.py --self-test
```

进程返回 0 表示离线检查通过。需要保存历史数据时请先备份。提交更改前只暂存具体修改的源码文件，不要把本地安装目录当作仓库。

要检查 1.0.1 的倒飞头饰和消息恢复，回到仓库根目录，用**安装目录里的 Python** 运行下面的命令。自定义安装时，将第一行替换为实际的版本目录。20 项回归测试使用本地动作缓存、临时设置、模拟的回复和错误，不消耗账号额度。请分别在新装和从 1.0.0 升级的目录中运行。

```powershell
$installed = Join-Path $env:LOCALAPPDATA 'BailongAtelier\1.0.1'
& "$installed\runtime\python.exe" -B -X utf8 .\tests\run_installed.py "$installed"
```

升级测试保留相邻的 `1.0.0` 目录。安装器检查旧版标记，逐个核对动作帧数以及动画和衣物缓存的文件摘要。程序代码由本版安装器重新生成。可按[图解步骤](quickstart.zh-CN.md)检查快捷方式、转身、查看回复和找回原文。

## Build on Windows

On Windows x64, use Python 3.12 and the .NET Framework 4.8 C# compiler at the path above. Run the two commands in the first block from the repository root. The outputs are `dist\BailongAtelier-Setup.exe` and `dist\SHA256SUMS.txt`. Building and running the ten standard-library tests require neither the upstream archives nor the training environment. The compiler can change timestamps or build identifiers. Compare the published hash with the downloaded release, not a different build.

For a full acceptance test, import the two verified archives into a new installation. Before finishing, setup checks all 35 clips in seven outfits, the panel, chat UI and exit in an offscreen window with separate preferences. No Codex session is used for the test. To repeat the check, run the second command block from the installed version directory. A zero exit code means it passed. Back up any history before changing your installation. Keep user data and the assembled installation out of version control.

Run the third block from the repository root with the **installed Python runtime**. Adjust `$installed` for a custom path. The 20 installed tests check flight poses and chat recovery using local clips, temporary preferences and simulated responses and errors. They consume no account quota. Test both a clean install and an upgrade with an adjacent `1.0.0` folder. Setup checks version markers, frame counts and the hashes of animation and clothing caches before reusing them. The application code is assembled again. Follow the [illustrated guide](quickstart.en.md) to check shortcuts, turns, reading replies and restoring a failed message.

## 目录与接入方式 · Project layout

| Path | Responsibility |
| --- | --- |
| [installer](../installer) | Windows Forms wizard, checksums, private runtime and desktop launcher |
| [enhancements](../enhancements) | Wardrobe, dressing, holiday rules, playback, quota, message previews and controls |
| [integration](../integration) | Version-locked local edits containing only additions and instructions |
| [pipeline](../pipeline) | Local import, anti-aliasing, CPU inference, fitting and offline checks |
| [models](../models) | Inference graphs and model notes |
| [tests](../tests) | Standalone tests and a separate suite for the assembled app |

`.edits` 的第一行记录原始文件的 SHA-256。`@@ 40 2` 代表在原始文件第 40 行前插入随后的新代码，并跳过原始文件的两行。行号始终以未改动的输入为准。安装器对原始压缩包和待接入文件都做校验。版本不匹配时应重新做兼容测试。

The first line of each `.edits` file pins the required source file by SHA-256. A marker such as `@@ 40 2` inserts the following new lines before line 40 and skips two original lines. All positions refer to the unchanged input. The installer verifies both original archives and each input being edited. Matching a new upstream version requires new compatibility tests.

[许可边界 · Licensing](../NOTICE.md) · [离线安装 · Offline installation](offline.md)
