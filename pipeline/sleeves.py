"""Adjust visible cuffs along the ink of each moving sleeve."""

import cv2
import numpy as np

Y, X = np.mgrid[:512, :512].astype("float32") * 0.5


def adjusted(masks, i, mask, light, zone, box, track):
    left, top, w, h = box
    sel = np.s_[top : top + h, left : left + w]
    score = masks[i].astype("float32") / 255
    if 0 < i < len(masks) - 1:
        for near in [masks[i - 1], masks[i + 1]]:
            shift = near.astype("float32") / 255 - score
            score += 0.21 * shift * np.clip(1 - (shift / 0.59) ** 2, 0, 1)
    pc = cv2.resize(score, (512, 512), interpolation=cv2.INTER_CUBIC)[sel]
    visible = mask > 95
    # Follow the dark curve between the hanging cuff and the front apron.
    ink = np.maximum(0, 1 - light.astype("float32") / 55)
    cost = 1 + 14 * ink * (ink + 0.25)
    start = (pc > 0.77) & visible
    end = (pc < 0.24) & visible
    cost[~visible] = 30
    arm = np.where(start, 0.0, 160.0).astype("float32")
    body = np.where(end, 0.0, 160.0).astype("float32")
    for step in range(8):
        arm = cv2.min(arm, cv2.erode(arm, None) + cost)
        body = cv2.min(body, cv2.erode(body, None) + cost)
    diff = (body - arm) + 5 * (pc - 0.45)
    estimate = cv2.GaussianBlur((diff > 0).astype("float32"), (7, 7), 1.38) > 0.46
    estimate &= mask > 0
    # The original vertical apron seams and pocket belong to the bib.
    # Preserve only the top collar in the chest, not the former sleeve wedges.
    x = X[sel] - track[6]
    y = Y[sel] - track[7]
    collar = (track[8] > 0.4) & (abs(x) < 14) & (y < 17)
    base = zone.copy()
    old = (base >= 33) & (base <= 48) & (~collar)
    base[old] -= 32
    uv = (base >= 1) & (base <= 80) & (mask > 40)
    tone = (zone.astype("int16") - 1) % 16
    # Keep sleeves away from jewelry. The paint still receives original light.
    patch = estimate & uv & ((zone <= 48) | (zone >= 65))
    patch |= estimate & (zone >= 81) & (zone <= 111)
    base[patch] = 33 + np.minimum(15, tone[patch])
    return base
