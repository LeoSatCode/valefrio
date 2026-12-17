import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
FACE_ROWS = {"wall_atlas.png": 320, "pillar_atlas.png": 384}
LUMINANCE_WEIGHTS = np.array([0.299, 0.587, 0.114])
LIGHT_DIRECTION = np.array([-0.55, 0.55, 0.63])

CHEST_RELIEF = {"strength": 32.0, "detail_sigma": 6.0, "broad_sigma": 60.0, "wrap": False}
RELIEF = {
    "floor_stone.png": {"strength": 14.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "floor_stone_moss.png": {"strength": 14.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "floor_stone_bones.png": {"strength": 14.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "wall_atlas.png": {"strength": 11.0, "detail_sigma": 1.3, "broad_sigma": 12.0},
    "pillar_atlas.png": {"strength": 11.0, "detail_sigma": 1.3, "broad_sigma": 12.0},
    "floor_wood.png": {"strength": 10.0, "detail_sigma": 1.3, "broad_sigma": 12.0},
    "refuge/ground_dirt.png": {"strength": 12.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "refuge/ground_grass.png": {"strength": 10.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "refuge/ground_stones.png": {"strength": 11.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "refuge/ground_frost.png": {"strength": 8.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "refuge/ground_frost_heavy.png": {"strength": 7.0, "detail_sigma": 1.5, "broad_sigma": 14.0},
    "refuge/ground_ruts.png": {"strength": 14.0, "detail_sigma": 1.5, "broad_sigma": 16.0},
    "refuge/ground_puddle.png": {"strength": 7.0, "detail_sigma": 1.8, "broad_sigma": 14.0},
}

MAX_CALIBRATED_STRENGTH = 14.0
PROP_STONE = {"target_tilt": 9.0, "detail_sigma": 1.0, "broad_sigma": 10.0}
PROP_WOOD = {"target_tilt": 8.0, "detail_sigma": 1.0, "broad_sigma": 10.0}
PROP_BARREL = {"target_tilt": 8.0, "detail_sigma": 1.0, "broad_sigma": 10.0}
PROP_CLOTH = {"target_tilt": 5.0, "detail_sigma": 1.2, "broad_sigma": 10.0}
PROP_TEXTURES = {
    "forge": {
        "forge_stone": PROP_STONE,
        "forge_planks": PROP_WOOD,
        "forge_post": PROP_WOOD,
        "forge_barrel": PROP_BARREL,
        "forge_canvas": PROP_CLOTH,
        "forge_leather": PROP_CLOTH,
    },
    "bonfire": {"bonfire_stone": PROP_STONE, "bonfire_wood": PROP_WOOD, "bonfire_charred": PROP_WOOD},
    "apothecary": {
        "apothecary_stone": PROP_STONE,
        "apothecary_wood": PROP_WOOD,
        "apothecary_barrel": PROP_BARREL,
        "apothecary_canvas": PROP_CLOTH,
    },
    "scribe": {"scribe_planks": PROP_WOOD, "scribe_wood": PROP_WOOD, "scribe_canvas": PROP_CLOTH},
    "infirmary": {
        "infirmary_planks": PROP_WOOD,
        "infirmary_wood": PROP_WOOD,
        "infirmary_barrel": PROP_BARREL,
        "infirmary_canvas": PROP_CLOTH,
        "infirmary_leather": PROP_CLOTH,
        "infirmary_bedding": PROP_CLOTH,
        "infirmary_bandage": PROP_CLOTH,
    },
    "palisade": {
        "palisade_bark": PROP_WOOD,
        "palisade_tip": PROP_WOOD,
        "palisade_planks": PROP_WOOD,
        "palisade_barrel": PROP_BARREL,
        "palisade_canvas": PROP_CLOTH,
    },
    "storehouse": {
        "storehouse_wall": PROP_WOOD,
        "storehouse_planks": PROP_WOOD,
        "storehouse_wood": PROP_WOOD,
        "storehouse_roof": PROP_WOOD,
        "storehouse_barrel": PROP_BARREL,
        "storehouse_sack": PROP_CLOTH,
        "storehouse_banner": PROP_CLOTH,
    },
    "well": {"well_stone": PROP_STONE, "well_wood": PROP_WOOD, "well_roof": PROP_WOOD, "well_bucket": PROP_BARREL},
}
CHEST_PANELS = ["chest_front", "chest_back", "chest_side", "chest_top"]
PROP_RELIEF = {
    **{
        f"Models/{folder}/textures/{name}.png": settings
        for folder, textures in PROP_TEXTURES.items()
        for name, settings in textures.items()
    },
    **{f"assets/containers/chest/textures/{name}.png": CHEST_RELIEF for name in CHEST_PANELS},
}


def gaussian_kernel(sigma):
    radius = max(1, int(round(sigma * 3)))
    offsets = np.arange(-radius, radius + 1)
    weights = np.exp(-(offsets**2) / (2 * sigma * sigma))
    return offsets, weights / weights.sum()


def shifted(values, offset, axis, wrap):
    if wrap:
        return np.roll(values, offset, axis=axis)
    count = values.shape[axis]
    indices = np.clip(np.arange(count) - offset, 0, count - 1)
    return np.take(values, indices, axis=axis)


def blur(values, sigma, wrap_rows, wrap_columns):
    offsets, weights = gaussian_kernel(sigma)
    across = sum(w * shifted(values, o, 1, wrap_columns) for o, w in zip(offsets, weights))
    return sum(w * shifted(across, o, 0, wrap_rows) for o, w in zip(offsets, weights))


def height_field(pixels, settings, wrap_rows, wrap_columns):
    luminance = (pixels[..., :3] / 255.0) @ LUMINANCE_WEIGHTS
    relief = luminance - blur(luminance, settings["broad_sigma"], wrap_rows, wrap_columns)
    return blur(relief, settings["detail_sigma"], wrap_rows, wrap_columns)


def slopes(height, wrap_rows, wrap_columns):
    def central(axis, wrap):
        return (shifted(height, -1, axis, wrap) - shifted(height, 1, axis, wrap)) * 0.5

    return central(1, wrap_columns), central(0, wrap_rows)


def normals_of(height, strength, wrap_rows, wrap_columns):
    along_columns, along_rows = slopes(height, wrap_rows, wrap_columns)
    normal = np.stack(
        [-strength * along_columns, strength * along_rows, np.ones_like(height)], axis=-1
    )
    return normal / np.linalg.norm(normal, axis=-1, keepdims=True)


def encode(normal):
    rgb = np.round((normal * 0.5 + 0.5) * 255).clip(0, 255).astype(np.uint8)
    alpha = np.full(rgb.shape[:2] + (1,), 255, dtype=np.uint8)
    return np.concatenate([rgb, alpha], axis=-1)


def regions(name, height, wraps):
    if name in FACE_ROWS:
        face_rows = FACE_ROWS[name]
        return [(0, face_rows, False), (face_rows, height, True)]
    return [(0, height, wraps)]


def normal_map(pixels, name, settings, strength):
    wraps = settings.get("wrap", True)
    normal = np.zeros(pixels.shape[:2] + (3,))
    for top, bottom, wrap_rows in regions(name, pixels.shape[0], wraps):
        height = height_field(pixels[top:bottom], settings, wrap_rows, wraps)
        normal[top:bottom] = normals_of(height, strength, wrap_rows, wraps)
    return normal


def mean_tilt(normal):
    return np.degrees(np.arccos(normal[..., 2].clip(-1, 1))).mean()


def calibrated_normal_map(pixels, name, settings):
    if "target_tilt" not in settings:
        return normal_map(pixels, name, settings, settings["strength"])
    strength = 1.0
    for _ in range(3):
        normal = normal_map(pixels, name, settings, strength)
        strength = min(strength * settings["target_tilt"] / max(mean_tilt(normal), 0.01), MAX_CALIBRATED_STRENGTH)
    return normal_map(pixels, name, settings, strength)


def preview(pixels, normal):
    light = LIGHT_DIRECTION / np.linalg.norm(LIGHT_DIRECTION)
    shade = 0.25 + 0.75 * np.clip(normal @ light, 0, 1) / light[2]
    flat = pixels[..., :3].astype(float)
    relief = (flat * shade[..., None]).clip(0, 255)
    side_by_side = np.concatenate([flat, relief], axis=1).astype(np.uint8)
    image = Image.fromarray(side_by_side)
    return image.resize((image.width * 2, image.height * 2), Image.NEAREST)


def build(source, settings, preview_target):
    pixels = np.asarray(Image.open(source).convert("RGB")).astype(float)
    normal = calibrated_normal_map(pixels, source.name, settings)
    output = source.with_name(source.stem + "_normal.png")
    Image.fromarray(encode(normal)).save(output)
    tilt = np.degrees(np.arccos(normal[..., 2]))
    print(f"{output.name}: mean tilt {tilt.mean():.1f} deg, 95% {np.percentile(tilt, 95):.1f} deg")
    if preview_target:
        preview_target.parent.mkdir(parents=True, exist_ok=True)
        preview(pixels, normal).save(preview_target)


def main():
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/environment")
    previews = Path(sys.argv[2]) if len(sys.argv) > 2 else None
    for name, settings in RELIEF.items():
        build(folder / name, settings, previews / name if previews else None)
    for path, settings in PROP_RELIEF.items():
        build(ROOT / path, settings, previews / "props" / Path(path).name if previews else None)


if __name__ == "__main__":
    main()
