"""Local-only weekly quota display; reads share the pet's existing quota worker."""

import json
import math
import time
from datetime import datetime

from PySide6.QtCore import Qt, QTimer, QEvent, Signal, QPoint, QRect, QRectF
from PySide6.QtGui import QRegion, QPainter, QFont, QFontMetricsF, QColor, QPen, QLinearGradient
from PySide6.QtWidgets import QApplication, QLabel, QProgressBar
from ui_parts import icon


def percent_text(value):
    if value is None:
        return "—"
    if 0 < value < 1:
        return "<1%"
    return f"{int(value)}%"


def short_reset(window, cached=False, now=None):
    if not window:
        return "暂未读到" if cached else "读取中…"
    reset = window.get("resetsAt")
    now = time.time() if now is None else now
    if cached:
        if reset and reset <= now:
            return "缓存 · 待确认"
        return "上次记录 · 缓存"
    if not reset:
        return "重置时间未知"
    if reset <= now:
        return "等待重置确认"
    total = math.ceil((reset - now) / 60)
    days, left = divmod(total, 1440)
    hours, minutes = divmod(left, 60)
    if days:
        s = f"{days}天" + (f"{hours}小时" if hours else "")
    elif hours:
        s = f"{hours}时" + (f"{minutes}分" if minutes else "")
    else:
        s = f"{minutes}分"
    return s + "后重置"


def reset_detail(window, now=None):
    if not window:
        return "暂无周额度记录"
    reset = window.get("resetsAt")
    if not reset:
        return "暂未提供重置时间"
    if reset <= (time.time() if now is None else now):
        return "已到重置时间，等待确认"
    return datetime.fromtimestamp(reset).strftime("%m 月 %d 日  %H:%M 重置")


def draw_gauge(p, rect, value, cached=False):
    p.setPen(Qt.PenStyle.NoPen)
    radius = rect.height() / 2
    p.setBrush(QColor("#ebe6f3"))
    p.drawRoundedRect(rect, radius, radius)
    if value is None or value <= 0:
        return
    portion = QRectF(rect)
    portion.setWidth(max(1.0, rect.width() * min(100, value) / 100))
    ramp = QLinearGradient(rect.topLeft(), rect.topRight())
    if cached:
        colors = ("#837a91", "#a99fbb")
    elif value <= 10:
        colors = ("#b34160", "#eb8a7b")
    else:
        colors = ("#7652b3", "#b898ea")
    for x, c in enumerate(colors):
        ramp.setColorAt(x, QColor(c))
    p.setBrush(ramp)
    p.drawRoundedRect(portion, min(radius, portion.width() / 2), radius)


class QuotaGauge(QProgressBar):
    def __init__(self, value):
        super().__init__()
        self.remaining = value
        self.setRange(0, 100)
        self.setValue(round(value) if value is not None else 0)
        self.setTextVisible(False)
        self.setAccessibleName("剩余额度")

    def paintEvent(self, event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        draw_gauge(p, QRectF(self.rect()), self.remaining)
        p.end()


def weekly_text(window, cached=False, now=None):
    if window is None:
        return "周额度：暂未读到" if cached else "周额度：读取中…"
    now = time.time() if now is None else now
    remaining = window["remaining"]
    text = "周额度：" + (f"{remaining:g}%" if remaining is not None else "暂未提供")
    reset = window.get("resetsAt")
    if reset:
        if reset <= now:
            text += " · 已到重置时间，待服务器确认"
        else:
            minutes = math.ceil((reset - now) / 60)
            days, minutes = divmod(minutes, 1440)
            hours, minutes = divmod(minutes, 60)
            countdown = (
                (f"{days}天" if days else "")
                + (f"{hours}小时" if hours or days else "")
                + f"{minutes}分"
            )
            text += (
                " · "
                + countdown
                + "后重置（"
                + datetime.fromtimestamp(reset).strftime("%m-%d %H:%M")
                + "）"
            )
    else:
        text += " · 重置时间暂未提供"
    if cached:
        text += " · 缓存"
    return text


class QuotaStrip(QLabel):
    refresh_requested = Signal()
    changed = Signal()

    def __init__(self, pet):
        flags = (
            Qt.WindowType.FramelessWindowHint
            | Qt.WindowType.WindowStaysOnTopHint
            | Qt.WindowType.Tool
            | Qt.WindowType.WindowTransparentForInput
            | Qt.WindowType.WindowDoesNotAcceptFocus
        )
        super().__init__(pet, flags)
        self.pet = pet
        self.window = None
        self.cached = False
        self.enabled = pet.settings.value("weeklyQuotaVisible", True, type=bool)
        self.setWindowTitle("白龙桌宠 · 常驻额度")
        self.setAttribute(Qt.WidgetAttribute.WA_ShowWithoutActivating)
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground)
        self.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.setTextFormat(Qt.TextFormat.PlainText)
        self.setFixedSize(232, 48)
        self.small = QFont("Microsoft YaHei UI")
        self.small.setPixelSize(12)
        self.strong = QFont("Segoe UI")
        self.strong.setPixelSize(16)
        self.strong.setWeight(QFont.Weight.DemiBold)
        saved = pet.settings.value("weeklyQuotaCache", "", type=str)
        if saved:
            try:
                window = json.loads(saved)
                if (
                    isinstance(window, dict)
                    and window.get("name") == "一周"
                    and (
                        window.get("remaining") is None or isinstance(window["remaining"], (int, float))
                    )
                    and (window.get("resetsAt") is None or isinstance(window["resetsAt"], (int, float)))
                ):
                    self.window = window
                    self.cached = True
            except (ValueError, TypeError):
                pass
        self.countdown = QTimer(self)
        self.countdown.setInterval(5000)
        self.countdown.timeout.connect(self.update_text)
        self.countdown.start()
        self.poll = QTimer(self)
        self.poll.setInterval(120000)
        self.poll.timeout.connect(self.refresh_requested.emit)
        self.poll.start()
        pet.installEventFilter(self)
        self.update_text()

    def set_enabled(self, enabled):
        self.enabled = bool(enabled)
        self.pet.settings.setValue("weeklyQuotaVisible", self.enabled)
        self.sync_position()

    def accept(self, windows):
        weekly = next((w for w in windows if w["name"] == "一周"), None)
        if weekly is None:
            self.failed()
            return
        self.window = dict(weekly)
        self.cached = False
        self.pet.settings.setValue("weeklyQuotaCache", json.dumps(self.window, ensure_ascii=False))
        self.update_text()

    def failed(self):
        self.cached = True
        self.update_text()

    def update_text(self):
        text = weekly_text(self.window, self.cached)
        if self.text() != text:
            self.setText(text)
            self.setAccessibleName(text)
        self.changed.emit()
        self.update()
        self.sync_position()

    def paintEvent(self, event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.setRenderHint(QPainter.RenderHint.TextAntialiasing)
        box = QRectF(self.rect()).adjusted(3.5, 2.5, -3.5, -4.5)
        p.setBrush(QColor(255, 254, 255, 251))
        p.setPen(QPen(QColor("#d2c4e6"), 1))
        p.drawRoundedRect(box, 14, 14)
        icon("spark", "#815dbb").paint(p, 14, 9, 15, 15)
        value = self.window.get("remaining") if self.window else None
        title = "本周剩余"
        left = Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter
        right = Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter
        p.setPen(QColor("#524467"))
        p.setFont(self.small)
        p.drawText(QRectF(33, 5, 52, 23), left, title)
        amount = percent_text(value)
        p.setFont(self.strong)
        p.setPen(QColor("#574078" if value is None or self.cached or value > 10 else "#aa3450"))
        p.drawText(QRectF(86, 4, 58, 24), left, amount)
        p.setFont(self.small)
        p.setPen(QColor("#69597d"))
        countdown = short_reset(self.window, self.cached)
        x = 91 + QFontMetricsF(self.strong).horizontalAdvance(amount)
        room = self.width() - 16 - x
        if QFontMetricsF(self.small).horizontalAdvance(countdown) > room:
            countdown = countdown.replace("小时", "时")
            if QFontMetricsF(self.small).horizontalAdvance(countdown) > room:
                small = QFont(self.small)
                small.setPixelSize(11)
                p.setFont(small)
        p.drawText(QRectF(x, 5, room, 23), right, countdown)
        draw_gauge(p, QRectF(16, 31, self.width() - 32, 4), value, self.cached)
        p.end()

    def sync_position(self):
        if not self.enabled or not self.pet.isVisible() or self.pet.desktop_hidden():
            self.hide()
            return
        pet = self.pet.frameGeometry()
        screen = QApplication.screenAt(pet.center()) or QApplication.primaryScreen()
        area = screen.availableGeometry()
        anchor = pet
        if self.pet.dock_edge:
            bounds = QRegion(self.pet.snapshot_frame().mask()).boundingRect()
            scale = self.pet.width() / self.pet.frame_size
            anchor = QRect(
                pet.x() + round(bounds.x() * scale),
                pet.y() + round(bounds.y() * scale),
                round(bounds.width() * scale),
                round(bounds.height() * scale),
            )
        x = anchor.center().x() - self.width() // 2
        y = anchor.bottom() + 1
        if y + self.height() > area.bottom() + 1:
            y = anchor.top() - self.height()
        chat = getattr(self.pet, "chat", None)
        if chat and chat.enabled:
            # The input sits directly below the pet. Keep the strip out of it.
            below = pet.bottom() + 10 + chat.composer.height()
            y = below if below + self.height() <= area.bottom() + 1 else pet.top() - self.height() - 2
        x = max(area.left(), min(x, area.right() - self.width() + 1))
        y = max(area.top(), min(y, area.bottom() - self.height() + 1))
        self.move(QPoint(x, y))
        self.show()

    def eventFilter(self, obj, event):
        if obj is self.pet:
            if event.type() == QEvent.Type.Hide:
                self.hide()
            elif event.type() in (QEvent.Type.Move, QEvent.Type.Resize, QEvent.Type.Show):
                self.sync_position()
        return False

    def shutdown(self):
        self.poll.stop()
        self.countdown.stop()
        self.close()
