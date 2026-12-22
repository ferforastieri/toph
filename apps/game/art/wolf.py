"""Fit a winter coat, muzzle and new jaw to crownjoshua's CC0 wolf."""

import sys
import zipfile
from math import cos, exp, sin
from pathlib import Path
from random import Random

import bpy
import numpy as np
from mathutils import Vector
from PIL import Image, ImageDraw
from travelers import CLIENT, Sculpt, export, tint

CHARCOAL = (0.07, 0.063, 0.062)
CREAM = (0.83, 0.763, 0.641)
SILVER = (0.43, 0.405, 0.369)
SLATE = (0.194, 0.204, 0.229)
RUSSET = (0.526, 0.373, 0.247)


def mix(a, b, t):
    t = min(1.0, max(0.0, t))
    return tuple(x + (y - x) * t for x, y in zip(a, b, strict=True))


def coat(p):
    x, y, z = abs(p.x), -p.y, p.z
    # Silver saddle, light guard hairs along the belly and a charcoal mask.
    saddle = z + 0.16 * sin(3 * y + x) + 0.09 * cos(7 * y - 5 * z)
    c = mix(CREAM, SILVER, (saddle - 1.72) * 1.34)
    c = mix(c, RUSSET, 0.56 * exp(-((saddle - 2.27) ** 2 * 8)))
    c = mix(c, SLATE, (saddle - 2.36) * 1.74)
    c = mix(c, CHARCOAL, 0.56 * exp(-((z - 3.19) ** 2 * 12)))
    if z < 1.85:
        c = mix(c, SILVER, 0.65 * exp(-((z - 1.07) ** 2 * 3)))
        c = mix(c, RUSSET, 0.49 * exp(-((z - 1.52) ** 2 * 4)))
    if y > 1.8:
        head = mix(CREAM, SLATE, (z - 3.29 + 0.12 * cos(x * 10 + y * 4)) * 4.3)
        head = mix(
            head, RUSSET, 0.8 * exp(-((x - 0.365) ** 2 * 52 + (z - 3.57) ** 2 * 35))
        )
        head = mix(head, CREAM, exp(-((x - 0.249) ** 2 * 83 + (z - 3.763) ** 2 * 138)))
        head = mix(
            head,
            CHARCOAL,
            exp(
                -((x - 0.226) ** 2 * 40 + (z - 3.644) ** 2 * 92 + (y - 3.58) ** 2 * 15)
            ),
        )
        head = mix(head, CREAM, (y - 3.56) * 3.9)
        head = mix(head, SILVER, (z - 3.32) * 6 * (1 - x * 4))
        head = mix(head, CHARCOAL, (y - 3.98) * 3.8)
        head = mix(head, CHARCOAL, (3.23 - z) * 10 * min(1, max(0, (y - 3.43) * 4)))
        c = mix(c, head, (y - 1.8) * 1.15)
    if y < -1.45:
        c = mix(c, CHARCOAL, (-y - 2.51) * 1.3)
    return c


def strands():
    rng = Random(29)
    image = Image.new("RGBA", (256, 512), (120, 120, 120, 0))
    pen = ImageDraw.Draw(image)
    for _ in range(112):
        u = rng.uniform(6, 250)
        length = rng.uniform(0.48, 1.0) * (1 - 0.32 * abs(u / 128 - 1))
        drift = rng.gauss(0, 21)
        value = rng.randrange(65, 196)
        for j in range(10):
            t = j * 0.1

            def sample(f, drift=drift, u=u, length=length):
                return (
                    u + (128 - u) * f * f * 0.56 + drift * f,
                    512 - 511 * length * f,
                )

            pen.line(
                [sample(t), sample(t + 0.1)],
                (value, value, value, 255),
                width=2 if j < 6 else 1,
            )
    image.save(CLIENT / "tuft.png")
    # Directional underfur in UV space. Preserve fine guard hairs at grazing angles.
    noise = np.random.default_rng(28).normal(0, 1, (1024, 1024))
    v, u = np.mgrid[:1024, :1024] * np.pi / 512
    # Periodic bend across tufts; stagger short dark roots and pale tips.
    gy, gx = np.mgrid[:1024, :1024]
    bend = (
        11 * np.sin(u * 5 + v * 3)
        + 4 * np.sin(11 * u - 8 * v)
        + 2 * np.cos(15 * v + 8 * u)
    )

    def grain(length, slope):
        comb = sum(np.roll(noise, (round(slope * j), j), (0, 1)) for j in range(length))
        return comb[(gy + bend).astype(int) % 1024, gx] / length**0.5

    fiber = grain(14, 0.12) * 23 + grain(37, 0.24) * 16 + grain(6, 0.55) * 10
    Image.fromarray(np.clip(128 + fiber, 0, 255).astype(np.uint8)).save(
        CLIENT / "pelt.png"
    )


def paint(obj, colors):
    mesh = obj.data
    attr = mesh.color_attributes.new(name="Color", type="BYTE_COLOR", domain="POINT")
    for v, c in zip(attr.data, colors, strict=True):
        v.color = (*c, 1.0)
    mesh.color_attributes.active_color = attr
    for face in mesh.polygons:
        face.use_smooth = True


def bind(obj, rig):
    obj.parent = rig
    obj.matrix_parent_inverse.identity()
    obj.modifiers.new("Skin", "ARMATURE").object = rig


def ruff(body, rig):
    rng = Random(28)
    mesh = bpy.data.meshes.new("Ruff")
    obj = bpy.data.objects.new("Ruff", mesh)
    bpy.context.scene.collection.objects.link(obj)
    groups = [obj.vertex_groups.new(name=g.name) for g in body.vertex_groups]
    coords, faces, colors, parents = [], [], [], []
    for v in body.data.vertices:
        p, n = v.co, v.normal
        if p.z < 1.7 or p.y < -3.44 or rng.random() > 0.74:
            continue
        length = rng.uniform(0.13, 0.29)
        if p.y < -2.95:
            length *= 0.66
        elif p.y < -1.31:
            length *= 1.49
        elif p.y > 1.49:
            length *= 1.61
        direction = Vector(
            (rng.uniform(-0.22, 0.22), 1.0, -0.58 if p.y < 1.47 else -0.18)
        )
        if p.z < 2.25 and p.y < 1.5:
            direction.y = 0.28
        along = (direction - n * direction.dot(n)).normalized()
        across = along.cross(n).normalized()
        start = len(coords)
        hue = tint(coat(p), rng.uniform(0.965, 1.045))
        for t in (0.0, 0.5, 1.0):
            center = p + length * (along * t + n * (-0.057 + 0.37 * t - 0.13 * t * t))
            coords.extend(
                [
                    center + across * (s * (0.114 - 0.096 * t * t) * length)
                    for s in (-1, 1)
                ]
            )
            colors.extend([tint(hue, 0.94 + 0.19 * t)] * 2)
        parents.append(v)
        for k in (start, start + 2):
            faces.append((k, k + 1, k + 3, k + 2))
    mesh.from_pydata(coords, [], faces)
    mesh.update()
    layer = mesh.uv_layers.new()
    for loop in mesh.loops:
        idx = loop.vertex_index % 6
        layer.data[loop.index].uv = (idx % 2, (idx // 2) * 0.5)
    for i, v in enumerate(parents):
        for w in v.groups:
            if w.weight > 0.001:
                groups[w.group].add(list(range(6 * i, 6 * i + 6)), w.weight, "REPLACE")
    paint(obj, colors)
    mesh.normals_split_custom_set_from_vertices(
        [v.normal for v in parents for _ in range(6)]
    )
    bind(obj, rig)


def features(rig, body):
    from mathutils.bvhtree import BVHTree

    tree = BVHTree.FromPolygons(
        [v.co for v in body.data.vertices],
        [list(f.vertices) for f in body.data.polygons],
    )
    face, jaw, ears = Sculpt(), Sculpt(), Sculpt()

    def nose(t, a):
        r = sin(0.002 + 3.137 * t) ** 0.54
        hollow = nostril(t, a)
        return (
            0.153 * r * (0.72 + 0.47 * t) * sin(a),
            3.244 + 0.185 * t,
            4.132 + 0.125 * r * cos(a) + 0.056 * t - 0.031 * hollow,
        )

    def nostril(t, a):
        return exp(-((t - 0.57) ** 2 * 48 + (cos(a) - 0.822) ** 2 * 43))

    face.surface(
        nose,
        20,
        48,
        lambda t, a: tint(CHARCOAL, (0.61 + 0.72 * t) * (1 - 0.98 * nostril(t, a))),
    )
    face.oval((0, 3.181, 3.824), (0.194, 0.041, 0.351), CHARCOAL)
    jaw.oval((0, 3.124, 3.699), (0.216, 0.127, 0.466), CREAM)
    jaw.oval((0, 3.164, 3.798), (0.181, 0.049, 0.361), CHARCOAL)
    jaw.oval((0, 3.196, 3.821), (0.134, 0.036, 0.29), (0.558, 0.181, 0.194))
    for s in (-1, 1):
        # Follow the slope of each eye socket instead of placing a sphere in front.
        def eye(t, a, s=s):
            x = 0.224 + 0.055 * t * sin(a)
            z = (
                3.632
                + 0.056 * t * cos(a) * (1 - 0.47 * abs(sin(a)))
                + 0.31 * (x - 0.224)
            )
            p = tree.ray_cast((s * x, -5, z), (0, 1, 0))[0]
            return (p.x, p.z, -p.y + 0.005 + 0.028 * (1 - t * t))

        def pigment(t, a):
            r = ((t * sin(a) * 1.62) ** 2 + (t * cos(a)) ** 2) ** 0.5
            if r < 0.48 or r > 0.91:
                return CHARCOAL
            return tint((0.95, 0.57, 0.16), 0.84 - 0.29 * cos(a))

        start = len(face.faces)
        face.surface(eye, 12, 32, pigment)
        if s < 0:
            face.faces[start:] = [f[::-1] for f in face.faces[start:]]
        face.oval(eye(0.38, 0.34), (0.007, 0.007, 0.007), (1.0, 1.0, 1.0), 8, 4)
        face.sweep(
            [
                (s * 0.103, 3.19, 4.109),
                (s * 0.184, 3.174, 3.85),
                (s * 0.2, 3.175, 3.54),
            ],
            [0.01, 0.019, 0.005],
            CHARCOAL,
            13,
            8,
        )
        for j in range(6):
            for sculpt, up, z in [(face, -1, 3.194), (jaw, 1, 3.182)]:
                y = 4.071 - j * 0.074 + up * 0.026
                x = s * (0.113 + j * 0.007)
                sculpt.sweep(
                    [(x, z, y), (x, z + up * (0.114 if j == 1 else 0.056), y - 0.023)],
                    [0.035, 0.0001],
                    CREAM,
                    4,
                    7,
                )

        def ear(t, a, s=s):
            r = (1.0 - t) ** 0.61
            return (
                s * (0.296 + 0.126 * t) + 0.239 * r * sin(a),
                3.716 + 0.551 * t,
                3.146 - 0.11 * t + 0.144 * r * cos(a) - 0.144 * r * max(0, cos(a)) ** 6,
            )

        ears.surface(
            ear,
            16,
            32,
            lambda t, a: (
                mix(
                    mix(SLATE, CREAM, exp(-((cos(a) - 0.62) ** 2) * 31)),
                    (0.429, 0.282, 0.196),
                    max(0, cos(a)) ** 8,
                )
                if t < 0.89
                else SLATE
            ),
        )
    for part, name, sculpt in [
        ("Mask", "Head", face),
        ("Fangs", "Jaw", jaw),
        ("Ears", "Head", ears),
    ]:
        sculpt.finish(part, bpy.data.materials.new(name))
        obj = bpy.data.objects[part]
        if part in ("Ears", "Fangs"):
            fur_uv(obj.data)
        obj.vertex_groups.new(name=name).add(
            list(range(len(obj.data.vertices))), 1.0, "REPLACE"
        )
        bind(obj, rig)


def fur_uv(mesh):
    # Two projections in bind space avoid a stretched seam on the snout
    # and keep the grain anchored as the skinned legs flex.
    side = mesh.uv_layers.new()
    front = mesh.uv_layers.new()
    for loop in mesh.loops:
        p = mesh.vertices[loop.vertex_index].co
        side.data[loop.index].uv = (
            p.y * 0.42 + p.x * 0.09,
            p.z * 0.44 + 0.13 * p.y + 0.085 * p.x,
        )
        front.data[loop.index].uv = (p.z * 0.55 - 0.21 * p.y, p.x * 0.59 + 0.11 * p.z)


def paws(rig):
    toes = Sculpt()
    weights = []
    for side, sign in [("L", 1), ("R", -1)]:
        for leg, x, y in [("front", 0.36, 1.621), ("back", 0.46, -1.552)]:
            toes.oval(
                (sign * x, 0.157, y), (0.213, 0.147, 0.255), tint(CREAM, 0.91), 14, 7
            )
            for i in range(4):
                u = sign * x + (i - 1.5) * 0.103
                v = y + 0.173 - 0.05 * abs(i - 1.5)
                toes.oval((u, 0.104, v), (0.078, 0.109, 0.166), CREAM, 10, 6)
                toes.sweep(
                    [
                        (u, 0.091, v + 0.124),
                        (u, 0.075, v + 0.159),
                        (u, 0.038, v + 0.19),
                    ],
                    [0.032, 0.023, 0.001],
                    CHARCOAL,
                    4,
                    6,
                    axis=(1, 0, 0),
                )
            weights.append((leg + " paw." + side, len(toes.points)))
    toes.finish("Paws", bpy.data.materials.new("Claws"))
    obj = bpy.data.objects["Paws"]
    fur_uv(obj.data)
    first = 0
    for name, end in weights:
        obj.vertex_groups.new(name=name).add(list(range(first, end)), 1.0, "REPLACE")
        first = end
    bind(obj, rig)


def build(cache):
    import bmesh

    with zipfile.ZipFile(cache / "wolf.zip") as pack:
        path = cache / "wolf.blend"
        path.write_bytes(pack.read("Wolf/Rigged/Wolf.blend"))
    bpy.ops.wm.open_mainfile(filepath=str(path), use_scripts=False)
    body = bpy.data.objects["Wolf"]
    rig = body.parent
    for obj in list(bpy.context.scene.objects):
        if obj not in (body, rig):
            bpy.data.objects.remove(obj, do_unlink=True)
    for bone in rig.pose.bones:
        for constraint in list(bone.constraints):
            bone.constraints.remove(constraint)
        bone.matrix_basis.identity()
    rig.animation_data_clear()
    for obj in (body, rig):
        obj.select_set(False)
    body.name = "Pelt"
    body.data.name = "Pelt"
    body.modifiers.remove(body.modifiers["Armature"])
    world = body.matrix_world.copy()
    body.parent = None
    body.matrix_world.identity()
    rig.data.transform(rig.matrix_world)
    rig.matrix_world.identity()
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    bones = rig.data.edit_bones
    for bone in list(bones):
        if "IK" in bone.name or "Control" in bone.name or "knee" in bone.name:
            bones.remove(bone)
    jaw = bones.new("Jaw")
    jaw.head = (0, -3.439, 3.2)
    jaw.tail = (0, -4.14, 3.1)
    jaw.parent = bones["Head"]
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.context.view_layer.objects.active = body
    bm = bmesh.new()
    bm.from_mesh(body.data)
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.index < 25], context="VERTS")
    bm.to_mesh(body.data)
    bm.free()
    bpy.ops.object.modifier_apply(modifier="Mirror")
    body.data.transform(world)
    # Replace the detached source eyes and pinnae. Build up the neck, paws and tail.
    for v in body.data.vertices:
        p = v.co
        if p.z < 1.84:
            center = (0.36 if p.y < 0 else 0.46) * np.sign(p.x)
            p.x = center + (p.x - center) * 1.35
            if p.y < 0:
                p.y = -1.46 + (p.y + 1.46) * 1.29
        elif p.y > 1.4 and p.z > 2.37:
            p.x *= 1.29
            p.z = 2.8 + (p.z - 2.8) * 1.28
        elif p.y < -1.76:
            p.x *= 1.26 if p.y > -3.5 else 1.15
            if p.y < -3.53:
                p.z = max(3.143, p.z)
                if p.z < 3.32:
                    p.x *= 1.14
    for group in list(body.vertex_groups):
        if group.name not in rig.data.bones:
            body.vertex_groups.remove(group)
    smooth = body.modifiers.new("Smooth", "SUBSURF")
    smooth.levels = 2
    bpy.ops.object.modifier_apply(modifier="Smooth")
    for vertex in body.data.vertices:
        p = vertex.co
        if p.y < -2.8:
            # Fill out the masseter and draw the cheek down into the hinge.
            cheek = exp(-((p.y + 3.08) ** 2 * 6 + (p.z - 3.24) ** 2 * 7))
            p.x *= 1.0 + 0.27 * cheek
            p.z -= 0.17 * cheek
            if p.y < -3.68:
                p.z += 0.057 * exp(-((p.z - 3.42) ** 2 * 36))
                p.x *= 1.0 + 0.14 * exp(-((p.z - 3.24) ** 2 * 34))
            p.y -= 0.156 * exp(
                -(
                    (abs(p.x) - 0.25) ** 2 * 43
                    + (p.z - 3.755) ** 2 * 208
                    + (p.y + 3.47) ** 2 * 7
                )
            )
        if p.z < 1.87:
            p += (
                vertex.normal
                * (0.024 + 0.048 * exp(-((p.z - 1.57) ** 2 * 7)))
                * min(1.0, p.z * 2.0)
            )
        elif -2.8 < p.y < -0.65:
            ruff_factor = exp(-((p.y + 1.92) ** 2 * 2))
            p.x *= 1.0 + 0.22 * ruff_factor
            p.z += 0.21 * ruff_factor * (p.z - 2.73)
    body.data.update()
    body.data.materials.clear()
    body.data.materials.append(bpy.data.materials.new("Pelt"))
    body.data.validate()
    paint(body, [coat(v.co) for v in body.data.vertices])
    fur_uv(body.data)
    bind(body, rig)
    ruff(body, rig)
    features(rig, body)
    paws(rig)
    strands()
    export("Direwolf", export_animations=False)


if __name__ == "__main__":
    build(Path(sys.argv[1]))
