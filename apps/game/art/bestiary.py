"""Original beasts of Solmar. All part origins are the animation pivots."""

import itertools
from math import cos, pi, sin, tau

import bpy
from mathutils import Vector
from travelers import BRASS, GOLD, INK, IVORY, LIGHT, STEEL, Sculpt, export, tint

FROST = (0.69, 0.84, 0.92)
SLATE = (0.135, 0.233, 0.32)
JADE = (0.075, 0.65, 0.62)
EMBER = (1.0, 0.32, 0.055)
RUSSET = (0.51, 0.19, 0.08)
WINE = (0.33, 0.063, 0.12)
VIOLET = (0.36, 0.18, 0.56)
SCALE = (0.12, 0.21, 0.35)
MOUTH = (0.14, 0.025, 0.042)


def gradient(color):
    return lambda t, a: tint(
        color, 0.73 + 0.32 * t + 0.08 * cos(a * 3) + 0.035 * sin(11 * a + 7 * t)
    )


def lock(s, path, w, c, axis=(0, 0, 1), depth=0.42):
    s.sweep(path, [w * 0.43, w, w * 0.72, 0.0001], gradient(c), 10, 7, depth, axis)


def horn(s, path, r, c):
    s.sweep(
        path,
        [r, r * 0.88, r * 0.53, r * 0.24, 0.0001],
        lambda t, a: tint(
            c, (0.43 + 0.67 * t**0.53) * (0.93 + 0.07 * cos(t * 84)) + 0.06 * cos(7 * a)
        ),
        34,
        11,
    )


def eyes(s, x, y, z, r, c):
    for side in (-1, 1):
        z0 = z - 0.24 * r
        for size, depth, color in [(1.32, 0, INK), (1.0, 0.27, c), (0.32, 0.66, INK)]:
            s.oval(
                (side * x, y, z0 + r * depth),
                (r * size, r * 0.57 * max(0.89, size), r * 0.46 * size),
                color,
                14,
                7,
            )
        s.oval(
            (side * x - 0.2 * r, y + 0.23 * r, z0 + 0.8 * r),
            (0.18 * r, 0.17 * r, 0.09 * r),
            IVORY,
            8,
            5,
        )
        for sign in (-1, 1):
            lock(
                s,
                [
                    (side * (x - 1.24 * r), y - 0.34 * r, z + 0.14 * r),
                    (side * x, y + sign * 0.63 * r, z + 0.25 * r),
                    (side * (x + 1.22 * r), y + 0.46 * r, z - 0.4 * r),
                ],
                r * 0.28,
                INK,
            )


def leg(s, side, rear, boar):
    x = side * (0.29 if boar else 0.237)
    z = -0.515 if rear else 0.373
    c = RUSSET if boar else SLATE
    path = [
        (x, 0.83, z),
        (x, 0.583, z + (0.134 if rear else -0.05)),
        (x, 0.337, z - (0.117 if rear else 0.036)),
        (x * 1.14, 0.165, z + 0.025),
        (x * 1.14, 0.081, z + 0.105),
    ]
    s.sweep(
        path,
        [0.196 if rear else 0.17, 0.143, 0.083, 0.072, 0.097],
        gradient(c),
        18,
        12,
        1.17,
    )
    s.oval((x * 1.14, 0.092, z + 0.115), (0.126, 0.088, 0.168), INK if boar else SLATE)
    if boar:
        for toe in (-1, 1):
            xx = x * 1.14 + 0.061 * toe
            s.sweep(
                [
                    (xx, 0.006, z + 0.184),
                    (xx, 0.043, z + 0.188),
                    (xx, 0.148, z + 0.119),
                ],
                [0.058, 0.061, 0.044],
                gradient(STEEL),
                10,
                12,
                1.73,
            )
            s.oval((xx, 0.109, z + 0.167), (0.053, 0.018, 0.081), BRASS, 12, 5)
    else:
        paws(s, x, z)
    for h in (0.192, 0.26):
        s.sweep(
            [(x * 1.12, h - 0.016, z + 0.02), (x * 1.1, h + 0.023, z)],
            [0.085, 0.099, 0.091],
            BRASS if boar else STEEL,
            4,
            12,
        )
    for i in range(3):
        lock(
            s,
            [
                (x, 0.57 + i * 0.08, z),
                (x * 1.44, 0.43 + i * 0.068, z - 0.05),
                (x * 1.63, 0.3 + i * 0.086, z - 0.16),
            ],
            0.06,
            BRASS if boar else FROST,
        )
    # Use the shoulder/hip joint as local origin for the attack and recovery.
    s.points = [(xx, yy + z, h - 0.83) for xx, yy, h in s.points]


def paws(s, x, z):
    for i in range(-1, 2):
        xx = x * 1.14 + i * 0.071
        s.oval(
            (xx, 0.063, z + 0.214 - abs(i) * 0.025),
            (0.049, 0.058, 0.096),
            FROST,
            10,
            6,
        )
        horn(
            s,
            [(xx, 0.081, z + 0.236), (xx, 0.064, z + 0.29), (xx, 0.024, z + 0.331)],
            0.023,
            IVORY,
        )


def quadruped(boar):
    body, head, tail = Sculpt(), Sculpt(), Sculpt()
    limbs = {}
    coat = RUSSET if boar else SLATE
    fur = (0.235, 0.112, 0.083) if boar else FROST
    body.sweep(
        [
            (0, 0.76, -0.879),
            (0, 0.777, -0.604),
            (0, 0.752, -0.183),
            (0, 0.828, 0.314),
            (0, 0.97, 0.563),
        ],
        [0.046, 0.339, 0.27, 0.383, 0.225],
        gradient(coat),
        29,
        24,
        1.26,
        (0, 1, 0),
    )
    body.oval(
        (0, 0.922, 0.317),
        (0.451 if boar else 0.37, 0.542, 0.462),
        gradient(fur),
        26,
        16,
    )
    for side in (-1, 1):
        for rear in (True, False):
            limb = Sculpt()
            leg(limb, side, rear, boar)
            name = ("rear" if rear else "front") + ("_left" if side > 0 else "_right")
            limbs[name] = limb
            x = side * (0.29 if boar else 0.237)
            z = -0.515 if rear else 0.373
            body.oval((x, 0.827, z), (0.193, 0.252, 0.231), gradient(coat), 18, 10)
        for j in range(12):
            x = side * (0.146 + j * 0.017)
            y = 1.1 + 0.072 * sin(j * 1.31)
            z = 0.63 - j * 0.056
            lock(
                body,
                [
                    (x, y, z),
                    (x * 1.29, 0.892, z + 0.121),
                    (x * 1.14, 0.691 + 0.042 * cos(j), z + 0.142),
                    (x, 0.492 + 0.12 * sin(j * 1.77), z + 0.103),
                ],
                0.075,
                tint(fur, 0.73 + 0.22 * sin(j * 2.1)),
                (side, 0, 0.7),
            )
        for row in range(3):
            for i in range(6):
                x = side * (0.14 + 0.059 * row)
                y = 1.21 - 0.062 * row + 0.071 * sin(0.97 * i)
                z = 0.47 - i * 0.171
                lock(
                    body,
                    [
                        (x * 0.56, y - 0.084, z),
                        (x, y, z - 0.04),
                        (x + side * 0.084, y - 0.046, z - 0.18),
                        (x + side * 0.117, y - 0.13, z - 0.304),
                    ],
                    0.12,
                    tint(
                        fur if not boar else STEEL, 0.96 - 0.065 * row + 0.05 * (i % 2)
                    ),
                    (side, 0.8, 0),
                )
        for i in range(6):
            y = 1.244 - i * 0.086
            lock(
                body,
                [
                    (side * 0.247, y, 0.499),
                    (side * 0.41, y - 0.043, 0.438),
                    (side * (0.507 - 0.022 * i), y - 0.17, 0.312),
                ],
                0.097,
                BRASS if boar else SLATE,
            )
    for i in range(9):
        z = 0.512 - i * 0.144
        y = 1.283 - 0.176 * (i / 8)
        horn(
            body,
            [
                (0, y - 0.18, z),
                (0, y + 0.057, z - 0.069),
                (0, y + 0.207 - 0.012 * i, z - 0.222),
            ],
            0.1,
            tint(GOLD if boar else JADE, 1.13 - 0.049 * i),
        )
    # Snout and lower jaw extend forward from the neck pivot.
    head.oval(
        (0, 0.028, 0.128),
        (0.358 if boar else 0.286, 0.332, 0.341),
        gradient(coat),
        28,
        18,
    )
    head.sweep(
        [(0, 0.031, 0.193), (0, -0.053, 0.378), (0, -0.08, 0.546), (0, -0.066, 0.651)],
        [0.24, 0.21, 0.157 if boar else 0.123, 0.142 if boar else 0.081],
        gradient(fur),
        20,
        18,
        0.78,
        (0, 1, 0),
    )
    head.oval((0, -0.161, 0.428), (0.166, 0.085, 0.208), MOUTH)
    jaw = Sculpt()
    jaw.oval((0, -0.075, 0.186), (0.171, 0.069, 0.226), gradient(fur))
    jaw.oval((0, -0.027, 0.181), (0.144, 0.042, 0.213), MOUTH)
    jaw.oval((0, -0.011, 0.239), (0.076, 0.03, 0.124), tint(WINE, 1.4))
    for side in (-1, 1):
        for i in range(4):
            x = side * (0.114 - 0.009 * i)
            z = 0.205 + i * 0.038
            horn(jaw, [(x, -0.037, z), (x, 0.027, z + 0.024)], 0.014, IVORY)
    for side in (-1, 1):
        for i in range(10):
            x = side * (0.184 + 0.014 * i)
            y = 0.174 - i * 0.029
            lock(
                head,
                [
                    (x * 0.65, y, 0.391),
                    (x, y + 0.04, 0.336),
                    (x * 1.31, y + 0.061, 0.27),
                    (x * 1.59, y + 0.162 - i * 0.025, 0.091),
                ],
                0.043,
                tint(fur, 1.1 - 0.045 * i),
            )
        if not boar:
            horn(
                head,
                [
                    (side * 0.124, -0.101, 0.555),
                    (side * 0.142, -0.199, 0.57),
                    (side * 0.147, -0.301, 0.532),
                ],
                0.036,
                IVORY,
            )
            for i in range(4):
                x = side * (0.089 - 0.024 * i)
                horn(head, [(x, -0.147, 0.618), (x, -0.184, 0.61)], 0.012, IVORY)
        else:
            for i in range(4):
                lock(
                    head,
                    [
                        (side * 0.055, 0.266, 0.284),
                        (side * 0.168, 0.352, 0.137 - i * 0.042),
                        (side * 0.208, 0.51 - i * 0.019, -0.103 - i * 0.154),
                    ],
                    0.07,
                    BRASS,
                )
    head.oval(
        (0, -0.059, 0.64),
        (0.176, 0.124, 0.076) if boar else (0.101, 0.068, 0.058),
        (0.27, 0.12, 0.11) if boar else INK,
        22,
        12,
    )
    eyes(head, 0.174, 0.052, 0.411, 0.054, EMBER if boar else (0.19, 1.0, 0.935))
    for side in (-1, 1):
        head.oval(
            (side * (0.078 if boar else 0.045), -0.054, 0.7 if boar else 0.69),
            (0.03 if boar else 0.018, 0.05 if boar else 0.013, 0.014),
            INK,
            10,
            6,
        )
        for i in range(5):
            x = 0.157 + 0.023 * i
            y = 0.093 - i * 0.062
            lock(
                head,
                [
                    (side * x, y, 0.311),
                    (side * (0.295 + 0.018 * i), y + 0.013, 0.195),
                    (side * (0.54 - 0.03 * i), y + 0.11 - i * 0.067, -0.076),
                ],
                0.106,
                tint(fur, 1.0 - i * 0.065),
            )
        for i in range(3):
            x = side * (0.123 + i * 0.032)
            horn(
                head,
                [
                    (x, -0.108, 0.544 - 0.076 * i),
                    (x * 1.02, -0.162, 0.549 - 0.073 * i),
                    (x, -0.247 + 0.045 * i, 0.556 - 0.066 * i),
                ],
                0.028,
                IVORY,
            )
        if boar:
            horn(
                head,
                [
                    (side * 0.134, -0.207, 0.427),
                    (side * 0.325, -0.183, 0.539),
                    (side * 0.492, -0.014, 0.568),
                    (side * 0.497, 0.19, 0.536),
                    (side * 0.39, 0.305, 0.458),
                ],
                0.088,
                IVORY,
            )
            horn(
                head,
                [
                    (side * 0.206, -0.198, 0.313),
                    (side * 0.435, -0.132, 0.332),
                    (side * 0.621, 0.088, 0.29),
                ],
                0.062,
                GOLD,
            )
        ear = [
            (side * 0.152, 0.17, 0.037),
            (side * 0.257, 0.316, 0.015),
            (side * (0.472 if boar else 0.327), 0.352 if boar else 0.587, -0.03),
        ]
        lock(head, ear, 0.123, coat, depth=0.69)
        lock(head, [(x, y, z + 0.05) for x, y, z in ear], 0.084, INK)
        lock(
            head,
            [
                (side * 0.027, 0.084, 0.465),
                (side * 0.146, 0.134, 0.438),
                (side * 0.269, 0.17, 0.349),
                (side * 0.357, 0.218, 0.163),
            ],
            0.045,
            BRASS if boar else SLATE,
        )
        lock(
            head,
            [
                (side * 0.023, 0.087, 0.45),
                (side * 0.097, 0.119, 0.443),
                (side * 0.245, 0.19, 0.35),
            ],
            0.012,
            LIGHT,
        )
        for i in range(3):
            lock(
                head,
                [
                    (side * 0.063, 0.259, 0.247),
                    (side * 0.136, 0.344, 0.15),
                    (side * (0.126 + i * 0.065), 0.38 + 0.032 * i, -0.169),
                ],
                0.049,
                STEEL if boar else FROST,
            )
    for i in range(5):
        lock(
            head,
            [
                (0, 0.091 + i * 0.04, 0.425 - 0.025 * i),
                (0, 0.153 + i * 0.047, 0.407 - 0.047 * i),
                (0, 0.204 + i * 0.048, 0.36 - 0.065 * i),
            ],
            0.064 + i * 0.014,
            BRASS if boar else JADE,
        )
    tail.sweep(
        [
            (0, 0, 0),
            (0.053, 0.024, -0.273),
            (0.197, -0.114, -0.581),
            (0.312, -0.269, -0.8),
            (0.276, -0.203, -1.1),
        ],
        [0.116, 0.165, 0.155, 0.089, 0.001],
        gradient(fur),
        22,
        14,
    )
    if not boar:
        for i in range(11):
            a = i * tau / 11
            lock(
                tail,
                [
                    (0, 0, -0.096),
                    (0.101 + 0.14 * sin(a), 0.139 * cos(a), -0.446),
                    (0.251 + 0.134 * sin(a), -0.211 + 0.119 * cos(a), -0.768),
                    (0.27 + 0.097 * sin(a), -0.173, -1.15 + 0.175 * cos(a)),
                ],
                0.098,
                FROST if i % 2 else SLATE,
                (sin(a), cos(a), 0),
            )
    else:
        tail.points = [(x * 0.55, y * 0.54, z * 0.55) for x, y, z in tail.points]
    if boar:
        for mesh in [body, *limbs.values()]:
            mesh.points = [(x * 1.18, y, z * 0.87) for x, y, z in mesh.points]
        head.points = [(x * 1.13, y, z * 0.92) for x, y, z in head.points]
    else:
        for mesh in [body, *limbs.values()]:
            mesh.points = [(x * 0.93, y * 1.14, z * 1.09) for x, y, z in mesh.points]
    return {"body": body, "head": head, "tail": tail, "jaw": jaw, **limbs}


def flight(drake):
    body, head, tail = Sculpt(), Sculpt(), Sculpt()
    coat = SCALE if drake else WINE
    trim = JADE if drake else EMBER
    body.sweep(
        [
            (0, 0.99, -0.734),
            (0, 0.947, -0.313),
            (0, 1.055, 0.062),
            (0, 1.168, 0.281),
            (0, 1.38, 0.364),
        ],
        [0.056, 0.215, 0.304, 0.205, 0.118],
        gradient(coat),
        27,
        19,
        1.19,
        (0, 1, 0),
    )
    for i in range(9):
        y = 0.792 + 0.07 * i
        z = 0.139 + 0.04 * i
        lock(
            body,
            [
                (0, y + 0.163, z - 0.119),
                (0, y + 0.044, z + 0.112),
                (0, y - 0.112, z + 0.11),
            ],
            0.208 - 0.009 * i,
            tint(trim, 0.72 + 0.043 * i),
        )
    wings = {}
    if drake:
        body.sweep(
            [(0, 1.14, 0.19), (0, 1.39, 0.394), (0, 1.59, 0.558), (0, 1.671, 0.849)],
            [0.237, 0.174, 0.129, 0.128],
            gradient(SCALE),
            22,
            16,
            1.15,
            (0, 1, 0),
        )
        for i in range(8):
            y = 1.25 + 0.062 * i
            z = 0.34 + i * 0.052
            lock(
                body,
                [
                    (0, y + 0.072, z + 0.013),
                    (0, y + 0.075, z + 0.213),
                    (0, y - 0.064, z + 0.15),
                ],
                0.161 - 0.009 * i,
                tint(JADE, 1.0 - 0.033 * i),
            )
            horn(
                body,
                [(0, y, z - 0.09), (0, y + 0.123, z - 0.179), (0, y + 0.21, z - 0.28)],
                0.066,
                JADE,
            )
    for side in (-1, 1):
        if drake:
            body.sweep(
                [
                    (side * 0.158, 1.208, 0.197),
                    (side * 0.322, 1.026, 0.145),
                    (side * 0.392, 0.891, 0.331),
                    (side * 0.302, 0.862, 0.594),
                ],
                [0.12, 0.095, 0.062, 0.076],
                gradient(SCALE),
                18,
                11,
            )
            for j in range(3):
                x = side * (0.267 + 0.04 * j)
                horn(
                    body,
                    [
                        (side * 0.298, 0.878, 0.55),
                        (x, 0.845, 0.692),
                        (x, 0.743, 0.72),
                        (x, 0.716, 0.685),
                    ],
                    0.027,
                    IVORY,
                )
        else:
            for row in range(3):
                for j in range(6):
                    x = side * (0.061 + 0.065 * row)
                    y = 1.285 - 0.072 * j
                    z = 0.50 - 0.036 * j - row * 0.045
                    lock(
                        body,
                        [
                            (x * 0.76, y + 0.045, z - 0.118),
                            (x, y, z),
                            (x * 1.43, y - 0.129, z + 0.053),
                        ],
                        0.066,
                        tint(GOLD if row == 0 else EMBER, 1.0 - 0.082 * j),
                    )
        for i in range(6):
            lock(
                body,
                [
                    (side * 0.106, 1.24, 0.191 - i * 0.093),
                    (side * 0.218, 1.087, 0.21 - i * 0.105),
                    (side * 0.279, 0.88, 0.091 - i * 0.128),
                ],
                0.097,
                tint(coat, 1.74 - 0.117 * i),
                (side, 0, 1),
            )
        body.sweep(
            [
                (side * 0.137, 0.914, -0.157),
                (side * 0.201, 0.723, -0.235),
                (side * 0.166, 0.644, 0.018),
            ],
            [0.109, 0.069, 0.048],
            gradient(coat),
            13,
            9,
        )
        for i in range(3):
            x = side * 0.166 + (i - 1) * 0.048
            horn(
                body,
                [
                    (side * 0.166, 0.667, 0),
                    (x, 0.621, 0.088),
                    (x, 0.532, 0.131),
                    (x, 0.496, 0.094),
                ],
                0.026,
                GOLD,
            )
        wing = Sculpt()
        wings["right" if side == -1 else "left"] = wing
        if drake:
            fingers = [
                (0.01, -0.21, -0.695),
                (0.445, -0.398, -0.82),
                (0.92, -0.25, -0.716),
                (1.206, 0.039, -0.55),
                (1.57, 0.295, -0.195),
                (1.794, 0.817, 0.016),
            ]
            apex = (side * 0.697, 0.665, 0.081)
            for start, end in itertools.pairwise(fingers):

                def sail(t, a, start=start, end=end, apex=apex, side=side):
                    v = 0.5 + 0.5 * cos(a)
                    x, y, z = Vector(start).lerp(Vector(end), v)
                    p = Vector(apex).lerp(Vector((side * x, y, z)), t)
                    p.y += 0.133 * sin(v * pi) * t * t
                    p.z -= 0.117 * sin(t * pi) * sin(v * pi) + 0.007 * sin(a)
                    return p

                wing.surface(
                    sail,
                    12,
                    22,
                    lambda t, a: tint(VIOLET, 0.65 + t * 0.35 + 0.35 * sin(a) ** 2),
                )
            for x, y, z in fingers:
                wing.sweep(
                    [
                        apex,
                        (
                            side * (0.697 + x) * 0.5,
                            (0.665 + y) * 0.5,
                            (0.081 + z) * 0.5,
                        ),
                        (side * x, y, z),
                    ],
                    [0.047, 0.028, 0.001],
                    gradient(JADE),
                    13,
                    8,
                )
            wing.sweep(
                [
                    (0, 0, 0),
                    (side * 0.416, 0.26, -0.1),
                    apex,
                    (side * 1.18, 0.788, 0.072),
                    (side * 1.794, 0.817, 0.016),
                ],
                [0.118, 0.081, 0.096, 0.055, 0.001],
                gradient(SCALE),
                22,
                12,
            )
            horn(
                wing,
                [apex, (side * 0.686, 0.829, 0.092), (side * 0.722, 0.961, 0.043)],
                0.067,
                IVORY,
            )
        else:
            for row in range(3):
                for i in range(12):
                    p = i / 11
                    x = 0.11 + 0.642 * p
                    y = 0.052 + 0.417 * p
                    z = -0.186 + 0.242 * p
                    reach = 1.0 - row * 0.243
                    tip = (
                        side * (x + (0.148 + 0.976 * p) * reach),
                        y + (-0.517 + 1.129 * p) * reach,
                        z - 0.528 * reach,
                    )
                    root = (side * x, y, z + row * 0.034)
                    mid = Vector(root).lerp(Vector(tip), 0.45) + Vector(
                        (side * 0.091, -0.107, 0.116)
                    )
                    color = [WINE, EMBER, GOLD][row]
                    lock(
                        wing,
                        [root, mid, tip],
                        0.135 - 0.015 * row,
                        tint(color, 0.76 + 0.3 * p),
                        depth=0.25,
                    )
                    lock(
                        wing,
                        [
                            (root[0], root[1], root[2] + 0.024),
                            mid + Vector((0, 0, 0.034)),
                            tip,
                        ],
                        0.013,
                        LIGHT if row else EMBER,
                    )
            wing.sweep(
                [
                    (0, 0, 0),
                    (side * 0.366, 0.211, 0.07),
                    (side * 0.707, 0.473, 0.085),
                    (side * 1.37, 0.742, -0.031),
                ],
                [0.128, 0.113, 0.081, 0.001],
                gradient(WINE),
                22,
                12,
            )
    head.oval((0, 0.067, 0.093), (0.207, 0.217, 0.25), gradient(coat), 24, 14)
    eyes(head, 0.13, 0.092, 0.282, 0.047, JADE if drake else GOLD)
    if drake:
        head.sweep(
            [(0, 0.04, 0.124), (0, -0.021, 0.338), (0, -0.044, 0.528)],
            [0.18, 0.135, 0.109],
            gradient(SCALE),
            16,
            16,
            0.81,
            (0, 1, 0),
        )
        head.oval((0, -0.097, 0.34), (0.14, 0.047, 0.191), MOUTH)
        head.oval((0, -0.139, 0.33), (0.119, 0.049, 0.216), JADE)
    else:
        head.sweep(
            [
                (0, 0.066, 0.218),
                (0, 0.041, 0.36),
                (0, -0.037, 0.459),
                (0, -0.133, 0.447),
            ],
            [0.106, 0.082, 0.048, 0.001],
            gradient(GOLD),
            16,
            12,
            1.32,
        )
        head.oval((0, -0.052, 0.309), (0.081, 0.058, 0.103), BRASS)
    for side in (-1, 1):
        if drake:
            for i in range(5):
                x = side * (0.095 + i * 0.009)
                horn(
                    head,
                    [(x, -0.061, 0.493 - i * 0.047), (x, -0.126, 0.487 - i * 0.047)],
                    0.016,
                    IVORY,
                )
            head.oval((side * 0.061, 0.003, 0.52), (0.019, 0.012, 0.018), INK)
        horn(
            head,
            [
                (side * 0.11, 0.161, 0.049),
                (side * 0.226, 0.297, -0.057),
                (side * 0.32, 0.392, -0.28),
                (side * 0.31, 0.58, -0.43),
            ],
            0.066,
            IVORY if drake else GOLD,
        )
        for i in range(6):
            lock(
                head,
                [
                    (side * 0.097, 0.104 - 0.038 * i, 0.177),
                    (side * 0.212, 0.142 - 0.044 * i, 0.071),
                    (side * (0.371 - 0.018 * i), 0.254 - 0.098 * i, -0.211),
                ],
                0.069,
                trim if i % 2 else coat,
            )
        lock(
            head,
            [
                (side * 0.035, 0.114, 0.321),
                (side * 0.104, 0.146, 0.309),
                (side * 0.272, 0.246, 0.038),
            ],
            0.036,
            trim,
        )
    for i in range(5):
        x = (i - 2) * 0.047
        lock(
            head,
            [
                (x, 0.167, 0.165),
                (x, 0.283, 0.085),
                (x * 1.44, 0.48 - abs(x), -0.094),
                (x * 2, 0.633 - abs(x) * 3, -0.409),
            ],
            0.063,
            tint(trim, 1.3 - abs(x) * 3),
        )
    if drake:
        path = [
            (0, 0, 0),
            (0.211, -0.182, -0.361),
            (0.584, -0.254, -0.854),
            (0.92, -0.101, -1.115),
            (1.102, 0.287, -1.129),
            (0.927, 0.451, -0.912),
        ]
        tail.sweep(
            path, [0.145, 0.094, 0.067, 0.044, 0.03, 0.001], gradient(coat), 28, 12
        )
        for x, y, z in path:
            lock(
                tail,
                [(x, y, z), (x, y + 0.13, z - 0.06), (x, y + 0.194, z - 0.138)],
                0.07,
                JADE,
            )
    else:
        for i in range(-5, 6):
            x = i * 0.116
            path = [
                (0, 0, 0),
                (x * 0.59, 0.02, -0.4),
                (x, -0.257, -0.91),
                (x * 1.35, -0.71 + abs(x), -1.68 + x * x),
            ]
            lock(tail, path, 0.137, GOLD if i % 2 else EMBER, (0, 1, 0))
            lock(tail, [(x, y + 0.047, z) for x, y, z in path], 0.054, WINE, (0, 1, 0))
    if drake:
        head.points = [(x * 1.24, y * 1.27, z * 1.11) for x, y, z in head.points]
    return {"body": body, "head": head, "tail": tail, **wings}


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mat = bpy.data.materials.new("Bestiary")
    mat.use_nodes = True
    for name, parts in [
        ("wolf", quadruped(False)),
        ("bird", flight(False)),
        ("boar", quadruped(True)),
        ("drake", flight(True)),
    ]:
        for part, mesh in parts.items():
            mesh.finish(name + "_" + part, mat)
    export("Bestiary", export_animations=False)


if __name__ == "__main__":
    build()
