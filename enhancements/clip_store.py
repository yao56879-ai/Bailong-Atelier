"""Random access to the cleaned, shared video frames. Qt owns the display cache."""

from collections import OrderedDict
from pathlib import Path
from zipfile import ZipFile
from PySide6.QtCore import Qt
from PySide6.QtGui import QImage, QPixmap, QPainter, QPainterPath, QPen, QColor, QLinearGradient


# The tip of the tail exits the original 512-pixel drawing for 16 frames of
# the heart gesture. Close the existing ink contour inside its last 16 pixels.
# Per-frame upper/lower contacts at x=496 and the moving tip's y coordinate.
HEART_TIP = (
    (367, 395, 356),
    (368, 393, 357),
    (368, 393, 360),
    (368, 391, 363),
    (365, 386, 364),
    (360, 383, 365),
    (357, 380, 366),
    (355, 378, 367),
    (350, 373, 365),
    (345, 367, 364),
    (340, 363, 362),
    (336, 360, 360),
    (331, 356, 357),
    (327, 348, 353),
    (325, 344, 349),
    (322, 340, 346),
)


def close_tail(image, index):
    upper, lower, tip = HEART_TIP[index - 33]
    edge = QPainterPath()
    edge.moveTo(495.25, upper + 1.4)
    edge.cubicTo(501, upper + (tip - upper) * 0.28, 508.5, tip - 5, 509, tip)
    edge.cubicTo(509.5, tip + 4.5, 503, lower + (tip - lower) * 0.18, 495.25, lower - 0.45)
    gradient = QLinearGradient(497, upper, 497, lower)
    gradient.setColorAt(0, QColor("#f9f5ff"))
    gradient.setColorAt(0.52, QColor("#f0ebfb"))
    gradient.setColorAt(1, QColor("#cfc5e9"))
    image = image.convertToFormat(QImage.Format.Format_ARGB32_Premultiplied)
    p = QPainter(image)
    p.setCompositionMode(QPainter.CompositionMode.CompositionMode_Clear)
    p.fillRect(496, 290, 16, 135, Qt.GlobalColor.transparent)
    p.setCompositionMode(QPainter.CompositionMode.CompositionMode_SourceOver)
    p.setRenderHint(QPainter.RenderHint.Antialiasing)
    p.fillPath(edge, gradient)
    p.strokePath(edge, QPen(QColor("#3b2e53"), 2.8, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
    p.end()
    return image


class Clip:
    def __init__(self, library, archive):
        self.library = library
        self.name = archive.stem
        self.archive = ZipFile(archive)
        self.count = len(self.archive.filelist)
        if not self.count:
            raise ValueError(f"动画包为空（{self.name}）")

    def __len__(self):
        return self.count

    def __getitem__(self, index):
        if isinstance(index, slice):
            return [self[i] for i in range(*index.indices(self.count))]
        if index < 0:
            index += self.count
        if not 0 <= index < self.count:
            raise IndexError(index)
        return self.library.frame(self, index, self.library.style)

    def image(self, index):
        image = QImage.fromData(self.archive.read(f"{index}.webp"), "WEBP")
        if image.isNull():
            raise ValueError(f"动画帧损坏（{self.name}，第 {index + 1} 帧）")
        if self.name == "20" and 33 <= index < 33 + len(HEART_TIP) and image.width() == 512:
            image = close_tail(image, index)
        return image


class ClipStore:
    def __init__(self, path, size):
        self.path = Path(path)
        self.size = size
        self.cache = OrderedDict()
        self.style = "white"
        self.tailor = None

    def frame(self, clip, index, style, size=None):
        size = size or self.size
        if style != "white":
            # Keep the drawing and the fitted layers on the same frame, even
            # after skipping frames or reopening a preview.
            from head_pose import motion

            index = motion(clip.name)[index].source
        key = (clip.name, index, style, size)
        if key in self.cache:
            self.cache.move_to_end(key)
            return self.cache[key]
        image = clip.image(index)
        if style != "white":
            if self.tailor is None:
                from costumes import Tailor

                self.tailor = Tailor(self.path)
            image = self.tailor.dress(image, clip.name, index, style)
        if size != image.width():
            image = image.scaled(
                size,
                size,
                Qt.AspectRatioMode.IgnoreAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            )
        pixmap = QPixmap.fromImage(image)
        self.cache[key] = pixmap
        # One global bound, including previews. Opening more clips never pins their pixels.
        if len(self.cache) > 16:
            self.cache.popitem(last=False)
        return pixmap

    def close(self):
        self.cache.clear()
        if self.tailor is not None:
            self.tailor.close()
