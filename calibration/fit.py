"""Developer tool for recalibrating the independent outfit controls on a local installation."""

import argparse
import json
from pathlib import Path
from zipfile import ZipFile

import cv2 as cv
import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter1d, median_filter

from landmarks import head_pose, running_arm
from observations import align, measure, read, vsig

# Yaw in the fore/aft dance, left and right walk, spin and run. These are measured
# poses of the supplied character, not an assumption that both sides are mirrored.
yawkeys = {
    "idle2": [(0, 0), (40, 0), (58, 19), (67, 28), (76, 14), (87, 0)],
    "move01left": [(0, 0), (11, -5), (22, -23), (38, -28), (61, -26), (72, -19), (82, -7), (94, 0)],
    "move01right": [(0, 0), (12, 0), (22, 21), (32, 29), (49, 33), (70, 29), (84, 15), (93, 0)],
    "move02": [
        (0, 0),
        (10, 0),
        (21, -17),
        (29, -15),
        (42, 14),
        (53, 9),
        (73, 0),
        (87, 0),
        (102, 16),
        (113, 21),
        (167, 21),
        (180, 14),
        (203, 13),
        (220, 16),
        (240, 4),
        (251, 0),
    ],
    "move02left": [
        (0, 0),
        (11, 0),
        (24, -20),
        (52, -24),
        (90, -26),
        (128, -26),
        (141, -21),
        (155, -9),
        (184, -5),
        (204, 0),
    ],
    "move03left": [
        (0, 0),
        (37, -1),
        (53, -6),
        (68, -12),
        (78, -19),
        (84, -30),
        (90, -40),
        (98, -53),
        (112, -63),
        (143, -68),
        (166, -70),
        (175, -75),
        (181, -90),
        (184, -108),
        (189, -144),
        (194, -165),
        (199, -168),
        (203, -157),
        (206, -136),
        (209, -111),
        (211, -95),
        (213, -76),
        (216, -55),
        (218, -41),
        (221, -30),
        (225, -15),
        (229, -7),
        (235, 0),
    ],
    "move03right": [
        (0, 0),
        (85, 0),
        (93, 8),
        (99, 19),
        (111, 21),
        (188, 21),
        (198, 21),
        (203, 28),
        (205, 38),
        (208, 61),
        (210, 76),
        (211, 92),
        (213, 125),
        (214, 143),
        (216, 174),
        (218, 194),
        (220, 225),
        (221, 250),
        (223, 273),
        (225, 302),
        (228, 326),
        (231, 343),
        (238, 355),
        (246, 360),
    ],
    "25": [(0, 0), (22, -1), (35, -11), (61, -14), (74, -7), (87, 0)],
    "22": [(0, 0), (10, 0), (22, -11), (49, -13), (72, -9), (83, 0)],
    "work04": [(0, 0), (8, 0), (21, -9), (81, -9), (102, 0)],
}


def curve(x, lo, hi):
    a = np.clip((x - lo) / (hi - lo), 0.0, 1.0)
    return a * a * (3 - 2 * a)


def keys(t, items):
    x = np.array([t[j] for j, *_ in items])
    assert np.all(np.diff(x) > 0), items
    return PchipInterpolator(x, np.array([p[1:] for p in items]), axis=0)(np.clip(t, x[0], x[-1]))


def blur(x, sigma):
    return gaussian_filter1d(x, sigma, axis=0, mode="nearest")


def lock(u, t, observed, velocity, weight, sigma, limit):
    # Integrate measured motion. Smooth only the low-frequency registration
    # error in that moving coordinate system, never the moving image itself.
    flow = velocity.copy().astype(float)
    delta = np.diff(observed, axis=0)
    jump = vsig(flow - delta)
    flow += ((1 - curve(jump, limit * 2, limit))[:, None]) * (delta - flow)
    flow[np.diff(t) == 0] = 0.0
    sequence = np.vstack([np.zeros((1, flow.shape[1])), flow.cumsum(axis=0)])[u]
    reg = observed[u] - sequence
    v = np.maximum(0.01, weight[u, None])
    trend = blur(v * reg, sigma) / blur(v, sigma)
    offsets = vsig(reg - trend)
    v /= 1 + (offsets[:, None] / 3) ** 2
    fixed = sequence + blur(reg * v, sigma) / blur(v, sigma)
    return fixed[t]


def ranges(k):
    return {"move03left": (171, 232), "move03right": (198, 238)}.get(k)


def bake(k, a, images, template):
    m = measure(images, a)
    n = len(a)
    j = np.arange(n)
    # Exact shared indices for holds, independent of playback order and frame skipping.
    u = np.flatnonzero(np.r_[True, m[:, -1] == 0])
    t = np.cumsum(np.r_[0, (m[:, -1] == 0).astype(int)])
    f = u[t]
    b = a.copy()
    reg, q, pin = align(images, a, template)
    quality = curve(q, 0.65, 0.9)
    if k == "move03left":
        quality *= 1 - curve(j, 71, 86) * curve(j, 239, 224)
    if k == "move03right":
        quality *= 1 - curve(j, 195, 207) * curve(j, 242, 228)
    # Horn roots are rigid. The forehead and the hair curl are not.
    crown = a[:, :3] + (reg[:, :3] - a[:, :3]) * quality[:, None]
    crown[:, 1] += 0.8
    if k == "move03left":
        # Early profile: the old solution was pulled to the only visible horn.
        crown[:, 0] -= curve(j, 75, 98) * curve(j, 173, 155) * 2.4
        crown[:, 1] += curve(j, 75, 98) * curve(j, 173, 155) * 1.1
    b[:, :3] = lock(u, t, crown, m[:, :3], 0.5 + quality, 6.7, 5.4)
    b[:, 3] = keys(t, yawkeys[k])[:, 0] if k in yawkeys else 0
    # When the skull turns away the points on its surface move horizontally
    # across the skull. Use the manually registered crown, not that surface flow.
    if ranges(k):
        first, end = ranges(k)
        mix = curve(t, t[first - 10], t[first]) * curve(t, t[end + 11], t[end])
        b[:, :3] += mix[:, None] * (a[f, :3] - b[:, :3])
    # The knot is far more local than the head pose. It has its own feature track.
    pq = curve(pin[:, 2], 0.49, 0.79)
    p = a[:, 4:6] + pin[:, :2] * pq[:, None]
    b[:, 4:6] = lock(u, t, p, m[:, 6:8], a[:, 6] + pq, 4.9, 5.0)
    b[:, 6:8] = a[f, 6:8]
    if k == "move03right":
        mix = curve(t, t[192], t[201]) * curve(t, t[232], t[225])
        b[:, 4:6] += mix[:, None] * (a[f, 4:6] - b[:, 4:6])
    if k == "move03left":
        mix = curve(t, t[164], t[176]) * curve(t, t[206], t[201])
        b[:, 4:6] += mix[:, None] * (a[f, 4:6] - b[:, 4:6])
        # Original knot crosses the ear quickly. These centers are measured on
        # the full-resolution ink, particularly the held frames beside the turn.
        knot = keys(
            t,
            [
                (201, 77, 72),
                (203, 82.5, 72),
                (204, 84, 72),
                (205, 86.5, 72),
                (206, 89.5, 72.5),
                (208, 101.5, 73),
                (209, 102.5, 73),
                (210, 105.5, 73),
                (211, 111.5, 73),
                (213, 125.5, 71.4),
                (214, 126.5, 71.1),
                (215, 129.5, 70.7),
                (216, 135.7, 70.3),
                (218, 146.4, 69.1),
                (219, 147.1, 69),
                (220, 149, 68.8),
                (221, 152.5, 68.4),
                (223, 158.4, 67.8),
                (224, 158.7, 67.7),
                (225, 159.8, 67.6),
                (226, 161.4, 67.6),
                (228, 164.5, 67.3),
            ],
        )
        mix = curve(t, t[200], t[203]) * curve(t, t[231], t[226])
        b[:, 4:6] += mix[:, None] * (knot - b[:, 4:6])
    for at, col in [(8, 12), (11, 18)]:
        confidence = a[:, at + 2]
        v = m[:, col : col + 2]
        b[:, at : at + 2] = lock(u, t, a[:, at : at + 2], v, 0.05 + confidence**2, 4.1, 4)
        # Suppress small confidence ripples in visible clothing. Retain intentional
        # reveal/conceal cues from the source hand, book, tail and cushion masks.
        opacity = median_filter(confidence, size=5, mode="nearest")
        b[:, at + 2] = curve(blur(opacity[u], 0.65)[t], 0.08, 0.9)
    if k == "idle06":
        b[:, 13] = 1 - curve(t, t[62], t[66]) * curve(t, t[139], t[132])
    if k == "17":
        b[:, 13] = 1 - curve(t, t[66], t[71]) * curve(t, t[99], t[90])
        b[:, 10] *= curve(t, t[82], t[94]) + curve(t, t[14], t[10])
    if k == "move02":
        # The moving sleeve now occludes individual parts of the clasp.
        b[101:176, 13] = 1.0
    if k == "move03right":
        b[141:179, 10] = 1.0
    if k == "09":
        # Folded sleeves and hands occupy the waist and neckline for the pose.
        b[:, 10] *= 1 - curve(t, t[16], t[21]) * curve(t, t[89], t[82])
        b[:, 13] = 1 - curve(t, t[17], t[21]) * curve(t, t[90], t[85])
    if k == "14":
        b[:, 13] *= 1 - curve(t, t[16], t[21]) * curve(t, t[75], t[69])
    b[:, 14] = blur(median_filter(a[u, 14], 3, mode="nearest"), 2.3)[t]
    # Attachment sizes must not snap to full size when one of the ornaments is covered.
    visible = np.minimum(b[:, 10], b[:, 13])
    good = visible > 0.78
    fit = (
        np.interp(j, j[good], np.clip((b[:, 12] - b[:, 9])[good] / 19, 0.69, 1))
        if good.any()
        else np.ones(n)
    )
    fit = blur(fit[u], 6.0)[t]
    size = np.ones(n)
    if k == "move03left":
        size -= 0.09 * curve(t, t[24], t[65]) * curve(t, t[264], t[216])
    if k == "move03right":
        size -= 0.04 * curve(t, t[84], t[103]) * curve(t, t[262], t[236])
    # Keep a slim silhouette for the far pin around a three-quarter turn.
    b[:, 7] = np.minimum(b[:, 7], 1.0 - 0.24 * curve(np.sin(np.radians(b[:, 3])), 0.18, 0.54))
    # At the apex the left flight actually has ample space below the feet.
    # Shift all layers together rather than squashing the hat down in isolation.
    room = np.zeros(n)
    if k == "move03left":
        room = 12.5 * curve(t, t[34], t[48]) * curve(t, t[78], t[63])
    b = np.c_[b, fit, size, f, room]
    assert np.isfinite(b).all()
    return b[f].round(3)


def fit_clip(app, name, count, template):
    with ZipFile(app / "atelier" / (name + ".loom")) as fields:
        anchors = json.loads(fields.read("anchors"))
    if len(anchors) != count:
        raise ValueError(f"Wrong number of anchors for {name}")
    tracks = np.asarray(
        [(*head_pose(name, i, anchors), *points[6:]) for i, (_, points) in enumerate(anchors)],
        dtype=float,
    )
    with ZipFile(app / "silk" / (name + ".zip")) as frames:
        images = [read(frames, i) for i in range(count)]
    arm = running_arm(images) if name == "move02" else {}
    rows = bake(name, tracks, images, template)
    return [
        int(row[17]) if row[17] != i else [*row[:17], row[18], arm.get(i)]
        for i, row in enumerate(rows.tolist())
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("installation", type=Path, help="Assembled Bailong Atelier version folder")
    parser.add_argument("output", type=Path, help="New JSON file for review")
    args = parser.parse_args()
    if args.output.exists():
        parser.error("Choose a new output file")
    cv.setNumThreads(1)
    app = args.installation / "app"
    counts = json.loads(
        (Path(__file__).resolve().parents[1] / "pipeline/frames.json").read_text("ascii")
    )
    with ZipFile(app / "silk/idle.zip") as idle:
        template = read(idle, 0)
    items = []
    for name in sorted(counts):
        rows = fit_clip(app, name, counts[name], template)
        lines = ["    " + json.dumps(row, separators=(",", ":"), allow_nan=False) for row in rows]
        items.append(f'  "{name}": [\n' + ",\n".join(lines) + "\n  ]")
        print(
            name,
            len(rows),
            "frames",
            sum(isinstance(row, int) for row in rows),
            "holds",
            flush=True,
        )
    with args.output.open("x", encoding="ascii", newline="\n") as f:
        f.write("{\n" + ",\n".join(items) + "\n}\n")


if __name__ == "__main__":
    main()
