# 白龙娘桌宠 · Bailong Atelier

**简体中文** · [English](README.en.md) · [看图安装](docs/quickstart.zh-CN.md) · [v1.1.0 发布页](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.1.0)

一只常驻 Windows 桌面的白龙娘。右键和她聊天，拖动换位置，双击看 Codex 剩余额度和重置倒计时。白色原装和六套节日服装可以手动试穿，也可以按节日自动换装。

**[下载 Windows x64 安装助手](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.1.0/BailongAtelier-Setup.exe)**　·　**[从原作者下载动画所在的 Windows ZIP](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip)**

## 第一次用，只下这两个文件

1. 点上面两个链接，把 `BailongAtelier-Setup.exe` 和 `bailong-desktop-pet-v0.5.1-windows-x64-webm.zip` 放进同一个文件夹。**ZIP 原样保留，无需解压。**
2. 双击 `BailongAtelier-Setup.exe` → 勾选「创建桌面快捷方式」→「开始安装」。如果没有自动识别，点「选择 ZIP」。
3. 首次准备会在本机生成 35 个动作的服装数据。可以最小化或暂停。完成后点「启动白龙娘」，以后双击桌面「白龙娘 Rust 1.1.0」。

[图解教程](docs/quickstart.zh-CN.md)包含升级、离线安装、聊天登录、找回桌宠和常见问题。直接下载 `BailongPet.exe` 只适合已有兼容 `app` 素材目录的用户。GitHub 的 **Source code** 供开发使用。

## 这次改了什么

- **只用一个聊天窗口。** 右键龙娘或系统托盘 →「打开聊天」。默认回到自己上次选择的对话。关窗、最小化和重启都能续聊。点「新对话」或在「聊天记录 → 我的对话」里选另一条，才会切换。
- **聊天和任务分开。** 「Codex 同步」只读。点「返回聊天」继续刚才的对话。输入框里的草稿按对话分别保存。续接失败会保留原消息，不自动开新线程或重复提交。
- **把重点留在气泡里。** 聊天窗口里可读完整回复、选中文字、复制整条、展开过程、回到最新。Enter 或 Ctrl+Enter 发送，Shift+Enter 换行。回复期间可输入下一句，点「停止」才会中断。
- **桌宠由 Rust + Win32 运行。** 日常启动无需 Python 或 Qt。独立安装助手用 C#，本机制作服装缓存时使用隔离的 Python 工具。

## 常用操作

| 想做什么 | 怎么操作 |
| --- | --- |
| 换装 | 右键 → 控制面板 → 衣橱，试穿后点「穿上这套」。支持圣诞、春节、中秋、万圣节、劳动节、国庆和白色原装。 |
| 互动 | 右键可直接贴贴、比心或庆祝。更多选项在「控制面板 → 动作」。 |
| 看额度 | 左键双击。个人额度和倒计时来自登录的 Codex，[公开重置公告](https://codex-resets.com/zh-CN)只供参考。今日 Token 统计需可选的本机看板。 |
| 收起与还原 | 右键 → 最小化桌宠。单击任务栏右下角的龙娘图标，必要时先点 ∧。 |
| 完全退出 | 等当前任务完成或先停止，右键龙娘或托盘图标 → 退出桌宠。 |

## 原作、隐私与开发

感谢 [jingh12312-rgb](https://github.com/jingh12312-rgb) 的[白龙桌宠](https://github.com/jingh12312-rgb/bailong-desktop-pet)。本仓库独立维护。原作角色动画由你从[原作者发布页](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1)下载，在本机导入。请遵守[素材使用说明](https://github.com/jingh12312-rgb/bailong-desktop-pet/blob/v0.5.1/ASSETS.md)。旧版用户可查看[历史发布](https://github.com/yao56879-ai/Bailong-Atelier/releases)和 [1.0.2 的服装修复对比视频](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4)。

聊天使用本机已登录的 Codex，会向所选服务发送消息，也可能消耗额度。个人设置和历史保存在 `%LOCALAPPDATA%\BailongPet\Rust`。请勿上传个人数据或包含原作素材的安装目录。可选的任务同步可在设置里关闭。

[源码构建与自检](docs/build.md) · [MIT 许可](LICENSE) · [素材与第三方声明](NOTICE.md)
