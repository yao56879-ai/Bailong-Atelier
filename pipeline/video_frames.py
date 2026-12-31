"""Read fixed-size transparent frames from the verified Windows release decoder."""
import subprocess
from pathlib import Path


def rgba_frames(path, size):
    decoder = Path(__file__).resolve().parents[2] / "tools" / "ffmpeg.exe"
    # libvpx decodes the separate VP9 alpha channel in these WebM files.
    command = [
        str(decoder), "-nostdin", "-v", "error", "-threads", "2", "-c:v", "libvpx-vp9",
        "-i", str(path), "-an", "-vf", f"scale={size}:{size}:flags=lanczos",
        "-pix_fmt", "rgba", "-f", "rawvideo", "-"
    ]
    length = size * size * 4
    with subprocess.Popen(
        command, stdout=subprocess.PIPE, creationflags=subprocess.CREATE_NO_WINDOW
    ) as process:
        try:
            while data := process.stdout.read(length):
                if len(data) != length:
                    raise ValueError(f"Incomplete frame: {path.name}")
                yield data
            if process.wait():
                raise ValueError(f"Decoding failed: {path.name}")
        finally:
            if process.poll() is None:
                process.terminate()
