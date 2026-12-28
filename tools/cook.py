"""Convert the baked Blender meshes to Zeus vertex streams, build a padded atlas and shelf label."""

import io
import struct
from pathlib import Path

import numpy as np
import trimesh
from landmarks import scenery
from PIL import Image, ImageDraw, ImageFont
from typefaces import ATLAS_FONTS, DISPLAY, MONO
from roadpaint import plates, services, signs, surfaces

root = Path("art/sources")
atlas = Image.new("RGBA", (2048, 2048), "white")


land = Image.new("RGBA", atlas.size, "white")


def tile(i, im, page=atlas):
    im = im.convert("RGBA").resize((240, 240), Image.Resampling.LANCZOS)
    page.paste(
        Image.fromarray(np.pad(np.array(im), ((8, 8), (8, 8), (0, 0)), mode="edge")),
        (i % 8 * 256, i // 8 * 256),
    )


out = io.BytesIO()


def read(f):
    n = struct.unpack("<I", f.read(4))[0]
    return np.frombuffer(f.read(n * 20), dtype="<f4").reshape(-1, 3, 5).copy()


def source(i):
    path = next(root.glob(f"m{i:02}*.glb"), None)
    if not path:
        raise FileNotFoundError(i)
    return path


# Model order is also the public vehicle ID order used by saves and tapes.
out.write(struct.pack("<4sI", b"SCM2", 20 + len(scenery)))
for i in range(20 + len(scenery)):
    src = source(i)
    m = trimesh.load(src, force="scene").to_geometry()
    image = m.visual.material.baseColorTexture
    if image is None:
        raise ValueError(f"Missing base color in {src}")
    slot = i if i < 12 else i - 12
    if i >= 8:
        # Muted pigments without losing the separation of light and shade.
        rgb = np.array(image.convert("RGB"), dtype=np.float32)
        mtl = rgb * 0.77 + rgb.mean(axis=2, keepdims=True) * 0.21
        image = Image.fromarray(mtl.clip(0, 255).astype("uint8"))
    tile(slot, image, atlas if i < 12 else land)
    with open(Path("target") / (src.stem + ".mesh"), "rb") as data:
        batches = [read(data) for _ in range(3)]
    pts = batches[0].reshape(-1, 5)[:, :3]
    lo = pts.min(0)
    hi = pts.max(0)
    span = hi - lo
    cx, cy, cz = (hi + lo) * 0.5
    if i < 12:
        wide = span[0] > span[2]
        if wide:
            for b in batches:
                b[:, :, [0, 2]] = b[:, :, [2, 0]]
            lo, hi = lo[[2, 1, 0]], hi[[2, 1, 0]]
            cx, cz = cz, cx
            span = hi - lo
        flip = (
            1
            if pts[pts[:, 2] > hi[2] - 0.04, 1].max()
            < pts[pts[:, 2] < lo[2] + 0.04, 1].max()
            else -1
        )
        height = [
            1.23,
            1.28,
            1.36,
            1.28,
            1.26,
            1.27,
            1.16,
            1.16,
            1.5,
            1.75,
            1.48,
            2.28,
        ][i]
        length = [
            3.86,
            4.28,
            4.47,
            4.64,
            4.22,
            4.52,
            4.64,
            4.52,
            4.56,
            4.93,
            5.02,
            4.9,
        ][i]
        width = [1.76, 1.84, 1.86, 1.95, 1.88, 1.94, 2.02, 2.0, 1.9, 2.0, 2.0, 2.05][i]
        scale = np.array([width, height, length]) / span * np.array([flip, 1, flip])
        for b in batches:
            b[:, :, :3] = (b[:, :, :3] - [cx, lo[1], cz]) * scale - [0, 0.52, 0]
        # Locate tire bottoms, derive render pivots independently of collision hulls.
        p = pts[pts[:, 1] < -0.448]

        def axle(s, p=p, length=length):
            z = p[p[:, 2] * s > 0.58, 2]
            return float((z.min() + z.max()) / 2) if len(z) else s * length * 0.3

        front, rear = axle(1), axle(-1)
        print(
            i, src.name, "orientation", flip, "axles", round(front, 2), round(rear, 2)
        )
    else:
        width = front = rear = 0.0
        sizes = [17.0, 11.0, 13.0, 34.0, 6.0, 34.0, 20.0, 7.0] + [
            item[0] for item in scenery
        ]
        h = sizes[slot]
        factor = h / span[1] if h > 0 else -h / max(span[0], span[2])
        for b in batches:
            b[:, :, :3] = (b[:, :, :3] - [cx, lo[1], cz]) * factor
            if i >= 20 and span[2] > span[0]:
                b[:, :, [0, 2]] = b[:, :, [2, 0]]
                b[:, :, 2] *= -1
    # Store the material page and detail class with each model.
    kind = (
        0
        if i < 12
        else 1
        if i in (13, 14, 23, 33, 34, 40, 41, 44, 52)
        else 2
        if i in (15, 24, 32, 38, 39, 45, 61)
        else 3
    )
    out.write(struct.pack("<fffII", width, front, rear, int(i >= 12), kind))
    for level, b in enumerate(batches):
        if level == 0 and i < 8:
            ctr = b[:, :, :3].mean(1)
            # Replace baked wheels with articulated hubs and tire geometry.
            wheel = (
                np.minimum((ctr[:, 2] - front) ** 2, (ctr[:, 2] - rear) ** 2)
                + (ctr[:, 1] + 0.192) ** 2
                < 0.339**2
            ) & (abs(ctr[:, 0]) > width * 0.324)
            b = b[~wheel]
        xyz = b[:, :, :3]
        n = np.cross(xyz[:, 1] - xyz[:, 0], xyz[:, 2] - xyz[:, 0])
        n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-8)
        shade = np.clip(0.89 + n @ np.array([-0.09, 0.19, 0.035]), 0.62, 1.0)
        b[:, :, 3:5] = (
            b[:, :, 3:5].clip(0, 1) * 240 + [slot % 8 * 256 + 8, slot // 8 * 256 + 8]
        ) / 2048
        color = (shade * 255).astype(np.uint32) * 0x10101 + 0xFF000000
        rows = np.zeros((len(b), 3, 6), dtype="<f4")
        rows[:, :, :5] = b
        if i < 12:
            # Car-only vertex path. Encode local normals and a surface class
            # instead of baking a fixed light direction into the paint.
            vn = (127.5 * (1 + n)).clip(0, 255).astype("uint32")
            center = xyz.mean(1)
            glass = (
                (center[:, 1] > 0.24)
                & (abs(n[:, 1]) < 0.94)
                & (abs(center[:, 2]) < 1.48)
            )
            material = np.where(glass, 2, 1).astype("uint32")
            color = vn[:, 0] | vn[:, 1] << 8 | vn[:, 2] << 16 | material << 24
        rows.view("<u4")[:, :, 5] = color[:, None]
        out.write(struct.pack("<I", len(b) * 3))
        out.write(rows.tobytes())
Path("game/garage.bin").write_bytes(out.getbuffer())
Path("target/scenery.rgba").write_bytes(land.tobytes())
surfaces(tile)
# Opaque white patch for untextured geometry. Pre-rasterized alphabets for crisp menu typography.
atlas.paste((255, 255, 255, 0), (0, 1024, 2048, 2048))
draw = ImageDraw.Draw(atlas)
metrics = bytearray()
for row, (face, size) in enumerate(ATLAS_FONTS):
    font = ImageFont.truetype(face, size)
    for i in range(96):
        c = chr(32 + i)
        x = i % 32 * 64
        y = 1024 + row * 192 + i // 32 * 64
        left, top, right, bottom = font.getbbox(c, anchor="ls")
        if left < -2 or right > 62 or top < -46 or bottom > 18:
            raise ValueError(f"{face.name} glyph {c!r} exceeds its 64px cell")
        draw.text((x + 2, y + 46), c, font=font, anchor="ls", fill="white")
        metrics.append(round(font.getlength(c)))
Path("game/font.bin").write_bytes(metrics)


# Masthead
def logo(w):
    f = ImageFont.truetype(DISPLAY, 236)
    mask = Image.new("L", (1370, 300))
    d = ImageDraw.Draw(mask)
    d.text((25, 230), "SUPERCAR", font=f, anchor="ls", fill=255, stroke_width=3)
    mask = mask.transform(
        mask.size,
        Image.Transform.AFFINE,
        (1, 0.27, -73, 0, 1, 0),
        Image.Resampling.BICUBIC,
    )
    return mask.crop(mask.getbbox()).resize(
        (w, int(w * 0.167)), Image.Resampling.LANCZOS
    )


mask = logo(1410)
atlas.paste("white", (8, 1610, 8 + mask.width, 1610 + mask.height), mask)
signs(draw)
plates(draw)
services(draw)
Path("target/atlas.rgba").write_bytes(atlas.tobytes())
# Shelf cover uses the same ink, paper and masthead as the in-game Annual.
paper, ink, vermilion = "#eee8d9", "#111a20", "#d43e28"
cover = Image.new("RGBA", (768, 768), paper)
d = ImageDraw.Draw(cover)
d.rectangle((0, 0, 768, 13), fill=vermilion)
mask = logo(710)
cover.paste(ink, (29, 35, 739, 35 + mask.height), mask)
d.rectangle((30, 173, 738, 177), fill=ink)
d.text(
    (30, 187), "ROAD TEST ANNUAL", font=ImageFont.truetype(DISPLAY, 49), fill=ink
)
d.rectangle((584, 189, 739, 250), fill=vermilion)
d.text(
    (661, 217),
    "1995",
    font=ImageFont.truetype(DISPLAY, 52),
    anchor="mm",
    fill=paper,
)
d.rectangle((0, 270, 767, 767), fill=ink)
for y in range(270, 588):
    t = (y - 270) / 318
    d.line((0, y, 767, y), fill=(66 + int(100 * t), 80 + int(87 * t), 86 + int(70 * t)))
d.polygon([(0, 550), (767, 472), (767, 609), (0, 682)], fill="#383d3d")
d.polygon([(0, 578), (767, 498), (767, 514), (0, 594)], fill="#d1b571")
d.polygon([(0, 606), (767, 526), (767, 532), (0, 612)], fill="#cfb479")
d.polygon(
    [(65, 436), (250, 402), (675, 540), (641, 590), (340, 632), (102, 471)],
    fill="#242a2a",
)
hero = Image.open(root / "m06-2.png").convert("RGBA")
hero = hero.crop(hero.getbbox())
hero.thumbnail((730, 421))
cover.alpha_composite(hero, ((768 - hero.width) // 2, 452 - hero.height // 2))
d.rectangle((0, 654, 768, 660), fill=vermilion)
d.text(
    (32, 684), "AMERICAN WEST", font=ImageFont.truetype(DISPLAY, 44), fill=paper
)
d.text(
    (733, 713),
    "ZEUS 2   /   VOL. 01",
    anchor="rm",
    font=ImageFont.truetype(MONO, 26),
    fill="#f6bd45",
)
cover.save("target/cover.png")
Path("target/cover.rgba").write_bytes(cover.tobytes())
