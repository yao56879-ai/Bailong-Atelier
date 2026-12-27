"""Turn inferred regions, movement and lighting into six sets of materials."""

import math
import cv2
import numpy as np
from tracks import curve
from bespoke import couture, refine_boot_edges

styles = ("christmas", "spring", "moon", "halloween", "labor", "national")
Y, X = np.mgrid[:512, :512].astype("float32") * 0.5


def smooth(m, i):
    if i == 0 or i + 1 == len(m):
        return m[i]
    me = m[i]
    result = me.astype("float32")
    for other in (m[i - 1], m[i + 1]):
        shift = other.astype("float32") - me
        result += 0.245 * shift * np.clip(1 - (shift / 150) ** 2, 0, 1)
    return np.clip(result, 0, 255).astype("uint8")


def lookup(m, s):
    return cv2.resize(m.astype("float32") / 255, (512, 512), interpolation=cv2.INTER_CUBIC)[s]


def hem_edges(name, f, m):
    # Recover narrow lower flounces that fold under the skirt. Only extend
    # toward open air, never upward into hair, or through the game cushion.
    if name not in (
        "idle03",
        "idle04",
        "work02",
        "work03",
        "move01left",
        "move01right",
        "move02",
        "move02left",
        "move03right",
        "move03left",
    ):
        return m
    a = f[::2, ::2, 3]
    xx = X[::2, ::2]
    yy = Y[::2, ::2]
    span = (xx > 54) & (xx < 203) & (yy > 193)
    if name == "idle03":
        span &= ((yy > 211) & ((xx > 176) | (xx < 143))) | ((xx < 197) & (yy > 222))
    if name == "idle04":
        span &= (yy > 219) & (xx < 183)
    if name in ("move03left", "move03right"):
        span &= (yy > 180) & (xx > 78) & (xx < 177)
    sky = cv2.erode(a, np.ones((12, 1), np.uint8), anchor=(0, 0)) < 35
    above = cv2.dilate(m, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (12, 11)), anchor=(6, 10))
    caught = (above > 184) & (a > 50) & span & sky
    return np.maximum(m, 185 * caught.astype("uint8"))


def signed(m):
    return cv2.distanceTransform(m, cv2.DIST_L2, 5) - cv2.distanceTransform(1 - m, cv2.DIST_L2, 5)


def regions(gray, r, g, b, a, prior, shoe):
    # Snap the uncertain boundary to the ink separating dress, hair and tail.
    # A dark outline is more expensive to cross than any number of pale
    # pixels in a fold. Foreground hands, legs and objects retain their hue.
    solid = curve(a, 12, 125)
    skin = curve(r - b, 4, 13) * curve(g - b, -11, 1) * curve(r, 106, 155)
    patches, labels, sizes, _ = cv2.connectedComponentsWithStats((skin > 0.35).astype("uint8"), 8)
    skin *= (sizes[:, 4] > 24)[labels]
    pc = np.clip(prior, 0, 1)
    fg = pc > 0.45
    ink = curve(213 - gray, 20, 144)
    grad = cv2.morphologyEx(gray, cv2.MORPH_GRADIENT, None)
    cost = (1 + 22 * ink * ink + 3 * curve(grad, 48, 153)).astype("float32")
    fdist = cv2.distanceTransform(fg.astype("uint8"), cv2.DIST_L2, 3)
    bdist = cv2.distanceTransform((~fg).astype("uint8"), cv2.DIST_L2, 3)
    start = (
        (fdist > 4.7)
        | ((pc > 0.96) & (fdist > 2.25))
        | ((pc > 0.79) & (a > 200) & (bdist == 0) & (fdist > 3))
    )
    end = (bdist > 7.1) | ((pc < 0.035) & (bdist > 3.8))
    cost[a < 10] = 90.0
    # Grey values outside the silhouette are irrelevant, use the real matte.
    grow = np.where(start, 0.0, 175.0).astype("float32")
    back = np.where(end, 0.0, 175.0).astype("float32")
    for _ in range(10):
        grow = cv2.min(grow, cv2.erode(grow, None) + cost)
        back = cv2.min(back, cv2.erode(back, None) + cost)
    score = back - grow + 6 * (pc - 0.34)
    score[(a < 9)] = -15
    keep = (score > 0).astype("uint8")
    n, labels, st, _ = cv2.connectedComponentsWithStats(keep, 8)
    ok = st[:, 4] > 32
    ok[0] = False
    keep = ok[labels].astype("uint8")
    _, labels, st, _ = cv2.connectedComponentsWithStats(1 - keep, 8)
    keep[st[:, 4][labels] < 38] = 1
    keep[skin > 0.70] = 0
    border = cv2.GaussianBlur(keep.astype("float32"), (5, 5), 0.72)
    alpha = curve(border, 0.06, 0.88) * (1 - skin) * solid
    foot = curve(shoe, 0.20, 0.73)
    return alpha, foot, keep


def materials(f, m, sh, track, waist, name, idx):
    m, sh = couture(name, idx, m, sh)
    m = hem_edges(name, f, m)
    ys, xs = np.nonzero(m > 55)
    assert len(xs)
    left = max(0, int((xs.min() * 2 - 22) // 4) * 4)
    top = max(0, int(ys.min() * 2 - 20))
    w = min(512, int((xs.max() * 2 + 26) // 4) * 4) - left
    h = min(512, int(ys.max() * 2 + 22)) - top
    s = np.s_[top : top + h, left : left + w]
    b, g, r, a = cv2.split(f[s].astype("float32"))
    gray = 0.3 * r + 0.57 * g + 0.13 * b
    alpha, shoes, keep = regions(gray, r, g, b, a, lookup(m, s), lookup(sh, s))
    refine_boot_edges(name, idx, (left, top, w, h), gray, a, r, g, b, alpha, shoes)
    if name == "move03left" and 92 <= idx <= 189:
        knee = (X[s] > 99) & (X[s] < 138) & (Y[s] > 168) & (Y[s] < 195)
        bare = curve(r - g, 9, 17) * curve(r - b, -6, 6) * curve(r, 150, 190)
        alpha[knee] *= 1 - bare[knee]
    x = X[s] - waist[0]
    y = Y[s] - waist[1]
    tilt = track[-1] * np.pi / 180
    if name == "move03left":
        # The skirt streams behind her in flight. Her face stays upright while
        # the material swings around the waist, following the direction of travel.
        profile = min(1, max(0, (idx - 76) / 22), max(0, (194 - idx) / 10))
        tilt -= 1.08 * profile
        x -= 8 * profile
        y += 9 * profile
    u = x * math.cos(tilt) + y * math.sin(tilt)
    v = y * math.cos(tilt) - x * math.sin(tilt)
    # The same motif falls into highlights and dark folds with the fabric.
    fold = cv2.GaussianBlur(gray, (11, 11), 2.5)
    detail = cv2.GaussianBlur(gray, (31, 31), 7)
    u = u + np.clip((fold - detail) / 31, -1.35, 1.35)
    v = v + np.clip((235 - detail) * 0.035, 0, 3.4)
    t = np.abs(u)
    # Garment expansion from waist to hem. The geometry is expressed in
    # fabric coordinates to follow the actor, not in screen coordinates.
    flank = np.maximum(0, v)
    spread = 13 + 0.72 * flank
    skew = t / (spread + 4)
    full = cv2.morphologyEx(
        keep, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (15, 15))
    )
    dist = cv2.distanceTransform(full, cv2.DIST_L2, 3)
    dist = cv2.GaussianBlur(dist, (7, 7), 1.3) * 0.5
    edge = cv2.distanceTransform((a > 110).astype("uint8"), cv2.DIST_L2, 3) * 0.5
    hem = (edge < dist + 5) & (v > 8)
    side = skew > 1.08
    collar = (v < 0) & (t < 15)
    sleeve = side & (v < 28) & (t > 13)
    # Preserve the actual shading of the underskirt and tassels. Hard bands on
    # a moving leg make a false edge, so only use the traced shoe region there.
    skin = ((r - b > 13) & (g - b > 0) & (r > 155)).astype("uint8")
    near_skin = cv2.dilate(skin, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (12, 12)))
    braid = (near_skin > 0) & (v > 30) & (t < 25) & (gray > 140) & (shoes < 0.25)
    middle = (v > 1) & (v < 51) & (t < 11 + 0.38 * flank)
    trim_base = (dist < 2.95) & hem
    # highlight values are separate from coverage so white never shines
    # through merely because a blue or red fabric is light in a fold.
    value = np.clip(np.rint((gray - 28.0) * 0.28), 0, 63).astype("uint8")
    value[alpha < 0.01] = 0
    matte = np.round(alpha * 255).astype("uint8")
    foot = (shoes > 0.38) & (v > 17)
    if name in ("idle03", "idle04", "idle05", "work02", "move03left", "move03right"):
        foot = shoes > 0.45

    def layers():
        for style in styles:
            # indices 1..16 main, 17..32 placket, 33..48 sleeves, 49..64 shoes,
            # 65..80 lining, 81..96 binding, 97..112 inlay. Remaining inks
            # select details that are part of the costume, lit by its line art.
            v0 = v + 0.085 * t
            if name in ("idle03", "idle04", "idle05"):
                v0 = Y[s] - 145
            tone = np.clip((v0 + 14) * 0.18, 0, 15).astype("uint8")
            zone = 1 + tone
            front = (v > -22) & (v < 49)
            if style == "christmas":
                seam = t - 11 - 0.18 * flank + 0.95 * np.sin(v * 0.185)
                centre = (seam < 0) & front
                zone[centre] += 16
                zone[sleeve] = 33 + tone[sleeve]
                zone[(np.abs(seam) < 0.75) & middle & (v >= 1)] = 105
                zone[(t < 1.1) & (v > 2) & (v < 30)] = 83
                trim = dist + 0.43 * np.cos(0.83 * u + 0.15 * v)
                zone[(trim < 5.25) & hem] = 105
                zone[(trim < 4.45) & hem] = 86
                zone[(trim < 1.3) & hem] = 81
                dx = (u + 6 + np.floor((v + 3) / 23) * 11) % 23 - 11.5
                dy = (v + 3) % 23 - 11.5
                dx = np.abs(dx)
                dy = np.abs(dy)
                snow = (np.minimum(dx, np.abs(0.5 * dx - 0.866 * dy)) < 0.56) & (
                    dx * dx + dy * dy < 10.8
                )
                zone[snow & (v > 6) & (dist > 7) & (~centre) & (~sleeve)] = 83
                for y0 in (14, 23, 32):
                    zone[(t * t + (v - y0) ** 2 < 2.25) & middle] = 101
            elif style == "spring":
                seam = t - 9 - 0.31 * flank + 1.6 * np.cos(v * 0.14)
                centre = (seam < 0) & front
                zone[centre] += 16
                zone[sleeve] = 33 + tone[sleeve]
                zone[(np.abs(seam) < 1.1) & middle] = 103
                zone[(np.abs(u - 0.66 * (v + 17) + 4) < 1.25) & collar] = 101
                # plum blossom brocade in alternating rows and scalloped binding
                dx = (u + np.floor((v + 7) / 20) * 10) % 20 - 10
                dy = (v + 7) % 20 - 10
                r2 = dx * dx + dy * dy
                petal = r2 < (5.1 + 3.1 * np.cos(np.arctan2(dy, dx) * 5))
                zone[petal & (dist > 4) & (v > 5) & (~sleeve)] = 108
                zone[(r2 < 0.95) & (dist > 4) & (v > 5) & (~sleeve)] = 97
                zone[(dist < 3.2) & hem] = 84
                zone[(np.abs(dist - 4.7 + 0.8 * np.cos(u * 0.7)) < 0.65) & hem] = 104
            elif style == "moon":
                seam = u - 0.46 * v + 4 + 3 * np.sin(v * 0.13)
                centre = (seam < 0) & (u > -(14 + 0.4 * flank)) & front
                zone[centre] += 16
                zone[sleeve] = 33 + tone[sleeve]
                zone[(np.abs(seam) < 1) & middle] = 97
                # Subtle gilded waves embroidered into the lower silk.
                wave = dist + 1.8 * np.sin(u * 0.23 + v * 0.11)
                zone[hem & (wave < 4.3)] = 84
                zone[hem & ((np.abs(wave - 5) < 0.56) | (np.abs(wave - 8) < 0.44))] = 100
                zone[
                    (np.abs((u + 6) % 16 - 8) + np.abs((v - 2) % 16 - 8) * 0.6 < 1.25)
                    & (dist > 6)
                    & (v > 3)
                ] = 97
            elif style == "halloween":
                seam = t - 10 - 0.29 * flank - 1.65 * np.cos(v * 0.18)
                centre = (seam < 0) & front
                zone[centre] += 16
                zone[sleeve] = 33 + tone[sleeve]
                zone[(np.abs(seam) < 1.0) & middle] = 86
                # Orange satin under a web-laced, pointed overdress.
                zig = np.abs((u + v * 0.18) % 14 - 7)
                zone[(dist < (7 - zig * 0.56)) & hem] = 84
                zone[(dist < 1.4) & hem] = 105
                zone[(np.abs((u + v * 0.36) % 13 - 6.5) < 0.6) & centre & (v > 6)] = 108
                zone[(np.abs((u - v * 0.36) % 13 - 6.5) < 0.6) & centre & (v > 6)] = 108
                zone[
                    (np.abs((t - v * 0.28) % 19 - 9.5) + np.abs(v % 16 - 8) < 1.85)
                    & (dist > 8)
                    & (~centre)
                ] = 97
            elif style == "labor":
                seam = t - 11 - 0.34 * flank
                centre = (seam < 0) & (v > -12) & (v < 45)
                zone[centre] += 16
                zone[sleeve | collar] = 33 + tone[sleeve | collar]
                zone[(np.abs(t - 8.5) < 2.4) & collar] = 22
                zone[(np.abs(seam) < 0.65) & middle & ((v % 4) < 2.8)] = 98
                pocket = (t < 12) & (v > 15) & (v < 30 - 0.28 * t)
                zone[pocket] = 7
                zone[pocket & (((v < 16) | (t > 11)) | ((v > 29 - 0.28 * t) & (t % 4 < 3)))] = 101
                zone[(dist < 2.4) & hem] = 85
                zone[(dist > 4) & (dist < 4.7) & hem & ((u % 4) < 2.5)] = 98
            elif style == "national":
                seam = t - 6 - 0.44 * flank + 0.002 * flank**2
                centre = (seam < 0) & front
                zone[centre] += 16
                zone[sleeve] = 33 + tone[sleeve]
                zone[(np.abs(seam) < 1.5) & middle] = 104
                zone[(np.abs(seam - 3.5) < 0.57) & middle] = 98
                for y0 in (11, 19, 27):
                    zone[((t - 4.8) ** 2 + (v - y0) ** 2 < 2.4) & centre] = 105
                zone[trim_base] = 83
                zone[hem & (dist > 4.1) & (dist < 5.3)] = 99
                zone[
                    (np.abs(t % 18 - 9) * 0.75 + np.abs((v + 5) % 18 - 9) < 1.6)
                    & (dist > 7)
                    & (~centre)
                    & (v > 4)
                ] = 100
            zone[braid] = 88
            # The waist is a band on the character, under the clasp.
            if track[11] > 0.66:
                zone[(np.abs(v + 2.4) < 2.6) & (t < 14.2)] = 112
                zone[(np.abs(v + 5.1) < 0.55) & (t < 13.4)] = 99
            zone[foot] = 53
            zone[(alpha < 0.008)] = 0
            yield zone

    return [left, top, w, h], matte, value, layers()
