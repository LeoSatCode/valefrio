import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/storehouse/reference/storehouse_sheet.png"),
    {
        "storehouse_wall": (340, 470, 480, 545),
        "storehouse_wood": (196, 480, 290, 545),
        "storehouse_roof": (720, 490, 860, 585),
        "storehouse_barrel": (756, 240, 800, 292),
        "storehouse_sack": (372, 264, 420, 286),
        "storehouse_banner": (196, 62, 236, 108),
        "storehouse_red": (255, 76, 273, 92),
    },
    wrapped_whole={"storehouse_barrel"},
    flattened={"storehouse_banner", "storehouse_sack"},
    brighten={"storehouse_wall": 1.12, "storehouse_wood": 1.28, "storehouse_roof": 1.15, "storehouse_sack": 1.22, "storehouse_banner": 1.18},
    planks_from="storehouse_wood",
    planks_name="storehouse_planks",
)
