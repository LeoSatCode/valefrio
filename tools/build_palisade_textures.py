import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/palisade/reference/palisade_sheet.png"),
    {
        "palisade_bark": (152, 96, 165, 130),
        "palisade_tip": (152, 96, 165, 130),
        "palisade_canvas": (618, 458, 634, 500),
        "palisade_barrel": (906, 580, 944, 622),
    },
    wrapped_whole={"palisade_barrel"},
    brighten={"palisade_tip": 1.4},
    planks_from="palisade_bark",
    planks_name="palisade_planks",
)
