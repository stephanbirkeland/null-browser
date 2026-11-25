#!/usr/bin/env python3
"""Generates the app icon in every format from one definition.

The icon is a ring crossed by a slash: the empty-set sign, for "null". The slash carries
the accent colour of the bar.

Writes to assets/icon/: icon.svg (the master), icon-mono.svg, null.ico (Windows),
icon-256.png and icon-64.rgba (Linux and the window icon), and on macOS null.icns.
Needs Pillow: python3 -m pip install pillow
"""
import os
import shutil
import subprocess
import sys

from PIL import Image, ImageDraw

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "icon")

# Geometry on a 1024 canvas.
SIZE = 1024
TILE = (100, 100, 924, 924)   # the rounded square; the margin is what macOS expects
RADIUS = 186
CENTRE = 512
RING = 200                    # ring radius, to the middle of the stroke
STROKE = 62
SLASH = 268                   # half the length of the slash along each axis
GAP = 30                      # background showing between the slash and the ring

BACKGROUND = "#16161a"
LIGHT = "#e6e6eb"
ACCENT = "#7fb4ca"


def svg(background, ring, slash, tile=True):
    a, b = CENTRE - SLASH, CENTRE + SLASH
    parts = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}">']
    if tile:
        x0, y0, x1, _ = TILE
        parts.append(f'  <rect x="{x0}" y="{y0}" width="{x1 - x0}" height="{x1 - x0}" rx="{RADIUS}" fill="{background}"/>')
    parts.append(f'  <circle cx="{CENTRE}" cy="{CENTRE}" r="{RING}" fill="none" stroke="{ring}" stroke-width="{STROKE}"/>')
    if tile:
        # A wider stroke in the background colour separates the slash from the ring.
        parts.append(f'  <line x1="{a}" y1="{b}" x2="{b}" y2="{a}" stroke="{background}" stroke-width="{STROKE + 2 * GAP}" stroke-linecap="round"/>')
    parts.append(f'  <line x1="{a}" y1="{b}" x2="{b}" y2="{a}" stroke="{slash}" stroke-width="{STROKE}" stroke-linecap="round"/>')
    parts.append("</svg>")
    return "\n".join(parts) + "\n"


def render(pixels):
    """Draw the icon at `pixels` square, supersampled for smooth edges."""
    scale = 4 * pixels / SIZE
    big = Image.new("RGBA", (4 * pixels, 4 * pixels), (0, 0, 0, 0))
    draw = ImageDraw.Draw(big)
    s = lambda v: v * scale
    draw.rounded_rectangle([s(v) for v in TILE], radius=s(RADIUS), fill=BACKGROUND)
    # The ring: a light disc with a background-coloured disc cut out of it.
    for radius, colour in ((RING + STROKE / 2, LIGHT), (RING - STROKE / 2, BACKGROUND)):
        draw.ellipse([s(CENTRE - radius), s(CENTRE - radius), s(CENTRE + radius), s(CENTRE + radius)], fill=colour)

    def line(colour, width):
        a, b = CENTRE - SLASH, CENTRE + SLASH
        draw.line([s(a), s(b), s(b), s(a)], fill=colour, width=round(s(width)))
        for x, y in ((a, b), (b, a)):   # round caps
            draw.ellipse([s(x - width / 2), s(y - width / 2), s(x + width / 2), s(y + width / 2)], fill=colour)

    line(BACKGROUND, STROKE + 2 * GAP)
    line(ACCENT, STROKE)
    return big.resize((pixels, pixels), Image.LANCZOS)


def main():
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "icon.svg"), "w") as handle:
        handle.write(svg(BACKGROUND, LIGHT, ACCENT))
    with open(os.path.join(OUT, "icon-mono.svg"), "w") as handle:
        handle.write(svg("none", "currentColor", "currentColor", tile=False))

    master = render(1024)
    master.resize((256, 256), Image.LANCZOS).save(os.path.join(OUT, "icon-256.png"), optimize=True)
    with open(os.path.join(OUT, "icon-64.rgba"), "wb") as handle:
        handle.write(render(64).tobytes())
    master.save(os.path.join(OUT, "null.ico"), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)])

    if sys.platform == "darwin" and shutil.which("iconutil"):
        iconset = os.path.join(OUT, "null.iconset")
        os.makedirs(iconset, exist_ok=True)
        for points in (16, 32, 128, 256, 512):
            render(points).save(os.path.join(iconset, f"icon_{points}x{points}.png"))
            render(points * 2).save(os.path.join(iconset, f"icon_{points}x{points}@2x.png"))
        subprocess.run(["iconutil", "-c", "icns", iconset, "-o", os.path.join(OUT, "null.icns")], check=True)
        shutil.rmtree(iconset)
    print("wrote", ", ".join(sorted(os.listdir(OUT))))


if __name__ == "__main__":
    main()
