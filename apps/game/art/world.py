"""Bake street, relief and channel maps. Python 3.11, NumPy 1.26.4, Pillow 13."""

from itertools import pairwise
from math import atan2, cos, degrees, hypot, pi, sin
from pathlib import Path
from random import Random

import numpy as np
from districts import PLANS
from PIL import Image, ImageDraw, ImageFilter

OUTPUT = Path(__file__).resolve().parents[1] / "client/atlas"
GRID = [
    ["umbra", "nivalis", "serena", "faeloria", "astralis"],
    ["valdoria", "aurora", "solmar", "sapientia", "ignis"],
    ["feralia", "corsaria", "marea", "palmara", "kharun"],
]
X = [-5030, -2300, 0, 2650, 5050]
Z = [-2610, 0, 2320]
CENTERS = {name: (X[i], Z[j]) for j, row in enumerate(GRID) for i, name in enumerate(row)}


def curve(points):
    """Catmull-Rom, clamped at the gates."""
    vertices = np.array([points[0], *points, points[-1]], dtype=float)
    for a, b, c, d in zip(vertices, vertices[1:], vertices[2:], vertices[3:]):
        for t in np.linspace(0.0, 1.0, 32, endpoint=False):
            yield (
                2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * (b - c) + d - a) * t**3
            ) / 2
    yield vertices[-1]


def channels(name, x, z):
    """Signed distance to the shore. Only the paths cross open water."""
    if name == "serena":
        return np.maximum.reduce(
            [
                r - np.hypot(x - u, z - v)
                for u, v, r in [
                    (0, 0, 20),
                    (-61, 0, 21),
                    (62, 0, 21),
                    (0, -74, 25),
                    (61, -70, 21),
                    (-58, 73, 22),
                    (0, 65, 21),
                ]
            ]
        )
    if name == "marea":
        return np.minimum(np.hypot(x, z + 32) - 24, np.hypot(x - 4, z - 42) - 16)
    if name == "corsaria":
        return 14 + 5 * np.sin(x * 0.064) - z
    if name == "palmara":
        return 73 - np.hypot(x * 0.8, z + 4) - 3 * np.sin(x * 0.15)
    if name == "kharun":
        return abs(x - 12 - 14 * np.sin(z * 0.067)) - 6
    if name == "feralia":
        return abs(z - 18 - 11 * np.sin(x * 0.052)) - 7.4
    if name == "faeloria":
        return np.minimum(np.hypot(x - 9, z + 34) - 23, abs(z - 43 - 9 * np.sin(x * 0.052)) - 5)
    if name == "ignis":
        return np.minimum(abs(x + 32 + 5 * np.cos(z * 0.071)) - 4, abs(z - 30 - 4 * np.sin(x * 0.1)) - 3.6)
    if name == "sapientia":
        return abs(z - 61 + 13 * np.sin(x * 0.069)) - 4.5
    if name == "valdoria":
        return abs(z - 49 - 9 * np.sin(x * 0.06)) - 4
    if name == "umbra":
        return np.hypot(x + 42, z - 35) - 11
    return np.full_like(x, 100.0)


def relief(name, x, z):
    if name == "serena":
        return np.clip((abs(z) - 10) * 0.45, 0, 20) * (1 - 0.6 * np.clip(abs(x) / 60, 0, 1))
    if name in ("sapientia", "faeloria", "nivalis", "valdoria", "palmara", "umbra"):
        return np.clip((-z - 15) * 0.35, 0, 11) * np.clip((90 - abs(x)) / 40, 0, 1)
    if name == "kharun":
        return np.clip((-x - 4) * 0.19, 0, 5)
    if name == "feralia":
        return np.clip((-x - 12) * 0.22, 0, 6)
    if name == "corsaria":
        return np.clip((-z - 18) * 0.32, 0, 8)
    if name == "astralis":
        return np.clip((x - 39) * 0.28, 0, 5)
    return np.zeros_like(x)


def cuts(water, w, d):
    """Merge adjacent metre-wide rows so the server needs only AABBs."""
    spans = {}
    for j, row in enumerate(water[1::2, 1::2]):
        edges = np.flatnonzero(np.diff(np.r_[False, row, False])).tolist()
        current = set(zip(edges[::2], edges[1::2]))
        for a, b in list(spans):
            if (a, b) not in current:
                first = spans.pop((a, b))
                yield (a + b) / 2 - w, (first + j) / 2 - d, (b - a) / 2, (j - first) / 2
        for span in sorted(current):
            spans.setdefault(span, j)
    for (a, b), first in spans.items():
        yield (a + b) / 2 - w, first / 2, (b - a) / 2, d - first / 2


def plan(name, lines):
    rng = Random(name)
    (w, d), tree, paths, buildings = PLANS[name]
    lines.append(f"city {name} {CENTERS[name][0]} {CENTERS[name][1]} {w} {d} {tree}")
    if name == "solmar":
        return
    z, x = np.mgrid[-d:d:0.5, -w:w:0.5]
    routes = Image.new("L", (4 * w, 4 * d))
    brush = ImageDraw.Draw(routes)
    streets = []
    for path in paths:
        route = path if name == "astralis" else list(curve(path))
        brush.line(
            [(round(2 * (u + w)), round(2 * (v + d))) for u, v in route],
            255,
            width=18 if name in ("aurora", "astralis", "corsaria") else 14,
            joint="curve",
        )
        streets.extend(route)
    if name in ("aurora", "ignis"):
        for r in [19, 58, 79] if name == "aurora" else [34]:
            brush.ellipse(((w - r) * 2, (d - r) * 2, (w + r) * 2, (d + r) * 2), outline=255, width=14)
            streets.extend([(r * sin(a), r * cos(a)) for a in np.linspace(0, 2 * pi, 80)])
    path = np.array(routes.filter(ImageFilter.GaussianBlur(1.32)))
    shore = channels(name, x, z)
    edge = np.minimum(w - abs(x), d - abs(z))
    height = relief(name, x, z) * np.clip((edge - 3) / 20, 0, 1)
    if name != "serena":
        height *= np.clip((shore + 1) / 9, 0, 1)
    if name == "serena":
        height += 6 * np.clip(edge / 18, 0, 1)
    if name == "corsaria":
        for pier in [-66, -33, 0, 41, 70]:
            path[(abs(x - pier) < 3) & (z > 0) & (z < 48)] = 255
    water = (shore < 0) & (path < 115)
    if name == "nivalis":
        # The rink is traversable; only the banks get trees and buildings.
        shore = np.hypot(x + 3, z - 37) - 20
    texture = np.zeros((*x.shape, 3), dtype=np.uint8)
    texture[:, :, 0] = path
    texture[:, :, 2] = np.where(shore < 0, 145, np.clip(115 - shore * 17, 0, 115))
    texture[water, 2] = 255
    for u, v, a, b in cuts(water, w, d):
        lines.append(f"cut {u:g} {v:g} 0 {a:g} {b:g} 1 1 1")

    used = [(0, 0, 3, 3)]

    def place(model, u, v, a, b, h, yaw=0, scale=1, stretch=1, *, force=False, gap=1):
        u, v = round(u, 1), round(v, 1)
        rx, rz = a * scale, (b or a) * scale
        if not force:
            if abs(u) + rx > w - 2 or abs(v) + rz > d - 2:
                return False
            if any(abs(u - i) < rx + l + gap and abs(v - j) < rz + m + gap for i, j, l, m in used):
                return False
            j, i = round(2 * (v + d)), round(2 * (u + w))
            if shore[j, i] < max(rx, rz) + 0.8 or path[j, i] > 15:
                return False
        if model in ("casa", "loja", "farol"):
            model = name + "_" + model
        if model == "farol_porto":
            model = "farol"
        if a:
            used.append((u, v, rx, rz))
        if h > 7 and rx >= 3 and model != "vulcao":
            # Seat the entire building on its own terrace.
            j, i = round(2 * (v + d)), round(2 * (u + w))
            k = np.maximum(abs(x - u) - rx, abs(z - v) - rz)
            height[:] += (height[j, i] - height) * np.clip(1 - k / 7, 0, 1)
        lines.append(
            f"{model} {u:g} {v:g} {yaw} {rx:.2f} {b * scale:.2f} "
            f"{h * scale * stretch:.2f} {scale} {stretch}"
        )
        return True

    for item in buildings:
        place(*item, force=True)
        # Keep the arch traversable while blocking its two supports.
        radius = {"estandarte": 3.35, "arco_perola": 3.5, "dutos": 7}.get(item[0])
        if radius:
            yaw = item[6] if len(item) > 6 else 0
            scale = item[7] if len(item) > 7 else 1
            for side in [-1, 1]:
                length = radius * side * scale
                place(
                    "post",
                    item[1] + cos(yaw * pi / 180) * length,
                    item[2] - sin(yaw * pi / 180) * length,
                    0.7,
                    0,
                    8,
                    scale=scale,
                    force=True,
                )
    if name == "aurora":
        for side in [-1, 1]:
            for k in range(-7, 8):
                if k:
                    place("muralha", k * 12, side * 93, 6, 1.5, 9, force=True)
                    place("muralha", side * 93, k * 12, 1.5, 6, 9, 90, force=True)
            for corner in [-1, 1]:
                place("torre", side * 92, corner * 92, 3, 0, 24, scale=1.56, force=True)
    elif name == "umbra":
        for i in range(5):
            for j in range(4):
                place("lapides", 23 + i * 6, 22 + j * 6, 1.3, 2, 1.6, rng.randrange(-20, 20))
    elif name == "corsaria":
        for i, u in enumerate([-66, -33, 0, 41, 70]):
            for v in [22, 32, 43]:
                place("trapiche", u, v, 0, 0, 0, 90, 1.06, force=True)
            place("galeao", u + 10, 35, 0, 0, 0, 86 + i * 2, 1.25, force=True)
    elif name == "palmara":
        place("trapiche", 4, 70, 0, 0, 0, 90, 1.18, force=True)
        place("galeao", 16, 79, 0, 0, 0, 12, 0.89, force=True)
    elif name == "valdoria":
        for a, b in [(-82, -53), (67, -43), (-71, 72), (55, 73)]:
            for i in range(-2, 3):
                for j in range(-2, 3):
                    place("trigo", a + 6 * i, b + 6 * j, 2.9, 2.9, 0, gap=0)
            for i in [-10, 0, 10]:
                place("cerca", a + i, b + 16, 5, 0.2, 1.5, gap=0)
    elif name == "sapientia":
        for i in range(5):
            for j in range(5):
                place("limoeiro", -78 + i * 10, 64 + j * 9, 1.42, 0, 8)
    elif name == "nivalis":
        for i in range(16):
            a = i * pi / 8
            place("lampiao", -3 + 22 * cos(a), 37 + 22 * sin(a), 0.4, 0, 4)

    count = 0
    if name != "serena":
        for _ in range(680):
            u, v = rng.randint(-w, w), rng.randint(-d, d)
            px, pz = min(streets, key=lambda p: (p[0] - u) ** 2 + (p[1] - v) ** 2)
            if not 10 < hypot(px - u, pz - v) < (25 if name in ("aurora", "corsaria", "ignis") else 19):
                continue
            yaw = round(degrees(atan2(px - u, pz - v)))
            if name == "astralis":
                yaw = round(yaw / 90) * 90
            model = rng.choice(["loja", "casa", "casa"])
            if name == "nivalis" and abs(u) < 13 and v < 0:
                continue
            if name == "valdoria" and model == "casa" and abs(u) > 40:
                model = "celeiro" if v > 0 else "loja"
            if name == "palmara" and abs(u) < 14 and v > 0:
                continue
            size = rng.choice([0.79, 0.89, 1.0, 1.14])
            if place(
                model,
                u,
                v,
                6.7 if model == "celeiro" else 4.9,
                0,
                12,
                yaw,
                size,
                rng.choice([0.88, 1.0, 1.12]),
                gap=3,
            ):
                count += 1
                if count >= (46 if name in ("aurora", "corsaria", "ignis") else 28):
                    break
    # Region-specific understory; keep the foreground open and the paths clear.
    accents = {
        "umbra": ["cogumelos", "abeto", "lapides"],
        "nivalis": ["cristais", "rochas"],
        "serena": ["abeto", "rochas"],
        "faeloria": ["lotus", "canteiro", "cogumelos"],
        "astralis": ["rochas", "antena"],
        "valdoria": ["capim", "limoeiro", "canteiro"],
        "aurora": ["canteiro", "lampiao"],
        "sapientia": ["canteiro", "limoeiro", "capim"],
        "ignis": ["cristais", "barril"],
        "feralia": ["sumauma", "capim", "rochas"],
        "corsaria": ["caixote", "barril"],
        "marea": ["anemona", "cristais", "lotus"],
        "palmara": ["canteiro", "capim", "rochas"],
        "kharun": ["rochas", "caixote"],
    }[name]
    for i in range(410 if name in ("umbra", "feralia", "sapientia", "nivalis") else 205):
        u, v = rng.randint(-w, w), rng.randint(-d, d)
        if hypot(u, v) < 14 or (abs(u) < 6 and v < -8 and name in ("nivalis", "serena")):
            continue
        model = tree if i % 3 or name == "serena" else rng.choice(accents)
        size = rng.choice([0.64, 0.84, 1.03, 1.26])
        if model in ("canteiro", "capim"):
            place(model, u, v, 1, 0, 0, rng.randrange(360), size)
        else:
            r = {"antena": 6, "sumauma": 3, "anemona": 3, "rochas": 1.7, "cogumelos": 3}.get(model, 1)
            place(model, u, v, r, 0, 7, rng.randrange(360), size, gap=4)
    height *= np.clip((edge - 2) / 5, 0, 1)
    texture[:, :, 1] = np.clip(32 + height * 8, 0, 255).round().astype(np.uint8)
    Image.fromarray(texture).save(OUTPUT / (name + ".png"))


def road(start, end):
    rng = Random(start + end)
    x, z = CENTERS[start]
    u, v = CENTERS[end]
    axis = int(x == u)
    first, last = PLANS[start][0][axis], PLANS[end][0][axis]
    if start == "solmar" and axis:
        first -= 12
    length = u - x + v - z - first - last
    amplitude = rng.randint(71, 146)
    phase = rng.random() * pi
    nodes = []
    for i in range(41):
        t = max(0, min(1, (i - 2) / 36))
        offset = round(amplitude * sin(pi * t) ** 2 * (sin(4 * pi * t + phase) + 0.38 * sin(8 * pi * t)))
        distance = first + round(length * i / 40)
        dx, dz = (offset, distance) if axis else (distance, offset)
        nodes.append((x + dx, z + dz))
    return nodes


def main():
    lines = [
        "# city id x z half_width half_depth flora",
        "# module local_x local_z yaw half_width half_depth height scale vertical_multiplier",
    ]
    for name in PLANS:
        plan(name, lines)
    lines.append("# road from to half_width x0 z0 ... x40 z40")
    total = 0
    for j, row in enumerate(GRID):
        for i, start in enumerate(row):
            for a, b in [(i + 1, j), (i, j + 1)]:
                if a >= len(row) or b >= len(GRID) or (GRID[b][a] == "solmar" and b != j):
                    continue
                end = GRID[b][a]
                nodes = road(start, end)
                length = sum(hypot(u - x, v - z) for (x, z), (u, v) in pairwise(nodes))
                print(f"{start:10} → {end:10} {length:7.1f} m")
                total += length
                lines.append(f"road {start} {end} 5.6 " + " ".join(f"{x} {z}" for x, z in nodes))
    print(f"Total: {total:.1f} m")
    (OUTPUT / "world.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
