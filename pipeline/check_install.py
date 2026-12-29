"""Offline acceptance check, isolated from personal history, settings and Codex."""

from pathlib import Path
import os
import sys


def smoke(root):
    os.environ["QT_QPA_PLATFORM"] = "offscreen"
    os.environ["BAILONG_ATELIER_DATA_DIR"] = str(root / "atelier" / "diagnostic")
    from PySide6.QtWidgets import QApplication
    from PySide6.QtCore import QSettings
    from PySide6.QtGui import QFontDatabase
    import pet
    from chat_ui import ChatController
    from seasons import OUTFITS
    from reply_preview import reply_preview

    qt = QApplication.instance() or QApplication([])
    qt.setQuitOnLastWindowClosed(False)
    fonts = Path(os.environ["WINDIR"]) / "Fonts"
    for name in ("msyh.ttc", "segoeui.ttf"):
        QFontDatabase.addApplicationFont(str(fonts / name))
    pet.QSettings = lambda *args: QSettings(
        str(root / "atelier" / "diagnostic.ini"), QSettings.Format.IniFormat
    )
    widget = pet.Pet()
    widget.tick.stop()
    widget.show()
    qt.processEvents()
    try:
        assert not widget.desktop_sync.timer.isActive()
        clips = {clip.name: clip for clip in widget.pinned_frames.values()}
        assert len(clips) == 35, len(clips)
        from head_pose import motion

        for name, clip in clips.items():
            assert len(motion(name)) == len(clip)
        for name, i in (("move03left", 37), ("move03right", 92)):
            clip = clips[name]
            for style in OUTFITS:
                if style == "white":
                    continue
                image = widget.clips.frame(clip, i, style).toImage()
                widget.clips.cache.clear()
                assert widget.clips.frame(clip, i - 1, style).toImage() == image
        for name, indices in (
            ("move03left", (181, 182, 197, 209, 211, 212, 217)),
            ("move03right", (205, 212, 217, 218, 221, 222, 223)),
        ):
            for i in indices:
                for style in OUTFITS:
                    assert not widget.clips.frame(clips[name], i, style).isNull()
        for clip in clips.values():
            for outfit in OUTFITS:
                frame = widget.clips.frame(clip, len(clip) // 2, outfit)
                assert not frame.isNull(), (clip.name, outfit)
        widget.show_panel()
        for page in range(3):
            widget.panel.set_page(page)
            qt.processEvents()
        assert widget.panel.isVisible()
        assert len([a for a in widget.context_menu().actions() if not a.isSeparator()]) == 4
        widget.panel.close()
        widget.chat = ChatController(widget)
        widget.chat.toggle()
        qt.processEvents()
        assert widget.chat.composer.isVisible()
        assert not widget.chat.composer.details_button.isVisible()
        assert not widget.chat.window.recover_button.isVisible()
        message = "衣橱已准备好。♡\n\n" + "附加的详细说明。" * 35
        widget.task_result("白龙娘", message, lambda: None)
        qt.processEvents()
        assert (
            widget.bubble.result_view.toPlainText() == reply_preview(message) == "衣橱已准备好。♡"
        )
    finally:
        widget.close()
        qt.processEvents()
    assert not widget.isVisible()


if __name__ == "__main__":
    smoke(Path(sys.argv[1]).resolve())
