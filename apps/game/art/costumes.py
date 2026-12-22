"""Class-specific contours and embroidery. Coordinates in the rest pose."""

from math import cos, pi, sin, tau

from travelers import BRASS, GOLD, INK, IVORY, LEATHER, LIGHT, STEEL, Sculpt, tint

SILVER = (0.69, 0.77, 0.83)
JADE = (0.07, 0.72, 0.57)


def blade(s, path, r, color, axis=(0, 0, 1)):
    s.sweep(
        path,
        [r * 0.17, r, r * 0.7, 0.0001],
        lambda t, a: tint(color, 0.8 + 0.23 * cos(2 * a) + 0.16 * t),
        12,
        7,
        0.35,
        axis,
    )


def fillet(s, path, r, color=GOLD):
    s.sweep(path, [r * 0.55, r, r, r * 0.55], color, 15, 6)


def setting(s, p, r, c):
    x, y, z = p
    for k, d, hue in [
        (1.28, 0, INK),
        (1.15, 0.19, GOLD),
        (0.91, 0.4, BRASS),
        (0.76, 0.53, c),
    ]:
        s.oval((x, y, z + d * r), (k * r, k * r * 1.27, r * 0.44), hue, 12, 7)
    s.oval(
        (x - 0.23 * r, y + 0.39 * r, z + 0.934 * r),
        (0.13 * r, 0.19 * r, 0.041 * r),
        IVORY,
        8,
        4,
    )


def crown(s, style, c):
    if style == "wizard":

        def brim(t, a):
            r = 0.171 + 0.295 * t
            return (
                r * sin(a),
                2.409 + 0.068 * sin(2 * a) * t + 0.032 * t * t,
                r * cos(a),
            )

        s.surface(brim, 7, 48, lambda t, a: tint(INK, 1.56 + 0.3 * cos(8 * a)))
        for k in (0.92, 1.0):
            s.sweep(
                [brim(k, i * tau / 32) for i in range(33)],
                [0.008, 0.009],
                GOLD,
                54,
                6,
                axis=(0, 1, 0),
            )
        s.sweep(
            [
                (0, 2.394, 0),
                (0, 2.54, -0.01),
                (0.056, 2.705, -0.04),
                (0.175, 2.819, -0.15),
                (0.332, 2.762, -0.28),
            ],
            [0.227, 0.201, 0.142, 0.077, 0.0001],
            tint(c, 0.42),
            28,
            26,
        )
        for h in (2.43, 2.476):
            s.sweep([(0, h, 0), (0, h + 0.017, 0)], [0.227, 0.224], BRASS, 3, 32)
        setting(s, (0, 2.457, 0.221), 0.042, c)
    elif style == "guardian":
        s.oval((0, 2.436, -0.032), (0.208, 0.161, 0.216), STEEL, 28, 13)
        for side in (-1, 1):
            s.sweep(
                [
                    (side * 0.132, 2.396, 0),
                    (side * 0.312, 2.458, -0.008),
                    (side * 0.39, 2.595, -0.077),
                    (side * 0.361, 2.754, -0.148),
                ],
                [0.108, 0.085, 0.048, 0.0001],
                lambda t, a: tint(LIGHT, 0.57 + 0.35 * t + 0.098 * sin(91 * t)),
                36,
                12,
            )
            for j in range(4):
                blade(
                    s,
                    [
                        (side * 0.016, 2.31, 0.191),
                        (side * 0.103, 2.376 + j * 0.029, 0.185),
                        (side * 0.215, 2.428 + j * 0.032, 0.061),
                    ],
                    0.03,
                    GOLD if j % 2 else STEEL,
                )
            blade(
                s,
                [
                    (side * 0.149, 2.401, 0.124),
                    (side * 0.179, 2.253, 0.079),
                    (side * 0.128, 2.095, 0.134),
                ],
                0.051,
                SILVER,
            )
        setting(s, (0, 2.384, 0.207), 0.047, c)
    elif style == "warrior":
        for side in (-1, 1):
            for i in range(4):
                blade(
                    s,
                    [
                        (side * 0.021, 2.325, 0.192),
                        (side * 0.147, 2.367 + 0.028 * i, 0.146),
                        (side * (0.208 + 0.023 * i), 2.605 - 0.046 * i, -0.042),
                    ],
                    0.026,
                    BRASS if i % 2 else GOLD,
                )
        setting(s, (0, 2.349, 0.188), 0.036, c)
    elif style == "priest":
        for radius in (0.314, 0.344):
            s.sweep(
                [
                    (
                        radius * sin(i * tau / 36),
                        2.352 + radius * cos(i * tau / 36),
                        -0.21,
                    )
                    for i in range(37)
                ],
                [0.008, 0.009],
                GOLD,
                52,
                7,
            )
        for i in range(-6, 7):
            a = i * 0.246
            blade(
                s,
                [
                    (r * sin(a), 2.352 + r * cos(a), -0.207)
                    for r in (0.291, 0.348, 0.428 if i % 2 else 0.481)
                ],
                0.022,
                LIGHT,
            )
    elif style == "magician":
        for i in range(-4, 5):
            x = 0.046 * i
            y = 2.402 - 0.015 * abs(i)
            z = 0.19 - 0.031 * abs(i)
            for k in (1.0, 0.62):
                blade(
                    s,
                    [
                        (x * 0.87, y - 0.064, z),
                        (x * 1.24, y + 0.092, z + 0.021 * (1 - k)),
                        (x * 1.66, y + 0.187 + 0.072 * cos(i * 2.8), z - 0.04),
                    ],
                    0.04 * k,
                    GOLD if k == 1 else c,
                )
        setting(s, (0, 2.352, 0.19), 0.034, c)
    elif style == "archer":
        for i in range(5):
            blade(
                s,
                [
                    (0.128, 2.267, 0.042),
                    (0.219, 2.38, 0.024 - i * 0.014),
                    (0.249 + 0.017 * i, 2.633 - i * 0.048, -0.098 - i * 0.032),
                ],
                0.024,
                c if i % 2 else LIGHT,
            )
        setting(s, (0.171, 2.318, 0.093), 0.022, JADE)
    elif style == "thief":
        for side in (-1, 1):
            for i in range(4):
                fillet(
                    s,
                    [
                        (0, 2.426 + 0.024 * i, 0.204),
                        (side * 0.105, 2.398 + 0.027 * i, 0.184),
                        (side * 0.206, 2.319 + 0.013 * i, 0.091),
                    ],
                    0.006,
                    BRASS if i % 2 else INK,
                )


def tailoring(s, style, c):
    heavy = style in ("warrior", "guardian")
    archer = style == "archer"
    # Turn the neckline in towards the neck. Each outfit covers the seam
    # between the animated body and the detachable head.
    if style in ("soldier", "guardian", "archer", "magician", "priest"):
        height = {
            "soldier": 0.17,
            "guardian": 0.205,
            "archer": 0.187,
            "magician": 0.209,
            "priest": 0.163,
        }[style]
        shade = {
            "soldier": tint(c, 0.54),
            "guardian": STEEL,
            "archer": tint(c, 0.65),
            "magician": tint(c, 0.42),
            "priest": IVORY,
        }[style]

        def collar(t, a):
            front = max(0.0, cos(a))
            r = 0.368 - 0.237 * t + 0.014 * sin(4 * pi * t + sin(a))
            y = 1.883 + height * t - (0.113 if archer else 0.139) * (1 - t) * front**3
            return r * sin(a), y + 0.013 * cos(3 * a + t), (r * 0.85 + 0.037) * cos(a)

        s.surface(
            collar,
            16,
            36,
            lambda t, a: tint(shade, 0.94 + 0.088 * sin(4 * pi * t + sin(a))),
        )
        for h in (0.018, 0.9, 0.986):
            s.sweep(
                [collar(h, j * tau / 36) for j in range(37)],
                [0.006, 0.007],
                BRASS if h == 0.9 else GOLD,
                48,
                6,
                axis=(0, 1, 0),
            )
        if style in ("guardian", "priest", "magician"):
            for side in (-1, 1):
                for i in range(5):
                    x = side * (0.09 + 0.043 * i)
                    blade(
                        s,
                        [
                            (0, 1.798, 0.345),
                            (x, 1.852, 0.319 - 0.013 * i),
                            (x * 1.17, 2.031 - 0.033 * i, 0.188),
                        ],
                        0.022,
                        BRASS if i % 2 else LIGHT,
                    )
            setting(s, (0, 1.822, 0.329), 0.047, c)
    if style in ("warrior", "guardian", "soldier", "archer", "thief"):
        metal = STEEL if heavy else LEATHER if archer else INK
        for k in range(4):

            def shell(t, a, k=k):
                front = max(0.0, cos(a))
                r = 0.355 - 0.024 * k - 0.042 * t
                return (
                    r * sin(a),
                    1.903 - 0.119 * k - 0.208 * (1 - t) - front**4 * 0.112,
                    (r * 0.91 + 0.022) * cos(a),
                )

            s.surface(
                shell,
                7,
                32,
                lambda t, a, k=k: tint(
                    metal, 1.28 - 0.09 * k + 0.18 * cos(8 * a) - 0.21 * t
                ),
            )
            for side in (-1, 1):
                s.sweep(
                    [shell(0.025, side * pi * j / 16) for j in range(17)],
                    [0.008, 0.011, 0.009],
                    GOLD if heavy else BRASS,
                    26,
                    6,
                    axis=(0, 1, 0),
                )
        if style == "guardian":
            for side in (-1, 1):
                for i in range(4):
                    x = side * (0.086 + 0.047 * i)
                    fillet(
                        s,
                        [
                            (x * 1.31, 1.847, 0.276 - 0.021 * i),
                            (x, 1.627, 0.357 - 0.022 * i),
                            (x * 0.85, 1.486, 0.328 - 0.014 * i),
                            (0, 1.302 + 0.036 * i, 0.265),
                        ],
                        0.009,
                        GOLD,
                    )
            setting(s, (0, 1.568, 0.351), 0.041, c)
        elif heavy:
            for side in (-1, 1):
                for i in range(5):
                    blade(
                        s,
                        [
                            (0, 1.583, 0.358),
                            (side * 0.12, 1.604 + 0.046 * i, 0.348),
                            (side * (0.308 - i * 0.016), 1.721 + 0.059 * i, 0.21),
                        ],
                        0.024,
                        GOLD if i % 2 else SILVER,
                    )
            setting(s, (0, 1.641, 0.355), 0.062, c)
        if style in ("soldier", "archer", "thief"):
            for side in (-1, 1) if style == "thief" else (1,):

                def strap(t, side=side):
                    return (
                        side * (-0.303 + 0.584 * t),
                        1.984 - 0.65 * t,
                        0.238
                        + 0.133 * sin(pi * t)
                        - 0.237 * (1 - t) ** 11
                        - 0.178 * t**10,
                    )

                s.sweep(
                    [strap(t / 10) for t in range(11)],
                    [0.046, 0.058, 0.052],
                    tint(LEATHER, 1.6),
                    24,
                    8,
                    0.27,
                )
                for i in range(9):
                    x, y, z = strap(0.12 + i * 0.092)
                    if style == "soldier":
                        for a, b, r, hue in [
                            (-0.073, 0.069, 0.022, BRASS),
                            (0.034, 0.092, 0.016, GOLD),
                            (-0.079, -0.056, 0.024, STEEL),
                        ]:
                            s.sweep(
                                [
                                    (x + a, y + a * 0.64, z + 0.025),
                                    (x + b, y + b * 0.64, z + 0.025),
                                ],
                                [r, r * 0.89],
                                hue,
                                4,
                                9,
                            )
                    else:
                        s.oval((x, y, z + 0.014), (0.013, 0.013, 0.009), GOLD, 8, 5)
        if archer:
            s.sweep(
                [(-0.22, 1.145, -0.321), (0.268, 2.03, -0.306)],
                [0.061, 0.113],
                LEATHER,
                14,
                16,
            )
            for i in range(6):
                x = 0.223 + i * 0.024
                top = 2.416 + 0.078 * sin(i * 2)
                s.sweep(
                    [(x - 0.063, 1.908, -0.312), (x + 0.171, top, -0.329)],
                    [0.011, 0.009],
                    BRASS,
                    4,
                    7,
                )
                blade(
                    s,
                    [
                        (x + 0.079, top - 0.164, -0.326),
                        (x + 0.133, top - 0.07, -0.324),
                        (x + 0.197, top, -0.324),
                    ],
                    0.03,
                    IVORY if i % 2 else c,
                )
        return
    # Fitted brocade, shoulder fans and necklaces for the cloth outfits.
    cloth = IVORY if style == "priest" else tint(c, 0.56)

    def tunic(t, a):
        r = 0.268 + 0.119 * sin(t * 2.72)
        r -= 0.186 * t**14
        return r * sin(a), 1.24 + 0.757 * t, (r * 0.86 + 0.01) * cos(a)

    s.surface(
        tunic, 19, 38, lambda t, a: tint(cloth, 0.92 + 0.092 * cos(a * 18 + t * 5))
    )
    for side in (-1, 1):
        for i in range(3):
            s.sweep(
                [
                    tunic(j / 18, side * (0.09 + 0.12 * i + 0.38 * sin(j * pi / 18)))
                    for j in range(19)
                ],
                [0.004, 0.008, 0.005],
                LIGHT if i == 1 else BRASS,
                28,
                6,
            )
        for i in range(6):
            if style == "priest":
                path = [
                    (side * 0.18, 1.903, 0.131),
                    (side * 0.403, 1.934, 0.163 - i * 0.042),
                    (side * (0.638 - 0.04 * i), 2.245 - 0.122 * i, 0.055 - i * 0.054),
                ]
                blade(s, path, 0.087, IVORY)
                fillet(s, [(x, y, z + 0.021) for x, y, z in path], 0.009, GOLD)
            elif style == "magician":
                blade(
                    s,
                    [
                        (side * 0.185, 1.913, 0.162),
                        (side * 0.358, 2.003, 0.16 - i * 0.066),
                        (
                            side * (0.49 + 0.05 * sin(i)),
                            2.31 - i * 0.054,
                            -0.03 - i * 0.032,
                        ),
                    ],
                    0.074,
                    c if i % 2 else STEEL,
                )
            elif style == "idoll":
                blade(
                    s,
                    [
                        (side * 0.225, 1.93, 0.128),
                        (side * 0.467, 1.984, 0.142 - i * 0.045),
                        (side * 0.393, 1.79 - 0.019 * i, 0.134 - i * 0.04),
                    ],
                    0.077,
                    c if i % 2 else LIGHT,
                )
            else:
                blade(
                    s,
                    [
                        (side * 0.146, 1.97, 0.086),
                        (side * 0.361, 1.956, 0.176 - i * 0.061),
                        (side * 0.519, 1.68 + 0.02 * i, 0.144 - i * 0.059),
                    ],
                    0.065,
                    tint(SILVER, 0.68 + i * 0.062),
                )
        for j in range(3):
            path = [
                (0, 1.58 - 0.063 * j, 0.363),
                (side * 0.164, 1.631 - 0.06 * j, 0.336),
                (side * 0.292, 1.796 - 0.031 * j, 0.244),
                (side * 0.335, 1.922, 0.116),
            ]
            fillet(s, path, 0.006, LIGHT)
    setting(s, (0, 1.525, 0.354), 0.041, c)


def belt(style, c):
    s = Sculpt()
    robe = style in ("priest", "wizard", "magician", "idoll")

    def band(t, a):
        return (
            0.325 * sin(a),
            1.168 + t * 0.137 + 0.034 * sin(a),
            -0.03 + 0.281 * cos(a),
        )

    s.surface(band, 5, 36, LEATHER)
    for h in (0.06, 0.94):
        s.sweep(
            [band(h, i * tau / 32) for i in range(33)],
            [0.009, 0.01],
            GOLD,
            48,
            6,
            axis=(0, 1, 0),
        )
    setting(s, (0, 1.234, 0.251), 0.056, c)
    if robe or style in ("guardian", "warrior", "thief"):
        length = {
            "priest": 0.94,
            "wizard": 0.839,
            "magician": 0.711,
            "idoll": 0.537,
            "thief": 0.53,
            "guardian": 0.605,
        }.get(style, 0.394)
        for i in range(12):
            if style == "thief" and i not in (2, 3, 4, 5, 6, 7):
                continue
            a = i * tau / 12

            def flap(t, b, a=a, i=i):
                angle = a + 0.293 * sin(b) + 0.069 * (1 - t) * sin(2 * a)
                r = 0.294 + 0.186 * (1 - t) + 0.018 * sin(5 * t + i) + 0.017 * cos(b)
                if style in ("wizard", "magician"):
                    r += 0.084 * sin(pi * t)
                if style == "priest":
                    r += 0.062 * (1 - t)
                y = 1.199 - length * (1 - t) * (
                    0.81 + 0.12 * cos(i * pi) + 0.09 * cos(b * 2)
                )
                if style == "wizard":
                    y -= (
                        length
                        * (1 - t)
                        * (0.137 - 0.12 * cos(i * pi) - 0.096 * cos(b * 2))
                    )
                if style in ("magician", "idoll"):
                    y += length * (1 - t) * (0.245 * cos(a) + 0.126 * sin(a))
                return (r + 0.036) * sin(angle), y, -0.047 + r * cos(angle)

            hue = (
                tint(c, 0.44 if i % 2 else 0.78)
                if robe
                else STEEL
                if i % 2
                else tint(c, 0.56)
            )
            s.surface(
                flap,
                11,
                10,
                lambda t, a, hue=hue: tint(
                    hue, 0.81 + 0.18 * cos(4 * a) + 0.09 * sin(6 * t)
                ),
            )
            s.sweep(
                [flap(0.03, j * pi / 10 - pi / 2) for j in range(11)],
                [0.006, 0.011, 0.006],
                GOLD,
                13,
                5,
                axis=(0, 1, 0),
            )
            s.sweep(
                [flap(j / 8, pi / 2) for j in range(9)],
                [0.009, 0.007, 0.003],
                BRASS,
                11,
                5,
            )
    for side in (-1, 1):
        for i in range(3):
            x = side * (0.107 + 0.069 * i)
            z = 0.249 - 0.033 * i
            if not robe and (style in ("archer", "soldier") or i == 2):
                s.oval((x, 1.16, z), (0.057, 0.101, 0.041), tint(LEATHER, 1.17), 10, 6)
                s.oval(
                    (x, 1.19, z + 0.009),
                    (0.059, 0.039, 0.054),
                    BRASS if i == 1 else LEATHER,
                    10,
                    6,
                )
            s.oval(
                (
                    x,
                    1.196,
                    z
                    + (
                        0.059
                        if not robe and (style in ("archer", "soldier") or i == 2)
                        else 0.0
                    ),
                ),
                (0.011, 0.011, 0.008),
                GOLD,
                8,
                4,
            )
    return s


def boot(side):
    s = Sculpt()
    x = side * 0.222
    for y, r, shade in [(0.029, 0.036, INK), (0.069, 0.06, LEATHER)]:
        s.oval((x, y, 0.103), (0.098, r, 0.205), shade, 18, 8)
    s.sweep(
        [(x, 0.081, 0.133), (x, 0.074, 0.207), (x, 0.062, 0.265), (x, 0.041, 0.33)],
        [0.083, 0.097, 0.069, 0.001],
        STEEL,
        14,
        12,
        0.62,
        (0, 1, 0),
    )
    for i in range(3):
        z = 0.148 - i * 0.042
        fillet(
            s,
            [
                (x - 0.094, 0.043, z),
                (x - 0.068, 0.107, z),
                (x, 0.14, z),
                (x + 0.068, 0.107, z),
                (x + 0.094, 0.043, z),
            ],
            0.008,
            BRASS,
        )
    return s
