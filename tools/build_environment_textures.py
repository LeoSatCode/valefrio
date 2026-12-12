import sys
from pathlib import Path

import numpy as np
from PIL import Image

PIXELS_PER_METRE = 128
FLOOR_TILE_METRES = 2
WALL_TILE_METRES = 2
WALL_HEIGHT_METRES = 2.5
WALL_BASE_METRES = 0.4
PILLAR_WIDTH_METRES = 1
PILLAR_HEIGHT_METRES = 3
CRACK_HEIGHT_METRES = 1.8
WHITE_MARGIN_THRESHOLD = 230
CHROMA_DOMINANCE = 40
ALPHA_CUTOFF = 128

FLOORS = {
    "floor_stone.png": "ground/rock_ground_1.png",
    "floor_stone_moss.png": "ground/rock_ground_3.png",
    "floor_stone_bones.png": "ground/rock_ground_2.png",
    "floor_wood.png": "ground/wooden_ground_1.png",
}
WALL_SOURCE = "wall/brick_wall_1.png"
WALL_TOP_SOURCE = "wall/wall_top_1.png"
WALL_BASE_SOURCE = "wall/wall_base_1.png"
PILLAR_SOURCE = "wall/pillar_1.png"
CRACK_SOURCE = "wall/wall_crack_chromaKey.png"


def load_rgb(path):
    return Image.open(path).convert("RGB")


def resize_seamless(image, width, height):
    tiled = Image.new("RGB", (image.width * 3, image.height * 3))
    for column in range(3):
        for row in range(3):
            tiled.paste(image, (column * image.width, row * image.height))
    resized = tiled.resize((width * 3, height * 3), Image.LANCZOS)
    return resized.crop((width, height, width * 2, height * 2))


def repeat_vertically(image, height):
    strip = Image.new("RGB", (image.width, height))
    for top in range(0, height, image.height):
        strip.paste(image, (0, top))
    return strip


def improvised_wall_base(wall_tile, width, height):
    rows = np.asarray(wall_tile.crop((0, wall_tile.height - height, width, wall_tile.height)))
    base = rows.astype(float)
    shade = np.linspace(0.7, 0.4, height)[:, None, None]
    base *= shade
    generator = np.random.default_rng(7)
    dirt_rows = height // 2
    for row in range(height - dirt_rows, height, 2):
        density = (row - (height - dirt_rows)) / dirt_rows
        for column in range(0, width, 2):
            if generator.random() < density * 0.6:
                tone = generator.uniform(0.6, 1.0)
                base[row : row + 2, column : column + 2] = np.array([46, 34, 24]) * tone
    base[0:2] = np.array([18, 14, 11])
    base[2] = np.minimum(base[2] * 1.6, 255)
    return Image.fromarray(base.clip(0, 255).astype(np.uint8))


def wall_base(source, wall_tile, width, height):
    replacement = source / WALL_BASE_SOURCE
    if replacement.exists():
        return resize_seamless(load_rgb(replacement), width, height), "replacement"
    return improvised_wall_base(wall_tile, width, height), "improvised"


def build_wall_atlas(source):
    width = WALL_TILE_METRES * PIXELS_PER_METRE
    face_height = round(WALL_HEIGHT_METRES * PIXELS_PER_METRE)
    base_height = round(WALL_BASE_METRES * PIXELS_PER_METRE)
    wall_tile = resize_seamless(load_rgb(source / WALL_SOURCE), width, width)
    top_tile = resize_seamless(load_rgb(source / WALL_TOP_SOURCE), width, width)
    base, base_origin = wall_base(source, wall_tile, width, base_height)
    atlas = Image.new("RGB", (width, face_height + width))
    atlas.paste(repeat_vertically(wall_tile, face_height - base_height), (0, 0))
    atlas.paste(base, (0, face_height - base_height))
    atlas.paste(top_tile, (0, face_height))
    return atlas, top_tile, base_origin


def white_margin_bounds(pixels):
    white = pixels.min(axis=2) > WHITE_MARGIN_THRESHOLD
    margin_columns = np.flatnonzero(white.sum(axis=0) > pixels.shape[0] // 4)
    margin_rows = np.flatnonzero(white.any(axis=1))
    left = max((c + 1 for c in margin_columns if c < pixels.shape[1] // 2), default=0)
    right = min((c for c in margin_columns if c >= pixels.shape[1] // 2), default=pixels.shape[1])
    top = margin_rows[0] if margin_rows.size else 0
    bottom = margin_rows[-1] + 1 if margin_rows.size else pixels.shape[0]
    return left, right, top, bottom


def build_pillar_atlas(source, top_tile):
    width = PILLAR_WIDTH_METRES * PIXELS_PER_METRE
    face_height = PILLAR_HEIGHT_METRES * PIXELS_PER_METRE
    pillar = load_rgb(source / PILLAR_SOURCE)
    left, right, top, bottom = white_margin_bounds(np.asarray(pillar))
    scale = width / (right - left)
    capital = pillar.crop((left, 0, right, top))
    shaft = pillar.crop((left, top, right, bottom))
    plinth = pillar.crop((left, bottom, right, pillar.height))
    capital = capital.resize((width, max(1, round(capital.height * scale))), Image.LANCZOS)
    plinth = plinth.resize((width, max(1, round(plinth.height * scale))), Image.LANCZOS)
    shaft = shaft.resize((width, round(shaft.height * scale)), Image.LANCZOS)
    shaft_height = face_height - capital.height - plinth.height
    atlas = Image.new("RGB", (width, face_height + width))
    atlas.paste(capital, (0, 0))
    atlas.paste(repeat_vertically(shaft, shaft_height), (0, capital.height))
    atlas.paste(plinth, (0, capital.height + shaft_height))
    atlas.paste(top_tile.crop((0, 0, width, width)), (0, face_height))
    return atlas


def build_crack(source):
    pixels = np.asarray(load_rgb(source / CRACK_SOURCE)).astype(int)
    red, green, blue = pixels[..., 0], pixels[..., 1], pixels[..., 2]
    chroma = (green > red + CHROMA_DOMINANCE) & (green > blue + CHROMA_DOMINANCE)
    despilled = pixels.copy()
    despilled[..., 1] = np.minimum(green, np.maximum(red, blue))
    despilled[chroma] = 0
    alpha = np.where(chroma, 0, 255)
    rows = np.flatnonzero(alpha.any(axis=1))
    columns = np.flatnonzero(alpha.any(axis=0))
    margin = 4
    top, bottom = max(rows[0] - margin, 0), min(rows[-1] + margin + 1, pixels.shape[0])
    left, right = max(columns[0] - margin, 0), min(columns[-1] + margin + 1, pixels.shape[1])
    color = Image.fromarray(despilled[top:bottom, left:right].astype(np.uint8))
    mask = Image.fromarray(alpha[top:bottom, left:right].astype(np.uint8))
    height = round(CRACK_HEIGHT_METRES * PIXELS_PER_METRE)
    width = round(color.width * height / color.height)
    color = color.resize((width, height), Image.LANCZOS)
    mask = mask.resize((width, height), Image.LANCZOS).point(lambda a: 255 if a >= ALPHA_CUTOFF else 0)
    crack = color.convert("RGBA")
    crack.putalpha(mask)
    return crack


def main():
    output = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/environment")
    source = output / "source"
    floor_size = FLOOR_TILE_METRES * PIXELS_PER_METRE
    for name, path in FLOORS.items():
        resize_seamless(load_rgb(source / path), floor_size, floor_size).save(output / name)
        print(f"{name}: {floor_size}x{floor_size}")
    wall_atlas, top_tile, base_origin = build_wall_atlas(source)
    wall_atlas.save(output / "wall_atlas.png")
    print(f"wall_atlas.png: {wall_atlas.width}x{wall_atlas.height}, base {base_origin}")
    pillar_atlas = build_pillar_atlas(source, top_tile)
    pillar_atlas.save(output / "pillar_atlas.png")
    print(f"pillar_atlas.png: {pillar_atlas.width}x{pillar_atlas.height}")
    crack = build_crack(source)
    crack.save(output / "wall_crack.png")
    print(f"wall_crack.png: {crack.width}x{crack.height}")


if __name__ == "__main__":
    main()
