"""Check a published or freshly rebuilt cartridge against the files in game/."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT.parent / "zeus2/tools"))
from checked_zstd import read_cart  # noqa: E402


def check_paths(wasm):
    # Panic messages retain source locations even without debug symbols.
    if re.search(rb"[A-Za-z]:[\\/](?!/)[\w. -]+[\\/]|/(?:Users|home|mnt|private/var)/[^/\0]+/", wasm):
        raise ValueError("Host path in the packed WebAssembly module")
    for path in (ROOT, ROOT.parent / "zeus2", Path.home()):
        if any(str(p).encode() in wasm for p in (path, path.as_posix())):
            raise ValueError("Local checkout or user path in the packed module")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--zeus", type=Path, default=ROOT.parent / "zeus2/target/release")
    parser.add_argument("--published", action="store_true",
                        help="Check documented hashes. Run before rebuilding on a different toolchain.")
    args = parser.parse_args()
    tool = args.zeus / ("zeus-cart.exe" if os.name == "nt" else "zeus-cart")
    cart = ROOT / "Supercar.zcart"
    subprocess.run([tool, "validate", cart], check=True)
    subprocess.run([sys.executable, ROOT / "tools/notices.py", "--check"], check=True)
    files = read_cart(cart)
    wasm = files["main.wasm"]
    check_paths(wasm)
    if files["NOTICES.txt"] != (ROOT / "game/NOTICES.txt").read_bytes():
        raise ValueError("Missing or outdated packed notices")
    if len(files["font.bin"]) != 3 * 96:
        raise ValueError("Invalid font metrics")
    if args.published:
        notes = (ROOT / "MEASUREMENTS.md").read_text(encoding="utf-8")
        for data in (cart.read_bytes(), wasm):
            if hashlib.sha256(data).hexdigest() not in notes:
                raise ValueError("Missing published checksum in MEASUREMENTS.md")
    # The packer expands KTX2 mipmaps. Repack in a temporary folder to compare
    # every file after normalization without changing the working tree.
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "game"
        shutil.copytree(ROOT / "game", source)
        if args.published:
            (source / "main.wasm").write_bytes(wasm)
        comparison = Path(tmp) / "check.zcart"
        subprocess.run([tool, "pack", source, "-o", comparison], check=True)
        other = read_cart(comparison)
        changed = [k for k in files.keys() | other.keys() if files.get(k) != other.get(k)]
        if changed:
            raise ValueError(f"Cartridge differs from source assets: {sorted(changed)}")
    print(f"Checked all {len(files)} packed files. No local Wasm paths found.")


if __name__ == "__main__":
    main()
