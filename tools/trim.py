"""Typeset instrument faces, deck legends, grain and trim for the 3D interiors."""

from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from typefaces import BOLD, DISPLAY, MONO

page = Image.new("RGBA", (2048, 2048), "white")
rng = np.random.default_rng(1987)
redlines = [7300, 7200, 7000, 5800, 7400, 7000, 8300, 7800]
colors = [
    "#f7d098",
    "#79e7be",
    "#f6eac0",
    "#f1b46c",
    "#f5e9c3",
    "#ffad45",
    "#ffd696",
    "#79cbf7",
]
for i in range(8):
    text = colors[i]
    digital = i in (1, 5, 7)
    for slot in range(8):
        im = Image.new("RGB", (240, 240), "#101317")
        d = ImageDraw.Draw(im)

        def label(x, y, txt, size, ink=text, font=MONO, d=d):
            d.text(
                (x, y),
                txt,
                font=ImageFont.truetype(font, size),
                anchor="mm",
                fill=ink,
            )

        if slot == 0 and digital:
            d.rectangle(
                (0, 0, 239, 239),
                fill=["#0d1d1e", "#23130e", "#0a1825"][(1, 5, 7).index(i)],
            )
            d.line((10, 103, 230, 103), fill=text, width=2)
            for j in range(9):
                label(
                    16 + 26 * j,
                    26,
                    str(j),
                    19,
                    text if j * 1000 < redlines[i] else "#fe5d41",
                )
            label(63, 214, "M P H", 19)
            label(176, 214, "G E A R", 19)
            label(176, 87, "RPM x 1000", 16)
        elif slot < 4:
            panel = "#d4c6aa" if i == 3 else "#15191d" if i != 6 else "#151517"
            d.ellipse((3, 3, 237, 237), fill=panel, outline="#515255", width=4)
            fg = "#201e1b" if i == 3 else "#f7f0de"
            major = [8, 8, 8, 7, 8, 8, 9, 8][i] if slot == 0 else 10 if slot == 1 else 4

            def pos(k, r):
                q = pi * (0.76 + 1.48 * k)
                return 120 + r * cos(q), 120 + r * sin(q)

            for j in range(major * 5 + 1):
                t = j / (major * 5)
                ink = "#f84a2a" if slot == 0 and t * major * 1000 >= redlines[i] else fg
                d.line(
                    (*pos(t, 108), *pos(t, 92 if j % 5 == 0 else 101)),
                    fill=ink,
                    width=4 if j % 5 == 0 else 2,
                )
                if j % 5 == 0 and slot < 2:
                    label(
                        *pos(t, 75),
                        str(j // 5 * (1 if slot == 0 else 24)),
                        20 if slot == 0 else 16,
                        ink,
                        BOLD,
                    )
            if slot >= 2:
                d.line(
                    (120, 120, *pos(0.44 if slot == 2 else 0.69, 85)),
                    fill="#ff6632",
                    width=8,
                )
            label(
                120,
                165,
                ["x1000", "MPH", "OIL", "TEMP"][slot],
                16 if slot < 2 else 34,
                fg,
            )
            if slot == 1:
                d.rectangle((85, 183, 155, 205), fill="#090b0f")
                label(120, 195, f"0{12323 + i * 2365}", 16, "#ddd7ba")
        elif slot == 4 or slot == 6:
            y, x = np.mgrid[0:240, 0:240]
            v = (
                (231 + rng.normal(0, 8, (240, 240)))
                if slot == 4
                else (
                    215
                    + 10 * np.sin(y * 0.8 + np.cos(0.04 * x + y * 0.13))
                    + rng.normal(0, 4, (240, 240))
                )
            )
            if slot == 6 and i in (0, 3, 4):
                v += 14 * np.cos(y * 0.25 + np.sin(x * 0.04))
            im = Image.fromarray(v.clip(0, 255).astype("uint8")).convert("RGB")
        elif slot == 5:
            d.rectangle((1, 1, 238, 238), outline="#5b5e60", width=7)
            d.rectangle((34, 25, 205, 65), fill="#050506", outline="#333638", width=5)
            d.rectangle((56, 87, 185, 169), fill="#080b0e")
            label(120, 134, "FM  96.5", 25)
            for u in [12, 193]:
                d.ellipse(
                    (u, 75, u + 34, 171), fill="#555857", outline="#d2d2cc", width=3
                )
            for k in range(6):
                d.rectangle((19 + k * 34, 186, 47 + k * 34, 221), fill="#424341")
                label(32 + k * 34, 203, str(k + 1), 19, "#eeeeea")
        else:
            d.rectangle((0, 0, 239, 239), fill="#262729")
            d.polygon(
                [(42, 31), (198, 31), (185, 158), (120, 212), (55, 158)],
                outline=text,
                width=7,
                fill="#13151a",
            )
            label(
                120,
                111,
                ["KR", "M4", "SG", "44", "M6", "TT", "V", "X8"][i],
                68,
                text,
                DISPLAY,
            )
        page.paste(im, (slot * 256 + 8, i * 256 + 8))
Path("target/interiors.rgba").write_bytes(page.tobytes())
