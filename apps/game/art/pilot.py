"""Blender sources for the Warrior study. Coordinates: right, up, forward."""

import gzip
import json
import sys
import zipfile
from collections import defaultdict
from io import BytesIO
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter
from travelers import ART, CLIENT, export


def parse(data):
    points, uv, groups = [], [], defaultdict(list)
    name = "mesh"
    for line in data.splitlines():
        if line.startswith("v "):
            points.append(list(map(float, line.split()[1:4])))
        elif line.startswith("vt "):
            uv.append(tuple(map(float, line.split()[1:3])))
        elif line.startswith("g "):
            name = line.split()[1]
        elif line.startswith("f "):
            groups[name].append(
                [
                    tuple(int(i) - 1 for i in pair.split("/")[:2])
                    for pair in line.split()[1:]
                ]
            )
    return np.array(points), uv, groups


def skinned(name, points, faces, rig, weights, uv=None):
    used = sorted({i for face in faces for i, _ in face})
    indices = {old: i for i, old in enumerate(used)}
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(
        [(points[i][0], -points[i][2], points[i][1]) for i in used],
        [],
        [[indices[i] for i, _ in face] for face in faces],
    )
    mesh.update()
    if uv:
        layer = mesh.uv_layers.new()
        for loop, idx in zip(
            layer.data, (idx for face in faces for _, idx in face), strict=True
        ):
            loop.uv = uv[idx]
    for face in mesh.polygons:
        face.use_smooth = True
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.parent = rig
    obj.modifiers.new("Skin", "ARMATURE").object = rig
    groups = {}
    for old in used:
        for bone, w in weights[old].items():
            if bone not in groups:
                groups[bone] = obj.vertex_groups.new(name=bone)
            groups[bone].add([indices[old]], w, "REPLACE")
    return obj


def face_point(p):
    x, y, z = p
    # Lengthen the neck above the gorget, keeping the seam inside the tunic.
    lift = 0.062 * min(1.0, max(0.0, (y - 6.17) / 0.45))
    return Vector((x * 0.158, 2.127 + (y - 7.326) * 0.153 + lift, (z - 0.385) * 0.151))


def fitted(pack, kind, asset, base):
    stem = f"{kind}/{asset}/{asset}"
    _, uv, groups = parse(pack.read(stem + ".obj").decode())
    scale = np.ones(3)
    points = []
    enabled = False
    for line in pack.read(stem + ".mhclo").decode().splitlines():
        fields = line.split()
        if not fields:
            continue
        if fields[0] in ("x_scale", "y_scale", "z_scale"):
            k = "xyz".index(line[0])
            scale[k] = abs(base[int(fields[1]), k] - base[int(fields[2]), k]) / float(
                fields[3]
            )
        if fields[0] == "verts":
            enabled = True
        if enabled and fields[0].isdigit():
            if len(fields) == 1:
                p = base[int(fields[0])]
            else:
                p = sum(base[int(fields[i])] * float(fields[i + 3]) for i in range(3))
                p += scale * np.array(list(map(float, fields[6:9])))
            points.append(face_point(p))
    return points, uv, [face for group in groups.values() for face in group]


def make_body(cache, rig):
    base, uv, groups = parse((cache / "base.obj").read_text())
    for name, factor in [
        ("caucasian-male-young.target", 0.6),
        ("asian-male-young.target", 0.4),
        ("muscle", 0.72),
    ]:
        with gzip.open(cache / (name + ".gz")) as stream:
            offsets = np.loadtxt(stream)
        base[offsets[:, 0].astype(int)] += offsets[:, 1:] * factor
    # Align each anatomical segment to the existing animation bind pose.
    bones = rig.data.bones

    def joint(name):
        return Vector(
            base[list({i for face in groups["joint-" + name] for i, _ in face})].mean(0)
        )

    segments = {}
    for side, short in (("Left", "l"), ("Right", "r")):
        for key, dst, a, b in [
            ("Arm", "UpperArm", "shoulder", "elbow"),
            ("ForeArm", "LowerArm", "elbow", "hand"),
            ("UpLeg", "UpperLeg", "upper-leg", "knee"),
            ("Leg", "LowerLeg", "knee", "ankle"),
        ]:
            src = joint(short + "-" + a)
            delta = joint(short + "-" + b) - src
            bone = bones[dst + "." + short.upper()]
            start, end = [
                Vector((p.x, p.z, -p.y)) for p in (bone.head_local, bone.tail_local)
            ]
            rot = delta.rotation_difference(end - start)
            segments[side + key] = (
                bone.name,
                src,
                start,
                rot,
                (end - start).length / delta.length,
            )
    weights = defaultdict(lambda: defaultdict(float))
    bound = [Vector((0, 0, 0)) for _ in base]
    for name, entries in json.loads((cache / "weights.mixamo.json").read_text())[
        "weights"
    ].items():
        key = name.split(":")[-1]
        for i, w in entries:
            x, y, z = base[i]
            if key in segments:
                bone, src, start, rot, scale = segments[key]
                p = start + rot @ (Vector(base[i]) - src) * scale
            elif key in ("Head", "Neck"):
                bone = key
                p = face_point(base[i])
            elif key.startswith(("Right", "Left")):
                side = "Right" if key.startswith("Right") else "Left"
                if "Hand" in key:
                    _, src, start, rot, scale = segments[side + "ForeArm"]
                    p = start + rot @ (Vector(base[i]) - src) * scale
                    bone = "Fist." + side[0]
                elif "Shoulder" in key:
                    p = Vector(
                        (x * 0.17, 1.868 + (y - 5.355) * 0.14, (z - 0.24) * 0.155)
                    )
                    bone = "Shoulder." + side[0]
                else:
                    p = Vector(
                        (
                            (x - np.sign(x) * 1.9) * 0.143 + np.sign(x) * 0.205,
                            (y + 8.18) * 0.134,
                            (z - 0.55) * 0.14,
                        )
                    )
                    bone = "Foot." + side[0]
            else:
                bone = {
                    "Hips": "Hips",
                    "Spine": "Abdomen",
                    "Spine1": "Abdomen",
                    "Spine2": "Torso",
                }[key]
                p = Vector((x * 0.155, 1.158 + (y - 0.829) * 0.157, (z - 0.31) * 0.157))
            weights[i][bone] += w
            bound[i] += p * w
    for idx, influences in weights.items():
        total = sum(influences.values())
        bound[idx] /= total
        for joint_name in influences:
            influences[joint_name] /= total
    faces = [
        f
        for f in groups["helper-tights"]
        if all(abs(bound[i].x) < 1.19 and bound[i].y < 2.026 for i, _ in f)
    ]
    skinned("Undercoat", bound, faces, rig, weights, uv)
    faces = [f for f in groups["body"] if all(base[i, 1] > 6.05 for i, _ in f)]
    skinned("Visage", bound, faces, rig, weights, uv)
    with zipfile.ZipFile(cache / "mh.zip") as pack:
        image = Image.open(
            BytesIO(
                pack.read(
                    "skins/young_caucasian_male/young_lightskinned_male_diffuse.png"
                )
            )
        ).convert("RGB")
        mask = Image.new("L", image.size)
        pen = ImageDraw.Draw(mask)
        beard = Image.new("L", image.size)
        stubble = ImageDraw.Draw(beard)
        for f in faces:
            island = [
                (uv[k][0] * image.width, (1 - uv[k][1]) * image.height) for _, k in f
            ]
            pen.polygon(island, 255)
            x, y, z = base[[i for i, _ in f]].mean(0)
            if (
                z > 0.57
                and y > 6.46
                and (
                    y < 6.91 + 0.80 * abs(x)
                    or (7.17 < y < 7.29 and abs(x) < 0.33 and z > 1.32)
                )
            ):
                stubble.polygon(island, 255)
        noise = np.random.default_rng(28).uniform(
            0.14, 0.77, (image.height, image.width)
        )
        grain = (
            0.54 * noise
            + 0.28 * np.roll(noise, 1, axis=0)
            + 0.18 * np.roll(noise, 2, axis=0)
        )
        density = np.asarray(beard.filter(ImageFilter.GaussianBlur(15))) * grain
        image.paste((48, 35, 33), mask=Image.fromarray(density.astype(np.uint8)))
        # Only retain the UV islands used for the face and neck.
        image.paste(
            (178, 118, 90),
            mask=mask.filter(ImageFilter.MaxFilter(11)).point(lambda v: 255 - v),
        )
        image.save(CLIENT / "visage.jpg", quality=96)
        for kind, item, texture, node, size in [
            (
                "hair",
                "short01",
                "hair/short01/short01_diffuse.png",
                "Locks",
                1024,
            ),
            ("eyes", "low-poly", "eyes/materials/green_eye.png", "Iris", 512),
            (
                "eyebrows",
                "eyebrow012",
                "eyebrows/eyebrow012/eyebrow012.png",
                "Brows",
                256,
            ),
            (
                "eyelashes",
                "eyelashes01",
                "eyelashes/eyelashes01/eyelashes01.png",
                "Lashes",
                256,
            ),
        ]:
            pts, mapping, polys = fitted(pack, kind, item, base)
            skinned(node, pts, polys, rig, [{"Head": 1.0}] * len(pts), mapping)
            tex = Image.open(BytesIO(pack.read(texture))).convert("RGBA")
            tex.thumbnail((size, size), Image.Resampling.LANCZOS)
            if node == "Iris":
                tex = ImageEnhance.Color(tex).enhance(0.37)
                light = ImageDraw.Draw(tex)
                for x, y in ((150, 359), (361, 152)):
                    light.ellipse(
                        (x - 21, y - 21, x - 9, y - 9), fill=(247, 244, 226, 255)
                    )
                    light.ellipse(
                        (x - 8, y - 23, x - 4, y - 19), fill=(197, 220, 238, 255)
                    )
            tex.save(CLIENT / (node.lower() + ".png"))


def build(cache):
    bpy.ops.wm.open_mainfile(filepath=str(ART / "Warrior.blend"), use_scripts=False)
    rig = bpy.data.objects["CharacterArmature"]
    for o in list(bpy.context.scene.objects):
        if o != rig:
            bpy.data.objects.remove(o, do_unlink=True)
    make_body(cache, rig)
    export("Knight", export_animation_mode="ACTIONS")


if __name__ == "__main__":
    build(Path(sys.argv[1]))
