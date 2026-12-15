import importlib
import math
import random
import sys
from pathlib import Path

from mathutils import Euler, Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder

importlib.reload(prop_builder)
from prop_builder import (
    add_bar,
    add_box,
    add_cylinder,
    add_prism,
    add_rotated_box,
    add_sheet,
    add_sphere,
    color_material,
    fresh_collection,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "Models/scribe/textures"
COLLECTION_NAME = "Scribe"
SEED = 23

LEFT_POST_X = -1.48
RIGHT_POST_X = 1.32
POST_Y = 0.45
POST_SIZE = 0.12
POST_TOP = 2.65
BEAM_Z = 2.52
EAVE_Y = -0.35
EAVE_Z = 2.24
CANOPY_SAG = 0.05
VALANCE_DROP = 0.09

DESK_LEFT = -1.26
DESK_RIGHT = 0.56
DESK_FRONT = -0.44
DESK_BACK = 0.24
DESK_FRONT_Z = 0.86
DESK_BACK_Z = 1.08
DESK_SLOPE = math.atan2(DESK_BACK_Z - DESK_FRONT_Z, DESK_BACK - DESK_FRONT)

WING_RIGHT = 1.06
WING_Z = 0.76

STOOL_CENTER = Vector((-0.36, -0.74, 0.0))
STOOL_HALF_W = 0.22
STOOL_HALF_D = 0.16
STOOL_Z = 0.48

CRATE_LOW = Vector((-1.14, -0.28, 0.0))
CRATE_HIGH = Vector((-0.68, 0.16, 0.36))

CHEST_LOW = Vector((0.86, -0.32, 0.0))
CHEST_HIGH = Vector((1.62, 0.24, 0.56))

MAP_LEFT = -0.96
MAP_RIGHT = 0.68
MAP_Y = 0.34
MAP_BOTTOM_Z = 1.24
MAP_TOP_Z = 1.94

LANTERN_POS = Vector((-1.06, 0.10, 1.04))
INKWELL_POS = Vector((0.80, -0.10, WING_Z))
BOOK_POS = Vector((-0.36, -0.10, (DESK_FRONT_Z + DESK_BACK_Z) / 2))

TILE_METERS = {
    "scribe_canvas": 1.1,
    "scribe_wood": 0.55,
    "scribe_planks": 0.65,
    "scribe_parchment": 0.35,
}
ROPE_COLOR = (0.30, 0.21, 0.12, 1.0)
IRON_COLOR = (0.025, 0.024, 0.024, 1.0)
BRASS_COLOR = (0.32, 0.19, 0.05, 1.0)
FLAME_COLOR = (1.0, 0.48, 0.12, 1.0)
LEATHER_COLOR = (0.16, 0.10, 0.06, 1.0)
INKWELL_COLOR = (0.07, 0.08, 0.09, 1.0)
QUILL_COLOR = (0.76, 0.72, 0.64, 1.0)
WAX_COLOR = (0.38, 0.14, 0.10, 1.0)


def spaced(start, end, count):
    return [start + (end - start) * index / (count - 1) for index in range(count)]


def torn(rng, base, depth):
    return base + rng.uniform(0.0, depth) if rng.random() > 0.22 else base + depth * 2.2


def slope_z(y):
    blend = (y - DESK_FRONT) / (DESK_BACK - DESK_FRONT)
    return DESK_FRONT_Z + (DESK_BACK_Z - DESK_FRONT_Z) * blend


def slope_matrix(angle=DESK_SLOPE, yaw=0.0):
    return Euler((angle, 0.0, yaw), "XYZ").to_matrix().to_4x4()


def canopy_z(y):
    blend = (y - EAVE_Y) / (POST_Y - EAVE_Y)
    straight = EAVE_Z + (BEAM_Z - EAVE_Z) * blend
    return straight - CANOPY_SAG * math.sin(math.pi * max(0.0, min(1.0, blend)))


def unit_quad_uvs(bm):
    layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        xs = [loop.vert.co.x for loop in face.loops]
        zs = [loop.vert.co.z for loop in face.loops]
        min_x, max_x = min(xs), max(xs)
        min_z, max_z = min(zs), max(zs)
        span_x = max(max_x - min_x, 1e-4)
        span_z = max(max_z - min_z, 1e-4)
        for loop in face.loops:
            u = (loop.vert.co.x - min_x) / span_x
            v = (loop.vert.co.z - min_z) / span_z
            loop[layer].uv = (u, v)


def book_page_uvs(bm):
    layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        xs = [loop.vert.co.x for loop in face.loops]
        ys = [loop.vert.co.y for loop in face.loops]
        min_x, max_x = min(xs), max(xs)
        min_y, max_y = min(ys), max(ys)
        span_x = max(max_x - min_x, 1e-4)
        span_y = max(max_y - min_y, 1e-4)
        for loop in face.loops:
            u = (loop.vert.co.x - min_x) / span_x
            v = (loop.vert.co.y - min_y) / span_y
            loop[layer].uv = (u, v)


def frame(bm):
    half = POST_SIZE / 2
    for x in (LEFT_POST_X, RIGHT_POST_X):
        add_box(bm, (x - half, POST_Y - half, 0.0), (x + half, POST_Y + half, POST_TOP))
        add_box(bm, (x - half * 1.35, POST_Y - half * 1.35, POST_TOP - 0.04), (x + half * 1.35, POST_Y + half * 1.35, POST_TOP + 0.02))
        add_bar(bm, (x, POST_Y + 0.08, BEAM_Z), (x, EAVE_Y - 0.08, EAVE_Z), 0.08)
        add_bar(bm, (x, POST_Y, 1.98), (x, EAVE_Y + 0.14, EAVE_Z + 0.04), 0.07)
    add_bar(bm, (LEFT_POST_X - 0.24, POST_Y, BEAM_Z), (RIGHT_POST_X + 0.24, POST_Y, BEAM_Z), 0.09)
    add_bar(bm, (LEFT_POST_X - 0.06, EAVE_Y, EAVE_Z), (RIGHT_POST_X + 0.06, EAVE_Y, EAVE_Z), 0.07)
    add_bar(bm, (LEFT_POST_X, POST_Y - 0.07, 2.26), (RIGHT_POST_X, POST_Y - 0.07, 2.26), 0.05)


def ropes(bm):
    for x in (LEFT_POST_X, RIGHT_POST_X):
        for z in (0.38, 1.48, 2.24, BEAM_Z):
            add_cylinder(bm, (x, POST_Y, z - 0.05), 0.085, 0.085, 0.10, 6)


def canopy(bm):
    rng = random.Random(SEED)
    xs = spaced(LEFT_POST_X - 0.08, RIGHT_POST_X + 0.08, 21)
    ys = spaced(EAVE_Y - 0.04, POST_Y + 0.08, 9)
    rows = [[(x, y, canopy_z(y) + 0.04 + rng.uniform(0.0, 0.02)) for x in xs] for y in ys]
    add_sheet(bm, rows)
    for edge, outward in ((0, -1), (len(ys) - 1, 1)):
        y = ys[edge]
        hem = []
        for x in xs:
            span = (x - LEFT_POST_X) / (RIGHT_POST_X - LEFT_POST_X)
            swag = VALANCE_DROP * math.sin(math.pi * max(0.0, min(1.0, span)))
            hem.append((x + rng.uniform(-0.025, 0.025), y + outward * 0.025, canopy_z(y) + 0.04 - torn(rng, swag + 0.05, 0.08)))
        top = rows[edge]
        add_sheet(bm, [hem, top] if outward < 0 else [top, hem])


def backdrop(bm):
    rng = random.Random(SEED + 2)
    xs = spaced(LEFT_POST_X + 0.24, RIGHT_POST_X - 0.24, 15)
    columns = []
    for x in xs:
        fold = 0.03 * math.sin(x * 4.5)
        bottom = torn(rng, 0.96, 0.05)
        columns.append([(x, POST_Y - 0.06 + fold, bottom + (2.25 - bottom) * t) for t in spaced(0.0, 1.0, 6)])
    add_sheet(bm, [list(row) for row in zip(*columns)])


def hanging_map(bm):
    rows = [
        [(MAP_LEFT, MAP_Y, MAP_BOTTOM_Z), (MAP_RIGHT, MAP_Y, MAP_BOTTOM_Z)],
        [(MAP_LEFT, MAP_Y, MAP_TOP_Z), (MAP_RIGHT, MAP_Y, MAP_TOP_Z)],
    ]
    add_sheet(bm, rows)


def map_rods(bm):
    for z in (MAP_BOTTOM_Z - 0.015, MAP_TOP_Z + 0.015):
        add_box(bm, (MAP_LEFT - 0.05, MAP_Y - 0.02, z - 0.015), (MAP_RIGHT + 0.05, MAP_Y + 0.02, z + 0.015))


def desk_frame(bm):
    leg = 0.08
    for x in (DESK_LEFT + 0.06, DESK_RIGHT - 0.06):
        add_box(bm, (x - leg / 2, DESK_FRONT + 0.05, 0.0), (x + leg / 2, DESK_FRONT + 0.05 + leg, DESK_FRONT_Z - 0.04))
        add_box(bm, (x - leg / 2, DESK_BACK - 0.05 - leg, 0.0), (x + leg / 2, DESK_BACK - 0.05, DESK_BACK_Z - 0.04))
        add_box(bm, (x - 0.03, DESK_FRONT + 0.08, 0.20), (x + 0.03, DESK_BACK - 0.08, 0.26))
        add_bar(bm, (x, DESK_FRONT + 0.09, 0.45), (x, DESK_BACK - 0.09, 0.78), 0.055)
        add_bar(bm, (x, DESK_FRONT + 0.09, 0.74), (x, DESK_BACK - 0.09, 0.94), 0.06)
    add_box(bm, (DESK_LEFT + 0.06, DESK_FRONT + 0.06, DESK_FRONT_Z - 0.14), (DESK_RIGHT - 0.06, DESK_FRONT + 0.12, DESK_FRONT_Z - 0.04))
    add_box(bm, (DESK_LEFT + 0.06, DESK_BACK - 0.12, DESK_BACK_Z - 0.16), (DESK_RIGHT - 0.06, DESK_BACK - 0.06, DESK_BACK_Z - 0.04))
    add_box(bm, (DESK_LEFT + 0.08, (DESK_FRONT + DESK_BACK) / 2 - 0.03, 0.20), (DESK_RIGHT - 0.08, (DESK_FRONT + DESK_BACK) / 2 + 0.03, 0.26))
    for x in (DESK_RIGHT + 0.22,):
        for y in (DESK_FRONT + 0.10, DESK_BACK - 0.08):
            add_box(bm, (x - 0.035, y - 0.035, 0.0), (x + 0.035, y + 0.035, WING_Z - 0.04))
    add_box(bm, (DESK_RIGHT - 0.04, DESK_FRONT + 0.08, WING_Z - 0.12), (WING_RIGHT - 0.04, DESK_BACK - 0.06, WING_Z - 0.04))
    add_box(bm, (LANTERN_POS.x - 0.14, LANTERN_POS.y - 0.14, DESK_BACK_Z - 0.08), (LANTERN_POS.x + 0.14, LANTERN_POS.y + 0.14, LANTERN_POS.z))


def desk_tops(bm):
    center_y = (DESK_FRONT + DESK_BACK) / 2
    center_z = (DESK_FRONT_Z + DESK_BACK_Z) / 2
    depth = (DESK_BACK - DESK_FRONT) / math.cos(DESK_SLOPE) + 0.06
    add_rotated_box(
        bm,
        ((DESK_LEFT + DESK_RIGHT) / 2, center_y, center_z - 0.025),
        (DESK_RIGHT - DESK_LEFT + 0.06, depth, 0.05),
        slope_matrix(),
    )
    add_rotated_box(
        bm,
        ((DESK_LEFT + DESK_RIGHT) / 2, DESK_FRONT + 0.01, DESK_FRONT_Z + 0.015),
        (DESK_RIGHT - DESK_LEFT + 0.06, 0.04, 0.04),
        slope_matrix(),
    )
    add_box(bm, (DESK_RIGHT, DESK_FRONT + 0.04, WING_Z - 0.045), (WING_RIGHT + 0.04, DESK_BACK - 0.02, WING_Z))


def stool(bm):
    cx, cy, _ = STOOL_CENTER
    add_box(bm, (cx - STOOL_HALF_W, cy - STOOL_HALF_D, STOOL_Z - 0.045), (cx + STOOL_HALF_W, cy + STOOL_HALF_D, STOOL_Z))
    for sx in (-1, 1):
        for sy in (-1, 1):
            lx = cx + sx * (STOOL_HALF_W - 0.05)
            ly = cy + sy * (STOOL_HALF_D - 0.04)
            add_box(bm, (lx - 0.03, ly - 0.03, 0.0), (lx + 0.03, ly + 0.03, STOOL_Z - 0.045))
    add_box(bm, (cx - STOOL_HALF_W + 0.05, cy - 0.025, 0.12), (cx + STOOL_HALF_W - 0.05, cy + 0.025, 0.17))


def crate(bm):
    low, high = CRATE_LOW, CRATE_HIGH
    wall = 0.035
    add_box(bm, low, (high.x, high.y, low.z + 0.04))
    add_box(bm, (low.x, low.y, low.z), (low.x + wall, high.y, high.z))
    add_box(bm, (high.x - wall, low.y, low.z), (high.x, high.y, high.z))
    add_box(bm, (low.x, low.y, low.z), (high.x, low.y + wall, high.z))
    add_box(bm, (low.x, high.y - wall, low.z), (high.x, high.y, high.z))
    for x in (low.x, high.x - 0.05):
        for y in (low.y, high.y - 0.05):
            add_box(bm, (x - 0.01, y - 0.01, low.z), (x + 0.06, y + 0.06, high.z + 0.015))


def chest_wood(bm):
    low, high = CHEST_LOW, CHEST_HIGH
    lid_z = high.z - 0.12
    add_box(bm, (low.x, low.y, low.z), (high.x, high.y, lid_z))
    add_box(bm, (low.x - 0.02, low.y - 0.02, lid_z), (high.x + 0.02, high.y + 0.02, high.z))


def chest_iron(bm):
    low, high = CHEST_LOW, CHEST_HIGH
    for x in (low.x + 0.14, high.x - 0.14):
        add_box(bm, (x - 0.035, low.y - 0.03, low.z + 0.02), (x + 0.035, high.y + 0.03, high.z + 0.012))
    add_box(bm, (low.x - 0.025, low.y - 0.028, high.z - 0.14), (high.x + 0.025, high.y + 0.028, high.z - 0.09))


def chest_lock(bm):
    low, high = CHEST_LOW, CHEST_HIGH
    mid_x = (low.x + high.x) / 2
    add_box(bm, (mid_x - 0.045, low.y - 0.04, high.z - 0.22), (mid_x + 0.045, low.y - 0.01, high.z - 0.08))


def add_scroll(bm, center, radius, length, yaw, pitch):
    rotation = Euler((math.pi / 2 + pitch, 0.0, yaw), "XYZ").to_matrix().to_4x4()
    start = Vector(center) - rotation @ Vector((0, 0, length / 2))
    add_cylinder(bm, start, radius, radius, length, 8, rotation)


def scrolls(bm):
    for offset_x, yaw in ((-0.52, 0.08), (-0.36, -0.05)):
        y = -0.10
        center = Vector((BOOK_POS.x + offset_x, y, slope_z(y) + 0.04))
        add_scroll(bm, center, 0.035, 0.34, yaw, DESK_SLOPE)
    crate_scrolls = (
        (Vector((CRATE_LOW.x + 0.12, -0.06, 0.30)), 0.036, 0.34, 0.15, -1.25),
        (Vector((CRATE_LOW.x + 0.22, -0.02, 0.31)), 0.034, 0.36, -0.2, -1.15),
        (Vector((CRATE_LOW.x + 0.32, -0.08, 0.28)), 0.034, 0.32, 0.1, -1.30),
    )
    for center, radius, length, yaw, pitch in crate_scrolls:
        add_scroll(bm, center, radius, length, yaw, pitch)
    chest_mid_x = (CHEST_LOW.x + CHEST_HIGH.x) / 2
    chest_mid_y = (CHEST_LOW.y + CHEST_HIGH.y) / 2
    add_scroll(bm, (chest_mid_x - 0.04, chest_mid_y - 0.08, CHEST_HIGH.z + 0.038), 0.036, 0.44, math.pi / 2 + 0.08, 0.0)
    add_scroll(bm, (chest_mid_x + 0.06, chest_mid_y + 0.06, CHEST_HIGH.z + 0.038), 0.034, 0.40, math.pi / 2 - 0.12, 0.0)


def book_cover(bm):
    rot = slope_matrix()
    add_rotated_box(bm, BOOK_POS + Vector((0.0, 0.0, 0.01)), (0.58, 0.38, 0.02), rot)


def book_pages(bm):
    rot = slope_matrix()
    for side in (-1, 1):
        tilt = slope_matrix(DESK_SLOPE, 0.0) @ Euler((0.0, side * 0.08, 0.0), "XYZ").to_matrix().to_4x4()
        offset = rot @ Vector((side * 0.135, 0.0, 0.034))
        add_rotated_box(bm, BOOK_POS + offset, (0.25, 0.34, 0.036), tilt)


def lantern_iron(bm):
    x, y, z = LANTERN_POS
    add_box(bm, (x - 0.09, y - 0.09, z), (x + 0.09, y + 0.09, z + 0.035))
    for sx in (-1, 1):
        for sy in (-1, 1):
            add_bar(bm, (x + sx * 0.065, y + sy * 0.065, z + 0.03), (x + sx * 0.055, y + sy * 0.055, z + 0.21), 0.018)
    add_cylinder(bm, (x, y, z + 0.20), 0.10, 0.04, 0.06, 6)
    add_cylinder(bm, (x, y, z + 0.26), 0.04, 0.02, 0.035, 6)
    add_cylinder(bm, (x, y, z + 0.288), 0.025, 0.025, 0.015, 6)


def lantern_flame(bm):
    x, y, z = LANTERN_POS
    add_cylinder(bm, (x, y, z + 0.035), 0.048, 0.042, 0.15, 6)
    add_sphere(bm, (x, y, z + 0.11), 0.036, 6, 4, 1.3)


def inkwell(bm):
    x, y, z = INKWELL_POS
    add_cylinder(bm, (x, y, z), 0.055, 0.048, 0.08, 8)
    add_cylinder(bm, (x, y, z + 0.08), 0.03, 0.034, 0.035, 8)


def quill(bm):
    base = INKWELL_POS + Vector((0.0, 0.0, 0.09))
    tilt = Euler((0.08, 0.22, 0.15), "XYZ").to_matrix().to_4x4()
    tip = base + (tilt @ Vector((0.0, 0.0, 0.32)))
    add_bar(bm, base, tip, 0.011)
    vane_outline = [
        Vector((0.005, -0.004, 0.08)),
        Vector((0.042, -0.004, 0.13)),
        Vector((0.046, -0.004, 0.22)),
        Vector((0.024, -0.004, 0.30)),
        Vector((0.004, -0.004, 0.325)),
    ]
    transformed = [base + (tilt @ point) for point in vane_outline]
    offset = tilt @ Vector((0.0, 0.008, 0.0))
    add_prism(bm, transformed, offset)


def wax_seal(bm):
    x, y, z = INKWELL_POS.x - 0.18, INKWELL_POS.y - 0.02, WING_Z
    add_cylinder(bm, (x, y, z), 0.03, 0.028, 0.018, 6)


def build_scribe():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    canvas, wood, planks, parchment, book_page, map_tex = (
        texture_material(name, TEXTURES)
        for name in (
            "scribe_canvas",
            "scribe_wood",
            "scribe_planks",
            "scribe_parchment",
            "scribe_book_page",
            "scribe_map",
        )
    )
    iron = color_material("scribe_iron", IRON_COLOR)
    piece("scribe_frame", frame, [wood])
    piece("scribe_ropes", ropes, [color_material("scribe_rope", ROPE_COLOR)])
    piece("scribe_canopy", canopy, [canvas])
    piece("scribe_backdrop", backdrop, [canvas])
    piece("scribe_map", hanging_map, [map_tex], unit_quad_uvs)
    piece("scribe_map_rods", map_rods, [wood])
    piece("scribe_desk_frame", desk_frame, [wood])
    piece("scribe_desk_tops", desk_tops, [planks])
    piece("scribe_stool", stool, [wood])
    piece("scribe_crate", crate, [planks])
    piece("scribe_chest_wood", chest_wood, [planks])
    piece("scribe_chest_iron", chest_iron, [iron])
    piece("scribe_chest_lock", chest_lock, [color_material("scribe_brass", BRASS_COLOR)])
    piece("scribe_scrolls", scrolls, [parchment])
    piece("scribe_book_cover", book_cover, [color_material("scribe_leather", LEATHER_COLOR)])
    piece("scribe_book_pages", book_pages, [book_page], book_page_uvs)
    piece("scribe_lantern_iron", lantern_iron, [iron])
    piece("scribe_lantern_flame", lantern_flame, [color_material("scribe_flame", FLAME_COLOR, FLAME_COLOR, 5.0)])
    piece("scribe_inkwell", inkwell, [color_material("scribe_inkwell", INKWELL_COLOR)])
    piece("scribe_quill", quill, [color_material("scribe_quill", QUILL_COLOR)])
    piece("scribe_wax_seal", wax_seal, [color_material("scribe_wax", WAX_COLOR)])
    return collection


SCRIBE_CLOSE_UPS = {
    "desk_top": ((-0.1, -1.7, 1.65), (-0.25, -0.05, 1.0)),
    "lantern": ((-0.55, -0.75, 1.45), (-1.06, 0.10, 1.15)),
    "inkwell": ((1.15, -0.75, 1.20), (0.78, -0.10, 0.90)),
    "chest": ((1.35, -1.35, 0.85), (1.20, -0.05, 0.35)),
    "crate": ((-0.90, -1.10, 0.65), (-0.90, -0.05, 0.25)),
}

run(build_scribe, "scribe", (0.0, -0.15, 1.35), 4.4, SCRIBE_CLOSE_UPS)
