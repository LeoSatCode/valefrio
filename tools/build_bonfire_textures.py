import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/bonfire/reference/bonfire_sheet.png"),
    {
        "bonfire_stone": (358, 344, 390, 370),
        "bonfire_wood": (228, 153, 239, 217),
        "bonfire_iron": (286, 208, 344, 246),
        "bonfire_charred": (328, 306, 346, 324),
    },
    brighten={"bonfire_stone": 1.3, "bonfire_charred": 0.72},
    straightened={"bonfire_wood": -25.0},
)
