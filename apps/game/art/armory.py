"""Made-to-measure steel harness and hand-and-a-half sword for the Warrior."""

import itertools
from math import cos, pi, sin, tau

import bpy
import numpy as np
from costumes import fillet
from PIL import Image, ImageDraw
from travelers import CLIENT, Sculpt, export, interpolate, tint

STEEL = (0.366, 0.424, 0.462)
EDGE = (0.768, 0.804, 0.836)
INK = (0.083, 0.114, 0.146)
GILT = (0.826, 0.612, 0.306)
GOLD = (1.0, 0.852, 0.528)
JADE = (0.055, 0.53, 0.429)
WINE = (0.419, 0.046, 0.048)
HIDE = (0.146, 0.073, 0.048)


def bead(s, p, r, c):
    s.oval(p, (r, r, r), c, 6, 4)


def border(s, fn, h, r, c):
    s.sweep([fn(h, tau * j / 40) for j in range(41)], [r, r], c, 36, 5, axis=(0, 1, 0))


def sun(s, y, z, r):
    for scale, d, c in [
        (1.0, 0, INK),
        (0.928, 0.055, GILT),
        (0.813, 0.094, INK),
        (0.49, 0.129, GOLD),
        (0.405, 0.18, JADE),
    ]:
        s.oval((0, y, z + r * d), (r * scale, r * scale, r * 0.186), c, 18, 5)
    for j in range(16):
        a = j * pi / 8
        s.sweep(
            [
                (u * r * sin(a), y + u * r * cos(a), z + 0.248 * r)
                for u in (0.396, 0.567, 1.19 if j % 4 == 0 else 0.823)
            ],
            [0.001, 0.076 * r, 0.0001],
            GOLD,
            6,
            5,
            0.38,
        )


def breastplate():
    s = Sculpt()
    profile = [
        (1.262, 0.248, 0.188),
        (1.414, 0.249, 0.197),
        (1.571, 0.294, 0.245),
        (1.717, 0.341, 0.263),
        (1.827, 0.356, 0.233),
        (1.939, 0.279, 0.157),
        (1.98, 0.152, 0.137),
    ]

    def cuirass(t, a):
        y, w, d = interpolate(profile, t)
        front = max(0.0, cos(a))
        fold = 0.013 * sin(18 * a + 1.23 * sin(6 * a) * t) ** 4 * sin(pi * t) ** 2
        return (
            (w + fold) * sin(a),
            y - 0.082 * front**6 * (1 - t),
            -0.019 + (d + fold) * cos(a) + 0.036 * front**26,
        )

    s.surface(
        cuirass,
        30,
        88,
        lambda t, a: tint(STEEL, 0.72 + 0.26 * sin(pi * t) + 0.119 * cos(18 * a)),
    )
    for j in range(3):

        def lame(t, a, j=j):
            x, y, z = cuirass(0.014 + j * 0.106 + 0.136 * t, a)
            return (x * 1.043, y + 0.036 * sin(a) ** 2, z * 1.074)

        s.surface(
            lame, 5, 36, lambda t, a: tint(INK, 1.38 + 0.35 * cos(a * 8) + 0.41 * t)
        )
        border(s, lame, 0.038, 0.006, GILT)
        for k in range(-4, 5):
            bead(s, lame(0.23, k * 0.33), 0.008, GOLD)
    for side in (-1, 1):
        for j in range(7):
            path = []
            for k in range(14):
                f = k / 13
                t = 0.348 + f * (0.573 - 0.027 * j)
                a = side * (0.033 + 0.131 * j) * (0.49 + 0.78 * f) + side * 0.041 * sin(
                    pi * f
                )
                x, y, z = cuirass(t, a)
                path.append((x, y, z + 0.007))
            s.sweep(
                path,
                [0.003, 0.009, 0.012, 0.001],
                GILT if j in (0, 5) else EDGE,
                22,
                6,
                0.49,
            )
        for j in range(3):
            path = [
                cuirass(0.634 + 0.059 * j + 0.164 * (i / 15) ** 0.81, side * i * 0.082)
                for i in range(16)
            ]
            fillet(
                s,
                [(x, y, z + 0.013) for x, y, z in path],
                0.009 if j == 1 else 0.005,
                GOLD if j == 1 else GILT,
            )
    sun(s, 1.727, 0.29, 0.079)

    # Gorget and padded lining.
    def gorget(t, a):
        r = 0.267 - 0.144 * t + 0.012 * cos(3 * pi * t)
        return (
            r * sin(a),
            1.921 + 0.123 * t - 0.122 * (1 - t) * max(0.0, cos(a)) ** 4,
            (0.036 + 0.78 * r) * cos(a),
        )

    s.surface(gorget, 14, 48, lambda t, a: tint(INK, 1.51 + 0.21 * cos(3 * pi * t)))
    for h in (0.015, 0.64, 0.985):
        border(s, gorget, h, 0.007, GILT)
    for side in (-1, 1):
        for j in range(4):

            def cap(t, a, side=side, j=j):
                u = 0.067 + 1.65 * (1 - t)
                r = 0.176 + j * 0.011
                x = r * sin(u) * sin(a)
                y = (
                    1.916
                    - 0.061 * j
                    + 0.15 * cos(u)
                    + 0.076 * (x / r) ** 2
                    - 0.033 * cos(a) ** 2
                )
                return (
                    side * (0.362 + 0.023 * j) + x,
                    y,
                    -0.025 + 0.227 * sin(u) * cos(a),
                )

            s.surface(
                cap,
                10,
                36,
                lambda t, a, j=j: tint(
                    STEEL if j % 2 == 0 else INK, 0.74 + 0.22 * t + 0.16 * cos(a * 10)
                ),
            )
            border(s, cap, 0.014, 0.008, GILT)
            for i in range(13):
                bead(s, cap(0.088, i * tau / 13), 0.007, GOLD)
        for j in range(6):
            z = 0.156 - j * 0.067
            path = [
                (side * 0.231, 1.901, z),
                (side * 0.332, 2.047, z * 0.94),
                (side * 0.462, 2.055, z * 0.85),
                (
                    side * (0.577 + 0.032 * sin(pi * j / 5)),
                    2.111 - 0.089 * abs(z) * 5,
                    z,
                ),
            ]
            s.sweep(
                path,
                [0.012, 0.026, 0.023, 0.001],
                GILT if j in (0, 5) else STEEL,
                14,
                7,
                0.47,
                (0, 0, 1),
            )
    return s


def waist():
    s = Sculpt()

    def sash(t, a):
        r = 0.274 + 0.014 * sin(11 * t + 3 * sin(a))
        return (
            (r + 0.009) * sin(a),
            1.148 + 0.213 * t + 0.045 * sin(a),
            -0.03 + 0.846 * r * cos(a),
        )

    s.surface(
        sash, 21, 48, lambda t, a: tint(WINE, 0.97 + 0.26 * cos(11 * t + 3 * sin(a)))
    )

    def belt(t, a):
        return (
            0.304 * sin(a),
            1.173 + 0.088 * t - 0.042 * sin(a),
            -0.028 + 0.255 * cos(a),
        )

    s.surface(belt, 4, 42, HIDE)
    for h in (0.036, 0.954):
        border(s, belt, h, 0.006, GILT)
    for i in range(23):
        bead(s, belt(0.5, i * tau / 23), 0.009, GILT)
    sun(s, 1.223, 0.24, 0.061)
    for side in (-1, 1):
        for i in range(4):

            def tasset(t, a, i=i, side=side):
                angle = side * (1.371 + 0.736 * sin(a))
                r = 0.333 + 0.034 * i + 0.016 * cos(a) - 0.028 * t
                return (
                    r * sin(angle),
                    1.12 - i * 0.068 + 0.117 * t - 0.041 * cos(a) ** 2,
                    -0.048 + 0.81 * r * cos(angle),
                )

            s.surface(
                tasset,
                5,
                30,
                lambda t, a: tint(STEEL, 0.58 + 0.16 * sin(10 * a) + 0.27 * t),
            )
            border(s, tasset, 0.04, 0.006, GILT)
            for a in (-1.0, 0.0, 1.0):
                bead(s, tasset(0.22, a), 0.009, GOLD)

    return s


def drape(side):
    s = Sculpt()

    def panel(t, a):
        x = side * (0.119 + 0.108 * sin(a) + 0.055 * (1 - t))
        return (
            x,
            0.538 + 0.659 * t + 0.09 * (1 - t) * sin(a),
            0.232 + 0.018 * (1 - t) + 0.019 * sin(8 * sin(a) + t * 4) + 0.005 * cos(a),
        )

    s.surface(
        panel, 17, 44, lambda t, a: tint(WINE, 0.886 + 0.23 * sin(8 * sin(a) + 4 * t))
    )
    if side < 0:
        s.faces = [face[::-1] for face in s.faces]
    for a in (-1.52, 1.52):
        fillet(s, [panel(i / 12, a) for i in range(13)], 0.006, GILT)
    for h in (0.032, 0.075):
        border(s, panel, h, 0.005, GILT)
    return s


def vambrace(side):
    s = Sculpt()

    def cuff(t, a):
        r = 0.084 + 0.049 * t + 0.008 * cos(a * 8)
        return side * (1.152 - 0.389 * t), 1.864 + r * sin(a), -0.034 + r * cos(a)

    s.surface(cuff, 14, 32, lambda t, a: tint(STEEL, 0.84 + 0.18 * cos(a * 8)))
    for h in (0.01, 0.138, 0.81, 0.954):
        s.sweep(
            [cuff(h, j * tau / 32) for j in range(33)],
            [0.009, 0.009],
            GILT,
            38,
            6,
            axis=(1, 0, 0),
        )
    for j in range(6):
        fillet(s, [cuff(i / 10, j * tau / 6) for i in range(1, 10)], 0.005, GOLD)
    return s


def sword():
    s = Sculpt()
    # Double bevel with a recessed fuller and a reinforced central rib.
    sections = [
        (0.153, 0.062, 0.024),
        (0.228, 0.088, 0.026),
        (0.327, 0.068, 0.023),
        (0.93, 0.048, 0.016),
        (1.264, 0.036, 0.012),
        (1.473, 0.0003, 0.001),
    ]
    cross = [
        (-1, 0),
        (-0.64, 0.85),
        (-0.42, 0.97),
        (-0.28, 0.47),
        (0, 0.65),
        (0.28, 0.47),
        (0.42, 0.97),
        (0.64, 0.85),
        (1, 0),
    ]
    blade_uv = {}
    for sign in (-1, 1):
        for j, ((x0, z0), (x1, z1)) in enumerate(itertools.pairwise(cross)):
            start = len(s.points)
            for k, (y, w, d) in enumerate(sections):
                for x, z in ((x0, z0), (x1, z1)):
                    blade_uv[len(s.points)] = (
                        0.5 + 0.498 * x,
                        0.003 + 0.994 * (y - 0.153) / 1.32,
                    )
                    s.points.append((x * w, -sign * z * d, y))
                    s.colors.append(
                        tint(
                            [EDGE, STEEL, GILT, INK, INK, GILT, STEEL, EDGE][j],
                            1.0 - k * 0.023,
                        )
                    )
                if k:
                    p = start + k * 2
                    face = (p - 2, p - 1, p + 1, p)
                    s.faces.append(face if sign > 0 else face[::-1])
        for j in range(7):
            y = 0.282 + j * 0.069
            z = sign * (0.017 - 0.00065 * j)
            for side in (-1, 1):
                fillet(
                    s,
                    [(0, y, z), (side * 0.01, y + 0.016, z), (0, y + 0.035, z)],
                    0.0025,
                    GOLD,
                )
    for j in range(17):
        y = -0.26 + j * 0.023
        s.sweep(
            [(0, y, 0), (0, y + 0.024, 0)],
            [0.026, 0.031, 0.027],
            HIDE if j % 4 else GILT,
            4,
            12,
            0.79,
        )
    for side in (-1, 1):
        s.sweep(
            [
                (0, 0.142, 0),
                (side * 0.105, 0.119, 0),
                (side * 0.214, 0.154, 0),
                (side * 0.302, 0.247, 0),
            ],
            [0.05, 0.031, 0.022, 0.0001],
            STEEL,
            18,
            10,
            0.81,
        )
        for j in range(4):
            s.sweep(
                [
                    (0, 0.129, 0.018),
                    (side * 0.092, 0.149 + j * 0.009, 0.026),
                    (side * (0.146 + 0.036 * j), 0.307 - 0.033 * j, 0.009),
                ],
                [0.009, 0.017, 0.0001],
                GOLD if j % 2 else GILT,
                13,
                7,
                0.52,
            )
        fillet(
            s,
            [
                (0, 0.105, 0.026),
                (side * 0.123, 0.096, 0.019),
                (side * 0.211, 0.135, 0.012),
                (side * 0.299, 0.241, 0),
            ],
            0.007,
            GOLD,
        )
    s.oval((0, -0.311, 0), (0.042, 0.067, 0.032), GILT)
    sun(s, -0.314, 0.024, 0.032)
    sun(s, 0.151, 0.041, 0.057)
    return s, blade_uv


def temper(mesh, blade_uv):
    uv = mesh.uv_layers.new()
    for loop in mesh.loops:
        uv.data[loop.index].uv = blade_uv.get(loop.vertex_index, (0.5, 0.001))
    # Red and green: tangent normal. Blue: polish and scratches on the blade.
    rng = np.random.default_rng(28)
    y, x = np.mgrid[0:1024, 0:128]
    grain = 0.08 * np.sin(
        x * 0.8 + 0.8 * np.sin(0.018 * y) + np.sin(0.05 * y + x * 0.16)
    )
    height = grain + rng.normal(0.0, 0.034, grain.shape)
    marks = Image.new("L", (128, 1024))
    pen = ImageDraw.Draw(marks)
    for _ in range(240):
        a, b = rng.integers([0, 0], [128, 1024])
        pen.line((a, b, a + rng.integers(-18, 19), b + rng.integers(-11, 12)), fill=110)
    for i in range(12):
        h = 243 + i * 56
        for side in (-1, 1):
            pen.line(
                [
                    (64, h),
                    (64 + side * 12, h + 21),
                    (64 + side * 7, h + 36),
                    (64, h + 18),
                ],
                fill=255,
                width=2,
            )
    height -= np.asarray(marks) / 480.0
    v, u = np.gradient(height)
    roughness = 0.31 + 0.51 * height + 0.17 * (abs(x - 64) < 19)
    rgb = np.stack((0.5 - u, 0.5 - v, roughness), axis=-1)
    rgb[-5:] = (0.5, 0.5, 0.37)
    Image.fromarray(np.clip(rgb * 255, 0, 255).astype(np.uint8)).save(
        CLIENT / "temper.png"
    )


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mat = bpy.data.materials.new("Steel")
    mat.use_nodes = True
    for name, item in [
        ("collar_warrior", breastplate()),
        ("belt_warrior", waist()),
        ("drape_left", drape(1)),
        ("drape_right", drape(-1)),
        ("arm_left", vambrace(1)),
        ("arm_right", vambrace(-1)),
    ]:
        item.finish(name, mat)
    blade, uv = sword()
    blade.finish("weapon_sword", mat)
    temper(bpy.data.objects["weapon_sword"].data, uv)
    export("Armory", export_animations=False)


if __name__ == "__main__":
    build()
