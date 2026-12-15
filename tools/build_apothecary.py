import importlib
import math
import random
import sys
from pathlib import Path

from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder

importlib.reload(prop_builder)
from prop_builder import (
    add_bar,
    add_box,
    add_cylinder,
    add_sheet,
    add_sphere,
    color_material,
    cylinder_uvs,
    fresh_collection,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "Models/apothecary/textures"
COLLECTION_NAME = "Apothecary"
SEED = 11

HALF_WIDTH = 1.8
HALF_DEPTH = 1.2
POST_SIZE = 0.12
POST_TOP = 2.4
EAVE = 2.2
RIDGE_FRONT = 2.95
RIDGE_BACK = 2.8
ROOF_OVERHANG = 0.15
ROOF_SAG = 0.1
VALANCE_DROP = 0.28
TIE_HEIGHT = 1.2

TABLE_LOW = Vector((-0.7, 0.15, 0.0))
TABLE_HIGH = Vector((0.95, 0.65, 0.84))
SHELF_LOW = Vector((-1.55, 0.72, 0.0))
SHELF_HIGH = Vector((-1.0, 1.02, 1.65))
SHELF_BOARDS = (0.55, 1.05, 1.5)
BARREL_CENTER = Vector((-1.38, -0.15, 0.0))
BARREL_RADIUS = 0.28
BARREL_HEIGHT = 0.75
SMALL_CRATE = (Vector((-1.0, 0.2, 0.0)), Vector((-0.72, 0.6, 0.42)))
BIG_CRATE = (Vector((1.0, -0.35, 0.0)), Vector((1.68, 0.25, 0.42)))
ALEMBIC_CENTER = Vector((0.68, 0.42, TABLE_HIGH.z))
MORTAR_CENTER = Vector((0.3, 0.35, TABLE_HIGH.z))
HERB_LINE_Y = -0.95
HERB_LINE_Z = 2.02
HERB_XS = (-0.8, -0.4, 0.0, 0.4, 0.8)
HERB_KINDS = ("green", "green", "green", "purple", "green")
HERB_LENGTH = 0.38
HERB_STEMS = 14
HERB_SPREAD = 0.13

TILE_METERS = {
    "apothecary_canvas": 1.2,
    "apothecary_wood": 0.6,
    "apothecary_stone": 0.25,
    "apothecary_herbs_green": 0.3,
    "apothecary_herbs_purple": 0.3,
}
ROPE_COLOR = (0.28, 0.2, 0.12, 1.0)
COPPER_COLOR = (0.55, 0.26, 0.11, 1.0)
IRON_COLOR = (0.12, 0.11, 0.1, 1.0)
FLAME_COLOR = (1.0, 0.45, 0.1, 1.0)
GLASS_COLORS = {
    "glass_green": (0.22, 0.3, 0.2, 1.0),
    "glass_blue": (0.3, 0.36, 0.4, 1.0),
    "glass_red": (0.42, 0.13, 0.09, 1.0),
    "glass_amber": (0.45, 0.28, 0.1, 1.0),
}
CORK_COLOR = (0.42, 0.3, 0.18, 1.0)


def ridge(y):
    blend = (y + HALF_DEPTH) / (2 * HALF_DEPTH)
    return RIDGE_FRONT + (RIDGE_BACK - RIDGE_FRONT) * blend


def roof_z(x, y):
    reach = min(abs(x) / HALF_WIDTH, 1.0 + ROOF_OVERHANG / HALF_WIDTH)
    straight = ridge(y) + (EAVE - ridge(y)) * reach
    return straight - ROOF_SAG * math.sin(math.pi * min(reach, 1.0))


def spaced(start, end, count):
    return [start + (end - start) * index / (count - 1) for index in range(count)]


def torn(rng, base, depth):
    return base + rng.uniform(0.0, depth) if rng.random() > 0.2 else base + depth * 2.2


def frame(bm):
    half = POST_SIZE / 2
    for x in (-HALF_WIDTH, HALF_WIDTH):
        for y in (-HALF_DEPTH, HALF_DEPTH):
            add_box(bm, (x - half, y - half, 0.0), (x + half, y + half, POST_TOP))
            add_box(bm, (x - half * 1.4, y - half * 1.4, POST_TOP - 0.04), (x + half * 1.4, y + half * 1.4, POST_TOP + 0.03))
        add_bar(bm, (x, -HALF_DEPTH - 0.05, EAVE), (x, HALF_DEPTH + 0.05, EAVE), 0.08)
    add_bar(bm, (0.0, -HALF_DEPTH - 0.1, RIDGE_FRONT + 0.03), (0.0, HALF_DEPTH + 0.1, RIDGE_BACK + 0.03), 0.08)
    for y in (-HALF_DEPTH, HALF_DEPTH):
        for side in (-1, 1):
            add_bar(bm, (side * HALF_WIDTH, y, EAVE), (0.0, y, ridge(y)), 0.06)


def roof(bm):
    rng = random.Random(SEED)
    xs = spaced(-HALF_WIDTH - ROOF_OVERHANG, HALF_WIDTH + ROOF_OVERHANG, 19)
    ys = spaced(-HALF_DEPTH - 0.08, HALF_DEPTH + 0.08, 10)
    rows = [[(x, y, roof_z(x, y) + 0.04 + rng.uniform(0.0, 0.025)) for x in xs] for y in ys]
    add_sheet(bm, rows)
    for edge, outward in ((0, -1), (len(ys) - 1, 1)):
        y = ys[edge]
        hem = []
        for x in xs:
            swag = VALANCE_DROP * math.sin(math.pi * min(abs(x) / HALF_WIDTH, 1.0))
            hem.append((x + rng.uniform(-0.03, 0.03), y + outward * 0.03, roof_z(x, y) + 0.04 - torn(rng, swag + 0.05, 0.07)))
        top = rows[edge]
        add_sheet(bm, [hem, top] if outward < 0 else [top, hem])


def back_wall(bm):
    rng = random.Random(SEED + 1)
    xs = spaced(-HALF_WIDTH - 0.02, HALF_WIDTH + 0.02, 19)
    y = HALF_DEPTH + 0.03
    columns = []
    for x in xs:
        fold = 0.04 * math.sin(x * 5.0)
        top = roof_z(x, y) + 0.02
        bottom = torn(rng, 0.02, 0.1)
        columns.append([(x, y + fold, bottom + (top - bottom) * t) for t in spaced(0.0, 1.0, 6)])
    add_sheet(bm, [list(row) for row in zip(*columns)])


def side_walls(bm):
    for side in (-1, 1):
        rng = random.Random(SEED + 2 + side)
        x = side * (HALF_WIDTH + 0.03)
        ys = spaced(-HALF_DEPTH + 0.35, HALF_DEPTH + 0.02, 12)
        columns = []
        for y in ys:
            fold = side * 0.035 * math.sin(y * 6.0)
            bottom = torn(rng, 0.02, 0.1)
            columns.append([(x + fold, y, bottom + (EAVE + 0.02 - bottom) * t) for t in spaced(0.0, 1.0, 5)])
        rows = [list(row) for row in zip(*columns)]
        add_sheet(bm, rows if side > 0 else [list(reversed(row)) for row in rows])


def tied_curtains(bm):
    levels = ((EAVE + 0.02, 0.62), (1.75, 0.32), (TIE_HEIGHT, 0.1), (0.65, 0.3), (0.0, 0.46))
    for side in (-1, 1):
        rng = random.Random(SEED + 5 + side)
        post_x = side * HALF_WIDTH
        rows = []
        for z, width in levels:
            row = []
            for t in spaced(0.0, 1.0, 6):
                x = post_x - side * width * t
                fold = 0.05 * math.sin(t * math.pi * 3.0)
                height = z if z > 0.0 else torn(rng, 0.03, 0.1)
                row.append((x, -HALF_DEPTH - 0.06 - fold, height))
            rows.append(row if side > 0 else list(reversed(row)))
        add_sheet(bm, list(reversed(rows)))


def ropes(bm):
    for x in (-HALF_WIDTH, HALF_WIDTH):
        for z in (TIE_HEIGHT, EAVE - 0.08):
            add_cylinder(bm, (x, -HALF_DEPTH, z - 0.05), 0.09, 0.09, 0.1, 6)
    previous = None
    for t in spaced(0.0, 1.0, 9):
        x = -1.0 + 2.0 * t
        point = Vector((x, HERB_LINE_Y, HERB_LINE_Z - 0.08 * math.sin(math.pi * t)))
        if previous:
            add_bar(bm, previous, point, 0.025)
        previous = point
    for x in HERB_XS:
        add_bar(bm, herb_top(x) + Vector((0, 0, 0.04)), herb_top(x) - Vector((0, 0, 0.05)), 0.05)


def herb_top(x):
    t = (x + 1.0) / 2.0
    return Vector((x, HERB_LINE_Y, HERB_LINE_Z - 0.08 * math.sin(math.pi * t) - 0.02))


def herbs(kind):
    def build(bm):
        rng = random.Random(SEED + 20 + len(kind))
        for x, herb_kind in zip(HERB_XS, HERB_KINDS):
            if herb_kind != kind:
                continue
            tie = herb_top(x) - Vector((0, 0, 0.07))
            length = HERB_LENGTH + rng.uniform(-0.05, 0.05)
            add_cylinder(bm, tie - Vector((0, 0, 0.12)), 0.03, 0.045, 0.12, 6)
            for stem in range(HERB_STEMS):
                angle = 2 * math.pi * stem / HERB_STEMS + rng.uniform(-0.3, 0.3)
                spread = rng.uniform(0.05, HERB_SPREAD)
                drop = length * rng.uniform(0.7, 1.0)
                tip = tie + Vector((spread * math.cos(angle), spread * math.sin(angle) * 0.6, -drop))
                add_bar(bm, tie - Vector((0, 0, 0.05)), tip, rng.uniform(0.022, 0.034))

    return build


def table(bm):
    low, high = TABLE_LOW, TABLE_HIGH
    add_box(bm, (low.x - 0.05, low.y - 0.05, high.z - 0.06), (high.x + 0.05, high.y + 0.05, high.z))
    for x in (low.x + 0.05, high.x - 0.05):
        for y in (low.y + 0.05, high.y - 0.05):
            add_box(bm, (x - 0.04, y - 0.04, 0.0), (x + 0.04, y + 0.04, high.z - 0.06))
    add_box(bm, (low.x + 0.05, (low.y + high.y) / 2 - 0.03, 0.18), (high.x - 0.05, (low.y + high.y) / 2 + 0.03, 0.26))


def shelf(bm):
    low, high = SHELF_LOW, SHELF_HIGH
    for x in (low.x, high.x - 0.05):
        for y in (low.y, high.y - 0.05):
            add_box(bm, (x, y, 0.0), (x + 0.05, y + 0.05, high.z))
    for z in SHELF_BOARDS:
        add_box(bm, (low.x - 0.02, low.y, z), (high.x + 0.02, high.y, z + 0.035))


def crates(bm):
    for low, high in (SMALL_CRATE, BIG_CRATE):
        add_box(bm, low, high)
        add_box(bm, low - Vector((0.02, 0.02, 0.0)), Vector((high.x + 0.02, high.y + 0.02, low.z + 0.06)))
        add_box(bm, Vector((low.x - 0.02, low.y - 0.02, high.z - 0.06)), high + Vector((0.02, 0.02, 0.0)))


def barrel(bm):
    add_cylinder(bm, BARREL_CENTER, BARREL_RADIUS, BARREL_RADIUS, BARREL_HEIGHT, 12)


def bottle_spots():
    rng = random.Random(SEED + 30)
    colors = list(GLASS_COLORS)
    spots = []
    for index, x in enumerate((-0.5, -0.3, -0.12, 0.05)):
        spots.append((Vector((x, 0.42 + rng.uniform(-0.08, 0.08), TABLE_HIGH.z)), colors[index % 4], index % 2 == 0))
    for z in SHELF_BOARDS[1:]:
        for x in (-1.45, -1.2):
            spots.append((Vector((x + 0.04, 0.87, z + 0.035)), colors[rng.randrange(4)], True))
    for index, x in enumerate((1.15, 1.32, 1.5)):
        spots.append((Vector((x, -0.05 + 0.1 * (index % 2), BIG_CRATE[1].z)), colors[(index + 1) % 4], index != 1))
    return spots


def bottles(color):
    def build(bm):
        for base, bottle_color, round_flask in bottle_spots():
            if bottle_color != color:
                continue
            if round_flask:
                add_sphere(bm, base + Vector((0, 0, 0.075)), 0.075, 8, 5)
                add_cylinder(bm, base + Vector((0, 0, 0.13)), 0.022, 0.018, 0.09, 6)
            else:
                add_cylinder(bm, base, 0.05, 0.05, 0.16, 7)
                add_cylinder(bm, base + Vector((0, 0, 0.16)), 0.05, 0.02, 0.05, 7)
                add_cylinder(bm, base + Vector((0, 0, 0.21)), 0.02, 0.02, 0.05, 6)

    return build


def corks(bm):
    for base, _, round_flask in bottle_spots():
        top = base + Vector((0, 0, 0.22 if round_flask else 0.26))
        add_cylinder(bm, top, 0.022, 0.026, 0.035, 6)


def mortar(bm):
    add_cylinder(bm, MORTAR_CENTER, 0.07, 0.11, 0.09, 8)
    add_bar(bm, MORTAR_CENTER + Vector((-0.03, 0.0, 0.06)), MORTAR_CENTER + Vector((0.07, -0.02, 0.2)), 0.035)


def alembic_copper(bm):
    pot = ALEMBIC_CENTER + Vector((0, 0, 0.2))
    add_sphere(bm, pot, 0.12, 8, 6, 0.85)
    add_cylinder(bm, pot + Vector((0, 0, 0.08)), 0.04, 0.04, 0.1, 6)
    add_sphere(bm, pot + Vector((0, 0, 0.22)), 0.07, 8, 5)
    head = pot + Vector((0, 0, 0.24))
    elbow = head + Vector((0.22, 0.0, 0.02))
    add_bar(bm, head, elbow, 0.025)
    add_bar(bm, elbow, elbow + Vector((0.04, 0.0, -0.3)), 0.025)


def alembic_stand(bm):
    for angle in (0.0, 2.1, 4.2):
        foot = ALEMBIC_CENTER + Vector((0.12 * math.cos(angle), 0.12 * math.sin(angle), 0.0))
        add_bar(bm, foot, ALEMBIC_CENTER + Vector((0.09 * math.cos(angle), 0.09 * math.sin(angle), 0.12)), 0.02)
    add_cylinder(bm, ALEMBIC_CENTER + Vector((0, 0, 0.11)), 0.11, 0.11, 0.02, 8)


def flame(bm):
    add_cylinder(bm, ALEMBIC_CENTER + Vector((0, 0, 0.005)), 0.035, 0.0, 0.09, 5)


def build_apothecary():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    canvas, wood, staves, green, purple, stone = (
        texture_material(name, TEXTURES)
        for name in (
            "apothecary_canvas",
            "apothecary_wood",
            "apothecary_barrel",
            "apothecary_herbs_green",
            "apothecary_herbs_purple",
            "apothecary_stone",
        )
    )
    piece("apothecary_frame", frame, [wood])
    piece("apothecary_roof", roof, [canvas])
    piece("apothecary_back_wall", back_wall, [canvas])
    piece("apothecary_side_walls", side_walls, [canvas])
    piece("apothecary_curtains", tied_curtains, [canvas])
    piece("apothecary_ropes", ropes, [color_material("apothecary_rope", ROPE_COLOR)])
    piece("apothecary_herbs_green", herbs("green"), [green])
    piece("apothecary_herbs_purple", herbs("purple"), [purple])
    piece("apothecary_table", table, [wood])
    piece("apothecary_shelf", shelf, [wood])
    piece("apothecary_crates", crates, [wood])
    piece("apothecary_barrel", barrel, [staves, wood], cylinder_uvs(BARREL_CENTER, BARREL_HEIGHT, 3.0, TILE_METERS["apothecary_wood"]))
    for name, color in GLASS_COLORS.items():
        piece(f"apothecary_{name}", bottles(name), [color_material(f"apothecary_{name}", color)])
    piece("apothecary_corks", corks, [color_material("apothecary_cork", CORK_COLOR)])
    piece("apothecary_mortar", mortar, [stone])
    piece("apothecary_alembic", alembic_copper, [color_material("apothecary_copper", COPPER_COLOR)])
    piece("apothecary_alembic_stand", alembic_stand, [color_material("apothecary_iron", IRON_COLOR)])
    piece("apothecary_flame", flame, [color_material("apothecary_flame", FLAME_COLOR, FLAME_COLOR, 4.0)])
    return collection


APOTHECARY_CLOSE_UPS = {
    "table": ((0.4, -1.6, 1.5), (0.1, 0.4, 0.95)),
    "shelf": ((-0.6, -1.0, 1.4), (-1.25, 0.85, 1.0)),
    "herbs": ((0.0, -2.6, 1.9), (0.0, HERB_LINE_Y, 1.8)),
    "inside": ((0.0, -3.2, 1.6), (0.0, 0.5, 1.0)),
}

run(build_apothecary, "apothecary", (0.0, 0.0, 1.45), 5.0, APOTHECARY_CLOSE_UPS)
