#!/bin/sh
# Regenerates the screenshots in docs/wiki/images from the real browser (macOS only).
#
# It runs the documentation tour (NULL_TOUR, see src/smoke.rs) against a made-up portal
# page with a throwaway profile, then scales and crops the pictures.
# Needs python3 with Pillow: python3 -m pip install pillow
set -eu
cd "$(dirname "$0")/.."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/shots" "$work/profile" docs/wiki/images

cargo build --quiet
NULL_TOUR="$work/shots" NULL_BROWSER_DATA="$work/profile" ./target/debug/null

python3 - "$work/shots" docs/wiki/images <<'PY'
import sys
from PIL import Image

src, out = sys.argv[1], sys.argv[2]

def save(image, name, width=1280):
    image = image.convert("RGB")
    image = image.resize((width, round(image.size[1] * width / image.size[0])), Image.LANCZOS)
    # A small palette keeps flat UI pictures sharp and a tenth of the size.
    image = image.quantize(colors=128, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    image.save(f"{out}/{name}.png", optimize=True)

def shot(name):
    return Image.open(f"{src}/{name}.png")

for name in ["window", "spaces", "link-labels", "palette", "commands", "find"]:
    save(shot(name), name)

# Close-ups of the top of the window. Pictures are taken at twice the logical size.
save(shot("leader-menu").crop((0, 0, 2560, 350)), "leader-menu")
save(shot("leader-space-group").crop((0, 0, 2560, 300)), "leader-space-group")
save(shot("spaces").crop((0, 0, 1280, 64)), "space-chips", 960)
save(shot("find").crop((0, 0, 2560, 64)), "find-bar")
PY
echo "updated docs/wiki/images"
