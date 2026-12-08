#!/usr/bin/env python3
"""Genera los iconos de Flashpad (PNG, icns, ico) a partir de una imagen fuente.

Uso: python3 scripts/gen_icons.py [ruta/a/imagen]
Si no se pasa ruta, usa assets/icon-source.jpg.
El arte se centra, se recorta a cuadrado y se enmascara con el radio de
esquina estilo macOS Big Sur (~18% del lienzo de 1024).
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
# Rejilla oficial de iconos de macOS (Big Sur+): la baldosa redondeada mide 824×824
# centrada en el lienzo de 1024 — el margen transparente es lo que hace que todos
# los iconos del Dock se vean del mismo tamaño.
TILE = 824
RADIUS = 185          # radio de esquina de la baldosa de 824
SS = 4                # supermuestreo para bordes suaves
SHADOW_OFFSET = 10    # sombra suave como en la plantilla de Apple
SHADOW_BLUR = 12
SHADOW_ALPHA = 0.30


def load_square_art(path: str, side: int) -> Image.Image:
    """Carga la imagen y la reduce al cuadrado máximo posible (recorte centrado)."""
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
    """Lienzo 1024 transparente, sombra suave y baldosa 824 redondeada centrada."""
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

# --- PNGs que referencia tauri.conf.json ---
icon.resize((32, 32), Image.LANCZOS).save(os.path.join(ICONS, "32x32.png"))
icon.resize((128, 128), Image.LANCZOS).save(os.path.join(ICONS, "128x128.png"))
icon.resize((256, 256), Image.LANCZOS).save(os.path.join(ICONS, "128x128@2x.png"))

# --- .ico para Windows ---
icon.save(
    os.path.join(ICONS, "icon.ico"),
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)

# --- .icns para macOS vía iconutil ---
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

print("iconos generados desde", SRC, "->", ICONS)
