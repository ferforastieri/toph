"""Trace the paving, contour lines and shorelines used by the 14 regional charts.

Run after world.py. Solmar has its own square and hand-drawn chart.
"""

from pathlib import Path

import cv2


ATLAS = Path(__file__).resolve().parents[1] / "client/atlas"


def trace(channel, threshold, fill, ink):
    _, mask = cv2.threshold(channel, threshold, 255, cv2.THRESH_BINARY)
    contours, _ = cv2.findContours(mask, cv2.RETR_LIST, cv2.CHAIN_APPROX_SIMPLE)
    paths = []
    for contour in contours:
        points = cv2.approxPolyDP(contour, 1, True)
        if len(points) >= 3:
            paths.append("M" + " ".join(f"{x},{y}" for (x, y), in points) + "Z")
    if not paths:
        return ""
    return (f'  <path fill="{fill}" fill-rule="evenodd" stroke="{ink}" '
            f'stroke-width="2" stroke-linejoin="round" d="{" ".join(paths)}"/>\n')


def chart(name):
    water, height, paving = cv2.split(cv2.imread(str(ATLAS / f"{name}.png")))
    h, w = water.shape
    sea = "#dd6839" if name == "ignis" else "#0c5161"
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">\n'
        '  <defs><linearGradient id="land" x2=".45" y2="1">\n'
        '    <stop stop-color="#9eb890"/><stop offset=".5" stop-color="#dfce96"/>\n'
        '    <stop offset="1" stop-color="#739f86"/></linearGradient></defs>\n'
        '  <rect width="100%" height="100%" fill="url(#land)"/>\n'
    )
    for level in (40, 64, 96, 128, 160):
        svg += trace(height, level, "none", "#af9c65")
    svg += trace(paving, 96, "#fff2c2", "#c19557")
    svg += trace(water, 204, sea, "#87e7d3")
    (ATLAS / f"charts/{name}.svg").write_text(svg + "</svg>\n")


if __name__ == "__main__":
    for line in (ATLAS / "world.txt").read_text().splitlines():
        if line.startswith("city ") and line.split()[1] != "solmar":
            chart(line.split()[1])
