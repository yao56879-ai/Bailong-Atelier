# 运行库下载慢或需要离线安装 · Offline setup

[中文说明](../README.md) · [English guide](../README.en.md)

通常直接运行安装器就可以。只有自动下载失败，或目标电脑不能联网时，才需要准备下面的文件。

从 1.0.1 或 1.0.0 升级时，先按[升级图解](quickstart.zh-CN.md)选择与旧版同级的安装目录。旧版已下载的运行包通过校验后可以复用。两个原版 ZIP 仍然需要。

1. 用可以联网的电脑准备[主教程里的三个文件](../README.md)。保留两个原版 ZIP。
2. 在安装器 EXE 旁边新建一个叫 `deps` 的文件夹。点下表的 8 个文件名，全部存到 `deps` 里。保留原名及扩展名，不用解压或双击。
3. 把整个文件夹复制到目标电脑。双击 `BailongAtelier-Setup.exe`。文件完整、校验值匹配时，安装器直接使用本地运行库。缺少或损坏时才会尝试联网补齐。
4. 动作、换装和控制面板可以离线使用。聊天和额度仍需要 Codex 的服务连接。

## English

The normal installer handles these dependencies automatically. Use this option if the download failed or you are installing on an offline PC.

For an upgrade, follow the [illustrated guide](quickstart.en.md) to put 1.0.2 next to 1.0.1 or 1.0.0. Setup can reuse verified runtime downloads from the old version. You still need both original ZIPs.

1. Download the three files in the [main guide](../README.en.md) on an internet-connected computer.
2. Create a folder named `deps` beside Setup. Save all eight linked files below inside it without renaming, extracting or running them.
3. Copy the whole folder to the target PC and run `BailongAtelier-Setup.exe`. Local packages with matching checksums are used first. Missing or damaged packages trigger a download attempt.
4. Outfits, animations and the panel work offline. Codex chat and quota still need a service connection.

### 文件位置 · Folder layout

```text
Bailong/
├── BailongAtelier-Setup.exe
├── bailong-desktop-pet-v0.5.1-source.zip
├── bailong-desktop-pet-v0.5.1-windows-x64-webm.zip
└── deps/
    ├── python-3.12.10-embed-amd64.zip
    ├── numpy-2.2.6-cp312-cp312-win_amd64.whl
    ├── opencv_python_headless-4.12.0.88-cp37-abi3-win_amd64.whl
    ├── pillow-12.0.0-cp312-cp312-win_amd64.whl
    ├── psutil-7.0.0-cp37-abi3-win_amd64.whl
    ├── pyside6_essentials-6.9.2-cp39-abi3-win_amd64.whl
    ├── shiboken6-6.9.2-cp39-abi3-win_amd64.whl
    └── onnxruntime-1.23.2-cp312-cp312-win_amd64.whl
```

### 官方运行包 · Official packages

| 文件 · File | MB |
| --- | ---: |
| [python-3.12.10-embed-amd64.zip](https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip) | 11.13 |
| [numpy-2.2.6-cp312-cp312-win_amd64.whl](https://files.pythonhosted.org/packages/36/fa/8c9210162ca1b88529ab76b41ba02d433fd54fecaf6feb70ef9f124683f1/numpy-2.2.6-cp312-cp312-win_amd64.whl) | 12.61 |
| [opencv_python_headless-4.12.0.88-cp37-abi3-win_amd64.whl](https://files.pythonhosted.org/packages/f2/35/0858e9e71b36948eafbc5e835874b63e515179dc3b742cbe3d76bc683439/opencv_python_headless-4.12.0.88-cp37-abi3-win_amd64.whl) | 38.92 |
| [pillow-12.0.0-cp312-cp312-win_amd64.whl](https://files.pythonhosted.org/packages/a2/0b/d87733741526541c909bbf159e338dcace4f982daac6e5a8d6be225ca32d/pillow-12.0.0-cp312-cp312-win_amd64.whl) | 7.00 |
| [psutil-7.0.0-cp37-abi3-win_amd64.whl](https://files.pythonhosted.org/packages/50/1b/6921afe68c74868b4c9fa424dad3be35b095e16687989ebbb50ce4fceb7c/psutil-7.0.0-cp37-abi3-win_amd64.whl) | 0.24 |
| [pyside6_essentials-6.9.2-cp39-abi3-win_amd64.whl](https://files.pythonhosted.org/packages/a8/e3/3b3e869d3e332b6db93f6f64fac3b12f5c48b84f03f2aa50ee5c044ec0de/pyside6_essentials-6.9.2-cp39-abi3-win_amd64.whl) | 72.62 |
| [shiboken6-6.9.2-cp39-abi3-win_amd64.whl](https://files.pythonhosted.org/packages/a4/ea/a56b094a4bf6facf89f52f58e83684e168b1be08c14feb8b99969f3d4189/shiboken6-6.9.2-cp39-abi3-win_amd64.whl) | 1.15 |
| [onnxruntime-1.23.2-cp312-cp312-win_amd64.whl](https://files.pythonhosted.org/packages/c0/b4/569d298f9fc4d286c11c45e85d9ffa9e877af12ace98af8cab52396e8f46/onnxruntime-1.23.2-cp312-cp312-win_amd64.whl) | 13.47 |

[运行库 SHA-256 · Dependency checksums](../installer/runtime.lock) · [原版 ZIP SHA-256 · Original ZIP checksums](../installer/upstream.lock)

只分享安装工具和原作者的链接。请将导入后的安装目录及动作缓存保留在本机。Share the installer and upstream links. Keep the installed directory and generated animation caches private.
