"""Compact startup progress using the pet's already decoded idle animation."""

import math
import time
from PySide6.QtCore import Qt, QRectF, QTimer, QEventLoop
from PySide6.QtGui import QColor, QPainter, QPen, QPainterPath, QLinearGradient
from PySide6.QtWidgets import (
    QWidget,
    QLabel,
    QVBoxLayout,
    QHBoxLayout,
    QProgressBar,
    QGraphicsOpacityEffect,
    QApplication,
)


class ShimmerBar(QProgressBar):
    phase = 0.0

    def paintEvent(self, event):
        super().paintEvent(event)
        if self.value() <= 0 or self.value() == self.maximum():
            return
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        width = self.width() * self.value() / self.maximum()
        clip = QPainterPath()
        clip.addRoundedRect(QRectF(0, 0, width, self.height()), 3, 3)
        painter.setClipPath(clip)
        center = (width + 80) * self.phase - 40
        glow = QLinearGradient(center - 40, 0, center + 40, 0)
        glow.setColorAt(0, QColor(255, 255, 255, 0))
        glow.setColorAt(0.5, QColor(255, 255, 255, 170))
        glow.setColorAt(1, QColor(255, 255, 255, 0))
        painter.fillRect(self.rect(), glow)


class LoadingWindow(QWidget):
    messages = (
        ("正在唤醒小龙娘", "唔，睡醒啦，先伸个懒腰"),
        ("正在整理小裙摆", "把小裙摆整理得漂漂亮亮"),
        ("正在舒展小翅膀", "小翅膀热身中，轻轻扇两下"),
        ("正在练习打招呼", "让我练习一下今天的招呼"),
        ("就快准备好啦", "尾巴收好啦，马上来陪你"),
        ("准备好了", "准备好啦，今天也请多关照！"),
    )

    def __init__(self, total, frames, duration_ms, screen):
        super().__init__(None, Qt.WindowType.Tool | Qt.WindowType.FramelessWindowHint)
        self.setWindowTitle("白龙娘 · 正在准备")
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground)
        self.setAttribute(Qt.WidgetAttribute.WA_ShowWithoutActivating)
        self.setFixedWidth(384)
        self.setStyleSheet(
            "QLabel {color:#342b46;background:transparent;"
            'font-family:"Microsoft YaHei","Segoe UI";font-size:13px;}'
        )
        layout = QVBoxLayout(self)
        layout.setContentsMargins(24, 20, 24, 22)
        layout.setSpacing(16)
        introduction = QHBoxLayout()
        introduction.setSpacing(16)
        self.avatar = QLabel()
        self.avatar.setFixedSize(88, 88)
        self.avatar.setAlignment(Qt.AlignmentFlag.AlignCenter)
        ratio = screen.devicePixelRatio()
        self.portraits = []
        self.avatar_duration = duration_ms / 1000
        for frame in frames:
            picture = frame.scaled(
                round(88 * ratio),
                round(88 * ratio),
                Qt.AspectRatioMode.KeepAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            )
            picture.setDevicePixelRatio(ratio)
            self.portraits.append(picture)
        self.avatar.setPixmap(self.portraits[0])
        introduction.addWidget(self.avatar)
        words = QVBoxLayout()
        words.setSpacing(6)
        words.addStretch()
        title = QLabel("马上来陪你")
        title.setStyleSheet("font-size:19px;font-weight:600;color:#342b46;")
        self.line = self.messages[0][1]
        self.subtitle = QLabel(self.line + "...")
        self.subtitle.setWordWrap(True)
        self.subtitle.setStyleSheet("color:#6e617f;font-size:12px;")
        words.addWidget(title)
        words.addWidget(self.subtitle)
        words.addStretch()
        introduction.addLayout(words, 1)
        layout.addLayout(introduction)
        progress = QVBoxLayout()
        progress.setSpacing(8)
        labels = QHBoxLayout()
        self.status = QLabel(self.messages[0][0])
        self.status.setStyleSheet("color:#5c4b73;font-size:12px;")
        self.breath = QGraphicsOpacityEffect(self.status)
        self.breath.setOpacity(1)
        self.status.setGraphicsEffect(self.breath)
        self.percent = QLabel("0%")
        self.percent.setAlignment(Qt.AlignmentFlag.AlignRight)
        self.percent.setStyleSheet("color:#69518d;font-size:13px;font-weight:600;")
        labels.addWidget(self.status)
        labels.addStretch()
        labels.addWidget(self.percent)
        progress.addLayout(labels)
        self.bar = ShimmerBar()
        self.bar.setRange(0, total)
        self.bar.setValue(0)
        self.bar.setTextVisible(False)
        self.bar.setFixedHeight(6)
        self.bar.setAccessibleName("启动加载进度")
        self.bar.setStyleSheet(
            "QProgressBar {background:#eae3f0;border:0;border-radius:3px;}"
            "QProgressBar::chunk {background:#8b6daf;border-radius:3px;}"
        )
        progress.addWidget(self.bar)
        layout.addLayout(progress)
        self.adjustSize()
        self.move(screen.availableGeometry().center() - self.rect().center())
        self.timer = QTimer(self)
        self.timer.setInterval(33)
        self.timer.timeout.connect(self.animate)

    def showEvent(self, event):
        super().showEvent(event)
        self.started = self.last_refresh = time.monotonic()
        self.timer.start()

    def hideEvent(self, event):
        self.timer.stop()
        super().hideEvent(event)

    def refresh(self):
        # Keep motion responsive while decoding frames on the GUI thread.
        now = time.monotonic()
        if now - self.last_refresh >= 0.033:
            self.last_refresh = now
            QApplication.processEvents(
                QEventLoop.ProcessEventsFlag.ExcludeUserInputEvents
                | QEventLoop.ProcessEventsFlag.ExcludeSocketNotifiers
            )

    def animate(self):
        elapsed = time.monotonic() - self.started
        index = int(elapsed / self.avatar_duration * len(self.portraits)) % len(self.portraits)
        self.avatar.setPixmap(self.portraits[index])
        self.bar.phase = (elapsed % 2.4) / 2.4
        self.bar.update()
        self.breath.setOpacity(0.91 + 0.09 * math.cos(elapsed * math.tau / 2.4))
        dots = "." * (1 + int(elapsed / 0.4) % 3)
        self.subtitle.setText(self.line + dots)

    def setValue(self, value):
        self.bar.setValue(value)
        percent = value * 100 // self.bar.maximum()
        self.percent.setText(f"{percent}%")
        status, self.line = self.messages[min(percent // 20, 5)]
        self.status.setText(status)
        self.subtitle.setText(self.line + "...")
        if value == self.bar.maximum():
            self.timer.stop()
            self.breath.setOpacity(1)
            self.subtitle.setText(self.line)

    def paintEvent(self, event):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setBrush(QColor("#fcfaff"))
        painter.setPen(QPen(QColor("#d8cde5"), 1))
        painter.drawRoundedRect(QRectF(self.rect()).adjusted(0.5, 0.5, -0.5, -0.5), 16, 16)
