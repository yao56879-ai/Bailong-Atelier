# 衣物定位模型 · Garment detection models

这三个小型卷积网络只在安装时使用。它们由本项目在本机标注的动作样本上训练，输入是用户导入的帧经过缩放后提取的特征，输出是衣物分区概率或关键点热力图。模型没有生成角色图像的接口。推理全部在 CPU 上完成。训练样本、原版帧、标注图与生成的逐帧缓存均不随仓库发布。

These are fixed CPU inference weights trained for this project on locally annotated examples. The networks take features computed from the user's local frames. They predict garment regions and landmark heatmaps. They do not synthesize the character. The project includes the exported ONNX inference graphs. It excludes training examples, original frames, label images and precomputed animation caches. Building this project does not require model training or PyTorch.

| ONNX | Input · NCHW | Prediction |
| --- | --- | --- |
| anchors | 1 × 7 × 256 × 256 | Clothing prior and five landmark heatmaps |
| lining | 1 × 8 × 256 × 256 | Visible fabric and footwear |
| sleeve | 1 × 8 × 256 × 256 | Sleeve and auxiliary scores |

The CPU pipeline uses brightness, two color differences, alpha, local contrast, normalized coordinates and (in the last two networks) the previous garment score. See [inference.py](../pipeline/inference.py) and [tracks.py](../pipeline/tracks.py). Features and masks stay on the same machine. The graphs use ONNX opset 15.

```text
c403b0654e04bdd718f42ddc7235b31c6c79a2ad5c1a66681e70155101278817  anchors.onnx
029ed6a3c4fe32b78548910c7cdda991894f01b57883c79fdfcd987ef2c92a0c  lining.onnx
d37a342c3c3a194ffb7bc59de8a095af76828a35f2d4fdc792038e7c5491d2c7  sleeve.onnx
```

## 头饰和衣料定位 · Attachment tracks

[fittings.json](fittings.json) 只记录自制配饰与衣料的数值控制点。键为动作名，数组下标为从 0 开始的帧号。整数引用同一动作中较早的一帧，表示画面停顿。安装器将这份表按动作存到本机 `app/costume.motion` 中，桌宠和衣橱预览使用同一帧号。白色原装直接读原画。

The editable table contains numeric controls for our clothing and accessories. Each key is a clip name. An integer entry repeats an earlier frame in the same clip. Indices start at zero. Setup indexes the tracks locally by clip. Both the desktop and the wardrobe read the same poses. The white outfit bypasses the table.

| Column (zero-based) | Value |
| --- | --- |
| 0–3 | Crown x, y, roll and yaw in a 256-unit canvas, angles in degrees |
| 4–7 | Hair clip x, y, opacity and width multiplier |
| 8–10 | Collar x, y and opacity |
| 11–13 | Sash x, y and opacity |
| 14–16 | Torso tilt, torso scale and head scale |
| 17 | Vertical room for taller hats during ascent |
| 18 | Optional foreground sleeve polygon for the running arm |

[prepare.py](../pipeline/prepare.py) inserts the resolved source index at position 17 in the runtime format. The Rust `Pose` structure in [render.rs](../src/render.rs) defines the named fields. [foreground.py](../pipeline/foreground.py) uses the user's own frames to refine cuffs and protect foreground details.

### 开发者可选步骤 · Optional recalibration

正常安装和构建均使用已校准的定位表。需要重新测量时，在开发环境准备 NumPy、OpenCV 和 SciPy。以下命令使用已经完成安装的本机动作数据，输出新的候选文件。请先在本地比较和回放，确认后再替换定位表、重新构建安装器。不要把已安装的整个目录或动画包提交到 Git。

Normal builds use the reviewed table. For a new fit, use a separate developer environment with NumPy, OpenCV and SciPy. Set `$installed` to an assembled version directory such as `D:\Apps\BailongAtelier\1.1.0` (see the [build guide](../docs/build.md)). The command reads local measurements and creates a new candidate. It does not overwrite the installed data or the released table.

```powershell
py -3.12 .\calibration\fit.py "$installed" "$env:TEMP\atelier-fit-candidate.json"
```

The tool aligns the two horn roots and the hair knot separately, measures motion between frames and fits a moving attachment to each part. Visible landmarks and hand-keyed turns guide the result. Small differences between input masks, OpenCV versions or numeric runtimes can change the measurements. Review the changed poses and render them before replacing the table and rebuilding.
