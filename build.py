"""Build the Windows x64 Rust app and the local asset importer."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parent
STAGE = ROOT / "build"
OUT = ROOT / "dist"
CSC = Path(os.environ.get("WINDIR", r"C:\Windows")) / "Microsoft.NET/Framework64/v4.0.30319/csc.exe"
SETUP = "BailongAtelier-Setup.exe"
PET = "BailongPet.exe"
PIPELINE = "bespoke edges foreground inference install prepare sleeves tailoring tracks video_frames".split()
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
    # Never package the working directory, the imported animations or user data.
    yield OUT / PET, PET
    for name in [
        "LICENSE", "NOTICE.md", "THIRD_PARTY_NOTICES.txt", "assets/Kenney-License.txt",
        "installer/upstream.lock", "installer/runtime.lock", "pipeline/frames.json",
        "models/fittings.json", "models/README.md",
        *("pipeline/" + x + ".py" for x in PIPELINE),
        *("models/" + x + ".onnx" for x in MODEL_NAMES),
    ]:
        yield ROOT / name, "atelier/" + name


def build_assets():
    STAGE.mkdir(exist_ok=True)
    OUT.mkdir(exist_ok=True)
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    target = ROOT / os.environ.get("CARGO_TARGET_DIR", "target")
    shutil.copyfile(target / "release" / PET, OUT / PET)
    icon = ROOT / "assets/bailong.ico"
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
    lines = [f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}" for p in (target, OUT / PET)]
    (OUT / "SHA256SUMS.txt").write_text("\n".join(lines) + "\n", encoding="ascii", newline="\n")
    print(*lines, sep="\n")


if __name__ == "__main__":
    main()
