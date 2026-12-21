"""Prepare portal backgrounds exclusively from the four Godot portal.gd captures."""

from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageEnhance, ImageOps


def scenes(folder):
    landing = Path(__file__).resolve().parents[2] / "portal/web/public/media/landing"
    for town in ("solmar", "aurora", "serena", "corsaria"):
        with Image.open(folder / f"{town}.png") as capture:
            view = capture.convert("RGB")
        view = ImageEnhance.Color(ImageOps.autocontrast(view, cutoff=.1)).enhance(1.2)
        if town != "solmar":
            view = ImageEnhance.Brightness(view).enhance(.61)
        view.save(landing / f"{town}.webp", quality=89)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("captures", type=Path)
    scenes(parser.parse_args().captures)
