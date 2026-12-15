import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import save, seamless

SHEET = Path("Models/refuge/reference/ground_sheet.png")
TILE_PIXELS = 256
GROUND_CROPS = {
    "ground_dirt": (330, 330, 590, 590),
    "ground_grass": (1258, 668, 1512, 982),
    "ground_stones": (1258, 31, 1512, 304),
    "ground_frost": (952, 31, 1222, 304),
    "ground_frost_heavy": (1258, 349, 1512, 624),
    "ground_ruts": (952, 668, 1222, 982),
    "ground_puddle": (952, 349, 1222, 624),
}


def main():
    output_dir = Path(sys.argv[1])
    output_dir.mkdir(parents=True, exist_ok=True)
    sheet = Image.open(SHEET).convert("RGB")
    for name, box in GROUND_CROPS.items():
        crop = sheet.crop(box).resize((TILE_PIXELS, TILE_PIXELS), Image.NEAREST)
        save(seamless(np.asarray(crop, dtype=np.float32)), output_dir / f"{name}.png")


main()
