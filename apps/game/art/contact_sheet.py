"""Assemble the regional review sheet from the Godot camera captures."""

from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REVIEW = Path(__file__).resolve().parent / "review"
ROWS = (
    ("umbra", "nivalis", "serena"),
    ("faeloria", "astralis", "aurora"),
    ("valdoria", "praca", "sapientia"),
    ("feralia", "corsaria", "marea"),
    ("palmara", "ignis", "kharun"),
)
TITLES = {"corsaria": "Corsária", "marea": "Maréa", "praca": "Solmar"}


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--font", default="DejaVuSans.ttf", help="TrueType font with Portuguese accents")
    font = ImageFont.truetype(parser.parse_args().font, 20)
    sheet = Image.new("RGB", (1728, 1980), "#0b232a")
    draw = ImageDraw.Draw(sheet)
    for row, cities in enumerate(ROWS):
        for column, city in enumerate(cities):
            x, y = 576 * column, 396 * row
            with Image.open(REVIEW / (city + ".jpg")) as image:
                view = image.resize((576, 360), Image.Resampling.LANCZOS)
            sheet.paste(view, (x, y))
            draw.text((x + 12, y + 364), TITLES.get(city, city.title()), fill="#fbe8b5", font=font)
    sheet.save(REVIEW / "cidades.jpg", quality=94)


if __name__ == "__main__":
    main()
