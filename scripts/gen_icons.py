#!/usr/bin/env python3
"""Generates the Flashpad icons (PNG, icns, ico) from a source image.

Usage: python3 scripts/gen_icons.py [path/to/image]
Without a path, it uses assets/icon-source.jpg.
The artwork is centred, cropped to a square and masked with the corner
radius of the macOS Big Sur style (~18% of the 1024 canvas).
"""
import os
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")
ICONS = os.path.join(ROOT, "src-tauri", "icons")
os.makedirs(ASSETS, exist_ok=True)
os.makedirs(ICONS, exist_ok=True)

SRC = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "assets", "icon-source.jpg")
SIZE = 1024
# Official macOS icon grid (Big Sur+): the rounded tile is 824×824
# centred on the 1024 canvas. The transparent margin is what makes all
# Dock icons look the same size.
TILE = 824
RADIUS = 185          # corner radius of the 824 tile
SS = 4                # supersampling for smooth edges
SHADOW_OFFSET = 10    # soft shadow, as in Apple's template
SHADOW_BLUR = 12
SHADOW_ALPHA = 0.30


def load_square_art(path: str, side: int) -> Image.Image:
    """Loads the image and reduces it to the largest possible square (centred crop)."""
    art = Image.open(path).convert("RGB")
    w, h = art.size
    s = min(w, h)
    left, top = (w - s) // 2, (h - s) // 2
    art = art.crop((left, top, left + s, top + s))
    return art.resize((side, side), Image.LANCZOS)


def rounded_mask(size: int, radius: int) -> Image.Image:
    m = Image.new("L", (size * SS, size * SS), 0)
    ImageDraw.Draw(m).rounded_rectangle(
        [0, 0, size * SS - 1, size * SS - 1], radius=radius * SS, fill=255
    )
    return m.resize((size, size), Image.LANCZOS)


def build_icon(path: str) -> Image.Image:
    """1024 transparent canvas, soft shadow and a centred rounded 824 tile."""
    icon = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    offset = (SIZE - TILE) // 2
    mask = rounded_mask(TILE, RADIUS)

    shadow_alpha = Image.new("L", (SIZE, SIZE), 0)
    shadow_alpha.paste(mask.point(lambda a: int(a * SHADOW_ALPHA)), (offset, offset + SHADOW_OFFSET))
    shadow_alpha = shadow_alpha.filter(ImageFilter.GaussianBlur(SHADOW_BLUR))
    shadow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 255))
    shadow.putalpha(shadow_alpha)
    icon = Image.alpha_composite(icon, shadow)

    tile = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    tile.paste(load_square_art(path, TILE), (offset, offset), mask)
    return Image.alpha_composite(icon, tile)


icon = build_icon(SRC)
big = os.path.join(ASSETS, "icon.png")
icon.save(big)

# --- PNGs referenced by tauri.conf.json ---
icon.resize((32, 32), Image.LANCZOS).save(os.path.join(ICONS, "32x32.png"))
icon.resize((128, 128), Image.LANCZOS).save(os.path.join(ICONS, "128x128.png"))
icon.resize((256, 256), Image.LANCZOS).save(os.path.join(ICONS, "128x128@2x.png"))

# --- .ico for Windows ---
icon.save(
    os.path.join(ICONS, "icon.ico"),
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)

# --- .icns for macOS via iconutil ---
iconset = os.path.join(ASSETS, "icon.iconset")
subprocess.run(["rm", "-rf", iconset], check=True)
os.makedirs(iconset)
for name, size in [
    ("icon_16x16.png", 16), ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32), ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128), ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256), ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512), ("icon_512x512@2x.png", 1024),
]:
    icon.resize((size, size), Image.LANCZOS).save(os.path.join(iconset, name))
subprocess.run(["iconutil", "-c", "icns", iconset, "-o", os.path.join(ICONS, "icon.icns")], check=True)
subprocess.run(["rm", "-rf", iconset], check=True)

print("icons generated from", SRC, "->", ICONS)
