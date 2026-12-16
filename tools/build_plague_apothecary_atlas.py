from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

TEXTURES_DIR = Path(__file__).resolve().parent.parent / "Models" / "plague_apothecary" / "textures"
SHEET_PATH = TEXTURES_DIR / "plague_apothecary_sheet.png"
ATLAS_PATH = TEXTURES_DIR / "plague_apothecary_atlas.png"

BACKGROUND_THRESHOLD = 48.0
EROSION_SIZE = 5
GROW_STEPS = 64
FACE_AXIS_PX = 431
FACE_HALF_WIDTH_PX = 36
HEAD_SIDE_HALF_WIDTH_PX = 66
HEAD_SIDE_TOP_PX = 90
FACE_TOP_PX = 76
FACE_BOTTOM_PX = 146
FACE_FEATHER_PX = 8


def straighten_face(arr):
    out = arr.copy()
    for y in range(FACE_TOP_PX, FACE_BOTTOM_PX):
        weight_y = min(1.0, (y - FACE_TOP_PX) / FACE_FEATHER_PX, (FACE_BOTTOM_PX - 1 - y) / FACE_FEATHER_PX)
        half_width = HEAD_SIDE_HALF_WIDTH_PX if y >= HEAD_SIDE_TOP_PX else FACE_HALF_WIDTH_PX
        for offset in range(1, half_width):
            weight_x = min(1.0, (half_width - offset) / FACE_FEATHER_PX)
            weight = weight_y * weight_x
            target = FACE_AXIS_PX + offset
            out[y, target] = out[y, target] * (1.0 - weight) + arr[y, FACE_AXIS_PX - offset] * weight
    return out


def build_atlas():
    img = Image.open(SHEET_PATH).convert("RGB")
    arr = straighten_face(np.asarray(img, dtype=np.float32))
    bg = np.median(np.vstack([arr[:12].reshape(-1, 3), arr[-12:].reshape(-1, 3)]), axis=0)
    diff = np.linalg.norm(arr - bg, axis=2)
    fg = (diff > BACKGROUND_THRESHOLD).astype(np.uint8) * 255
    eroded = Image.fromarray(fg).filter(ImageFilter.MinFilter(EROSION_SIZE))
    mask = np.asarray(eroded) > 128

    rgb = arr.copy()
    filled = mask.copy()
    for _ in range(GROW_STEPS):
        up = np.roll(filled, -1, axis=0)
        dn = np.roll(filled, 1, axis=0)
        lt = np.roll(filled, -1, axis=1)
        rt = np.roll(filled, 1, axis=1)
        nb = (~filled) & (up | dn | lt | rt)
        if not nb.any():
            break
        acc = np.zeros_like(rgb)
        cnt = np.zeros(mask.shape, dtype=np.float32)
        for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            sh_f = np.roll(np.roll(filled, dy, axis=0), dx, axis=1)
            sh_c = np.roll(np.roll(rgb, dy, axis=0), dx, axis=1)
            use = nb & sh_f
            acc[use] += sh_c[use]
            cnt[use] += 1.0
        rgb[nb] = acc[nb] / cnt[nb][..., None]
        filled[nb] = True

    Image.fromarray(rgb.clip(0, 255).astype(np.uint8)).save(ATLAS_PATH)
    print(f"SAVED {ATLAS_PATH}")


if __name__ == "__main__":
    build_atlas()
