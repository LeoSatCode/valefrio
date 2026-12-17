import sys
from pathlib import Path

import numpy as np
from PIL import Image

from build_normal_maps import blur, encode, normals_of

CELL_WIDTH = 32
CELL_HEIGHT = 64
PIXELS_PER_METRE = 128.0
SUPERSAMPLE = 4
EDGE_WOBBLE_METRES = 0.0028
SEED = 1348

BOOT_SOLE = [((0.0, 0.065), (0.056, 0.092)), ((-0.004, -0.01), (0.04, 0.07)), ((0.0, -0.105), (0.043, 0.048))]
BOOT_HEEL_GAP = (-0.062, -0.048)
BOOT_NAILS = [(x, y) for y in (0.015, 0.05, 0.085, 0.12) for x in (-0.024, 0.024)] + [(0.0, 0.135)]
BOOT_NAIL_RADIUS = 0.0075
BARE_SOLE = [((-0.002, 0.05), (0.05, 0.04)), ((0.017, -0.02), (0.024, 0.075)), ((0.004, -0.095), (0.034, 0.042))]
BARE_TOES = [
    ((-0.035, 0.126), (0.0145, 0.019)),
    ((-0.007, 0.134), (0.0085, 0.012)),
    ((0.014, 0.126), (0.008, 0.011)),
    ((0.034, 0.112), (0.008, 0.010)),
    ((0.052, 0.092), (0.0075, 0.010)),
]

GROUND_LOOKS = [
    {
        "name": "frost",
        "sole": (50, 38, 29),
        "deep": (30, 23, 18),
        "rim": (164, 167, 173),
        "sole_alpha": 0.92,
        "rim_alpha": 0.7,
        "strength": 4.0,
        "roughness": 0.9,
    },
    {
        "name": "soil",
        "sole": (36, 27, 20),
        "deep": (22, 16, 12),
        "rim": (112, 89, 65),
        "sole_alpha": 0.72,
        "rim_alpha": 0.34,
        "strength": 4.0,
        "roughness": 0.95,
    },
    {
        "name": "mud",
        "sole": (27, 21, 17),
        "deep": (15, 12, 10),
        "rim": (92, 71, 51),
        "sole_alpha": 0.9,
        "rim_alpha": 0.55,
        "strength": 6.0,
        "roughness": 0.4,
    },
]


def metre_grid():
    columns = (np.arange(CELL_WIDTH * SUPERSAMPLE) + 0.5) / SUPERSAMPLE - CELL_WIDTH / 2
    rows = CELL_HEIGHT / 2 - (np.arange(CELL_HEIGHT * SUPERSAMPLE) + 0.5) / SUPERSAMPLE
    return np.meshgrid(columns / PIXELS_PER_METRE, rows / PIXELS_PER_METRE)


def ellipses(x, y, shapes):
    covered = np.zeros_like(x, dtype=bool)
    for (center_x, center_y), (radius_x, radius_y) in shapes:
        covered |= ((x - center_x) / radius_x) ** 2 + ((y - center_y) / radius_y) ** 2 <= 1.0
    return covered


def wobbled_grid(dice):
    x, y = metre_grid()
    noise = [blur(dice.standard_normal(x.shape), 2.0 * SUPERSAMPLE, False, False) for _ in range(2)]
    return [axis + EDGE_WOBBLE_METRES * field / field.std() for axis, field in zip((x, y), noise)]


def boot_masks(dice):
    x, y = wobbled_grid(dice)
    sole = ellipses(x, y, BOOT_SOLE) & ~((y > BOOT_HEEL_GAP[0]) & (y < BOOT_HEEL_GAP[1]))
    nails = ellipses(x, y, [(nail, (BOOT_NAIL_RADIUS, BOOT_NAIL_RADIUS)) for nail in BOOT_NAILS])
    return sole, nails & sole


def bare_masks(dice):
    x, y = wobbled_grid(dice)
    ball_and_heel = ellipses(x, y, [BARE_SOLE[0], BARE_SOLE[2]])
    return ball_and_heel | ellipses(x, y, [BARE_SOLE[1]] + BARE_TOES), ball_and_heel


def shrink(mask):
    rows, columns = mask.shape
    blocks = mask.astype(float).reshape(
        rows // SUPERSAMPLE, SUPERSAMPLE, columns // SUPERSAMPLE, SUPERSAMPLE
    )
    return blocks.mean(axis=(1, 3))


def print_cell(masks, look, dice):
    sole, deep = (shrink(mask) for mask in masks)
    halo = np.clip(blur(sole, 1.6, False, False) * 2.2 - sole, 0.0, 1.0)
    crumbs = dice.uniform(0.35, 1.0, sole.shape)
    rim = halo * crumbs * (1.0 - sole)
    grain = dice.uniform(0.88, 1.12, sole.shape)[..., None]
    pressed = np.array(look["sole"]) * (1.0 - deep[..., None]) + np.array(look["deep"]) * deep[..., None]
    inside = np.round(sole)[..., None]
    color = (pressed * inside + np.array(look["rim"]) * (1.0 - inside)) * grain
    alpha = np.maximum(sole * look["sole_alpha"], rim * look["rim_alpha"])
    alpha[alpha < 0.06] = 0.0
    rgba = np.concatenate([color, alpha[..., None] * 255.0], axis=-1)
    height = blur(rim * 0.45 - sole * 0.6 - deep * 0.25, 0.7, False, False)
    roughness = 0.95 + (look["roughness"] - 0.95) * sole
    surface = np.stack([np.ones_like(sole), roughness, np.zeros_like(sole)], axis=-1) * 255.0
    return as_bytes(rgba), encode(normals_of(height, look["strength"], False, False)), as_bytes(surface)


def as_bytes(values):
    return np.round(values).clip(0, 255).astype(np.uint8)


def atlas(cells):
    return np.concatenate([np.concatenate(row, axis=1) for row in cells], axis=0)


def preview(color, normal, target):
    layers = np.asarray(Image.open("assets/environment/refuge/ground_layers.png").convert("RGB"), dtype=float)
    ground_rows = [2, 1, 0]
    scene = np.zeros(color.shape[:2] + (3,))
    for column, row in enumerate(ground_rows):
        tile = layers[row * 256 : (row + 1) * 256]
        left = column * CELL_WIDTH
        scene[:, left : left + CELL_WIDTH] = tile[: scene.shape[0], 64 : 64 + CELL_WIDTH]
    alpha = color[..., 3:] / 255.0
    light = np.array([-0.5, 0.5, 0.7])
    facing = normal[..., :3] / 127.5 - 1.0
    shade = (0.3 + 0.7 * np.clip(facing @ light, 0, 1) / light[2])[..., None]
    lit = scene * (1.0 - alpha) + color[..., :3] * shade * alpha
    image = Image.fromarray(as_bytes(lit * 1.6))
    target.parent.mkdir(parents=True, exist_ok=True)
    image.resize((image.width * 6, image.height * 6), Image.NEAREST).save(target)


def main():
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/environment/refuge")
    dice = np.random.default_rng(SEED)
    cells = [
        [print_cell(masks_of(dice), look, dice) for look in GROUND_LOOKS]
        for masks_of in (boot_masks, bare_masks)
    ]
    color, normal, surface = (atlas([[cell[part] for cell in row] for row in cells]) for part in range(3))
    Image.fromarray(color).save(folder / "footprints.png")
    Image.fromarray(normal).save(folder / "footprints_normal.png")
    Image.fromarray(surface).save(folder / "footprints_surface.png")
    if len(sys.argv) > 2:
        preview(color, normal, Path(sys.argv[2]) / "footprints.png")


if __name__ == "__main__":
    main()
