"""Antialias transparent edges before shrinking animation frames."""

import cv2
import numpy as np

SIZE = 512
PLAIN = {
    "idle",
    "idle2",
    "drag",
    "landing",
    "01",
    "05",
    "08",
    "09",
    "14",
    "17",
    "20",
    "22",
    "move01left",
    "move01right",
    "idle04",
    "move03right",
}
cv2.setNumThreads(1)


def components(mask):
    return cv2.connectedComponentsWithStats(mask, 8, cv2.CV_32S)


def bronze(r, g, b):
    return (
        (r < 164) & (g < 156) & (b <= cv2.add(g, 5)) & (b <= cv2.add(r, 4)) & (cv2.subtract(r, g) < 30)
    )


def cleanup(rgba, stem):
    r, g, b, a = cv2.split(rgba)
    # The source matte sometimes leaves opaque olive squares touching the outline.
    # Restrict the color key to the external edge so it cannot erase foreground details.
    edge = cv2.erode(a, None, iterations=9) < 96
    # A lavender outline has a strong blue component. Keep neutral gold
    # sparkles, but remove the darker background attached to that outline.
    dirty = edge & (a > 0) & bronze(r, g, b)
    if stem in PLAIN:
        dirty |= edge & (b < cv2.add(g, 16)) & (g < 170) & (b < cv2.add(r, 15))
    a[dirty] = 0
    # Remove tiny disconnected specks. Colored effects have their own components.
    n, lab, stat, _ = components(cv2.compare(a, 72, cv2.CMP_GE))
    area = stat[:, 4]
    light = cv2.max(cv2.max(r, g), b)
    means = np.bincount(lab.ravel(), weights=light.ravel(), minlength=n) / np.maximum(area, 1)
    keep = (area >= 300) | ((area >= 34) & (means > 125)) | ((area >= 15) & (means > 175))
    if stem in PLAIN:
        keep = area >= 360
    keep[0] = False
    core = (keep[lab]).astype("uint8")
    a[cv2.dilate(core, None, iterations=1) == 0] = 0
    # Close pinholes, then remove single-pixel spikes. Keep fine hair tips.
    a = cv2.medianBlur(a, 3)
    k = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (5, 5))
    opened = cv2.morphologyEx(a, cv2.MORPH_OPEN, k)
    a = cv2.min(a, cv2.dilate(opened, None, iterations=1))
    a = cv2.GaussianBlur(a, (3, 3), 0.65)
    # Weak alpha in matte blocks is noise. Lift it away with a continuous ramp.
    a = cv2.LUT(a, ALPHA)
    pink = edge & (a > 0) & (a < 240) & (cv2.subtract(r, g) > 60) & (cv2.subtract(b, g) > 38)
    r[pink] = cv2.add(g, 23)[pink]
    b[pink] = cv2.add(g, 51)[pink]
    # Premultiply BEFORE resampling to keep transparent magenta outside the silhouette.
    pm = cv2.cvtColor(cv2.merge([r, g, b, a]), cv2.COLOR_RGBA2mRGBA)
    pm = cv2.resize(pm, (SIZE, SIZE), interpolation=cv2.INTER_AREA)
    frame = cv2.cvtColor(pm, cv2.COLOR_mRGBA2RGBA)
    a = cv2.medianBlur(frame[:, :, 3].copy(), 3)
    n, lab, stat, _ = components(cv2.compare(a, 22, cv2.CMP_GE))
    small = stat[:, 4] < 10
    small[0] = False
    a[small[lab]] = 0
    a[a < 8] = 0
    frame[:, :, 3] = a
    return frame


ALPHA = np.round(
    np.interp(np.arange(256), [0, 22, 62, 126, 235, 251, 255], [0, 0, 38, 119, 238, 255, 255])
).astype(np.uint8)


def encode(rgba):
    ok, packed = cv2.imencode(
        ".webp", cv2.cvtColor(rgba, cv2.COLOR_RGBA2BGRA), [cv2.IMWRITE_WEBP_QUALITY, 94]
    )
    assert ok
    return packed.tobytes()
