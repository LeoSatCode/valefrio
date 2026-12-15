import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

TEXTURE_SIZE = 128
SEAM_BLEND = 0.25
PLANK_WIDTH = 32
PLANK_GAP_DARKNESS = 0.35
FLATTEN_BLUR_RADIUS = 14


def seamless(pixels):
    height, width, _ = pixels.shape
    rolled = np.roll(np.roll(pixels, height // 2, axis=0), width // 2, axis=1)
    ramp_x = np.minimum(np.arange(width), np.arange(width)[::-1]) / (width * SEAM_BLEND)
    ramp_y = np.minimum(np.arange(height), np.arange(height)[::-1]) / (height * SEAM_BLEND)
    weight = np.clip(np.minimum.outer(ramp_y, ramp_x), 0.0, 1.0)[..., None]
    return pixels * weight + rolled * (1.0 - weight)


def planks(wood_pixels):
    pixels = wood_pixels.copy()
    for plank, left in enumerate(range(0, TEXTURE_SIZE, PLANK_WIDTH)):
        pixels[:, left : left + PLANK_WIDTH] = np.roll(pixels[:, left : left + PLANK_WIDTH], plank * 37, axis=0)
        pixels[:, left : left + 2] *= PLANK_GAP_DARKNESS
    return pixels


def flatten(crop):
    pixels = np.asarray(crop, dtype=np.float32)
    shading = np.asarray(crop.filter(ImageFilter.GaussianBlur(FLATTEN_BLUR_RADIUS)), dtype=np.float32)
    return pixels - shading + shading.mean(axis=(0, 1))


def save(pixels, path):
    Image.fromarray(pixels.clip(0, 255).astype(np.uint8)).save(path)
    print(f"TEXTURE {Path(path).stem}")


def build_textures(sheet_path, crops, wrapped_whole=(), planks_from=None, planks_name=None, brighten=None, flattened=(), straightened=None):
    output_dir = Path(sys.argv[1])
    output_dir.mkdir(parents=True, exist_ok=True)
    sheet = Image.open(sheet_path).convert("RGB")
    for name, box in crops.items():
        source = sheet
        if name in (straightened or {}):
            center = ((box[0] + box[2]) / 2, (box[1] + box[3]) / 2)
            source = sheet.rotate(-straightened[name], center=center, resample=Image.NEAREST)
        crop = source.crop(box).resize((TEXTURE_SIZE, TEXTURE_SIZE), Image.NEAREST)
        pixels = flatten(crop) if name in flattened else np.asarray(crop, dtype=np.float32)
        if name not in wrapped_whole:
            pixels = seamless(pixels)
        pixels = pixels * (brighten or {}).get(name, 1.0)
        save(pixels, output_dir / f"{name}.png")
        if name == planks_from:
            save(planks(pixels), output_dir / f"{planks_name}.png")
