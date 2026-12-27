"""Generate animation and clothing caches using only the owner's local files."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import time
import zipfile

import cv2
import numpy as np

from edges import cleanup, encode
from inference import networks, predict
from sleeves import adjusted
from tailoring import materials, smooth, styles
from tracks import attachments
from video_frames import rgba_frames


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write_layers(frames, target, name, detections):
    points, masks, shoes, sleeves = map(np.asarray, zip(*detections))
    tracks, waists = attachments(name, points)
    anchors = []
    with (
        zipfile.ZipFile(frames) as source,
        zipfile.ZipFile(target, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=2) as dest,
    ):
        for i, track in enumerate(tracks):
            bgra = cv2.imdecode(np.frombuffer(source.read(f"{i}.webp"), np.uint8), -1)
            box, mask, light, layers = materials(
                bgra, smooth(masks, i), smooth(shoes, i), track, waists[i], name, i
            )
            anchors.append([box, track])
            dest.writestr(str(i), mask.tobytes() + light.tobytes())
            for style, region in zip(styles, layers):
                if style == "labor":
                    region = adjusted(sleeves, i, mask, light, region, box, track)
                dest.writestr(f"{i}/{style}", region.tobytes())
        dest.writestr("anchors", json.dumps(anchors, separators=(",", ":")))


def cached(root, name, count):
    frames = root / "app/silk" / (name + ".zip")
    fields = root / "app/atelier" / (name + ".loom")
    receipt = fields.with_suffix(".ready")
    try:
        if receipt.read_text("ascii").split() == [str(count), sha(frames), sha(fields)]:
            return frames, fields, receipt
    except (OSError, UnicodeError):
        pass
    return None


def build(root, clip, nets, count, offset, total):
    name = clip.stem
    frames = root / "app/silk" / (name + ".zip")
    fields = root / "app/atelier" / (name + ".loom")
    receipt = fields.with_suffix(".ready")
    if cached(root, name, count):
        return
    # The frame and cloth format is unchanged since 1.0.0. Copy just these
    # locally generated files. Never run code from the previous installation.
    previous = root.parent / "1.0.0"
    if previous != root and all(
        (previous / marker).is_file() and (previous / marker).read_bytes() == b"1.0.0"
        for marker in ("atelier.version", "installed.version")
    ):
        old = cached(previous, name, count)
        if old:
            for src, dest in zip(old, (frames, fields, receipt)):
                shutil.copyfile(src, dest)
            if cached(root, name, count):
                return
    detections = []
    with zipfile.ZipFile(frames, "w") as archive:
        for i, raw in enumerate(rgba_frames(clip, 720)):
            rgba = np.frombuffer(raw, np.uint8).reshape(720, 720, 4)
            blob = encode(cleanup(rgba, name))
            archive.writestr(f"{i}.webp", blob)
            bgra = cv2.imdecode(np.frombuffer(blob, np.uint8), -1)
            detections.append(predict(nets, bgra))
            if i % 8 == 0:
                print("FRAME", offset + i, total, name, flush=True)
                flag = root / "atelier/pause.txt"
                if flag.is_file() and flag.stat().st_size:
                    raise SystemExit(75)
    if len(detections) != count:
        raise ValueError(f"Incomplete video {name} ({len(detections)}/{count})")
    write_layers(frames, fields, name, detections)
    receipt.write_text(f"{count} {sha(frames)} {sha(fields)}", encoding="ascii")


def prepare(root):
    pipeline = Path(__file__).resolve().parent
    cv2.setNumThreads(min(6, max(1, (os.cpu_count() or 2) // 2)))
    cv2.ocl.setUseOpenCL(False)
    nets = tuple(networks(pipeline.parent / "models"))
    folder = root / "outputs/白龙桌宠素材/透明WebM"
    counts = json.loads((pipeline / "frames.json").read_text("ascii"))
    for sub in ("silk", "atelier"):
        (root / "app" / sub).mkdir(exist_ok=True)
    offset = 0
    total = sum(counts.values())
    for name, count in counts.items():
        start = time.monotonic()
        build(root, folder / (name + ".webm"), nets, count, offset, total)
        offset += count
        print("CLIP", offset, total, name, round(time.monotonic() - start, 1), flush=True)


if __name__ == "__main__":
    prepare(Path(sys.argv[1]).resolve())
