# Install Bailong Atelier on Windows

[English home](../README.en.md) · [简体中文](quickstart.zh-CN.md)

Use 64-bit Windows 10 or 11. Allow at least 2 GB of free space. No developer tools are needed. **Download two files and run one of them.**

## 1. Put the files in the same folder

| Click a file to download it | What to do with it |
| --- | --- |
| [BailongAtelier-Setup.exe](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.1.0/BailongAtelier-Setup.exe) | This is the installer. You will run it in step 2. |
| [bailong-desktop-pet-v0.5.1-windows-x64-webm.zip](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip) | About 237 MB from [the original author](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1). Leave it zipped. |

If the download doesn't start, expand **Assets** on [our release page](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.1.0) or [the author's page](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1) and choose the exact filename above. Skip GitHub's **Source code** archives. The executables are unsigned. You can [check their SHA-256 hashes](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.1.0/SHA256SUMS.txt). Leave Windows security protections enabled.

## 2. Run the installer

Double-click **BailongAtelier-Setup.exe**. Click **English** if necessary. Look for the ZIP filename in green. If it isn't there, use **Select ZIP**. Leave the shortcut checked and click **Install**. The folder below is an example.

![ZIP detected, shortcut enabled and Install ready](images/ready-en.png)

First setup may download about 76 MB of tools. It fits the wardrobe to 4,426 frames on your computer. This may take over 30 minutes on slower machines. You can minimize the window. If you need to shut down, click **Pause** first. Resume in the same folder to reuse finished animations.

![Launch pet appears after setup](images/finish-en.png)

Click **Launch pet** to open the wardrobe. Next time, just use the **Bailong Rust 1.1.0** desktop shortcut.

## 3. Chat with Bailong

![Open chat is the second item on the right-click menu](images/menu.png)

1. For chat and personal allowance, install and sign in to Codex on this computer. The pet, wardrobe and actions also work offline.
2. Right-click the pet or its notification-area icon → **打开聊天** (Open chat, second item). Enter, Ctrl+Enter and **发送** send your message. Shift+Enter adds a line. Finish selecting any IME candidates before sending.
3. Closing the window or restarting the pet preserves the selected chat. Click **新对话** for a new chat. Use **聊天记录 → 我的对话** to select an older chat. **Codex 同步** shows read-only synced tasks. **返回聊天** takes you back to your draft.
4. For file tasks, click the folder at the lower left to choose the working directory. This keeps the same chat. Check permission requests before approving them. Your configured Codex service processes sent messages.
5. Desktop bubbles show a short summary. In chat, use **复制** to copy an entire message and **查看过程** to expand progress. After an error, check whether the task ran before resending. Look in the editor or use **恢复原消息** to recover the message.

## 4. Dress up, minimize and exit

- **Clothes** — Right-click → 控制面板 → 衣橱. Preview a style, then click 穿上这套. Enable 节日自动换装 to keep a daily outfit and switch on holidays.
- **Usage** — Double-click for your personal allowance and countdown. Public reset notices are separate. Today's totals require a compatible local usage dashboard.
- **Minimize** — Choose 最小化桌宠. Click the pet icon near the clock once to restore it. Check ∧ if it is hidden or leave full screen first.
- **Exit** — Choose 退出桌宠. Decide whether to stop active work. Closing chat or the panel leaves the pet running.

## Upgrade from a previous release

Exit the old pet. Reuse the unchanged original Windows ZIP and run the new installer. Choose the same parent location. Setup creates a separate `BailongAtelier\1.1.0` folder and checks nearby versions for compatible caches. On first launch it can import older preferences and chats. Rust keeps its own data under `%LOCALAPPDATA%\BailongPet\Rust`. Keep personal history and installed assets private.

## Troubleshooting

| Problem | Solution |
| --- | --- |
| I ran BailongPet.exe and it cannot find the artwork. | Use the two files from step 1. The app alone needs compatible assets. |
| The ZIP failed validation. | Download the author's unmodified v0.5.1 Windows x64 WebM archive. |
| The installer cannot download tools. | Get all four files from the URLs in [runtime.lock](../installer/runtime.lock). Keep their names, put them in a `deps` folder beside the installer and start it again. It checks file lengths and SHA-256. |
| A message did not send. | Check Codex sign-in, folder access and network. Keep your draft and try resuming later. Select 新对话 only if you want a separate conversation. |
| How can I check my installation? | Open a terminal in the app folder and run `.\BailongPet.exe --self-test --offline --show-result`. If setup failed, check `setup-error.txt` there. Remove personal paths before sharing diagnostics. |

[Advanced settings and builds](build.md) · [Credits and asset terms](../NOTICE.md)
