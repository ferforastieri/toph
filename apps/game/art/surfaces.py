"""Tileable detail atlas: hair/fur, scales, brushed metal and woven cloth."""

from io import BytesIO
from math import tau
from pathlib import Path

import cairosvg
import numpy as np
from PIL import Image

size = 512
rng = np.random.default_rng(24)
y, x = np.mgrid[0:size, 0:size] / size


def grain(w, h, u=x, v=y):
    noise = rng.standard_normal((h, w))
    a, b = u * w % 1, v * h % 1
    i, j = np.floor(u * w).astype(int), np.floor(v * h).astype(int)
    top = (1 - a) * noise[j % h, i % w] + a * noise[j % h, (i + 1) % w]
    bottom = (1 - a) * noise[(j + 1) % h, i % w] + a * noise[(j + 1) % h, (i + 1) % w]
    return top * (1 - b) + bottom * b


u = x + 0.018 * grain(5, 4) + 0.006 * grain(12, 8) + 0.032 * np.sin(tau * y)
fur = 0.5 + 0.21 * grain(175, 13, u) + 0.11 * grain(86, 7, u) + 0.07 * grain(21, 6, u)
scales = np.zeros_like(x)
for j in range(2):
    dx = (x * 8 + j * 0.5) % 1 - 0.5
    dy = (y * 6 + j * 0.5) % 1 - 0.5
    dist = np.hypot(dx, dy * 1.22)
    relief = (
        0.54 - 0.41 * dy - 0.45 * dx**2 + 0.29 * np.exp(-(((dist - 0.41) / 0.035) ** 2))
    )
    scales = np.where((dist < 0.459) & (dy < 0.11), relief, scales)
scales += 0.05 * grain(120, 120)
metal = (
    0.52
    + 0.11 * grain(7, 7)
    + 0.083 * grain(28, 28)
    + 0.084 * grain(13, 414)
    + 0.052 * grain(512, 512)
)
cloth = (
    0.49
    + 0.13 * np.cos(tau * 94 * x) * np.cos(tau * 94 * y)
    + 0.095 * grain(255, 240)
    + 0.09 * grain(9, 9)
)
pixels = np.stack([fur, scales, metal, cloth], axis=-1)
Image.fromarray((255 * pixels.clip(0.045, 1)).astype("uint8")).save(
    Path(__file__).resolve().parents[1] / "client" / "surfaces.png"
)

# Same order as equipment.gd. Keep a transparent margin around each cell.
apps = Path(__file__).resolve().parents[2]
crests = Image.new("RGBA", (768, 768))
for index, name in enumerate(
    (
        "warrior",
        "guardian",
        "thief",
        "priest",
        "wizard",
        "archer",
        "idoll",
        "magician",
        "soldier",
    )
):
    svg = apps / "portal/web/public/media/classes" / f"{name}.svg"
    png = cairosvg.svg2png(
        bytestring=svg.read_bytes(), output_width=244, output_height=244
    )
    crests.paste(Image.open(BytesIO(png)), (index % 3 * 256 + 6, index // 3 * 256 + 6))
crests.save(apps / "game/client/crests.png")
