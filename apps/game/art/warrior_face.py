"""Draw the face in local millimetres, then project onto the sculpt in warrior.py."""

from math import pi

import numpy as np
from PIL import Image, ImageDraw


def paint_face(path):
    size = 2048
    # This square covers 480 mm on the bind mesh. Positive x is anatomical left.
    y, x = np.mgrid[0:size, 0:size].astype(np.float32)
    x = x * 480 / size - 240
    y = 2500 - y * 480 / size
    canvas = np.zeros((size, size, 3), dtype=np.float32)
    canvas[:] = (250, 200, 160)

    def glaze(color, opacity):
        canvas[:] += (np.asarray(color, dtype=np.float32) - canvas) * opacity[
            :, :, None
        ]

    def wash(cx, cy, rx, ry, color, strength):
        glaze(
            color,
            strength * np.exp(-(((abs(x) - cx) / rx) ** 2 + ((y - cy) / ry) ** 2)),
        )

    wash(130, 2240, 39, 195, (161, 74, 67), 0.43)
    wash(0, 2186, 86, 120, (255, 226, 182), 0.72)
    wash(0, 2070, 120, 25, (210, 107, 81), 0.42)
    wash(68, 2247, 56, 31, (139, 54, 51), 0.54)
    wash(75, 2211, 44, 24, (236, 97, 67), 0.32)
    wash(72, 2217, 26, 7, (255, 227, 186), 0.54)
    wash(0, 2180, 18, 12, (203, 73, 52), 0.39)
    wash(12, 2199, 8, 23, (181, 78, 61), 0.21)
    wash(0, 2135, 37, 7, (183, 57, 52), 0.42)
    wash(0, 2122, 26, 4, (172, 76, 60), 0.42)
    wash(0, 2110, 20, 6, (255, 240, 202), 0.61)
    glaze((175, 75, 55), np.clip((y - 2284 + 0.12 * abs(x)) / 127, 0, 0.54))
    image = Image.fromarray(canvas.astype(np.uint8))
    brush = ImageDraw.Draw(image)

    def pixel(a, b):
        return round((240 + a) * size / 480), round((2500 - b) * size / 480)

    def curve(points, side=1):
        # Quadratic strokes joined at the midpoint of consecutive controls.
        p = np.array(points, dtype=float)
        p[:, 0] *= side
        mid = (p[:-1] + p[1:]) * 0.5
        nodes = np.vstack([p[0], mid, p[-1]])
        return [
            pixel(
                *((1 - t) ** 2 * nodes[i] + 2 * t * (1 - t) * v + t * t * nodes[i + 1])
            )
            for i, v in enumerate(p)
            for t in np.linspace(0, 1, 10)
        ]

    def shape(c, points, side=1):
        brush.polygon(curve(points, side), c)

    def stroke(c, w, points, side=1):
        brush.line(curve(points, side), c, width=round(w * size / 480), joint="curve")

    def spot(a, b, rx, ry, c):
        brush.ellipse([pixel(a - rx, b + ry), pixel(a + rx, b - ry)], fill=c)

    for side in (-1, 1):
        # Deliberately uneven brows, tapered outer lash and a warm under-lid.
        offset = 2 if side == 1 else -1
        shape(
            "#773d33",
            [
                (18, 2242),
                (36, 2264),
                (79, 2269),
                (101, 2264),
                (93, 2240),
                (71, 2225),
                (40, 2226),
                (25, 2232),
            ],
            side,
        )
        white = [
            (21, 2242),
            (36, 2256),
            (67, 2263),
            (95, 2259),
            (90, 2242),
            (74, 2229),
            (45, 2228),
            (28, 2234),
        ]
        shape("#ffeed5", white, side)
        mask = Image.new("L", image.size)
        ImageDraw.Draw(mask).polygon(curve(white, side), 255)
        eye = image.copy()
        brush = ImageDraw.Draw(eye)
        cx = side * 56
        spot(cx, 2246, 19.5, 22, "#181c30")
        spot(cx, 2246, 17, 20, "#174050")
        spot(cx, 2241, 16, 15, "#187671")
        for i in range(23):
            a = i * pi / 22
            stroke(
                "#3caa8c",
                1.2,
                [(cx - r * np.cos(a), 2244 - r * np.sin(a)) for r in (11, 15)],
            )
        spot(cx, 2240, 11, 12, "#44c2a9")
        spot(cx, 2246, 9, 14, "#111825")
        shape(
            "#b69185",
            [
                (14, 2255),
                (53, 2275),
                (108, 2266),
                (103, 2251),
                (72, 2256),
                (35, 2252),
                (14, 2236),
            ],
            side,
        )
        spot(cx - 7, 2252, 4, 4, "#fffcf2")
        spot(cx + 9, 2236, 2.2, 2.3, "#d8ffdf")
        image.paste(eye, mask=mask)
        brush = ImageDraw.Draw(image)
        shape(
            "#2e1720",
            [
                (17, 2241),
                (36, 2261),
                (62, 2269),
                (92, 2264),
                (105, 2268),
                (97, 2257),
                (89, 2240),
                (91, 2257),
                (61, 2261),
                (36, 2255),
            ],
            side,
        )
        stroke("#562128", 1.9, [(68, 2228), (84, 2233), (92, 2244)], side)
        stroke("#b56855", 1.6, [(28, 2258), (59, 2277), (90, 2271)], side)
        shape(
            "#311c24",
            [
                (12, 2275 + offset),
                (34, 2280),
                (83, 2302),
                (112, 2291),
                (83, 2290),
                (41, 2272),
                (23, 2270),
            ],
            side,
        )
        stroke("#603530", 1.9, [(23, 2282), (67, 2298), (94, 2298)], side)
        stroke("#ae6050", 1.5, [(44, 2218), (56, 2217)], side)
        stroke("#ac5646", 1.9, [(6, 2171), (12, 2172), (15, 2175)], side)
    shape("#b55f49", [(2, 2218), (3, 2191), (14, 2180), (3, 2170), (9, 2181)])
    shape("#ffedd2", [(-6, 2184), (0, 2189), (6, 2182), (-2, 2180)])
    shape(
        "#703434",
        [
            (-36, 2138),
            (-7, 2138),
            (0, 2136),
            (11, 2137),
            (37, 2142),
            (25, 2136),
            (11, 2134),
            (-16, 2134),
        ],
    )
    stroke("#ffe2ba", 2.4, [(-9, 2130), (3, 2129), (10, 2130)])
    # A fine diagonal cut in one brow continues down the cheek.
    for y1, y2 in [(2308, 2269), (2236, 2185)]:
        p = [(91 + 0.27 * (v - 2277), v) for v in (y1, y2)]
        stroke("#b46855", 2.8, p)
        stroke("#ffdab2", 1.6, [(a - 2, b) for a, b in p])
    image.resize((1024, 1024), Image.Resampling.LANCZOS).save(path)
