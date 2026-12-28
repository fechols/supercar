"""Build or verify the plain-text credits carried by the standalone cartridge."""

import argparse
from collections import defaultdict
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "game/NOTICES.txt"
APACHE = ROOT / "licenses/Apache-2.0.txt"
# These releases put license files only at the upstream workspace root.
# All permit Apache 2.0. Recheck their notices before accepting a new release.
APACHE_FALLBACK = {
    ("rapier3d", "0.36.1"), ("parry3d", "0.31.1"), ("rstar", "0.13.1"),
    ("profiling", "1.0.18"), ("profiling-procmacros", "1.0.18"),
}


def collect():
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--filter-platform", "wasm32-wasip1-threads",
    ], cwd=ROOT))
    groups = defaultdict(list)

    def add(name, path):
        text = path.read_text(encoding="utf-8").strip()
        if not text:
            raise ValueError(f"Empty license for {name}")
        groups[text].append(name)

    description = [
        "SUPERCAR  /  1995 Road Test Annual",
        "Fredric Echols (fechols), 2026",
        "https://github.com/fechols/supercar",
        "",
        "Original code, tools and shaders are available under MIT.",
        "Original artwork, audio, guides and documentation are available under",
        "Creative Commons Attribution 4.0 International to the extent rights are held.",
        "Credit Fredric Echols, link the source and license, and identify changes.",
        "https://creativecommons.org/licenses/by/4.0/",
        "The models and reference art were generated with Ludo. The title music",
        "and synthetic spoken reviews were generated with Sound.",
        "",
        "Third-party components retain their own terms. The list below includes",
        "the Rust dependencies resolved for the game and its build tools.",
        "The independently distributed Zeus 2 player is a separate program.",
        "",
    ]
    add("Supercar code", ROOT / "LICENSE")
    add("Supercar assets and guides", ROOT / "LICENSE-CC-BY-4.0.txt")
    for font in ("Arimo", "Anton", "Inconsolata"):
        add(font, ROOT / f"art/fonts/{font}-OFL.txt")
    add("Rust standard library", ROOT / "licenses/Rust-MIT.txt")
    add("Rust standard library", APACHE)
    # Path ordering follows the host OS. The packed notices must match on both.
    wasi = (ROOT / "licenses").glob("wasi-libc*.txt")
    for path in sorted(wasi, key=lambda p: p.name.lower()):
        add(path.stem, path)

    for crate in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        name, version = crate["name"], crate["version"]
        if name == "supercar":
            continue
        label = f"{name} {version}"
        license_id = crate["license"]
        folder = Path(crate["manifest_path"]).parent
        if name in ("zeus", "zeus-sys"):
            paths = [ROOT.parent / "zeus2/LICENSE"]
        else:
            paths = sorted(
                (p for p in folder.iterdir() if p.is_file()
                 and re.match(r"^(licen[sc]e|copying|notice|unlicense)", p.name, re.I)),
                key=lambda p: p.name.lower(),
            )
            if not paths and (name, version) in APACHE_FALLBACK and "Apache-2.0" in license_id:
                paths = [APACHE]
                license_id = "Apache-2.0"
        if not paths or not license_id:
            raise ValueError(f"Review license texts for {label}")
        description.append(f"  {label}  ({license_id})")
        for path in paths:
            add(label, path)
    for text, names in groups.items():
        description.extend(["", "=" * 72, ", ".join(names), "", text])
    return "\n".join(description) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    expected = collect().encode("utf-8")
    if args.check:
        if OUTPUT.read_bytes() != expected:
            raise SystemExit("Stale notices. Run python tools/notices.py and repack.")
    else:
        OUTPUT.write_bytes(expected)
    print(f"Verified {OUTPUT.name} ({len(expected):,} bytes)")
