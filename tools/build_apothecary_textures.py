import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/apothecary/reference/apothecary_sheet.png"),
    {
        "apothecary_canvas": (1000, 630, 1250, 745),
        "apothecary_wood": (600, 425, 740, 488),
        "apothecary_barrel": (108, 370, 192, 488),
        "apothecary_herbs_green": (292, 190, 322, 262),
        "apothecary_herbs_purple": (476, 195, 508, 270),
        "apothecary_stone": (450, 350, 495, 368),
    },
    wrapped_whole={"apothecary_barrel"},
    brighten={"apothecary_herbs_green": 1.45, "apothecary_herbs_purple": 1.5},
)
