import sys
from pathlib import Path

import numpy as np
from PIL import Image

SOURCE = Path("Models/refuge/reference/ground_tufts.png")
COLUMNS = 4
ROWS = 3
CELL = 128
MARGIN = 2
DOWNSCALE = 2.4
SOLID_ALPHA = 0.7
BLUE_UNDER_GREEN = 0.92
RED_SPILL_SHARE = 0.9
RED_OVER_GREEN = 1.28


def background_share(pixels):
    red, green, blue = pixels[..., 0], pixels[..., 1], pixels[..., 2]
    magenta = np.minimum(red, blue) - green
    return np.clip((magenta - 60.0) / 90.0, 0.0, 1.0)


def without_spill(pixels, background):
    cleaned = pixels.copy()
    green = cleaned[..., 1]
    spill = np.clip(cleaned[..., 2] - green * BLUE_UNDER_GREEN, 0.0, None)
    cleaned[..., 2] -= spill
    cleaned[..., 0] -= spill * RED_SPILL_SHARE
    cleaned[..., 0] = np.minimum(cleaned[..., 0], green * RED_OVER_GREEN + 12.0)
    return np.clip(cleaned, 0.0, 255.0)


def sprite_in(sheet, column, row):
    height, width = sheet.shape[:2]
    left, right = column * width // COLUMNS, (column + 1) * width // COLUMNS
    top, bottom = row * height // ROWS, (row + 1) * height // ROWS
    cell = sheet[top:bottom, left:right]
    alpha = 1.0 - background_share(cell)
    solid = alpha > SOLID_ALPHA
    rows_used = np.where(solid.any(axis=1))[0]
    columns_used = np.where(solid.any(axis=0))[0]
    cell = cell[rows_used[0]:rows_used[-1] + 1, columns_used[0]:columns_used[-1] + 1]
    alpha = alpha[rows_used[0]:rows_used[-1] + 1, columns_used[0]:columns_used[-1] + 1]
    rgba = np.dstack([without_spill(cell, alpha), (alpha > SOLID_ALPHA) * 255.0]).astype(np.uint8)
    return Image.fromarray(rgba, "RGBA")


def main():
    output = Path(sys.argv[1])
    sheet = np.asarray(Image.open(SOURCE).convert("RGB"), dtype=np.float32)
    atlas = Image.new("RGBA", (CELL * COLUMNS, CELL * ROWS), (0, 0, 0, 0))
    room = CELL - 2 * MARGIN
    for row in range(ROWS):
        for column in range(COLUMNS):
            sprite = sprite_in(sheet, column, row)
            scale = min(1.0 / DOWNSCALE, room / sprite.width, room / sprite.height)
            size = (max(1, round(sprite.width * scale)), max(1, round(sprite.height * scale)))
            sprite = sprite.resize(size, Image.Resampling.NEAREST)
            left = column * CELL + (CELL - size[0]) // 2
            top = row * CELL + CELL - MARGIN - size[1]
            atlas.paste(sprite, (left, top))
            print(
                f"({left / atlas.width:.4f}, {top / atlas.height:.4f}, "
                f"{(left + size[0]) / atlas.width:.4f}, {(top + size[1]) / atlas.height:.4f}), "
                f"aspect {size[0] / size[1]:.3f}"
            )
    output.mkdir(parents=True, exist_ok=True)
    atlas.save(output / "tufts.png")
    preview = Image.new("RGBA", atlas.size, (70, 62, 52, 255))
    preview.alpha_composite(atlas)
    preview.resize((atlas.width * 2, atlas.height * 2), Image.Resampling.NEAREST).save(output / "tufts_preview.png")


if __name__ == "__main__":
    main()
