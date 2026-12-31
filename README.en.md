# Bailong Atelier · Rust desktop pet

[简体中文](README.md) · **English** · [Illustrated setup](docs/quickstart.en.md) · [Release v1.1.0](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.1.0)

Bailong lives on your Windows desktop. Right-click to chat, drag to move her, or double-click to check Codex allowance and reset times. Pick an outfit yourself or let the wardrobe change on holidays. The installer supports English and Chinese. The pet's interface is in Chinese, with the button labels translated below.

**[Get the Windows x64 installer](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.1.0/BailongAtelier-Setup.exe)** · **[Get the original Windows ZIP from the author](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip)**

## First time here?

1. Put `BailongAtelier-Setup.exe` and `bailong-desktop-pet-v0.5.1-windows-x64-webm.zip` in the same folder. **Leave the ZIP compressed.**
2. Run `BailongAtelier-Setup.exe`. Keep the desktop shortcut checked and click **Install**. Use **Select ZIP** if the archive is not detected.
3. Setup fits the outfits to all 35 animations locally. You can minimize or pause it. Click **Launch pet** when it finishes. Next time, use **Bailong Rust 1.1.0** on your desktop.

The [step-by-step guide](docs/quickstart.en.md) covers upgrades, offline installation, Codex setup and troubleshooting. The separate `BailongPet.exe` requires a compatible `app` directory. GitHub's **Source code** downloads are for developers.

## What's new

- **One chat window.** Right-click the pet or tray icon and choose **打开聊天** (Open chat). Closing the window, hiding the pet and restarting the app keep your selected conversation. Use **新对话** (New chat) or **聊天记录 → 我的对话** (History → My chats) to switch.
- **Independent drafts.** Synced Codex activity is read-only. **返回聊天** returns to your chat. If a session cannot be resumed, the original message is kept. The app does not silently start a different thread or resubmit it.
- **Short desktop notices, full messages in chat.** Select text, copy a complete reply, expand progress or jump to the latest message. Enter or Ctrl+Enter sends. Shift+Enter adds a line. You can draft the next message while waiting. Click **停止** to interrupt.
- **Rust and Win32 at runtime.** The pet runs without Python or Qt. The separate C# setup assistant uses isolated Python tools to prepare local clothing data.

## Everyday controls

| Goal | Action |
| --- | --- |
| Dress up | Right-click → 控制面板 (Control panel) → 衣橱 (Wardrobe). Preview a style and click 穿上这套 (Wear this). Choose original white, Christmas, Lunar New Year, Mid-Autumn, Halloween, Labour Day or Chinese National Day. |
| Play | Right-click for three quick actions. Open 动作 (Actions) in the panel for more. |
| Check usage | Double-click. Your signed-in Codex account supplies limits and reset times. [Public reset notices](https://codex-resets.com/zh-CN) are separate. Today's token totals require a compatible local dashboard. |
| Hide and restore | Choose 最小化桌宠. Click the pet's tray icon once to restore it. Check ∧ near the clock if needed. |
| Exit | Finish or stop active work, then right-click the pet or its tray icon → 退出桌宠. |

## Credits, privacy and development

Thanks to [jingh12312-rgb](https://github.com/jingh12312-rgb), creator of [Bailong Desktop Pet](https://github.com/jingh12312-rgb/bailong-desktop-pet). This is an independent project. Download the original animations from the [author's release](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1) for local import and follow the [asset terms](https://github.com/jingh12312-rgb/bailong-desktop-pet/blob/v0.5.1/ASSETS.md). The [older releases](https://github.com/yao56879-ai/Bailong-Atelier/releases) and [v1.0.2 outfit comparison video](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4) remain available.

Chat uses your local Codex sign-in. Sending a message contacts your configured provider and may use your allowance. Settings and conversations stay under `%LOCALAPPDATA%\BailongPet\Rust`. Never publish your profile or the installed asset folder. Codex task sync can be turned off in Settings.

[Build and test](docs/build.md) · [MIT license](LICENSE) · [Asset and dependency notices](NOTICE.md)
