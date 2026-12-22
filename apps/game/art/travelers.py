"""Build Toph's skinned bodies and interchangeable portrait and costume meshes.

Blender 4.3. Coordinates below are (right, up, forward), in rig space.
Run using the checked-in .blend files. The original scenes are never written.
"""

from math import cos, exp, pi, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
CLIENT = ART.parent / "client"
GOLD = (1.0, 0.69, 0.28)
LIGHT = (1.0, 0.89, 0.6)
BRASS = (0.63, 0.34, 0.12)
LEATHER = (0.26, 0.115, 0.085)
INK = (0.06, 0.055, 0.095)
STEEL = (0.19, 0.265, 0.345)
IVORY = (0.98, 0.97, 0.87)


def export(name, **options):
    bpy.ops.export_scene.gltf(
        filepath=str(CLIENT / f"{name}.glb"),
        export_vertex_color="ACTIVE",
        export_apply=True,
        export_cameras=False,
        export_lights=False,
        **options,
    )


def body(name):
    import bmesh  # bpy registers this module in standalone Python

    bpy.ops.wm.open_mainfile(filepath=str(ART / f"{name}.blend"))
    for obj in list(bpy.context.scene.objects):
        if obj.type != "MESH":
            continue
        if obj.parent_bone == "Head" or obj.name.startswith("Shoulder"):
            bpy.data.objects.remove(obj, do_unlink=True)
            continue
        if not obj.vertex_groups or not obj.data.vertices:
            continue
        bpy.context.view_layer.objects.active = obj
        if obj.data.has_custom_normals:
            bpy.ops.mesh.customdata_custom_splitnormals_clear()
        mesh = bmesh.new()
        mesh.from_mesh(obj.data)
        bmesh.ops.delete(
            mesh,
            geom=[v for v in mesh.verts if v.co.z > 2.112 or abs(v.co.x) > 1.19],
            context="VERTS",
        )
        # The old high collars sit underneath the new fabric, even as the
        # neck turns. Leave the shoulder seam and the arm weights untouched.
        for v in mesh.verts:
            if v.co.z > 1.935 and abs(v.co.x) < 0.38:
                v.co.z = 1.935 + 0.28 * (v.co.z - 1.935)
        for edge in mesh.edges:
            edge.smooth = True
        for face in mesh.faces:
            face.smooth = True
        mesh.to_mesh(obj.data)
        mesh.free()
        for mod in list(obj.modifiers):
            if mod.type == "WEIGHTED_NORMAL":
                obj.modifiers.remove(mod)
            elif mod.type == "SUBSURF":
                mod.levels = mod.render_levels = 2
                mod.use_creases = False
    export(name, export_animation_mode="ACTIONS")


def tint(rgb, value):
    return tuple(min(1.0, max(0.0, c * value)) for c in rgb)


def interpolate(keys, t):
    """Cubic interpolation through the control rings of a contour."""
    t = min(1.0, max(0.0, t)) * (len(keys) - 1)
    i = min(len(keys) - 2, int(t))
    t -= i
    a, b, c, d = (
        Vector(keys[min(len(keys) - 1, max(0, j))]) for j in range(i - 1, i + 3)
    )
    return b + (
        (c - a) + ((2 * a - 5 * b + 4 * c - d) + (3 * (b - c) + d - a) * t) * t
    ) * (0.5 * t)


class Sculpt:
    def __init__(self):
        self.points, self.faces, self.colors = [], [], []

    def surface(self, point, rows, sides, paint):
        start = len(self.points)
        for j in range(rows + 1):
            t = j / rows
            for i in range(sides):
                angle = i * tau / sides
                x, y, z = point(t, angle)
                self.points.append((x, -z, y))
                self.colors.append(paint(t, angle) if callable(paint) else paint)
                if j:
                    a = start + (j - 1) * sides + i
                    b = start + (j - 1) * sides + (i + 1) % sides
                    self.faces.append((a, b, b + sides, a + sides))

    def oval(self, center, radii, color, sides=16, rows=9):
        def point(t, a):
            ring = sin(0.001 + t * (pi - 0.002))
            return (
                center[0] + radii[0] * sin(a) * ring,
                center[1] - radii[1] * cos(t * pi),
                center[2] + radii[2] * cos(a) * ring,
            )

        self.surface(point, rows, sides, color)

    def sweep(self, path, radii, color, steps=12, sides=8, depth=1.0, axis=(0, 0, 1)):
        # Parallel sections, with separate width and thickness for hair and cloth.
        sections = []
        for i in range(steps + 1):
            t = i / steps
            center = interpolate(path, t)
            direction = (
                interpolate(path, t + 0.001) - interpolate(path, t - 0.001)
            ).normalized()
            width = direction.cross(Vector(axis)).normalized()
            radius = max(0.00015, interpolate([(r, 0) for r in radii], t).x)
            sections.append(
                (center, width * radius, width.cross(direction) * radius * depth)
            )

        def point(t, a):
            p, u, v = sections[round(t * steps)]
            return p + u * sin(a) + v * cos(a)

        self.surface(point, steps, sides, color)

    def finish(self, name, material):
        from mathutils.bvhtree import BVHTree

        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.points, [], self.faces)
        mesh.update()
        for polygon in mesh.polygons:
            polygon.use_smooth = True
        paint = mesh.color_attributes.new(
            name="Color", type="BYTE_COLOR", domain="POINT"
        )
        # Bake contact shading between overlapping scales, feathers and inlays.
        # Use the same deterministic hemisphere at every vertex; no runtime SSAO.
        tree = BVHTree.FromPolygons(self.points, self.faces)
        rays = [
            Vector((cos(i * 2.4), sin(i * 2.4), 0.32 + i * 0.14)).normalized()
            for i in range(12)
        ]
        reach = 0.027 if name.startswith("head_") else 0.09
        for vertex, datum, color in zip(
            mesh.vertices, paint.data, self.colors, strict=True
        ):
            n = vertex.normal
            start = vertex.co + n * 0.001
            basis = n.to_track_quat("Z", "Y")
            occlusion = 0.0
            for ray in rays:
                depth = tree.ray_cast(start, basis @ ray, reach)[3]
                if depth is not None:
                    occlusion += 1.0 - depth / reach
            # Godot interprets the imported vertex colors as sRGB.
            datum.color = (*tint(color, 1.0 - occlusion * 0.036), 1.0)
        mesh.color_attributes.active_color = paint
        mesh.materials.append(material)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(obj)


def portrait(s, skin, hair, iris, style):
    # Jaw, cheekbones, temples and skull. The front has a softer, flatter arc.
    strong = style in ("warrior", "soldier", "guardian", "wizard")
    mature = style in ("guardian", "wizard")
    nose = {
        "soldier": 1.17,
        "guardian": 1.21,
        "idoll": 0.81,
        "archer": 0.92,
        "wizard": 1.25,
    }.get(style, 1.0)
    profile = [
        (2.075, 0.008, 0.118, 0.119),
        (2.089, 0.061, 0.052, 0.157),
        (2.118, 0.11 if strong else 0.089, -0.047, 0.166),
        (2.164, 0.139 if strong else 0.123, -0.113, 0.168),
        (2.225, 0.154, -0.158, 0.162),
        (2.271, 0.159, -0.18, 0.16),
        (2.312, 0.156, -0.188, 0.17),
        (2.372, 0.15, -0.18, 0.162),
        (2.428, 0.125, -0.147, 0.133),
        (2.48, 0.057, -0.092, 0.062),
        (2.49, 0.003, -0.013, -0.012),
    ]

    def face(t, a):
        y, width, back, front = interpolate(profile, t)
        x = width * sin(a)
        z = (front + back) / 2 + (front - back) / 2 * cos(a)
        if cos(a) > 0:

            def bump(cx, cy, rx, ry):
                return exp(-(((abs(x) - cx) / rx) ** 2) - ((y - cy) / ry) ** 2)

            z += 0.016 * bump(0.084, 2.224, 0.048, 0.034) - 0.012 * bump(
                0.067, 2.267, 0.046, 0.023
            )
            z += nose * (
                0.027 * bump(0, 2.236, 0.021, 0.061)
                + 0.026 * bump(0, 2.198, 0.024, 0.017)
            )
            z += 0.009 * bump(0.021, 2.196, 0.013, 0.012) + 0.006 * bump(
                0, 2.157, 0.04, 0.018
            )
            z += 0.008 * bump(0.068, 2.294, 0.049, 0.016) - 0.007 * bump(
                0.093, 2.176, 0.036, 0.028
            )
            z += 0.008 * bump(0, 2.116, 0.042, 0.027)
            if mature:
                z -= 0.009 * bump(0.067, 2.236, 0.044, 0.009) + 0.011 * bump(
                    0.104, 2.186, 0.036, 0.03
                )
                z -= 0.006 * bump(0.032 + (2.195 - y) * 0.55, 2.173, 0.009, 0.027)
            if style == "warrior":
                x *= 1.0 + 0.085 * bump(0.12, 2.145, 0.069, 0.039)
        return x, y, z

    def complexion(t, a):
        x, y, _ = face(t, a)
        blush = exp(-(((abs(x) - 0.089) / 0.05) ** 2) - ((y - 2.213) / 0.04) ** 2)
        socket = exp(-(((abs(x) - 0.066) / 0.047) ** 2) - ((y - 2.264) / 0.027) ** 2)
        return tint(
            (skin[0], skin[1] * (1 - 0.12 * blush), skin[2] * (1 - 0.09 * blush)),
            0.92 + 0.08 * cos(a) ** 2 - 0.25 * socket,
        )

    s.surface(face, 57, 72, complexion)
    s.oval((0, 2.076, 0), (0.094, 0.157, 0.107), tint(skin, 0.87))
    for side in (-1, 1):
        s.oval((side * 0.154, 2.225, 0.001), (0.028, 0.05, 0.026), skin)
        s.oval((side * 0.165, 2.224, 0.018), (0.012, 0.029, 0.012), tint(skin, 0.67))
        if style in ("idoll", "priest", "magician", "archer"):
            s.oval((side * 0.165, 2.171, 0.025), (0.011, 0.024, 0.011), GOLD)
            s.oval((side * 0.165, 2.148, 0.025), (0.012, 0.018, 0.012), iris)

        # Almond-shaped eyes, dark upper lid, iris, pupil and reflected light.
        def eye(t, a, side=side):
            x = 2 * t - 1
            width = max(0.001, 1.0 - x * x)
            z = 0.147 - 0.018 * x - 0.005 * x * x
            return (
                side * (0.066 + 0.041 * x),
                2.26 + 0.004 * x + 0.016 * width * sin(a),
                z + 0.009 * width * cos(a) * -side,
            )

        first = len(s.points)
        s.surface(eye, 12, 14, tint(IVORY, 0.89))
        s.oval((side * 0.064, 2.261, 0.157), (0.017, 0.017, 0.0045), tint(iris, 0.58))
        s.oval((side * 0.064, 2.263, 0.161), (0.010, 0.012, 0.002), INK, 12, 6)
        s.oval(
            (side * 0.064 - 0.0045, 2.27, 0.163), (0.0042, 0.004, 0.002), IVORY, 8, 5
        )
        s.sweep(
            [
                (side * x, y, z)
                for x, y, z in [
                    (0.023, 2.256, 0.161),
                    (0.048, 2.274, 0.16),
                    (0.078, 2.277, 0.149),
                    (0.1, 2.271, 0.132),
                    (0.116, 2.272, 0.116),
                ]
            ],
            [0.001, 0.0035, 0.0045, 0.004, 0.0001],
            INK,
        )
        s.sweep(
            [
                (side * 0.027, 2.255, 0.16),
                (side * 0.059, 2.244, 0.154),
                (side * 0.086, 2.25, 0.139),
                (side * 0.106, 2.264, 0.121),
            ],
            [0.0002, 0.002, 0.0025, 0.0001],
            tint(skin, 0.60),
            10,
            6,
        )
        s.points[first:] = [
            (
                side * 0.063 + (x - side * 0.066) * 0.78,
                y + 0.002 + (x - side * 0.066) * side * -0.09,
                2.26 + (z - 2.26) * 0.72,
            )
            for x, y, z in s.points[first:]
        ]
        arch = {"wizard": 2.304, "thief": 2.29, "idoll": 2.301, "guardian": 2.287}.get(
            style, 2.292 if strong else 2.298
        )
        s.sweep(
            [
                (side * x, y, z)
                for x, y, z in [
                    (0.023, arch, 0.169),
                    (0.053, arch + 0.009, 0.165),
                    (0.093, 2.309, 0.143),
                    (0.125, 2.296, 0.113),
                ]
            ],
            [0.003, 0.008 if strong else 0.005, 0.005, 0.001],
            tint(hair, 0.55),
            depth=0.55,
        )
        s.oval(
            (side * 0.016, 2.19, 0.193 + 0.03 * (nose - 1)),
            (0.006, 0.0025, 0.003),
            tint(skin, 0.48),
            10,
            4,
        )
        if style in ("archer", "idoll"):
            for i in range(13):
                x = 0.048 + 0.064 * (0.5 + 0.5 * sin(i * 2.7))
                z = (
                    0.159
                    - 0.082 * (x / 0.16) ** 2
                    + 0.016 * exp(-(((x - 0.084) / 0.048) ** 2))
                )
                s.oval(
                    (side * x, 2.216 + 0.012 * cos(i * 3.9 + side), z),
                    (0.0024, 0.002, 0.002),
                    tint(skin, 0.62),
                    6,
                    4,
                )
    lips = tint(skin, 0.81) if strong else (0.76, 0.33, 0.33)
    start = len(s.points)
    s.sweep(
        [
            (-0.045, 2.156, 0.16),
            (-0.016, 2.16, 0.174),
            (0, 2.158, 0.175),
            (0.016, 2.16, 0.174),
            (0.045, 2.157, 0.16),
        ],
        [0.001, 0.006, 0.005, 0.006, 0.001],
        lips,
        16,
    )
    s.sweep(
        [(-0.043, 2.155, 0.16), (0, 2.149, 0.175), (0.043, 2.156, 0.16)],
        [0.001, 0.007, 0.001],
        tint(lips, 1.24),
    )
    s.sweep(
        [(-0.045, 2.157, 0.163), (0, 2.154, 0.181), (0.045, 2.158, 0.163)],
        [0.001, 0.0019, 0.001],
        (0.29, 0.115, 0.10),
    )
    smile = {
        "archer": 0.007,
        "idoll": 0.009,
        "guardian": -0.006,
        "warrior": -0.004,
    }.get(style, 0.0)
    s.points[start:] = [
        (x, y, z + smile * (x / 0.045) ** 2) for x, y, z in s.points[start:]
    ]


def coiffure(s, hair, style, accent):
    long = style in ("magician", "idoll", "priest", "wizard", "archer")

    # A continuous hairline under overlapping tapered locks.
    def cap(t, a):
        phi = (0.24 + 0.76 * t) * (1.72 - 0.68 * cos(a))
        return (
            0.173 * sin(a) * sin(phi),
            2.293 + 0.216 * cos(phi),
            -0.012 + 0.203 * cos(a) * sin(phi),
        )

    s.surface(cap, 12, 40, tint(hair, 0.8))
    s.oval((0, 2.483, -0.009), (0.087, 0.032, 0.097), hair)
    for i in range(22):
        angle = (i + 1) * tau / 23
        sweep = {
            "thief": -0.46,
            "soldier": -0.85,
            "priest": -0.22,
            "wizard": 0.15,
            "archer": 0.84,
            "idoll": -0.72,
        }.get(style, 0.42)
        drop = (1 - cos(angle)) * 0.5
        height = 0.035 * sin(i * 3.4)
        points = []
        for k in range(6):
            t = k / 5
            a = angle + sweep * (1.0 - t) + 0.1 * sin(t * pi)
            phi = 0.07 + t * (1.14 + 1.26 * drop)
            r = sin(min(phi, 1.72))
            x = 0.18 * sin(a) * r
            y = 2.304 + 0.22 * cos(phi) + height * t * t
            z = -0.01 + 0.208 * cos(a) * r
            if style in ("archer", "magician", "thief") and drop < 0.12:
                y -= (0.07 + 0.047 * sin(a * 6)) * t**4
                x += 0.054 * t**3
            if style in ("wizard", "guardian"):
                y += 0.048 * (1 - drop) * t
                x += 0.03 * sin(a) * t
            if long and k >= 4 and drop > 0.28:
                y -= (k - 3) * 0.22 * drop
                z -= 0.12 * drop * (k - 3)
                x += 0.045 * sin(i + k)
            points.append((x, y, z))
        s.sweep(
            points,
            [0.006, 0.041, 0.047, 0.04, 0.03, 0.0002],
            tint(hair, 0.82 + 0.085 * (i % 5)),
            15,
            9,
            0.55,
            (sin(angle), 0.1, cos(angle)),
        )
        for offset in (-0.011, 0.012):
            strand = [
                (
                    x + 0.019 * sin(angle) + offset * cos(angle),
                    y + 0.012 * (1 - j / 5),
                    z + 0.019 * cos(angle) - offset * sin(angle),
                )
                for j, (x, y, z) in enumerate(points)
            ]
            s.sweep(
                strand,
                [0.001, 0.004, 0.003, 0.0001],
                tint(hair, 1.24 if offset > 0 else 0.72),
                12,
                5,
                0.64,
                (sin(angle), 0.1, cos(angle)),
            )
    for side in (-1, 1):
        s.sweep(
            [
                (side * 0.063, 2.477, 0.124),
                (side * 0.135, 2.407, 0.121),
                (side * 0.156, 2.318, 0.081),
                (side * 0.147, 2.234, 0.078),
                (side * 0.152, 2.112 if long else 2.207, 0.108),
            ],
            [0.012, 0.045, 0.034, 0.018, 0.001],
            tint(hair, 1.12),
            16,
            9,
            0.66,
        )
    if style in ("wizard", "guardian", "soldier"):
        beard = tint(hair, 0.86)
        for i in range(-5, 6):
            x = i * 0.022
            y = abs(i) * 0.012
            reach = {"wizard": 0.167, "guardian": 0.076, "soldier": 0.019}[style]
            s.sweep(
                [
                    (x, 2.128 + y, 0.158 - x * x * 3.6),
                    (x, 2.096 + y, 0.177 - x * x * 3.1),
                    (x * 0.85, 2.08 - reach * 0.4 + y, 0.159),
                    (x * 0.55, 2.061 - reach + y, 0.15 + reach * 0.24),
                ],
                [0.006, 0.024, 0.021, 0.001],
                tint(beard, 0.94 + (i % 3) * 0.06),
                12,
                8,
                0.62,
            )
        for side in (-1, 1):
            s.sweep(
                [
                    (0, 2.18, 0.185),
                    (side * 0.036, 2.176, 0.184),
                    (side * 0.06, 2.157, 0.166),
                    (side * 0.082, 2.126, 0.153),
                ],
                [0.005, 0.014, 0.013, 0.001],
                beard,
                16,
            )
    if style == "idoll":
        for side in (-1, 1):
            s.oval((side * 0.154, 2.456, -0.099), (0.094, 0.09, 0.086), hair)
            for j in range(4):
                dx = 0.014 * j
                s.sweep(
                    [
                        (side * 0.14, 2.49 + dx, -0.124),
                        (side * (0.218 + dx), 2.454, -0.088),
                        (side * (0.196 + dx), 2.39, -0.056),
                        (side * 0.158, 2.411, -0.04),
                    ],
                    [0.004, 0.021, 0.019, 0.001],
                    tint(hair, 1.12 + j * 0.06),
                    12,
                    7,
                )
                s.sweep(
                    [
                        (side * 0.195, 2.411, -0.107),
                        (side * (0.239 + dx), 2.285, -0.124 - dx),
                        (side * (0.205 + dx), 2.157, -0.154 - dx),
                        (side * 0.25, 2.071 - 2 * dx, -0.22),
                    ],
                    [0.023, 0.034, 0.028, 0.001],
                    tint(hair, 0.94 + 0.055 * j),
                    14,
                    7,
                )
            s.oval((side * 0.196, 2.404, -0.034), (0.026, 0.022, 0.017), GOLD)
    if style in ("archer", "warrior"):
        s.oval((0, 2.475, -0.178), (0.084, 0.078, 0.08), GOLD)
        for i in range(8):
            x = 0.065 * sin(i * tau / 8)
            s.sweep(
                [
                    (0, 2.48, -0.178),
                    (x, 2.55, -0.258),
                    (x * 1.3, 2.41, -0.34),
                    (x, 2.21, -0.4),
                    (x + 0.045, 2.08 - 0.14 * (i % 3), -0.47),
                ],
                [0.013, 0.045, 0.048, 0.032, 0.001],
                tint(hair, 0.85 + 0.065 * i),
                14,
            )
    if style in ("priest", "idoll"):
        for side in (-1, 1):
            s.sweep(
                [
                    (0, 2.32, 0.189),
                    (side * 0.054, 2.35, 0.173),
                    (side * 0.14, 2.372, 0.123),
                    (side * 0.187, 2.394, 0.043),
                ],
                [0.007, 0.011, 0.009, 0.003],
                GOLD,
            )
        s.oval((0, 2.342, 0.189), (0.023, 0.039, 0.012), GOLD)
        s.oval((0, 2.342, 0.2), (0.015, 0.028, 0.009), accent)
    if style == "thief":
        # A folded hood, with a stitched opening following the cheeks.
        def hood(t, a):
            phi = 0.01 + t * (1.8 - 0.94 * cos(a))
            return (
                0.218 * sin(a) * sin(phi),
                2.284 + 0.283 * cos(phi),
                -0.026 + 0.292 * cos(a) * sin(phi),
            )

        s.surface(hood, 20, 38, lambda t, a: tint(accent, 0.33 + 0.15 * sin(5 * a + t)))
        for side in (-1, 1):
            s.sweep(
                [hood(1.0, side * pi * i / 12) for i in range(13)],
                [0.009, 0.006, 0.013],
                GOLD,
                34,
            )
    if style == "soldier":
        for side in (-1, 1):
            s.sweep(
                [
                    (0, 2.39, 0.189),
                    (side * 0.091, 2.396, 0.19),
                    (side * 0.167, 2.375, 0.119),
                    (side * 0.184, 2.34, 0),
                ],
                [0.023, 0.025, 0.02, 0.012],
                LEATHER,
            )
            s.oval((side * 0.062, 2.399, 0.194), (0.059, 0.049, 0.025), BRASS)
            s.oval((side * 0.062, 2.399, 0.205), (0.053, 0.044, 0.022), GOLD)
            s.oval(
                (side * 0.062, 2.399, 0.216), (0.045, 0.037, 0.017), (0.09, 0.31, 0.34)
            )
            s.oval(
                (side * 0.062 - 0.011, 2.413, 0.231),
                (0.015, 0.004, 0.002),
                (0.6, 0.92, 0.85),
            )


def shoulders(s, color, style):
    """Overlapping plates for heavy armor, swept feathers for cloth and leather."""
    layers, width, lift = {
        "warrior": (3, 0.225, 0.095),
        "guardian": (4, 0.284, 0.069),
        "soldier": (2, 0.214, 0.035),
        "thief": (1, 0.168, 0.015),
        "archer": (1, 0.158, 0.09),
    }[style]
    for side in (-1, 1):
        if side == -1 and style in ("thief", "archer"):
            continue
        for j in range(layers):
            base = 1.865 - j * 0.068
            r = width + 0.018 * j

            def plate(t, a, base=base, r=r, side=side):
                arc = 0.02 + (1 - t) * 1.68
                x = sin(arc) * sin(a)
                return (
                    side * 0.353 + r * x,
                    base + 0.162 * cos(arc) + lift * max(0.0, side * x) ** 3,
                    -0.02 + (0.238 + 0.045 * t) * sin(arc) * cos(a),
                )

            dye = STEEL if layers >= 3 or style == "soldier" else color
            if style == "archer":
                dye = LEATHER
            if style == "guardian":
                dye = tint(color, 0.81 - 0.09 * j)
            s.surface(
                plate,
                9,
                28,
                lambda t, a, dye=dye: tint(dye, 0.52 + 0.39 * t + 0.065 * cos(6 * a)),
            )
            s.sweep(
                [plate(0.05, i * tau / 24) for i in range(25)],
                [0.007, 0.009, 0.007],
                GOLD,
                36,
                6,
                axis=(0, 1, 0),
            )
            if layers >= 3:
                for k in range(9):
                    a = side * (k * 0.31 - 0.18)
                    s.oval(plate(0.133, a), (0.009, 0.009, 0.009), LIGHT, 7, 4)
                    s.sweep(
                        [
                            plate(t, a + 0.104 * sin(pi * t))
                            for t in (0.07, 0.23, 0.39, 0.64, 0.95)
                        ],
                        [0.004, 0.006, 0.003, 0.0001],
                        BRASS,
                        9,
                        5,
                    )
        if style == "guardian":
            for i in range(3):
                s.sweep(
                    [
                        (side * 0.348, 1.94, 0.107 - 0.105 * i),
                        (side * 0.537, 2.037, 0.098 - 0.103 * i),
                        (side * 0.623, 2.241 - i * 0.049, 0.048 - 0.094 * i),
                        (side * 0.586, 2.32 - i * 0.071, -0.029 - 0.125 * i),
                    ],
                    [0.045, 0.071, 0.041, 0.0001],
                    lambda t, a: tint(IVORY, 0.57 + 0.41 * t + 0.066 * cos(44 * t)),
                    21,
                    9,
                )
            continue
        if style in ("soldier", "thief"):
            for i in range(5):
                s.oval(plate(0.16, side * i * 0.38), (0.013, 0.013, 0.013), LIGHT, 8, 5)
            continue
        for i in range(4):
            offset = 0.066 * i
            s.sweep(
                [
                    (side * 0.31, 1.914, 0.195 - offset),
                    (side * 0.407, 1.964, 0.178 - offset),
                    (side * (0.37 + width), 1.99 + lift * 0.32, 0.138 - offset),
                    (
                        side * (0.385 + width + 0.02 * i),
                        1.961 + lift + 0.015 * i,
                        0.085 - offset,
                    ),
                ],
                [0.002, 0.027, 0.036, 0.0002],
                GOLD if i % 2 == 0 else tint(color, 0.85),
                12,
                7,
                0.51,
            )


def regalia(s, color, style):
    # Layered silk around the neck, brooch and scalloped gold braid.
    if style in ("warrior", "guardian", "soldier", "thief", "archer"):
        shoulders(s, color, style)
    if style not in ("warrior", "thief", "wizard", "idoll"):
        return
    peak = {"thief": 0.182, "wizard": 0.205, "warrior": 0.095, "idoll": 0.15}[style]
    broad = style in ("warrior", "wizard")

    def drape(t, a):
        fold = 0.012 * sin(t * 5 * pi + sin(a) * 2)
        front = max(0.0, cos(a))
        y = 1.88 + 0.204 * t - (1 - t) * peak * front**4 + 0.023 * sin(a + t * 3)
        radius = 0.371 - 0.194 * t + fold
        if style == "thief":
            y += 0.097 * t * front**2
            radius += 0.044 * t
        if broad:
            radius += 0.092 * sin(t * pi) * sin(a) ** 2
        return radius * sin(a), y, (radius * 0.84 + 0.035) * cos(a)

    s.surface(
        drape,
        18,
        44,
        lambda t, a: tint(color, 0.69 + 0.17 * sin(t * 5 * pi + sin(a) * 2) + 0.13 * t),
    )
    for h in (0.02, 0.095, 0.965):
        for side in (-1, 1):
            path = [drape(h, side * pi * i / 17) for i in range(18)]
            s.sweep(
                path,
                [0.006, 0.009, 0.006],
                GOLD if h != 0.095 else BRASS,
                36,
                6,
                axis=(0, 1, 0),
            )
    if style != "idoll":
        return
    for side in (-1, 1):
        for k in range(3):
            s.sweep(
                [
                    (side * 0.018, 1.871, 0.332),
                    (side * 0.086, 1.865 + k * 0.021, 0.318),
                    (side * 0.15, 1.886 + k * 0.028, 0.289),
                    (side * (0.19 + 0.03 * k), 1.95 + k * 0.026, 0.222),
                ],
                [0.004, 0.016, 0.009, 0.0001],
                GOLD if k == 1 else LIGHT,
                14,
                7,
                0.44,
            )
    for scale, z, c in [
        (1.0, 0.321, STEEL),
        (0.87, 0.332, GOLD),
        (0.72, 0.34, BRASS),
        (0.6, 0.348, color),
    ]:
        s.oval((0, 1.88, z), (0.068 * scale, 0.09 * scale, 0.026), c, 20)
    s.oval((-0.012, 1.901, 0.374), (0.011, 0.016, 0.003), LIGHT)


def weapon(kind, accent):
    from costumes import blade, fillet, setting

    s = Sculpt()

    def upright(y0, y1, r, color, shape=(1, 1)):
        s.sweep([(0, y0, 0), (0, y1, 0)], [r * v for v in shape], color, 10, 12)

    def stone(center, size):
        x, y, z = center
        s.oval(center, (size * 0.86, size * 1.21, size * 0.86), accent, 14, 9)
        s.oval(
            (x - 0.24 * size, y + 0.43 * size, z + 0.76 * size),
            (0.12 * size, 0.2 * size, 0.03 * size),
            IVORY,
            8,
            5,
        )

    if kind == "rifle":
        # Turned barrels and sight. Butt and grip are separate carved walnut profiles.
        def tube(start, end, r, y, c):
            s.sweep(
                [(0, y, start), (0, y, end)],
                [r * 0.92, r, r, r, r * 0.92],
                c,
                8,
                16,
                axis=(0, 1, 0),
            )

        s.sweep(
            [
                (0, -0.044, 0.4),
                (0, -0.025, 0.3),
                (0, 0.009, 0.128),
                (0, 0, 0),
                (0, -0.007, -0.217),
                (0, 0.011, -0.54),
                (0, 0.02, -0.696),
            ],
            [0.071, 0.07, 0.038, 0.05, 0.064, 0.042, 0.004],
            (0.42, 0.19, 0.105),
            36,
            12,
            1.4,
            axis=(0, 1, 0),
        )
        s.sweep(
            [
                (0, 0.023, -0.035),
                (0, -0.074, -0.008),
                (0, -0.151, 0.041),
                (0, -0.182, 0.027),
            ],
            [0.052, 0.042, 0.035, 0.004],
            LEATHER,
            12,
        )
        tube(-1.119, -0.138, 0.033, 0.071, STEEL)
        tube(-0.545, 0.066, 0.052, 0.065, INK)
        tube(-0.439, -0.119, 0.034, 0.183, STEEL)
        tube(-0.44, -0.36, 0.048, 0.183, BRASS)
        tube(-0.153, -0.117, 0.044, 0.183, GOLD)
        tube(-1.125, -1.04, 0.042, 0.071, BRASS)
        s.oval((0, 0.183, -0.438), (0.041, 0.041, 0.008), (0.08, 0.26, 0.29))
        s.oval((0, 0.071, -1.124), (0.037, 0.037, 0.005), INK)
        s.oval((0, -0.044, 0.4), (0.068, 0.1, 0.014), BRASS)
        for z in [-1.12, -1.064, -0.803, -0.755, -0.564, -0.537, -0.206, -0.073, 0.034]:
            tube(z, z + 0.018, 0.045 if z < -0.6 else 0.056, 0.071, GOLD)
        for z in [-0.39, -0.17]:
            s.oval((0, 0.135, z), (0.024, 0.047, 0.026), GOLD)
        s.oval((0, 0.183, -0.119), (0.037, 0.037, 0.014), accent)
        s.oval((-0.008, 0.192, -0.106), (0.011, 0.006, 0.004), IVORY)
        # Lens bezel, focus rings and knurled adjustment dial.
        for i in range(13):
            z = -0.328 + i * 0.012
            tube(z, z + 0.005, 0.036, 0.183, BRASS if i % 4 == 0 else INK)
        for y, r, c in [
            (0.209, 0.023, STEEL),
            (0.222, 0.031, BRASS),
            (0.235, 0.033, INK),
            (0.243, 0.026, GOLD),
        ]:
            s.sweep([(0, y, -0.239), (0, y + 0.014, -0.239)], [r, r * 0.98], c, 3, 16)
        s.oval((0, 0.257, -0.239), (0.022, 0.006, 0.022), accent)
        s.oval((0, 0.066, 0.066), (0.05, 0.05, 0.016), BRASS)
        for i in range(10):
            a = tau * i / 10
            x, y = 0.034 * sin(a), 0.183 + 0.034 * cos(a)
            s.oval((x, y, -0.109), (0.003, 0.003, 0.003), LIGHT, 7, 4)
        for i in range(7):
            z = -0.737 - i * 0.043
            tube(z, z + 0.012, 0.035, 0.071, tint(STEEL, 1.5))
        s.sweep(
            [
                (0, -0.032, -0.104),
                (0, -0.113, -0.131),
                (0, -0.129, -0.061),
                (0, -0.096, 0.01),
            ],
            [0.006, 0.008, 0.006],
            BRASS,
            18,
        )
        s.sweep(
            [(0, 0.09, -0.137), (-0.094, 0.132, -0.164), (-0.119, 0.089, -0.082)],
            [0.012, 0.009, 0.014],
            STEEL,
        )
        s.oval((-0.119, 0.089, -0.082), (0.022, 0.023, 0.024), GOLD)
        for side in (-1, 1):
            for j in range(5):
                z = -0.445 - j * 0.044
                s.sweep(
                    [
                        (side * 0.042, 0.05, z),
                        (side * 0.064, 0.072, z - 0.039),
                        (side * 0.042, 0.102, z - 0.093),
                    ],
                    [0.004, 0.015, 0.0001],
                    GOLD if j % 2 else accent,
                    10,
                    6,
                    0.51,
                    (1, 0, 0),
                )
            for j in range(3):
                s.sweep(
                    [
                        (side * 0.054, 0.027, -0.081),
                        (side * 0.071, 0.053, -0.158),
                        (side * 0.069, 0.116 + j * 0.021, -0.243),
                        (side * 0.063, 0.107 + j * 0.03, -0.342),
                    ],
                    [0.002, 0.014, 0.009, 0.0001],
                    LIGHT if j == 1 else GOLD,
                    16,
                    7,
                    0.44,
                    (1, 0, 0),
                )
            for j in range(4):
                s.sweep(
                    [
                        (side * 0.068, -0.083 + j * 0.017, 0.376),
                        (side * 0.068, -0.052 + j * 0.018, 0.283),
                        (side * 0.047, -0.036 + j * 0.016, 0.147),
                    ],
                    [0.002, 0.004, 0.0001],
                    BRASS if j % 2 else INK,
                    14,
                    5,
                    axis=(1, 0, 0),
                )
            s.sweep(
                [
                    (side * 0.033, 0.059, -0.693),
                    (side * 0.047, 0.085, -0.455),
                    (side * 0.057, 0.05, -0.211),
                    (side * 0.05, 0.058, -0.08),
                ],
                [0.001, 0.006, 0.008, 0.001],
                GOLD,
                24,
                axis=(1, 0, 0),
            )
            s.sweep(
                [
                    (side * 0.056, 0.04, -0.218),
                    (side * 0.062, 0.018, -0.157),
                    (side * 0.058, 0.037, -0.073),
                    (side * 0.04, 0.027, 0.113),
                    (side * 0.061, -0.014, 0.293),
                ],
                [0.002, 0.009, 0.01, 0.008, 0.0001],
                GOLD,
                24,
                axis=(1, 0, 0),
            )
            stone((side * 0.056, 0.015, -0.164), 0.023)
    elif kind == "dagger":
        upright(-0.18, 0.116, 0.027, LEATHER)
        path = [
            (0, 0.105, 0),
            (-0.079, 0.229, 0),
            (-0.093, 0.394, 0),
            (-0.016, 0.545, 0),
            (0.174, 0.642, 0),
        ]
        s.sweep(
            path, [0.038, 0.095, 0.076, 0.048, 0.0001], (0.64, 0.72, 0.89), 26, 8, 0.29
        )
        for side in (-1, 1):
            s.sweep(
                [
                    (x, y, side * z)
                    for (x, y, _), z in zip(
                        path, [0.01, 0.027, 0.024, 0.016, 0], strict=True
                    )
                ],
                [0.006, 0.029, 0.015, 0.003, 0.0001],
                accent,
                20,
                6,
                0.31,
            )
            blade(
                s,
                [
                    (0.026, 0.169, 0),
                    (0.111, 0.069, 0),
                    (0.119, -0.093, 0),
                    (0.017, -0.184, 0),
                ],
                0.023,
                BRASS,
            )
            blade(
                s,
                [(-0.079, 0.23, side * 0.022), (-0.181, 0.128, 0), (-0.183, 0.019, 0)],
                0.031,
                STEEL,
            )
        setting(s, (0, 0.123, 0.022), 0.041, accent)
        stone((0, -0.196, 0), 0.033)
    elif kind == "sword":
        length = 1.19
        upright(-0.226, 0.212, 0.034, LEATHER)
        for i in range(7):
            upright(-0.175 + i * 0.05, -0.163 + i * 0.05, 0.036, BRASS)
        s.sweep(
            [
                (0, 0.185, 0),
                (0, 0.3, 0),
                (0.02, 0.22 + length * 0.6, 0),
                (0.07, 0.21 + length, 0),
            ],
            [0.068, 0.123, 0.098, 0.0002],
            (0.73, 0.84, 0.94),
            22,
            8,
            0.28,
        )
        for side in (-1, 1):
            for j in range(4):
                blade(
                    s,
                    [
                        (side * 0.014, 0.159, 0.024),
                        (side * (0.114 + 0.019 * j), 0.246, 0.039),
                        (side * (0.164 + 0.045 * j), 0.571 - j * 0.078, 0.009),
                    ],
                    0.035,
                    GOLD if j % 2 else STEEL,
                )
            for j in range(6):
                y = 0.392 + j * 0.105
                x = 0.016 * j / 3
                fillet(
                    s,
                    [
                        (x + side * 0.059, y, 0.015),
                        (x + side * 0.036, y + 0.038, 0.031),
                        (x, y + 0.055, 0.036),
                    ],
                    0.007,
                    BRASS if j % 2 else INK,
                )
            s.sweep(
                [
                    (0, 0.21, side * 0.022),
                    (0.009, 0.46, side * 0.026),
                    (0.035, 0.23 + length * 0.72, side * 0.013),
                ],
                [0.018, 0.009, 0.0002],
                GOLD,
                12,
            )
            s.sweep(
                [
                    (0, 0.176, 0),
                    (side * 0.104, 0.201, 0),
                    (side * 0.199, 0.261, 0),
                    (side * 0.23, 0.345, 0),
                ],
                [0.044, 0.024, 0.019, 0.0002],
                GOLD,
                15,
            )
        s.oval((0, 0.188, 0), (0.073, 0.094, 0.044), BRASS)
        stone((0, 0.192, 0.04), 0.05)
        blade(
            s,
            [(0, 0.188, 0.039), (0.007, 0.388, 0.049), (0.022, 0.74, 0.03)],
            0.032,
            accent,
        )
        stone((0, -0.218, 0), 0.043)
    elif kind == "shield":
        s.oval((0, 0, -0.012), (0.497, 0.497, 0.057), LEATHER, 32, 12)
        for radius, height, c in [
            (0.503, 0.04, GOLD),
            (0.465, 0.057, STEEL),
            (0.412, 0.071, BRASS),
            (0.39, 0.081, INK),
        ]:

            def disc(t, a, radius=radius, height=height):
                return (
                    radius * t * sin(a),
                    radius * t * cos(a),
                    -height - 0.106 * (1 - t * t),
                )

            s.surface(disc, 8, 40, c)
        for i in range(12):
            a = i * tau / 12
            for sign in (-1, 1):
                fillet(
                    s,
                    [
                        (
                            r * sin(a + sign * v),
                            r * cos(a + sign * v),
                            -0.213 + 0.63 * r * r,
                        )
                        for r, v in [
                            (0.129, 0),
                            (0.28, 0.11),
                            (0.375, 0.222),
                            (0.42, 0),
                        ]
                    ],
                    0.007,
                    LIGHT,
                )
            if i % 3 == 0:
                blade(
                    s,
                    [(r * sin(a), r * cos(a), -0.104) for r in (0.398, 0.512, 0.625)],
                    0.074,
                    GOLD,
                )
            s.sweep(
                [
                    (r * sin(a), r * cos(a), -0.2 + 0.65 * r * r)
                    for r in [0.06, 0.21, 0.36 if i % 3 == 0 else 0.29]
                ],
                [0.009, 0.027, 0.0001],
                GOLD,
                10,
            )
            s.oval(
                (0.44 * sin(a), 0.44 * cos(a), -0.074),
                (0.016, 0.016, 0.015),
                LIGHT,
                8,
                6,
            )
        stone((0, 0, -0.202), 0.083)
    elif kind == "harp":
        # Asymmetric concert harp: curved soundbox, neck, pillar and individual pins.
        path = [
            (0.087, -0.27, 0),
            (-0.167, -0.161, 0),
            (-0.389, 0.284, 0),
            (-0.424, 0.568, 0),
            (-0.27, 0.674, 0),
            (0.059, 0.548, 0),
            (0.203, 0.669, 0),
            (0.176, 0.317, 0),
            (0.087, -0.27, 0),
        ]
        s.sweep(
            path,
            [0.062, 0.096, 0.054, 0.041, 0.054, 0.033, 0.06, 0.035, 0.044],
            accent,
            48,
            12,
            0.71,
        )
        for side in (-1, 1):
            s.sweep(
                [(x, y, 0.038 * side) for x, y, _ in path],
                [0.009, 0.012, 0.009],
                GOLD,
                50,
                7,
            )
        for i in range(10):
            x = -0.357 + 0.051 * i
            y = 0.591 + 0.058 * cos(i * 0.49)
            bottom = -0.226 + 0.437 * (1 - i / 10) ** 2
            s.sweep([(x, bottom, 0), (x, y, 0)], [0.004, 0.004], LIGHT, 3, 6)
            s.oval((x, y, 0.026), (0.015, 0.015, 0.018), BRASS, 8, 5)
        for i in range(5):
            blade(
                s,
                [
                    (-0.404, 0.364, 0),
                    (-0.469, 0.516 + i * 0.04, 0),
                    (-0.424 - i * 0.054, 0.896 - 0.04 * i, 0),
                ],
                0.034,
                LIGHT if i % 2 else GOLD,
            )
        setting(s, (-0.392, 0.54, 0.035), 0.065, accent)
        fillet(
            s,
            [(0, -0.223, 0), (0, 0, 0), (0, 0.176, 0), (0.167, 0.261, 0)],
            0.033,
            BRASS,
        )
    elif kind == "bow":
        for side in (-1, 1):
            for j in range(5):
                blade(
                    s,
                    [
                        (0, side * 0.461, 0),
                        (-0.117, side * (0.569 - 0.05 * j), 0),
                        (-0.141 - 0.031 * j, side * (0.811 - 0.061 * j), 0),
                    ],
                    0.033,
                    accent if j % 2 else GOLD,
                )
            fillet(
                s,
                [
                    (0, side * 0.234, 0.03),
                    (-0.098, side * 0.406, 0.029),
                    (0.013, side * 0.574, 0.012),
                    (0.122, side * 0.627, 0),
                ],
                0.011,
                LIGHT,
            )
            setting(s, (-0.041, side * 0.412, 0.044), 0.041, accent)
            for radius, z, c in [(0.045, 0, LEATHER), (0.018, 0.032, GOLD)]:
                s.sweep(
                    [
                        (0, 0, z),
                        (-0.038, side * 0.247, z),
                        (0.027, side * 0.51, z),
                        (0.215, side * 0.716, z),
                        (0.24, side * 0.84, z),
                    ],
                    [radius * 0.8, radius * 1.2, radius, radius * 0.55, 0.0001],
                    c,
                    20,
                )
        # The two moving string halves are attached in traveler.gd.
        stone((0, 0, 0), 0.066)
    elif kind == "crystal":
        upright(-0.354, 0.341, 0.026, STEEL)
        for j in range(-2, 3):
            x = j * 0.124
            y = 0.49 - 0.074 * abs(j)
            path = [(0, 0.143, 0), (x * 0.52, 0.271, 0), (x, y, 0)]
            s.sweep(path, [0.028, 0.022, 0.003], GOLD, 14)
            s.sweep(
                [
                    (x, y - 0.071, 0),
                    (x * 1.17, y + 0.096, 0.023),
                    (x * 1.4, y + 0.48 - abs(j) * 0.122, 0),
                ],
                [0.001, 0.101, 0.001],
                lambda t, a: tint(accent, 0.45 + t * 0.6 + 0.22 * sin(3 * a)),
                9,
                6,
            )
        setting(s, (0, 0.281, 0.024), 0.057, accent)
        stone((0, -0.353, 0), 0.064)
    elif kind == "orb":
        upright(-0.879, 0.804, 0.034, INK)
        for i in range(4):
            a = i * pi / 2
            s.sweep(
                [
                    (
                        0.046 * cos(a + j * 0.49),
                        -0.756 + j * 0.072,
                        0.046 * sin(a + j * 0.49),
                    )
                    for j in range(22)
                ],
                [0.006, 0.009, 0.008],
                GOLD if i % 2 else accent,
                36,
                6,
            )
        for j in range(3):
            a = j * pi / 3
            ring = [
                (
                    0.289 * sin(i * tau / 36),
                    0.973 + 0.312 * cos(i * tau / 36),
                    0.116 * sin(i * tau / 36 + a),
                )
                for i in range(37)
            ]
            s.sweep(ring, [0.011, 0.013], GOLD if j == 1 else STEEL, 44, 7)
        for i in range(9):
            a = i * tau / 9
            stone((0.289 * sin(a), 0.973 + 0.312 * cos(a), 0.034), 0.026)
        stone((0, 0.973, 0), 0.125)
        stone((0, -0.91, 0), 0.042)
    else:
        upright(-0.974, 0.911, 0.038, LEATHER, (0.1, 0.75, 1.0, 0.86, 1.0, 0.84, 1.3))
        for h in [-0.85, -0.78, -0.16, 0.165, 0.63, 0.72, 0.79]:
            upright(h, h + 0.034, 0.049, GOLD, (0.72, 1.0, 0.72))
        for side in (-1, 1):
            arc = 0.136
            s.sweep(
                [
                    (0, 0.72, 0),
                    (side * arc, 0.98, 0),
                    (side * arc, 1.173, 0),
                    (side * 0.026, 1.356, 0),
                ],
                [0.039, 0.024, 0.018, 0.0002],
                GOLD,
                21,
                9,
            )
            for i in range(6):
                blade(
                    s,
                    [
                        (0, 0.867, 0),
                        (side * 0.221, 0.939 - 0.031 * i, 0),
                        (side * (0.41 - 0.035 * i), 1.274 - 0.081 * i, 0),
                    ],
                    0.038,
                    IVORY if i % 2 else GOLD,
                )
            fillet(
                s,
                [
                    (side * 0.221, 0.924, 0),
                    (side * 0.17, 0.772, 0),
                    (side * 0.228, 0.598, 0),
                ],
                0.006,
            )
            stone((side * 0.228, 0.598, 0), 0.029)
        stone((0, 1.054, 0), 0.086)
        stone((0, -0.909, 0), 0.044)
    return s


LOOKS = {
    "warrior": ("d69473", "562e26", "bd3e26"),
    "guardian": ("a56246", "d3c8af", "439caa"),
    "thief": ("c37a56", "322840", "8c4caa"),
    "priest": ("e8b396", "edc887", "ffbf4d"),
    "wizard": ("cc9374", "d4d5de", "4467c5"),
    "archer": ("d8936a", "994826", "409967"),
    "idoll": ("f1b59c", "672e54", "e05289"),
    "magician": ("ad654c", "39235b", "22b5aa"),
    "soldier": ("c08360", "302630", "247868"),
}


def gauntlet(side):
    s = Sculpt()
    s.oval((side * 1.224, 1.866, -0.043), (0.107, 0.077, 0.113), LEATHER)
    for x, rad, length, c in [
        (1.118, 0.098, 0.134, STEEL),
        (1.069, 0.106, 0.021, GOLD),
        (1.159, 0.095, 0.013, BRASS),
    ]:
        s.sweep(
            [
                (side * (x - length / 2), 1.86, -0.043),
                (side * (x + length / 2), 1.86, -0.043),
            ],
            [rad * 0.79, rad, rad, rad * 0.8],
            c,
            8,
            16,
        )
    for i in range(4):
        z = 0.032 - i * 0.047
        reach = (1.353, 1.367, 1.36, 1.338)[i]
        s.sweep(
            [
                (side * 1.236, 1.916, z),
                (side * 1.318, 1.91, z),
                (side * reach, 1.853, z),
                (side * 1.32, 1.796, z),
                (side * 1.276, 1.8, z),
            ],
            [0.023, 0.025, 0.024, 0.022, 0.001],
            tint(LEATHER, 1.3),
            14,
            8,
            axis=(0, 0, 1),
        )
        s.oval((side * 1.304, 1.922, z), (0.031, 0.012, 0.02), BRASS, 10, 6)
    s.sweep(
        [
            (side * 1.186, 1.847, 0.02),
            (side * 1.222, 1.785, 0.042),
            (side * 1.27, 1.777, -0.019),
            (side * 1.303, 1.775, -0.047),
        ],
        [0.035, 0.039, 0.032, 0.001],
        tint(LEATHER, 1.4),
    )
    s.points = [
        (
            side * 1.19 + (x - side * 1.19) * 0.86,
            0.043 + (y - 0.043) * 0.84,
            1.86 + (z - 1.86) * 0.87,
        )
        for x, y, z in s.points
    ]
    return s


def greave(side, leather):
    s = Sculpt()
    x = side * (0.209 if leather else 0.228)
    size = 0.9 if leather else 1.1

    def shell(t, a):
        r = size * (0.081 + 0.03 * t + 0.014 * sin(pi * t))
        return (
            x + r * sin(a),
            0.109 + 0.365 * t + 0.069 * max(cos(a), 0) ** 4 * t,
            -0.011 + r * cos(a),
        )

    s.surface(shell, 12, 24, LEATHER if leather else STEEL)
    for h in (0.045, 0.78, 0.97):
        s.sweep(
            [shell(h, i * tau / 24) for i in range(25)],
            [0.01, 0.012, 0.01],
            GOLD if h == 0.97 else BRASS,
            32,
            7,
            axis=(0, 1, 0),
        )
    for sign in (-1, 1):
        s.sweep(
            [shell(t, sign * (0.035 + 0.59 * t)) for t in (0, 0.26, 0.48, 0.8, 0.98)],
            [0.001, 0.008, 0.015, 0.004],
            BRASS if leather else GOLD,
        )
    return s


def accessories():
    from costumes import belt, boot, crown, tailoring

    bpy.ops.wm.read_factory_settings(use_empty=True)
    material = bpy.data.materials.new("Toph Patina")
    material.use_nodes = True
    material.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.69
    metal = material.copy()
    metal.name = "Toph Inlay"
    shader = metal.node_tree.nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = 0.38
    shader.inputs["Metallic"].default_value = 0.35
    gauntlet(-1).finish("glove_right", metal)
    gauntlet(1).finish("glove_left", metal)
    for side, suffix in [(-1, "right"), (1, "left")]:
        boot(side).finish("boot_" + suffix, material)
        greave(side, False).finish("plate_" + suffix, metal)
        greave(side, True).finish("leather_" + suffix, material)
    kinds = [
        "sword",
        "shield",
        "dagger",
        "staff",
        "orb",
        "bow",
        "harp",
        "crystal",
        "rifle",
    ]
    for (style, colors), kind in zip(LOOKS.items(), kinds, strict=True):
        skin, hair, accent = (
            tuple(v / 255 for v in bytes.fromhex(rgb)) for rgb in colors
        )
        head = Sculpt()
        portrait(head, skin, hair, accent, style)
        coiffure(head, hair, style, accent)
        crown(head, style, accent)
        # Scale the whole portrait so the features stay aligned with the hairline.
        width, length = {
            "warrior": (1.03, 1.04),
            "guardian": (1.11, 1.03),
            "wizard": (0.97, 1.09),
            "archer": (0.96, 1.01),
            "thief": (0.97, 0.97),
            "priest": (1.01, 1.04),
            "idoll": (1.05, 0.95),
            "magician": (1.0, 1.06),
            "soldier": (1.08, 0.99),
        }[style]
        head.points = [
            (x * width * 0.818, y * 0.824, 2.109 + (z - 2.127) * length * 0.79)
            for x, y, z in head.points
        ]
        head.finish("head_" + style, material)
        chest = Sculpt()
        regalia(chest, accent, style)
        tailoring(chest, style, accent)
        chest.finish("collar_" + style, material)
        belt(style, accent).finish("belt_" + style, material)
        weapon(kind, accent).finish("weapon_" + kind, metal)
    export("Finery", export_animations=False)


if __name__ == "__main__":
    for name in ["Warrior", "Ranger", "Cleric", "Rogue", "Wizard", "Monk"]:
        body(name)
    accessories()
