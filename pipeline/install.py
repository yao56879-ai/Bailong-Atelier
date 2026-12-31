"""Asset import for the Rust app. Do not import, install or launch the old pet."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from zipfile import ZipFile


def import_video(root, archive):
    expected, length, _ = (root / "atelier/installer/upstream.lock").read_text("ascii").split()
    names = json.loads((root / "atelier/pipeline/frames.json").read_text("ascii"))
    paths = ["tools/ffmpeg.exe", "ASSETS.md"]
    paths.extend(f"outputs/白龙桌宠素材/透明WebM/{clip}.webm" for clip in names)
    with archive.open("rb") as data:
        if os.fstat(data.fileno()).st_size != int(length) or hashlib.file_digest(data, "sha256").hexdigest() != expected:
            raise ValueError("Expected the original unmodified v0.5.1 Windows ZIP")
        data.seek(0)
        with ZipFile(data) as source:
            paths.extend(
                entry.removeprefix("BailongPet/") for entry in source.namelist()
                if entry.startswith("BailongPet/licenses/") and not entry.endswith("/")
            )
            for name in paths:
                path = root / name
                if not path.resolve().is_relative_to(root):
                    raise ValueError("Asset path outside destination")
                path.parent.mkdir(parents=True, exist_ok=True)
                with source.open("BailongPet/" + name) as src, path.open("wb") as dst:
                    shutil.copyfileobj(src, dst)


def install(root, archive):
    print("IMPORT", flush=True)
    import_video(root, archive)
    (root / "app").mkdir(exist_ok=True)
    from prepare import prepare

    prepare(root)
    print("CHECK", flush=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith("BAILONG_")}
    env["BAILONG_DATA_DIR"] = str(root / "atelier/check")
    subprocess.run(
        [root / "BailongPet.exe", "--self-test", "--offline"],
        cwd=root, env=env, check=True, timeout=180, creationflags=subprocess.CREATE_NO_WINDOW
    )
    check = json.loads((root / "atelier/check/rust-check.json").read_text("utf8"))
    if check.get("runtime") != "Rust" or check.get("rendered") != 245:
        raise ValueError("Rust wardrobe check did not complete")
    print("READY", flush=True)


if __name__ == "__main__":
    install(*(Path(p).resolve() for p in sys.argv[1:]))
