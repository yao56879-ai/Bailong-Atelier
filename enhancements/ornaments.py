"""Hand-drawn scalable parts for the six local costumes. Rasterized once per style by Qt."""

from functools import lru_cache
from PySide6.QtCore import QRectF
from PySide6.QtGui import QImage

INK = "#39243f"
PAINT = {
    "gold": ("#fff8bb", "#ffd464", "#d48227", "#ffed92"),
    "red": ("#ff7a70", "#f33e52", "#ba163c", "#891c44"),
    "green": ("#84d7ac", "#278569", "#17524e", "#0d4241"),
    "cream": ("#fffffe", "#fff9ed", "#ded6e2", "#bab7d9"),
    "rose": ("#fff3dd", "#ffb5b1", "#f56469", "#a92849"),
    "silk": ("#ffec9b", "#ff7a3e", "#e22732", "#9f112c"),
    "sea": ("#daffff", "#8de4ed", "#4a8ac7", "#495896"),
    "sky": ("#fffdfa", "#dcf7fb", "#96c9eb", "#7198d1"),
    "indigo": ("#ad9ade", "#7753a6", "#472967", "#312044"),
    "dark": ("#9672b1", "#513a7c", "#332244", "#211b38"),
    "amber": ("#fff295", "#ffba31", "#f97523", "#cd4230"),
    "denim": ("#bfe8ff", "#77abd7", "#3e68a1", "#263f70"),
    "navy": ("#90aec5", "#4b6a89", "#283b5e", "#1e2647"),
    "scarlet": ("#ff9072", "#ff4941", "#da1728", "#9c132a"),
}
GRADIENTS = "".join(
    '<linearGradient id="'
    + name
    + '" x1="20%" x2="64%" y1="0%" y2="100%">'
    + "".join(
        f'<stop offset="{stop}%" stop-color="{color}"/>'
        for color, stop in zip(stops, (0, 35, 80, 100))
    )
    + "</linearGradient>"
    for name, stops in PAINT.items()
)


def render(rect, art):
    x, y, w, h = rect
    text = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {w} {h}" width="{w * 4}" height="{h * 4}">
    <defs>{GRADIENTS}</defs><g stroke="{INK}" stroke-width=".94" stroke-linecap="round" stroke-linejoin="round">
    {art}</g></svg>'''
    raster = QImage.fromData(text.encode(), "SVG")
    if raster.isNull():
        raise RuntimeError("节日服饰矢量图无法读取")
    return raster.convertToFormat(QImage.Format.Format_ARGB32_Premultiplied), QRectF(
        *rect
    )


def place(art, x=0, y=0, s=1, a=0):
    return f'<g transform="translate({x} {y}) rotate({a}) scale({s})">{art}</g>'


def twin(art):
    return art + '<g transform="scale(-1 1)">' + art + "</g>"


def bead(x, y, r=2, fill="gold"):
    return (
        f'<circle cx="{x}" cy="{y}" r="{r}" fill="url(#{fill})" stroke-width=".63"/>'
        f'<ellipse cx="{x - r * 0.22}" cy="{y - r * 0.36}" rx="{r * 0.42}" ry="{r * 0.25}" fill="#fffdf1" stroke="none"/>'
    )


def knot(color="red", tail=1):
    loop = f"""<path fill="url(#{color})" d="M0 0C4-4 10-7 12-5Q14 0 11 4Q8 6 0 0Z"/>
    <path fill="none" stroke="#6b3447" stroke-width=".6" d="M2 0Q6-1 9-2M1 0Q6 0 8 2"/>
    <path stroke="none" fill="#fff6e4" opacity=".55" d="M4-2Q9-6 11-5L10-4Q8-4 4-2"/>"""
    flap = f"""<path fill="url(#{color})" d="M1 0Q6 3 9 10L5.5 9L4 12Q4 6 0 2Z"/>
    <path fill="none" stroke="#ffcf76" stroke-width=".8" d="M4 8L7 7"/>"""
    return (
        twin((flap if tail else "") + loop)
        + f'<rect x="-2.8" y="-2.7" height="6" width="5.6" rx="1.6" fill="url(#{color})"/>'
    )


STAR = """<path fill="url(#gold)" d="M0-8L2.3-2.5L8-2L3.7 1.7L4.9 7.7L0 4.5L-5 7.7L-3.8 1.8L-8-2L-2.3-2.5Z"/>
<path fill="#fff9c7" stroke="none" d="M0-6.1L.1 1L-6-1.3L-1.7-1.8Z"/><path fill="#be652c" stroke="none" d="M0 1L3 2L4.2 6.3L.3 3.7Z"/>"""
BELL = """<path fill="url(#gold)" d="M-5 2Q-3.8 0-4-2C-4-7 4-7 4-2Q4 0 5 2Q7 5 0 5T-5 2Z"/>
<path fill="none" stroke-width=".8" d="M-5 2Q0 .7 5 2"/><circle r="1.5" cy="2.3" fill="#704040" stroke="none"/>
<path stroke="#fffdd7" stroke-width="1.2" d="M-2-3L-2-1"/>"""
HOLLY = """<path fill="url(#green)" d="M1 0Q5-6 6-5L7-9L10-8L15-10L14-5L16-4L12-2L13 1L6 1Z"/>
<path fill="none" stroke="#c5e8a9" stroke-width=".72" d="M4-1L12-6"/>"""
HOLLY = (
    twin(HOLLY)
    + bead(-3, 1, 3.1, "red")
    + bead(3, 1, 3, "red")
    + bead(0, -3, 3.25, "red")
)
SNOW = "".join(
    f'<path d="M0 0V-9M-2-7L0-5L2-7" transform="rotate({i * 60})" stroke="#fff9ed" stroke-width="1.35" fill="none"/>'
    for i in range(6)
) + bead(0, 0, 2.2)


def flower(fill="rose"):
    petals = "".join(
        f'<path transform="rotate({i * 72})" stroke-width=".72" d="M0 0C-7-5-5-12 0-10C4-12 7-6 0 0Z" fill="url(#{fill})"/>'
        for i in range(5)
    )
    stamens = "".join(
        f'<path transform="rotate({i * 72})" d="M0 0L0-5" stroke="#ffefa0" stroke-width="1"/>'
        for i in range(5)
    )
    return petals + stamens + bead(0, 0, 2.8)


def tassel(color="red"):
    return (
        """<path d="M0-2V9" stroke="#754044" stroke-width="1.2"/>"""
        + bead(0, 4, 1.65)
        + bead(0, 8, 2, color)
        + f"""
    <path d="M-1.5 10Q-3 14-3 21Q.2 23 3 21Q3 14 1.5 10Z" fill="url(#{color})"/>
    <path d="M0 12V20" stroke="#ffc25e" stroke-width=".8"/>
    <rect x="-2.4" y="9" width="4.8" height="3" rx="1.2" fill="url(#gold)" stroke-width=".64"/>"""
    )


def christmas():
    hat = """<path d="M-32 2C-33-11-29-29-14-38C-2-45 19-38 29-32Q38-25 37-10L27-6L16-16Q25-7 25 5Z" fill="url(#red)"/>
    <path d="M-28-5C-28-21-19-34-8-36C-19-29-17-14-22-8Z" stroke="none" fill="#ff9191" opacity=".73"/>
    <path d="M17-15Q13-21 10-23C20-22 23-18 29-11L25-7L19-13Z" fill="#982444" stroke="none"/>
    <path d="M14-21Q20-14 21-8" stroke="#862039" fill="none"/>
    <path fill="url(#cream)" d="M-34-4Q-31-11-26-10Q-24-14-18-12Q-12-16-7-13Q-2-16 4-13Q10-15 16-11Q24-11 26-5Q33-3 30 4Q33 10 27 12Q24 16 19 12Q14 14 10 10Q6 12 1 9Q-5 11-9 8Q-16 11-21 9Q-24 12-29 9Q-37 12-37 5Q-41-2-34-4Z"/>
    <path d="M-34-1Q-25-10-14-9M-9-9Q4-12 20-6" stroke="#fff" stroke-width="3.6" fill="none"/>
    <path fill="url(#cream)" d="M28-11Q28-18 34-18Q38-23 43-18Q50-18 48-12Q54-7 48-3Q47 4 41 2Q35 6 32 0Q26 0 27-6Q24-8 28-11Z"/>
    <path d="M32-11Q36-17 42-15" stroke="#fff" stroke-width="3" fill="none"/>"""
    back = place(hat, -6, 4, 1, -11)
    hat = place(
        hat + place(SNOW, -8, -25, 0.87) + place(HOLLY, -26, 0, 0.68, -21),
        -6,
        4,
        1,
        -11,
    )
    pin = (
        place(knot("red"), 3, 3, 1, 15)
        + place(tassel("green"), -1, 5, 0.9)
        + place(HOLLY, 0, -2, 0.93, 15)
        + place(BELL, -1, 5, 0.81)
    )
    cape = twin("""<path fill="url(#cream)" d="M-12-7Q-17-9-18-4Q-23-6-23 0Q-29 2-25 7Q-24 11-18 9Q-14 13-10 9Q-6 10-2 5L0 0Q-8-1-12-7Z"/>
    <path d="M-23 4Q-22 0-17-1" stroke="#fff" stroke-width="2" fill="none"/>""")
    return dict(
        hat=(hat, (-55, -45, 111, 79), 39),
        back=(back, (-55, -45, 111, 79)),
        pin=(pin, (-20, -18, 42, 48)),
        collar=(
            cape + place(knot("green"), 0, 2, 0.79) + place(BELL, 0, 6, 0.78),
            (-30, -11, 60, 31),
        ),
        sash=(
            place(knot("red"), 0, 0, 1.09) + place(SNOW, 0, 0, 0.77),
            (-18, -13, 37, 34),
        ),
    )


def spring():
    # Two silk flower combs with parallel red and gold tassels.
    comb = (
        place(tassel(), -10, 2, 0.9, 12)
        + place(tassel("gold"), -5, 2, 0.68, 5)
        + """
    <path fill="url(#red)" d="M-15 2Q-16-14-4-17Q8-20 13-6Q13 6 4 10Q-9 14-15 2Z"/>
    <path fill="none" d="M-14-5Q-8-9 3-7Q9-6 12-2M-14-1Q-7-5 4-3Q9-2 11 2" stroke="#ffdb80" stroke-width="1.35"/>
    <path fill="url(#gold)" d="M-14-6L-18-11Q-13-12-10-10L-9-16Q-7-12-6-9Z"/>"""
        + place(flower("rose"), 1, 2, 0.93, 19)
    )
    comb = place(comb, 0, 0, 1, -12) + place(flower("gold"), 12, 2, 0.49)
    blossom = place(flower("silk"), 0, 0, 0.82, -12)
    hat = place(comb, -36, 4) + place(blossom, 24, 3)
    pin = (
        place(tassel(), 5, 5, 1.15, -7)
        + place(tassel("gold"), -1, 7, 0.85, 3)
        + place(knot("red", 0), 2, 0, 1.04, 15)
        + place(flower("silk"), 0, -1, 1.16, 14)
        + place(flower("gold"), -9, -7, 0.55)
    )
    collar = (
        twin("""<path d="M0 5L-8-8Q-19-7-24 6L-9 11Z" fill="url(#red)"/>
    <path d="M-9-7Q-8 1 0 4Q-10 10-19 8" stroke="#ffdf70" stroke-width="1.6" fill="none"/>""")
        + place(flower("gold"), 0, 3, 0.45)
    )
    sash = (
        place(tassel(), 0, 6, 0.92)
        + place(knot("red", 0), 0, 0, 1.12)
        + """
    <path d="M0-9L9 0L0 9L-9 0Z" fill="url(#gold)"/><path d="M0-6L6 0L0 6L-6 0Z" fill="#c91837" stroke="none"/>"""
        + place(flower("gold"), 0, 0, 0.38)
    )
    return dict(
        hat=(hat, (-61, -24, 104, 65), 25),
        pin=(pin, (-19, -17, 42, 53)),
        comb=(comb, (-25, -28, 51, 65)),
        blossom=(blossom, (-15, -15, 30, 30)),
        collar=(collar, (-27, -12, 54, 30)),
        sash=(sash, (-17, -12, 34, 43)),
    )


@lru_cache(maxsize=6)
def pieces(style):
    parts = {
        "christmas": christmas,
        "spring": spring,
        "moon": moon,
        "halloween": halloween,
        "labor": labor,
        "national": national,
    }[style]()
    result = {}
    for key, (art, rect, *extra) in parts.items():
        result[key] = (*render(rect, art), *extra)
    return result


CRESCENT = """<path d="M5-11C-8-10-6 7 7 4Q13 2 14-4C15 7 6 15-5 11C-20 6-14-16 5-11Z" fill="url(#gold)"/>
<path d="M-8 6Q-14-3-4-9" fill="none" stroke="#fff9d4" stroke-width="1.2"/>"""
RABBIT = """<path d="M-5-5Q-12-20-8-21Q-4-22-1-7Q3-23 7-21Q11-20 5-5Q13 1 8 6Q5 10-3 9Q-13 8-10 0Z" fill="url(#cream)"/>
<path d="M-6-9L-8-17M3-9L6-17" stroke="#efacaf" stroke-width="1.7"/>
<path d="M-5-1V1M4-1V1" stroke-width="1.45"/>
<path d="M-2 2Q-1 3 0 2Q1 3 2 2" stroke-width=".74" fill="none"/>
<path d="M-8 2H-6M6 2H8" stroke-width="1.5" stroke="#ffa6a5"/>"""


def moon():
    chain = twin(
        """<path d="M0 11Q18 20 34 0M0 11Q20 29 34 0" stroke="#ae7925" fill="none" stroke-width=".74"/>"""
        + bead(9, 16.8, 1.4)
        + bead(16, 17, 1.6)
        + bead(24, 13, 1.5)
        + bead(29, 8, 1.5)
    )
    hat = (
        chain
        + place(CRESCENT, 0, 7, 0.78, -42)
        + bead(0, 7, 2.8, "sea")
        + place(flower("gold"), -32, 4, 0.7)
        + place(flower("gold"), 33, 3, 0.51)
    )
    pin = (
        place(tassel("sea"), 5, 6, 1.18, -2)
        + place(knot("sea"), 2, 1, 1.2, 23)
        + place(RABBIT, 0, 0, 0.91, 15)
        + place(flower("gold"), -8, 6, 0.51)
    )
    collar = (
        twin("""<path d="M0-1L8-8Q18-6 22 4Q10 5 8 12L0 5Z" fill="url(#sea)"/>
    <path d="M0 2L9-6M0 5Q8-2 19 0" fill="none" stroke="#fff3b5" stroke-width="1.2"/>""")
        + bead(0, 4, 3.6)
    )
    sash = (
        place(tassel("sea"), 0, 4, 0.95)
        + place(knot("sky"), 0, 0, 1.22)
        + place(CRESCENT, 0, -1, 0.68, -23)
        + place(STAR, 1, -2, 0.51)
    )
    return dict(
        hat=(hat, (-47, -9, 94, 36), 18),
        back=(chain, (-47, -9, 94, 36)),
        pin=(pin, (-21, -25, 44, 64)),
        collar=(collar, (-25, -12, 50, 28)),
        sash=(sash, (-19, -12, 38, 40)),
    )


PUMPKIN = """<path d="M-2-6L-2-12L4-14L5-10L2-9L2-4Z" fill="url(#green)"/>
<path d="M0-7C-13-12-16 4-9 7C-4 10 4 10 9 7C17 2 11-12 0-7Z" fill="url(#amber)"/>
<path d="M-4-7Q-10 0-5 7M4-7Q10 0 5 7" stroke="#a43826" stroke-width=".72" fill="none"/>
<path fill="#3a2037" stroke="none" d="M-5-4L-2 0L-8 0ZM5-4L2 0L8 0ZM-7 2L-3 3L-2 2L0 4L3 2L4 3L7 2Q0 11-7 2Z"/>"""
BAT = twin("""<path d="M0-1Q6-9 15-7Q11-4 15 3Q9 0 8 6Q5 3 0 4Z" fill="url(#dark)"/>
<path d="M1 0L12-5" stroke="#b584cd" fill="none" stroke-width=".7"/>""")


def halloween():
    hat = """<path d="M-50 4Q-32-9-2-11Q24-10 46 6C38 18 6 16-7 14Q-27 16-50 4Z" fill="url(#dark)"/>
    <path d="M-33 0Q-25-27-9-41C-2-47 13-48 26-33L8-35Q17-11 27 1Q-2 8-33 0Z" fill="url(#indigo)"/>
    <path d="M-29-11Q-10-16 18-12L23-4Q-3-8-31-2Z" fill="url(#amber)"/>
    <path d="M-23-17Q-12-36-3-41Q-6-34-10-20Z" fill="#c597da" stroke="none" opacity=".52"/>
    <path d="M7-35Q1-37-3-32M-17-19Q-3-23 11-19" stroke="#4b2a67" fill="none"/>
    <path d="M-53 1Q-13 8 11 3Q34 0 43 0L47 6Q20 12-7 11Q-41 10-53 1Z" fill="url(#indigo)"/>
    <path d="M-44 4Q-8 16 41 5" stroke="#ec9739" stroke-width="1.2" fill="none"/>"""
    back = place(hat, -5, 4, 0.97, -11)
    hat = place(
        hat
        + place(STAR, -10, -26, 0.59)
        + place(STAR, 0, -18, 0.34)
        + place(knot("red"), -20, -7, 0.91, -11)
        + place(PUMPKIN, -20, -6, 0.68),
        -5,
        4,
        0.97,
        -11,
    )
    pin = (
        place(tassel("indigo"), 4, 4, 0.87)
        + place(BAT, 2, -1, 1.18, 23)
        + place(PUMPKIN, 0, 1, 0.82, 15)
    )
    collar = place(BAT, 0, -1, 1.49) + place(bead(0, 0, 4.5, "amber"), 0, 2)
    sash = place(knot("dark"), 0, 1, 1.2) + place(PUMPKIN, 0, 1, 0.72)
    return dict(
        hat=(hat, (-65, -51, 120, 86), 44),
        back=(back, (-65, -51, 120, 86)),
        pin=(pin, (-21, -19, 47, 47)),
        collar=(collar, (-26, -15, 52, 30)),
        sash=(sash, (-18, -12, 36, 32)),
    )


GEAR = (
    """<circle r="8.5" fill="url(#gold)"/>"""
    + "".join(
        f'<path transform="rotate({a})" d="M-2-7L-1.8-10.5L1.8-10.5L2-7" fill="#ffcb51" stroke-width=".7"/>'
        for a in range(0, 360, 45)
    )
    + """<circle r="4.3" fill="url(#navy)"/><circle r="2.3" fill="#cde5fc" stroke="none"/>"""
)


def labor():
    hat = """<path d="M-31 2Q-29-29 0-29Q31-29 31 2Z" fill="url(#amber)"/>
    <path d="M-8-27Q-26-14-24 0M8-27Q26-14 24 0" fill="none" stroke="#bd5827" stroke-width="1.3"/>
    <path d="M-6-2L-4-30Q0-33 4-30L6-2Z" fill="url(#gold)"/>
    <path d="M-30-7L-10-8L-10-13L-4-16L6-16L10-13L10-8L30-7L31 2L-31 2Z" fill="url(#gold)"/>
    <path d="M-31-2Q-5-7 31-2L39 4Q33 12 6 10L-31 6L-40 3Z" fill="url(#amber)"/>
    <path d="M-36 3Q0-2 36 3" stroke="#fff3a5" stroke-width="1.7" fill="none"/>
    <path d="M-22-17Q-19-22-14-23" stroke="#fff3a5" stroke-width="2.8" fill="none"/>"""
    back = place(hat, 1, 4, 1, -3)
    hat = place(hat + place(GEAR, 0, -8, 0.68), 1, 4, 1, -3)
    pin = (
        place(knot("denim"), 0, 1, 1.1, 16)
        + place(GEAR, 0, 0, 0.88, 12)
        + place(GEAR, 10, -8, 0.55)
    )
    collar = twin(
        """<path d="M-4 12L-11-5L-18-3L-13 12" fill="url(#denim)"/>
    <path d="M-14-2L-9 10" stroke="#ffd077" stroke-width=".8" stroke-dasharray="2,1" fill="none"/>
    <path d="M0 5L-9-8L-21 0L-8 8Z" fill="url(#cream)"/>"""
        + bead(-10, 9, 2.05)
    )
    collar += place(knot("red"), 0, 1, 0.66)
    sash = """<path d="M-13-6H13V7L0 13L-13 7Z" fill="url(#denim)"/>
    <path d="M-10-4H10V5L0 10L-10 5Z" stroke="#ffedc5" stroke-width=".85" stroke-dasharray="2,1" fill="none"/>
    <path d="M-6 5L2-3C0-6 2-11 6-10L4-7L6-5L10-7Q9-1 4-1L-3 7Z" fill="url(#cream)" stroke-width=".76"/>""" + bead(
        -9, -2, 1.28
    )
    return dict(
        hat=(hat, (-45, -35, 92, 57), 33),
        back=(back, (-45, -35, 92, 57)),
        pin=(pin, (-19, -18, 40, 43)),
        collar=(collar, (-24, -12, 48, 28)),
        sash=(sash, (-16, -13, 32, 31)),
    )


def national():
    # Festive rosette and a short gold-trimmed cape.
    arc = twin(
        """<path d="M0 4L8-4L10 4L18-3L20 6L29-1L30 11Q16 7 0 12Z" fill="url(#gold)"/>
    <path d="M0 8Q14 4 28 8" stroke="#c63233" stroke-width="2.5" fill="none"/>"""
        + bead(18, -3, 2)
        + bead(29, -2, 2.5)
    )
    hat = arc + place(STAR, 0, -1, 1.35) + bead(0, 1, 2, "red")
    feather = """<path d="M0 1Q2-10 11-14Q10-10 7-8L12-9Q7-2 0 1Z" fill="url(#gold)"/>
    <path d="M1 0L9-12" fill="none" stroke="#fff5c4" stroke-width=".69"/>"""
    pin = (
        place(feather, 1, -4, 1.36, 8)
        + place(feather, 2, -4, 1.18, 38)
        + place(knot("scarlet"), 1, 3, 1.13, 18)
        + place(flower("scarlet"), 0, 0, 1.01)
        + place(STAR, 0, 0, 0.74)
    )
    collar = (
        twin("""<path d="M0 2L8-8Q19-6 24 6L13 11L2 9Z" fill="url(#scarlet)"/>
    <path d="M8-7L3 6L15 8L22 4" fill="none" stroke="#ffda76" stroke-width="1.6"/>
    <path d="M2 3L13 5L18 2" fill="none" stroke="#fff5ba" stroke-width=".84"/>""")
        + place(STAR, 0, 3, 0.8)
    )
    sash = place(knot("scarlet"), 0, 0, 1.32) + place(STAR, 0, 0, 0.96)
    return dict(
        hat=(hat, (-35, -17, 70, 34), 18),
        back=(arc, (-35, -17, 70, 34)),
        pin=(pin, (-19, -28, 46, 57)),
        collar=(collar, (-28, -12, 56, 28)),
        sash=(sash, (-19, -12, 38, 33)),
    )
