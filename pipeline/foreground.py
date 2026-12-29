"""Protect moving hands, props and sleeves over the six affected garments."""

import json
from zipfile import ZipFile, ZIP_DEFLATED

import cv2 as cv
import numpy as np
from tailoring import styles

spans = {
    "09": (15, 92),
    "14": (12, 79),
    "17": (61, 99),
    "20": (22, 75),
    "idle06": (38, 143),
    "move02": (100, 176),
}


def blend(z, lo, hi):
    a = np.clip((z - lo) / (hi - lo), 0.0, 1.0)
    return a * a * (3.0 - 2.0 * a)


def ramp(i, a, b, c, d):
    return blend(i, a, b) * blend(i, d, c)


def at(i, *keys):
    return np.interp(i, *zip(*keys))


def fix(k, i, z, box, original, arm):
    left, top, w, h = box
    raw = z.read(str(i))
    alpha, light = np.frombuffer(raw, np.uint8).reshape((2, h, w))
    f = cv.imdecode(np.frombuffer(original.read(f"{i}.webp"), np.uint8), -1)[
        top : top + h, left : left + w
    ]
    B, G, R = f[:, :, :3].astype("f").transpose(2, 0, 1)
    y, x = np.mgrid[:h, :w].astype("f")
    x = (x + left + 0.5) * 0.5
    y = (y + top + 0.5) * 0.5
    mask = alpha.astype("f")

    def polygon(points, soft=0.45):
        path = np.int32(np.round(np.array(points) * 2 - [left, top]))
        field = cv.fillPoly(np.zeros_like(mask), [path], 1.0)
        return cv.GaussianBlur(field, (0, 0), soft * 2) if soft else field

    def oval(cx, cy, rx, ry, margin=0.27):
        return blend(((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2, 1 + margin, 1 - margin)

    def protect(area):
        nonlocal mask
        mask *= 1.0 - area.clip(0, 1)

    # Skin has a warmer red-blue difference than either white fabric or its
    # purple outlines. Limit this refinement to the hands and their travel.
    skin = blend(R - B, 5, 15) * blend(R - G, 6, 14) * blend(R, 140, 190)
    sleeve = None
    band = None
    if k == "20":
        # The luminous heart between the thumbs is a foreground prop.
        strength = ramp(i, 28, 34, 65, 71)
        protect(strength * oval(129, 135.6, 6.4, 5.7, 0.46))
        protect(oval(129, 135, 22, 10) * skin)
    elif k == "17":
        # The original flash dissolves the biscuit behind the hands.
        flash = ramp(i, 67, 73, 76, 84)
        protect(flash * oval(128, 147, 20, 16, 0.77))
        protect(oval(127, 153, 24, 23) * skin)
        band = oval(127, 159, 22, 16) * ramp(i, 66, 71, 88, 97)
    elif k == "move02":
        protect(oval(146, 161, 36, 25) * skin)
        if arm is not None:
            sleeve = polygon(arm)
    elif k == "idle06":
        # The white tail arcs in front of the left sleeve. Its tip settles
        # behind the right fingers, then returns along a different trajectory.
        tx = at(
            i,
            (38, 87),
            (46, 100),
            (54, 109),
            (60, 113),
            (65, 116),
            (70, 118),
            (75, 120),
            (84, 120),
            (113, 120),
            (119, 120),
            (122, 117),
            (124, 114),
            (126, 109),
            (127, 105),
            (128, 99),
            (129, 91),
            (132, 73),
        )
        ty = at(
            i,
            (38, 136),
            (46, 142),
            (54, 147),
            (64, 152),
            (70, 154),
            (73, 153),
            (78, 151),
            (117, 151),
            (121, 150),
            (124, 147),
            (126, 144),
            (128, 140),
            (132, 135),
        )
        # Lower contour measured from the tip in the moving drawing.
        tail = [
            (66, 115),
            (tx - 17, 115),
            (tx - 6, ty - 18),
            (tx - 1, ty - 10),
            (tx + 1, ty - 4),
            (tx - 0.5, ty + 0.6),
            (tx - 3, ty + 0.6),
            (tx - 7, ty - 2.6),
            (tx - 12, ty - 5.9),
            (tx - 18, ty - 8.3),
            (tx - 26, ty - 9.3),
            (tx - 36, ty - 8.1),
            (63, ty - 4),
        ]
        protect(polygon(tail, 0.62) * ramp(i, 39, 45, 126, 131))
        protect(skin * oval(124, 154, 50, 23))
        band = oval(126, 164, 29, 26) * ramp(i, 62, 66, 132, 139)
        if 63 <= i <= 137:
            # Front edge of the right cuff moves with the hand.
            shift = at(
                i,
                (63, 26),
                (66, 15),
                (69, 6),
                (74, 0),
                (119, 0),
                (124, 3),
                (128, 8),
                (132, 15),
                (137, 23),
            )
            points = [
                (123, 141),
                (130, 142),
                (145, 147),
                (154, 155),
                (156, 165),
                (146, 170),
                (129, 172),
                (123, 168),
                (121, 155),
            ]
            sleeve = polygon([(x0 + shift, y0 + max(0, shift * 0.58)) for x0, y0 in points])
    elif k == "09":
        protect(oval(134, 151, 32, 18) * skin)
        band = oval(130, 161, 29, 23) * ramp(i, 17, 21, 85, 90)
        sx = at(i, (20, -6), (28, -5), (32, -1), (39, 1), (75, 1), (79, -2), (82, -4), (87, -6))
        sleeve = polygon(
            [
                (sx + x0, y0)
                for x0, y0 in [
                    (93, 163),
                    (108, 153),
                    (115, 136),
                    (126, 136),
                    (131, 143),
                    (139, 145),
                    (139, 153),
                    (134, 161),
                    (127, 166),
                    (117, 170),
                    (111, 178),
                    (100, 189),
                    (89, 190),
                    (78, 184),
                    (80, 180),
                ]
            ]
        )
        sleeve *= ramp(i, 26, 35, 76, 83)
        # Cuffs remain visible through the brief crossing of both wrists.
        if 21 <= i <= 34 or 77 <= i <= 86:
            xr = at(
                i,
                (21, 118),
                (26, 121),
                (31, 130),
                (34, 135),
                (77, 135),
                (80, 130),
                (82, 125),
                (86, 118),
            )
            leftarm = polygon(
                [
                    (100, 151),
                    (113, 142),
                    (xr, 146),
                    (xr - 1, 161),
                    (xr - 5, 171),
                    (109, 169),
                    (99, 162),
                ]
            )
            rightarm = polygon(
                [(136, 148), (151, 144), (157, 155), (157, 169), (147, 172), (135, 165)]
            )
            sleeve = np.maximum(sleeve, np.maximum(leftarm, rightarm))
    elif k == "14":
        protect(skin * oval(115, 143, 15, 22))
        band = oval(125, 158, 22, 15) * ramp(i, 16, 21, 69, 75)
        sleeve = polygon(
            [
                (76, 188),
                (96, 163),
                (95, 143),
                (103, 129),
                (114, 120),
                (121, 127),
                (126, 148),
                (124, 151),
                (119, 153),
                (118, 164),
                (109, 170),
                (100, 177),
                (90, 185),
            ]
        )
        sleeve *= ramp(i, 17, 29, 57, 71)
        if 18 <= i <= 71:
            xr = at(i, (18, 112), (22, 116), (28, 120), (61, 120), (67, 115), (71, 111))
            sleeve = np.maximum(
                sleeve,
                polygon([(96, 147), (xr, 141), (xr, 157), (xr - 5, 169), (102, 175), (92, 169)]),
            )
    changes = {str(i): np.rint(mask.clip(0, 255)).astype(np.uint8).tobytes() + light.tobytes()}
    for style in styles:
        field = f"{i}/{style}"
        zone = np.frombuffer(z.read(field), np.uint8).reshape(h, w).copy()
        tone = np.rint(np.clip((y - 147) * 0.18, 0, 15)).astype(np.uint8)
        if band is not None:
            under = (band > 0.4) & ((zone == 112) | (zone == 99))
            # Continue the local textile across the hidden belt. A rectangular
            # replacement in the bodice color would flash blue on a yellow cuff.
            sample = zone[np.maximum(np.arange(h) - 15, 0)]
            continuation = (sample >= 33) & (sample <= 48)
            zone[under] = np.where(continuation, 33 + tone, 17 + tone)[under]
        if style == "labor" and k == "idle06" and 49 <= i <= 136:
            bib = polygon([(113, 129), (141, 129), (137, 144), (127, 152), (119, 151)])
            zone[(bib > 0.5) & (zone > 0)] = 8
        if sleeve is not None:
            covered = (sleeve > 0.5) & (zone > 0)
            zone[covered] = 33 + tone[covered]
        changes[field] = zone.tobytes()
    return changes


def refine(name, frames, fields, poses):
    """Apply the same pass to a fresh fit or a verified copy of an older fit."""
    start, end = spans[name]
    target = fields.with_suffix(".loom.tmp")
    with (
        ZipFile(frames) as original,
        ZipFile(fields) as z,
        ZipFile(target, "w", ZIP_DEFLATED, compresslevel=2) as w,
    ):
        points = json.loads(z.read("anchors"))
        w.writestr("anchors", z.read("anchors"))
        for i, (box, _) in enumerate(points):
            changes = fix(name, i, z, box, original, poses[i][-1]) if start <= i <= end else {}
            for key in [str(i)] + [f"{i}/{s}" for s in styles]:
                w.writestr(key, changes[key] if key in changes else z.read(key))
    target.replace(fields)
