"""Made-to-measure steel harness and hand-and-a-half sword for the Warrior."""

import itertools
from math import cos, pi, sin, tau

import bpy
import numpy as np
from costumes import fillet, setting
from PIL import Image, ImageDraw
from travelers import CLIENT, Sculpt, export, gauntlet, interpolate, tint

STEEL = (0.285, 0.345, 0.381)
EDGE = (0.603, 0.654, 0.677)
INK = (0.093, 0.139, 0.161)
GILT = (0.677, 0.464, 0.244)
GOLD = (0.891, 0.692, 0.398)
JADE = (0.055, 0.53, 0.429)
WINE = (0.313, 0.061, 0.076)
HIDE = (0.146, 0.073, 0.048)


def bead(s, p, r, c):
    s.oval(p, (r, r, r), c, 5, 3)


def border(s, fn, h, r, c):
    s.sweep([fn(h, tau * j / 40) for j in range(41)], [r, r], c, 32, 4, axis=(0, 1, 0))


def sun(s, y, z, r):
    for scale, d, c in [
        (1.0, 0, INK),
        (0.928, 0.055, GILT),
        (0.813, 0.094, INK),
        (0.49, 0.129, GOLD),
        (0.405, 0.18, JADE),
    ]:
        s.oval((0, y, z + r * d), (r * scale, r * scale, r * 0.186), c, 16, 4)
    for j in range(16):
        a = j * pi / 8
        s.sweep(
            [
                (u * r * sin(a), y + u * r * cos(a), z + 0.248 * r)
                for u in (0.396, 0.567, 1.19 if j % 4 == 0 else 0.823)
            ],
            [0.001, 0.076 * r, 0.0001],
            GOLD,
            4,
            4,
            0.38,
        )


def helm():
    """Open face, fluted skull and swept temple guards. All in Head bind space."""
    s = Sculpt()

    def skull(t, a):
        front = max(cos(a), 0.0)
        brim = 2.165 + 0.144 * front**0.74 - 0.034 * front**32
        theta = t * pi * 0.499
        flare = cos(theta) * (1.0 + 0.018 * cos(12 * a) * sin(pi * t))
        return (
            0.145 * flare * sin(a),
            brim + (2.479 - brim) * sin(theta),
            0.013 + 0.178 * flare * cos(a),
        )

    s.surface(
        skull, 15, 60, lambda t, a: tint(INK, 1.25 + 0.24 * cos(12 * a) + 0.56 * t)
    )
    for h, r, c in ((0.004, 0.006, GOLD), (0.057, 0.003, GILT), (0.078, 0.002, EDGE)):
        border(s, skull, h, r, c)
    for i in range(12):
        a = i * pi / 6
        s.sweep(
            [skull(0.06 + 0.92 * j / 12, a) for j in range(13)],
            [0.003, 0.008, 0.005, 0.001],
            GILT if i % 3 == 0 else STEEL,
            12,
            5,
            axis=(cos(a), 0, -sin(a)),
        )
    for side in (-1, 1):
        # Project the gold tracery onto the flutes rather than a flat visor.
        for i in range(3):
            path = []
            for j in range(13):
                f = j / 12
                x, y, z = skull(
                    0.047 + 0.042 * i + f * (0.22 + 0.11 * i),
                    side * (0.042 + f * (1.17 - 0.31 * i)),
                )
                path.append((x * 1.021, y + 0.003, z * 1.033))
            s.sweep(
                path,
                [0.003, 0.009, 0.004, 0.001],
                GOLD if i == 0 else GILT,
                15,
                6,
                0.54,
            )
        # Narrow down to the jaw without crossing the eye or mouth.
        path = [
            (side * 0.123, 2.315, 0.082),
            (side * 0.136, 2.247, 0.061),
            (side * 0.122, 2.17, 0.082),
            (side * 0.077, 2.081, 0.119),
        ]
        s.sweep(path, [0.028, 0.063, 0.054, 0.001], INK, 16, 10, 0.24, axis=(1, 0, 0))
        for sign in (-1, 1):
            edge = [
                (x + side * 0.009, y, z + sign * d)
                for (x, y, z), d in zip(path, (0.023, 0.057, 0.045, 0), strict=True)
            ]
            s.sweep(edge, [0.003, 0.006, 0.003, 0.001], GILT, 14, 6, axis=(1, 0, 0))
        for i in range(4):
            path = [
                (side * 0.134, 2.211, 0.072),
                (side * 0.154, 2.28, 0.036),
                (side * (0.179 + i * 0.005), 2.337 + 0.023 * i, -0.066 + 0.023 * i),
                (side * (0.202 + 0.012 * i), 2.37 + 0.055 * i, -0.236 + 0.035 * i),
            ]
            s.sweep(
                path,
                [0.012, 0.034, 0.028, 0.001],
                STEEL if i % 2 else INK,
                16,
                8,
                0.31,
                axis=(1, 0, 0),
            )
            s.sweep(
                [(x + side * 0.011, y, z) for x, y, z in path],
                [0.004, 0.007, 0.003, 0.001],
                GOLD,
                15,
                5,
                axis=(1, 0, 0),
            )
        for d, r, c in ((0.14, 0.041, GILT), (0.146, 0.034, INK), (0.154, 0.024, JADE)):
            s.oval((side * d, 2.242, 0.058), (0.011, r, r), c, 14, 6)
    setting(s, (0, 2.315, 0.195), 0.019, JADE)
    return s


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
        24,
        72,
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
                15,
                5,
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
            1.921 + 0.132 * t - (0.122 - 0.099 * t) * max(0.0, cos(a)) ** 4,
            (0.036 + 0.78 * r) * cos(a),
        )

    s.surface(gorget, 14, 48, lambda t, a: tint(INK, 1.51 + 0.21 * cos(3 * pi * t)))
    for h in (0.015, 0.64, 0.985):
        border(s, gorget, h, 0.007, GILT)

    def lining(t, a):
        return (0.118 * sin(a), 1.951 + 0.103 * t, (0.119 - 0.009 * t) * cos(a))

    s.surface(lining, 4, 32, HIDE)
    border(s, lining, 0.99, 0.005, INK)
    for side in (-1, 1):
        for j in range(4):

            def cap(t, a, side=side, j=j):
                u = 0.067 + 1.65 * (1 - t)
                r = 0.169 + j * 0.008
                x = r * sin(u) * sin(a)
                y = (
                    1.916
                    - 0.061 * j
                    + 0.15 * cos(u)
                    + 0.076 * (x / r) ** 2
                    - 0.033 * cos(a) ** 2
                )
                return (
                    side * (0.354 + 0.019 * j) + x,
                    y,
                    -0.025 + 0.227 * sin(u) * cos(a),
                )

            s.surface(
                cap,
                8,
                32,
                lambda t, a, j=j: tint(
                    STEEL if j % 2 == 0 else INK, 0.74 + 0.22 * t + 0.16 * cos(a * 10)
                ),
            )
            border(s, cap, 0.014, 0.005, GILT)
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
        setting(s, (side * 0.364, 1.938, 0.203), 0.026, JADE)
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
            0.308 * sin(a),
            1.173 + 0.088 * t - 0.042 * sin(a),
            -0.022 + 0.287 * cos(a),
        )

    s.surface(belt, 4, 42, HIDE)
    for h in (0.036, 0.954):
        border(s, belt, h, 0.006, GILT)
    for i in range(23):
        bead(s, belt(0.5, i * tau / 23), 0.009, GILT)
    sun(s, 1.223, 0.274, 0.061)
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
            0.227 + 0.026 * (1 - t) + 0.015 * sin(8 * sin(a) + t * 4) + 0.005 * cos(a),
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
    for i in range(3):
        for sign in (-1, 1):
            path = []
            for j in range(13):
                f = j / 12
                a = sign * 0.66 * f
                t = 0.132 + 0.055 * i + 0.134 * f
                x, y, z = panel(t, a)
                path.append((x, y - 0.09 * (1 - t) * sin(a), z + 0.004))
            s.sweep(path, [0.003, 0.008 if i == 1 else 0.004, 0.001], GILT, 10, 4)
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
            32,
            5,
            axis=(1, 0, 0),
        )
    for j in range(6):
        fillet(s, [cuff(i / 10, j * tau / 6) for i in range(1, 10)], 0.005, GOLD)
    return s


def hand(side):
    s = gauntlet(side)
    s.colors = [tint(c, 0.53) for c in s.colors]
    # Three overlapping plates along each curled finger. Leave the hinge
    # and inner palm in dark leather so the handle remains visible.
    for i in range(4):
        z = 0.02 - i * 0.0395
        x = (1.332, 1.344, 1.338, 1.319)[i]
        for j, (start, end) in enumerate(((0.185, 1.3), (1.33, 2.26), (2.31, 2.98))):
            path = []
            for k in range(6):
                a = start + (end - start) * k / 5
                path.append(
                    (side * (x - 0.052 + 0.061 * sin(a)), 1.858 + 0.066 * cos(a), z)
                )
            s.sweep(
                path, [0.015, 0.021, 0.019, 0.015], STEEL if j != 1 else INK, 5, 6, 1.19
            )
            bead(s, path[1], 0.005, GILT)
        s.oval((side * 1.284, 1.918, z), (0.031, 0.014, 0.02), GILT, 8, 4)
    s.oval((side * 1.212, 1.818, 0.015), (0.056, 0.051, 0.041), HIDE)
    s.sweep(
        [
            (side * 1.177, 1.849, 0.029),
            (side * 1.214, 1.797, 0.039),
            (side * 1.264, 1.778, -0.015),
            (side * 1.281, 1.788, -0.036),
        ],
        [0.021, 0.038, 0.031, 0.002],
        STEEL,
        14,
        8,
    )
    return s


def sabaton(side):
    s = Sculpt()
    x = side * 0.222
    for h, r, c in ((0.028, 0.029, INK), (0.071, 0.054, HIDE)):
        s.oval((x, h, 0.095), (0.104, r, 0.208), c, 20, 7)
    for j in range(5):
        z = 0.031 + 0.049 * j

        def arch(t, a, z=z, j=j):
            width = 0.106 - 0.018 * max(0.0, j + t - 3.4) ** 2
            h = 0.132 - 0.017 * (j + t)
            return x + width * sin(a), 0.047 + h * max(-0.16, cos(a)), z + 0.098 * t

        s.surface(
            arch,
            3,
            18,
            lambda t, a, j=j: tint(STEEL if j % 2 == 0 else INK, 1.23 - 0.43 * t),
        )
        s.sweep(
            [arch(0.94, k * tau / 24) for k in range(25)], [0.004, 0.004], GILT, 24, 5
        )
    s.oval((x, 0.056, 0.286), (0.084, 0.044, 0.062), INK, 14, 6)
    return s


def greave(side):
    s = Sculpt()
    x = side * 0.228

    def shell(t, a):
        w = 0.09 + 0.024 * t + 0.021 * sin(pi * t)
        return (
            x + w * sin(a),
            0.101 + 0.437 * t + 0.064 * t * max(0.0, cos(a)) ** 4,
            -0.012 + w * cos(a) + 0.027 * max(0.0, cos(a)) ** 14,
        )

    s.surface(
        shell, 14, 36, lambda t, a: tint(INK, 1.12 + 0.52 * cos(6 * a) + 0.33 * t)
    )
    for h in (0.04, 0.13, 0.745, 0.935):
        border(s, shell, h, 0.006, GILT)
    for sign in (-1, 1):
        for j in range(3):
            path = [
                shell(
                    0.09 + 0.71 * k / 10,
                    sign * (0.025 + 0.123 * j + 0.68 * (k / 10) ** 2),
                )
                for k in range(11)
            ]
            s.sweep(path, [0.001, 0.006, 0.01, 0.002], GILT if j == 0 else STEEL, 12, 5)
    s.oval((x, 0.543, 0.043), (0.128, 0.132, 0.093), STEEL, 18, 8)
    for scale, c in ((1.0, GILT), (0.9, INK), (0.71, STEEL)):
        s.oval(
            (x, 0.543, 0.114 - 0.018 * scale),
            (0.108 * scale, 0.12 * scale, 0.039),
            c,
            16,
            6,
        )
    setting(s, (x, 0.549, 0.14), 0.02, JADE)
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
                s.sweep(
                    [(0, y, z), (side * 0.01, y + 0.016, z), (0, y + 0.035, z)],
                    [0.001, 0.0025, 0.001],
                    GOLD,
                    7,
                    4,
                )
    for j in range(17):
        y = -0.26 + j * 0.023
        s.sweep(
            [(0, y, 0), (0, y + 0.024, 0)],
            [0.028, 0.029, 0.027],
            HIDE if j not in (0, 1, 15, 16) else GILT,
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
                [0.009, 0.022, 0.0001],
                GOLD if j % 2 else STEEL,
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
        ("helm_warrior", helm()),
        ("collar_warrior", breastplate()),
        ("belt_warrior", waist()),
        ("drape_left", drape(1)),
        ("drape_right", drape(-1)),
        ("arm_left", vambrace(1)),
        ("arm_right", vambrace(-1)),
    ]:
        item.finish(name, mat)
    for sign, side in ((-1, "right"), (1, "left")):
        hand(sign).finish("gauntlet_" + side, mat)
        sabaton(sign).finish("sabaton_" + side, mat)
        greave(sign).finish("greave_" + side, mat)
    blade, uv = sword()
    blade.finish("weapon_sword", mat)
    temper(bpy.data.objects["weapon_sword"].data, uv)
    export("Armory", export_animations=False)


if __name__ == "__main__":
    build()
