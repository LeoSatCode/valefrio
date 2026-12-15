import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/forge/reference/forge_sheet.png"),
    {
        "forge_stone": (565, 700, 670, 860),
        "forge_post": (490, 425, 558, 500),
        "forge_canvas": (1300, 620, 1440, 780),
        "forge_iron": (480, 360, 560, 385),
        "forge_leather": (130, 290, 190, 350),
        "forge_barrel": (642, 385, 743, 495),
    },
    wrapped_whole={"forge_barrel"},
    planks_from="forge_post",
    planks_name="forge_planks",
)
