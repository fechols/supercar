"""Re-encode the two original masters or compare the compressed Opus payloads."""

import argparse
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def opus_hash(path):
    # Ogg streams may have different serial numbers and encoder metadata.
    return subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", path, "-map", "0:a:0", "-c:a", "copy",
        "-f", "hash", "-hash", "sha256", "-",
    ])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Compare without overwriting files")
    args = parser.parse_args()
    clips = [("music.wav", "title.ogg", "0", "48", "2", "128k")]
    clips.extend(
        ("review.wav", f"review{i}.ogg", f"{10*i}.1", "8.9", "1", "56k")
        for i in range(8)
    )
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as work:
        for master, name, start, length, channels, bitrate in clips:
            subprocess.run([
                "ffmpeg", "-nostdin", "-v", "error", "-ss", start,
                "-i", ROOT / "art/sound" / master, "-t", length,
                "-ac", channels, "-c:a", "libopus", "-b:a", bitrate,
                "-fflags", "+bitexact", Path(work) / name,
            ], check=True)
        for _, name, *_ in clips:
            src, dst = Path(work) / name, ROOT / "game" / name
            if args.check:
                if opus_hash(src) != opus_hash(dst):
                    raise SystemExit(f"{name} differs. Check the master and FFmpeg/libopus versions.")
                print(f"Matched {name}")
            else:
                src.replace(dst)
                print(f"Wrote {name}")


if __name__ == "__main__":
    main()
