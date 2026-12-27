"""Isolation between local conversations and the desktop activity feed."""

import os

os.environ["QT_QPA_PLATFORM"] = "offscreen"
import copy
import types
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from PySide6.QtWidgets import QApplication
from PySide6.QtTest import QTest
from PySide6.QtCore import Qt
from chat_ui import ChatController
from chat_backend import HistoryStore, CodexSession
from pet import Pet

app = QApplication.instance() or QApplication([])


def turn(prompt, status="completed"):
    return dict(
        prompt=prompt, status=status, output="", result="", events=[], created="now"
    )


class ChatIsolation(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pet = Pet()
        cls.pet.tick.stop()
        cls.pet.show()

    @classmethod
    def tearDownClass(cls):
        cls.pet.close()

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        root = Path(self.temp.name)
        data = HistoryStore(root)
        self.local = data.new(root / "local")
        self.local["threadId"] = "pet"
        self.remote = data.new(root / "external")
        self.remote.update(
            threadId="desktop",
            desktopSync=True,
            desktopTurnKey="desktop:1",
            turns=[turn("来自 Codex：同步任务")],
        )
        data.save()
        self.c = c = ChatController(self.pet, root)
        self.pet.chat = c
        self.pet.task_bubbles_disabled = False
        self.pet.desktop_sync.running.clear()
        self.pet.desktop_sync.known.clear()
        self.pet.bubble.hide()
        c.toggle()
        codex = patch("quota.find_codex", return_value="codex")
        codex.start()
        self.addCleanup(codex.stop)
        sound = patch.object(self.pet, "play_click_sound")
        sound.start()
        self.addCleanup(sound.stop)
        self.sent = []

        def run(session, prompt):
            self.sent.append((session.thread_id, session.cwd, prompt))
            if session.thread_id == "desktop":
                raise RuntimeError("thread already has an active turn")
            session.thread_id = session.thread_id or "new"
            return dict(
                threadId=session.thread_id, text="已收到。", transcript="已收到。"
            )

        send = patch.object(CodexSession, "run", run)
        send.start()
        self.addCleanup(send.stop)

    def tearDown(self):
        self.c.shutdown()
        self.pet.chat = None
        self.pet.desktop_sync.running.clear()
        self.pet.task_finished()
        self.pet.bubble.hide()
        self.pet.task_bubbles_disabled = False

    def complete(self):
        for _ in range(100):
            QTest.qWait(10)
            if not self.c.busy:
                break
        self.assertFalse(self.c.busy)

    def test_restart_with_external_last(self):
        c = self.c
        c.composer.editor.setPlainText("在吗")
        c.composer.send_button.click()
        self.complete()
        self.assertEqual(self.sent, [("pet", self.local["cwd"], "在吗")])
        self.assertEqual(c.store.conversations[1], self.remote)
        self.assertEqual(c.active["turns"][-1]["status"], "completed")
        self.assertEqual(self.pet.bubble.result_view.toPlainText(), "已收到。")

    def restart(self):
        self.c.shutdown()
        self.pet.chat = self.c = ChatController(self.pet, self.temp.name)
        self.c.toggle()
        return self.c

    def test_legacy_blank_after_sync_cannot_inherit_project(self):
        empty = self.c.store.new(self.remote["cwd"])
        c = self.restart()
        c.composer.editor.setPlainText("从头开始")
        c.composer.send_button.click()
        self.complete()
        self.assertEqual(self.sent, [(None, str(c.default_cwd), "从头开始")])
        self.assertEqual(c.store.conversations[2], empty)

    def test_explicit_folder_still_wins_after_restart(self):
        with patch(
            "chat_ui.QFileDialog.getExistingDirectory", return_value=self.remote["cwd"]
        ):
            self.c.choose_folder()
        c = self.restart()
        c.composer.editor.setPlainText("我选了文件夹")
        c.composer.send_button.click()
        self.complete()
        self.assertEqual(self.sent, [(None, self.remote["cwd"], "我选了文件夹")])

    def test_external_details_and_independent_drafts(self):
        c = self.c
        c.open_history(self.remote["id"])
        c.window.editor.setPlainText("单独聊聊")
        c.composer.editor.setPlainText("原来的对话")
        c.composer.send_button.click()
        self.complete()
        self.assertEqual(c.window.editor.toPlainText(), "单独聊聊")
        self.assertEqual(self.sent[0][:2], ("pet", self.local["cwd"]))
        self.assertIn("独立", c.window.editor.placeholderText())
        c.window.send_button.click()
        self.complete()
        self.assertEqual(self.sent[1], (None, str(c.default_cwd), "单独聊聊"))
        self.assertEqual(c.store.conversations[1], self.remote)
        self.assertFalse(Path(self.remote["cwd"]).exists())

    def test_sync_refresh_preserves_old_manual_turn(self):
        c = self.c
        chat = c.store.conversations[1]
        chat["turns"][0]["error"] = "old"
        chat["turns"].append(turn("留在原处的消息", "failed"))
        before = copy.deepcopy(chat["turns"][1])
        snapshot = dict(
            key="desktop:1",
            thread="desktop",
            title="同步任务",
            cwd=self.remote["cwd"],
            messages=[],
            alerts=[],
            final="同步完成",
            status="completed",
            error=None,
        )
        self.pet.desktop_sync.history(snapshot, {})
        self.assertEqual(chat["turns"][1], before)
        self.assertEqual(chat["turns"][0]["result"], "同步完成")
        self.assertNotIn("error", chat["turns"][0])

    def test_hidden_bubbles_have_visible_result_and_correct_details(self):
        c = self.c
        self.pet.task_bubbles_disabled = True
        c.composer.editor.setPlainText("测试")
        c.composer.activateWindow()
        c.composer.editor.setFocus()
        QTest.qWait(10)
        QTest.keyClick(
            c.composer.editor, Qt.Key.Key_Return, Qt.KeyboardModifier.ControlModifier
        )
        self.complete()
        self.assertEqual(len(self.sent), 1)
        self.assertTrue(c.composer.details_button.isVisible())
        self.assertFalse(self.pet.bubble.isVisible())
        c.open_history(self.remote["id"])
        c.composer.details_button.click()
        self.assertIn("已收到。", c.window.view.toPlainText())

    def test_failure_restores_prompt_without_auto_resend(self):
        c = self.c
        with patch.object(
            CodexSession,
            "run",
            side_effect=RuntimeError("thread already has an active turn"),
        ) as run:
            c.composer.editor.setPlainText("不要丢掉")
            c.composer.send_button.click()
            self.complete()
            self.assertEqual(run.call_count, 1)
        self.assertEqual(c.composer.editor.toPlainText(), "不要丢掉")
        self.assertEqual(c.active["turns"][0]["status"], "failed")
        self.assertIn("新对话", self.pet.bubble.result_view.toPlainText())
        self.assertTrue(c.composer.send_button.isEnabled())
        c.composer.new_button.click()
        self.assertEqual(c.composer.editor.toPlainText(), "不要丢掉")
        c.composer.send_button.click()
        self.complete()
        self.assertEqual(len(self.sent), 1)
        self.assertEqual(self.sent[0][0], None)
        self.assertEqual(c.active["turns"][0]["status"], "completed")

    def test_failed_send_does_not_overwrite_a_new_draft(self):
        c = self.c
        c.composer.editor.setPlainText("第一条")
        with patch.object(
            CodexSession, "run", side_effect=RuntimeError("disconnected")
        ):
            c.composer.send_button.click()
            c.composer.editor.setPlainText("下一条")
            self.complete()
        self.assertEqual(c.composer.editor.toPlainText(), "下一条")
        self.assertEqual(c.active["turns"][-1]["prompt"], "第一条")

    def test_external_activity_does_not_steal_pending_or_finished_reply(self):
        c = self.c
        sync = self.pet.desktop_sync
        row = dict(
            key="desktop:1",
            thread="desktop",
            title="同步任务",
            cwd=self.remote["cwd"],
            messages=[],
            alerts=[],
            final="",
            status="running",
            started=sync.clock(),
            error=None,
            step="",
        )
        with patch.object(sync.reader, "snapshots", return_value=[row]):
            sync.poll()
            self.assertTrue(sync.running)
            c.composer.editor.setPlainText("等回复")
            c.composer.send_button.click()
            self.complete()
            self.assertTrue(self.pet.task_active)
            self.pet.play(self.pet.work_slots[1], "working")
            self.pet.sync_dialogue_visibility()
            row.update(
                messages=["另一项任务"], status="completed", final="另一项任务已完成"
            )
            sync.poll()
            self.assertTrue(self.pet.bubble.isVisible())
            self.assertEqual(self.pet.bubble.result_view.toPlainText(), "已收到。")
            self.pet.dismiss_bubble()
            sync.poll()
            self.assertFalse(sync.running)
            self.assertFalse(self.pet.task_active)
            self.assertEqual(
                self.pet.bubble.result_view.toPlainText(), "另一项任务已完成"
            )

    def test_preflight_error_keeps_both_drafts_and_shows_status(self):
        c = self.c
        c.composer.editor.setPlainText("还没发送")
        c.window.editor.setPlainText("另一条")
        with patch("quota.find_codex", side_effect=FileNotFoundError("codex")):
            c.composer.send_button.click()
        self.assertIn("未发送", c.composer.status.full)
        self.assertEqual(c.composer.editor.toPlainText(), "还没发送")
        self.assertEqual(c.window.editor.toPlainText(), "另一条")
        self.assertFalse(self.sent)

    def test_manual_recovery_from_mixed_legacy_history(self):
        c = self.c
        chat = c.store.conversations[1]
        c.open_history(chat["id"])
        self.assertFalse(c.window.recover_button.isVisible())
        chat["turns"].append(turn("以前没能发出的消息", "failed"))
        c.render()
        self.assertTrue(c.window.recover_button.isVisible())
        c.window.recover_button.click()
        self.assertEqual(c.window.editor.toPlainText(), "以前没能发出的消息")
        self.assertFalse(c.window.recover_button.isVisible())
        self.assertEqual(self.sent, [])
        c.window.send_button.click()
        self.complete()
        self.assertEqual(self.sent, [(None, str(c.default_cwd), "以前没能发出的消息")])
        self.assertEqual(chat["turns"][-1]["status"], "failed")

    def test_no_local_thread_and_consecutive_turns(self):
        c = self.c
        c.active = None
        for i in range(4):
            c.composer.editor.setPlainText("连续发送" + str(i))
            c.composer.send_button.click()
            self.assertTrue(c.busy)
            self.complete()
        self.assertEqual([s[0] for s in self.sent], [None, "new", "new", "new"])
        self.assertEqual(len(c.active["turns"]), 4)
        self.assertEqual(c.active["cwd"], str(c.default_cwd))
        self.assertEqual(c.store.conversations[1], self.remote)


class ProtocolRecovery(unittest.TestCase):
    def session(self, events, before=()):
        s = CodexSession(".", thread_id="t")
        s.process = types.SimpleNamespace(poll=lambda: None)
        s.initialized = True

        def send(data):
            for event in before:
                s.messages.put(event)
            s.messages.put(
                {
                    "id": data["id"],
                    "result": {"turn": {"id": "new", "status": "inProgress"}},
                }
            )
            for event in events:
                s.messages.put(event)
            # Avoid waiting for the timeout when a regression skips the terminal event.
            s.messages.put(None)

        s.send = send
        s.close = lambda: None
        return s

    def message(self, method, **kwargs):
        return dict(method=method, params=dict(threadId="t", turnId="new", **kwargs))

    def finish(self, items=()):
        return self.message(
            "turn/completed", turn=dict(id="new", status="completed", items=items)
        )

    def test_final_item_only(self):
        reply = dict(
            id="final",
            type="agentMessage",
            text="只出现在完成事件的回复",
            phase="final_answer",
        )
        s = self.session([self.finish([reply])])
        out = s.run("test")
        self.assertEqual(out["text"], reply["text"])
        self.assertEqual(out["text"], out["transcript"])

    def test_nonretryable_error_is_terminal_without_another_notification(self):
        s = self.session(
            [self.message("error", willRetry=False, error={"message": "test terminal"})]
        )
        with self.assertRaisesRegex(RuntimeError, "test terminal"):
            s.run("test")

    def test_stale_turn_before_rpc_and_after_it_cannot_steal_result(self):
        stale = dict(
            method="turn/completed",
            params={"threadId": "t", "turn": {"status": "failed", "id": "old"}},
        )
        old_delta = dict(
            method="item/agentMessage/delta",
            params=dict(threadId="t", turnId="old", itemId="x", delta="上次"),
        )
        first = self.message("item/agentMessage/delta", itemId="x", delta="这次")
        later = self.message("item/agentMessage/delta", itemId="x", delta="答复")
        empty = self.message(
            "item/completed",
            item=dict(type="agentMessage", phase="final_answer", id="x", text=""),
        )
        retry = self.message("error", willRetry=True, error={"message": "retrying"})
        s = self.session(
            [old_delta, stale, retry, later, empty, self.finish()], [stale, first]
        )
        self.assertEqual(s.run("test")["text"], "这次答复")

    def test_progress_only_is_not_a_successful_reply(self):
        status = dict(id="c", type="agentMessage", phase="commentary", text="等一等")
        s = self.session([self.finish([status])])
        with self.assertRaisesRegex(RuntimeError, "未返回文字"):
            s.run("test")

    def test_duplicate_final_does_not_duplicate_transcript(self):
        item = dict(id="final", type="agentMessage", text="完成", phase="final_answer")
        s = self.session(
            [self.message("item/completed", item=item), self.finish([item])]
        )
        self.assertEqual(s.run("test")["transcript"], "完成")
