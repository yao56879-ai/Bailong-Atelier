# Install or upgrade to Bailong Atelier 1.0.2

[English home](../README.en.md) · [中文图解](quickstart.zh-CN.md) · [Release page](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.2) · [Download the comparison video](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4)

| What do you have? | Start here |
| --- | --- |
| No pet yet, or just the original app | [Download three files](#download-three-files) |
| Atelier 1.0.1 or 1.0.0 | [Upgrade Atelier](#upgrade-atelier). Keep the two original ZIPs. |
| Atelier 1.0.2 already installed | [Check the new outfits](#check-the-new-outfits) |

## Upgrade Atelier

1. Let any task finish. Right-click the pet and choose **控制面板 → 设置 → 退出桌宠** (Control panel → Settings → Quit). Closing the panel alone leaves the old version in the system tray.
2. [Download Setup 1.0.2](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe) into a new folder. Put the two original v0.5.1 ZIPs beside it. Replace any missing files using the [download table](#download-three-files).
3. Double-click the new EXE. If you used the default folder last time, keep it. For an old installation at `D:\Apps\BailongAtelier\1.0.1`, click **Change** next to the installation folder and select just `D:\Apps`. Check that the new path ends in `BailongAtelier\1.0.2`.
4. Continue to [Run Setup](#run-setup). When version folders sit side by side, Setup can reuse verified files and update the six affected clothing tracks. It rebuilds missing or damaged clips from the originals.
5. Start **Bailong Atelier 1.0.2**. If the hat still drifts, check that you quit the old version and opened the shortcut labeled **1.0.2**.

**To roll back**, quit 1.0.2, then use your old shortcut for 1.0.1 or 1.0.0. Atelier versions share preferences and chat history. New messages stay in your history when you switch. The original author's app stays separate.

## Download three files

Use a Windows 10 or 11 x64 PC with about 2 GB of free space. Open Downloads, make a folder called Bailong, then save all three files there.

| Click to download | What to look for |
| --- | --- |
| [1. Atelier installer](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe) | `BailongAtelier-Setup.exe`, about 11 MB. This is the only file you run. |
| [2. Original Windows app and animations](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip) | `bailong-desktop-pet-v0.5.1-windows-x64-webm.zip`, about 237 MB |
| [3. Original author's source package](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-source.zip) | `bailong-desktop-pet-v0.5.1-source.zip`, about 114 KB |

**Leave both ZIPs compressed.** If a download doesn't start, expand **Assets** on the [Atelier release](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.2) or the [author's v0.5.1 release](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1) and match the names above. For the third file, choose the one ending in `-source.zip`. The automatic `Source code (zip)` and **Code → Download ZIP** archives will fail verification.

> This community installer is unsigned. To check the file, right-click an empty area in the download folder, open PowerShell there and run `Get-FileHash .\BailongAtelier-Setup.exe -Algorithm SHA256`. Compare all 64 characters against the `BailongAtelier-Setup.exe` line in the [published checksum file](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/SHA256SUMS.txt). Letter case doesn't matter. Stop if they differ. Leave Windows security protections on.

## Run Setup

1. Double-click **BailongAtelier-Setup.exe**. If Setup opens in Chinese, click **English** at the top right.
2. Check the two archive names against this screenshot. If a row is empty, click **Select ZIP** on that row. The D drive shown here is just an example.
3. Leave **Create a desktop shortcut** checked and click **Install**.

![Setup with both archives selected, a destination ending in 1.0.2 and the Install button at bottom right](setup.en.png)

On a first install, Setup normally downloads about 157 MB of runtime libraries. If downloads fail, see [offline setup](offline.md).

**Preparing the first set of outfits can take half an hour or longer.** Setup processes 4,426 frames across 35 animations on your PC. The percentage and frame count can stay still for a few minutes while Setup writes a long flight sequence to the cache. Leave Setup running. You can minimize it while you wait.

![Example progress screen with the frame count under the bar and Pause on the right](busy.en.png)

To take a break, click **Pause** and wait for “Paused” before closing. Reopen Setup with the same ZIPs and installation folder. Completed animations that pass verification can be skipped. An unfinished animation starts over.

![After installation, Launch pet is at the bottom right and Open is beside the installation folder](finish.en.png)

When you see “Your wardrobe is ready”, click **Launch pet**. If you didn't create a shortcut, click **Open** first so you can find `BailongAtelier.exe` next time.

## Check the new outfits

[Download the comparison video](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4) (MP4, about 15 MB, 28 seconds). You can watch it without installing anything. Double-click the downloaded file to play it. The Chinese labels read **修复前** (before, left) and **修复后** (after, right).

| Time | What to watch |
| --- | --- |
| 00:00 | Labor Day takeoff. The hard hat and gear clip stop when the head pauses. |
| 00:03 | Lunar New Year turn. Watch the flowers switch sides with the horns. |
| 00:08 | Christmas flight. The Santa hat keeps its shape at the top. |
| 00:11 | Halloween nap. The brim tilts as the pet leans against the pillow. |
| 00:14 | Mid-Autumn Festival. The white tail tip passes over the sleeve. |
| 00:17 | National Day. The glow stays visible between the fingers. |
| 00:21 | Folded arms. The gold sleeve covers the belt. |
| 00:24 | Running. The arm passes in front of the bow and tool pouch. |

**Try it on your desktop.** Right-click the pet and open **控制面板 → 衣橱** (Control panel → Wardrobe). Choose **劳动节 → 穿上这套** (Labor Day → Wear). Under **动作 → 移动** (Actions → Movement), click **向右飞** (Fly right) or **向右跑** (Run right). Click **再播一次** to replay. Switch to **春节** (Lunar New Year) and play **向左飞** (Fly left) to see the flowers turn with the horns.

## Everyday controls

The pet's controls are in Chinese. Match the bold labels below to the buttons on your screen.

- **Start the pet** by double-clicking **Bailong Atelier 1.0.2** on your desktop. Setup in Chinese creates **白龙娘增强版 1.0.2**. To locate the default installation, paste `%LOCALAPPDATA%\BailongAtelier\1.0.2` into File Explorer's address bar.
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
