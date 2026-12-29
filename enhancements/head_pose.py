"""Frame-accurate attachment points measured on the supplied 256-unit drawings."""

from functools import lru_cache
import json
from math import cos, radians, sin
from typing import NamedTuple
from zipfile import ZipFile
from platform_support import resource_root


def unit(x):
    return min(1.0, max(0.0, x))


class Pose(NamedTuple):
    x: float
    y: float
    roll: float
    yaw: float
    pin_x: float
    pin_y: float
    pin_opacity: float
    pin_width: float
    collar_x: float
    collar_y: float
    collar_opacity: float
    sash_x: float
    sash_y: float
    sash_opacity: float
    tilt: float
    torso_scale: float
    head_scale: float
    source: int
    room: float
    sleeve: list | None

    def flowers(self):
        # The same two horns exchange sides when seen from behind. The farther
        # comb disappears as its horn passes behind the near side of the head.
        c, s = cos(radians(self.yaw)), sin(radians(self.yaw))
        return (
            (
                "comb",
                -34 * c - 3 * s,
                5 - 3 * abs(s),
                unit((0.86 + s) / 0.23),
                0.68 + 0.32 * abs(c),
            ),
            (
                "blossom",
                33 * c - 3 * s,
                5 - 2 * abs(s),
                unit((0.86 - s) / 0.23),
                0.80 + 0.20 * abs(c),
            ),
        )


@lru_cache(maxsize=35)
def motion(clip):
    # Small precomputed tables. No camera tracking, smoothing or dependence on
    # the previously displayed frame, including during seeking and preview.
    with ZipFile(resource_root() / "app/costume.motion") as archive:
        return tuple(Pose(*row) for row in json.loads(archive.read(clip)))


def head_pose(clip, index, tracks):
    frames = motion(clip)
    if len(frames) != len(tracks):
        raise ValueError(f"服装定位与动画帧数不匹配（{clip}）")
    return frames[index]
