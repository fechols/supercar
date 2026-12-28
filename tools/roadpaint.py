"""Procedural, repeatable 1995 surface tiles and typeset highway signs."""

from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from typefaces import BOLD, DISPLAY, MONO


def surfaces(tile):
    rng = np.random.default_rng(1995)
    road = [
        (85, 85, 84),
        (103, 102, 97),
        (96, 88, 81),
        (104, 94, 85),
        (79, 80, 78),
        (91, 90, 87),
        (74, 76, 87),
        (134, 129, 115),
        (82, 83, 85),
    ]
    terrain = [
        (120, 131, 84),
        (189, 137, 95),
        (92, 104, 69),
        (142, 119, 95),
        (151, 150, 140),
        (73, 74, 80),
        (166, 141, 105),
        (43, 100, 122),
    ]
    y, x = np.mgrid[0:256, 0:256]

    def wave(nx, ny):
        grid = rng.normal(size=(ny, nx))
        xf, yf = x * nx / 256, y * ny / 256
        a, b = xf.astype(int), yf.astype(int)
        dx, dy = xf - a, yf - b
        return sum(
            grid[(b + j) % ny, (a + i) % nx] * wx * wy
            for i, wx in enumerate((1 - dx, dx))
            for j, wy in enumerate((1 - dy, dy))
        )

    for k, base in enumerate(road + terrain, 12):
        p = rng.normal(size=x.shape)
        if k <= 20:
            tone = 7 * p + 5 * wave(16, 9) + 3 * wave(90, 2)
            for pos in [15, 45, 80, 111, 145, 176, 211, 241]:
                tone -= (7 if k != 19 else 1.5) * np.exp(-(((x - pos) / 6.0) ** 2))
            tone -= np.where((x < 4) | (x > 251), 14, 0)
            if k in (13, 19):
                tone[(x % 64 == 1) | (y == 1)] -= 27
        elif k == 28:
            tone = 5 * p + 8 * wave(6, 78) + 9 * wave(12, 194) + 4 * wave(4, 4)
            tone += 35 * (wave(6, 164) > 2.2)
        elif k == 25:
            tone = 8 * p + 3 * wave(64, 4)
            tone[(x % 128 < 2) | (y < 3)] -= 42
        else:
            tone = 10 * p + 12 * wave(30, 29) + 13 * wave(9, 7) + 7 * wave(3, 4)
            if k in (22, 24, 26):
                tone += 11 * wave(3, 28) + 6 * wave(9, 94)
        a = (np.array(base) + tone[:, :, None]).clip(0, 255).astype("uint8")
        im = Image.fromarray(a)
        d = ImageDraw.Draw(im)
        if k <= 20:
            for i in range(1 + k % 3):
                x0 = int(rng.integers(0, 255))
                y0 = int(rng.integers(34, 182))
                path = [
                    (x0 + int(dx), y0 + j * 4)
                    for j, dx in enumerate(np.cumsum(rng.integers(-3, 4, 15)))
                ]
                d.line(path, tuple(c - 19 for c in base))
            if k in (12, 14, 16, 18):
                d.line(
                    [(129, 0), (129, 73), (128, 165), (129, 256)],
                    tuple(c - 12 for c in base),
                )
        tile(k, im)


def plates(draw):
    font = ImageFont.truetype(MONO, 26)
    for i, letters in enumerate(
        ["KRS", "MTA", "GTR", "VEE", "SIX", "TUR", "VLR", "STR"]
    ):
        y = 772 + i * 31
        draw.rectangle((1280, y - 3, 1408, y + 28), fill="#eee6cc")
        draw.rectangle((1286, y, 1402, y + 3), fill="#a0231b")
        draw.text(
            (1344, y + 15),
            f"{letters} {951 + i}",
            font=font,
            anchor="mm",
            fill="#122135",
        )


def services(draw):
    for i, (text, ink, back) in enumerate(
        [
            ("MOTEL", "#ffc988", "#8e2a24"),
            ("BAIT & ICE", "#f6e5ca", "#12606a"),
            ("CAFE", "#9a3022", "#e7d5a8"),
            ("AIR CARGO", "#e5ded1", "#30485c"),
            ("PITS", "#f8f3db", "#a43826"),
            ("CONTROL", "#ffecca", "#31403e"),
            ("MINE RD", "#191c1d", "#dc9f3b"),
            ("FUEL 24", "#ffebb7", "#98452e"),
            ("LOG TRUCKS", "#1b1b20", "#d7a034"),
            ("SKI LIFT", "#f2f0d9", "#264f44"),
            ("LOOKOUT", "#f2edc1", "#663526"),
            ("NO ENTRY", "#ffe2b5", "#9a281c"),
        ]
    ):
        x, y = 1432 + 152 * (i % 4), 1624 + 72 * (i // 4)
        draw.rectangle((x, y, x + 150, y + 70), fill=back)
        draw.rectangle((x + 5, y + 5, x + 145, y + 64), outline=ink, width=2)
        size = 42
        while True:
            f = ImageFont.truetype(DISPLAY, size)
            if f.getlength(text) < 132:
                break
            size -= 1
        draw.text((x + 75, y + 33), text, font=f, anchor="mm", fill=ink)


def signs(draw):
    labels = Path("art/stretches.txt").read_text().splitlines()
    assert len(labels) == 21
    for i, text in enumerate(labels + ["VANTAGE OIL", "FALCON  GT", "MOTOR SPORT"]):
        x, y = (i % 8) * 256, 1856 + (i // 8) * 64
        back = [
            "#184b43",
            "#2c4659",
            "#735033",
            "#865031",
            "#25513a",
            "#294853",
            "#2d3958",
            "#9b3924",
        ][i // 3]
        draw.rectangle((x, y, x + 255, y + 63), fill=back)
        draw.rectangle((x + 8, y + 6, x + 247, y + 57), outline="#efe8d5", width=3)
        text = text.upper()
        size = 31
        while True:
            font = ImageFont.truetype(BOLD, size)
            if font.getlength(text) <= 220:
                break
            size -= 1
        draw.text((x + 128, y + 31), text, font=font, anchor="mm", fill="#fff8e1")
