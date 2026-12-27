"""Manual rotoscope overrides for crossed limbs and translucent magic effects."""

import numpy as np
import cv2


def interp(keys, i):
    return tuple(np.interp(i, *[np.asarray(keys)[:, j] for j in (0, k)]) for k in range(1, len(keys[0])))


def couture(name, i, m, sh):
    if name not in ("21", "22", "work01", "idle03", "move03left"):
        return m, sh
    m = m.copy()
    sh = sh.copy()

    def field(coords, fill=255, foot=None, dx=0, dy=0):
        pts = (np.array(coords).reshape(-1, 2) + [dx, dy]).round().astype("int32")
        cv2.fillPoly(m, [pts], fill)
        if foot is not None:
            cv2.fillPoly(sh, [pts], foot)

    if name == "21":
        if 29 <= i <= 63:
            # The scroll's knobs sit in front of both sleeves.
            if 35 <= i <= 61:
                field([78, 146, 91, 146, 92, 172, 84, 184, 79, 183], 0)
            if 32 <= i <= 62:
                field([165, 159, 168, 169, 167, 176, 160, 184, 155, 182, 160, 162], 0)
        if 64 <= i <= 84:
            strength = np.interp(i, [64, 65, 66, 80, 84], [0, 170, 255, 255, 0])
            dx, dy = interp([(64, 0, 0), (70, -1, 0), (74, -2, 1), (80, -2, 6), (84, 0, 10)], i)
            before = m.copy()
            # Purple to the right of the cuff belongs to the hair behind the sleeve.
            field([177, 159, 190, 161, 194, 183, 179, 184, 168, 179, 173, 173], 0, dx=dx, dy=dy)
            field(
                [
                    145,
                    150,
                    151,
                    147,
                    164,
                    149,
                    169,
                    149,
                    174,
                    160,
                    175,
                    165,
                    172,
                    173,
                    168,
                    179,
                    162,
                    180,
                    150,
                    171,
                    146,
                    163,
                ],
                dx=dx,
                dy=dy,
            )
            field([152, 155, 161, 153, 172, 159, 178, 161, 177, 173, 167, 177, 153, 171], dx=dx, dy=dy)
            field(
                [79, 145, 102, 144, 110, 152, 95, 173, 85, 180, 77, 178, 75, 162, 79, 156],
                dx=-dx,
                dy=dy * 0.7,
            )
            if i <= 66:
                field([89, 150, 99, 145, 110, 147, 111, 162, 102, 170, 91, 169])
            m = cv2.addWeighted(before, 1 - strength / 255, m, strength / 255, 0)
    if name == "22" and 19 <= i <= 64:
        # Reserve the palm even when the magic seal turns the skin lilac.
        dx, dy = interp(
            [(19, 1, 1), (23, 0, 0), (51, 0, 0), (57, -1, -1), (60, -2, -2), (64, -2, -1)], i
        )
        field(
            [
                76,
                145,
                84,
                145,
                91,
                141,
                99,
                142,
                104,
                146,
                103,
                154,
                106,
                164,
                104,
                166,
                100,
                163,
                100,
                172,
                96,
                172,
                94,
                165,
                92,
                173,
                89,
                174,
                89,
                164,
                83,
                171,
                79,
                171,
                83,
                162,
                75,
                164,
                73,
                162,
                84,
                150,
                77,
                149,
            ],
            0,
            dx=dx,
            dy=dy,
        )
    if name == "work01" and 55 <= i <= 71:
        before = m.copy()
        field([111, 143, 133, 143, 138, 151, 136, 161, 116, 161], 0)
        f = (i - 55) / 16
        m = cv2.addWeighted(before, f, m, 1 - f, 0)
    if name == "idle03":
        if 26 <= i <= 103:
            # Slightly wider bell sleeve behind the raised book, in front of the hair.
            if 36 <= i <= 98:
                field([83, 180, 101, 176, 98, 183, 98, 196, 84, 196, 84, 189])
                field(
                    [
                        119,
                        185,
                        129,
                        190,
                        139,
                        197,
                        137,
                        207,
                        145,
                        213,
                        148,
                        225,
                        144,
                        227,
                        138,
                        218,
                        126,
                        211,
                    ]
                )
                field([49, 199, 63, 199, 98, 195, 101, 208, 105, 223, 55, 225], 0)
            # Protect the translucent wing in the space between the raised feet.
            if 38 <= i <= 100:
                field(
                    [
                        184,
                        139,
                        241,
                        137,
                        240,
                        190,
                        227,
                        183,
                        219,
                        179,
                        210,
                        178,
                        201,
                        174,
                        196,
                        172,
                        191,
                        171,
                        185,
                        168,
                    ],
                    0,
                    0,
                )
                ay = interp(
                    [
                        (38, 174),
                        (40, 153),
                        (43, 145),
                        (46, 141),
                        (51, 137),
                        (55, 137),
                        (60, 145),
                        (63, 142),
                        (68, 137),
                        (73, 137),
                        (78, 145),
                        (83, 142),
                        (88, 137),
                        (92, 138),
                        (96, 146),
                        (100, 158),
                    ],
                    i,
                )[0]
                # A shoe and its matching ankle strap pass behind the wing's spar.
                field(
                    [
                        193,
                        ay + 10,
                        197,
                        ay + 4,
                        202,
                        ay + 1,
                        206,
                        ay,
                        209,
                        ay + 2,
                        210,
                        ay + 7,
                        208,
                        ay + 13,
                        207,
                        ay + 17,
                        200,
                        ay + 15,
                        195,
                        ay + 13,
                    ],
                    255,
                    255,
                )
                field(
                    [
                        188,
                        148,
                        194,
                        151,
                        201,
                        154,
                        207,
                        158,
                        212,
                        164,
                        214,
                        170,
                        209,
                        168,
                        204,
                        164,
                        195,
                        161,
                        187,
                        160,
                    ],
                    0,
                    0,
                )
                x, y = interp(
                    [
                        (38, 229, 183),
                        (40, 226, 173),
                        (43, 220, 161),
                        (46, 219, 160),
                        (48, 220, 160),
                        (52, 225, 163),
                        (55, 223, 162),
                        (59, 217, 158),
                        (61, 216, 158),
                        (65, 221, 160),
                        (69, 225, 162),
                        (72, 224, 161),
                        (75, 220, 160),
                        (79, 216, 158),
                        (83, 219, 160),
                        (86, 222, 161),
                        (90, 225, 163),
                        (93, 223, 162),
                        (96, 220, 162),
                        (98, 220, 165),
                        (100, 217, 174),
                    ],
                    i,
                )
                # Knee and cuff are distinct from the hovering tail above.
                field(
                    [
                        -13,
                        0,
                        -11,
                        -9,
                        -7,
                        -13,
                        1,
                        -17,
                        6,
                        -17,
                        9,
                        -15,
                        9,
                        -10,
                        6,
                        -5,
                        4,
                        -2,
                        2,
                        2,
                        5,
                        11,
                        0,
                        13,
                        -2,
                        6,
                        -7,
                        3,
                    ],
                    255,
                    255,
                    x,
                    y,
                )
                field([-10, 0, -1, 1, 1, 4, -4, 6, -12, 4], 255, 255, x, y)
                field(
                    [
                        180,
                        182,
                        190,
                        174,
                        198,
                        173,
                        204,
                        177,
                        211,
                        179,
                        216,
                        183,
                        218,
                        187,
                        224,
                        192,
                        231,
                        195,
                        239,
                        195,
                        241,
                        197,
                        233,
                        204,
                        221,
                        209,
                        207,
                        214,
                        190,
                        218,
                        180,
                        217,
                    ]
                )
                field([217, 170, 240, 179, 247, 195, 235, 195, 230, 193, 225, 193, 218, 187], 0, 0)
                if y < 169:
                    field([0, 2, 2, 4, 5, 11, -1, 12, -2, 4], 255, 255, x, y)
        if 104 <= i <= 122:
            field(
                [
                    180,
                    161,
                    195,
                    164,
                    214,
                    177,
                    227,
                    192,
                    235,
                    205,
                    228,
                    208,
                    217,
                    202,
                    209,
                    198,
                    193,
                    188,
                    181,
                    184,
                ],
                0,
                0,
            )
    return m, sh


def refine_boot_edges(name, i, box, gray, a, r, g, b, alpha, shoe):
    # Trust enclosed original ink at the small moving shoe tips. Especially
    # at the end of a kick, the ribbon and wing outline are <3 px apart.
    x, y, _, _ = box

    def crop(x0, y0, x1, y1):
        return np.s_[max(0, 2 * y0 - y) : 2 * y1 - y, max(0, 2 * x0 - x) : 2 * x1 - x]

    if name == "idle03" and 38 <= i <= 101:
        s = crop(183, 132, 251, 187)
    elif name == "move03left" and 97 <= i <= 185:
        s = crop(139, 139, 237, 209)
    else:
        return
    base = alpha[s]
    if not base.size:
        return
    prior = shoe[s] * base
    if name == "move03left":
        pale = (gray[s] > 162) & (a[s] > 98)
    else:
        pale = (gray[s] > 146) & (a[s] > 98) & (r[s] - g[s] < 13) & (r[s] - b[s] < 7)
    n, labels, st, cent = cv2.connectedComponentsWithStats(pale.astype("uint8"), connectivity=4)
    cut = np.zeros_like(base)
    add = cut.copy()
    for k in range(1, n):
        left, top, w, h, area = st[k]
        if area < 46:
            continue
        region = labels == k
        if name == "move03left":
            if (
                left > 3
                and top > 3
                and left + w >= base.shape[1] - 1
                and area > 400
                and np.mean(base[region]) < 0.61
            ):
                cut[region] = 1
        elif left + w >= base.shape[1] - 1 or (left == 0 and top + h < 85) or (top == 0 and area > 600):
            cut[region] = 1
        elif (
            np.mean(prior[region]) > 0.24 or (top < 28 and left > 9 and left + w < 66 and area > 50)
        ) and area <= 2570:
            add[region] = 1
    for obj in (add, cut):
        obj[:] = cv2.GaussianBlur(cv2.dilate(obj, None), (5, 5), 0.68)
    base[:] = np.maximum(base, add) * (1 - cut)
    shoe[s] = np.maximum(shoe[s], add)
