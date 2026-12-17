import sys
from pathlib import Path

import numpy as np
from PIL import Image

from build_normal_maps import LUMINANCE_WEIGHTS, blur, encode, mean_tilt, normals_of
from prop_textures import seamless

REFERENCE = Path("Models/refuge/reference")
MATERIALS_SHEET = "ground_materials.png"
FIRST_SHEET = "ground_sheet.png"
LAYER_PIXELS = 256
BROAD_SIGMA = 26.0
HEIGHT_SIGMA = 1.2
HEIGHT_SPREAD = 2.2
LAYERS = [
    {"name": "mud", "sheet": MATERIALS_SHEET, "box": (25, 26, 490, 489), "evenness": 0.6, "brightness": 1.0, "tilt": 9.0},
    {"name": "dirt", "sheet": MATERIALS_SHEET, "box": (534, 26, 1000, 489), "evenness": 0.5, "brightness": 0.84, "tilt": 9.0},
    {"name": "snow", "sheet": MATERIALS_SHEET, "box": (1044, 26, 1510, 489), "evenness": 0.5, "brightness": 0.84, "tilt": 7.0},
    {"name": "gravel", "sheet": MATERIALS_SHEET, "box": (1044, 533, 1510, 996), "evenness": 0.5, "brightness": 1.0, "tilt": 13.0},
    {"name": "grass", "sheet": FIRST_SHEET, "box": (1258, 668, 1512, 982), "evenness": 0.5, "brightness": 1.0, "tilt": 10.0},
]


def layer_pixels(layer):
    sheet = Image.open(REFERENCE / layer["sheet"]).convert("RGB")
    crop = sheet.crop(layer["box"]).resize((LAYER_PIXELS, LAYER_PIXELS), Image.BOX)
    pixels = seamless(np.asarray(crop, dtype=np.float64))
    broad = np.stack([blur(pixels[..., channel], BROAD_SIGMA, True, True) for channel in range(3)], axis=-1)
    evened = pixels - (broad - pixels.mean(axis=(0, 1))) * layer["evenness"]
    return (evened * layer["brightness"]).clip(0, 255)


def layer_height(pixels):
    luminance = blur((pixels / 255.0) @ LUMINANCE_WEIGHTS, HEIGHT_SIGMA, True, True)
    return (luminance - luminance.mean()) / luminance.std()


def layer_normal(height, tilt):
    strength = 1.0
    for _ in range(4):
        normal = normals_of(height, strength, True, True)
        strength *= tilt / mean_tilt(normal)
    return normals_of(height, strength, True, True)


def main():
    output_dir = Path(sys.argv[1])
    output_dir.mkdir(parents=True, exist_ok=True)
    colors, normals = [], []
    for layer in LAYERS:
        pixels = layer_pixels(layer)
        height = layer_height(pixels)
        blend_height = (0.5 + height / (2.0 * HEIGHT_SPREAD)).clip(0, 1) * 255.0
        colors.append(np.concatenate([pixels, blend_height[..., None]], axis=-1).round().astype(np.uint8))
        normals.append(encode(layer_normal(height, layer["tilt"])))
        print(f"LAYER {layer['name']} mean {pixels.mean(axis=(0, 1)).round().tolist()}")
    Image.fromarray(np.concatenate(colors)).save(output_dir / "ground_layers.png")
    Image.fromarray(np.concatenate(normals)).save(output_dir / "ground_layers_normal.png")


if __name__ == "__main__":
    main()
