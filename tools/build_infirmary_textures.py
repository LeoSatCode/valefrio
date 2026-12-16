import random
import sys
from pathlib import Path

from PIL import Image, ImageEnhance

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/infirmary/reference/infirmary_sheet.png"),
    {
        "infirmary_canvas": (295, 462, 395, 542),
        "infirmary_wood": (732, 596, 814, 622),
        "infirmary_barrel": (448, 244, 500, 316),
        "infirmary_red": (780, 456, 804, 496),
        "infirmary_bedding": (318, 478, 372, 522),
    },
    wrapped_whole={"infirmary_barrel"},
    brighten={"infirmary_canvas": 1.25, "infirmary_bedding": 1.45, "infirmary_wood": 1.35},
    flattened={"infirmary_canvas", "infirmary_bedding"},
    planks_from="infirmary_wood",
    planks_name="infirmary_planks",
)

TEXTURES_DIR = Path(sys.argv[1])
bedding = Image.open(TEXTURES_DIR / "infirmary_bedding.png").convert("RGB")
bandage = ImageEnhance.Color(bedding).enhance(0.32)
bandage = ImageEnhance.Brightness(bandage).enhance(1.38)
bandage = ImageEnhance.Contrast(bandage).enhance(1.12)
bandage.save(TEXTURES_DIR / "infirmary_bandage.png")

canvas = Image.open(TEXTURES_DIR / "infirmary_canvas.png").convert("RGB").resize((64, 64), Image.NEAREST)
pixels = canvas.load()
mean = sum(0.299 * pixels[x, y][0] + 0.587 * pixels[x, y][1] + 0.114 * pixels[x, y][2] for y in range(64) for x in range(64)) / (64 * 64)
rng = random.Random(37)
leather = Image.new("RGB", (64, 64))
out = leather.load()
for y in range(64):
    for x in range(64):
        r, g, b = pixels[x, y]
        lum = 0.299 * r + 0.587 * g + 0.114 * b
        delta = (lum - mean) * 0.55 + rng.uniform(-7.0, 7.0)
        lr = max(36, min(145, int(96 + delta * 1.15)))
        lg = max(20, min(98, int(58 + delta * 0.72)))
        lb = max(12, min(68, int(37 + delta * 0.48)))
        out[x, y] = (lr, lg, lb)
for _ in range(16):
    sx, sy = rng.randrange(64), rng.randrange(64)
    length = rng.randint(4, 11)
    dx, dy = rng.choice(((1, 0), (0, 1), (1, 1), (1, -1)))
    darken = rng.uniform(0.74, 0.86)
    for step in range(length):
        px, py = (sx + dx * step) % 64, (sy + dy * step) % 64
        cr, cg, cb = out[px, py]
        out[px, py] = (int(cr * darken), int(cg * darken), int(cb * darken))
leather.resize((128, 128), Image.NEAREST).save(TEXTURES_DIR / "infirmary_leather.png")
