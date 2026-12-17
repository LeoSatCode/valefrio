import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image

AROUND_PX = 128
ALONG_PX = 96
SEED = 23
CRACKS = 8
STROKE_PX = 3
TIP_BAND_PX = 4
CRACK_BASE = np.array([70, 18, 6], dtype=np.float32)
GLOW_HOT = np.array([255, 196, 92], dtype=np.float32)
GLOW_WARM = np.array([240, 92, 18], dtype=np.float32)


def stamp(mask, x, y, value):
    for dy in range(STROKE_PX):
        for dx in range(STROKE_PX):
            row = y + dy - STROKE_PX // 2
            if 0 <= row < ALONG_PX:
                column = (x + dx - STROKE_PX // 2) % AROUND_PX
                core = 1.0 if dx == STROKE_PX // 2 and dy == STROKE_PX // 2 else 0.7
                mask[row, column] = max(mask[row, column], value * core)


def walk_crack(mask, rng, x, y, length):
    heading_down = True
    while length > 0 and y < ALONG_PX:
        if heading_down:
            run = rng.randint(4, 14)
            for _ in range(run):
                stamp(mask, x, y, heat_at(y))
                y += 1
            heading_down = False
        else:
            run = rng.randint(2, 6)
            step = rng.choice((-1, 1))
            for _ in range(run):
                stamp(mask, x, y, heat_at(y))
                x += step
            heading_down = True
        length -= run
        if rng.random() < 0.08:
            walk_crack(mask, rng, x, y, length // 2)


def heat_at(y):
    return 1.0 - 0.55 * (y / ALONG_PX)


def crack_mask():
    rng = random.Random(SEED)
    mask = np.zeros((ALONG_PX, AROUND_PX), dtype=np.float32)
    for index in range(CRACKS):
        x = int((index + rng.uniform(0.1, 0.9)) * AROUND_PX / CRACKS)
        y = int(rng.uniform(0.0, 0.35) ** 1.4 * ALONG_PX)
        walk_crack(mask, rng, x, y, rng.randint(int(ALONG_PX * 0.45), int(ALONG_PX * 0.95)))
    for row in range(TIP_BAND_PX):
        fade = 1.0 - row / TIP_BAND_PX
        mask[row] = np.maximum(mask[row], fade * (0.75 + 0.25 * np.array([rng.random() for _ in range(AROUND_PX)])))
    return mask


def build(textures):
    charred = np.asarray(Image.open(textures / "bonfire_charred.png").convert("RGB"), dtype=np.float32)
    rows = np.arange(ALONG_PX) % charred.shape[0]
    columns = np.arange(AROUND_PX) % charred.shape[1]
    base = charred[rows][:, columns]
    mask = crack_mask()[..., None]
    lit = np.clip(mask, 0.0, 1.0)
    color = base * (1.0 - lit) + CRACK_BASE * lit
    heat = np.clip((mask - 0.35) / 0.65, 0.0, 1.0)
    glow = (GLOW_WARM * (1.0 - heat) + GLOW_HOT * heat) * lit
    Image.fromarray(color.astype(np.uint8)).save(textures / "bonfire_log_cracks.png")
    Image.fromarray(glow.astype(np.uint8)).save(textures / "bonfire_log_cracks_glow.png")


if __name__ == "__main__":
    build(Path(sys.argv[1]))
