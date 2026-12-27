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
