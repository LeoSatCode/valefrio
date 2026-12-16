import importlib
import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder

importlib.reload(prop_builder)
from prop_builder import (
    add_bar,
    add_box,
    add_rotated_box,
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

HALF_WIDTH = 2.2
HALF_DEPTH = 1.6
POST_SIZE = 0.12
POST_TOP = 2.4
EAVE = 2.2
RIDGE_FRONT = 3.05
RIDGE_BACK = 2.9
ROOF_OVERHANG = 0.15
ROOF_SAG = 0.1
VALANCE_DROP = 0.28
TIE_HEIGHT = 1.2

TABLE_LOW = Vector((-1.25, 0.95, 0.0))
TABLE_HIGH = Vector((1.05, 1.45, 0.84))
TABLE_DEPTH_CENTER = (TABLE_LOW.y + TABLE_HIGH.y) / 2
SHELF_LOW = Vector((-2.05, 1.15, 0.0))
SHELF_HIGH = Vector((-1.5, 1.45, 1.65))
SHELF_BOARDS = (0.55, 1.05, 1.5)
SHELF_BOTTLE_Y = 1.3
BARREL_CENTER = Vector((-1.75, 0.2, 0.0))
BARREL_RADIUS = 0.28
BARREL_HEIGHT = 0.75
SMALL_CRATE = (Vector((-2.05, 0.55, 0.0)), Vector((-1.75, 0.95, 0.42)))
BIG_CRATE = (Vector((1.45, 0.8, 0.0)), Vector((2.05, 1.4, 0.42)))
BIG_CRATE_CENTER_Y = (BIG_CRATE[0].y + BIG_CRATE[1].y) / 2
CAULDRON_CENTER = Vector((-1.15, -0.6, 0.0))
CAULDRON_SEGMENTS = 14
CAULDRON_OUTER = ((0.0, 0.17), (0.17, 0.18), (0.27, 0.26), (0.32, 0.38), (0.31, 0.5), (0.27, 0.59), (0.285, 0.62), (0.3, 0.645))
CAULDRON_INNER = ((0.265, 0.645), (0.245, 0.6), (0.28, 0.5), (0.29, 0.38), (0.24, 0.27), (0.14, 0.21), (0.0, 0.2))
CAULDRON_BREW_HEIGHT = 0.55
CAULDRON_BREW_RADIUS = 0.275
CAULDRON_LEG_HEIGHT = 0.2
CAULDRON_STONE_RING = 0.4
CAULDRON_STONES = 9
CAULDRON_EMBER_RADIUS = 0.24
CAULDRON_COAL_LUMPS = 18
BREW_COLOR = (0.12, 0.45, 0.06, 1.0)
EMBER_COLOR = (1.0, 0.32, 0.05, 1.0)
CHARCOAL_COLOR = (0.035, 0.03, 0.028, 1.0)
LADLE_FOOT = Vector((0.06, 0.0, 0.42))
LADLE_REST = Vector((0.285, 0.0, 0.66))
LADLE_LENGTH = 0.82
LADLE_YAW_DEG = -35.0
ALEMBIC_CENTER = Vector((0.75, TABLE_DEPTH_CENTER, TABLE_HIGH.z))
MORTAR_CENTER = Vector((0.3, TABLE_DEPTH_CENTER - 0.05, TABLE_HIGH.z))
HERB_LINE_Y = -1.3
HERB_LINE_Z = 2.1
HERB_XS = (-1.2, -0.6, 0.0, 0.6, 1.2)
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
TINCTURE_COLOR = (0.35, 0.85, 0.2, 1.0)
TINCTURE_GLOW = 3.0
BENCH_TOP = TABLE_HIGH.z
BENCH_BOTTLES = (
    (Vector((-0.62, 1.32)), "glass_amber", False, 1.25, None),
    (Vector((-0.48, 1.12)), "glass_blue", True, 0.7, None),
    (Vector((-0.36, 1.36)), "glass_green", True, 1.15, None),
    (Vector((-0.22, 1.18)), "glass_red", False, 0.65, None),
    (Vector((-0.5, 1.0)), "glass_green", False, 0.8, 2.3),
    (Vector((0.1, 1.38)), "glass_amber", True, 0.6, None),
)
SPILL_CENTER = Vector((-0.42, 0.98))
FUNNEL_BOTTLE = 0
BOOK_CENTER = Vector((-0.98, 1.17))
BOOK_YAW_DEG = 14.0
CANDLE_CENTER = Vector((-1.12, 1.38))
RETORT_CENTER = Vector((-0.12, 1.33))
CRUCIBLE_CENTER = Vector((0.43, 1.05))
PESTLE_YAW_DEG = -35.0
POWDER_CENTER = Vector((0.18, 1.02))
LEAF_SCRAPS = 14
PARCHMENT_COLOR = (0.62, 0.54, 0.38, 1.0)
BOOK_COVER_COLOR = (0.2, 0.09, 0.05, 1.0)
INK_COLOR = (0.03, 0.025, 0.03, 1.0)
WAX_COLOR = (0.7, 0.64, 0.5, 1.0)
POWDER_COLOR = (0.72, 0.62, 0.3, 1.0)
LEAF_COLOR = (0.2, 0.24, 0.09, 1.0)
CLAY_COLOR = (0.36, 0.2, 0.12, 1.0)
RECEIVER_CENTER = Vector((ALEMBIC_CENTER.x + 0.22, ALEMBIC_CENTER.y, TABLE_HIGH.z))
RECEIVER_RADIUS = 0.075
SHELF_JAR_CENTER = Vector(((SHELF_LOW.x + SHELF_HIGH.x) / 2, SHELF_BOTTLE_Y, SHELF_BOARDS[0] + 0.035))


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


def upper_frame(bm):
    for x in (-HALF_WIDTH, HALF_WIDTH):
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
        x = HERB_XS[0] + (HERB_XS[-1] - HERB_XS[0]) * t
        point = Vector((x, HERB_LINE_Y, HERB_LINE_Z - 0.08 * math.sin(math.pi * t)))
        if previous:
            add_bar(bm, previous, point, 0.025)
        previous = point
    for x in HERB_XS:
        add_bar(bm, herb_top(x) + Vector((0, 0, 0.04)), herb_top(x) - Vector((0, 0, 0.05)), 0.05)


def herb_top(x):
    t = (x - HERB_XS[0]) / (HERB_XS[-1] - HERB_XS[0])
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
    spots = [(Vector((spot.x, spot.y, BENCH_TOP)), color, round_flask, scale, lying) for spot, color, round_flask, scale, lying in BENCH_BOTTLES]
    for z in SHELF_BOARDS[1:]:
        for x in (SHELF_LOW.x + 0.14, SHELF_HIGH.x - 0.14):
            spots.append((Vector((x, SHELF_BOTTLE_Y, z + 0.035)), colors[rng.randrange(4)], True, 1.0, None))
    for index, y in enumerate((-0.18, 0.0, 0.18)):
        spots.append((Vector((1.75 + 0.08 * (index % 2), BIG_CRATE_CENTER_Y + y, BIG_CRATE[1].z)), colors[(index + 1) % 4], index != 1, 1.0, None))
    return spots


def placed(bm, base, scale, lying, radius, build):
    before = set(bm.verts)
    build(bm)
    added = [vertex for vertex in bm.verts if vertex not in before]
    matrix = Matrix.Translation(base) @ Matrix.Scale(scale, 4)
    if lying is not None:
        matrix = Matrix.Translation(base + Vector((0, 0, radius * scale))) @ Matrix.Rotation(lying, 4, "Z") @ Matrix.Rotation(math.pi / 2, 4, "Y") @ Matrix.Scale(scale, 4)
    bmesh.ops.transform(bm, verts=added, matrix=matrix @ Matrix.Translation(-base))


def bottles(color):
    def build(bm):
        for base, bottle_color, round_flask, scale, lying in bottle_spots():
            if bottle_color != color:
                continue

            def shape(bm, base=base, round_flask=round_flask):
                if round_flask:
                    add_sphere(bm, base + Vector((0, 0, 0.075)), 0.075, 8, 5)
                    add_cylinder(bm, base + Vector((0, 0, 0.13)), 0.022, 0.018, 0.09, 6)
                else:
                    add_cylinder(bm, base, 0.05, 0.05, 0.16, 7)
                    add_cylinder(bm, base + Vector((0, 0, 0.16)), 0.05, 0.02, 0.05, 7)
                    add_cylinder(bm, base + Vector((0, 0, 0.21)), 0.02, 0.02, 0.05, 6)

            placed(bm, base, scale, lying, 0.075 if round_flask else 0.05, shape)

    return build


def corks(bm):
    for index, (base, _, round_flask, scale, lying) in enumerate(bottle_spots()):
        if lying is not None or index == FUNNEL_BOTTLE:
            continue

        def cork(bm, base=base, round_flask=round_flask):
            add_cylinder(bm, base + Vector((0, 0, 0.22 if round_flask else 0.26)), 0.022, 0.026, 0.035, 6)

        placed(bm, base, scale, lying, 0.0, cork)


def funnel(bm):
    base, _, _, scale, _ = bottle_spots()[FUNNEL_BOTTLE]
    neck_top = base + Vector((0, 0, 0.26 * scale))
    add_cylinder(bm, neck_top - Vector((0, 0, 0.04)), 0.012, 0.012, 0.05, 6)
    add_cylinder(bm, neck_top + Vector((0, 0, 0.01)), 0.014, 0.07, 0.07, 8)


def bench_spill(bm):
    rng = random.Random(SEED + 90)
    for index in range(6):
        radius = 0.05 if index == 0 else rng.uniform(0.012, 0.035)
        offset = Vector((0, 0)) if index == 0 else Vector((rng.uniform(-0.09, 0.09), rng.uniform(-0.05, 0.03)))
        stretch = Matrix.Rotation(rng.uniform(0, math.pi), 4, "Z") @ Matrix.Diagonal((rng.uniform(1.0, 1.9), 1.0, 1.0, 1.0))
        add_cylinder(bm, (SPILL_CENTER.x + offset.x, SPILL_CENTER.y + offset.y, BENCH_TOP), radius, radius, 0.002, 8, stretch)
    add_cylinder(bm, (SPILL_CENTER.x + 0.03, TABLE_LOW.y - 0.05, BENCH_TOP - 0.12), 0.006, 0.006, 0.12, 5)


def book_pages(bm):
    turn = Matrix.Rotation(math.radians(BOOK_YAW_DEG), 4, "Z")
    for side in (-1, 1):
        tilt = Matrix.Rotation(side * 0.12, 4, "Y")
        center = Vector((BOOK_CENTER.x, BOOK_CENTER.y, 0.0)) + turn.to_3x3() @ Vector((side * 0.085, 0.0, 0.0))
        add_rotated_box(bm, (center.x, center.y, BENCH_TOP + 0.025), (0.16, 0.22, 0.025), turn @ tilt)


def book_cover(bm):
    turn = Matrix.Rotation(math.radians(BOOK_YAW_DEG), 4, "Z")
    add_rotated_box(bm, (BOOK_CENTER.x, BOOK_CENTER.y, BENCH_TOP + 0.006), (0.36, 0.24, 0.012), turn)
    add_rotated_box(bm, (BOOK_CENTER.x, BOOK_CENTER.y, BENCH_TOP + 0.018), (0.025, 0.24, 0.03), turn)


def ink_stains(bm):
    rng = random.Random(SEED + 100)
    turn = Matrix.Rotation(math.radians(BOOK_YAW_DEG), 4, "Z")
    for _ in range(5):
        local = Vector((rng.uniform(-0.15, 0.15), rng.uniform(-0.08, 0.08), 0.0))
        center = Vector((BOOK_CENTER.x, BOOK_CENTER.y, 0.0)) + turn.to_3x3() @ local
        radius = rng.uniform(0.008, 0.02)
        add_cylinder(bm, (center.x, center.y, BENCH_TOP + 0.052 - abs(local.x) * 0.12), radius, radius, 0.002, 6)
    pot = CANDLE_CENTER + Vector((0.12, -0.08))
    add_cylinder(bm, (pot.x, pot.y, BENCH_TOP), 0.03, 0.025, 0.05, 7)


def candle(bm):
    add_cylinder(bm, (CANDLE_CENTER.x, CANDLE_CENTER.y, BENCH_TOP), 0.05, 0.05, 0.012, 8)
    add_cylinder(bm, (CANDLE_CENTER.x, CANDLE_CENTER.y, BENCH_TOP + 0.012), 0.025, 0.022, 0.07, 7)
    add_sphere(bm, Vector((CANDLE_CENTER.x + 0.02, CANDLE_CENTER.y, BENCH_TOP + 0.05)), 0.012, 5, 3, 1.8)


def candle_top():
    return Vector((CANDLE_CENTER.x, CANDLE_CENTER.y, BENCH_TOP + 0.082))


def candle_wick(bm):
    add_cylinder(bm, candle_top(), 0.003, 0.003, 0.015, 4)


def candle_flame(bm):
    add_cylinder(bm, candle_top() + Vector((0, 0, 0.01)), 0.01, 0.0, 0.03, 5)


def retort(bm):
    bulb = Vector((RETORT_CENTER.x, RETORT_CENTER.y, BENCH_TOP + 0.08))
    add_sphere(bm, bulb, 0.08, 8, 6)
    add_bar(bm, bulb + Vector((0.03, 0.0, 0.06)), bulb + Vector((0.2, -0.04, -0.02)), 0.022)


def crucible(bm):
    add_cylinder(bm, (CRUCIBLE_CENTER.x, CRUCIBLE_CENTER.y, BENCH_TOP), 0.035, 0.05, 0.07, 7)


def tongs(bm):
    pivot = Vector((CRUCIBLE_CENTER.x + 0.1, CRUCIBLE_CENTER.y + 0.05, BENCH_TOP + 0.012))
    for spread in (-0.12, 0.12):
        direction = Vector((math.cos(2.6 + spread), math.sin(2.6 + spread), 0.0))
        add_bar(bm, pivot, pivot + direction * 0.1 + Vector((0, 0, 0.01)), 0.01)
        add_bar(bm, pivot, pivot - direction * 0.14, 0.012)


def pestle(bm):
    direction = Vector((math.cos(math.radians(PESTLE_YAW_DEG)), math.sin(math.radians(PESTLE_YAW_DEG)), 0.0))
    start = MORTAR_CENTER + Vector((0.12, -0.02, 0.02))
    add_bar(bm, start, start + direction * 0.15, 0.03)


def powder(bm):
    rng = random.Random(SEED + 110)
    add_sphere(bm, Vector((POWDER_CENTER.x, POWDER_CENTER.y, BENCH_TOP)), 0.05, 7, 4, 0.35)
    for _ in range(7):
        offset = Vector((rng.uniform(-0.1, 0.1), rng.uniform(-0.05, 0.05), 0.0))
        radius = rng.uniform(0.008, 0.018)
        add_cylinder(bm, (POWDER_CENTER.x + offset.x, POWDER_CENTER.y + offset.y, BENCH_TOP), radius, radius, 0.002, 6)
    add_cylinder(bm, MORTAR_CENTER + Vector((0, 0, 0.07)), 0.085, 0.07, 0.012, 8)


def leaf_scraps(bm):
    rng = random.Random(SEED + 120)
    for _ in range(LEAF_SCRAPS):
        center = Vector((rng.uniform(-0.3, 0.45), rng.uniform(TABLE_LOW.y + 0.04, TABLE_HIGH.y - 0.06), BENCH_TOP + 0.003))
        rotation = Matrix.Rotation(rng.uniform(0, math.pi), 4, "Z") @ Matrix.Rotation(rng.uniform(-0.3, 0.3), 4, "X")
        add_rotated_box(bm, center, (rng.uniform(0.03, 0.06), rng.uniform(0.012, 0.025), 0.003), rotation)


def mortar(bm):
    add_cylinder(bm, MORTAR_CENTER, 0.07, 0.11, 0.09, 8)


def alembic_copper(bm):
    pot = ALEMBIC_CENTER + Vector((0, 0, 0.2))
    add_sphere(bm, pot, 0.12, 8, 6, 0.85)
    add_cylinder(bm, pot + Vector((0, 0, 0.08)), 0.04, 0.04, 0.1, 6)
    add_sphere(bm, pot + Vector((0, 0, 0.22)), 0.07, 8, 5)
    head = pot + Vector((0, 0, 0.24))
    elbow = head + Vector((0.22, 0.0, 0.02))
    add_bar(bm, head, elbow, 0.025)
    add_bar(bm, elbow, elbow + Vector((0.04, 0.0, -0.3)), 0.025)


def steam_vent(bm):
    head_top = ALEMBIC_CENTER + Vector((0, 0, 0.49))
    add_box(bm, head_top - Vector((0.03, 0.03, 0.02)), head_top + Vector((0.03, 0.03, 0.0)))


def tincture(bm):
    add_sphere(bm, RECEIVER_CENTER + Vector((0, 0, RECEIVER_RADIUS)), RECEIVER_RADIUS, 8, 5)
    bench_spill(bm)
    add_cylinder(bm, SHELF_JAR_CENTER, 0.085, 0.085, 0.19, 8)


def tincture_glass(bm):
    add_cylinder(bm, RECEIVER_CENTER + Vector((0, 0, 2 * RECEIVER_RADIUS - 0.01)), 0.024, 0.02, 0.07, 6)
    add_cylinder(bm, SHELF_JAR_CENTER + Vector((0, 0, 0.19)), 0.085, 0.05, 0.04, 8)
    add_cylinder(bm, SHELF_JAR_CENTER + Vector((0, 0, 0.23)), 0.05, 0.055, 0.035, 8)


def alembic_stand(bm):
    for angle in (0.0, 2.1, 4.2):
        foot = ALEMBIC_CENTER + Vector((0.12 * math.cos(angle), 0.12 * math.sin(angle), 0.0))
        add_bar(bm, foot, ALEMBIC_CENTER + Vector((0.09 * math.cos(angle), 0.09 * math.sin(angle), 0.12)), 0.02)
    add_cylinder(bm, ALEMBIC_CENTER + Vector((0, 0, 0.11)), 0.11, 0.11, 0.02, 8)


def flame(bm):
    add_cylinder(bm, ALEMBIC_CENTER + Vector((0, 0, 0.005)), 0.035, 0.0, 0.09, 5)


def lathe(bm, profile, center):
    rings = []
    for radius, height in profile:
        if radius == 0.0:
            rings.append([bm.verts.new(center + Vector((0, 0, height)))])
            continue
        rings.append(
            [
                bm.verts.new(center + Vector((radius * math.cos(angle), radius * math.sin(angle), height)))
                for angle in (2 * math.pi * index / CAULDRON_SEGMENTS for index in range(CAULDRON_SEGMENTS))
            ]
        )
    for lower, upper in zip(rings[:-1], rings[1:]):
        for index in range(CAULDRON_SEGMENTS):
            following = (index + 1) % CAULDRON_SEGMENTS
            if len(lower) == 1:
                bm.faces.new([lower[0], upper[index], upper[following]])
            elif len(upper) == 1:
                bm.faces.new([lower[index], lower[following], upper[0]])
            else:
                bm.faces.new([lower[index], lower[following], upper[following], upper[index]])


def cauldron(bm):
    lathe(bm, CAULDRON_OUTER + CAULDRON_INNER, CAULDRON_CENTER)
    for angle in (0.0, 2 * math.pi / 3, 4 * math.pi / 3):
        direction = Vector((math.cos(angle), math.sin(angle), 0.0))
        add_bar(bm, CAULDRON_CENTER + direction * 0.2 + Vector((0, 0, 0.24)), CAULDRON_CENTER + direction * 0.25, 0.035)
    for side in (-1.0, 1.0):
        ear = CAULDRON_CENTER + Vector((side * 0.31, 0.0, 0.56))
        add_bar(bm, ear, ear + Vector((side * 0.06, 0.0, 0.03)), 0.022)
        add_bar(bm, ear + Vector((side * 0.06, 0.0, 0.03)), ear + Vector((side * 0.05, 0.0, 0.09)), 0.022)


def brew(bm):
    add_cylinder(bm, CAULDRON_CENTER + Vector((0, 0, CAULDRON_BREW_HEIGHT - 0.01)), CAULDRON_BREW_RADIUS, CAULDRON_BREW_RADIUS, 0.01, CAULDRON_SEGMENTS)


def fire_stones(bm):
    rng = random.Random(SEED + 70)
    for index in range(CAULDRON_STONES):
        angle = 2 * math.pi * index / CAULDRON_STONES + rng.uniform(-0.1, 0.1)
        center = CAULDRON_CENTER + Vector((CAULDRON_STONE_RING * math.cos(angle), CAULDRON_STONE_RING * math.sin(angle), 0.05))
        add_sphere(bm, center, rng.uniform(0.07, 0.1), 6, 4, rng.uniform(0.55, 0.75))


def cauldron_embers(bm):
    add_sphere(bm, CAULDRON_CENTER + Vector((0, 0, 0.0)), CAULDRON_EMBER_RADIUS, 10, 5, 0.3)


def cauldron_coals(bm):
    rng = random.Random(SEED + 80)
    for _ in range(CAULDRON_COAL_LUMPS):
        angle = rng.uniform(0.0, 2 * math.pi)
        reach = math.sqrt(rng.random()) * 0.21
        height = CAULDRON_EMBER_RADIUS * 0.3 * math.sqrt(max(0.0, 1.0 - (reach / CAULDRON_EMBER_RADIUS) ** 2))
        center = CAULDRON_CENTER + Vector((reach * math.cos(angle), reach * math.sin(angle), height + 0.005))
        size = Vector((rng.uniform(0.03, 0.06), rng.uniform(0.025, 0.045), rng.uniform(0.02, 0.035)))
        rotation = Matrix.Rotation(rng.uniform(0, math.pi), 4, "Z") @ Matrix.Rotation(rng.uniform(-0.4, 0.4), 4, "X")
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation(center) @ rotation @ Matrix.Diagonal(size.to_4d()))


def ladle_axis():
    direction = (LADLE_REST - LADLE_FOOT).normalized()
    turn = Matrix.Rotation(math.radians(LADLE_YAW_DEG), 3, "Z")
    foot = CAULDRON_CENTER + turn @ LADLE_FOOT
    return foot, turn @ direction


def ladle(bm):
    foot, direction = ladle_axis()
    add_bar(bm, foot, foot + direction * LADLE_LENGTH, 0.028)
    add_sphere(bm, foot - direction * 0.03 + Vector((0, 0, -0.02)), 0.07, 8, 5, 0.55)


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
    piece("apothecary_upper_frame", upper_frame, [wood])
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
    copper = color_material("apothecary_copper", COPPER_COLOR)
    piece("apothecary_funnel", funnel, [copper])
    piece("apothecary_book_pages", book_pages, [color_material("apothecary_parchment", PARCHMENT_COLOR)])
    piece("apothecary_book_cover", book_cover, [color_material("apothecary_book_cover", BOOK_COVER_COLOR)])
    ink = color_material("apothecary_ink", INK_COLOR)
    piece("apothecary_ink", ink_stains, [ink])
    piece("apothecary_candle", candle, [color_material("apothecary_wax", WAX_COLOR)])
    piece("apothecary_candle_wick", candle_wick, [ink])
    piece("apothecary_candle_flame", candle_flame, [color_material("apothecary_candle_flame", FLAME_COLOR, FLAME_COLOR, 4.0)])
    piece("apothecary_retort", retort, [color_material("apothecary_retort_glass", GLASS_COLORS["glass_blue"])])
    piece("apothecary_crucible", crucible, [color_material("apothecary_clay", CLAY_COLOR)])
    piece("apothecary_pestle", pestle, [stone])
    piece("apothecary_powder", powder, [color_material("apothecary_powder", POWDER_COLOR)])
    piece("apothecary_leaf_scraps", leaf_scraps, [color_material("apothecary_leaf_scraps", LEAF_COLOR)])
    piece("apothecary_mortar", mortar, [stone])
    piece("apothecary_alembic", alembic_copper, [copper])
    piece("apothecary_steam_vent", steam_vent, [color_material("apothecary_steam_vent", COPPER_COLOR)])
    iron = color_material("apothecary_iron", IRON_COLOR)
    piece("apothecary_alembic_stand", alembic_stand, [iron])
    piece("apothecary_tongs", tongs, [iron])
    piece("apothecary_tincture", tincture, [color_material("apothecary_tincture", TINCTURE_COLOR, TINCTURE_COLOR, TINCTURE_GLOW)])
    piece("apothecary_tincture_glass", tincture_glass, [color_material("apothecary_tincture_glass", GLASS_COLORS["glass_green"])])
    piece("apothecary_flame", flame, [color_material("apothecary_flame", FLAME_COLOR, FLAME_COLOR, 4.0)])
    piece("apothecary_cauldron", cauldron, [iron])
    piece("apothecary_brew", brew, [color_material("apothecary_brew", BREW_COLOR, BREW_COLOR, 1.5)])
    piece("apothecary_fire_stones", fire_stones, [stone])
    piece("apothecary_cauldron_embers", cauldron_embers, [color_material("apothecary_cauldron_embers", EMBER_COLOR, EMBER_COLOR, 3.0)])
    piece("apothecary_cauldron_coals", cauldron_coals, [color_material("apothecary_charcoal", CHARCOAL_COLOR)])
    piece("apothecary_ladle", ladle, [wood])
    return collection


APOTHECARY_CLOSE_UPS = {
    "table": ((-0.1, -1.2, 2.1), (-0.1, 1.2, 0.8)),
    "tincture": ((1.3, 0.3, 1.3), (0.95, 1.2, 1.0)),
    "shelf": ((-1.0, 0.0, 1.4), (-1.75, 1.3, 1.0)),
    "herbs": ((0.0, -3.0, 1.9), (0.0, HERB_LINE_Y, 1.8)),
    "inside": ((0.0, -3.6, 1.8), (0.0, 0.6, 1.0)),
    "crate": ((0.8, 0.0, 1.3), (1.75, BIG_CRATE_CENTER_Y, 0.5)),
    "cauldron": ((-0.2, -1.6, 1.4), (-1.15, -0.6, 0.45)),
}

run(build_apothecary, "apothecary", (0.0, 0.0, 1.5), 6.0, APOTHECARY_CLOSE_UPS)
