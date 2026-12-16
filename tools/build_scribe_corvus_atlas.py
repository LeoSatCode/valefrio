from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

TEXTURES_DIR = Path(__file__).resolve().parent.parent / "Models" / "scribe_corvus" / "textures"
SHEET_PATH = TEXTURES_DIR / "scribe_corvus_sheet.png"
ATLAS_PATH = TEXTURES_DIR / "scribe_corvus_atlas.png"

FLOOD_THRESHOLD = 22.0
EROSION_SIZE = 3
GROW_STEPS = 64


def flood_background(arr, bg):
    h, w, _ = arr.shape
    close = np.linalg.norm(arr - bg, axis=2) < FLOOD_THRESHOLD
    visited = np.zeros((h, w), dtype=bool)
    queue = deque()
    for x in range(w):
        for y in (0, h - 1):
            if close[y, x] and not visited[y, x]:
                visited[y, x] = True
                queue.append((y, x))
    for y in range(h):
        for x in (0, w - 1):
            if close[y, x] and not visited[y, x]:
                visited[y, x] = True
                queue.append((y, x))
    while queue:
        y, x = queue.popleft()
        for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and 0 <= nx < w and not visited[ny, nx] and close[ny, nx]:
                visited[ny, nx] = True
                queue.append((ny, nx))
    return visited


def main():
    img = Image.open(SHEET_PATH).convert("RGB")
    arr = np.asarray(img, dtype=np.float32)
    bg = np.median(np.vstack([arr[:12].reshape(-1, 3), arr[-12:].reshape(-1, 3)]), axis=0)
    is_bg = flood_background(arr, bg)
    fg = (~is_bg).astype(np.uint8) * 255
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
    main()
