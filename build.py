"""Build a single Windows setup executable using Python and the .NET Framework CSC."""

import hashlib
import os
from pathlib import Path
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parent
STAGE = ROOT / "build"
OUT = ROOT / "dist"
CSC = Path(os.environ.get("WINDIR", r"C:\Windows")) / "Microsoft.NET/Framework64/v4.0.30319/csc.exe"
SETUP = "BailongAtelier-Setup.exe"
EXTENSIONS = (
    "bubble_ui clip_store costumes head_pose loading_ui ornaments quota_strip "
    "reply_preview seasons ui_parts version wardrobe_ui"
).split()
PIPELINE = "bespoke edges foreground inference install prepare sleeves tailoring tracks check_install".split()
MODEL_NAMES = ["anchors", "lining", "sleeve"]


def compile_cs(target, sources, *flags, console=False):
    args = [
        str(CSC),
        "/nologo",
        "/codepage:65001",
        "/platform:x64",
        "/optimize+",
        "/debug-",
        "/target:" + ("exe" if console else "winexe"),
        f"/out:{target}",
        "/r:System.Drawing.dll",
        "/r:System.Windows.Forms.dll",
        "/r:System.IO.Compression.dll",
        "/r:System.IO.Compression.FileSystem.dll",
        *flags,
        *(str(ROOT / s) for s in sources),
    ]
    subprocess.run(args, cwd=ROOT, check=True)


def content():
    # Explicit allowlist so a working directory can never become a release by accident.
    for name in [
        "LICENSE",
        "NOTICE.md",
        "installer/upstream.lock",
        "installer/runtime.lock",
        "pipeline/frames.json",
        "models/fittings.json",
        *("enhancements/" + x + ".py" for x in EXTENSIONS),
        *("pipeline/" + x + ".py" for x in PIPELINE),
        *("models/" + x + ".onnx" for x in MODEL_NAMES),
        *("integration/" + x + ".edits" for x in ("chat_ui", "chat_backend", "desktop_task_sync", "pet")),
    ]:
        yield ROOT / name, "atelier/" + name
    yield STAGE / "BailongAtelier.exe", "BailongAtelier.exe"


def build_assets():
    STAGE.mkdir(exist_ok=True)
    OUT.mkdir(exist_ok=True)
    icon_tool, icon = STAGE / "make-icon.exe", STAGE / "atelier.ico"
    compile_cs(icon_tool, ["installer/Brand.cs"], "/define:ICON", console=True)
    subprocess.run([str(icon_tool), str(icon)], check=True)
    compile_cs(STAGE / "BailongAtelier.exe", ["installer/Launcher.cs"], f"/win32icon:{icon}")
    with zipfile.ZipFile(STAGE / "extension.zip", "w") as archive:
        for path, name in content():
            entry = zipfile.ZipInfo(name, date_time=(2026, 1, 1, 0, 0, 0))
            archive.writestr(
                entry, path.read_bytes(), compress_type=zipfile.ZIP_DEFLATED, compresslevel=6
            )
    return [
        f"/win32icon:{icon}",
        f"/resource:{STAGE / 'extension.zip'},extension.zip",
        f"/resource:{ROOT / 'installer/runtime.lock'},runtime.lock",
        f"/resource:{ROOT / 'installer/upstream.lock'},upstream.lock",
    ]


def main():
    flags = build_assets()
    target = OUT / SETUP
    compile_cs(
        target,
        ["installer/Brand.cs", "installer/Installer.cs", "installer/Setup.cs"],
        *flags,
        f"/win32manifest:{ROOT / 'installer/Setup.manifest'}",
    )
    digest = hashlib.sha256(target.read_bytes()).hexdigest()
    (OUT / "SHA256SUMS.txt").write_text(f"{digest}  {SETUP}\n", encoding="ascii", newline="\n")
    print(target.name, digest)


if __name__ == "__main__":
    main()
