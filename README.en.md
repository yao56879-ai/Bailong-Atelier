# Bailong Atelier · 白龙娘衣橱

[简体中文](README.md) · **English** · [Illustrated setup and upgrade](docs/quickstart.en.md) · [v1.0.2 release](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.2)

A holiday wardrobe for [Bailong Desktop Pet](https://github.com/jingh12312-rgb/bailong-desktop-pet) by [jingh12312-rgb](https://github.com/jingh12312-rgb). Keep the original white outfit or choose one of six looks for Christmas, Lunar New Year, Mid-Autumn Festival, Halloween, Labor Day and Chinese National Day. Pick an outfit yourself or switch automatically on holidays.

**[Download Windows Setup v1.0.2](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe)** · **[Download the 28-second before-and-after video](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4)** (MP4, 15 MB)

First install? [Download one EXE and two original ZIPs](#first-install-in-five-steps) into the same folder. Run the EXE and leave both ZIPs compressed. Already using Atelier? [Skip to the upgrade steps](#upgrade-an-existing-installation).

![Six headpieces, from plum blossoms and a hard hat to a crescent, a star crown, a witch hat and a Santa hat](docs/accessories.en.png)

## What changed in v1.0.2

- **Takeoff and head tilts.** The brim follows the angle of the horns. The hat and clip stay still when the drawing pauses. At the top of a flight, the pet and tall hats move together to leave room for the tip.
- **Turns and backward flight.** The hair clip follows the knot beside the ear. The Lunar New Year comb and flower follow separate horns. The far ornament slips out of sight as the head turns.
- **Sleeves and foreground details.** Moving sleeves cover the bow and belt when the pet runs or folds her arms. The white tail tip and the glow between her fingers stay visible.

In the [slow-motion comparison](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4), the **left** side shows the old behavior and the **right** side shows the fix. Watch the hard hat at the start, the tail at 00:14 and the running sleeve at 00:24. The [illustrated guide](docs/quickstart.en.md#check-the-new-outfits) includes an English viewing guide and the exact Chinese buttons to replay these actions.

We checked the white outfit and all six holiday outfits across 4,426 frames in 35 clips. Across 282 nearly still frame pairs, the largest shift of the crown attachment dropped from 5.29 logical pixels to zero. This measures drift during holds. [Test details](docs/build.md)

## Upgrade an existing installation

1. If you use Atelier 1.0.1 or 1.0.0, let any task finish, then right-click the pet and choose **控制面板 → 设置 → 退出桌宠** (Control panel → Settings → Quit).
2. Put [the new installer](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe) beside the same two original v0.5.1 ZIPs. Double-click the new EXE and keep the same installation location. The new folder ends in `BailongAtelier\1.0.2`.
3. Start **Bailong Atelier 1.0.2**. Your old shortcut still opens the earlier version. Atelier versions share preferences and chat history. The original author's app stays separate.

Setup reuses verified libraries and animation caches and updates the six affected clothing tracks. See the [illustrated guide](docs/quickstart.en.md) for custom folders, pausing and rollback.

## First install in five steps

This repository contains the open-source enhancement. Setup imports the original program, source and animations from [the author's release](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1) on your PC. Setup supports English and Simplified Chinese. The pet's controls and chat UI are in Chinese.

Use a Windows 10 or 11 x64 PC with about 2 GB of free space. You do not need to install Python, Git or GPU tools.

| Click to download | Publisher | What it does |
| --- | --- | --- |
| [BailongAtelier-Setup.exe](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe) | This project | About 11 MB. This is the file you run. |
| [bailong-desktop-pet-v0.5.1-windows-x64-webm.zip](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip) | Original author | About 237 MB, including the character and animations |
| [bailong-desktop-pet-v0.5.1-source.zip](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-source.zip) | Original author | About 114 KB, containing the matching source |

> **Leave both ZIPs compressed.** If you download manually, expand **Assets** under the author’s v0.5.1 release. Pick the file ending in `-source.zip`. GitHub's automatic `Source code (zip)`, `Source code (tar.gz)` and the green Code menu’s Download ZIP have different checksums.

1. Create a folder and save all three files in it. Wait for the downloads to finish.
2. Double-click **BailongAtelier-Setup.exe**. Use the language button in the upper right if needed. Setup finds the two ZIPs beside it. If a file is missing, click **Select ZIP** next to the matching row.
3. Leave **Create a desktop shortcut** checked and click **Install**. Setup verifies the archives, downloads about 157 MB of runtime libraries, then processes 4,426 frames across 35 animations on your PC. **A first install can take half an hour or longer.** The progress bar may stay still for a few minutes while Setup writes a clip to the cache. You can minimize the window.
4. When you see “Your wardrobe is ready”, click **Launch pet**. The control panel opens. Pick **劳动节** (Labor Day) and click **穿上这套** (Wear). Under **动作 → 移动**, click **向右飞** (Fly right) to watch the brim and the gear by the ear.
5. Next time, double-click the **Bailong Atelier 1.0.2** desktop shortcut or `BailongAtelier.exe` in the installation folder. You only need Setup for installation.

![Bailong Atelier installer after finding both archives, with an example destination](docs/setup.en.png)

Click **Pause** and wait for “Paused” before closing Setup. To resume, reopen Setup and choose the same archives and location. Completed clips with valid checksums are reused. The unfinished clip starts over.

## Everyday controls

| To do this | Use these controls |
| --- | --- |
| Move and interact | Drag with the left mouse button. Click for a random action. Drag to the left or right edge to dock, then click to expand. |
| Open the panel | Right-click the pet or the tray icon and choose **控制面板**. The other shortcuts are 贴贴 (Cuddle), 比心 (Make a heart) and 庆祝 (Celebrate). |
| Change outfits | Open **衣橱** (Wardrobe), select an outfit to preview it and click **穿上这套** (Wear). **白色原装** restores the original white outfit. |
| Dress for holidays | Turn on **节日自动换装**. The calendar follows your computer’s date. A manual choice on a holiday takes priority until midnight. Your chosen everyday outfit returns between holidays. |
| Play other animations | Go to **动作 → 移动** (Actions → Movement). Choose **向左飞** (Fly left) or **向右飞** (Fly right) to see the turn. |
| Adjust size and quota | Open **设置** (Settings) to adjust pet and bubble size, movement, sound and weekly quota visibility. Double-click the pet for quota details. |
| Chat | Choose **设置 → 打开对话**. Click 发送 or press `Ctrl+Enter` to send. `Enter` adds a line. A long reply gets a short preview. Click **详情** (Details) or **查看回复** (View reply) to read the full message. |
| Exit or bring her back | Choose **控制面板 → 设置 → 退出桌宠**. Closing the panel alone leaves the pet running. Use the tray icon or launch the shortcut again to find a hidden pet. |

The schedule covers December 24–25, Lunar New Year’s Eve through the seventh day of the first lunar month, the fifteenth day of the eighth lunar month, October 31, May 1 and October 1–7. Mid-Autumn takes priority on overlapping dates. The lunar calendar covers 2000–2099.

## Your first conversation

Outfits and animations work offline after setup. **Chat and quota require a signed-in local Codex installation**. Usage belongs to your account.

1. If Codex already works on this PC, skip to step 3. Otherwise follow the Windows tab of the [official Codex installation guide](https://learn.chatgpt.com/docs/codex/cli).
2. Open a new terminal, run `codex login` and finish [sign-in](https://learn.chatgpt.com/docs/auth) on the official page. Quit and reopen the pet so it sees the new configuration.
3. Right-click the pet. Choose **控制面板 → 设置 → 打开对话**. Try “Please introduce yourself in one sentence.” A reply confirms that the connection works.

In **历史对话** (History), a **Codex 同步** entry displays an imported task. **独立发送** (Send separately) starts a fresh pet chat in the default working folder without the imported task’s context. Resume the original task in Codex. The [illustrated guide](docs/quickstart.en.md) explains how to recover an older failed message.

The original chat can perform tasks in a working folder. Start with the default task directory or an empty folder and approve only actions you understand. Keep credentials, login files and verification codes out of the chat and GitHub.

## Troubleshooting

- **Message sent but no visible reply?** Click **查看进展** (Progress), **查看回复** (View reply) or **查看详情** (Details) in the compact composer. If the request failed, check whether the task ran before deciding to resend.
- **Can't find Setup?** Open [this release](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.2), expand Assets and choose `BailongAtelier-Setup.exe`. GitHub’s source archives do not contain the finished EXE.
- **Archive mismatch?** Download the two specific v0.5.1 ZIPs in the table again. Renaming another version will fail the SHA-256 check.
- **A runtime download failed?** Retry after checking your connection, or follow the [offline guide](docs/offline.md) to prepare the `deps` folder beside Setup.
- **Unknown publisher warning?** This community build is unsigned. Use the `BailongAtelier-Setup.exe` line in the checksum file. Verify the repository and the [published checksum](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/SHA256SUMS.txt). Run `Get-FileHash .\BailongAtelier-Setup.exe -Algorithm SHA256` in PowerShell from the download folder. Stop on a mismatch. Keep Windows security protections enabled.
- **Can't see the pet?** Leave full-screen mode. Double-click the shortcut, or right-click the tray icon, open the control panel and select **显示桌宠** (Show pet).
- **Outfits work but chat doesn't?** Check that Codex itself can run and sign in. If needed, set the user environment variable `BAILONG_CODEX` to the full path of `codex.exe` and restart the pet. Unavailable quota stays blank and cached readings are marked.
- **Lost the shortcut?** Paste `%LOCALAPPDATA%\BailongAtelier\1.0.2` into File Explorer's address bar and run `BailongAtelier.exe` if you used the default location.

## Privacy and scope

- Animation decoding, edge cleanup, outfit fitting and cache generation run on your PC. Setup downloads pinned dependencies from the Python website and PyPI file host. It does not upload your ZIPs, conversations or preferences.
- Chat goes through local Codex to your configured service. Quota checks run periodically. **同步本机 Codex 任务** (Sync local Codex tasks) is off by default. Enabling it reads local desktop task progress and results into the pet's local history.
- History defaults to `%LOCALAPPDATA%\BailongAtelier\conversations.json`. To uninstall, quit the pet, preserve your history and task files, then move only the version folder and shortcut to the Recycle Bin. Keep logs, installed files and generated caches private.
- [MIT](LICENSE) covers the independent enhancements. See the [author](https://github.com/jingh12312-rgb), [original repository](https://github.com/jingh12312-rgb/bailong-desktop-pet), [upstream README](https://github.com/jingh12312-rgb/bailong-desktop-pet#readme), [asset terms](https://github.com/jingh12312-rgb/bailong-desktop-pet/blob/main/ASSETS.md) and [NOTICE](NOTICE.md). This community project has no official affiliation with the author or OpenAI.

[Build and test](docs/build.md) · [Garment models](models/README.md) · [Report a problem without sharing private data](https://github.com/yao56879-ai/Bailong-Atelier/issues)
