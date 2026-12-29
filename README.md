# 白龙娘衣橱 · Bailong Atelier

**简体中文** · [English](README.en.md) · [图解安装与升级](docs/quickstart.zh-CN.md) · [v1.0.2 发布页](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.2)

给 [jingh12312-rgb](https://github.com/jingh12312-rgb) 的[白龙桌宠](https://github.com/jingh12312-rgb/bailong-desktop-pet)换上节日装。保留白色原装，另有圣诞、春节、中秋、万圣节、劳动节和国庆六套衣服。平时可以手动试穿，也可以开启节日自动换装。

**[下载 Windows 安装器 v1.0.2](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe)**　·　**[下载 28 秒修复前后对比视频](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4)**（MP4，约 15 MB）

第一次安装需要 **1 个 EXE 和 2 个原版 ZIP**。[点这里下载三个文件](#下载三个安装文件)，放在同一个文件夹，只双击 EXE。已装过增强版的用户可以[直接看升级步骤](#从旧版升级)。

![春节花梳、劳动节安全帽、中秋月冠、国庆星冠、万圣节巫师帽和圣诞帽](docs/accessories.zh.png)

## v1.0.2 修好了什么

- **起飞和歪头**　帽檐跟随两只龙角的倾斜角度。停顿时，帽子和发夹也跟着停下。飞到最高点时，较高的帽子和角色一起调整位置，保留帽型。
- **转身和倒飞**　耳边的发夹跟着发结移动。春节花梳和小花分别固定在两侧龙角上，侧身时远侧的装饰逐渐被遮住。
- **衣袖和前景**　跑步、交叉手臂时，衣袖遮住身后的领结和腰饰。抱尾巴时露出白色尾尖，比心时保留手指间的光。

[对比视频](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Before-After.mp4)左边是修复前，右边是修复后。先看开头的安全帽，再看 00:14 的尾巴和 00:24 的跑步。[图解教程](docs/quickstart.zh-CN.md#验证换装效果)列出了回放动作的按钮。

这次按 35 段动画、4,426 帧检查了白色原装和六套节日装。原画接近静止的 282 对相邻帧中，头顶定位点的最大偏移从 5.29 逻辑像素降至 0。这个指标只衡量停顿时的晃动。[检查方法](docs/build.md)

## 从旧版升级

1. 使用增强版 1.0.1 或 1.0.0 时，等任务结束，右键桌宠选 **控制面板 → 设置 → 退出桌宠**。
2. 把[新版安装器](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe)和之前的两个 v0.5.1 ZIP 放在一起。双击新版 EXE，沿用上次的安装位置。新目录以 `BailongAtelier\1.0.2` 结尾。
3. 安装完成后，双击 **白龙娘增强版 1.0.2**。原快捷方式仍会启动旧版。增强版之间共用设置和聊天历史，原作者的桌宠独立保留。

安装器会复用校验通过的运行包和动画缓存，重新处理受影响的六段衣料。自定义路径、暂停和回退见[图解教程](docs/quickstart.zh-CN.md)。

## 下载三个安装文件

本项目开源的是增强工具。原版程序、源码和动画由[原作者发布](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1)，安装器会在你的电脑上导入。感谢原作者！

准备一台 Windows 10 或 11 的 x64 电脑，建议留出 2 GB 空间。普通用户不需要装 Python、Git 或显卡工具。

| 点文件名下载 | 来自哪里 | 用途 |
| --- | --- | --- |
| [BailongAtelier-Setup.exe](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/BailongAtelier-Setup.exe) | 本项目 | 约 11 MB，双击这个文件 |
| [bailong-desktop-pet-v0.5.1-windows-x64-webm.zip](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-windows-x64-webm.zip) | 原作者 | 约 237 MB，提供角色和动作 |
| [bailong-desktop-pet-v0.5.1-source.zip](https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/download/v0.5.1/bailong-desktop-pet-v0.5.1-source.zip) | 原作者 | 约 114 KB，提供匹配的原版源码 |

> **两个 ZIP 都不要解压。** 手动找文件时，在原作者 v0.5.1 页展开 **Assets**，认准文件名末尾的 `-source.zip`。GitHub 自动生成的 `Source code (zip)`、`Source code (tar.gz)` 和绿色 Code 菜单里的 Download ZIP 都无法通过本版校验。

1. 新建一个文件夹，把上面三个文件放在一起。等浏览器全部下载完成。
2. 双击 **BailongAtelier-Setup.exe**。安装器会找同一文件夹里的两个 ZIP。看到“选择 ZIP”时点它，选上表对应的文件。
3. 确认两行文件名，保留“创建桌面快捷方式”，点 **开始安装**。安装器会核验文件，首次联网下载约 157 MB 的运行库，然后在本机处理 35 段动作、4,426 帧。**首次安装可能需要半小时或更久**。写入动作缓存时，进度条可能有几分钟不动。可以最小化窗口，等待完成。
4. 看到“衣橱准备好啦”，点 **启动白龙娘**。第一次会打开控制面板。在 **衣橱** 选 **劳动节 → 穿上这套**，然后在 **动作 → 移动** 点 **向右飞**，看帽檐和耳边齿轮。
5. 以后双击桌面上的 **白龙娘增强版 1.0.2** 即可。也可以在安装目录双击 `BailongAtelier.exe`。不用再运行安装器或原版 EXE。

![安装器找到两个 ZIP 后的界面，安装目录仅为示例](docs/setup.zh.png)

点了“暂停安装”后，请等它显示“已暂停”再关掉。继续时重新打开安装器，选择相同的压缩包和安装位置。已做完且通过校验的动作会直接跳过，未完成的那段会重做。

安装器可以在右上角切换中英文。桌宠的控制面板和聊天界面使用中文。

## 在桌面上怎么用

| 想做什么 | 操作 |
| --- | --- |
| 移动、互动 | 按住左键拖动，单击随机互动。靠近屏幕左右边缘可以吸边，再点一下展开。 |
| 打开控制面板 | 右键桌宠或托盘图标，点 **控制面板**。右键还保留了贴贴、比心和庆祝。 |
| 换衣服 | 进 **衣橱**，点衣服预览，再点 **穿上这套**。选“白色原装”可以还原。 |
| 节日自动换装 | 在衣橱打开 **节日自动换装**。按电脑日期判断，平时穿手动选中的衣服。节日当天手动选择会优先到当天结束。 |
| 播放更多动作 | 进 **动作 → 移动**，点 **向左飞** 或 **向右飞** 看转身。还有互动、工作和待机动作。 |
| 调节大小和周额度 | 进 **设置**，调整桌宠与气泡大小，切换自由移动、音效和周额度。双击桌宠可查看额度详情。 |
| 打开聊天 | 进 **设置 → 打开对话**。点发送或按 `Ctrl+Enter`，按 `Enter` 换行。长回复的气泡只摘出重点，点气泡 **详情** 或输入框上方的 **查看回复** 看全文。 |
| 退出与找回 | 点 **控制面板 → 设置 → 退出桌宠**。关掉面板只会收起面板。隐藏后可到任务栏右下角的托盘里找回，也可再次双击快捷方式。 |

节日规则包括平安夜和圣诞节、除夕至正月初七、农历八月十五、10 月 31 日、5 月 1 日及 10 月 1 至 7 日。中秋与国庆重合时优先中秋。农历日期表覆盖 2000 至 2099 年。

## 第一次对话

换装和动作可以离线用。**对话与额度需要本机能找到已登录的 Codex**，会使用你自己的账号和额度。

1. 已安装并能使用 Codex 的用户可直接试第 3 步。其余用户打开 [Codex 官方安装指南](https://learn.chatgpt.com/docs/codex/cli)，在安装选项中选择 Windows，按官方步骤安装。
2. 打开一个新终端，输入 `codex login`，在官方页面完成[登录](https://learn.chatgpt.com/docs/auth)。退出并重新打开桌宠，让它读到新的环境配置。
3. 右键桌宠，进入 **控制面板 → 设置 → 打开对话**。试着发“你好，只用一句话介绍一下自己。” 收到回复就连通了。

在 **历史对话** 里打开“Codex 同步”记录，只会查看该任务。在该窗口点 **独立发送** 会用默认任务目录开始新对话，不会附带原任务内容。要继续原任务，请回到 Codex。此前误发到同步记录的消息可按[图解教程](docs/quickstart.zh-CN.md)找回。

原版对话具备执行工作任务的能力。首次试用请用默认的任务目录，或选择空文件夹。只批准你理解的操作。无需向桌宠、作者或 GitHub 提供任何密钥、登录文件或验证码。

## 遇到问题

- **没有找到安装器**　打开[本项目发布页](https://github.com/yao56879-ai/Bailong-Atelier/releases/tag/v1.0.2)，在 Assets 里点 `BailongAtelier-Setup.exe`。仓库的源码压缩包里不含成品 EXE。
- **提示文件不匹配**　从上表重新下载原版 v0.5.1 的两个指定文件。不要给其他版本改名。安装器会比对完整的 SHA-256。
- **运行库下载失败**　检查网络后重试，或按[离线准备教程](docs/offline.md)把依赖放到安装器旁的 `deps` 文件夹。
- **Windows 提醒发布者未知**　这个社区版本没有代码签名。先核对仓库地址和[校验文件](https://github.com/yao56879-ai/Bailong-Atelier/releases/download/v1.0.2/SHA256SUMS.txt)。打开 PowerShell，在下载目录运行 `Get-FileHash .\BailongAtelier-Setup.exe -Algorithm SHA256`。请与校验文件中 `BailongAtelier-Setup.exe` 那一行比较。不一致就停止，保留系统安全防护。
- **龙娘看不见**　先退出全屏应用。双击增强版快捷方式，或右键托盘图标进入控制面板，点“显示桌宠”。
- **发出后没看到回复**　先点小对话框上的 **查看进展**、**查看回复** 或 **查看详情**。若显示失败，先到历史里确认任务是否已经执行，再手动决定是否重发。检查 Codex 本身是否能运行和登录。若放在自定义位置，可将用户环境变量 `BAILONG_CODEX` 指向 `codex.exe` 后重启桌宠。额度未提供时面板显示空值，缓存会明确标注。
- **找不到启动文件**　默认安装位置为 `%LOCALAPPDATA%\BailongAtelier\1.0.2`。把它粘贴到文件资源管理器地址栏，双击 `BailongAtelier.exe`。

## 隐私与开源范围

- 动画解码、边缘清理、衣物定位和缓存生成都在本机完成。安装器只从 Python 官方站和 PyPI 的文件站下载锁定的运行包。它不上传你的 ZIP、聊天或设置。
- 对话通过本机 Codex 发往所配置的服务。额度会定时查询。**同步本机 Codex 任务**默认关闭，开启后会读取本机桌面任务的进度与结果，并保存在本机对话历史中。
- 本版默认将历史保存在 `%LOCALAPPDATA%\BailongAtelier\conversations.json`。卸载前先退出，保留需要的历史与任务文件，仅把安装版本目录及快捷方式移到回收站。请勿公开历史、日志、安装目录或动画缓存。
- [MIT](LICENSE) 适用于本项目独立开发的增强部分。原作另见[作者主页](https://github.com/jingh12312-rgb)、[原仓库](https://github.com/jingh12312-rgb/bailong-desktop-pet)、[原作说明](https://github.com/jingh12312-rgb/bailong-desktop-pet#readme)和[美术素材说明](https://github.com/jingh12312-rgb/bailong-desktop-pet/blob/main/ASSETS.md)。完整边界见 [NOTICE](NOTICE.md)。本项目由社区独立维护，与原作者及 OpenAI 没有官方隶属关系。

[从源码构建与测试](docs/build.md) · [衣物模型说明](models/README.md) · [提交问题前先移除私人信息](https://github.com/yao56879-ai/Bailong-Atelier/issues)
