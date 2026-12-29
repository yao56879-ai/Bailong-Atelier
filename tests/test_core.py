"""Standard-library checks. No original art, personal data or network required."""

from datetime import date
import hashlib
import json
from pathlib import Path
import sys
import unittest
from urllib.parse import urlsplit
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from enhancements.seasons import OUTFITS, holiday
from enhancements.reply_preview import reply_preview, LIMIT
from pipeline.install import apply_edits, verified
import build

ROOT = Path(__file__).resolve().parents[1]


class Integration(unittest.TestCase):
    def setUp(self):
        self.src = b"one\r\ntwo\r\nthree\r\n"
        self.header = "# example " + hashlib.sha256(self.src).hexdigest() + "\n"

    def test_offsets_use_original_lines(self):
        plan = self.header + "@@ 1 0\nbefore\n@@ 2 1\nnew\n@@ 3 0\nadded\n"
        self.assertEqual(apply_edits(self.src, plan), "before\none\nnew\nadded\nthree\n")

    def test_no_matching_against_wrong_input(self):
        with self.assertRaises(ValueError):
            apply_edits(b"unexpected", self.header + "@@ 1 0\nprint()\n")

    def test_overlapping_or_bad_ranges(self):
        for plan in ("@@ 2 2\n@@ 3 1\n", "@@ 1 8\n", "@@ 0 0\n", "@@ 1 -1\n"):
            with self.subTest(plan=plan), self.assertRaises(ValueError):
                apply_edits(self.src, self.header + plan)

    def test_reject_renamed_or_corrupt_zip(self):
        path = ROOT / "LICENSE"
        with self.assertRaises(ValueError):
            verified(path, f"{'0' * 64} {path.stat().st_size} https://example.org/source.zip")

    def test_pinned_inputs(self):
        for name, count, domains in (
            ("upstream", 2, {"github.com"}),
            ("runtime", 8, {"files.pythonhosted.org", "www.python.org"}),
        ):
            lock = (ROOT / f"installer/{name}.lock").read_text("ascii").splitlines()
            self.assertEqual(count, len(lock))
            for entry in lock:
                digest, size, url = entry.split()
                self.assertRegex(digest, r"^[0-9a-f]{64}$")
                self.assertGreater(int(size), 0)
                self.assertEqual(urlsplit(url).scheme, "https")
                self.assertIn(urlsplit(url).hostname, domains)

    def test_models_match_public_checksums(self):
        descriptions = (ROOT / "models/README.md").read_text("utf8")
        for path in (ROOT / "models").glob("*.onnx"):
            self.assertIn(hashlib.sha256(path.read_bytes()).hexdigest() + "  " + path.name, descriptions)

    def test_no_external_data_in_payload(self):
        allowed = dict((name, file) for file, name in build.content())
        for name, path in allowed.items():
            self.assertNotIn(Path(name).suffix, {".webm", ".webp", ".zip", ".loom", ".wav", ".jsonl"})
            if name != "BailongAtelier.exe":
                self.assertTrue(path.is_file(), name)
        package = build.STAGE / "extension.zip"
        if package.exists():
            with ZipFile(package) as z:
                self.assertEqual(len(z.namelist()), len(allowed))
                for name in z.namelist():
                    self.assertEqual(z.read(name), allowed[name].read_bytes())


class Behavior(unittest.TestCase):
    def test_dates(self):
        self.assertEqual(len(OUTFITS), 7)
        for iso, item in (
            ("2027-02-05", "spring"),
            ("2027-02-12", "spring"),
            ("2027-02-13", None),
            ("2027-05-01", "labor"),
            ("2027-09-15", "moon"),
            ("2028-10-03", "moon"),
            ("2028-10-04", "national"),
            ("2027-10-31", "halloween"),
            ("2027-12-24", "christmas"),
            ("2027-12-26", None),
        ):
            self.assertEqual(holiday(date.fromisoformat(iso)), item, iso)

    def test_summary(self):
        lead = "主人，衣橱已经准备好啦！♡"
        body = lead + "\n\n## 细节\n\n" + "操作步骤。" * 100
        self.assertEqual(reply_preview(body), lead)
        self.assertLessEqual(len(reply_preview("a" * 300)), LIMIT)
        self.assertEqual(reply_preview(""), "点「详情」查看完整内容。")
        self.assertIn("需要你确认", reply_preview(lead + "\n\n需要你确认安装目录。"))

    def test_build_counts(self):
        counts = json.loads((ROOT / "pipeline/frames.json").read_text("ascii"))
        self.assertEqual((len(counts), sum(counts.values())), (35, 4426))

    def test_fittings_match_clips_and_hold_references(self):
        counts = json.loads((ROOT / "pipeline/frames.json").read_text("ascii"))
        controls = json.loads((ROOT / "models/fittings.json").read_text("ascii"))
        self.assertEqual({name: len(poses) for name, poses in controls.items()}, counts)
        held = 0
        for name, rows in controls.items():
            for i, pose in enumerate(rows):
                if isinstance(pose, int):
                    self.assertTrue(0 <= pose < i, (name, i))
                    self.assertIsInstance(rows[pose], list)
                    held += 1
                else:
                    self.assertEqual(len(pose), 19, (name, i))
                    for opacity in (pose[6], pose[10], pose[13]):
                        self.assertTrue(0 <= opacity <= 1, (name, i))
                    if pose[-1]:
                        self.assertEqual(name, "move02")
                        self.assertTrue(all(len(point) == 2 for point in pose[-1]))
        self.assertEqual(held, 282)
        self.assertEqual(controls["move03right"][92], 91)


if __name__ == "__main__":
    unittest.main()
