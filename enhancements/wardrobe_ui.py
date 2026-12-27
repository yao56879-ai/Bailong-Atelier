"""Native modeless wardrobe and day-to-day controls for the installed pet."""

import time
from PySide6.QtCore import Qt, QRectF, QPointF, QSize, QTimer, QSignalBlocker
from PySide6.QtGui import QColor, QPainter, QPainterPath, QRadialGradient, QPen, QFont
from PySide6.QtWidgets import (
    QDialog,
    QWidget,
    QVBoxLayout,
    QHBoxLayout,
    QGridLayout,
    QLabel,
    QButtonGroup,
    QAbstractButton,
    QStackedWidget,
    QSlider,
    QApplication,
    QSizePolicy,
)
from seasons import OUTFITS, next_change
from ui_parts import STYLES, INK, ACCENT, Toggle, button, rule, icon
from quota_strip import reset_detail, QuotaGauge

PANEL = (
    STYLES
    + """
QDialog#wardrobe {background:#ffffff;}
QPushButton#section {color:#746985; background:transparent; font-size:15px; font-weight:600; border:0; border-radius:0;
                     border-bottom:2px solid #efebf4; padding:7px 4px 12px 4px;}
QPushButton#section:checked {color:#624199; border-bottom:2px solid #8060b8;}
QPushButton#section:hover,QPushButton#section:focus {background:#f8f6fc;}
QPushButton#category {font-size:13px;background:transparent;color:#655477;padding:6px 2px;}
QPushButton#category:hover {background:#f7f4fb;}
QPushButton#category:checked {background:#eee7f9;color:#59378e;font-weight:600;}
QPushButton#exit {padding:5px 8px;color:#8f3852;background:transparent;}
QPushButton#exit:hover {background:#fbe3eb;}
QPushButton#reveal {padding:5px 8px;color:#583c82;background:transparent;}
QPushButton#reveal:hover {background:#e9dff7;}
QPushButton#primary {font-size:14px; border-radius:10px;}
QSlider::groove:horizontal {background:#e9e4f1; height:5px; border-radius:2px;}
QSlider::sub-page:horizontal {background:#9373c8;border-radius:2px;}
QSlider::handle:horizontal {background:white; border:2px solid #7858ac; width:12px; margin:-6px 0; border-radius:8px;}
QSlider::handle:horizontal:hover,QSlider::handle:horizontal:focus {background:#eee7fb;border-color:#4c3383;}
"""
)
PIGMENT = {
    "white": "#ede9f9",
    "christmas": "#fbe8e9",
    "spring": "#fbe8df",
    "moon": "#e0f0fa",
    "halloween": "#ebe3fa",
    "labor": "#e7eff9",
    "national": "#fce9e1",
}


def sync_value(widget, value):
    with QSignalBlocker(widget):
        if isinstance(widget, QSlider):
            widget.setValue(value)
        else:
            widget.setChecked(bool(value))


class Stage(QWidget):
    def __init__(self, pet):
        super().__init__()
        self.pet = pet
        self.style_key = "white"

    def paintEvent(self, event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.fillRect(self.rect(), QColor(PIGMENT[self.style_key]).lighter(103))
        center = QPointF(self.width() * 0.5, self.height() * 0.44)
        halo = QRadialGradient(center, self.width() * 0.64)
        halo.setColorAt(0, QColor(255, 255, 255, 230))
        halo.setColorAt(0.67, QColor(255, 255, 255, 150))
        halo.setColorAt(1, QColor(255, 255, 255, 0))
        p.fillRect(self.rect(), halo)
        p.setPen(Qt.PenStyle.NoPen)
        for u, v, r in (
            (0.14, 0.24, 9),
            (0.21, 0.195, 3.5),
            (0.82, 0.285, 6),
            (0.86, 0.34, 3),
            (0.12, 0.61, 4),
            (0.88, 0.59, 8),
        ):
            p.save()
            p.translate(self.width() * u, self.height() * v)
            shape = QPainterPath()
            shape.moveTo(0, -r)
            shape.quadTo(0.12 * r, -0.14 * r, r, 0)
            shape.quadTo(0.12 * r, 0.14 * r, 0, r)
            shape.quadTo(-0.12 * r, 0.14 * r, -r, 0)
            shape.quadTo(-0.12 * r, -0.14 * r, 0, -r)
            c = QColor(
                "#aea2d0" if self.style_key in ("white", "moon", "labor", "halloween") else "#d99d78"
            )
            c.setAlpha(169)
            p.fillPath(shape, c)
            p.restore()
        p.end()


class Preview(QWidget):
    def __init__(self, pet):
        super().__init__()
        self.pet = pet
        self.style_key = "white"
        self.start = time.monotonic()
        self.action = None
        self.setMinimumHeight(112)
        self.setAccessibleName("当前装扮的动态预览")
        self.clock = QTimer(self)
        self.clock.setInterval(62)
        self.clock.timeout.connect(self.update)

    def showEvent(self, event):
        self.start = time.monotonic()
        self.clock.start()
        super().showEvent(event)

    def hideEvent(self, event):
        self.clock.stop()
        super().hideEvent(event)

    def show_action(self, item=None):
        self.action = item
        self.start = time.monotonic()
        self.update()

    def paintEvent(self, event):
        pet = self.pet
        item = self.action or pet.idles[0]
        clip = pet.load(item)
        duration = item.get("durationMs", 4000) / 1000
        index = int((time.monotonic() - self.start) * len(clip) / duration) % len(clip)
        size = min(self.width() - 4, self.height())
        pixels = max(1, min(512, round(size * self.devicePixelRatioF())))
        pix = pet.clips.frame(clip, index, self.style_key, pixels)
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        top = (self.height() - size) / 2
        p.save()
        p.translate(self.width() / 2, top + size * 0.924)
        p.scale(1, 0.105)
        shade = QRadialGradient(QPointF(0, 0), size * 0.315)
        shade.setColorAt(0, QColor(87, 61, 128, 55))
        shade.setColorAt(1, QColor(100, 73, 146, 0))
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(shade)
        p.drawEllipse(QPointF(0, 0), size * 0.34, size * 0.34)
        p.restore()
        p.drawPixmap(QRectF((self.width() - size) / 2, top, size, size), pix, QRectF(pix.rect()))
        p.end()


class GarmentRow(QAbstractButton):
    def __init__(self, code, art):
        super().__init__()
        self.code = code
        self.art = art
        self.worn = False
        self.thumb = None
        title, collection, period = OUTFITS[code]
        self.setCheckable(True)
        self.setAccessibleName(f"{title}，{collection}，{period}")
        self.setToolTip(f"试穿{collection}")
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setMinimumHeight(37)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)

    def sizeHint(self):
        return QSize(286, 52)

    def paintEvent(self, event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
        selected = self.isChecked()
        p.setBrush(QColor("#f1ecfb" if selected else ("#f9f7fc" if self.underMouse() else "#ffffff")))
        p.setPen(
            QPen(QColor("#ac93d3" if self.hasFocus() else "#d4c4ee"), 1)
            if selected or self.hasFocus()
            else Qt.PenStyle.NoPen
        )
        p.drawRoundedRect(QRectF(self.rect()).adjusted(0.6, 0.6, -0.6, -0.6), 10, 10)
        side = min(self.height() - 2, 51)
        top = (self.height() - side) / 2
        # Downsample at the display density first. Direct bilinear drawing of
        # a large frame drops thin hair and wing outlines between samples.
        pixels = round(side * self.devicePixelRatioF())
        if self.thumb is None or self.thumb.width() != pixels:
            self.thumb = self.art.scaled(
                pixels,
                pixels,
                Qt.AspectRatioMode.KeepAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            )
        p.drawPixmap(QRectF(6, top, side, side), self.thumb, QRectF(self.thumb.rect()))
        title, name, period = OUTFITS[self.code]
        font = p.font()
        font.setPixelSize(14)
        font.setWeight(QFont.Weight.DemiBold)
        p.setFont(font)
        p.setPen(QColor("#543285" if selected else INK))
        mid = Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter
        p.drawText(self.rect().adjusted(63, 0, 0, 0), mid, title)
        font.setPixelSize(12)
        font.setWeight(QFont.Weight.Normal)
        p.setFont(font)
        p.setPen(QColor("#67517f" if selected else "#716681"))
        p.drawText(self.rect().adjusted(136, 0, 0, 0), mid, period)
        if self.worn:
            p.setBrush(QColor(ACCENT))
            p.setPen(Qt.PenStyle.NoPen)
            p.drawEllipse(QPointF(self.width() - 22, self.height() / 2), 9, 9)
            p.setPen(QPen(QColor("white"), 1.8, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
            p.translate(self.width() - 22, self.height() / 2)
            p.drawLine(QPointF(-4, 0), QPointF(-1, 3))
            p.drawLine(QPointF(-1, 3), QPointF(4, -3))
        p.end()


SHORT = {
    "01": "招手",
    "idle": "自然待机",
    "idle2": "左右张望",
    "work03": "整理文件",
    "work04": "翻阅资料",
    "work05": "放大镜",
    "move01left": "向左走",
    "move01right": "向右走",
    "move02left": "向左跑",
    "move02": "向右跑",
    "move03left": "向左飞",
    "move03right": "向右飞",
}


def action_name(item):
    return SHORT.get(item.get("id")) or item.get("name", "自然待机").split(" · ")[-1]


class ActionButton(QAbstractButton):
    def __init__(self, pet, category, item):
        super().__init__()
        self.pet = pet
        self.category = category
        self.item = item
        self.thumb = None
        self.cached = None
        self.setText(action_name(item))
        self.setAccessibleName("播放" + self.text())
        self.setCheckable(True)
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setMinimumSize(65, 52)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)

    def sizeHint(self):
        return QSize(84, 64)

    def paintEvent(self, event):
        side = min(90, self.height() - 23, self.width() - 5)
        size = round(side * self.devicePixelRatioF())
        cache = (self.pet.clips.style, size)
        if self.cached != cache:
            clip = self.pet.load(self.item)
            art = clip[len(clip) // 2]
            self.thumb = art.scaled(
                size,
                size,
                Qt.AspectRatioMode.KeepAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            )
            self.cached = cache
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        selected = self.isChecked()
        if selected or self.underMouse() or self.hasFocus() or self.isDown():
            p.setBrush(QColor("#e4daf5" if self.isDown() else "#f0eafb" if selected else "#f9f6fc"))
            p.setPen(QPen(QColor("#a28bcf"), 1) if self.hasFocus() else Qt.PenStyle.NoPen)
            p.drawRoundedRect(QRectF(self.rect()).adjusted(0.6, 0.6, -0.6, -0.6), 10, 10)
        y = (self.height() - side - 19) * 0.5
        p.drawPixmap(
            QRectF((self.width() - side) * 0.5, y, side, side), self.thumb, QRectF(self.thumb.rect())
        )
        font = p.font()
        font.setPixelSize(13)
        font.setBold(selected)
        p.setFont(font)
        p.setPen(QColor("#57328a" if selected else INK))
        p.drawText(QRectF(0, y + side, self.width(), 18), Qt.AlignmentFlag.AlignCenter, self.text())
        p.end()


class WardrobePanel(QDialog):
    def __init__(self, pet):
        super().__init__(
            pet,
            Qt.WindowType.Tool
            | Qt.WindowType.WindowStaysOnTopHint
            | Qt.WindowType.WindowCloseButtonHint
            | Qt.WindowType.WindowTitleHint,
        )
        self.pet = pet
        self.selected = pet.clips.style
        self.setObjectName("wardrobe")
        self.setWindowTitle("白龙娘 · 控制面板")
        self.setStyleSheet(PANEL)
        main = QHBoxLayout(self)
        main.setContentsMargins(0, 0, 0, 0)
        main.setSpacing(0)
        self.stage = Stage(pet)
        left = QVBoxLayout(self.stage)
        left.setContentsMargins(15, 28, 15, 24)
        left.setSpacing(6)
        self.title = QLabel()
        self.title.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.title.setStyleSheet("font-size:24px;font-weight:600;color:#38294d;")
        self.subtitle = QLabel()
        self.subtitle.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.subtitle.setStyleSheet("font-size:13px;color:#655974;")
        self.preview = Preview(pet)
        self.apply = button("穿上这套", "primary")
        self.apply.setFixedSize(194, 41)
        self.apply.clicked.connect(lambda: pet.wear(self.selected))
        left.addWidget(self.title)
        left.addWidget(self.subtitle)
        left.addWidget(self.preview, 1)
        left.addWidget(self.apply, 0, Qt.AlignmentFlag.AlignHCenter)
        self.replay = button("再播一次", "primary", "play")
        self.replay.setFixedSize(174, 41)
        self.replay.clicked.connect(self.replay_action)
        left.addWidget(self.replay, 0, Qt.AlignmentFlag.AlignHCenter)
        self.utilities = self.utility_controls()
        left.addWidget(self.utilities)
        self.resume = button("显示桌宠", "reveal", "eye")
        self.resume.clicked.connect(self.toggle_visibility)
        left.addWidget(self.resume, 0, Qt.AlignmentFlag.AlignHCenter)
        main.addWidget(self.stage, 1)
        right = QWidget()
        right.setMinimumWidth(345)
        body = QVBoxLayout(right)
        body.setContentsMargins(23, 15, 23, 19)
        body.setSpacing(10)
        top = QHBoxLayout()
        top.setSpacing(0)
        self.nav = QButtonGroup(self)
        self.pages = QStackedWidget()
        for i, (label, symbol) in enumerate([("衣橱", "coat"), ("动作", "play"), ("设置", "sliders")]):
            tab = button(label, "section", symbol)
            tab.setCheckable(True)
            self.nav.addButton(tab, i)
            top.addWidget(tab, 1)
            if i == 0:
                tab.setChecked(True)
        self.nav.idClicked.connect(self.set_page)
        body.addLayout(top)
        body.addWidget(self.pages, 1)
        main.addWidget(right, 1)
        self.rows = {}
        self.choices = QButtonGroup(self)
        clothes = QWidget()
        listing = QVBoxLayout(clothes)
        listing.setContentsMargins(0, 0, 0, 0)
        listing.setSpacing(3)
        clip = pet.load(pet.idles[0])
        for key in OUTFITS:
            pix = pet.clips.frame(clip, 0, key)
            row = GarmentRow(key, pix)
            self.choices.addButton(row)
            listing.addWidget(row, 1)
            self.rows[key] = row
        self.choices.buttonClicked.connect(lambda b: self.try_on(b.code))
        listing.addSpacing(6)
        listing.addWidget(rule())
        listing.addSpacing(3)
        self.auto = Toggle("节日自动换装")
        self.auto.toggled.connect(pet.set_auto_dress)
        listing.addWidget(self.auto)
        self.hint = QLabel()
        self.hint.setStyleSheet("color:#6c617c;font-size:12px;")
        self.hint.setWordWrap(True)
        self.hint.setMinimumHeight(20)
        listing.addWidget(self.hint)
        self.pages.addWidget(clothes)
        self.pages.addWidget(self.actions_page())
        self.pages.addWidget(self.settings_page())
        self.setMinimumSize(630, 450)
        self.pet.quota_strip.changed.connect(self.sync_quota)
        self.set_page(0)

    def actions_page(self):
        page = QWidget()
        layout = QVBoxLayout(page)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(8)
        tabs = QHBoxLayout()
        tabs.setSpacing(3)
        self.categories = QButtonGroup(self)
        self.actions_by_group = QStackedWidget()
        self.motion_buttons = QButtonGroup(self)
        for i, (category, items) in enumerate(self.pet.action_groups()):
            tab = button(category, "category")
            tab.setCheckable(True)
            tab.setChecked(i == 0)
            tab.setEnabled(bool(items))
            self.categories.addButton(tab, i)
            tabs.addWidget(tab, 1)
            group = QWidget()
            grid = QGridLayout(group)
            grid.setContentsMargins(0, 0, 0, 0)
            grid.setSpacing(3)
            cols = 3 if len(items) > 6 else 2
            for j, item in enumerate(items):
                tile = ActionButton(self.pet, category, item)
                self.motion_buttons.addButton(tile)
                grid.addWidget(tile, j // cols, j % cols)
            self.actions_by_group.addWidget(group)
        self.categories.idClicked.connect(self.change_group)
        self.motion_buttons.buttonClicked.connect(self.play_action)
        layout.addLayout(tabs)
        layout.addWidget(self.actions_by_group, 1)
        return page

    def change_group(self, i):
        if self.actions_by_group.currentIndex() == i:
            return
        self.actions_by_group.setCurrentIndex(i)
        tile = self.motion_buttons.checkedButton()
        if tile:
            self.motion_buttons.setExclusive(False)
            tile.setChecked(False)
            self.motion_buttons.setExclusive(True)
        self.preview.show_action()
        self.action_stage()

    def play_action(self, tile):
        self.preview.show_action(tile.item)
        self.pet.perform_action(tile.category, tile.item)
        self.action_stage()

    def replay_action(self):
        tile = self.motion_buttons.checkedButton()
        if tile:
            self.play_action(tile)

    def action_stage(self):
        tile = self.motion_buttons.checkedButton()
        self.title.setText(tile.text() if tile else "动作预览")
        self.subtitle.setText(
            (
                "点击右侧动作，桌宠也会跟着动"
                if not tile
                else "预览中，退出全屏后桌宠会显示"
                if self.pet.fullscreen_hidden
                else f"{tile.category}  ·  {OUTFITS[self.pet.clips.style][1]}"
            )
        )
        self.replay.setVisible(bool(tile))

    def utility_controls(self):
        group = QWidget()
        body = QVBoxLayout(group)
        body.setContentsMargins(7, 0, 7, 0)
        body.setSpacing(5)
        quota = QHBoxLayout()
        quota.setSpacing(6)
        quota.addWidget(QLabel("本周剩余"))
        self.amount = QLabel()
        self.amount.setStyleSheet("font-size:19px;font-weight:600;color:#5b3a91;")
        quota.addWidget(self.amount)
        quota.addStretch()
        self.refresh_button = button("刷新", "quiet", "refresh")
        self.refresh_button.clicked.connect(self.pet.refresh_quota)
        quota.addWidget(self.refresh_button)
        body.addLayout(quota)
        self.gauge = QuotaGauge(None)
        self.gauge.setFixedHeight(6)
        self.detail = QLabel()
        self.detail.setStyleSheet("color:#614e76;font-size:12px;")
        self.detail.setWordWrap(True)
        body.addWidget(self.gauge)
        body.addWidget(self.detail)
        body.addSpacing(8)
        body.addWidget(rule())
        body.addSpacing(2)
        tools = QHBoxLayout()
        tools.setSpacing(1)
        self.visibility_button = button("隐藏桌宠", "reveal", "eye")
        self.visibility_button.clicked.connect(self.toggle_visibility)
        tools.addWidget(self.visibility_button)
        self.about_button = button("关于", "reveal", "info")
        self.about_button.clicked.connect(self.pet.show_local_about)
        tools.addWidget(self.about_button)
        tools.addStretch()
        self.exit_button = button("退出桌宠", "exit")
        self.exit_button.setIcon(icon("power", "#97354c"))
        self.exit_button.clicked.connect(self.pet.close)
        tools.addWidget(self.exit_button)
        body.addLayout(tools)
        return group

    def sync_quota(self):
        strip = self.pet.quota_strip
        window = strip.window
        value = window.get("remaining") if window else None
        self.amount.setText("—" if value is None else f"{value:g}%")
        self.gauge.remaining = value
        self.gauge.setValue(round(value or 0))
        self.gauge.update()
        busy = self.pet.quota_inflight
        self.refresh_button.setEnabled(not busy)
        self.refresh_button.setText("刷新中" if busy else "刷新")
        if window:
            text = ("缓存  ·  " if strip.cached else "") + reset_detail(window)
        elif busy:
            text = "正在读取周额度…"
        else:
            text = "暂未读到周额度，点刷新重试。"
        self.detail.setText(text)

    def toggle_visibility(self):
        pet = self.pet
        if pet.manual_hidden or pet.dock_edge:
            pet.undock()
            pet.set_manual_hidden(False)
        else:
            pet.set_manual_hidden(True)
        self.sync()

    def settings_page(self):
        pet = self.pet
        settings = QWidget()
        layout = QVBoxLayout(settings)
        layout.setContentsMargins(0, 5, 0, 0)
        layout.setSpacing(5)
        self.sliders = []
        self.switches = []
        for title, maximum, value, change in [
            ("桌宠大小", 200, "size_percent", pet.set_size_percent),
            ("对话气泡大小", 150, "bubble_percent", pet.set_bubble_percent),
        ]:
            row = QHBoxLayout()
            label = QLabel(title)
            row.addWidget(label, 1)
            number = QLabel()
            number.setStyleSheet("color:#664596;font-weight:600;")
            row.addWidget(number)
            slider = QSlider(Qt.Orientation.Horizontal)
            slider.setFixedHeight(27)
            slider.setRange(50, maximum)
            slider.setAccessibleName(title)
            slider.setCursor(Qt.CursorShape.PointingHandCursor)
            slider.valueChanged.connect(change)
            slider.valueChanged.connect(lambda v, n=number: n.setText(f"{v}%"))
            if value == "bubble_percent":
                slider.sliderPressed.connect(self.preview_bubble)
                slider.sliderReleased.connect(pet.finish_bubble_preview)
            layout.addLayout(row)
            layout.addWidget(slider)
            layout.addSpacing(2)
            self.sliders.append((slider, number, value))
        reset = button("恢复默认大小", "quiet")
        reset.clicked.connect(self.reset_size)
        layout.addWidget(reset, 0, Qt.AlignmentFlag.AlignRight)
        layout.addSpacing(4)
        layout.addWidget(rule())
        layout.addSpacing(5)
        for label, getter, setter in (
            (
                "自由移动",
                lambda: not pet.auto_movement_disabled,
                lambda b: pet.set_auto_movement_disabled(not b),
            ),
            ("互动音效", lambda: not pet.sound_disabled, lambda b: pet.set_sound_disabled(not b)),
            (
                "任务气泡提醒",
                lambda: not pet.task_bubbles_disabled,
                lambda b: pet.set_task_bubbles_disabled(not b),
            ),
            ("同步本机 Codex 任务", lambda: pet.sync_opt_in, pet.opt_in_to_sync),
            ("在桌宠旁显示周额度", lambda: pet.quota_strip.enabled, pet.quota_strip.set_enabled),
            ("全屏时自动隐藏", lambda: pet.auto_hide_fullscreen, pet.set_auto_hide_fullscreen),
        ):
            switch = Toggle(label)
            switch.toggled.connect(setter)
            if setter == pet.opt_in_to_sync:
                switch.setToolTip("读取本机 Codex 桌面任务的进度与结果，写入本机历史对话。默认关闭。")
            layout.addWidget(switch, 1)
            self.switches.append((switch, getter))
        layout.addSpacing(6)
        layout.addWidget(rule())
        layout.addSpacing(7)
        actions = QHBoxLayout()
        self.chat_button = button("打开对话", "plain", "chat")
        self.chat_button.clicked.connect(self.toggle_chat)
        self.history = button("历史对话", "plain", "history")
        self.history.clicked.connect(pet.open_history)
        actions.addWidget(self.chat_button, 1)
        actions.addWidget(self.history, 1)
        layout.addLayout(actions)
        return settings

    def preview_bubble(self):
        pet = self.pet
        if not pet.bubble.isVisible() and not pet.desktop_hidden():
            pet.bubble_timer.stop()
            pet.bubble.size_preview()
            pet.position_bubble()

    def toggle_chat(self):
        if self.pet.manual_hidden:
            self.pet.set_manual_hidden(False)
        self.pet.toggle_chat()
        self.sync()
        if self.pet.chat and self.pet.chat.enabled:
            self.hide()

    def reset_size(self):
        for slider, _, _ in self.sliders:
            slider.setValue(100)

    def set_page(self, i):
        self.pages.setCurrentIndex(i)
        self.nav.button(i).setChecked(True)
        self.apply.setVisible(i == 0)
        self.utilities.setVisible(i == 2)
        self.replay.hide()
        tile = self.motion_buttons.checkedButton()
        self.preview.show_action(tile.item if i == 1 and tile else None)
        self.sync(True)

    def sync(self, select_current=False):
        pet = self.pet
        for name, row in self.rows.items():
            row.worn = name == pet.clips.style
            row.setAccessibleDescription("正在穿着" if row.worn else "选择后预览")
            row.update()
        sync_value(self.auto, pet.auto_dress)
        if not pet.auto_dress:
            hint = "开启后随节日换装，节后换回平时的衣服。"
        elif pet.dress_override == pet.outfit_date.isoformat():
            hint = "今天按手动选择穿着，明天恢复节日安排。"
        else:
            day, event = next_change(pet.outfit_date)
            verb = "换上" if event else "换回"
            hint = f"{day.month} 月 {day.day} 日{verb}「{OUTFITS[event or pet.daily_style][1]}」"
        self.hint.setText(hint)
        for s, n, field in self.sliders:
            value = getattr(pet, field)
            sync_value(s, value)
            n.setText(f"{value}%")
        for switch, getter in self.switches:
            sync_value(switch, getter())
        self.chat_button.setText("关闭对话" if pet.chat and pet.chat.enabled else "打开对话")
        self.visibility_button.setText(
            "显示桌宠" if pet.manual_hidden else "展开桌宠" if pet.dock_edge else "隐藏桌宠"
        )
        self.visibility_button.setEnabled(not pet.fullscreen_hidden or pet.manual_hidden)
        self.resume.setVisible(
            self.pages.currentIndex() == 0 and (pet.manual_hidden or bool(pet.dock_edge))
        )
        self.resume.setText("显示桌宠" if pet.manual_hidden else "展开桌宠")
        self.sync_quota()
        self.try_on(pet.clips.style if select_current else self.selected)

    def try_on(self, key):
        self.selected = key
        self.rows[key].setChecked(True)
        current = key == self.pet.clips.style
        title, name, period = OUTFITS[key]
        self.title.setText(name)
        self.subtitle.setText(title + ("  ·  正在穿着" if current else "  ·  试穿中"))
        self.apply.setEnabled(not current)
        self.apply.setText("已穿上" if current else "穿上这套")
        self.apply.setIcon(icon("check", "#624685") if current else icon("coat", "#ffffff"))
        self.preview.style_key = key
        self.stage.style_key = key
        if self.pages.currentIndex() == 1:
            self.action_stage()
        if self.pages.currentIndex() == 2:
            self.title.setText("白龙娘")
            state = (
                "已隐藏"
                if self.pet.manual_hidden
                else "全屏时自动隐藏"
                if self.pet.fullscreen_hidden
                else "贴边休息中"
                if self.pet.dock_edge
                else "正在陪伴"
            )
            self.subtitle.setText(f"{name}  ·  {state}")
        self.stage.update()
        self.preview.update()

    def present(self):
        self.nav.button(0).setChecked(True)
        self.set_page(0)
        area = (
            QApplication.screenAt(self.pet.frameGeometry().center()) or QApplication.primaryScreen()
        ).availableGeometry()
        self.resize(min(726, area.width() - 30), min(534, area.height() - 55))
        self.setWindowIcon(self.pet.windowIcon())
        self.move(area.center() - self.rect().center())
        self.showNormal()
        self.raise_()
        self.activateWindow()

    def hideEvent(self, event):
        self.pet.finish_bubble_preview()
        self.pet.note_interaction(cancel_movement=False)
        super().hideEvent(event)
