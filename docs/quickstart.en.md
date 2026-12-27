# Install Bailong Atelier or upgrade from 1.0.0

[English home](../README.en.md) · [中文图解](quickstart.zh-CN.md) · [v1.0.1 release](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.1)

**Already using Atelier 1.0.0?** Follow the upgrade steps below. New users and anyone who only has the original pet can go straight to [Download three files](#download-three-files).

## Upgrade from 1.0.0

1. Wait for your current task to finish. Right-click the pet and choose **控制面板 → 设置 → 退出桌宠** (Control panel → Settings → Quit). Closing the panel alone leaves the old version in the system tray.
2. [Download the new installer](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.1/BailongAtelier-Setup.exe) into a new folder. Put the two original v0.5.1 ZIPs beside it or select them in Setup. Use the table below to replace a missing ZIP.
3. Double-click the new EXE. If you used the default location last time, keep the default again. If you installed to `D:\Apps\BailongAtelier\1.0.0`, click **Change** by the installation folder and select just `D:\Apps`. Check that the path shown ends in `BailongAtelier\1.0.1`.
4. Go to [Run Setup](#run-setup). When the two version folders sit side by side, Setup checks the old runtime downloads and animation caches. It reuses verified files and prepares anything missing or damaged.

Both Atelier versions share preferences and chat history. To go back, quit 1.0.1 and launch 1.0.0 with its old shortcut. This changes the program version. Your history stays current. The original author's pet remains separate.

## Download three files

Use a Windows 10 or 11 x64 PC with about 2 GB of free space. Open Downloads, make a folder called Bailong, then save all three files there.

| Click to download | What to look for |
| --- | --- |
| [1. Atelier installer](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.1/BailongAtelier-Setup.exe) | `BailongAtelier-Setup.exe`, about 11 MB. This is the only file you run. |
| [2. Original Windows app and animations](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip) | `bailong-desktop-pet-v0.5.1-windows-x64-webm.zip`, about 237 MB |
| [3. Original author's source package](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-source.zip) | `bailong-desktop-pet-v0.5.1-source.zip`, about 114 KB |

**Leave both ZIPs compressed.** If a download doesn't start, expand **Assets** on the [Atelier release](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.1) or the [author's v0.5.1 release](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1) and match the names above. For the third file, choose the one ending in `-source.zip`. The automatic `Source code (zip)` and **Code → Download ZIP** archives will fail verification.

> This community installer is unsigned. To check the file, right-click an empty area in the download folder, open PowerShell there and run `Get-FileHash .\BailongAtelier-Setup.exe -Algorithm SHA256`. Compare all 64 characters with the [published checksum](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.1/SHA256SUMS.txt). Letter case doesn't matter. Stop if they differ. Leave Windows security protections on.

## Run Setup

1. Double-click **BailongAtelier-Setup.exe**. If Setup opens in Chinese, click **English** at the top right.
2. Check the two archive names against this screenshot. If a row is empty, click **Select ZIP** on that row. The D drive shown here is just an example.
3. Leave **Create a desktop shortcut** checked and click **Install**.

![Setup with both archives selected, a destination ending in 1.0.1 and the Install button at bottom right](setup.en.png)

On a first install, Setup normally downloads about 157 MB of runtime libraries. If downloads fail, see [offline setup](offline.md).

**Preparing the first set of outfits can take half an hour or longer.** Setup processes 4,426 frames across 35 animations on your PC. The percentage and frame count can stay still for a few minutes while Setup writes a long flight sequence to the cache. Leave Setup running. You can minimize it while you wait.

To take a break, click **Pause** and wait for “Paused” before closing. Reopen Setup with the same ZIPs and installation folder. Completed animations that pass verification can be skipped. An unfinished animation starts over.

![After installation, Launch pet is at the bottom right and Open is beside the installation folder](finish.en.png)

When you see “Your wardrobe is ready”, click **Launch pet**. If you didn't create a shortcut, click **Open** first so you can find `BailongAtelier.exe` next time.

## Everyday controls

The pet's controls are in Chinese. Match the bold labels below to the buttons on your screen.

- **Start the pet** by double-clicking **Bailong Atelier 1.0.1** on your desktop. Setup in Chinese creates **白龙娘增强版 1.0.1**. To locate the default installation, paste `%LOCALAPPDATA%\BailongAtelier\1.0.1` into File Explorer's address bar.
- **Check a flight turn** by right-clicking the pet and opening **控制面板 → 衣橱** (Control panel → Wardrobe). Choose **春节 → 穿上这套** (Lunar New Year → Wear). Under **动作 → 移动** (Actions → Movement), choose **向左飞** (Fly left) or **向右飞** (Fly right). The flowers follow the horns as she turns. Click **再播一次** (Play again) to repeat.
- **Go back to white** with **白色原装 → 穿上这套**. Turn on **节日自动换装** in the wardrobe to dress for holidays automatically.
- **Quit** with **控制面板 → 设置 → 退出桌宠**. If you can't see the pet, expand the hidden icons at the bottom right of the taskbar and right-click the tray icon to open the panel.

## Start a chat

You can skip this section if you only want outfits and animations. Chat uses your own Codex account and quota.

1. If Codex isn't working on this PC yet, follow the Windows tab of the [official installation guide](https://learn.chatgpt.com/docs/codex/cli). In a new terminal, run `codex login` and complete [sign-in](https://learn.chatgpt.com/docs/auth). Quit and reopen the pet.
2. Choose **控制面板 → 设置 → 打开对话** (Control panel → Settings → Open chat). Try “Please reply in one sentence.” Click **发送** (Send) or press `Ctrl+Enter`. Press `Enter` to add a line.
3. The bubble shows the main point. Click **详情** (Details) in the bubble or **查看回复** (View reply) above the input box for the full text. After a bubble closes, you can also open **设置 → 历史对话** (Settings → History).

**同步本机 Codex 任务** (Sync local Codex tasks) is off by default. Pet chat works with it off. Turning it on imports local Codex task progress and results into history. To continue a task from Codex, return to Codex.

## Find a missing reply

| What you see | What to do |
| --- | --- |
| Still waiting | Click **查看进展** (Progress). Avoid resending a task while it is running. |
| The bubble disappeared | Click **查看回复** (View reply) or open **历史对话** (History). |
| A send failed | Click **查看详情** (Details) and check whether the task already ran. The message returns to an empty input box. A newer draft is left in place. |
| An old message ended up in a synced task | Open **设置 → 历史对话**. Select the entry on the left. If the last turn was a failed manual message and the history editor is empty, click **找回原文** (Restore message) at the top right. |

![Sample history with a synced task selected, Restore message at top right and Send separately at bottom right](recovery.png)

The example above uses fictional messages. **找回原文** puts the text back into the editor for you to review. Sending takes a separate click. In a synced entry, **独立发送** (Send separately) starts a new chat in the default working folder. Include any context you need because the original task stays in Codex.

Chat can act on files in the task folder. Approve only actions you understand. For sign-in problems, check Codex first. Keep keys, verification codes, login files and personal chat logs out of messages and GitHub issues.

[Original author jingh12312-rgb](https://github.com/jingh12312-rgb) · [Original desktop pet](https://github.com/jingh12312-rgb/bailong-desktop-pet) · [More features and help](../README.en.md) · [Licensing](../NOTICE.md)
