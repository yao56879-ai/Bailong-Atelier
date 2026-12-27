"""Render the character's new clothing from visible fabric, lining and ink fields."""

from zipfile import ZipFile
import json
from functools import lru_cache
from math import sin, cos, radians
from head_pose import head_pose, unit
from PySide6.QtGui import QColor, QImage, QPainter, qRgba
from ornaments import pieces

# Top and bottom of the outer folds, front, sleeves, shoes, inner lining,
# hem, embroidery, then the waist fastening. The light comes from the animation.
WEAVES = {
    "christmas": (
        "f84e5e be183e",
        "e63048 a81332",
        "d82d42 ee5260",
        "ad3045 78233c",
        "961530 66072f",
        "f7ce86 fff6e3",
        "ffe888 e99938",
        "20564d",
    ),
    "spring": (
        "de2446 a41e3d",
        "fd644e f68a40",
        "ca1e39 db3749",
        "bc3938 9b1e38",
        "840f2c 4c1330",
        "ffce59 d77a28",
        "fff69a ffbc4c",
        "7a1738",
    ),
    "moon": (
        "77dfda 35469b",
        "aff4ea 54abdc",
        "52c5d8 3467b5",
        "477bc2 223877",
        "273771 1b215e",
        "ffedb2 d3efff",
        "ffef97 e5ac40",
        "1c719b",
    ),
    "halloween": (
        "7146a7 332057",
        "cb7ac1 8a3ab0",
        "562e81 281b53",
        "7e3591 38205f",
        "38204d 221632",
        "fcaf36 e45723",
        "fff497 ff8e32",
        "332145",
    ),
    "labor": (
        "476baf 224176",
        "558dca 3367a8",
        "f6c477 e99b56",
        "91512c 552642",
        "232d54 141e36",
        "d98a51 a24e26",
        "fff3be fdaa39",
        "803d24",
    ),
    "national": (
        "fa4434 bc1128",
        "ffe18c e99835",
        "e32833 b60928",
        "c52338 8b1525",
        "970e2a 61112e",
        "ffdd6d ffba4b",
        "fff296 f5ad26",
        "a61632",
    ),
}


@lru_cache(maxsize=6)
def palette(style):
    keys = WEAVES[style]
    colors = [0]
    for pair in keys[:-1]:
        a, b = [QColor("#" + s) for s in pair.split()]
        for k in range(16):
            colors.append(
                qRgba(
                    *(
                        round(x + (y - x) * k / 15)
                        for x, y in zip(a.getRgb()[:3], b.getRgb()[:3])
                    ),
                    255,
                )
            )
    colors[112] = QColor("#" + keys[-1]).rgba()
    return colors


def absorption(level):
    brightness = level / 0.28 + 28
    if brightness < 225:
        absorb = min(1.0, max(0.0, (225 - brightness) / 159))
        return qRgba(50, 32, 74, int(255 * absorb**1.04))
    sheen = min(1.0, (brightness - 225) / 30)
    return qRgba(255, 250, 231, round(146 * sheen**1.65))


LIGHT = [absorption(i) for i in range(64)]


@lru_cache(maxsize=36)
def shade(style, part):
    original, rect = pieces(style)[part][:2]
    result = QImage(original.size(), QImage.Format.Format_ARGB32_Premultiplied)
    result.fill(0)
    qp = QPainter(result)
    for dx, dy in ((-3, 2), (3, 2), (-2, 5), (2, 5), (0, 7)):
        qp.setOpacity(0.22)
        qp.drawImage(dx, dy, original)
    qp.setCompositionMode(QPainter.CompositionMode.CompositionMode_SourceIn)
    qp.setOpacity(0.55)
    qp.fillRect(result.rect(), QColor("#362044"))
    qp.end()
    return result


def indexed(data, width, height, table):
    im = QImage(data, width, height, width, QImage.Format.Format_Indexed8)
    im.setColorTable(table)
    return im.convertToFormat(QImage.Format.Format_ARGB32_Premultiplied)


class Tailor:
    def __init__(self, folder):
        self.folder = folder.parent / "atelier"
        self.maps = {}

    def close(self):
        for z, _ in self.maps.values():
            z.close()
        self.maps.clear()

    def dress(self, original, clip, index, style):
        if clip not in self.maps:
            z = ZipFile(self.folder / (clip + ".loom"))
            self.maps[clip] = z, json.loads(z.read("anchors"))
        archive, tracks = self.maps[clip]
        (left, top, width, height), track = tracks[index]
        values = archive.read(str(index))
        count = width * height
        mask = QImage(values, width, height, width, QImage.Format.Format_Alpha8)
        cloth = indexed(archive.read(f"{index}/{style}"), width, height, palette(style))
        light = indexed(values[count:], width, height, LIGHT)
        frame = original.convertToFormat(QImage.Format.Format_ARGB32_Premultiplied)
        kit = pieces(style)
        head = head_pose(clip, index, tracks)
        nx, ny, np, wx, wy, wp, tilt = track[6:]

        def attach(part, x, y, rot, opacity=1, scale=1, aspect=1, shadow=False):
            if opacity < 0.06 or part not in kit:
                return
            raster, rect = kit[part][:2]
            p.save()
            p.setOpacity(opacity)
            p.translate(x, y)
            p.rotate(rot)
            p.scale(scale * aspect, scale)
            p.drawImage(rect, shade(style, part) if shadow else raster)
            p.restore()

        # Reconstruct the painted garment first. The ink and highlights in
        # these fields belong to the current frame, including the lower ruffles.
        p = QPainter(cloth)
        p.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
        p.drawImage(0, 0, light)
        p.translate(-left, -top)
        p.scale(2, 2)
        fit = min(1.0, max(0.69, (wy - ny) / 19)) if wp > 0.6 and np > 0.6 else 1.0
        for shadow in (True, False):
            attach("sash", wx, wy, tilt, wp, 0.82 * fit, shadow=shadow)
        p.end()
        # Keep foreground hands, books and pillows in front of the belt.
        cloth.setAlphaChannel(mask)
        p = QPainter(frame)
        p.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
        p.setCompositionMode(QPainter.CompositionMode.CompositionMode_SourceAtop)
        p.drawImage(left, top, cloth)
        p.scale(2, 2)
        for shadow in (True, False):
            attach("collar", nx, ny, tilt, np, 0.83 * fit, shadow=shadow)
            attach(
                "pin",
                head.pin_x,
                head.pin_y,
                head.roll * 0.70,
                head.pin_opacity,
                0.92,
                head.pin_width,
                shadow,
            )
        # Preserve room for the tallest hats when the dragon jumps.
        if "hat" in kit:
            cx, cy, angle = head.x, head.y, head.roll
            extent = kit["hat"][2]
            scale = min(1.0, max(0.7, (cy - 1) / extent))
            facing = cos(radians(head.yaw))
            side = sin(radians(head.yaw))
            aspect = 1.0 - 0.08 * abs(side)
            if style in ("moon", "national"):
                aspect = 0.61 + 0.39 * abs(facing)
                cx += side * 11
                cy += abs(side) * 3
            if style == "spring":
                cx = max(53, cx)
            p.save()
            p.translate(cx, max(cy, extent * scale + 1))
            p.rotate(angle)
            p.scale(scale, scale)
            if style == "spring" and head.yaw:
                parts = head.flowers()
            else:
                # Rear silhouettes retain the hat shape but hide front emblems.
                front = unit((facing + 0.12) / 0.55) if "back" in kit else 1.0
                parts = [("hat", 0, 0, front, aspect)]
                if front < 1:
                    parts.insert(0, ("back", 0, 0, 1, aspect))
            for shadow in (True, False):
                if not shadow:
                    p.setCompositionMode(
                        QPainter.CompositionMode.CompositionMode_SourceOver
                    )
                for part, x, y, opacity, width in parts:
                    attach(part, x, y, 0, opacity, aspect=width, shadow=shadow)
            p.restore()
        p.end()
        return frame
