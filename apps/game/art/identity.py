"""Render Toph's lettering, cut gems and enamel gauges. Requires Pillow, NumPy and SciPy."""

from argparse import ArgumentParser
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter, ImageOps
from scipy.ndimage import distance_transform_edt, gaussian_filter

PUBLIC = Path(__file__).resolve().parents[2] / "portal/web/public"
MEDIA = PUBLIC / "media"
HUD = MEDIA / "hud"
BRAND = MEDIA / "branding"
BUTTON = Image.open(MEDIA / "game-ui/jade/button-default.png").convert("RGBA")
GEM = BUTTON.crop((47, 59, 125, 137))
SOCKET = Image.new("L", GEM.size)
ImageDraw.Draw(SOCKET).polygon([(39, 0), (77, 39), (39, 77), (0, 39)], fill=255)
GEM.putalpha(SOCKET)


def place(base, piece, x, y, width):
    item = piece.resize((width, round(piece.height * width / piece.width)), Image.Resampling.LANCZOS)
    base.alpha_composite(item, (x - item.width // 2, y - item.height // 2))


def gild(mask, border=9):
    """Use the signed distance from a pen stroke to cast several metal bevels."""
    inside = np.asarray(mask) > 0
    depth = distance_transform_edt(inside) - distance_transform_edt(~inside)
    height = np.interp(depth, [-border, -border + 3, -2, 0, 3, 9, 25], [0, 4, 2, 0, 6, 11, 12])
    dy, dx = np.gradient(gaussian_filter(height, 1))
    y, x = np.indices(depth.shape)
    wave = (y + 7 * np.sin(x / 48) + x * .024) / mask.height
    gleam = np.interp(wave, [0, .26, .46, .5, .61, .79, 1], [.55, 1, .74, .41, .57, .97, .39])
    relief = np.clip((dx + dy) * .31, -.55, .52)
    grain = np.random.default_rng(5).normal(0, .023, depth.shape)
    light = gleam + relief + grain - .24 * (depth < 1) - .42 * (depth < -border + 2)
    palette = np.array([[20, 15, 16], [104, 54, 18], [186, 126, 49],
                        [242, 198, 112], [255, 242, 194], [255, 255, 252]])
    rgb = np.stack([np.interp(light, np.linspace(0, 1.17, len(c)), c) for c in palette.T], axis=2)
    img = Image.fromarray(rgb.astype("uint8"))
    img.putalpha(Image.fromarray(depth >= -border))
    return img


def letters():
    # Outlines in a 1200-unit em. Flared stems echo the blades of the warrior crest.
    mask = Image.new("L", (1200, 430))
    pen = ImageDraw.Draw(mask)
    pen.polygon([(34, 144), (66, 28), (92, 56), (316, 56), (354, 26), (326, 135),
                 (304, 94), (233, 94), (216, 111), (216, 292), (237, 333), (192, 396),
                 (147, 333), (166, 292), (166, 108), (152, 94), (101, 94), (73, 103)], 255)
    mark = gild(mask.crop((0, 0, 390, 430)))
    pen.ellipse((292, 91, 562, 338), 255)
    pen.ellipse((345, 121, 509, 307), 0)
    pen.ellipse((617, 94, 823, 263), 255)
    pen.ellipse((622, 123, 772, 232), 0)
    pen.polygon([(562, 94), (681, 94), (664, 128), (664, 294), (716, 341),
                 (636, 325), (562, 339), (611, 295), (611, 125)], 255)
    pen.polygon([(826, 72), (957, 72), (918, 111), (918, 184), (1050, 164),
                 (1050, 93), (1007, 53), (1094, 64), (1165, 30), (1102, 105),
                 (1102, 298), (1160, 385), (1057, 344), (1005, 351), (1050, 299),
                 (1050, 198), (918, 218), (918, 291), (959, 332), (825, 332),
                 (867, 291), (867, 227), (822, 237), (867, 195), (867, 110)], 255)
    word = gild(mask)
    for canvas in (mark, word):
        place(canvas, GEM, 191, 78, 88)
        place(canvas, GEM, 191, 330, 60)
    place(word, GEM, 428, 213, 146)
    place(word, GEM, 1059, 181, 56)
    return word, mark


def branding():
    word, mark = letters()
    word.save(BRAND / "toph.png")
    badge = Image.new("RGBA", (600, 600))
    frame = ImageDraw.Draw(badge)
    for radius, color in [(254, "#24170e"), (245, "#ebc373"), (239, "#79501f"),
                          (231, "#faeab9"), (225, "#06372d"), (203, "#9a7b44"), (199, "#072423")]:
        frame.ellipse((300-radius, 300-radius, 300+radius, 300+radius), fill=color)
    wing = BUTTON.crop((0, 0, 137, 196))
    clip = Image.new("L", wing.size)
    ImageDraw.Draw(clip).polygon([(0, 0), (102, 10), (132, 40), (103, 77), (122, 98),
                                  (103, 118), (132, 156), (102, 186), (0, 196)], 255)
    wing = Image.composite(wing, Image.new("RGBA", wing.size), clip)
    for a in range(0, 360, 90):
        side = Image.new("RGBA", badge.size)
        place(side, wing, 63, 300, 134)
        badge.alpha_composite(side.rotate(a))
    place(badge, mark, 300, 302, 329)
    badge.save(BRAND / "seal.png")
    for name, size, width in [("touch", 180, 152), ("app", 192, 180), ("app", 512, 476),
                              ("safe", 512, 388), ("tab", 48, 44)]:
        icon = Image.new("RGBA", (size, size), None if size == 48 else "#061f20")
        place(icon, mark if size == 48 else badge, size//2, size//2, width)
        icon.save(PUBLIC / f"icons/{name}-{size}.png")
    cursor = Image.new("L", (160, 160))
    ImageDraw.Draw(cursor).polygon([(10, 10), (58, 125), (71, 87), (112, 143),
                                    (139, 118), (87, 71), (126, 57)], 255)
    pointer = gild(cursor, 6)
    place(pointer, GEM, 65, 61, 60)
    pointer.resize((36, 36), Image.Resampling.LANCZOS).save(BRAND / "quill.png")
    return word


def gauges():
    # Trim transparent gutters before slicing so narrow HUDs keep their text inside the gold.
    with Image.open(MEDIA / "game-ui/jade/panel-card.png") as panel:
        panel.crop((124, 20, 998, 1374)).resize((437, 677), Image.Resampling.LANCZOS).save(
            HUD / "frame.webp", quality=95)
    for kind, color in [("hp", (232, 44, 57)), ("mana", (38, 139, 248))]:
        shape = Image.new("L", (160, 160))
        pen = ImageDraw.Draw(shape)
        if kind == "hp":
            pen.ellipse((18, 27, 84, 93), 255)
            pen.ellipse((76, 27, 142, 93), 255)
            pen.polygon([(22, 76), (80, 136), (138, 76), (80, 48)], 255)
        else:
            pen.ellipse((35, 50, 125, 141), 255)
            pen.polygon([(39, 75), (80, 13), (120, 75)], 255)
        y, x = np.indices((160, 160))
        facets = np.sin(8*np.arctan2(y-86, x-80))
        value = .48 + .52*y/160 + facets*.16 + .4*np.exp(-((x-62)**2+(y-58)**2)/430)
        shine = np.maximum(value[..., None]-.96, 0)*510
        enamel = Image.fromarray(np.clip(value[..., None]*color + shine, 0, 255).astype("uint8"))
        jewel = gild(shape, 12)
        jewel.paste(enamel, mask=shape.filter(ImageFilter.MinFilter(11)))
        jewel.resize((80, 80), Image.Resampling.LANCZOS).save(HUD / f"{kind}.png")
        y, x = np.indices((60, 720))
        band = np.interp(y, [0, 7, 10, 23, 29, 47, 59], [.28, .97, .83, .76, .46, .83, .35])
        band += np.sin(x/39+y/8)*.05 + .09*np.sin(x/123)
        sparkle = np.exp(-((x-632)**2/1700+(y-10)**2/16))
        sheen = (np.maximum(band-.78, 0)*210 + sparkle*134)[..., None]
        strip = np.clip(band[..., None]*color + sheen, 0, 255).astype("uint8")
        Image.fromarray(strip).save(HUD / f"{kind}-fill.webp", quality=95)
    rail = Image.new("L", (900, 92))
    ImageDraw.Draw(rail).polygon([(20, 46), (248, 42), (742, 41), (822, 29),
                                  (885, 46), (822, 63), (742, 51), (248, 50)], 255)
    trim = gild(rail, 4)
    place(trim, GEM, 813, 46, 90)
    trim.save(HUD / "rail.png")
    ring = Image.new("L", (600, 600))
    pen = ImageDraw.Draw(ring)
    pen.ellipse((35, 35, 565, 565), outline=255, width=12)
    pen.ellipse((58, 58, 542, 542), outline=255, width=3)
    for a in np.arange(64) * np.pi / 32:
        pen.line([(300 + r*np.cos(a), 300 + r*np.sin(a)) for r in (245, 252)], 255, width=2)
    bezel = gild(ring, 3)
    for a in range(4):
        place(bezel, GEM, 300, 43, 80 if a == 0 else 58)
        bezel = bezel.transpose(Image.Transpose.ROTATE_90)
    bezel.resize((432, 432), Image.Resampling.LANCZOS).save(PUBLIC.parents[2] / "game/client/atlas/compass.png")


def scenes(folder, word):
    for town in ("solmar", "aurora", "serena", "corsaria"):
        view = Image.open(folder / f"{town}.png").convert("RGB")
        view = ImageEnhance.Color(ImageOps.autocontrast(view, cutoff=.1)).enhance(1.2)
        if town == "solmar":
            card = ImageOps.fit(view, (1200, 630)).convert("RGBA")
            card.alpha_composite(Image.new("RGBA", card.size, (0, 23, 26, 125)))
            place(card, word, 600, 315, 822)
            card.convert("RGB").save(MEDIA / "social/solmar.jpg", quality=92)
        else:
            view = ImageEnhance.Brightness(view).enhance(.61)
        view.save(MEDIA / f"landing/{town}.webp", quality=89)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("captures", type=Path)
    HUD.mkdir(exist_ok=True)
    gauges()
    scenes(parser.parse_args().captures, branding())
