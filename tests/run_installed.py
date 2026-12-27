"""Exercise an assembled version with temporary settings and synthetic chats."""

from pathlib import Path
import os
import sys
import tempfile
import unittest


def main():
    root = Path(sys.argv[1]).resolve()
    if not (root / "app/head_pose.py").is_file():
        raise SystemExit("Pass the installed Bailong Atelier 1.0.1 directory.")
    sys.path.insert(0, str(root / "app"))
    os.environ["QT_QPA_PLATFORM"] = "offscreen"
    with tempfile.TemporaryDirectory() as tmp, os.add_dll_directory(str(root / "runtime/PySide6")):
        os.environ["BAILONG_ATELIER_DATA_DIR"] = tmp
        import pet
        from PySide6.QtCore import QSettings

        pet.QSettings = lambda *args: QSettings(str(Path(tmp) / "test.ini"), QSettings.Format.IniFormat)
        suite = unittest.defaultTestLoader.discover(str(Path(__file__).with_name("installed")))
        result = unittest.TextTestRunner(verbosity=2).run(suite)
        return int(not result.wasSuccessful())


if __name__ == "__main__":
    sys.exit(main())
