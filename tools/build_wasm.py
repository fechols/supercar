"""Build the same Wasm entry as zeus-cart build, with reproducible panic paths."""

import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
TARGET = "wasm32-wasip1-threads"
cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
# Cargo merges arrays from --config with the target flags in .cargo/config.toml.
# The last matching prefix wins. Put more specific source roots last.
paths = [
    (Path.home(), "/builder"),
    (cargo_home, "/cargo"),
    ((ROOT.parent / "zeus2").resolve(), "/zeus2"),
    (ROOT, "/supercar"),
]
flags = [f"--remap-path-prefix={path}={prefix}" for path, prefix in paths]
subprocess.run(
    [
        "cargo", "--config", f"target.{TARGET}.rustflags={json.dumps(flags)}",
        "build", "--locked", "--release", "--target-dir", "target",
    ],
    cwd=ROOT,
    check=True,
)
shutil.copyfile(ROOT / "target" / TARGET / "release/game.wasm", ROOT / "game/main.wasm")
