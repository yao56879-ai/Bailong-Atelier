"""Track ink independently of the costume, in logical 256-by-256 coordinates."""

import cv2 as cv
import numpy as np


def read(z, i):
    image = cv.imdecode(np.frombuffer(z.read(str(i) + ".webp"), np.uint8), cv.IMREAD_UNCHANGED)
    gray = cv.cvtColor(image, cv.COLOR_BGRA2GRAY)
    # Composite just for tracking to remove arbitrary colors in transparent pixels.
    gray = cv.multiply(gray, image[:, :, 3], scale=1.0 / 255)
    return cv.resize(gray, (256, 256), interpolation=cv.INTER_AREA)


def pair(a, b):
    pts = cv.goodFeaturesToTrack(a, 580, 0.003, 3.6, blockSize=4).reshape(-1, 2)
    kw = dict(
        winSize=(15, 15),
        maxLevel=3,
        criteria=(cv.TERM_CRITERIA_EPS | cv.TERM_CRITERIA_COUNT, 20, 0.006),
    )
    q, status, e = cv.calcOpticalFlowPyrLK(a, b, pts, None, **kw)
    r, st, _ = cv.calcOpticalFlowPyrLK(b, a, q, None, **kw)
    fb = np.linalg.norm(r - pts, axis=1)
    m = (status[:, 0] == 1) & (st[:, 0] == 1) & (fb < 1.55) & (e[:, 0] < 38)
    return np.column_stack((pts[m] + 0.5, q[m] - pts[m], e[m], fb[m]))


def vsig(m):
    return np.linalg.norm(m, axis=-1)


def fit(m, origin, rx, ry, angle=0, turn=False):
    # Track the high-contrast linework around a body part. Robustly reject fluttering
    # bangs, sparks and other moving parts; a loose fit also measures rotation.
    x, y = (m[:, :2] - origin).T
    c, s = np.cos(angle), np.sin(angle)
    r2 = ((c * x + s * y) / rx) ** 2 + ((-s * x + c * y) / ry) ** 2
    sel = np.flatnonzero(r2 < 4.2)
    if len(sel) < 4:
        sel = np.argsort(r2)[:6]
    pts = m[sel, :2] - origin
    delta = m[sel, 2:4]
    w = np.exp(-0.5 * r2[sel]) / (1 + (m[sel, 4] / 15) ** 2 + (m[sel, 5] / 0.55) ** 2)
    ww = w.copy()
    eps = 0.28 if turn else 0.15
    for _ in range(3):
        ww /= max(1.0e-9, ww.sum())
        p0 = ww @ pts
        u = ww @ delta
        v = pts - p0
        moment = ww @ (v[:, 0] ** 2 + v[:, 1] ** 2)
        a = ww @ (v[:, 0] * delta[:, 1] - v[:, 1] * delta[:, 0]) / max(moment, 15)
        b = ww @ (v[:, 0] * delta[:, 0] + v[:, 1] * delta[:, 1]) / max(moment, 15)
        A = np.array([[b, -a], [a, b]])
        resid = vsig(delta - u - v @ A.T)
        ww = w / (1 + (resid / max(eps, 1.4 * np.median(resid))) ** 2)
    dx, dy = u - A @ p0
    return np.array([dx, dy, np.degrees(np.arctan2(a, 1 + b)), b, ww.sum(), np.median(resid)])


def measure(images, ref):
    out = []
    for j, (prev, now) in enumerate(zip(images, images[1:])):
        # Match at the precision of the original offline feature table.
        m = pair(prev, now).astype(np.float16).astype(np.float32)
        a = ref[j]
        rot = np.radians(a[2])
        head = fit(m, a[:2], 38, 16, rot, True)
        pin = fit(m, a[4:6], 8, 8)
        neck = fit(m, a[8:10], 8, 7)
        belt = fit(m, a[11:13], 8, 7)
        hold = cv.absdiff(now, prev).mean() < 0.8 and np.median(vsig(m[:, 2:4])) < 0.025
        out.append(np.r_[head, pin, neck, belt, hold])
    return np.asarray(out)


def matrix(x, y, angle):
    c, s = np.cos(np.radians(angle)), np.sin(np.radians(angle))
    return np.array([[c, -s, x - 127 * c + 48 * s], [s, c, y - 127 * s - 48 * c]], np.float32)


def peak(m):
    y, x = np.unravel_index(m.argmax(), m.shape)

    def dx(u, v, w):
        return 0.5 * (u - w) / (u + w - 2 * v) if u + w - 2 * v else 0.0

    xx = x + (dx(*m[y, x - 1 : x + 2]) if 0 < x < m.shape[1] - 1 else 0)
    yy = y + (dx(*m[y - 1 : y + 2, x]) if 0 < y < m.shape[0] - 1 else 0)
    return np.array([xx, yy]), m[y, x]


def find(im, temp, x, y, w, h, window=12):
    patch = im[y - h - window : y + h + window, x - w - window : x + w + window]
    s = cv.matchTemplate(patch, temp[y - h : y + h, x - w : x + w], cv.TM_CCOEFF_NORMED)
    pos, q = peak(s)
    return [*(pos - window), q]


def align(images, tracks, temp):
    results = []
    for im, a in zip(images, tracks):
        M = matrix(*a[:3])
        b = cv.warpAffine(im, M, (256, 256), flags=cv.INTER_LINEAR | cv.WARP_INVERSE_MAP)
        left = find(b, temp, 89, 50, 20, 24)
        right = find(b, temp, 165, 50, 20, 24)
        pm = np.array([[1, 0, a[4] - 175], [0, 1, a[5] - 84]], np.float32)
        c = cv.warpAffine(im, pm, (256, 256), flags=cv.INTER_LINEAR | cv.WARP_INVERSE_MAP)
        pin = find(c, temp, 175, 84, 9, 9, 7)
        results.append([left, right, pin])
    left, right, pin = np.asarray(results).transpose((1, 0, 2))
    quality = np.minimum(left[:, 2], right[:, 2])
    roll = np.radians(tracks[:, 2])
    xx, yy = ((left[:, :2] + right[:, :2]) / 2).T
    reg = tracks[:, :3].copy()
    reg[:, 0] += xx * np.cos(roll) - yy * np.sin(roll)
    reg[:, 1] += xx * np.sin(roll) + yy * np.cos(roll)
    reg[:, 2] += np.degrees(np.arctan2(right[:, 1] - left[:, 1], 76 + right[:, 0] - left[:, 0]))
    return reg, quality, pin
