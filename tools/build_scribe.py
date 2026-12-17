import importlib
import math
import random
import sys
from pathlib import Path

import bmesh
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

POST_X = 2.22
POST_SIZE = 0.12
FRONT_POST_Y = -0.98
BACK_POST_Y = 1.28
FRONT_TOP = 2.42
BACK_TOP = 2.94
FRONT_BEAM_Z = 2.30
BACK_BEAM_Z = 2.82
CANOPY_SAG = 0.05
VALANCE_DROP = 0.08

BACKDROP_Y = BACK_POST_Y - 0.06
ROUTE_WALL_Y = BACKDROP_Y - 0.035
BACKDROP_TOP = 2.30

DESK_HALF_WIDTH = 0.95
WRITER_Y = 0.30
FAR_Y = -0.38
WRITER_Z = 0.86
FAR_Z = 1.08
DESK_SLOPE = -math.atan2(FAR_Z - WRITER_Z, WRITER_Y - FAR_Y)

COUNTER_HALF_WIDTH = 1.02
COUNTER_FRONT_Y = -0.66
COUNTER_Z = 1.10

STOOL_CENTER = Vector((0.0, WRITER_Y + 0.30, 0.0))
STOOL_HALF_W = 0.22
STOOL_HALF_D = 0.16
STOOL_Z = 0.48
BOOK_POS = Vector((0.0, STOOL_CENTER.y - 0.64, 0.0))

SHELF_LOW = Vector((-2.08, 0.72, 0.0))
SHELF_HIGH = Vector((-1.30, 1.14, 1.86))
SHELF_COLUMNS = 3
SHELF_ROWS = 5

TABLE_LOW = Vector((1.18, -0.40, 0.0))
TABLE_HIGH = Vector((2.05, 0.50, 0.84))

CHEST_LOW = Vector((1.22, 0.70, 0.0))
CHEST_HIGH = Vector((1.92, 1.14, 0.52))

CRATE_LOW = Vector((-2.05, -0.62, 0.0))
CRATE_HIGH = Vector((-1.58, -0.16, 0.36))

LANTERN_POS = Vector((-POST_X, FRONT_POST_Y - 0.40, 1.42))
LANTERN_ARM_Z = 2.12
INKWELL_ON_DESK = (0.60, 0.06)
COUNTER_BOOKS = Vector((0.62, -0.51, COUNTER_Z))
CANDELABRUM_POS = Vector((-0.74, -0.50, COUNTER_Z))
CANDELABRUM_CUPS = ((-0.10, 0.17), (0.0, 0.24), (0.10, 0.19))
TABLE_CANDLE_POS = Vector((1.28, 0.40, TABLE_HIGH.z))
TABLE_MAP_CENTER = Vector((1.43, 0.02, TABLE_HIGH.z + 0.003))
TABLE_MAP_SIZE = (0.40, 0.54)
TABLE_MAP_YAW = 0.06
TABLE_MAP_ROD_RADIUS = 0.018
MAGNIFIER_POS = Vector((1.80, -0.04, TABLE_HIGH.z))
BALANCE_POS = Vector((1.88, 0.30, TABLE_HIGH.z))
TABLE_SCROLLS = ((1.86, -0.31, 0.05), (1.83, -0.22, -0.08))
SHELF_LANTERN_POS = Vector((-1.50, 0.86, SHELF_HIGH.z + 0.04))
SHELF_LANTERN_SCALE = 0.7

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
CANDLE_FLAME_COLOR = (1.0, 0.72, 0.32, 1.0)
CANDLE_WAX_COLOR = (0.62, 0.55, 0.40, 1.0)
LEATHER_COLOR = (0.16, 0.10, 0.06, 1.0)
BOOK_COLORS = (
    (0.16, 0.10, 0.06, 1.0),
    (0.20, 0.06, 0.04, 1.0),
    (0.09, 0.08, 0.06, 1.0),
    (0.12, 0.09, 0.04, 1.0),
)
CHAR_COLOR = (0.02, 0.015, 0.012, 1.0)
INKWELL_COLOR = (0.07, 0.08, 0.09, 1.0)
INK_COLOR = (0.01, 0.012, 0.02, 1.0)
QUILL_COLOR = (0.76, 0.72, 0.64, 1.0)
WAX_COLOR = (0.38, 0.06, 0.05, 1.0)
GLASS_COLOR = (0.30, 0.34, 0.30, 1.0)


def spaced(start, end, count):
    return [start + (end - start) * index / (count - 1) for index in range(count)]


def torn(rng, base, depth):
    return base + rng.uniform(0.0, depth) if rng.random() > 0.22 else base + depth * 2.2


def desk_z(y):
    blend = (y - WRITER_Y) / (FAR_Y - WRITER_Y)
    return WRITER_Z + (FAR_Z - WRITER_Z) * blend


def slope_matrix(yaw=0.0):
    return Euler((DESK_SLOPE, 0.0, yaw), "XYZ").to_matrix().to_4x4()


def canopy_z(y):
    blend = (y - FRONT_POST_Y) / (BACK_POST_Y - FRONT_POST_Y)
    straight = FRONT_BEAM_Z + (BACK_BEAM_Z - FRONT_BEAM_Z) * blend
    return straight - CANOPY_SAG * math.sin(math.pi * max(0.0, min(1.0, blend)))


def add_scroll(bm, center, radius, length, yaw, pitch=0.0):
    rotation = Euler((math.pi / 2 + pitch, 0.0, yaw), "XYZ").to_matrix().to_4x4()
    start = Vector(center) - rotation @ Vector((0, 0, length / 2))
    add_cylinder(bm, start, radius, radius, length, 8, rotation)


def add_disc_facing_front(bm, center, radius, thickness, segments=7):
    rotation = Euler((math.pi / 2, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
    add_cylinder(bm, Vector(center) + Vector((0.0, thickness / 2, 0.0)), radius, radius, thickness, segments, rotation)


def rect_uvs(u0, v0, u1, v1, center_x, center_z, width, height, angle):
    cos, sin = math.cos(-angle), math.sin(-angle)

    def apply(bm):
        layer = bm.loops.layers.uv.verify()
        for face in bm.faces:
            for loop in face.loops:
                dx = loop.vert.co.x - center_x
                dz = loop.vert.co.z - center_z
                local_x = dx * cos - dz * sin
                local_z = dx * sin + dz * cos
                u = 0.5 + local_x / width
                v = 0.5 + local_z / height
                loop[layer].uv = (u0 + (u1 - u0) * u, v0 + (v1 - v0) * v)

    return apply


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


ROUTE_SHEETS = (
    ("world", 0.0, 1.62, 1.56, 1.07, 0.0, "scribe_world_map"),
    ("floor_plan", 1.36, 1.46, 0.66, 0.48, -0.06, "scribe_floor_plan"),
)
ROUTE_SEALS = ((0.70, 2.12), (1.60, 1.24))


def sheet_corners(center_x, center_z, width, height, angle):
    cos, sin = math.cos(angle), math.sin(angle)
    corners = []
    for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
        lx, lz = sx * width / 2, sz * height / 2
        corners.append((center_x + lx * cos - lz * sin, center_z + lx * sin + lz * cos))
    return corners


SHEET_COLUMNS = 14
SHEET_ROWS = 10
TORN_CORNERS = ((0, 0), (1, 1))


def torn_sheet_points(index):
    _, center_x, center_z, width, height, angle, _ = ROUTE_SHEETS[index]
    rng = random.Random(SEED + 50 + index)
    cos, sin = math.cos(angle), math.sin(angle)
    torn_u, torn_v = TORN_CORNERS[index]
    wall_y = ROUTE_WALL_Y - 0.004 * index
    rows = []
    for row in range(SHEET_ROWS + 1):
        v = row / SHEET_ROWS
        points = []
        for column in range(SHEET_COLUMNS + 1):
            u = column / SHEET_COLUMNS
            lx, lz = (u - 0.5) * width, (v - 0.5) * height
            on_edge = row in (0, SHEET_ROWS) or column in (0, SHEET_COLUMNS)
            if on_edge:
                bite = rng.uniform(0.0, 0.07) if rng.random() > 0.22 else rng.uniform(0.11, 0.2)
                lx -= math.copysign(bite * width * 0.35, lx) if column in (0, SHEET_COLUMNS) else 0.0
                lz -= math.copysign(bite * height * 0.45, lz) if row in (0, SHEET_ROWS) else 0.0
            corner = max(0.0, 0.32 - math.hypot(u - torn_u, v - torn_v)) / 0.32
            lx -= math.copysign(corner * 0.26 * width, lx) * 0.5
            lz -= math.copysign(corner * 0.26 * height, lz) * 0.5
            bulge = 0.010 * math.sin(math.pi * u) * math.sin(math.pi * v)
            curl = 0.05 * corner * corner
            y = wall_y - 0.004 - bulge - curl + rng.uniform(-0.002, 0.002)
            points.append((center_x + lx * cos - lz * sin, y, center_z + lx * sin + lz * cos))
        rows.append(points)
    return rows


def route_sheet(index):
    def build(bm):
        add_sheet(bm, torn_sheet_points(index))

    return build


def route_pins(bm):
    for index in range(len(ROUTE_SHEETS)):
        rows = torn_sheet_points(index)
        torn_u, torn_v = TORN_CORNERS[index]
        for column, row in ((1, 1), (SHEET_COLUMNS - 1, 1), (1, SHEET_ROWS - 1), (SHEET_COLUMNS - 1, SHEET_ROWS - 1)):
            if (column > SHEET_COLUMNS / 2) == bool(torn_u) and (row > SHEET_ROWS / 2) == bool(torn_v):
                continue
            x, y, z = rows[row][column]
            add_box(bm, (x - 0.014, y - 0.012, z - 0.014), (x + 0.014, y, z + 0.014))


def route_seals(bm):
    y = ROUTE_WALL_Y - 0.026
    for x, z in ROUTE_SEALS:
        add_disc_facing_front(bm, (x, y, z), 0.026, 0.01)


def rafter_z(y):
    blend = (y - FRONT_POST_Y) / (BACK_POST_Y - FRONT_POST_Y)
    return FRONT_BEAM_Z + (BACK_BEAM_Z - FRONT_BEAM_Z) * blend


def frame(bm):
    half = POST_SIZE / 2
    for x in (-POST_X, POST_X):
        for y, top in ((FRONT_POST_Y, FRONT_TOP), (BACK_POST_Y, BACK_TOP)):
            add_box(bm, (x - half, y - half, 0.0), (x + half, y + half, top))
            add_box(bm, (x - half * 1.35, y - half * 1.35, top - 0.04), (x + half * 1.35, y + half * 1.35, top + 0.02))
        add_bar(bm, (x, FRONT_POST_Y - 0.10, rafter_z(FRONT_POST_Y - 0.10)), (x, BACK_POST_Y + 0.10, rafter_z(BACK_POST_Y + 0.10)), 0.08)
        front_brace = FRONT_POST_Y + 0.40
        back_brace = BACK_POST_Y - 0.42
        add_bar(bm, (x, FRONT_POST_Y, FRONT_BEAM_Z - 0.40), (x, front_brace, rafter_z(front_brace) - 0.02), 0.06)
        add_bar(bm, (x, BACK_POST_Y, BACK_BEAM_Z - 0.46), (x, back_brace, rafter_z(back_brace) - 0.02), 0.06)
    add_bar(bm, (-POST_X - 0.26, BACK_POST_Y, BACK_BEAM_Z), (POST_X + 0.26, BACK_POST_Y, BACK_BEAM_Z), 0.09)
    for x in (-POST_X, POST_X):
        inward = -1 if x > 0 else 1
        add_bar(bm, (x, BACK_POST_Y, BACK_BEAM_Z - 0.42), (x + inward * 0.42, BACK_POST_Y, BACK_BEAM_Z - 0.03), 0.06)
    add_bar(bm, (-POST_X, BACK_POST_Y - 0.07, 0.30), (POST_X, BACK_POST_Y - 0.07, 0.30), 0.06)
    add_bar(bm, (-POST_X, BACK_POST_Y - 0.07, BACKDROP_TOP), (POST_X, BACK_POST_Y - 0.07, BACKDROP_TOP), 0.06)
    post = Vector((math.copysign(POST_X, LANTERN_POS.x), FRONT_POST_Y, LANTERN_ARM_Z))
    outward = Vector((LANTERN_POS.x - post.x, LANTERN_POS.y - post.y, 0.0)).normalized()
    arm_end = Vector((LANTERN_POS.x, LANTERN_POS.y, LANTERN_ARM_Z)) + outward * 0.04
    add_bar(bm, post, arm_end, 0.05)
    add_bar(bm, post - Vector((0.0, 0.0, 0.30)), post + outward * 0.26 - Vector((0.0, 0.0, 0.01)), 0.04)


def front_beam(bm):
    add_bar(bm, (-POST_X - 0.26, FRONT_POST_Y, FRONT_BEAM_Z), (POST_X + 0.26, FRONT_POST_Y, FRONT_BEAM_Z), 0.09)
    for x in (-POST_X, POST_X):
        inward = -1 if x > 0 else 1
        add_bar(bm, (x, FRONT_POST_Y, FRONT_BEAM_Z - 0.42), (x + inward * 0.42, FRONT_POST_Y, FRONT_BEAM_Z - 0.03), 0.06)


def ropes(bm):
    for x in (-POST_X, POST_X):
        for y, levels in ((FRONT_POST_Y, (0.40, 1.42, FRONT_BEAM_Z)), (BACK_POST_Y, (0.40, 1.52, BACK_BEAM_Z))):
            for z in levels:
                add_cylinder(bm, (x, y, z - 0.05), 0.085, 0.085, 0.10, 6)


def canopy(bm):
    rng = random.Random(SEED)
    xs = spaced(-POST_X - 0.14, POST_X + 0.14, 25)
    ys = spaced(FRONT_POST_Y - 0.16, BACK_POST_Y + 0.08, 11)
    rows = [[(x, y, canopy_z(y) + 0.05 + rng.uniform(0.0, 0.02)) for x in xs] for y in ys]
    add_sheet(bm, rows)
    for edge, outward in ((0, -1), (len(ys) - 1, 1)):
        y = ys[edge]
        hem = []
        for x in xs:
            span = (x + POST_X) / (2 * POST_X)
            swag = VALANCE_DROP * abs(math.sin(2 * math.pi * max(0.0, min(1.0, span))))
            hem.append((x + rng.uniform(-0.025, 0.025), y + outward * 0.025, canopy_z(y) + 0.05 - torn(rng, swag + 0.04, 0.07)))
        top = rows[edge]
        add_sheet(bm, [hem, top] if outward < 0 else [top, hem])


def backdrop(bm):
    rng = random.Random(SEED + 2)
    xs = spaced(-POST_X + 0.08, POST_X - 0.08, 21)
    columns = []
    for x in xs:
        fold = 0.025 * math.sin(x * 4.5)
        bottom = torn(rng, 0.30, 0.06)
        top = BACKDROP_TOP - 0.03 - 0.025 * abs(math.sin(x * 1.4))
        columns.append([(x, BACKDROP_Y + fold, bottom + (top - bottom) * t) for t in spaced(0.0, 1.0, 7)])
    add_sheet(bm, [list(row) for row in zip(*columns)])


def stool(bm):
    cx, cy, _ = STOOL_CENTER
    add_box(bm, (cx - STOOL_HALF_W, cy - STOOL_HALF_D, STOOL_Z - 0.045), (cx + STOOL_HALF_W, cy + STOOL_HALF_D, STOOL_Z))
    for sx in (-1, 1):
        for sy in (-1, 1):
            lx = cx + sx * (STOOL_HALF_W - 0.05)
            ly = cy + sy * (STOOL_HALF_D - 0.04)
            add_box(bm, (lx - 0.03, ly - 0.03, 0.0), (lx + 0.03, ly + 0.03, STOOL_Z - 0.045))
    add_box(bm, (cx - STOOL_HALF_W + 0.05, cy - 0.025, 0.12), (cx + STOOL_HALF_W - 0.05, cy + 0.025, 0.17))


def desk_frame(bm):
    leg = 0.08
    for x in (-DESK_HALF_WIDTH + 0.06, DESK_HALF_WIDTH - 0.06):
        add_box(bm, (x - leg / 2, WRITER_Y - 0.05 - leg, 0.0), (x + leg / 2, WRITER_Y - 0.05, WRITER_Z - 0.04))
        add_box(bm, (x - 0.03, FAR_Y + 0.06, 0.20), (x + 0.03, WRITER_Y - 0.08, 0.26))
        add_bar(bm, (x, WRITER_Y - 0.09, 0.45), (x, FAR_Y + 0.06, 0.80), 0.055)
    add_box(bm, (-DESK_HALF_WIDTH + 0.06, WRITER_Y - 0.12, WRITER_Z - 0.14), (DESK_HALF_WIDTH - 0.06, WRITER_Y - 0.06, WRITER_Z - 0.04))
    add_box(bm, (-DESK_HALF_WIDTH + 0.08, (WRITER_Y + FAR_Y) / 2 - 0.03, 0.20), (DESK_HALF_WIDTH - 0.08, (WRITER_Y + FAR_Y) / 2 + 0.03, 0.26))


def desk_top(bm):
    depth = (WRITER_Y - FAR_Y) / math.cos(DESK_SLOPE) + 0.06
    center_y = (WRITER_Y + FAR_Y) / 2
    center_z = (WRITER_Z + FAR_Z) / 2
    add_rotated_box(bm, (0.0, center_y, center_z - 0.025), (2 * DESK_HALF_WIDTH + 0.06, depth, 0.05), slope_matrix())
    add_rotated_box(bm, (0.0, WRITER_Y - 0.01, WRITER_Z + 0.015), (2 * DESK_HALF_WIDTH + 0.06, 0.04, 0.04), slope_matrix())


def counter(bm):
    front, back = COUNTER_FRONT_Y, FAR_Y - 0.02
    add_box(bm, (-COUNTER_HALF_WIDTH, front, 0.0), (COUNTER_HALF_WIDTH, front + 0.04, COUNTER_Z - 0.05))
    for x in (-COUNTER_HALF_WIDTH, COUNTER_HALF_WIDTH - 0.04):
        add_box(bm, (x, front, 0.0), (x + 0.04, back, COUNTER_Z - 0.05))
    add_box(bm, (-COUNTER_HALF_WIDTH - 0.03, front - 0.05, COUNTER_Z - 0.05), (COUNTER_HALF_WIDTH + 0.03, back + 0.02, COUNTER_Z))


def counter_trim(bm):
    front = COUNTER_FRONT_Y - 0.012
    for x in (-COUNTER_HALF_WIDTH + 0.03, 0.0, COUNTER_HALF_WIDTH - 0.03):
        add_box(bm, (x - 0.045, front, 0.0), (x + 0.045, front + 0.02, COUNTER_Z - 0.05))
    add_box(bm, (-COUNTER_HALF_WIDTH, front, 0.06), (COUNTER_HALF_WIDTH, front + 0.02, 0.15))


def shelf(bm):
    low, high = SHELF_LOW, SHELF_HIGH
    wall = 0.035
    add_box(bm, (low.x, high.y - 0.02, low.z), (high.x, high.y, high.z))
    add_box(bm, (low.x, low.y, low.z), (low.x + wall, high.y, high.z + 0.04))
    add_box(bm, (high.x - wall, low.y, low.z), (high.x, high.y, high.z + 0.04))
    add_box(bm, (low.x - 0.03, low.y - 0.02, high.z), (high.x + 0.03, high.y + 0.01, high.z + 0.04))
    for z in spaced(0.08, high.z - 0.02, SHELF_ROWS + 1)[:-1]:
        add_box(bm, (low.x, low.y, z), (high.x, high.y, z + 0.03))
    for x in spaced(low.x, high.x, SHELF_COLUMNS + 1)[1:-1]:
        add_box(bm, (x - 0.015, low.y, 0.08), (x + 0.015, high.y, high.z))


def shelf_cells():
    xs = spaced(SHELF_LOW.x, SHELF_HIGH.x, SHELF_COLUMNS + 1)
    zs = spaced(0.08, SHELF_HIGH.z - 0.02, SHELF_ROWS + 1)
    for column in range(SHELF_COLUMNS):
        for row in range(SHELF_ROWS):
            yield column, row, xs[column] + 0.03, xs[column + 1] - 0.03, zs[row] + 0.03, zs[row + 1]


SHELF_CONTENTS = {
    (0, 0): ("scrolls", 5),
    (0, 1): ("upright_books", 0),
    (0, 2): ("scrolls", 2),
    (0, 3): ("scrolls", 6),
    (0, 4): ("scrolls", 1),
    (1, 0): ("lying_books", 3),
    (1, 1): ("scrolls", 4),
    (1, 2): ("scrolls", 6),
    (1, 3): ("scrolls", 0),
    (1, 4): ("scrolls", 3),
    (2, 0): ("scrolls", 2),
    (2, 1): ("scrolls", 6),
    (2, 2): ("upright_books", 0),
    (2, 3): ("scrolls", 3),
    (2, 4): ("lying_books", 2),
}
SCROLL_PILE = ((0, 0), (1, 0), (2, 0), (0.5, 1), (1.5, 1), (1, 2))


def shelf_scrolls(bm):
    rng = random.Random(SEED + 5)
    depth = SHELF_HIGH.y - SHELF_LOW.y
    radius = 0.028
    for column, row, x0, x1, z0, z1 in shelf_cells():
        kind, count = SHELF_CONTENTS[(column, row)]
        if kind != "scrolls":
            continue
        step = (x1 - x0 - 2 * radius) / 2
        for slot, level in SCROLL_PILE[:count]:
            x = x0 + radius + step * slot + rng.uniform(-0.008, 0.008)
            z = z0 + radius + 1.7 * radius * level
            y = (SHELF_LOW.y + SHELF_HIGH.y) / 2 - rng.uniform(0.0, 0.08)
            add_scroll(bm, (x, y, z), radius, depth - rng.uniform(0.02, 0.10), rng.uniform(-0.12, 0.12))


def shelf_books():
    rng = random.Random(SEED + 6)
    for column, row, x0, x1, z0, z1 in shelf_cells():
        kind, count = SHELF_CONTENTS[(column, row)]
        if kind == "upright_books":
            x = x0 + 0.01
            while x < x1 - 0.06:
                width = rng.uniform(0.035, 0.06)
                height = min(z1 - z0 - 0.02, rng.uniform(0.20, 0.30))
                lean = rng.uniform(-0.08, 0.08)
                rotation = Euler((0.0, lean, 0.0), "XYZ").to_matrix().to_4x4()
                yield Vector((x + width / 2, SHELF_LOW.y + 0.20, z0 + height / 2)), (width, 0.24, height), rotation
                x += width + 0.006
            last_height = rng.uniform(0.18, 0.24)
            rotation = Euler((0.0, 0.42, 0.0), "XYZ").to_matrix().to_4x4()
            yield Vector((x1 - 0.06, SHELF_LOW.y + 0.20, z0 + last_height / 2 - 0.01)), (0.045, 0.24, last_height), rotation
        elif kind == "lying_books":
            z = z0
            for _ in range(count):
                width, depth, height = rng.uniform(0.16, 0.19), rng.uniform(0.22, 0.27), rng.uniform(0.035, 0.06)
                rotation = Euler((0.0, 0.0, rng.uniform(-0.15, 0.15)), "XYZ").to_matrix().to_4x4()
                yield Vector(((x0 + x1) / 2, SHELF_LOW.y + 0.19, z + height / 2)), (width, depth, height), rotation
                z += height


def counter_books():
    rng = random.Random(SEED + 7)
    z = COUNTER_BOOKS.z
    for size in ((0.28, 0.20, 0.06), (0.25, 0.18, 0.05), (0.22, 0.16, 0.045)):
        rotation = Euler((0.0, 0.0, rng.uniform(-0.35, 0.35)), "XYZ").to_matrix().to_4x4()
        center = COUNTER_BOOKS + Vector((rng.uniform(-0.02, 0.02), rng.uniform(-0.02, 0.02), size[2] / 2))
        center.z = z + size[2] / 2
        yield center, size, rotation
        z += size[2]


BOOK_STACKS = (
    (Vector((-1.64, 0.40, 0.0)), 5),
    (Vector((-0.92, 0.98, 0.0)), 3),
    (Vector((-1.12, 0.64, 0.0)), 2),
)


def stacked_books():
    for stack, (base, count) in enumerate(BOOK_STACKS):
        rng = random.Random(SEED + 30 + stack)
        z = base.z
        for book in range(count):
            width, depth, height = rng.uniform(0.20, 0.30), rng.uniform(0.15, 0.22), rng.uniform(0.04, 0.07)
            yaw = rng.uniform(-0.5, 0.5)
            offset = (rng.uniform(-0.03, 0.03), rng.uniform(-0.03, 0.03))
            yield stack, book, Vector((base.x + offset[0], base.y + offset[1], z + height / 2)), (width, depth, height), yaw
            z += height


def every_book():
    for _, _, center, size, yaw in stacked_books():
        yield center, size, Euler((0.0, 0.0, yaw), "XYZ").to_matrix().to_4x4(), True
    for center, size, rotation in shelf_books():
        yield center, size, rotation, size[2] < 0.1
    for center, size, rotation in counter_books():
        yield center, size, rotation, True


def book_covers(index):
    def build(bm):
        for number, (center, size, rotation, _) in enumerate(every_book()):
            if number % len(BOOK_COLORS) == index:
                add_rotated_box(bm, center, size, rotation)

    return build


def book_page_edges(bm):
    for center, (width, depth, height), rotation, lying in every_book():
        if lying:
            add_rotated_box(bm, center + rotation @ Vector((0.012, 0.0, 0.0)), (width - 0.01, depth + 0.006, height - 0.016), rotation)


def book_char(bm):
    for stack, book, center, (width, depth, height), yaw in stacked_books():
        if (stack * 3 + book) % 2:
            continue
        rotation = Euler((0.0, 0.0, yaw), "XYZ").to_matrix().to_4x4()
        corner = center + rotation @ Vector((width / 2 - 0.035, depth / 2 - 0.03, 0.0))
        add_rotated_box(bm, corner, (0.08, 0.07, height + 0.004), rotation)


def loose_pages(bm):
    rng = random.Random(SEED + 8)
    for x, y in ((-0.62, 0.92), (-1.30, 0.16), (0.58, 0.95), (-0.42, 0.40), (1.02, 0.62)):
        rotation = Euler((0.0, 0.0, rng.uniform(-math.pi, math.pi)), "XYZ").to_matrix().to_4x4()
        add_rotated_box(bm, (x, y, 0.004), (0.18, 0.24, 0.004), rotation)
    for x, y, yaw in ((0.42, -0.06, 0.4), (-0.55, 0.06, -0.3)):
        rotation = Euler((0.0, 0.0, yaw), "XYZ").to_matrix().to_4x4() @ slope_matrix()
        add_rotated_box(bm, (x, y, desk_z(y) + 0.004), (0.17, 0.23, 0.004), rotation)
    for x, y in ((-0.10, -0.50), (-0.40, -0.47)):
        rotation = Euler((0.0, 0.0, rng.uniform(-0.4, 0.4)), "XYZ").to_matrix().to_4x4()
        add_rotated_box(bm, (x, y, COUNTER_Z + 0.003), (0.16, 0.21, 0.004), rotation)


def crumpled_paper(bm):
    rng = random.Random(SEED + 9)
    for x, y in ((-0.30, 0.95), (0.34, 1.02), (-0.75, 0.30), (0.88, 0.20)):
        add_sphere(bm, (x, y, 0.035), rng.uniform(0.035, 0.05), 5, 4, 0.8)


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
    for x in (low.x + 0.12, high.x - 0.12):
        add_box(bm, (x - 0.035, low.y - 0.03, low.z + 0.02), (x + 0.035, high.y + 0.03, high.z + 0.012))
    add_box(bm, (low.x - 0.025, low.y - 0.028, high.z - 0.14), (high.x + 0.025, high.y + 0.028, high.z - 0.09))


def chest_chain(bm):
    low, high = CHEST_LOW, CHEST_HIGH
    mid_x = (low.x + high.x) / 2
    y = low.y - 0.045
    z_top = high.z + 0.02
    z_bottom = high.z - 0.30
    for index, z in enumerate(spaced(z_top, z_bottom, 7)):
        rotation = Euler((0.0, 0.0 if index % 2 else math.pi / 2, 0.0), "XYZ").to_matrix().to_4x4()
        add_rotated_box(bm, (mid_x - 0.10, y, z), (0.026, 0.012, 0.05), rotation)
    for index, x in enumerate(spaced(low.x + 0.02, high.x - 0.02, 11)):
        rotation = Euler((0.0, math.pi / 2, 0.0 if index % 2 else math.pi / 2), "XYZ").to_matrix().to_4x4()
        add_rotated_box(bm, (x, (low.y + high.y) / 2, high.z + 0.018), (0.026, 0.012, 0.05), rotation)


def chest_padlock(bm):
    low, high = CHEST_LOW, CHEST_HIGH
    mid_x = (low.x + high.x) / 2
    y = low.y - 0.06
    add_box(bm, (mid_x - 0.14, y - 0.02, high.z - 0.42), (mid_x - 0.06, y + 0.01, high.z - 0.33))
    add_bar(bm, (mid_x - 0.13, y - 0.005, high.z - 0.33), (mid_x - 0.10, y - 0.005, high.z - 0.28), 0.012)
    add_bar(bm, (mid_x - 0.07, y - 0.005, high.z - 0.33), (mid_x - 0.10, y - 0.005, high.z - 0.28), 0.012)


def scrolls(bm):
    crate_scrolls = (
        (Vector((CRATE_LOW.x + 0.12, -0.44, 0.30)), 0.036, 0.34, 0.15, -1.25),
        (Vector((CRATE_LOW.x + 0.22, -0.40, 0.31)), 0.034, 0.36, -0.2, -1.15),
        (Vector((CRATE_LOW.x + 0.32, -0.46, 0.28)), 0.034, 0.32, 0.1, -1.30),
        (Vector((CRATE_LOW.x + 0.18, -0.28, 0.27)), 0.034, 0.30, -0.3, -1.40),
    )
    for center, radius, length, yaw, pitch in crate_scrolls:
        add_scroll(bm, center, radius, length, yaw, pitch)
    chest_mid_x = (CHEST_LOW.x + CHEST_HIGH.x) / 2
    chest_mid_y = (CHEST_LOW.y + CHEST_HIGH.y) / 2
    add_scroll(bm, (chest_mid_x + 0.10, chest_mid_y - 0.08, CHEST_HIGH.z + 0.07), 0.034, 0.40, math.pi / 2 - 0.12)
    for x, yaw in ((-0.66, 0.1), (-0.78, -0.2)):
        y = 0.10
        add_scroll(bm, (x, y, desk_z(y) + 0.04), 0.033, 0.30, yaw, DESK_SLOPE)
    for x, y, yaw in TABLE_SCROLLS:
        add_scroll(bm, (x, y, TABLE_HIGH.z + 0.034), 0.032, 0.30, math.pi / 2 + yaw)


def scroll_ribbons(bm):
    chest_mid_x = (CHEST_LOW.x + CHEST_HIGH.x) / 2
    chest_mid_y = (CHEST_LOW.y + CHEST_HIGH.y) / 2
    first_x, first_y, _ = TABLE_SCROLLS[0]
    for x, y, z in ((chest_mid_x + 0.10, chest_mid_y - 0.08, CHEST_HIGH.z + 0.07), (first_x, first_y, TABLE_HIGH.z + 0.034)):
        add_cylinder(bm, (x - 0.01, y, z - 0.037), 0.038, 0.038, 0.074, 6, Euler((0.0, math.pi / 2, 0.0), "XYZ").to_matrix().to_4x4())


def desk_book_cover(bm):
    center = Vector((BOOK_POS.x, BOOK_POS.y, desk_z(BOOK_POS.y) + 0.01))
    add_rotated_box(bm, center, (0.58, 0.38, 0.02), slope_matrix())


def desk_book_pages(bm):
    rotation = slope_matrix()
    center = Vector((BOOK_POS.x, BOOK_POS.y, desk_z(BOOK_POS.y)))
    for side in (-1, 1):
        tilt = rotation @ Euler((0.0, side * 0.08, 0.0), "XYZ").to_matrix().to_4x4()
        add_rotated_box(bm, center + rotation @ Vector((side * 0.135, 0.0, 0.034)), (0.25, 0.34, 0.036), tilt)


def inkwell_base():
    x, y = INKWELL_ON_DESK
    return Vector((x, y, desk_z(y)))


def inkwell(bm):
    base, rotation = inkwell_base(), slope_matrix()
    add_cylinder(bm, base, 0.055, 0.048, 0.08, 8, rotation)
    add_cylinder(bm, base + rotation @ Vector((0.0, 0.0, 0.08)), 0.03, 0.034, 0.035, 8, rotation)


def ink_spill(bm):
    add_cylinder(bm, (0.30, 0.02, desk_z(0.02) + 0.005), 0.05, 0.05, 0.003, 6, slope_matrix())


def quill(bm):
    slope = slope_matrix()
    base = inkwell_base() + slope @ Vector((0.0, 0.0, 0.09))
    tilt = slope @ Euler((0.10, 0.25, 0.15), "XYZ").to_matrix().to_4x4()
    tip = base + (tilt @ Vector((0.0, 0.0, 0.32)))
    add_bar(bm, base, tip, 0.011)
    vane = [
        Vector((0.005, -0.004, 0.08)),
        Vector((0.042, -0.004, 0.13)),
        Vector((0.046, -0.004, 0.22)),
        Vector((0.024, -0.004, 0.30)),
        Vector((0.004, -0.004, 0.325)),
    ]
    add_prism(bm, [base + (tilt @ point) for point in vane], tilt @ Vector((0.0, 0.008, 0.0)))


def sand_pot(bm):
    add_cylinder(bm, (0.90, -0.46, COUNTER_Z), 0.04, 0.034, 0.10, 8)
    add_cylinder(bm, (0.90, -0.46, COUNTER_Z + 0.10), 0.042, 0.03, 0.025, 8)


def wax_seals(bm):
    add_cylinder(bm, (-0.36, -0.44, COUNTER_Z + 0.004), 0.03, 0.028, 0.018, 6)
    add_cylinder(bm, (-0.22, -0.58, COUNTER_Z), 0.024, 0.022, 0.015, 6)
    add_box(bm, (-0.50, -0.38, COUNTER_Z), (-0.38, -0.34, COUNTER_Z + 0.03))


def candelabrum(bm):
    x, y, z = CANDELABRUM_POS
    add_cylinder(bm, (x, y, z), 0.07, 0.05, 0.025, 8)
    add_cylinder(bm, (x, y, z + 0.025), 0.014, 0.014, 0.16, 6)
    for offset, height in CANDELABRUM_CUPS:
        add_bar(bm, (x, y, z + 0.15), (x + offset, y, z + height - 0.02), 0.012)
        add_cylinder(bm, (x + offset, y, z + height - 0.025), 0.028, 0.034, 0.025, 8)


def candle_bases():
    x, y, z = CANDELABRUM_POS
    for offset, height in CANDELABRUM_CUPS:
        yield Vector((x + offset, y, z + height)), 0.020, 0.13 if offset == 0.0 else 0.09
    yield TABLE_CANDLE_POS, 0.024, 0.06


def candles(bm):
    for base, radius, length in candle_bases():
        add_cylinder(bm, base, radius, radius * 0.9, length, 7)
        add_sphere(bm, base + Vector((radius * 0.8, 0.0, length * 0.55)), 0.011, 5, 3, 1.8)
        add_sphere(bm, base + Vector((-radius * 0.6, radius * 0.5, length * 0.3)), 0.009, 5, 3, 1.8)
    add_cylinder(bm, TABLE_CANDLE_POS, 0.05, 0.05, 0.008, 8)


def candle_flame(index):
    base, radius, length = list(candle_bases())[index]

    def build(bm):
        top = base + Vector((0.0, 0.0, length))
        add_cylinder(bm, top, 0.003, 0.003, 0.015, 4)
        add_cylinder(bm, top + Vector((0.0, 0.0, 0.012)), 0.012, 0.0, 0.035, 5)

    return build


def table(bm):
    low, high = TABLE_LOW, TABLE_HIGH
    add_box(bm, (low.x - 0.02, low.y - 0.02, high.z - 0.045), (high.x + 0.02, high.y + 0.02, high.z))
    for x in (low.x + 0.04, high.x - 0.04):
        for y in (low.y + 0.04, high.y - 0.04):
            add_box(bm, (x - 0.035, y - 0.035, 0.0), (x + 0.035, y + 0.035, high.z - 0.045))
    add_box(bm, (low.x + 0.04, low.y + 0.02, 0.18), (high.x - 0.04, low.y + 0.06, 0.24))
    add_box(bm, (low.x + 0.04, high.y - 0.06, 0.18), (high.x - 0.04, high.y - 0.02, 0.24))


def magnifier_brass(bm):
    x, y, z = MAGNIFIER_POS
    add_cylinder(bm, (x, y, z), 0.06, 0.05, 0.02, 8)
    add_bar(bm, (x, y, z + 0.02), (x, y - 0.02, z + 0.26), 0.014)
    ring = Euler((math.pi / 2 - 0.3, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
    center = Vector((x, y - 0.06, z + 0.30))
    for step in range(10):
        angle = 2 * math.pi * step / 10
        following = 2 * math.pi * (step + 1) / 10
        a = center + ring @ Vector((0.075 * math.cos(angle), 0.075 * math.sin(angle), 0.0))
        b = center + ring @ Vector((0.075 * math.cos(following), 0.075 * math.sin(following), 0.0))
        add_bar(bm, a, b, 0.014)


def magnifier_glass(bm):
    ring = Euler((math.pi / 2 - 0.3, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
    center = MAGNIFIER_POS + Vector((0.0, -0.06, 0.30))
    add_cylinder(bm, center - ring @ Vector((0.0, 0.0, 0.003)), 0.068, 0.068, 0.006, 10, ring)


def balance_scale(bm):
    x, y, z = BALANCE_POS
    add_box(bm, (x - 0.06, y - 0.05, z), (x + 0.06, y + 0.05, z + 0.025))
    add_bar(bm, (x, y, z + 0.025), (x, y, z + 0.34), 0.016)
    add_bar(bm, (x - 0.16, y, z + 0.33), (x + 0.16, y, z + 0.33), 0.012)
    for side in (-1, 1):
        px = x + side * 0.15
        for dx, dy in ((0.045, 0.0), (-0.025, 0.04), (-0.025, -0.04)):
            add_bar(bm, (px, y, z + 0.33), (px + dx, y + dy, z + 0.13 + (0.02 if side > 0 else 0.0)), 0.005)
        add_cylinder(bm, (px, y, z + 0.115 + (0.02 if side > 0 else 0.0)), 0.06, 0.07, 0.02, 8)


def table_map_point(local_x, local_y, lift=0.0):
    cos, sin = math.cos(TABLE_MAP_YAW), math.sin(TABLE_MAP_YAW)
    return (
        TABLE_MAP_CENTER.x + local_x * cos - local_y * sin,
        TABLE_MAP_CENTER.y + local_x * sin + local_y * cos,
        TABLE_MAP_CENTER.z + lift,
    )


def table_map_sheet(bm):
    width, depth = TABLE_MAP_SIZE
    rows = []
    for row in range(9):
        v = row / 8
        lift = 0.012 * (abs(2.0 * v - 1.0) ** 4)
        rows.append([table_map_point((u - 0.5) * width, (v - 0.5) * depth, lift) for u in (column / 6 for column in range(7))])
    add_sheet(bm, rows)


def table_map_uvs(bm):
    width, depth = TABLE_MAP_SIZE
    cos, sin = math.cos(-TABLE_MAP_YAW), math.sin(-TABLE_MAP_YAW)
    layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        for loop in face.loops:
            dx = loop.vert.co.x - TABLE_MAP_CENTER.x
            dy = loop.vert.co.y - TABLE_MAP_CENTER.y
            loop[layer].uv = (0.5 + (dx * cos - dy * sin) / width, 0.5 + (dx * sin + dy * cos) / depth)


def table_map_rods(bm):
    width, depth = TABLE_MAP_SIZE
    for side in (-1, 1):
        center = table_map_point(0.0, side * (depth / 2 + TABLE_MAP_ROD_RADIUS * 0.6), TABLE_MAP_ROD_RADIUS)
        add_scroll(bm, center, TABLE_MAP_ROD_RADIUS, width + 0.02, math.pi / 2 + TABLE_MAP_YAW)


def lantern_cage(bm, position, scale):
    x, y, z = position
    add_box(bm, (x - 0.09 * scale, y - 0.09 * scale, z), (x + 0.09 * scale, y + 0.09 * scale, z + 0.035 * scale))
    for sx in (-1, 1):
        for sy in (-1, 1):
            add_bar(
                bm,
                (x + sx * 0.065 * scale, y + sy * 0.065 * scale, z + 0.03 * scale),
                (x + sx * 0.055 * scale, y + sy * 0.055 * scale, z + 0.21 * scale),
                0.018 * scale,
            )
    add_cylinder(bm, (x, y, z + 0.20 * scale), 0.10 * scale, 0.04 * scale, 0.06 * scale, 6)
    add_cylinder(bm, (x, y, z + 0.26 * scale), 0.04 * scale, 0.02 * scale, 0.035 * scale, 6)
    add_cylinder(bm, (x, y, z + 0.288 * scale), 0.025 * scale, 0.025 * scale, 0.015 * scale, 6)


def lantern_glow(bm, position, scale):
    x, y, z = position
    add_cylinder(bm, (x, y, z + 0.035 * scale), 0.048 * scale, 0.042 * scale, 0.15 * scale, 6)
    add_sphere(bm, (x, y, z + 0.11 * scale), 0.036 * scale, 6, 4, 1.3)


def lantern_iron(bm):
    x, y, z = LANTERN_POS
    lantern_cage(bm, LANTERN_POS, 1.0)
    top = z + 0.30
    for index, link_z in enumerate(spaced(top + 0.02, LANTERN_ARM_Z - 0.03, 7)):
        rotation = Euler((0.0, 0.0, 0.0 if index % 2 else math.pi / 2), "XYZ").to_matrix().to_4x4()
        add_rotated_box(bm, (x, y, link_z), (0.024, 0.008, 0.05), rotation)


def lantern_flame(bm):
    lantern_glow(bm, LANTERN_POS, 1.0)


def shelf_lantern_iron(bm):
    lantern_cage(bm, SHELF_LANTERN_POS, SHELF_LANTERN_SCALE)


def shelf_lantern_flame(bm):
    lantern_glow(bm, SHELF_LANTERN_POS, SHELF_LANTERN_SCALE)


def face_front(obj):
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bm.normal_update()
    backward = [face for face in bm.faces if face.normal.y > 0.0]
    if backward:
        bmesh.ops.reverse_faces(bm, faces=backward)
        bm.to_mesh(obj.data)
        obj.data.update()
    bm.free()


def build_scribe():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        return make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    canvas, wood, planks, parchment, book_page = (
        texture_material(name, TEXTURES)
        for name in (
            "scribe_canvas",
            "scribe_wood",
            "scribe_planks",
            "scribe_parchment",
            "scribe_book_page",
        )
    )
    iron = color_material("scribe_iron", IRON_COLOR)
    brass = color_material("scribe_brass", BRASS_COLOR)
    leather = color_material("scribe_leather", LEATHER_COLOR)
    wax = color_material("scribe_wax", WAX_COLOR)
    candle_flame_material = color_material("scribe_candle_flame", CANDLE_FLAME_COLOR, CANDLE_FLAME_COLOR, 5.0)

    piece("scribe_frame", frame, [wood])
    piece("scribe_front_beam", front_beam, [wood])
    piece("scribe_ropes", ropes, [color_material("scribe_rope", ROPE_COLOR)])
    piece("scribe_canopy", canopy, [canvas])
    face_front(piece("scribe_backdrop", backdrop, [canvas]))
    for index, (name, center_x, center_z, width, height, angle, texture) in enumerate(ROUTE_SHEETS):
        face_front(
            piece(
                f"scribe_map_{name}",
                route_sheet(index),
                [texture_material(texture, TEXTURES)],
                rect_uvs(0.0, 0.0, 1.0, 1.0, center_x, center_z, width, height, angle),
            )
        )
    piece("scribe_map_pins", route_pins, [brass])
    piece("scribe_map_seals", route_seals, [wax])
    piece("scribe_stool", stool, [wood])
    piece("scribe_desk_frame", desk_frame, [wood])
    piece("scribe_desk_tops", desk_top, [planks])
    piece("scribe_counter", counter, [planks])
    piece("scribe_counter_trim", counter_trim, [wood])
    piece("scribe_shelf", shelf, [wood])
    piece("scribe_shelf_scrolls", shelf_scrolls, [parchment])
    for index, color in enumerate(BOOK_COLORS):
        piece(f"scribe_books_{index}", book_covers(index), [color_material(f"scribe_book_{index}", color)])
    piece("scribe_book_page_edges", book_page_edges, [parchment])
    piece("scribe_burnt_char", book_char, [color_material("scribe_char", CHAR_COLOR)])
    piece("scribe_loose_pages", loose_pages, [parchment])
    piece("scribe_crumpled_paper", crumpled_paper, [parchment])
    piece("scribe_crate", crate, [planks])
    piece("scribe_chest_wood", chest_wood, [planks])
    piece("scribe_chest_iron", chest_iron, [iron])
    piece("scribe_chest_chain", chest_chain, [iron])
    piece("scribe_chest_lock", chest_padlock, [brass])
    piece("scribe_scrolls", scrolls, [parchment])
    piece("scribe_scroll_ribbons", scroll_ribbons, [wax])
    piece("scribe_book_cover", desk_book_cover, [leather])
    piece("scribe_book_pages", desk_book_pages, [book_page], book_page_uvs)
    piece("scribe_inkwell", inkwell, [color_material("scribe_inkwell", INKWELL_COLOR)])
    piece("scribe_ink_spill", ink_spill, [color_material("scribe_ink", INK_COLOR)])
    piece("scribe_quill", quill, [color_material("scribe_quill", QUILL_COLOR)])
    piece("scribe_sand_pot", sand_pot, [brass])
    piece("scribe_wax_seal", wax_seals, [wax])
    piece("scribe_candelabrum", candelabrum, [iron])
    piece("scribe_candles", candles, [color_material("scribe_candle_wax", CANDLE_WAX_COLOR)])
    for index in range(len(list(candle_bases()))):
        piece(f"scribe_candle_flame_{index}", candle_flame(index), [candle_flame_material])
    piece("scribe_table", table, [planks])
    piece("scribe_table_map", table_map_sheet, [texture_material("scribe_table_plan", TEXTURES)], table_map_uvs)
    piece("scribe_table_map_rods", table_map_rods, [parchment])
    piece("scribe_magnifier", magnifier_brass, [brass])
    piece("scribe_magnifier_glass", magnifier_glass, [color_material("scribe_glass", GLASS_COLOR)])
    piece("scribe_balance", balance_scale, [brass])
    piece("scribe_lantern_iron", lantern_iron, [iron])
    piece("scribe_shelf_lantern_iron", shelf_lantern_iron, [iron])
    piece("scribe_shelf_lantern_flame", shelf_lantern_flame, [candle_flame_material])
    piece("scribe_lantern_flame", lantern_flame, [color_material("scribe_flame", FLAME_COLOR, FLAME_COLOR, 5.0)])
    return collection


SCRIBE_CLOSE_UPS = {
    "game_view": ((0.0, -6.0, 6.4), (0.0, -0.2, 0.9)),
    "counter": ((0.0, -2.2, 1.85), (0.0, -0.40, 1.05)),
    "route_wall": ((0.0, -0.9, 1.65), (0.0, BACKDROP_Y, 1.66)),
    "shelf": ((-1.2, -0.9, 1.30), (-1.69, 0.90, 0.95)),
    "id_table": ((1.0, -1.25, 1.55), (1.62, 0.05, 0.90)),
    "chest": ((1.0, -0.2, 1.05), (1.57, 0.92, 0.35)),
    "books": ((-1.3, -0.3, 0.95), (-1.30, 0.60, 0.10)),
    "lantern": ((1.0, -2.0, 1.75), (1.72, FRONT_POST_Y, 1.55)),
}

run(build_scribe, "scribe", (0.0, 0.15, 1.35), 5.6, SCRIBE_CLOSE_UPS)
