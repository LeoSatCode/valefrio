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
