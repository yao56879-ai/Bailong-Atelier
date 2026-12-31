# 第一次安装白龙娘 Rust 版

[返回首页](../README.md) · [English](quickstart.en.md)

适用于 Windows 10 / 11 x64，建议预留至少 2 GB。不用装开发工具。**只要下载两个文件，运行其中一个。**

## 1　把两个文件放在一起

| 点文件名下载 | 下载后怎么做 |
| --- | --- |
| [BailongAtelier-Setup.exe](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.1.0/BailongAtelier-Setup.exe) | 这是安装助手，稍后双击它。 |
| [bailong-desktop-pet-v0.5.1-windows-x64-webm.zip](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip) | 来自[原作者](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1)，约 237 MB。保留 ZIP，别解压。 |

下载没有开始时，打开[本项目的发布页](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.1.0)或[原作者发布页](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1)，展开 **Assets**，按表中的完整文件名选。不要选 **Source code**。程序未做商业代码签名，可在[校验文件](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.1.0/SHA256SUMS.txt)中核对哈希。请保持 Windows 的安全防护开启。

## 2　双击安装助手

看到下图时，检查绿色文件名。若仍显示「选择 ZIP」，点它选中刚下载的压缩包。保留快捷方式的勾，点「开始安装」。安装位置可以改，图中路径只是示例。

![已选中 Windows ZIP 的安装页](images/ready-zh.png)

第一次通常还需要下载约 76 MB 的制作工具。助手会在本机处理 4,426 帧，慢一些的电脑可能超过半小时。可以最小化窗口。中途要关机，先点「暂停安装」，下次选同一位置，将复用已做完的动作。

![安装完成，右下角启动白龙娘](images/finish-zh.png)

点「启动白龙娘」。首次会打开衣橱。以后只需双击桌面「白龙娘 Rust 1.1.0」，不用再运行安装助手。

## 3　打开聊天

![右键菜单，第二项为打开聊天](images/menu.png)

1. 想聊天或看个人额度，先在本机安装并登录 Codex。只换衣服、拖动和播放动作可以离线用。
2. 右键龙娘或右下角托盘图标 → **打开聊天**。输入问题后按 **Enter**，也可以点「发送」或按 Ctrl+Enter。**Shift+Enter** 换行。中文输入法选词期间，先确认候选字。
3. 关掉窗口再打开会回到同一对话。要换话题，点「新对话」。找回旧聊天，点「聊天记录 → 我的对话」。临时去看「Codex 同步」不会切换当前聊天，点「返回聊天」即可。
4. 若要请她处理文件，先点输入框左下角的文件夹选好工作目录，核对每次权限请求。切换目录不清空对话。发送内容会交给本机配置的 Codex 服务处理。
5. 长回复在桌面气泡里显示重点。在聊天窗口点「复制」复制整条，点「查看过程」展开进展。报错或中断后先确认任务有没有完成，再检查输入框或点「恢复原消息」，由你决定是否重发。

## 4　换衣服、收起与退出

- **换装**　右键 → 控制面板 → 衣橱。点衣服试穿，再点「穿上这套」。打开「节日自动换装」后，平日穿你选定的日常服。
- **额度**　左键双击。个人额度和重置倒计时以账号返回的数据为准。公开重置公告是另一项参考。没有本机统计工具时，今日 Token 一栏会提示暂不可用。
- **收起**　右键 → 最小化桌宠。想叫她回来，点任务栏时钟旁的 ∧，单击龙娘图标。全屏应用状态下也可以先退出全屏。
- **退出**　右键 → 退出桌宠。若任务仍在进行，先决定是否停止。关闭聊天和关闭控制面板都不会退出桌宠。

## 从旧版升级

先退出在用的旧桌宠。下载新的安装助手和上面的 Windows ZIP，原来没改过的 ZIP 可以复用。选择原来的安装位置，新版会使用 `BailongAtelier\1.1.0` 子目录，尽量复用相邻版本校验通过的动作。旧版历史和设置首次导入后，Rust 使用自己的数据目录 `%LOCALAPPDATA%\BailongPet\Rust`。**请不要把旧版 EXE 所在目录直接覆盖，也不要把个人历史或整个安装目录发给别人。**

## 常见问题

| 遇到什么 | 怎么处理 |
| --- | --- |
| 只下了 BailongPet.exe，提示缺少素材 | 回到第 1 步。这个 EXE 供已有兼容素材目录的用户使用。 |
| 提示 ZIP 不匹配 | 重新下载原作者 v0.5.1 的 Windows x64 WebM 版，保持原样。 |
| 本机无法下载制作工具 | 从 [runtime.lock](../installer/runtime.lock) 按每行最后的网址下载全部 4 个文件，原名存到安装助手旁的 `deps` 文件夹，再运行安装助手。它会检查文件大小和 SHA-256。 |
| 消息没有发出去 | 检查 Codex 登录状态、所选文件夹和网络。旧线程暂时无法续接时消息会保留，想另起一条才点「新对话」。 |
| 想检查安装 | 打开安装目录，在终端中运行 `.\BailongPet.exe --self-test --offline --show-result`。安装中断可在该目录查看 `setup-error.txt`，先去除个人路径再反馈。 |

[高级设置与构建](build.md) · [原作者和素材说明](../NOTICE.md)
