"""Optional full render and hold comparison. Run with the installed Python."""

from pathlib import Path
from zipfile import ZipFile
import json
import math
import os
import sys


def verify(installation):
    app = installation / "app"
    sys.path[:0] = [str(app), str(Path(__file__).resolve().parents[1])]
    os.environ["QT_QPA_PLATFORM"] = "offscreen"
    from PySide6.QtWidgets import QApplication
    from calibration.landmarks import head_pose as baseline
    from clip_store import Clip, ClipStore
    from head_pose import motion
    from seasons import OUTFITS

    qt = QApplication.instance() or QApplication([])
    counts = json.loads((installation / "atelier/pipeline/frames.json").read_text("ascii"))
    store = ClipStore(app / "silk", 256)
    rendered = held = comparisons = 0
    old_drift = new_drift = 0.0
    try:
        for name, count in counts.items():
            clip = Clip(store, store.path / (name + ".zip"))
            try:
                poses = motion(name)
                with ZipFile(app / "atelier" / (name + ".loom")) as archive:
                    anchors = json.loads(archive.read("anchors"))
                assert len(anchors) == len(poses) == len(clip) == count, name
                previous = {}
                for i, pose in enumerate(poses):
                    if pose.source != i:
                        assert i > 0 and poses[i - 1] == pose, (name, i)
                        a, b = (baseline(name, j, anchors) for j in (i - 1, i))
                        old_drift = max(old_drift, math.dist(a[:2], b[:2]))
                        new_drift = max(new_drift, math.dist(poses[i - 1][:2], pose[:2]))
                        held += 1
                        store.cache.clear()
                    for style in OUTFITS:
                        image = store.frame(clip, i, style).toImage()
                        assert image.width() == image.height() == 256, (name, i, style)
                        rendered += 1
                        if pose.source != i and style != "white":
                            assert image == previous[style], (name, i, style)
                            comparisons += 1
                        previous[style] = image
                print(name, count, "frames", flush=True)
            finally:
                clip.archive.close()
    finally:
        store.close()
        qt.quit()
    assert (len(counts), rendered, held, comparisons) == (35, 30982, 282, 1692)
    assert new_drift == 0
    print(f"{rendered} renderings, {held} holds, {comparisons} costume checks")
    print(f"Maximum crown movement during holds: {old_drift:.2f} -> {new_drift:.2f} logical px")


if __name__ == "__main__":
    with os.add_dll_directory(str(Path(sys.argv[1]).resolve() / "runtime/PySide6")):
        verify(Path(sys.argv[1]).resolve())
