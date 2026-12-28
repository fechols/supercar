"""Build eight full-scale driver stations in Blender. The eye is the origin.
Coordinates in the cartridge are metres, x right, y up, z forward."""

import io
import struct
from itertools import pairwise
from math import cos, pi, sin
from pathlib import Path

import bpy

bpy.ops.wm.read_factory_settings(use_empty=True)
out = io.BytesIO()
out.write(b"CAB1")
TAU = 2 * pi
parts = []


def surface(points, tint, tile=4):
    # Match each material swatch to its vehicle's row of the cabin atlas.
    uv = [(0, 0), (1, 0), (1, 1), (0, 1)]
    for j, p in enumerate(points):
        u, v = uv[j]
        parts.append(
            (
                *p,
                (tile * 256 + 8 + u * 240) / 2048,
                (car * 256 + 8 + v * 240) / 2048,
                tint,
            )
        )


def emit(name):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(
        [(x, z, y) for x, y, z, *_ in parts],
        [],
        [(i, i + 1, i + 2, i + 3) for i in range(0, len(parts), 4)],
    )
    obj = bpy.data.objects.new(name, mesh)
    collection.objects.link(obj)
    uv = mesh.uv_layers.new()
    col = mesh.color_attributes.new(name="Trim", type="BYTE_COLOR", domain="POINT")
    for j, (*_, u, v, c) in enumerate(parts):
        uv.data[j].uv = (u, 1 - v)
        col.data[j].color_srgb = tuple(((c >> s) & 255) / 255 for s in (16, 8, 0)) + (
            1.0,
        )
    mesh.update()
    mesh.calc_loop_triangles()
    out.write(struct.pack("<I", len(mesh.loop_triangles) * 3))
    for tri in mesh.loop_triangles:
        for idx in tri.loops:
            vi = mesh.loops[idx].vertex_index
            x, z, y = mesh.vertices[vi].co
            u, v = uv.data[idx].uv
            c = parts[vi][-1]
            out.write(
                struct.pack(
                    "<5f4B", x, y, z, u, 1 - v, c >> 16, (c >> 8) & 255, c & 255, 255
                )
            )
    parts.clear()
    return obj


def tint(c, fade):
    return sum(min(255, int((c >> s & 255) * fade)) << s for s in (16, 8, 0))


def panel(x, y, z, w, h, color, tile=4):
    surface(
        [
            (x - w / 2, y + h / 2, z),
            (x + w / 2, y + h / 2, z),
            (x + w / 2, y - h / 2, z),
            (x - w / 2, y - h / 2, z),
        ],
        color,
        tile,
    )


def box(x, y, z, w, h, d, c, tile=4):
    x0, x1 = x - w / 2, x + w / 2
    y0, y1 = y - h / 2, y + h / 2
    z0, z1 = z - d / 2, z + d / 2
    panel(x, y, z0, w, h, c, tile)
    surface([(x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0)], tint(c, 1.42))
    surface([(x0, y0, z1), (x1, y0, z1), (x1, y0, z0), (x0, y0, z0)], tint(c, 0.48))
    for u in [x0, x1]:
        surface([(u, y1, z0), (u, y1, z1), (u, y0, z1), (u, y0, z0)], tint(c, 0.69))


def bezel(x, y, z, r, d, c, sides=24):
    pt = lambda i, k, l: (
        x + r * k * cos(i * TAU / sides),
        y + r * k * sin(i * TAU / sides),
        z + l,
    )
    for i in range(sides):
        a = sin((i + 0.5) * TAU / sides)
        surface(
            [pt(i, 1, d), pt(i + 1, 1, d), pt(i + 1, 1, 0), pt(i, 1, 0)],
            tint(c, 0.42 + 0.27 * a),
        )
        surface(
            [
                pt(i, 1, 0),
                pt(i + 1, 1, 0),
                pt(i + 1, 0.90, 0.0005),
                pt(i, 0.90, 0.0005),
            ],
            tint(c, 0.84 + 0.39 * a),
        )
        surface(
            [
                pt(i, 0.90, 0.0005),
                pt(i + 1, 0.90, 0.0005),
                pt(i + 1, 0.89, d),
                pt(i, 0.89, d),
            ],
            tint(c, 0.25 - 0.17 * a),
        )


# Twin pods, rectangular LCD, rally binnacle, brushed alloy, center tach,
# sweeping LCD, deep Italian binnacle, motorsport bar graph.
presets = [
    (0x454747, 0xC7A36D, 0x312719, 3, 0.072, 0.068, 0.085),
    (0x414B58, 0x738A98, 0x181E27, 2, 0.063, 0.063, 0.079),
    (0x424340, 0xC1B398, 0x232522, 3, 0.075, 0.058, 0.083),
    (0x493732, 0xBDB3A0, 0x49322C, 3, 0.066, 0.066, 0.079),
    (0x554C40, 0x756A55, 0x302B24, 4, 0.080, 0.054, 0.081),
    (0x3B4143, 0x92826A, 0x191B1F, 4, 0.067, 0.068, 0.082),
    (0x37373B, 0xAC784B, 0x262529, 3, 0.071, 0.071, 0.087),
    (0x2E3438, 0x8E9595, 0x252729, 3, 0.072, 0.067, 0.082),
]
for car, (leather, trim, rim, spokes, tach, speed, pitch) in enumerate(presets):
    collection = bpy.data.collections.new(f"Driver {car + 1:02}")
    bpy.context.scene.collection.children.link(collection)
    digital = car in (1, 5, 7)
    dial_y = -0.209
    tach_x = 0 if car == 4 else -pitch
    speed_x = 0.143 if car == 4 else pitch
    out.write(struct.pack("<5f", tach_x, speed_x, tach, speed, dial_y))
    # Windshield sill, dash top, side returns, door skins, windshield pillars.
    brow = -0.16 + [0, -0.01, 0, 0.012, 0.002, -0.003, 0.01, 0.012][car]
    box(0.28, -0.437, 0.854, 2.08, 0.544, 0.195, leather)
    surface(
        [
            (-0.72, brow, 1.15),
            (1.34, brow, 1.15),
            (1.25, -0.164, 0.752),
            (-0.68, -0.164, 0.752),
        ],
        tint(leather, 1.55),
    )
    box(0.19, brow + 0.002, 1.14, 1.87, 0.012, 0.029, 0x16191C)
    box(0.26, -0.258, 0.738, 1.8, 0.039, 0.023, trim, 6)
    box(0.7, -0.31, 0.713, 0.36, 0.012, 0.04, 0x14171C)
    for side, extent in [(-1, 0.49), (1, 1.02)]:
        edge = side * extent
        box(edge, -0.299, 0.411, 0.098, 0.268, 0.755, leather)
        box(edge, -0.171, 0.411, 0.1, 0.018, 0.755, 0x1A1C20)

        # A-pillars have three facets and taper toward the roof.
        def post(i, back, edge=edge, side=side):
            return (
                edge + side * (i * 0.035 + back * 0.012),
                0.285 if back else -0.19,
                0.345 if back else 0.754,
            )

        for i, fac in enumerate([1.25, 0.78, 0.45]):
            surface(
                [post(i, 0), post(i + 1, 0), post(i + 1, 1), post(i, 1)],
                tint(leather, fac),
            )
    # Lower edge of the windshield, painted bonnet returns and wiper arms.
    paint = [
        0xC8971E,
        0x23548A,
        0xABAEA7,
        0x4F355A,
        0x888887,
        0x176355,
        0xA2221E,
        0xC46020,
    ][car]
    for side in (-1, 1):
        u = 0.235 + side * [0.61, 0.68, 0.62, 0.64, 0.58, 0.62, 0.65, 0.66][car]
        rise = [0.053, 0.024, 0.032, 0.052, 0.06, 0.038, 0.028, 0.039][car]
        for i in range(3):

            def hood(n, z, u=u, rise=rise, brow=brow):
                return (
                    u + (n - 1.5) * 0.12,
                    brow + rise * (0.45 if n in (0, 3) else 0.85) - 0.08 * (z - 1.235),
                    z,
                )

            surface(
                [hood(i, 1.21), hood(i + 1, 1.21), hood(i + 1, 1.63), hood(i, 1.63)],
                tint(paint, [0.7, 1.1, 0.8][i]),
            )
    for x in [0.18] if car in (6, 7) else [-0.255, 0.376]:
        end = x + (0.39 if car in (6, 7) else 0.26)
        y = brow + 0.013
        slope = 0.04 if car == 7 else 0.008
        surface(
            [
                (x - 0.01, y, 1.121),
                (end, y + slope, 1.12),
                (end, y + slope + 0.006, 1.12),
                (x, y + 0.005, 1.121),
            ],
            0x202125,
        )
        box(end, y + slope + 0.002, 1.125, 0.51, 0.007, 0.014, 0x111217)
        box(x, y - 0.012, 1.113, 0.033, 0.025, 0.034, 0x2B2B29)
    # Dashboard architecture, ventilation and switchgear.
    if car in (0, 4, 6):
        for x in [-0.315, 0.331, 0.448, 0.736]:
            bezel(x, -0.213, 0.685, 0.046, 0.034, 0xB5AD94 if car == 0 else trim, 16)
            panel(x, -0.213, 0.72, 0.082, 0.082, 0x0A0D0D)
            for j in range(-2, 3):
                box(
                    x,
                    -0.213 + j * 0.012,
                    0.698,
                    0.072 - 0.007 * abs(j),
                    0.005,
                    0.013,
                    0x5A6060,
                )
            box(x, -0.213, 0.689, 0.016, 0.018, 0.008, 0x97938D)
    elif car == 7:
        # Race conversion, exposed fasteners, toggles and a keyed kill switch.
        box(0.406, -0.264, 0.713, 0.339, 0.19, 0.034, 0x23282A, 6)
        for x in [0.253, 0.555]:
            for y in [-0.184, -0.337]:
                panel(x, y, 0.69, 0.011, 0.011, 0xBAB9B0)
        for k in range(5):
            x = 0.283 + k * 0.037
            box(x, -0.22, 0.686, 0.028, 0.054, 0.022, 0x111315)
            box(x, -0.207, 0.666, 0.007, 0.027, 0.023, 0xD0DAD4)
            box(x, -0.247, 0.667, 0.012, 0.007, 0.009, 0xF3A545 if k < 3 else 0xA3371D)
        bezel(0.5, -0.219, 0.655, 0.036, 0.031, 0xD53D23, 12)
        box(0.5, -0.219, 0.655, 0.013, 0.052, 0.025, 0xEDEDCF)
        for j in range(7):
            box(-0.325 + j * 0.013, -0.216, 0.714, 0.007, 0.042, 0.01, 0x0F1314)
    else:
        upright = car in (2, 5)
        for x in (
            [-0.323, 0.395, 0.781] if car in (1, 3) else [-0.323, 0.332, 0.464, 0.74]
        ):
            w = 0.265 if car in (1, 3) and 0 < x < 0.6 else 0.117
            box(x, -0.21, 0.735, w, 0.069, 0.04, 0x18191B)
            for i in range(7 if upright else 5):
                if upright:
                    box(
                        x - 0.044 + i * 0.015,
                        -0.21,
                        0.71,
                        0.006,
                        0.06,
                        0.012,
                        tint(leather, 1.49),
                    )
                else:
                    box(
                        x,
                        -0.188 - i * 0.011,
                        0.71,
                        w - 0.01,
                        0.004,
                        0.012,
                        tint(leather, 1.52),
                    )
            box(x + 0.017, -0.212, 0.70, 0.014, 0.025, 0.009, 0x88877C)
    if car == 3:
        box(0.11, -0.265, 0.728, 1.04, 0.063, 0.04, 0xBA8A59, 6)
        for i in range(3):
            bezel(0.35 + i * 0.051, -0.263, 0.677, 0.021, 0.018, trim, 12)
            panel(0.35 + i * 0.051, -0.263, 0.697, 0.036, 0.036, 0xF0E2CA, 2 + i % 2)
    if car in (2, 5, 6):
        # Auxiliary temperature and oil pods. Angle the pod top toward the driver.
        for n in range(3 if car == 2 else 2):
            x = 0.279 + n * 0.083
            y = -0.134 if car == 6 else -0.12
            box(x, y - 0.023, 0.848, 0.079, 0.06, 0.126, 0x1F2223)
            bezel(x, y, 0.752, 0.04, 0.088, 0x393C3D, 18)
            panel(x, y, 0.776, 0.071, 0.071, 0xFFFFFF, 2 + n % 2)
    if car == 1:
        box(0.35, -0.265, 0.702, 0.676, 0.018, 0.021, 0x1B2628)
        for i in range(24):
            panel(
                0.279 + i * 0.01,
                -0.264,
                0.688,
                0.007,
                0.004,
                0x83D7B9 if i < 16 else 0x31776F,
            )
    if car == 4:
        box(-0.094, -0.268, 0.697, 0.652, 0.033, 0.04, 0x4B3927, 6)
        box(0.437, -0.277, 0.699, 0.397, 0.018, 0.033, 0x44382A, 6)
    if car == 7:
        panel(0.393, -0.305, 0.69, 0.245, 0.061, 0xFFFFFF, 5)
    elif car in (2, 6):
        box(0.392, -0.309, 0.721, 0.296, 0.09, 0.06, 0x252628)
        for n in range(7):
            x = 0.283 + n * 0.036
            box(x, -0.296, 0.671, 0.027, 0.041, 0.039, 0xAD3827 if n == 1 else 0x141616)
            box(
                x,
                -0.285,
                0.649,
                0.013,
                0.003,
                0.004,
                0xEDA64E if n in (2, 5) else 0x9F9B8F,
            )
    else:
        box(0.392, -0.391, 0.737, 0.288, 0.257, 0.062, tint(leather, 0.78))
        panel(0.392, -0.322, 0.701, 0.251, 0.076, 0xFFFFFF, 5)
    for j in range(8):
        box(
            0.28 + j * 0.031,
            -0.371,
            0.69,
            0.025,
            0.021,
            0.018,
            0x952A21 if j == 2 else 0x242323,
        )
    for x in (0.31, 0.383, 0.46):
        bezel(x, -0.42, 0.674, 0.025, 0.023, trim, 14)
    # Recessed, stitched instrument hood.
    top = [-0.105, -0.105, -0.098, -0.115, -0.091, -0.107, -0.10, -0.086][car]
    wide = 0.225 if car in (3, 4, 6) else 0.204
    profile = [
        (-wide - 0.022, -0.302),
        (-wide, top - 0.044),
        (-wide + 0.036, top - 0.01),
        (-0.088, top),
        (0.077, top),
        (wide - 0.025, top - 0.014),
        (wide, top - 0.045),
        (wide + 0.036, -0.302),
    ]
    box(0, -0.233, 0.736, wide * 2, 0.195, 0.046, 0x101318)
    if car in (1, 3, 7):
        profile = [
            (-wide - 0.017, -0.3),
            (-wide, top - 0.018),
            (-wide + 0.023, top),
            (wide - 0.023, top),
            (wide, top - 0.018),
            (wide + 0.017, -0.3),
        ]
    elif car in (0, 4):
        profile = [
            (-wide - 0.023, -0.30),
            (-wide, top - 0.064),
            (-0.122, top - 0.018),
            (-0.045, top),
            (0.045, top),
            (0.129, top - 0.018),
            (wide, top - 0.061),
            (wide + 0.023, -0.30),
        ]
    for i, ((x, y), (u, v)) in enumerate(pairwise(profile)):
        surface(
            [
                (x, y, 0.642),
                (u, v, 0.642),
                (u, v - 0.036, 0.937),
                (x, y - 0.036, 0.937),
            ],
            tint(leather, [0.75, 1.1, 1.35, 1.5, 1.25, 1.05, 0.72][i]),
        )
        surface(
            [
                (x, y, 0.642),
                (u, v, 0.642),
                (u, v - 0.012, 0.641),
                (x, y - 0.012, 0.641),
            ],
            tint(leather, 0.88),
        )
        surface(
            [
                (x, y - 0.012, 0.641),
                (u, v - 0.012, 0.641),
                (u, v - 0.012, 0.78),
                (x, y - 0.012, 0.78),
            ],
            0x16181B,
        )
    panel(0, -0.211, 0.711, wide * 2, 0.163, 0x121519)
    if digital:
        box(0, -0.209, 0.704, 0.341, 0.135, 0.011, trim)
        panel(0, -0.209, 0.697, 0.331, 0.126, 0xFFFFFF, 0)
    else:
        for x, r, t in [(tach_x, tach, 0), (speed_x, speed, 1)]:
            bezel(x, dial_y, 0.678, r, 0.025, trim if car != 6 else 0x777473)
            panel(x, dial_y, 0.701, r * 1.82, r * 1.82, 0xFFFFFF, t)
        for x, y in (
            [(-0.143, -0.209)] if car == 4 else [(-0.181, -0.213), (0.181, -0.213)]
        ):
            bezel(x, y, 0.692, 0.026, 0.011, trim, 16)
            panel(x, y, 0.701, 0.046, 0.046, 0xFFFFFF, 2 if x < 0 else 3)
    for j in range(6):
        box(
            (j - 2.5) * 0.017,
            -0.304,
            0.671,
            0.013,
            0.006,
            0.01,
            [0x95362A, 0x85522E, 0x5B6737][j % 3],
        )
    for s in [-1, 1]:
        box(0.16 * s, -0.287, 0.543, 0.156, 0.015, 0.016, 0x1C1E21)
        box(0.215 * s, -0.287, 0.541, 0.064, 0.026, 0.028, 0x333538)
    emit("Dashboard")
    # Local origin at the steering shaft, tilted and spun by the cartridge.
    for j in range(40):

        def ring(i, r, z):
            return (r * cos(i * TAU / 40), r * sin(i * TAU / 40), z)

        for ra, za, rb, zb, fac in [
            (0.193, 0.012, 0.193, -0.008, 1.3),
            (0.193, -0.008, 0.184, -0.018, 1.9),
            (0.184, -0.018, 0.169, -0.009, 1.0),
            (0.169, -0.009, 0.169, 0.011, 0.6),
        ]:
            surface(
                [
                    ring(j, ra, za),
                    ring(j + 1, ra, za),
                    ring(j + 1, rb, zb),
                    ring(j, rb, zb),
                ],
                tint(rim, fac),
            )
    for j in range(spokes):
        a = (
            [0.11, pi - 0.11, 1.5 * pi]
            if spokes == 3
            else [0.13, pi - 0.13]
            if spokes == 2
            else [0.25, pi - 0.25, pi + 0.55, -0.55]
        )[j]

        def p(r, w, z, a=a):
            return r * cos(a) - w * sin(a), r * sin(a) + w * cos(a), z

        surface(
            [
                p(0.02, 0.033, -0.021),
                p(0.18, 0.022, 0),
                p(0.18, -0.022, 0),
                p(0.02, -0.033, -0.021),
            ],
            tint(rim, 1.25),
        )
        surface(
            [
                p(0.056, 0.009, -0.021),
                p(0.153, 0.007, -0.006),
                p(0.153, -0.007, -0.006),
                p(0.056, -0.009, -0.021),
            ],
            trim,
        )
    width = [0.111, 0.196, 0.104, 0.219, 0.129, 0.18, 0.125, 0.116][car]
    if car in (0, 2, 6, 7):
        bezel(0, 0, -0.041, 0.057, 0.025, trim, 18)
        panel(0, 0, -0.031, 0.1, 0.1, 0x282626)
        for i in range(6):
            a = i * pi / 3
            panel(0.043 * cos(a), 0.043 * sin(a), -0.043, 0.008, 0.008, 0xBBBBB4)
    else:
        box(0, 0, -0.012, width, 0.103, 0.043, rim)
    panel(0, 0.007, -0.044, 0.049, 0.049, 0xFFFFFF, 7)
    if car in (2, 7):
        box(0, 0.181, -0.01, 0.016, 0.027, 0.037, 0xF2A214 if car == 2 else 0xCE4120)
    obj = emit("Wheel")
    obj.location = (0, 0.487, -0.237)
    obj.rotation_euler.x = -0.28
Path("game/cabins.bin").write_bytes(out.getbuffer())
bpy.ops.wm.save_as_mainfile(filepath=str(Path("target/Cabins.blend").absolute()))
