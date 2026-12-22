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
CREAM = (0.78, 0.726, 0.61)
SILVER = (0.43, 0.418, 0.401)
SLATE = (0.177, 0.182, 0.194)


def mix(a, b, t):
    t = min(1.0, max(0.0, t))
    return tuple(x + (y - x) * t for x, y in zip(a, b, strict=True))


def coat(p):
    x, y, z = abs(p.x), -p.y, p.z
    # Silver saddle, light guard hairs along the belly and a charcoal mask.
    c = mix(CREAM, SILVER, (z - 1.62) * 0.88)
    c = mix(c, SLATE, (z - 2.66 + 0.21 * sin(3 * y)) * 1.48)
    if y > 1.8:
        head = mix(CREAM, SLATE, (z - 3.4 + 0.05 * exp(-((y - 3.5) ** 2) * 5)) * 4.8)
        head = mix(head, CREAM, exp(-((x - 0.249) ** 2 * 83 + (z - 3.763) ** 2 * 138)))
        head = mix(
            head,
            CHARCOAL,
            exp(
                -((x - 0.226) ** 2 * 40 + (z - 3.644) ** 2 * 92 + (y - 3.58) ** 2 * 15)
            ),
        )
        head = mix(head, CREAM, (y - 3.56) * 2.9)
        head = mix(head, SLATE, (y - 3.61) * 2.7 * (1 - x * 5))
        c = mix(c, head, (y - 1.8) * 1.15)
    if y < -1.45:
        c = mix(c, CHARCOAL, (-y - 2.51) * 1.3)
    return c


def strands():
    rng = Random(29)
    image = Image.new("RGBA", (256, 512), (120, 120, 120, 0))
    pen = ImageDraw.Draw(image)
    for _ in range(173):
        u = rng.uniform(0, 256)
        length = rng.uniform(0.48, 1.0) * (1 - 0.32 * abs(u / 128 - 1))
        drift = rng.gauss(0, 30)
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
    noise = np.random.default_rng(28).normal(0, 1, (512, 512))
    fiber = sum(np.roll(noise, (j // 5, j), (0, 1)) for j in range(11))
    Image.fromarray(np.clip(128 + fiber * 9, 0, 255).astype(np.uint8)).save(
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
            (rng.uniform(-0.3, 0.3), 1.0, -0.75 if p.y < 1.47 else -0.18)
        )
        along = (direction - n * direction.dot(n)).normalized()
        across = along.cross(n).normalized()
        start = len(coords)
        hue = tint(coat(p), rng.uniform(0.87, 1.1))
        for t in (0.0, 0.5, 1.0):
            center = p + length * (along * t + n * (-0.034 + 0.33 * t - 0.15 * t * t))
            coords.extend([center + across * (s * 0.17 * length) for s in (-1, 1)])
            colors.extend([tint(hue, 0.81 + 0.27 * t)] * 2)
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
    face.oval((0, 3.359, 4.198), (0.156, 0.106, 0.093), CHARCOAL)
    face.oval((0, 3.181, 3.824), (0.194, 0.041, 0.351), CHARCOAL)
    jaw.oval((0, 3.123, 3.699), (0.216, 0.121, 0.466), CREAM)
    jaw.oval((0, 3.164, 3.798), (0.181, 0.049, 0.361), CHARCOAL)
    jaw.oval((0, 3.196, 3.821), (0.134, 0.036, 0.29), (0.558, 0.181, 0.194))
    for s in (-1, 1):
        face.oval(
            (s * 0.082, 3.368, 4.274), (0.037, 0.023, 0.011), (0.011, 0.009, 0.01)
        )

        # Follow the slope of each eye socket instead of placing a sphere in front.
        def eye(t, a, s=s):
            x = 0.232 + 0.064 * t * sin(a)
            z = 3.645 + 0.054 * t * cos(a) + 0.37 * (x - 0.232)
            p = tree.ray_cast((s * x, -5, z), (0, 1, 0))[0]
            return (p.x, p.z, -p.y + 0.005 + 0.028 * (1 - t * t))

        def pigment(t, a):
            r = ((t * sin(a) * 1.62) ** 2 + (t * cos(a)) ** 2) ** 0.5
            if r < 0.47 or r > 0.84:
                return CHARCOAL
            return tint((0.92, 0.593, 0.213), 0.78 + 0.21 * cos(a))

        start = len(face.faces)
        face.surface(eye, 12, 32, pigment)
        if s < 0:
            face.faces[start:] = [f[::-1] for f in face.faces[start:]]
        face.oval(eye(0.38, 0.34), (0.008, 0.009, 0.008), CREAM, 8, 4)
        face.sweep(
            [
                (s * 0.103, 3.181, 4.109),
                (s * 0.188, 3.15, 3.85),
                (s * 0.215, 3.14, 3.54),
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
                s * (0.287 + 0.143 * t) + 0.226 * r * sin(a),
                3.716 + 0.616 * t,
                3.146 - 0.11 * t + 0.144 * r * cos(a) - 0.144 * r * max(0, cos(a)) ** 6,
            )

        ears.surface(
            ear,
            16,
            32,
            lambda t, a: (
                mix(
                    mix(SLATE, CREAM, exp(-((cos(a) - 0.62) ** 2) * 31)),
                    (0.26, 0.165, 0.13),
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
            uv = obj.data.uv_layers.new()
            for loop in obj.data.loops:
                p = obj.data.vertices[loop.vertex_index].co
                uv.data[loop.index].uv = (p.z * 0.87, p.x * 0.86 + p.y * 0.41)
        obj.vertex_groups.new(name=name).add(
            list(range(len(obj.data.vertices))), 1.0, "REPLACE"
        )
        bind(obj, rig)


def paws(rig):
    toes = Sculpt()
    weights = []
    for side, sign in [("L", 1), ("R", -1)]:
        for leg, x, y in [("front", 0.36, 1.621), ("back", 0.46, -1.552)]:
            toes.oval((sign * x, 0.157, y), (0.213, 0.147, 0.255), SILVER, 14, 7)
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
            cheek = exp(-((p.y + 3.19) ** 2 * 5 + (p.z - 3.24) ** 2 * 7))
            p.x *= 1.0 + 0.19 * cheek
            p.z -= 0.116 * cheek
            p.y -= 0.156 * exp(
                -(
                    (abs(p.x) - 0.25) ** 2 * 43
                    + (p.z - 3.755) ** 2 * 208
                    + (p.y + 3.47) ** 2 * 7
                )
            )
        if p.z < 1.87:
            p += vertex.normal * 0.049 * min(1.0, p.z * 2.0)
    body.data.update()
    body.data.materials.clear()
    body.data.materials.append(bpy.data.materials.new("Pelt"))
    body.data.validate()
    paint(body, [coat(v.co) for v in body.data.vertices])
    uv = body.data.uv_layers.new()
    for loop in body.data.loops:
        p = body.data.vertices[loop.vertex_index].co
        uv.data[loop.index].uv = (p.y * 0.49 + p.x * 0.18, p.z * 0.56 + abs(p.x) * 0.29)
    bind(body, rig)
    ruff(body, rig)
    features(rig, body)
    paws(rig)
    strands()
    export("Direwolf", export_animations=False)


if __name__ == "__main__":
    build(Path(sys.argv[1]))
