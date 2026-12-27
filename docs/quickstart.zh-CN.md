# 第一次装白龙娘，或从 1.0.0 升级

[返回中文主页](../README.md) · [English instructions](quickstart.en.md) · [v1.0.1 发布页](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.1)

**已经装过增强版 1.0.0？** 先看下面的升级步骤。第一次用，或只装过原作者的桌宠，请直接从[下载三个文件](#下载三个文件)开始。

## 从 1.0.0 升级

1. 等正在做的任务结束。右键龙娘，选 **控制面板 → 设置 → 退出桌宠**。只关面板，旧版还会留在托盘里。
2. [下载新版安装器](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.1/BailongAtelier-Setup.exe)，单独建个文件夹放它。把之前的两个原版 v0.5.1 ZIP 也放进来，或者稍后在安装器里选择。丢了哪个就从下表补哪个。
3. 双击新下载的 EXE。上次用默认位置的，这次也用默认位置。如果旧版在 `D:\Apps\BailongAtelier\1.0.0`，点 **更改位置**，只选 `D:\Apps`。确认窗口里显示的完整路径以 `BailongAtelier\1.0.1` 结尾。
4. 接着看[开始安装](#开始安装)。和旧版放在同一层时，安装器会检查旧运行包和动作缓存。通过校验的部分可以复用，其余部分会重新准备。

两个增强版共用偏好和聊天历史。旧程序仍在原处。想临时回到旧版，先退出 1.0.1，再用旧快捷方式启动 1.0.0。切回旧程序不会把历史还原到升级前。原作者的桌宠保持独立。

## 下载三个文件

适用于 Windows 10 或 11 的 x64 电脑。先留约 2 GB 可用空间。在“下载”里新建一个文件夹，比如“龙娘安装”，把下面三个文件存进去。

| 点击下载 | 下载好后怎么认 |
| --- | --- |
| [① 增强版安装器](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.1/BailongAtelier-Setup.exe) | `BailongAtelier-Setup.exe`，约 11 MB。只需双击这个文件 |
| [② 原作者的 Windows 版和角色动画](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip) | `bailong-desktop-pet-v0.5.1-windows-x64-webm.zip`，约 237 MB |
| [③ 原作者提供的源码包](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-source.zip) | `bailong-desktop-pet-v0.5.1-source.zip`，约 114 KB |

**两个 ZIP 都保持压缩状态。** 如果点链接没开始下载，在[增强版发布页](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.1)和[原作者 v0.5.1 发布页](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1)展开 **Assets**，按上表找文件。第三个文件一定要选名字以 `-source.zip` 结尾的那个。GitHub 自带的 `Source code (zip)` 和绿色 **Code → Download ZIP** 不能代替它。

> 这是未签名的社区安装器。核对下载来源时，可在文件夹空白处右键打开终端，运行 `Get-FileHash .\BailongAtelier-Setup.exe -Algorithm SHA256`，把结果和[本版校验文件](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.1/SHA256SUMS.txt)中的 64 位字符逐一核对。大小写不影响结果。如果不同，请停止安装。请保持 Windows 安全防护开启。

## 开始安装

1. 双击 **BailongAtelier-Setup.exe**。看到英文就点右上角的 **简体中文**。
2. 对照下图看两行 ZIP 文件名。空了一行就点旁边的 **选择 ZIP**。安装位置按自己电脑显示的为准，图里的 D 盘仅作示例。
3. 勾选 **创建桌面快捷方式**，点右下角 **开始安装**。

![两个文件都选好了，安装位置末尾为 1.0.1，右下角是开始安装](setup.zh.png)

第一次安装通常还要联网下载约 157 MB 运行库。接下来电脑会逐帧处理 35 段动作，共 4,426 帧。某些动作耗时较长，可以最小化窗口。如果下载失败，按[离线安装说明](offline.md)准备运行库。

需要中途离开时，点 **暂停安装**，等到“已暂停”再关闭。重新打开安装器时选择同样的两个 ZIP 和安装位置。已完成且校验通过的动作可以跳过，没完成的那段会重新做。

![衣橱准备好啦，右下角是启动白龙娘，安装位置右边可以打开目录](finish.zh.png)

看到“衣橱准备好啦”，点 **启动白龙娘**。若没有桌面快捷方式，先点 **打开目录**，以后双击那里的 `BailongAtelier.exe`。

## 每天怎么用

- **启动**　双击桌面上带版本号的 **白龙娘增强版 1.0.1**。英文安装界面创建的名字是 **Bailong Atelier 1.0.1**。默认安装目录是 `%LOCALAPPDATA%\BailongAtelier\1.0.1`，可整行粘贴到文件资源管理器地址栏。
- **试试转身**　右键龙娘进入 **控制面板 → 衣橱**，选 **春节 → 穿上这套**。进入 **动作 → 移动**，点 **向左飞** 或 **向右飞**。转到背面时，两侧花饰会跟着龙角换边。点 **再播一次** 可以重看。
- **换回平时的衣服**　选 **白色原装 → 穿上这套**。希望节日自动换衣服，就在衣橱里开启 **节日自动换装**。
- **退出**　点 **控制面板 → 设置 → 退出桌宠**。看不到龙娘时，先在任务栏右下角展开隐藏图标，右键托盘里的龙娘打开控制面板。

## 第一次聊天

只想换装或看动作，可以跳过这一节。聊天使用你在本机登录的 Codex 账号和额度。

1. 如果电脑上还不能用 Codex，请按 [Codex 官方安装指南](https://learn.chatgpt.com/docs/codex/cli)的 Windows 步骤安装。打开新终端，输入 `codex login`，按[官方登录说明](https://learn.chatgpt.com/docs/auth)完成登录，再退出并重新启动桌宠。
2. 点 **控制面板 → 设置 → 打开对话**。发一句“你好，请只回复一句话。” 点 **发送** 或按 `Ctrl+Enter`，单按 `Enter` 可以换行。
3. 气泡会给出重点。想看完整内容，点气泡里的 **详情** 或输入框上方的 **查看回复**。气泡消失后，也可以从 **设置 → 历史对话** 打开记录。

**同步本机 Codex 任务** 默认关闭。普通聊天不用开启它。开启后，本机 Codex 的任务进展和结果会进入本机历史。继续原任务请回到 Codex。

## 发出去后没看见回复

| 现在看到什么 | 下一步点哪里 |
| --- | --- |
| 正在等回复 | 点 **查看进展**。任务还在运行时，先别重复发送。 |
| 气泡消失了 | 点 **查看回复** 读全文，或打开 **历史对话**。 |
| 发送失败 | 点 **查看详情**，先确认任务有没有执行过。若输入框原本是空的，失败消息会填回来。新草稿会保留。 |
| 升级前有一句话发到了同步记录里 | 打开 **设置 → 历史对话**，选左侧相应记录。若最后一条手动消息发送失败，且下方输入框为空，点右上角的 **找回原文**。 |

![示例聊天，左侧选中了同步记录，右上角有找回原文，右下角有独立发送](recovery.png)

上图使用演示消息。**找回原文** 只把文字放回输入框。检查一遍，再决定是否发送。同步记录下的 **独立发送** 会从默认任务文件夹开始一段新对话，原任务内容不会跟过去。需要上下文时，请补充必要的信息。

聊天可以操作任务文件夹。只批准你理解的操作。遇到登录错误，请先在 Codex 中检查登录状态。请勿在聊天或 GitHub 问题中粘贴密钥、验证码、登录文件或完整历史。

[原作者 jingh12312-rgb](https://github.com/jingh12312-rgb) · [原版桌宠](https://github.com/jingh12312-rgb/bailong-desktop-pet) · [更多问题与功能](../README.md) · [开源范围](../NOTICE.md)
