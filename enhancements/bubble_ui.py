"""Speech, progress and quota bubbles with the same paper and type as the chat window."""

from quota_strip import QuotaGauge, reset_detail
from PySide6.QtCore import Qt, Signal, QRectF, QPointF, QSize
from PySide6.QtGui import QPainter, QPen, QColor, QPainterPath, QTextOption, QTextDocument
from PySide6.QtWidgets import (
    QWidget,
    QLabel,
    QVBoxLayout,
    QTextBrowser,
    QProgressBar,
    QSizePolicy,
    QHBoxLayout,
)
from ui_parts import STYLES, button, tool, icon, INK, ACCENT

FLAGS = (
    Qt.WindowType.FramelessWindowHint
    | Qt.WindowType.WindowStaysOnTopHint
    | Qt.WindowType.Tool
    | Qt.WindowType.WindowDoesNotAcceptFocus
)


class Bubble(QWidget):
    dismiss_requested = Signal()

    def __init__(self):
        super().__init__(parent=None, f=FLAGS)
        for option in (
            Qt.WidgetAttribute.WA_ShowWithoutActivating,
            Qt.WidgetAttribute.WA_TranslucentBackground,
        ):
            self.setAttribute(option, True)
        self.setWindowTitle("白龙娘 · 对话气泡")
        self.scale_percent = 100
        self.base_width = 256
        self.is_direct_reply = False
        self.is_task_bubble = self.is_task_progress = self.is_size_preview = self.is_quota_result = False
        self.layout = QVBoxLayout(self)
        self.close_button = tool("close", "关闭气泡", 24)
        self.close_button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.close_button.setParent(self)
        self.close_button.clicked.connect(self.hide)
        self.close_button.clicked.connect(self.dismiss_requested)
        self.direction = "bottom"
        self.pointer = QPointF(self.base_width / 2, 0)
        self.details = None
        self.set_scale_percent(100)

    def resizeEvent(self, event):
        super().resizeEvent(event)
        if hasattr(self, "close_button"):
            self.place_close()

    def place_close(self):
        self.close_button.move(self.width() - self.close_button.width() - 10, 10)
        self.close_button.raise_()

    def set_scale_percent(self, value):
        self.scale_percent = min(150, max(50, int(value)))
        s = self.scale_percent * 0.01
        self.setFixedWidth(round(s * self.base_width))
        margin = max(12, round(20 * s))
        vertical = max(12, round(18 * s))
        self.layout.setContentsMargins(margin, vertical, margin, vertical)
        self.layout.setSpacing(max(4, round(7 * s)))
        font = max(11, round(14 * s))
        small = max(10, round(12 * s))
        close = max(19, round(24 * s))
        self.setStyleSheet(
            STYLES
            + f"""
        QLabel,QTextBrowser {{color:{INK};font-size:{font}px;}}
        QLabel#title {{font-weight:600; color:#574078;}}
        QLabel#note {{font-size:{small}px;color:#6d627c;}}
        QLabel#remaining {{font-size:{font}px;font-weight:600;color:#69479f;}}
        QPushButton#quiet {{font-size:{small}px;font-weight:600;}}
        QProgressBar {{background:#efeaf6; border:0; border-radius:3px;}}
        QProgressBar::chunk {{background:#8869bc; border-radius:3px;}}
        """
        )
        self.close_button.setFixedSize(close, close)
        self.close_button.setIconSize(QSize(max(12, round(15 * s)), max(12, round(15 * s))))
        self.mark_size = max(11, round(16 * s))
        if self.layout.count():
            head = self.layout.itemAt(0).widget()
            if isinstance(head, QLabel):
                head.setContentsMargins(
                    self.mark_size + max(4, round(7 * s)), 0, max(16, close + 8 - margin), 0
                )
        for bar in self.findChildren(QProgressBar):
            bar.setFixedHeight(max(5, round(7 * s)))
        self.fit_content()

    def fit_content(self):
        # Newly added children of a visible window normally wait for the next
        # event loop. Include them now, before measuring and positioning it.
        margins = self.layout.contentsMargins()
        width = self.width() - margins.left() - margins.right()
        for i in range(self.layout.count()):
            w = self.layout.itemAt(i).widget()
            w.ensurePolished()
            if self.isVisible():
                w.show()
            if isinstance(w, QLabel):
                w.setMinimumHeight(0)
                w.setMaximumHeight(16777215)
                line = max(16, round(0.21 * self.scale_percent)) if i == 0 else 0
                w.setFixedHeight(max(line, w.heightForWidth(width) + 2))
            elif isinstance(w, QTextBrowser):
                cap = max(57, round(1.46 * self.scale_percent))
                w.document().setDocumentMargin(0)
                if w.document().characterCount() < 300:
                    doc = QTextDocument()
                    doc.setDefaultFont(w.font())
                    doc.setDocumentMargin(0)
                    doc.setDefaultTextOption(w.document().defaultTextOption())
                    doc.setPlainText(w.toPlainText())
                    doc.setTextWidth(width)
                    measured = round(doc.size().height()) + 4
                    cap = measured if self.is_task_bubble else min(cap, measured)
                w.setFixedHeight(cap)
        self.layout.invalidate()
        self.layout.activate()
        self.resize(self.width(), max(36, self.layout.sizeHint().height()))
        self.place_close()
        self.update()

    def point_to(self, target):
        # Attach to the correct side and keep the tail clear of both corners.
        rect = self.frameGeometry()
        if rect.right() < target.left():
            self.direction = "right"
        elif rect.left() > target.right():
            self.direction = "left"
        elif rect.top() > target.bottom():
            self.direction = "top"
        else:
            self.direction = "bottom"
        self.pointer = target.center() - rect.topLeft()
        self.update()

    def paintEvent(self, event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        r = QRectF(self.rect()).adjusted(6.5, 6.5, -6.5, -6.5)
        path = QPainterPath()
        radius = min(17, r.height() * 0.31)
        path.addRoundedRect(r, radius, radius)
        tail = QPainterPath()
        side = self.direction
        if side in ("top", "bottom"):
            sign = 1 if side == "bottom" else -1
            x = self.pointer.x() if hasattr(self.pointer, "x") else self.width() * 0.5
            x = max(28, min(self.width() - 28, x))
            y = r.bottom() if sign > 0 else r.top()
            tail.moveTo(x - 8, y - sign)
            tail.lineTo(x - 1, y + sign * 5)
            tail.quadTo(x, y + sign * 6, x + 1, y + sign * 5)
            tail.lineTo(x + 8, y - sign)
        else:
            sign = 1 if side == "right" else -1
            y = max(24, min(self.height() - 24, self.pointer.y()))
            x = r.right() if sign > 0 else r.left()
            tail.moveTo(x - sign, y - 8)
            tail.lineTo(x + sign * 5, y - 1)
            tail.quadTo(x + sign * 6, y, x + sign * 5, y + 1)
            tail.lineTo(x - sign, y + 8)
        tail.closeSubpath()
        p.setPen(QPen(QColor("#cfc2e2"), 1))
        p.setBrush(QColor("#fffefe"))
        p.drawPath(path.united(tail))
        if self.layout.count():
            label = self.layout.itemAt(0).widget()
            if isinstance(label, QLabel):
                y = label.y() + min(self.mark_size + 6, label.height()) // 2 - self.mark_size // 2
                icon("spark", ACCENT).paint(p, label.x(), y, self.mark_size, self.mark_size)
        p.end()

    def clear(self):
        while self.layout.count():
            child = self.layout.takeAt(0).widget()
            child.hide()
            child.setParent(None)
            child.deleteLater()
        self.details = None

    def label(self, text, role=""):
        label = QLabel(text)
        label.setObjectName(role)
        label.setTextFormat(Qt.TextFormat.PlainText)
        label.setWordWrap(True)
        label.setSizePolicy(QSizePolicy.Policy.Ignored, QSizePolicy.Policy.Preferred)
        label.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        self.layout.addWidget(label)
        return label

    def body(self, text):
        view = QTextBrowser()
        view.setReadOnly(True)
        view.setOpenExternalLinks(False)
        view.setOpenLinks(False)
        view.setWordWrapMode(QTextOption.WrapMode.WrapAtWordBoundaryOrAnywhere)
        view.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        if self.is_task_bubble:
            # A bounded preview uses the full measured width, including during resizing.
            view.setVerticalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        view.setPlainText(text)
        self.layout.addWidget(view)
        return view

    def begin(self, width, task=False, side=False, preview=False):
        self.is_direct_reply = False
        self.clear()
        self.is_size_preview = preview
        self.is_task_bubble = task
        self.is_task_progress = False
        self.is_quota_result = side
        self.base_width = width

    def present(self):
        self.set_scale_percent(self.scale_percent)
        self.show()
        self.fit_content()

    def message(self, text):
        if (
            len(text) > 72
            or len(text.splitlines()) > 3
            or any(len(w) > 22 and w.isascii() for w in text.split())
        ):
            self.begin(300)
            self.label("白龙娘", "title")
            self.body(text)
        else:
            self.begin(256)
            self.label(text)
        self.present()

    def task_result(self, title, text, details):
        self.begin(300, task=True, side=True)
        self.result_title = self.label(title, "title")
        self.result_view = self.body(text)
        self.details = details
        more = button("详情", "quiet", "next")
        more.setLayoutDirection(Qt.LayoutDirection.RightToLeft)
        more.setAccessibleName("查看完整对话")
        more.clicked.connect(lambda: self.details())
        self.layout.addWidget(more, 0, Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignAbsolute)
        self.present()

    def quota(self, windows):
        self.begin(268, side=True)
        self.label("可用额度", "title")
        for window in windows:
            value = window["remaining"]
            line = QWidget()
            row = QHBoxLayout(line)
            row.setContentsMargins(0, 3, 0, 0)
            row.setSpacing(3)
            label = QLabel("本周" if window["name"] == "一周" else window["name"])
            label.setTextFormat(Qt.TextFormat.PlainText)
            number = QLabel(f"剩余 {value:g}%" if value is not None else "暂未提供")
            number.setObjectName("remaining")
            row.addWidget(label)
            row.addStretch()
            row.addWidget(number)
            self.layout.addWidget(line)
            if value is not None:
                self.layout.addWidget(QuotaGauge(value))
            self.label(reset_detail(window), "note")
        self.present()

    def size_preview(self):
        self.begin(300, side=True, preview=True)
        self.label("对话气泡预览", "title")
        self.body("可以一边拖动滑块，一边看字号和换行效果。")
        self.present()
