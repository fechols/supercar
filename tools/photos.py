"""Photograph the rendered route with the desktop player and assemble the Annual page."""

import argparse
import json
import shutil
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image

parser = argparse.ArgumentParser()
parser.add_argument("--zeus", type=Path, default=Path("../zeus2/target/release"))
args = parser.parse_args()
# Camera, course, station in metres, car number. The last frame is the
# bonus cover shot. None of these settings are written to game/drive.cfg.
PLATES = [
    (4, 0, 1370, 6),
    (4, 1, 100, 1),
    (4, 2, 1824, 3),
    (4, 3, 532, 6),
    (4, 4, 2043, 2),
    (4, 5, 2638, 0),
    (4, 6, 2067, 7),
    (5, 0, 107, 6),
]


def take(index, cam, course, station, car):
    dest = Path("target/press")
    work = dest / "source"
    work.mkdir(exist_ok=True, parents=True)
    for f in Path("game").iterdir():
        if f.is_file() and f.name != "drive.cfg":
            shutil.copy2(f, work / f.name)
    (work / "drive.cfg").write_text(
        f"{course} 0 0 {cam} 0 1 0 1 {car} {station}\n", encoding="ascii"
    )
    cart = dest / "camera.zcart"
    report = dest / f"plate{index}.json"
    shot = report.with_suffix(".png")
    subprocess.run(
        [args.zeus / "zeus-cart.exe", "pack", work, "-o", cart],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    subprocess.run(
        [
            args.zeus / "zeus2.exe",
            cart,
            "--headless",
            "--fixed-step",
            "16.666667",
            "--frames",
            "6",
            "--dev-saves",
            "--data",
            dest / f"data{index}",
            "--screenshot",
            shot,
            "--report",
            report,
        ],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    result = json.loads(report.read_text())
    assert (
        result["presented"] == 6
        and not result["errors"]
        and not result["undeclared_pipelines"]
    ), result
    return shot


page = np.empty((2048, 2048, 4), dtype="uint8")
for i, setup in enumerate(PLATES):
    with Image.open(take(i, *setup)) as picture:
        assert picture.size == (1280, 720)
        # Two-up photographic layout with an eight texel bleed on all sides.
        frame = (
            picture.convert("RGBA")
            .crop((0, 39, 1280, 669))
            .resize((1008, 496), Image.Resampling.LANCZOS)
        )
        y, x = i // 2 * 512, i % 2 * 1024
        page[y : y + 512, x : x + 1024] = np.pad(
            np.asarray(frame), ((8, 8), (8, 8), (0, 0)), mode="edge"
        )
Path("target/annual.rgba").write_bytes(page.tobytes())
