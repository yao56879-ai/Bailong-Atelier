"""Starting points for local registration, including the two hand-keyed turns."""

import cv2 as cv

# frame, crown x/y, head roll, yaw. The right flight turns past 180 degrees.
_TURNS = {
    "move03left": (
        (171, 96, 60, 3.7, -58),
        (174, 96, 61, 0, -61),
        (178, 96, 60, 0, -71),
        (182, 97, 58, 1, -91),
        (185, 100, 54, 1, -116),
        (189, 105, 50, 0, -145),
        (194, 110, 47, 0, -164),
        (199, 113, 44, 0, -168),
        (203, 116, 42, 0, -154),
        (206, 119, 41, -1, -134),
        (209, 121, 40, -3, -102),
        (211, 122, 40, -4, -84),
        (214, 124, 40, -4, -63),
        (217, 125, 40, -3, -46),
        (220, 125, 39, -3, -29),
        (224, 123, 37, -1, -14),
        (228, 121, 36, 1, -5),
        (232, 120, 36, 1, 0),
    ),
    "move03right": (
        (198, 170, 47, 6, 17),
        (202, 169, 48, 5, 23),
        (205, 162, 50, 2, 39),
        (208, 157.5, 50, 0, 61),
        (210, 154, 49, 1, 76),
        (212, 152, 47, 2, 93),
        (214, 149, 45, 0, 139),
        (216, 146, 42, -2, 175),
        (218, 145, 41, -2, 197),
        (220, 144, 39, -1, 227),
        (222, 142, 38, -2, 260),
        (224, 140, 38, -3, 286),
        (227, 136, 37, -4, 315),
        (230, 132, 35, -4, 337),
        (234, 127, 33, -2, 352),
        (238, 125, 33, -3, 360),
    ),
}


def pose_time(index):
    # The source holds each fifth image for an extra encoded frame.
    return index - (index + 3) // 5


def interpolate(keys, index):
    for a, b in zip(keys, keys[1:]):
        if index <= b[0]:
            t = (pose_time(index) - pose_time(a[0])) / (pose_time(b[0]) - pose_time(a[0]))
            return tuple(x + (y - x) * t for x, y in zip(a[1:], b[1:]))
    return keys[-1][1:]


def unit(x):
    return min(1.0, max(0.0, x))


def head_pose(clip, index, tracks):
    yaw = 0.0
    width = 1.0
    keys = _TURNS.get(clip)
    turning = keys and keys[0][0] <= index <= keys[-1][0]
    if turning and index % 5 == 2:
        index -= 1
    x, y, roll, px, py, opacity = tracks[index][1][:6]
    if turning:
        x, y, roll, yaw = interpolate(keys, index)
    elif clip == "move03left" and index < 171:
        profile = unit((index - 71) / 18)
        x += 14 * profile
        yaw = -58 * profile
    elif clip == "move03right" and index < 198:
        profile = unit((index - 88) / 17)
        x -= 6 * profile
        yaw = 17 * profile

    # The original hair clip stays visible throughout the left turn. On the
    # clockwise turn it goes behind the hair, then returns beside the left ear.
    if clip == "move03left" and 176 <= index <= 216:
        opacity = 1.0
        width = 1 - 0.46 * unit((abs(px - x) - 18) / 19)
    elif clip == "move03right" and 201 <= index <= 225:
        px, py, opacity, width = interpolate(
            (
                (201, 216, 82, 1, 1),
                (204, 215, 84, 0.92, 0.79),
                (206, 212, 83, 0.45, 0.50),
                (208, 210, 83, 0, 0.40),
                (216, 96, 80, 0, 0.40),
                (218, 94, 82, 0.77, 0.48),
                (219, 99, 80, 1, 0.59),
                (220, 105, 79, 1, 0.72),
                (221, 122, 78, 1, 0.95),
                (223, 141, 77, 1, 1),
                (224, 150, 76, 1, 1),
                (225, 153, 75, 1, 1),
            ),
            index,
        )
    return (x, y, roll, yaw, px, py, opacity, width)


def running_arm(imgs):
    refs = [
        (106, 143, 151, 0),
        (122, 161, 157, 0),
        (139, 162, 157, 0),
        (110, 147, 168, 1),
        (126, 152, 171, 1),
        (135, 147, 172, 1),
        (112, 141, 174, 2),
        (118, 129, 174, 2),
        (120, 139, 175, 2),
        (128, 139, 174, 2),
    ]
    result = {}
    for i in range(105, 174):
        b = imgs[i]
        if i in (114, 115, 116, 117, 130, 131, 132, 133, 145, 146, 147, 148, 160, 161, 162, 163):
            continue
        found = []
        for ref, x, y, level in refs:
            left, t, r, d = (
                (x - 27, y - 9, x + 9, y + 15) if level == 0 else (x - 20, y - 12, x + 10, y + 11)
            )
            patch = imgs[ref][t:d, left:r]
            matrix = cv.matchTemplate(
                b[t - 12 : d + 12, left - 19 : r + 19], patch, cv.TM_CCOEFF_NORMED
            )
            _, val, _, (dx, dy) = cv.minMaxLoc(matrix)
            found.append((val, x + dx - 19, y + dy - 12, level))
        _, x, y, level = max(found)
        result[i] = sleeve(x, y, level)
    return result


def sleeve(x, y, level):
    # Local silhouette of the sleeve *and hand* in front of the bodice.
    pts = [
        [
            (-34, 9),
            (-21, -5),
            (-10, 0),
            (-3, -7),
            (4, -8),
            (9, -2),
            (8, 3),
            (-7, 12),
            (-13, 20),
            (-23, 26),
            (-30, 28),
            (-33, 21),
            (-32, 14),
        ],
        [
            (-27, -4),
            (-18, -15),
            (-9, -9),
            (1, -7),
            (8, -4),
            (9, 1),
            (4, 5),
            (-4, 5),
            (-10, 16),
            (-18, 17),
            (-28, 8),
        ],
        [
            (-28, -4),
            (-22, -16),
            (-11, -11),
            (4, -6),
            (9, -1),
            (7, 4),
            (-3, 6),
            (-8, 14),
            (-13, 15),
            (-24, 9),
        ],
    ][level]
    return [[x + u, y + v] for u, v in pts]
