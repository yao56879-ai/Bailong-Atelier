"""Local landmarks and smoothing for the head, sash and collar."""

import numpy as np


def median_filter(a):
    return np.median(np.lib.stride_tricks.sliding_window_view(np.pad(a, 1, mode="edge"), 3), axis=-1)


def gaussian_filter1d(a, sigma):
    radius = int(4 * sigma + 0.5)
    x = np.arange(-radius, radius + 1)
    w = np.exp(-0.5 * (x / sigma) ** 2)
    return np.apply_along_axis(
        lambda v: np.convolve(np.pad(v, radius, mode="edge"), w / w.sum(), mode="valid"), 0, a
    )


def curve(t, lo, hi):
    a = np.clip((t - lo) / (hi - lo), 0.0, 1.0)
    return a * a * (3 - 2 * a)


def attachments(name, points):
    p = points.copy()
    n = len(p)
    t = np.arange(n)
    # Occlusion intervals determined from the source clips. Preserve the book,
    # the cushion, and the hands in front of the costume.
    hide_neck = {
        "idle03": (15, 124),
        "idle04": (14, 126),
        "idle05": (17, 145),
        "idle06": (17, 113),
        "work01": (13, 85),
        "work03": (11, 108),
        "work04": (12, 109),
        "work05": (20, 76),
        "quota": (12, 82),
        "17": (13, 84),
        "20": (18, 74),
        "26": (14, 77),
        "24": (17, 116),
        "move03left": (74, 221),
        "move03right": (205, 227),
        "move02": (73, 106),
        "09": (19, 74),
        "14": (13, 72),
    }
    hide_sash = {
        "idle03": (12, 125),
        "idle04": (14, 125),
        "idle05": (17, 147),
        "work01": (19, 78),
        "work02": (19, 121),
        "work03": (10, 102),
        "work04": (11, 108),
        "quota": (13, 80),
        "21": (18, 72),
        "24": (17, 115),
        "move03left": (77, 223),
        "move03right": (206, 227),
    }
    hide_pin = {"move03right": (206, 221), "move03left": (185, 190)}
    for k in range(5):
        ok = p[:, k, 2] > 0.43
        if k == 1:
            ok &= np.linalg.norm(p[:, 1, :2] - p[:, 0, :2], axis=1) < 85
        if k == 4:
            ok &= np.abs(p[:, 4, 0] - p[:, 0, 0] - 40) < 16
        if ok.any():
            for ax in (0, 1):
                a = np.interp(t, t[ok], p[ok, k, ax])
                # Reject isolated bad detections, retain rapid real movement.
                m = median_filter(a)
                a = np.where(abs(m - a) > 3, m, a)
                p[:, k, ax] = gaussian_filter1d(a, 0.86)
        fade = curve(p[:, k, 2], 0.38, 0.73)
        if k in (0, 1):
            fade[:] = 1
        if k in (1, 2, 3):
            intervals = [hide_pin, hide_neck, hide_sash][k - 1]
            if name in intervals:
                a, b = intervals[name]
                fade *= np.maximum(1 - curve(t, a - 3, a), curve(t, b, b + 3))
        p[:, k, 2] = gaussian_filter1d(fade, 1.35)
    v = p[:, 4, :2] - p[:, 0, :2]
    angle = np.clip(np.degrees(np.arctan2(v[:, 1], v[:, 0])), -42, 26)
    angle = gaussian_filter1d(angle, 1.28)
    # The torso follows the sash, independently of the head.
    dx = p[:, 3, 0] - p[:, 2, 0]
    dy = p[:, 3, 1] - p[:, 2, 1]
    torso = np.clip(np.degrees(np.arctan2(-dx, np.maximum(6, dy))), -30, 30)
    torso *= np.minimum(p[:, 2, 2], p[:, 3, 2])
    waist = p[:, 3, :2].copy()
    valid = p[:, 3, 2] > 0.52
    if valid.any():
        for j in range(2):
            waist[:, j] = np.interp(t, t[valid], waist[valid, j])
    for i in range(n):
        if p[i, 3, 2] < 0.32:
            # No brooch when the sash is hidden. This estimated waist is only
            # used to position the woven color bands behind the foreground.
            if name in ("move03left", "move03right"):
                waist[i] = p[i, 0, :2] + [9 if name.endswith("left") else 0, 107]
            elif name in ("idle03", "idle04", "idle05"):
                waist[i] = [127, 179]
            elif p[i, 2, 2] > 0.4:
                waist[i] = p[i, 2, :2] + [0, 21]
    waist = gaussian_filter1d(waist, 1.0)
    data = []
    for i in range(n):
        x, y = p[i, 0, :2]
        a = angle[i]
        fx, fy, fa = p[i, 1]
        nx, ny, na = p[i, 2]
        wx, wy, wa = p[i, 3]
        # The ornament is on the far side of the head during a turn.
        if name == "move03right" and 206 <= i <= 221:
            fa = 0
        if name == "move03left" and 185 <= i <= 190:
            fa = 0
        data.append(
            [round(float(q), 2) for q in (x, y, a, fx, fy, fa, nx, ny, na, wx, wy, wa, torso[i])]
        )
    return data, waist
