import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prop_textures import build_textures

build_textures(
    Path("Models/scribe/reference/scribe_sheet.png"),
    {
        "scribe_canvas": (1005, 678, 1170, 759),
        "scribe_wood": (637, 462, 667, 503),
        "scribe_parchment": (533, 138, 567, 174),
        "scribe_book_page": (1068, 808, 1120, 872),
        "scribe_map": (278, 128, 596, 282),
    },
    wrapped_whole={"scribe_map", "scribe_book_page"},
    planks_from="scribe_wood",
    planks_name="scribe_planks",
    brighten={"scribe_parchment": 1.4},
)
