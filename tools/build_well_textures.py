import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/well/reference/well_sheet.png"),
    {
        "well_stone": (246, 218, 410, 294),
        "well_roof": (705, 388, 812, 440),
        "well_wood": (212, 368, 326, 408),
        "well_bucket": (322, 180, 364, 210),
    },
    wrapped_whole={"well_bucket"},
    brighten={"well_wood": 1.0, "well_roof": 1.05},
)
