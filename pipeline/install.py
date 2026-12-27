"""Assemble one local installation. No upstream source or media lives in this tree."""

import hashlib
import importlib
import os
from pathlib import Path
import shutil
import sys
from zipfile import ZipFile

HERE = Path(__file__).resolve().parents[1]
UPSTREAM = "bailong-desktop-pet-v0.5.1-source/"
BUILT = "BailongPet/"


def apply_edits(content, plan):
    """Use 1-based line coordinates against a byte-for-byte verified input."""
    title, *lines = plan.splitlines()
    if title.split()[-1] != hashlib.sha256(content).hexdigest():
        raise ValueError("Unsupported input: " + title.split()[1])
    code = content.decode("utf-8-sig").splitlines()
    result = []
    cursor = 0
    for line in lines:
        if not line.startswith("@@ "):
            result.append(line)
            continue
        number, remove = map(int, line[3:].split())
        start = number - 1
        if not cursor <= start <= start + remove <= len(code):
            raise ValueError("Invalid edit coordinates")
        result.extend(code[cursor:start])
        cursor = start + remove
    return "\n".join(result + code[cursor:]) + "\n"


def verified(path, entry):
    digest, size, url = entry.split()
    handle = path.open("rb")
    try:
        if (
            path.stat().st_size != int(size)
            or hashlib.file_digest(handle, "sha256").hexdigest() != digest
        ):
            raise ValueError("Expected " + url.rsplit("/", 1)[1])
        handle.seek(0)
        return handle
    except BaseException:
        handle.close()
        raise


def assemble(root, source, windows):
    src_lock, win_lock = (HERE / "installer/upstream.lock").read_text("ascii").splitlines()
    app = root / "app"
    app.mkdir(parents=True, exist_ok=True)
    with (
        verified(source, src_lock) as src,
        verified(windows, win_lock) as win,
        ZipFile(src) as sources,
        ZipFile(win) as release,
    ):
        for entry in sources.namelist():
            name = entry.removeprefix(UPSTREAM + "app/")
            if "/" in name or not name.endswith(".py") or name.startswith("test_") or name == "selftest.py":
                continue
            raw = sources.read(entry)
            plan = HERE / "integration" / Path(name).with_suffix(".edits")
            code = (
                apply_edits(raw, plan.read_text("utf-8")) if plan.is_file() else raw.decode("utf-8-sig")
            )
            # Keep the original installation's preferences, chat directory, startup
            # entry and local IPC name isolated from this separate application.
            if name in ("pet.py", "autostart.py", "platform_support.py"):
                code = code.replace("BailongPet", "BailongAtelier").replace(
                    "bailong-desktop-pet-v1", "bailong-atelier-v1"
                )
            if name == "platform_support.py":
                code = code.replace("BAILONG_DATA_DIR", "BAILONG_ATELIER_DATA_DIR")
            (app / name).write_text(code, encoding="utf-8", newline="\n")
        for entry in release.namelist():
            if not entry.startswith(BUILT) or entry.endswith("/"):
                continue
            name = entry[len(BUILT) :]
            if not (
                name.startswith(("outputs/", "licenses/"))
                or name
                in ("app/sounds/click.wav", "tools/ffmpeg.exe", "ASSETS.md", "README.md", "VERSION.txt")
            ):
                continue
            dest = root / name
            if not dest.resolve().is_relative_to(root.resolve()):
                raise ValueError("Archive path leaves installation directory")
            dest.parent.mkdir(exist_ok=True, parents=True)
            with release.open(entry) as r, dest.open("wb") as w:
                shutil.copyfileobj(r, w)
    for module in (HERE / "enhancements").glob("*.py"):
        shutil.copyfile(module, app / module.name)
    for module in app.glob("*.py"):
        compile(module.read_bytes(), module.name, "exec")


def install(root, source, windows):
    print("IMPORT", flush=True)
    assemble(root, source, windows)
    # This folder did not yet exist when the embedded interpreter initialized.
    importlib.invalidate_caches()
    with os.add_dll_directory(str(root / "runtime/PySide6")):
        from prepare import prepare

        prepare(root)
    print("CHECK", flush=True)
    from check_install import smoke

    smoke(root)
    print("READY", flush=True)


if __name__ == "__main__":
    install(*(Path(p).resolve() for p in sys.argv[1:]))
