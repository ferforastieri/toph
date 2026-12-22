"""Toph's illustrated warrior. Coordinates are right, up and forward in Warrior.blend."""

from math import cos, exp, pi, sin, tau

import bpy
from mathutils import Vector
from travelers import ART, CLIENT, Sculpt, export, interpolate, tint
from warrior_face import paint_face


def rgb(code):
    return tuple(v / 255 for v in bytes.fromhex(code))


INK = rgb("151626")
CLOTH = rgb("252c42")
BLUE = rgb("234155")
TEAL = rgb("136163")
JADE = rgb("28cdac")
MINT = rgb("b4ffe6")
GOLD = rgb("e2ab53")
BRASS = rgb("996135")
LIGHT = rgb("ffe6a1")
BONE = rgb("f2e6ca")
STEEL = rgb("71819a")
EDGE = rgb("becfdb")
RED = rgb("c53230")
WINE = rgb("711d32")
LEATHER = rgb("593339")


class Skin(Sculpt):
    """Join the pieces into a single skinned mesh with named sections in bind space."""

    def __init__(self):
        super().__init__()
        self.sections = []
        self.coat = []

    def bind(self, joint):
        self.sections.append((joint, len(self.points)))

    def save(self, name, rig):
        self.finish(name, bpy.data.materials.new(name))
        obj = bpy.data.objects[name]
        for i, (joint, start) in enumerate(self.sections):
            end = (
                self.sections[i + 1][1]
                if i + 1 < len(self.sections)
                else len(self.points)
            )
            if joint not in rig.data.bones:
                raise ValueError(joint)
            group = obj.vertex_groups.get(joint) or obj.vertex_groups.new(name=joint)
            group.add(list(range(start, end)), 1.0, "REPLACE")
        # The hem follows the stride, while the waistband stays under the belt.
        for side, start, end in self.coat:
            leg = obj.vertex_groups["UpperLeg." + side]
            for i in range(start, end):
                weight = min(1.0, max(0.0, (self.points[i][2] - 0.922) / 0.22))
                if weight:
                    obj.vertex_groups["Hips"].add([i], weight, "REPLACE")
                    leg.add([i], 1.0 - weight, "REPLACE")
        obj.parent = rig
        obj.modifiers.new("Armature", "ARMATURE").object = rig
        return obj.data

    def line(self, path, r, c, axis=(0, 0, 1)):
        self.sweep(path, [r, r], c, max(4, len(path) - 1), 5, axis=axis)

    def rim(self, fn, t, r, c, axis=(0, 1, 0), count=32):
        self.line([fn(t, tau * j / count) for j in range(count + 1)], r, c, axis)

    def pin(self, center, r):
        x, y, z = center
        for depth, size, c in [
            (0, 1.0, INK),
            (0.09, 0.91, GOLD),
            (0.19, 0.75, BRASS),
            (0.24, 0.66, TEAL),
            (0.29, 0.55, JADE),
        ]:
            self.oval((x, y, z + r * depth), (size * r, size * r, 0.27 * r), c, 16, 5)
        self.oval(
            (x - 0.17 * r, y + 0.19 * r, z + 0.53 * r),
            (0.11 * r, 0.15 * r, 0.04 * r),
            MINT,
            8,
            4,
        )

    def plaque(self, outline, peak, c, edge=GOLD):
        """Fold a convex outline to a raised ridge with a hand-bevelled edge."""
        p = Vector(peak)
        path = [Vector(x) for x in outline]
        n = len(path)
        start = len(self.points)
        for f, color in [
            (0, INK),
            (0.064, edge),
            (0.127, edge),
            (0.154, tint(c, 0.66)),
            (0.23, c),
            (1.0, tint(c, 1.18)),
        ]:
            for i, v in enumerate(path):
                x, y, z = v.lerp(p, f)
                self.points.append((x, -z, y))
                self.colors.append(color)
                if f > 0:
                    a = start + i
                    b = start + (i + 1) % n
                    self.faces.append((a - n, b - n, b, a))
            start += n


def head(rig):
    face = Skin()
    face.bind("Head")
    # Front plane, jaw angle, temples, skull. The eyes sit on a shallow arc.
    profile = [
        (2.063, 0.006, 0.113, 0.104),
        (2.077, 0.045, 0.149, 0.058),
        (2.107, 0.091, 0.158, 0.01),
        (2.148, 0.131, 0.16, -0.071),
        (2.196, 0.15, 0.163, -0.117),
        (2.228, 0.157, 0.166, -0.139),
        (2.256, 0.16, 0.164, -0.151),
        (2.282, 0.161, 0.173, -0.155),
        (2.334, 0.163, 0.173, -0.158),
        (2.39, 0.15, 0.157, -0.154),
        (2.434, 0.12, 0.126, -0.123),
        (2.467, 0.073, 0.075, -0.082),
        (2.48, 0.001, 0.003, -0.002),
    ]

    def contour(t, a):
        y, w, front, back = interpolate(profile, t)
        x = w * sin(a)
        z = (front + back) / 2 + (front - back) / 2 * cos(a)
        if cos(a) > 0:
            z += 0.029 * sin(a) ** 2 * cos(a)
            z += 0.052 * exp(-(((y - 2.184) / 0.023) ** 2) - (x / 0.018) ** 2)
            z += 0.018 * exp(-(((y - 2.214) / 0.046) ** 2) - (x / 0.012) ** 2)
            z += 0.008 * exp(-(((y - 2.139) / 0.017) ** 2) - (x / 0.032) ** 2)
            z -= 0.004 * exp(
                -(((y - 2.244) / 0.018) ** 2) - ((abs(x) - 0.065) / 0.029) ** 2
            )
        return x, y, z

    face.surface(contour, 40, 64, (1.0, 1.0, 1.0))
    mesh = face.save("Portrait", rig)
    layer = mesh.uv_layers.new()
    for loop in mesh.loops:
        x, z, y = mesh.vertices[loop.vertex_index].co
        layer.data[loop.index].uv = (
            (0.5 + x / 0.48, (y - 2.02) / 0.48) if z < -0.045 else (0.12, 0.47)
        )


def hair(s):
    s.bind("Head")
    brown = rgb("492431")
    auburn = rgb("793935")
    for sign in (-1, 1):
        x = sign * 0.158
        s.oval((x, 2.194, 0.002), (0.036, 0.057, 0.027), rgb("edaa7c"))
        s.oval((x + sign * 0.006, 2.196, 0.019), (0.022, 0.036, 0.012), rgb("b66150"))
        if sign == 1:
            s.oval((x, 2.153, 0.031), (0.01, 0.012, 0.009), LIGHT, 10, 5)
            s.sweep(
                [
                    (x, 2.144, 0.032),
                    (x + 0.004, 2.106, 0.032),
                    (x + 0.006, 2.072, 0.033),
                ],
                [0.002, 0.013, 0.001],
                JADE,
                6,
                6,
            )

    def crown(t, a):
        u = (1.0 - t) * (
            0.041 + 1.51 - 0.77 * max(0, cos(a)) ** 2 + 0.85 * max(0, -cos(a))
        )
        return (
            0.183 * sin(a) * sin(u),
            2.276 + 0.239 * cos(u),
            -0.015 + 0.209 * cos(a) * sin(u),
        )

    s.surface(crown, 13, 40, brown)

    def lock(path, width, color=brown, axis=(0, 0, 1)):
        # A ridge, a lit facet and a thin warm edge on each swept lock.
        def glaze(t, a):
            edge = max(0.0, sin(a)) ** 6
            band = exp(-(((t - 0.48 - 0.054 * cos(a * 3)) / 0.082) ** 2))
            return tint(
                color, 0.65 + 0.39 * max(0.0, cos(a)) + 0.35 * edge + 0.53 * band
            )

        s.sweep(
            path, [width * 0.49, width, width * 0.56, 0.0002], glaze, 12, 8, 0.53, axis
        )

    for i in range(15):
        a = 1.03 + i * 0.303
        side = 1 if sin(a) > 0 else -1
        path = [crown(0.65, a), crown(0.39, a), crown(0.094, a)]
        x, y, z = path[-1]
        path.append((x * 1.13 + side * 0.01, y - 0.113 - 0.037 * sin(4 * a), z - 0.08))
        lock(path, 0.064, auburn if i % 3 == 0 else brown, (sin(a), 0, cos(a)))
        # Sweep from the crown to the nape with the tips below their roots.
        # Keep the tangent off the radial axis so the ribbon never folds back.
        turn = 0.13 * cos(2 * a)
        lock(
            [
                (0.031 * sin(a), 2.502, 0.036 * cos(a) - 0.012),
                (0.148 * sin(a), 2.444, 0.17 * cos(a) - 0.018),
                (0.197 * sin(a + turn), 2.326, 0.24 * cos(a + turn) - 0.025),
                (
                    0.243 * sin(a + turn * 2),
                    2.21 + 0.051 * cos(5 * a),
                    0.271 * cos(a + turn * 2) - 0.062,
                ),
            ],
            0.066,
            auburn if i % 3 else brown,
            (sin(a), 0, cos(a)),
        )
    # The part is off-centre; the fringe follows the brow and leaves both eyes clear.
    bangs = [
        (
            [
                (-0.043, 2.452, 0.114),
                (-0.118, 2.412, 0.147),
                (-0.164, 2.286, 0.08),
                (-0.145, 2.179, 0.068),
            ],
            0.043,
            brown,
        ),
        (
            [
                (-0.032, 2.461, 0.123),
                (-0.117, 2.414, 0.167),
                (-0.159, 2.352, 0.12),
                (-0.213, 2.347, 0.047),
            ],
            0.06,
            auburn,
        ),
        (
            [
                (-0.045, 2.468, 0.129),
                (-0.036, 2.399, 0.205),
                (-0.092, 2.34, 0.17),
                (-0.131, 2.264, 0.102),
            ],
            0.052,
            brown,
        ),
        (
            [
                (-0.079, 2.459, 0.114),
                (-0.029, 2.438, 0.188),
                (-0.034, 2.332, 0.198),
                (-0.079, 2.289, 0.168),
            ],
            0.041,
            auburn,
        ),
        (
            [
                (-0.055, 2.462, 0.114),
                (0.078, 2.437, 0.178),
                (0.151, 2.333, 0.104),
                (0.15, 2.157, 0.071),
            ],
            0.058,
            brown,
        ),
        (
            [
                (-0.057, 2.468, 0.116),
                (0.073, 2.477, 0.175),
                (0.166, 2.392, 0.121),
                (0.226, 2.368, 0.014),
            ],
            0.069,
            auburn,
        ),
        (
            [
                (-0.063, 2.47, 0.109),
                (0.052, 2.446, 0.201),
                (0.123, 2.358, 0.152),
                (0.105, 2.284, 0.142),
            ],
            0.056,
            auburn,
        ),
        (
            [
                (-0.058, 2.476, 0.111),
                (0.017, 2.406, 0.214),
                (0.042, 2.321, 0.192),
                (0.019, 2.253, 0.178),
            ],
            0.049,
            brown,
        ),
        (
            [
                (-0.04, 2.436, 0.167),
                (0.017, 2.46, 0.22),
                (0.068, 2.371, 0.201),
                (0.065, 2.318, 0.182),
            ],
            0.028,
            auburn,
        ),
        (
            [
                (-0.037, 2.472, 0.151),
                (-0.108, 2.496, 0.123),
                (-0.176, 2.447, 0.084),
                (-0.23, 2.45, -0.004),
            ],
            0.045,
            brown,
        ),
        (
            [
                (-0.064, 2.461, 0.15),
                (0.012, 2.519, 0.113),
                (0.11, 2.51, 0.04),
                (0.184, 2.537, -0.099),
            ],
            0.055,
            auburn,
        ),
        (
            [
                (-0.078, 2.462, 0.144),
                (-0.08, 2.521, 0.098),
                (-0.028, 2.542, 0.028),
                (0.075, 2.589, -0.074),
            ],
            0.052,
            brown,
        ),
        (
            [
                (-0.065, 2.47, 0.15),
                (-0.117, 2.514, 0.046),
                (-0.169, 2.509, -0.037),
                (-0.196, 2.542, -0.132),
            ],
            0.038,
            auburn,
        ),
    ]
    for path, r, c in bangs:
        lock(path, r, c)


def chest(s):
    s.bind("Neck")
    s.oval((0, 2.032, 0.008), (0.101, 0.163, 0.095), rgb("db9367"))
    s.bind("Abdomen")
    s.oval((0, 1.38, -0.023), (0.259, 0.335, 0.194), CLOTH, 24, 12)
    s.bind("Torso")
    rings = [
        (1.355, 0.235, 0.172),
        (1.467, 0.275, 0.203),
        (1.705, 0.365, 0.242),
        (1.837, 0.378, 0.219),
        (1.91, 0.327, 0.168),
        (1.982, 0.141, 0.127),
    ]

    def shell(t, a):
        y, w, d = interpolate(rings, t)
        front = max(0.0, cos(a))
        return (
            w * sin(a),
            y - 0.132 * (1.0 - t) * front**5,
            -0.016 + d * cos(a) + 0.048 * front**21,
        )

    s.surface(
        shell, 16, 44, lambda t, a: tint(BLUE, 0.84 + 0.27 * t + 0.14 * cos(a * 6))
    )
    for i in range(3):

        def tier(t, a, i=i):
            x, y, z = shell(0.105 * i + 0.151 * t, a)
            return x * 1.027, y + 0.035 * sin(a) ** 2, z * 1.082

        s.surface(tier, 4, 32, lambda t, a: tint(CLOTH, 0.76 + 0.58 * t))
        s.rim(tier, 0.02, 0.006, GOLD if i == 0 else STEEL)
    # Split ivory cuirass with a dark keel and rays radiating from the brooch.
    for d in (-1, 1):

        def plate(t, a, d=d):
            f = 0.5 + 0.5 * sin(a)
            u = 0.024 + f * (1.62 - 0.43 * t)
            h = 0.268 + 0.19 * f + 0.493 * t - 0.031 * f * t
            x, y, z = shell(h, u * d)
            return x * 1.064, y, z * 1.074 + 0.012 + 0.006 * cos(a)

        s.surface(
            plate, 10, 44, lambda t, a: tint(BONE, 0.78 + 0.23 * t + 0.054 * cos(3 * a))
        )
        for h in (0.01, 0.99):
            s.line([plate(h, -pi / 2 + pi * i / 20) for i in range(21)], 0.009, GOLD)
        for k in range(3):
            path = []
            for i in range(9):
                f = i / 8
                x, y, z = plate(0.12 + k * 0.22 + 0.32 * f, -1.35 + 1.75 * f - 0.14 * k)
                path.append((x * 1.025, y, z + 0.012))
            s.sweep(
                path,
                [0.002, 0.019, 0.009, 0.001],
                GOLD if k == 2 else BLUE,
                10,
                6,
                0.37,
            )
    s.plaque(
        [
            (0, 1.439, 0.242),
            (0.083, 1.69, 0.269),
            (0.055, 1.827, 0.249),
            (0, 1.85, 0.257),
            (-0.055, 1.827, 0.249),
            (-0.083, 1.69, 0.269),
        ],
        (0, 1.703, 0.292),
        TEAL,
    )
    for side in (-1, 1):
        # Furthest arm carries the larger three-part pauldron.
        for i in range(3 if side > 0 else 2):

            def wing(t, a, side=side, i=i):
                angle = 0.001 + (1.0 - t) * 1.57
                r = (0.217 if side > 0 else 0.171) + i * 0.022
                out = sin(a) * sin(angle)
                return (
                    side * (0.36 + 0.018 * i + r * out),
                    1.872
                    - 0.083 * i
                    + 0.188 * cos(angle)
                    + 0.106 * max(0, out) ** 5
                    - 0.052 * (sin(angle) * cos(a)) ** 2,
                    -0.022 + r * sin(angle) * cos(a),
                )

            s.surface(
                wing,
                8,
                28,
                lambda t, a, i=i: tint([BONE, BLUE, STEEL][i], 0.75 + 0.27 * t),
            )
            s.rim(wing, 0.01, 0.01, GOLD)
            if i == 0:
                s.rim(wing, 0.113, 0.004, BRASS)
        if side == 1:
            for j in range(3):
                path = [
                    (0.295, 1.929, 0.152 - j * 0.033),
                    (0.405, 2.055, 0.118 - j * 0.047),
                    (0.557, 2.083, 0.046 - j * 0.059),
                    (0.702 - 0.04 * j, 2.184 - 0.081 * j, -0.062 - j * 0.051),
                ]
                s.sweep(path, [0.014, 0.043, 0.034, 0.0002], BLUE, 11, 7, 0.61)
                s.sweep(
                    [(x, y + 0.02, z + 0.014) for x, y, z in path],
                    [0.009, 0.021, 0.013, 0.0001],
                    GOLD,
                    11,
                    6,
                    0.45,
                )
            s.pin((0.412, 1.9, 0.202), 0.047)
    # Wrap the collar in folded diagonal bands and close it at one shoulder.
    for j in range(3):

        def scarf(t, a, j=j):
            r = (
                0.294
                - 0.06 * j
                - 0.048 * t
                + 0.014 * sin(3 * a + j)
                + 0.016 * sin(pi * t)
            )
            return (
                r * sin(a),
                1.839
                + 0.064 * j
                + 0.114 * t
                + 0.043 * sin(a + 0.86 * j)
                - 0.072 * max(0.0, cos(a)) ** 4,
                (0.066 + 0.76 * r) * cos(a),
            )

        s.surface(
            scarf,
            7,
            40,
            lambda t, a: tint(
                RED, 0.64 + 0.38 * sin(t * pi * 0.83) + 0.092 * cos(5 * a)
            ),
        )
        s.rim(scarf, 0.01, 0.006, WINE)
    s.pin((-0.184, 1.817, 0.243), 0.066)
    for j in range(12):
        a = j * pi / 6
        s.sweep(
            [
                (-0.184 + r * sin(a), 1.817 + r * cos(a), 0.264)
                for r in (0.039, 0.054, 0.099 if j % 3 == 0 else 0.07)
            ],
            [0.002, 0.008, 0.0001],
            LIGHT,
            4,
            5,
            0.45,
        )


def waist(s):
    s.bind("Hips")
    s.oval((0, 1.119, -0.034), (0.314, 0.219, 0.213), CLOTH, 20, 9)
    for i in range(2):

        def belt(t, a, i=i):
            r = 0.294 + 0.027 * i + 0.006 * cos(a * 4)
            return (
                r * sin(a),
                1.227 - 0.083 * i + 0.091 * t + (0.067 - 0.123 * i) * sin(a),
                -0.008 + (0.036 + 0.676 * r) * cos(a),
            )

        s.surface(belt, 3, 32, LEATHER if i else WINE)
        for h in (0.05, 0.95):
            s.rim(belt, h, 0.005, BRASS)
    s.plaque(
        [
            (0, 1.115, 0.262),
            (0.096, 1.203, 0.253),
            (0, 1.292, 0.261),
            (-0.096, 1.203, 0.253),
        ],
        (0, 1.203, 0.285),
        GOLD,
        BRASS,
    )
    s.pin((0, 1.203, 0.283), 0.046)
    for d in (-1, 1):
        for i in range(3):
            x = d * (0.15 + 0.045 * i)
            s.oval(
                (x, 1.197 - 0.052 * x / 0.25, 0.226 - 0.081 * i / 3),
                (0.008, 0.008, 0.008),
                GOLD,
                6,
                4,
            )
    s.oval((0.336, 1.122, 0.105), (0.094, 0.101, 0.092), LEATHER, 12, 6)
    s.plaque(
        [
            (0.335, 1.076, 0.197),
            (0.41, 1.131, 0.154),
            (0.398, 1.21, 0.143),
            (0.267, 1.203, 0.195),
            (0.257, 1.133, 0.198),
        ],
        (0.334, 1.16, 0.218),
        BRASS,
        LEATHER,
    )
    s.oval((0.336, 1.126, 0.212), (0.015, 0.015, 0.012), LIGHT, 8, 4)


def leg(s, d, side):
    s.bind("UpperLeg." + side)
    x = d * 0.206
    s.sweep(
        [(x, 0.55, 0.005), (x, 0.814, -0.02), (x, 1.06, -0.043), (x, 1.19, -0.041)],
        [0.105, 0.144, 0.143, 0.086],
        CLOTH,
        15,
        16,
        1.08,
    )
    for i in range(2):
        y = 0.785 + i * 0.079
        s.sweep(
            [(x, y, -0.016), (x, y + 0.059, -0.02)],
            [0.149, 0.153],
            LEATHER,
            3,
            16,
            1.13,
        )

    # Short, separate coat tails expose the knee guards through the stride.
    def tail(t, a):
        f = sin(a)
        r = (
            0.448
            - 0.102 * t
            - 0.047 * t**9
            + 0.009 * cos(a)
            + 0.018 * sin(8 * f + 1.3 * t)
        )
        angle = d * (1.318 + 0.917 * f)
        return (
            r * sin(angle),
            0.621 + 0.53 * t - 0.119 * f * (1.0 - t) + 0.055 * abs(f),
            r * cos(angle) * 0.793 - 0.024,
        )

    start = len(s.points)
    s.surface(tail, 10, 42, lambda t, a: tint(TEAL, 0.8 + 0.29 * cos(a * 4)))
    for t in (0.015, 0.108):
        s.rim(tail, t, 0.008, GOLD)
    for a in (-1.56, 1.56):
        s.line([tail(k / 9, a) for k in range(10)], 0.008, GOLD)
    s.coat.append((side, start, len(s.points)))
    s.bind("LowerLeg." + side)

    def calf(t, a):
        r = 0.095 + 0.03 * t + 0.025 * sin(pi * t)
        return (
            x + r * sin(a),
            0.078 + 0.483 * t + 0.061 * t * cos(a),
            -0.04 + 0.042 * t + r * cos(a),
        )

    s.surface(calf, 12, 24, lambda t, a: tint(BLUE, 0.82 + 0.22 * cos(4 * a)))
    for t in (0.038, 0.21, 0.77, 0.968):
        s.rim(calf, t, 0.007, GOLD if t in (0.21, 0.968) else LEATHER)
    s.plaque(
        [
            (x, 0.155, 0.097),
            (x + 0.099, 0.371, 0.071),
            (x + 0.111, 0.569, 0.089),
            (x, 0.664, 0.132),
            (x - 0.111, 0.569, 0.089),
            (x - 0.099, 0.371, 0.071),
        ],
        (x, 0.49, 0.176),
        BONE,
    )
    s.plaque(
        [
            (x, 0.467, 0.178),
            (x + 0.124, 0.556, 0.108),
            (x + 0.093, 0.638, 0.103),
            (x, 0.706, 0.142),
            (x - 0.093, 0.638, 0.103),
            (x - 0.124, 0.556, 0.108),
        ],
        (x, 0.575, 0.205),
        BLUE,
    )
    s.bind("Foot." + side)
    # One continuous last, with the metal toe and sole sharing the same contour.
    last = [
        (-0.148, 0.001, 0.07),
        (-0.116, 0.089, 0.145),
        (-0.05, 0.105, 0.198),
        (0.039, 0.102, 0.203),
        (0.113, 0.106, 0.153),
        (0.172, 0.114, 0.128),
        (0.243, 0.098, 0.112),
        (0.283, 0.062, 0.095),
        (0.306, 0.001, 0.063),
    ]

    def shoe(t, a):
        z, w, top = interpolate(last, t)
        floor = 0.003 + 0.025 * max(0, (z - 0.222) / 0.084) ** 2
        return (
            x + w * sin(a),
            floor + (top - floor) * max(0, (cos(a) + 0.4) / 1.4) ** 0.64,
            z,
        )

    def finish(t, a):
        if cos(a) < -0.19:
            return INK
        return BLUE if t < 0.625 else STEEL

    s.surface(shoe, 24, 20, finish)
    for h in (0.49, 0.621):
        s.line([shoe(h, -1.79 + 3.58 * i / 16) for i in range(17)], 0.008, GOLD)


def arm(s, d, side):
    s.bind("UpperArm." + side)
    s.sweep(
        [(d * 0.263, 1.862, 0), (d * 0.473, 1.86, -0.023), (d * 0.713, 1.87, -0.035)],
        [0.109, 0.127, 0.094],
        CLOTH,
        10,
        16,
    )
    for i in range(2):
        u = 0.497 + 0.079 * i
        s.sweep(
            [(u * d, 1.864, -0.03), ((u + 0.053) * d, 1.864, -0.03)],
            [0.128 - i * 0.01, 0.124 - i * 0.01],
            LEATHER,
            3,
            16,
        )
    s.bind("LowerArm." + side)
    s.oval((d * 0.719, 1.865, -0.036), (0.126, 0.12, 0.12), INK, 12, 6)

    def cuff(t, a):
        r = 0.089 + 0.037 * t + 0.008 * cos(6 * a)
        return (
            d * (1.17 - 0.397 * t - 0.057 * t * cos(a)),
            1.86 + r * sin(a),
            -0.041 + r * cos(a),
        )

    s.surface(cuff, 10, 24, lambda t, a: tint(BLUE, 0.98 + 0.24 * cos(a * 6)))
    for h in (0.012, 0.196, 0.895, 0.989):
        s.rim(cuff, h, 0.007, GOLD, (1, 0, 0), 24)
    for i in range(3):
        a = i * tau / 3
        path = [cuff(k / 10, a) for k in range(11)]
        s.sweep(
            path, [0.001, 0.018, 0.033, 0.001], BONE, 10, 7, 0.54, (0, cos(a), -sin(a))
        )
    s.bind("Fist." + side)
    s.oval((d * 1.215, 1.86, -0.044), (0.098, 0.07, 0.096), LEATHER, 12, 6)
    for j in range(4):
        z = 0.012 - 0.039 * j
        reach = 1.328 + (0.014 if j in (1, 2) else 0)
        s.sweep(
            [
                (d * 1.196, 1.903, z),
                (d * 1.296, 1.922, z),
                (d * reach, 1.859, z),
                (d * 1.303, 1.802, z),
                (d * 1.253, 1.81, z),
            ],
            [0.019, 0.026, 0.023, 0.019, 0.012],
            CLOTH,
            10,
            7,
        )
        s.sweep(
            [(d * 1.215, 1.919, z), (d * 1.29, 1.927, z), (d * reach, 1.88, z)],
            [0.019, 0.025, 0.019],
            STEEL,
            6,
            6,
        )
    s.sweep(
        [
            (d * 1.19, 1.846, 0.014),
            (d * 1.227, 1.805, 0.033),
            (d * 1.272, 1.792, -0.012),
            (d * 1.291, 1.807, -0.06),
        ],
        [0.03, 0.039, 0.029, 0.012],
        LEATHER,
        10,
        8,
    )


def blade():
    s = Skin()
    # Forge both faces and the inlay together: the fuller is visible edge-on.
    stations = [
        (0.143, 0.064, 1.0),
        (0.312, 0.138, 1.0),
        (0.46, 0.103, 0.87),
        (1.21, 0.093, 0.36),
        (1.32, 0.083, 0.03),
        (1.526, 0.0001, 0.001),
    ]

    def section(row):
        y, w, f = stations[row]
        h = min(1.0, w / 0.09)
        quarter = [
            (0, 0.032, JADE),
            (0.011 * f, 0.032, JADE),
            (0.014 * f, 0.031, TEAL),
            (0.038 * f, 0.032, BLUE),
            (0.041 * f, 0.033, GOLD),
            (0.046 * f, 0.032, GOLD),
            (0.05 * f, 0.03, STEEL),
            (0.79 * w, 0.013, STEEL),
            (0.82 * w, 0.011, EDGE),
            (w, 0, EDGE),
        ]
        front = [(-u, v, c) for u, v, c in quarter[:0:-1]] + quarter
        return [
            (u, y, v * h, c)
            for u, v, c in front + [(u, -v, c) for u, v, c in front[-2:0:-1]]
        ]

    rings = [section(i) for i in range(len(stations))]
    n = len(rings[0])

    def at(t, a):
        return rings[round(t * (len(rings) - 1))][round(a * n / tau)]

    s.surface(lambda t, a: at(t, a)[:3], len(rings) - 1, n, lambda t, a: at(t, a)[3])
    s.sweep([(0, -0.327, 0), (0, 0.184, 0)], [0.032, 0.029, 0.032], LEATHER, 7, 12)
    for i in range(9):
        y = -0.298 + i * 0.054
        s.line(
            [
                (0.033 * sin(a), y + 0.013 * sin(a), 0.033 * cos(a))
                for a in [j * tau / 14 for j in range(15)]
            ],
            0.005,
            GOLD if i in (0, 8) else INK,
            (0, 1, 0),
        )
    for d in (-1, 1):
        s.sweep(
            [
                (0, 0.18, 0),
                (d * 0.121, 0.14, 0),
                (d * 0.232, 0.193, 0),
                (d * 0.298, 0.281, 0),
            ],
            [0.07, 0.044, 0.035, 0.001],
            GOLD,
            12,
            8,
            0.81,
        )
        s.sweep(
            [
                (0, 0.179, 0.037),
                (d * 0.127, 0.157, 0.038),
                (d * 0.228, 0.218, 0.026),
                (d * 0.242, 0.297, 0),
            ],
            [0.029, 0.029, 0.019, 0.001],
            BLUE,
            12,
            8,
            0.46,
        )
    s.pin((0, 0.185, 0.051), 0.089)
    s.oval((0, -0.348, 0), (0.057, 0.062, 0.042), GOLD, 12, 6)
    s.pin((0, -0.348, 0.036), 0.031)
    s.finish("weapon_sword", bpy.data.materials.new("Sword"))


def build():
    bpy.ops.wm.open_mainfile(filepath=str(ART / "Warrior.blend"), use_scripts=False)
    rig = bpy.data.objects["CharacterArmature"]
    for obj in list(bpy.context.scene.objects):
        if obj != rig:
            bpy.data.objects.remove(obj, do_unlink=True)
    paint_face(CLIENT / "portrait.png")
    head(rig)
    costume = Skin()
    hair(costume)
    chest(costume)
    waist(costume)
    for d, side in ((1, "L"), (-1, "R")):
        leg(costume, d, side)
        arm(costume, d, side)
    costume.save("Harness", rig)
    blade()
    export("Vanguard", export_animation_mode="ACTIONS")


if __name__ == "__main__":
    build()
