#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-only
"""Render the Oblikovati brand mark into the desktop application icon assets.

Source of truth: the polygons of `Design/assets/brand/oblikovati-mark.svg` in the MCAD scenarios
repository (viewBox 0 0 32 32). Outputs `oblikovati-icon-<size>.png` for each size and a
multi-size `oblikovati.ico` into `crates/viewport/assets/`.

Usage: python tools/icons/render_app_icon.py   (needs Pillow)
"""
from pathlib import Path

from PIL import Image, ImageDraw

SIZES = [16, 24, 32, 48, 64, 128, 256]
STROKE = (0x18, 0x1B, 0x22)
# (points, fill rgb, fill opacity, stroke width) in 32-unit viewBox coordinates, in paint order.
SHAPES = [
    ([(16, 3), (27.26, 9.5), (20.76, 13.25), (16, 10.5), (11.24, 13.25), (4.74, 9.5)], (0xEC, 0xEE, 0xF2), 1.0, 1.0),
    ([(4.74, 9.5), (11.24, 13.25), (11.24, 18.75), (16, 21.5), (16, 29), (4.74, 22.5)], (0x67, 0x70, 0x84), 1.0, 1.0),
    ([(27.26, 9.5), (27.26, 22.5), (16, 29), (16, 21.5), (20.76, 18.75), (20.76, 13.25)], (0x81, 0x72, 0xFA), 1.0, 1.0),
    ([(16, 10.5), (20.76, 13.25), (16, 16), (11.24, 13.25)], (0x3A, 0x40, 0x4F), 0.9, 0.0),
    ([(11.24, 13.25), (16, 16), (16, 21.5), (11.24, 18.75)], (0x59, 0x48, 0xD4), 0.88, 0.0),
    ([(20.76, 13.25), (20.76, 18.75), (16, 21.5), (16, 16)], (0x5B, 0x63, 0x75), 0.72, 0.0),
    ([(16, 10.5), (20.76, 13.25), (20.76, 18.75), (16, 21.5), (11.24, 18.75), (11.24, 13.25)], None, 1.0, 0.9),
]
SUPERSAMPLE = 8


def render(size: int) -> Image.Image:
    big = size * SUPERSAMPLE
    scale = big / 32.0
    canvas = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    for points, fill, opacity, stroke in SHAPES:
        pts = [(x * scale, y * scale) for x, y in points]
        layer = Image.new("RGBA", (big, big), (0, 0, 0, 0))
        draw = ImageDraw.Draw(layer)
        if fill is not None:
            draw.polygon(pts, fill=fill + (round(255 * opacity),))
        if stroke > 0:
            draw.line(pts + [pts[0], pts[1]], fill=STROKE + (255,), width=max(1, round(stroke * scale)), joint="curve")
        canvas = Image.alpha_composite(canvas, layer)
    return canvas.resize((size, size), Image.LANCZOS)


def main() -> None:
    out = Path(__file__).resolve().parents[2] / "crates" / "viewport" / "assets"
    out.mkdir(parents=True, exist_ok=True)
    images = {size: render(size) for size in SIZES}
    for size, image in images.items():
        image.save(out / f"oblikovati-icon-{size}.png", optimize=True)
    images[256].save(out / "oblikovati.ico", sizes=[(s, s) for s in SIZES])
    print("wrote", len(images), "PNGs and oblikovati.ico to", out)


if __name__ == "__main__":
    main()
