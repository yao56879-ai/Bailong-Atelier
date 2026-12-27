"""Shared native UI primitives for the white dragon's small windows."""

from functools import lru_cache
from PySide6.QtCore import Qt, QRectF, QSize
from PySide6.QtGui import QPainter, QPen, QColor, QPixmap, QIcon, QPalette
from PySide6.QtWidgets import QPushButton, QAbstractButton, QFrame

INK = "#302842"
MUTED = "#716783"
ACCENT = "#7052ab"
FONT = '"Microsoft YaHei UI","Microsoft YaHei","Segoe UI"'
STYLES = f"""
QWidget {{ font-family:{FONT}; font-size:13px; color:{INK}; }}
QLabel {{ background:transparent; border:none; }}
QPushButton {{ background:#f1edf8; border:1px solid transparent; color:#574072; padding:6px 12px; border-radius:8px; }}
QPushButton:hover {{ background:#e8e0f4; color:#4a326c; }}
QPushButton:pressed {{ background:#ded2ee; }}
QPushButton:focus {{ border-color:#9476c2; }}
QPushButton:disabled {{ background:#f2f0f6; color:#8b8299; }}
QPushButton#primary {{ background:{ACCENT}; color:white; font-weight:600; }}
QPushButton#primary:hover {{ background:#5d4296; }}
QPushButton#primary:pressed {{ background:#503386; }}
QPushButton#primary:focus {{ border-color:#453174; }}
QPushButton#primary:disabled {{ background:#e5dff1; color:#65517e; }}
QPushButton#stop {{ color:#fff; background:#a2384d; }}
QPushButton#stop:hover {{ background:#8f2941; }}
QPushButton#tool {{ border:1px solid transparent; color:#675782; background:transparent; padding:0; border-radius:7px; }}
QPushButton#tool:hover {{ background:#eee9f7; }}
QPushButton#tool:focus {{ border-color:#9c83cb; }}
QPushButton#tool:pressed {{ background:#dfd4f0; }}
QPushButton#quiet {{ border:none; padding:4px 8px; color:#67489a; background:transparent; }}
QPushButton#quiet:hover {{ background:#f0ebf8; }}
QPushButton#quiet:focus {{ background:#ece4f7; }}
QPlainTextEdit,QTextBrowser,QListWidget {{ color:#342c44; border:0; selection-color:#36254d; selection-background-color:#e4d7fb; background:transparent; }}
QPlainTextEdit {{ placeholder-text-color:#695c79; }}
QScrollBar:vertical {{ background:transparent; margin:0; width:8px; }}
QScrollBar::handle:vertical {{ background:#d5cde2; border-radius:3px; min-height:18px; }}
QScrollBar::handle:vertical:hover {{ background:#a995c8; }}
QScrollBar::add-line:vertical,QScrollBar::sub-line:vertical {{ height:0; }}
QScrollBar::add-page:vertical,QScrollBar::sub-page:vertical {{ background:transparent; }}
QFrame#rule {{ background:#eae6f0; border:0; }}
QToolTip {{ color:white; background:#423352; border:0; padding:5px; }}
"""
PATHS = {
    "heart": "M12 20L3.6 12Q.4 8.4 3.5 5.1Q7 1.9 12 6.5Q17 1.9 20.5 5.1Q23.6 8.4 20.4 12Z",
    "hug": "M3 13V10A9 9 0 0 1 21 10V13M8.8 9V10M15.2 9V10M4 13C.8 13 1.7 19.2 5 20.2C8 21.4 10 18 9 16L7.5 14Q6 12 4 13ZM20 13C23.2 13 22.3 19.2 19 20.2C16 21.4 14 18 15 16L16.5 14Q18 12 20 13ZM9 18Q12 20 15 18",
    "refresh": "M20 9A8.5 8.5 0 0 0 5 6L3 9M3 4V9H8M4 15A8.5 8.5 0 0 0 19 18L21 15M21 20V15H16",
    "chat": "M3 6Q3 3 7 3H17Q21 3 21 7V13Q21 17 17 17H11L5 21V17Q3 16 3 13ZM8 9H16M8 12H13",
    "play": "M6 4Q6 2 8 3L20 11Q21.5 12 20 13L8 21Q6 22 6 20Z",
    "eye": "M2 12Q12 -3 22 12Q12 27 2 12ZM15.5 12A3.5 3.5 0 1 1 8.5 12A3.5 3.5 0 1 1 15.5 12",
    "power": "M12 2V12M6.5 5A9 9 0 1 0 17.5 5",
    "info": "M12 11V16M12 7.2V7.5M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12",
    "close": "M6 6L18 18M18 6L6 18",
    "plus": "M5 12H19M12 5V19",
    "folder": "M3 7V5Q3 4 5 4H10L12.7 7H19Q21 7 21 9V18Q21 20 19 20H5Q3 20 3 18ZM3 10H21",
    "history": "M4 10C5 3 14 1 19 7C24 13 19 21 12 21Q6 21 4 16M3.5 5.5L3.4 10.5L8.4 10.5M12 7V12L15.5 14.5",
    "up": "M12 20V4M5 11L12 4L19 11",
    "check": "M4 12L9 17L20 6",
    "next": "M9 5L16 12L9 19",
    "coat": "M8 4L3 7L1.5 12L6 14L7 12V20H17V12L18 14L22.5 12L21 7L16 4C16 8 8 8 8 4Z",
    "sliders": "M4 5H8M14 5H20M4 12H13M19 12H20M4 19H6M12 19H20M14 5A3 3 0 1 1 8 5A3 3 0 1 1 14 5M19 12A3 3 0 1 1 13 12A3 3 0 1 1 19 12M12 19A3 3 0 1 1 6 19A3 3 0 1 1 12 19",
    "spark": "M10 3Q10 11 2 12Q10 13 10 21Q11 13 19 12Q11 11 10 3ZM19 2V8M16 5H22",
}


@lru_cache(maxsize=40)
def icon(name, color="#665781"):
    art = f'<svg xmlns="http://www.w3.org/2000/svg" width="72" height="72" viewBox="0 0 24 24"><path d="{PATHS[name]}" stroke="{color}" stroke-width="1.85" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>'
    pm = QPixmap()
    if not pm.loadFromData(art.encode(), "SVG"):
        raise ValueError(name)
    return QIcon(pm)


def button(text, role="plain", ico=None):
    b = QPushButton(text)
    b.setObjectName(role)
    b.setAutoDefault(False)
    b.setCursor(Qt.CursorShape.PointingHandCursor)
    if ico:
        b.setIcon(icon(ico, "#ffffff" if role == "primary" else "#7052ab"))
        b.setIconSize(QSize(17, 17))
    return b


def tool(name, label, side=28):
    b = button("", "tool")
    b.setFixedSize(side, side)
    b.setToolTip(label)
    b.setAccessibleName(label)
    b.setIcon(icon(name))
    b.setIconSize(QSize(17, 17))
    return b


def rule():
    r = QFrame()
    r.setObjectName("rule")
    r.setFixedHeight(1)
    return r


def paper(widget, focus=False, radius=15):
    painter = QPainter(widget)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    r = QRectF(widget.rect()).adjusted(0.75, 0.75, -0.75, -0.75)
    painter.setBrush(QColor("#fffefe"))
    painter.setPen(QPen(QColor("#9974cd" if focus else "#d6cbe7"), 1.35 if focus else 1.0))
    painter.drawRoundedRect(r, radius, radius)
    painter.end()


def placeholder(editor):
    editor.ensurePolished()
    p = editor.palette()
    color = QColor("#695c79")
    for group in (QPalette.ColorGroup.Active, QPalette.ColorGroup.Inactive):
        p.setColor(group, QPalette.ColorRole.PlaceholderText, color)
    editor.setPalette(p)


class Toggle(QAbstractButton):
    """A whole clickable row with keyboard focus and a visible checked state."""

    def __init__(self, text):
        super().__init__()
        self.setCheckable(True)
        self.setText(text)
        self.setAccessibleName(text)
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setMinimumHeight(32)

    def sizeHint(self):
        return QSize(198, 34)

    def paintEvent(self, event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.setPen(QColor(INK))
        p.drawText(
            self.rect().adjusted(0, 0, -52, 0),
            Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignLeft,
            self.text(),
        )
        p.setPen(Qt.PenStyle.NoPen)
        x = self.width() - 39
        y = (self.height() - 20) / 2
        p.setBrush(
            QColor(
                ("#5b4195" if self.underMouse() else ACCENT)
                if self.isChecked()
                else ("#a096b4" if self.underMouse() else "#b2a9bf")
            )
        )
        p.drawRoundedRect(QRectF(x, y, 37, 20), 10, 10)
        p.setBrush(QColor("white"))
        p.drawEllipse(QRectF(x + (19.5 if self.isChecked() else 2.5), y + 2.5, 15, 15))
        if self.hasFocus() and self.focusPolicy() != Qt.FocusPolicy.NoFocus:
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(QColor("#9274c5"), 1))
            p.drawRoundedRect(QRectF(x - 2, y - 2, 41, 24), 12, 12)
        p.end()
