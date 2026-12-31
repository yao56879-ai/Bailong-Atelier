"""Offline checks for installer provenance, packaged files and clothing alignment."""
import hashlib
import json
from pathlib import Path
import sys
import unittest
from urllib.parse import urlsplit
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import build


class Integration(unittest.TestCase):
    def test_pinned_inputs(self):
        for name, count, domains in (
            ("upstream", 1, {"github.com"}),
            ("runtime", 4, {"files.pythonhosted.org", "www.python.org"}),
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
            if name != build.PET:
                self.assertTrue(path.is_file(), name)
        package = build.STAGE / "extension.zip"
        if package.exists():
            with ZipFile(package) as z:
                self.assertEqual(len(z.namelist()), len(allowed))
                for name in z.namelist():
                    self.assertEqual(z.read(name), allowed[name].read_bytes())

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
