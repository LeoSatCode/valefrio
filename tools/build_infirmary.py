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
from deserter_animation import rotate_about
from held_weapons import SWORD_MATERIAL, append_weapons, bounds, flat_shade, matte
from hero_heavy_attacks import aim_bone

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
    cylinder_uvs,
    fresh_collection,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "Models/infirmary/textures"
COLLECTION_NAME = "Infirmary"
SEED = 37

HALF_WIDTH = 2.0
HALF_DEPTH = 1.45
POST_SIZE = 0.14
EAVE = 2.18
POST_TOP = 2.34
RIDGE_FRONT = 3.15
RIDGE_BACK = 2.72
ROOF_OVERHANG = 0.16
ROOF_SAG = 0.09
VALANCE_DROP = 0.20
FLOOR_Z = 0.10

BANNER_X = HALF_WIDTH + 0.44
BANNER_Y = -HALF_DEPTH + 0.08
BANNER_TOP = 2.86
BANNER_BAR_Z = 2.62

COUNTER_LOW = Vector((-1.86, -1.36, FLOOR_Z))
COUNTER_HIGH = Vector((-0.96, -0.84, 0.88))

SHELF_LOW = Vector((-1.90, -0.45, FLOOR_Z))
SHELF_HIGH = Vector((-1.42, 0.75, 1.66))
SHELF_BOARDS = (0.56, 1.04, 1.50)

BED_LOW = Vector((0.62, -0.95, FLOOR_Z))
BED_HIGH = Vector((1.52, 1.00, 0.62))
BEDSIDE_LOW = Vector((0.58, 1.04, FLOOR_Z))
BEDSIDE_HIGH = Vector((1.62, 1.40, 0.88))

FRONT_BARREL = Vector((HALF_WIDTH + 0.34, -HALF_DEPTH + 0.12, 0.0))
BACK_BARREL = Vector((HALF_WIDTH + 0.34, HALF_DEPTH - 0.18, 0.0))
BARREL_RADIUS = 0.28
BARREL_HEIGHT = 0.76

CRATES = (
    (Vector((HALF_WIDTH + 0.66, -HALF_DEPTH - 0.14, 0.0)), Vector((HALF_WIDTH + 1.06, -HALF_DEPTH + 0.26, 0.38))),
    (Vector((HALF_WIDTH + 0.12, -0.28, 0.0)), Vector((HALF_WIDTH + 0.62, 0.28, 0.42))),
    (Vector((-HALF_WIDTH - 0.56, -HALF_DEPTH + 0.10, 0.0)), Vector((-HALF_WIDTH - 0.10, -HALF_DEPTH + 0.58, 0.40))),
    (Vector((-HALF_WIDTH - 0.52, 0.35, 0.0)), Vector((-HALF_WIDTH - 0.10, 0.90, 0.44))),
    (Vector((HALF_WIDTH + 0.12, HALF_DEPTH - 0.74, 0.0)), Vector((HALF_WIDTH + 0.58, HALF_DEPTH - 0.28, 0.38))),
)

LANTERN_POS = Vector((-1.70, -1.22, 1.70))
LANTERN_POST = Vector((-HALF_WIDTH + POST_SIZE / 2, -HALF_DEPTH + POST_SIZE / 2, 0.0))
LANTERN_BRACKET_Z = LANTERN_POS.z + 0.34
LANTERNS = (
    (LANTERN_POS, LANTERN_BRACKET_Z),
)

TILE_METERS = {
    "infirmary_canvas": 1.25,
    "infirmary_wood": 0.6,
    "infirmary_planks": 0.7,
    "infirmary_red": 0.45,
    "infirmary_bedding": 0.55,
    "infirmary_bandage": 0.30,
    "infirmary_leather": 0.35,
}
ROPE_COLOR = (0.28, 0.20, 0.12, 1.0)
IRON_COLOR = (0.11, 0.11, 0.12, 1.0)
FLAME_COLOR = (1.0, 0.48, 0.12, 1.0)
WAX_COLOR = (0.7, 0.64, 0.5, 1.0)
WICK_COLOR = (0.03, 0.025, 0.03, 1.0)
PARCHMENT_COLOR = (0.62, 0.54, 0.38, 1.0)
NOTEBOOK_WRITING_COLOR = (0.28, 0.23, 0.16, 1.0)
CANDLE_BASE = Vector((0.65, 1.27, BEDSIDE_HIGH.z))
NOTEBOOK_CENTER = Vector((0.92, 1.22))
NOTEBOOK_YAW_DEG = -10.0
INK_POT_CENTER = Vector((0.70, 1.11))
BEDSIDE_MAT = (Vector((1.14, 1.11, BEDSIDE_HIGH.z)), Vector((1.48, 1.33, BEDSIDE_HIGH.z + 0.006)))
BEDSIDE_MAT_YAW_DEG = 5.0
BEDSIDE_KNIFE_BASE = Vector((1.30, 1.17))
BEDSIDE_KNIFE_YAW_DEG = 18.0
BEDSIDE_PINCER_BASE = Vector((1.38, 1.26))
BEDSIDE_PINCER_YAW_DEG = -14.0
BEDSIDE_PAPER_CENTER = Vector((1.20, 1.255))
BEDSIDE_PAPER_YAW_DEG = 21.0
BEDSIDE_POT_CENTER = Vector((1.54, 1.26, BEDSIDE_HIGH.z))
STEEL_COLOR = (0.22, 0.20, 0.18, 1.0)
LEATHER_COLOR = (0.17, 0.09, 0.05, 1.0)
CHARCOAL_COLOR = (0.035, 0.03, 0.028, 1.0)
CHARCOAL_LUMPS = 44
EMBER_BED_RADIUS = 0.21
EMBER_BED_SQUASH = 0.25
PEWTER_COLOR = (0.26, 0.26, 0.28, 1.0)
CLAY_COLOR = (0.44, 0.26, 0.15, 1.0)
BLOOD_WATER_COLOR = (0.13, 0.015, 0.012, 1.0)
BLOOD_SHEEN_COLOR = (0.27, 0.06, 0.05, 1.0)
BASIN_SEGMENTS = 12
BASIN_OUTER_BOTTOM = 0.13
BASIN_OUTER_TOP = 0.18
BASIN_INNER_TOP = 0.165
BASIN_INNER_BOTTOM = 0.115
BASIN_DEPTH = 0.08
BASIN_FLOOR = 0.015
BASIN_LIQUID = 0.052
BASIN_TOWEL_YAW_DEG = -75.0
BASIN_TOWEL_WIDTH = 0.12
BASIN_TOWEL_THICKNESS = 0.006
EMBER_COLOR = (0.9, 0.3, 0.05, 1.0)
EMBER_GLOW = 3.0

BRAZIER_CENTER = Vector((-1.55, 1.08, FLOOR_Z))
BRAZIER_BOWL_Z = 0.45
BRAZIER_BOWL_HEIGHT = 0.14
CAUTERY_TIPS = (
    (Vector((-0.06, 0.02, 0.0)), Vector((0.40, -0.25, 0.32))),
    (Vector((0.04, -0.05, 0.0)), Vector((0.30, -0.42, 0.36))),
    (Vector((0.02, 0.06, 0.0)), Vector((0.46, -0.05, 0.28))),
)
STOOL_CENTER = Vector((0.30, 0.75, FLOOR_Z))
STOOL_HEIGHT = 0.42
BANDAGE_ROLL_YS = (-0.34, -0.22, -0.10)
BANDAGE_ROLL_RADIUS = 0.045
SALVE_POT_YS = (0.50, 0.64)
JUG_CENTER = Vector((-1.75, -1.22, COUNTER_HIGH.z))
BLADE_CUT_MARGIN = 0.02
BLADE_THICKNESS_SCALE = 2.0
KNIFE_BASE = Vector((-1.47, -1.22))
KNIFE_YAW_DEG = 34.0
SAW_BASE = Vector((-1.33, -1.09))
SAW_YAW_DEG = -17.0
PINCER_BASE = Vector((-1.19, -0.995))
PINCER_YAW_DEG = 8.0
PINCER_SPREAD_DEG = 13.0
ROLL_YAW_DEG = 6.0
GRIP_UV_BOX = (0.475, 0.78, 0.535, 0.92)
BLOOD_COLOR = (0.09, 0.012, 0.01, 1.0)
BLOODY_RAG_CENTER = Vector((-1.04, -0.93))
SURGERY_ROLL = (Vector((-1.62, -1.26, COUNTER_HIGH.z)), Vector((-1.16, -0.96, COUNTER_HIGH.z + 0.006)))
PATIENT_FBX = ROOT / "assets/characters/Character_Base.fbx"


def spaced(start, end, count):
    return [start + (end - start) * index / (count - 1) for index in range(count)]


def torn(rng, base, depth):
    return base + rng.uniform(0.0, depth) if rng.random() > 0.22 else base + depth * 2.1


def ridge_z(y):
    blend = (y + HALF_DEPTH) / (2 * HALF_DEPTH)
    return RIDGE_FRONT + (RIDGE_BACK - RIDGE_FRONT) * blend


def roof_z(x, y):
    reach = min(abs(x) / HALF_WIDTH, 1.0 + ROOF_OVERHANG / HALF_WIDTH)
    straight = ridge_z(y) + (EAVE - ridge_z(y)) * reach
    return straight - ROOF_SAG * math.sin(math.pi * min(reach, 1.0))


def floor_platform(bm):
    add_box(bm, (-HALF_WIDTH - 0.04, -HALF_DEPTH - 0.04, 0.0), (HALF_WIDTH + 0.04, HALF_DEPTH + 0.04, FLOOR_Z))


def frame(bm):
    half = POST_SIZE / 2
    for x in (-HALF_WIDTH, HALF_WIDTH):
        for y in (-HALF_DEPTH, HALF_DEPTH):
            add_box(bm, (x - half, y - half, 0.0), (x + half, y + half, POST_TOP))
            add_box(bm, (x - half * 1.3, y - half * 1.3, POST_TOP - 0.04), (x + half * 1.3, y + half * 1.3, POST_TOP + 0.03))
    add_box(bm, (-0.90, -HALF_DEPTH - 0.04, FLOOR_Z), (-0.80, -HALF_DEPTH + 0.06, EAVE + 0.04))
    add_cylinder(bm, (BANNER_X, BANNER_Y, 0.0), 0.055, 0.048, BANNER_TOP, 8)
    add_bar(bm, (BANNER_X - 0.36, BANNER_Y - 0.06, BANNER_BAR_Z), (BANNER_X + 0.36, BANNER_Y - 0.06, BANNER_BAR_Z), 0.05)


def upper_frame(bm):
    for x in (-HALF_WIDTH, HALF_WIDTH):
        add_bar(bm, (x, -HALF_DEPTH - 0.08, EAVE), (x, HALF_DEPTH + 0.08, EAVE), 0.085)
    add_bar(bm, (0.0, -HALF_DEPTH - 0.12, RIDGE_FRONT - 0.04), (0.0, HALF_DEPTH + 0.12, RIDGE_BACK - 0.04), 0.08)
    add_cylinder(bm, (0.0, -HALF_DEPTH - 0.02, RIDGE_FRONT - 0.05), 0.06, 0.04, 0.22, 6)
    for y in (-HALF_DEPTH, HALF_DEPTH):
        for side in (-1, 1):
            add_bar(bm, (side * HALF_WIDTH, y, EAVE), (0.0, y, ridge_z(y) - 0.04), 0.07)


def ropes(bm):
    for sx in (-1, 1):
        for sy in (-1, 1):
            post = Vector((sx * HALF_WIDTH, sy * HALF_DEPTH, POST_TOP - 0.10))
            stake = Vector((sx * (HALF_WIDTH + 0.62), sy * (HALF_DEPTH + 0.38), 0.0))
            add_bar(bm, post, stake, 0.028)
            add_cylinder(bm, (sx * HALF_WIDTH, sy * HALF_DEPTH, POST_TOP - 0.16), 0.095, 0.095, 0.10, 6)
    add_bar(bm, (BANNER_X, BANNER_Y + 0.02, BANNER_BAR_Z - 0.08), (BANNER_X + 0.56, BANNER_Y + 0.12, 0.0), 0.024)


def stakes(bm):
    for sx in (-1, 1):
        for sy in (-1, 1):
            add_cylinder(bm, (sx * (HALF_WIDTH + 0.62), sy * (HALF_DEPTH + 0.38), 0.0), 0.04, 0.03, 0.22, 6)
    add_cylinder(bm, (BANNER_X + 0.56, BANNER_Y + 0.12, 0.0), 0.035, 0.025, 0.20, 6)


def roof(bm):
    rng = random.Random(SEED)
    xs = spaced(-HALF_WIDTH - ROOF_OVERHANG, HALF_WIDTH + ROOF_OVERHANG, 21)
    ys = spaced(-HALF_DEPTH - 0.08, HALF_DEPTH + 0.08, 11)
    rows = [[(x, y, roof_z(x, y) + 0.04 + rng.uniform(0.0, 0.025)) for x in xs] for y in ys]
    add_sheet(bm, rows)
    for edge, outward in ((0, -1), (len(ys) - 1, 1)):
        y = ys[edge]
        hem = []
        for x in xs:
            swag = VALANCE_DROP * math.sin(math.pi * min(abs(x) / HALF_WIDTH, 1.0))
            hem.append((x + rng.uniform(-0.025, 0.025), y + outward * 0.03, roof_z(x, y) + 0.04 - torn(rng, swag + 0.06, 0.08)))
        top = rows[edge]
        add_sheet(bm, [hem, top] if outward < 0 else [top, hem])


def front_gable(bm):
    rng = random.Random(SEED + 1)
    xs = spaced(-HALF_WIDTH - 0.04, HALF_WIDTH + 0.04, 17)
    y = -HALF_DEPTH - 0.02
    top = [(x, y, roof_z(x, y) + 0.02) for x in xs]
    bottom = [(x, y - 0.015, EAVE - torn(rng, 0.06, 0.07)) for x in xs]
    add_sheet(bm, [bottom, top])


def back_wall(bm):
    rng = random.Random(SEED + 2)
    xs = spaced(-HALF_WIDTH - 0.02, HALF_WIDTH + 0.02, 21)
    y = HALF_DEPTH + 0.03
    columns = []
    for x in xs:
        fold = 0.05 * math.sin(x * 5.2)
        top = roof_z(x, y) + 0.02
        bottom = torn(rng, 0.02, 0.09)
        columns.append([(x, y + fold, bottom + (top - bottom) * t) for t in spaced(0.0, 1.0, 6)])
    add_sheet(bm, [list(row) for row in zip(*columns)])


def side_walls(bm):
    for side in (-1, 1):
        rng = random.Random(SEED + 4 + side)
        x = side * (HALF_WIDTH + 0.03)
        ys = spaced(-HALF_DEPTH + 0.25, HALF_DEPTH + 0.02, 13)
        columns = []
        for y in ys:
            fold = side * 0.04 * math.sin(y * 5.8)
            bottom = torn(rng, 0.02, 0.09)
            columns.append([(x + fold, y, bottom + (EAVE + 0.02 - bottom) * t) for t in spaced(0.0, 1.0, 5)])
        rows = [list(row) for row in zip(*columns)]
        add_sheet(bm, rows if side > 0 else [list(reversed(row)) for row in rows])


def front_curtains(bm):
    rng = random.Random(SEED + 8)
    right_levels = ((EAVE + 0.02, 0.92), (1.65, 0.62), (1.10, 0.42), (0.55, 0.34), (0.0, 0.32))
    rows = []
    for z, width in right_levels:
        row = []
        for t in spaced(0.0, 1.0, 7):
            x = HALF_WIDTH - width * t
            fold = 0.05 * math.sin(t * math.pi * 3.0)
            height = z if z > 0.0 else torn(rng, 0.03, 0.09)
            row.append((x, -HALF_DEPTH - 0.05 - fold, height))
        rows.append(row)
    add_sheet(bm, list(reversed(rows)))

    left_xs = spaced(-1.05, -0.78, 5)
    left_cols = []
    for x in left_xs:
        fold = 0.03 * math.sin(x * 16.0)
        bottom = torn(rng, FLOOR_Z + 0.02, 0.08)
        left_cols.append([(x, -HALF_DEPTH - 0.04 - fold, bottom + (EAVE + 0.02 - bottom) * t) for t in spaced(0.0, 1.0, 5)])
    add_sheet(bm, [list(row) for row in zip(*left_cols)])


def banner_cloth(bm):
    rng = random.Random(SEED + 12)
    xs = spaced(BANNER_X - 0.26, BANNER_X + 0.26, 9)
    columns = []
    for x in xs:
        fold = 0.015 * math.sin((x - BANNER_X) * 14.0)
        bottom = torn(rng, 1.56, 0.09)
        columns.append([(x, BANNER_Y - 0.07 + fold, bottom + (BANNER_BAR_Z - 0.02 - bottom) * t) for t in spaced(0.0, 1.0, 5)])
    add_sheet(bm, [list(row) for row in zip(*columns)])


def add_cross_xz(bm, center, span, bar, depth):
    cx, cy, cz = center
    add_box(bm, (cx - bar / 2, cy - depth / 2, cz - span / 2), (cx + bar / 2, cy + depth / 2, cz + span / 2))
    add_box(bm, (cx - span / 2, cy - depth / 2, cz - bar / 2), (cx + span / 2, cy + depth / 2, cz + bar / 2))


def add_cross_yz(bm, center, span, bar, depth):
    cx, cy, cz = center
    add_box(bm, (cx - depth / 2, cy - bar / 2, cz - span / 2), (cx + depth / 2, cy + bar / 2, cz + span / 2))
    add_box(bm, (cx - depth / 2, cy - span / 2, cz - bar / 2), (cx + depth / 2, cy + span / 2, cz + bar / 2))


def roof_cross(bm):
    span = 0.78
    bar = 0.24
    y0 = -0.10
    for x0, x1, y_low, y_high in (
        (-bar / 2, bar / 2, y0 - span / 2, y0 + span / 2),
        (-span / 2, span / 2, y0 - bar / 2, y0 + bar / 2),
    ):
        xs = spaced(x0, x1, 5)
        ys = spaced(y_low, y_high, 5)
        rows = [[(x, y, roof_z(x, y) + 0.085) for x in xs] for y in ys]
        add_sheet(bm, rows)


def red_crosses(bm):
    add_cross_xz(bm, (0.0, -HALF_DEPTH - 0.04, 2.66), 0.56, 0.18, 0.022)
    add_cross_yz(bm, (HALF_WIDTH + 0.09, 0.14, 1.38), 0.62, 0.20, 0.022)
    add_cross_yz(bm, (-HALF_WIDTH - 0.09, 0.14, 1.38), 0.62, 0.20, 0.022)
    add_cross_xz(bm, (BANNER_X, BANNER_Y - 0.07, 2.12), 0.44, 0.13, 0.042)
    roof_cross(bm)


def counter(bm):
    low, high = COUNTER_LOW, COUNTER_HIGH
    add_box(bm, (low.x - 0.04, low.y - 0.04, high.z - 0.06), (high.x + 0.04, high.y + 0.04, high.z))
    add_box(bm, (low.x + 0.02, low.y + 0.02, low.z), (high.x - 0.02, high.y - 0.02, high.z - 0.06))
    for x in (low.x, high.x - 0.07):
        for y in (low.y, high.y - 0.07):
            add_box(bm, (x, y, low.z), (x + 0.07, y + 0.07, high.z - 0.05))


def bedside_counter(bm):
    low, high = BEDSIDE_LOW, BEDSIDE_HIGH
    add_box(bm, (low.x - 0.03, low.y - 0.03, high.z - 0.05), (high.x + 0.03, high.y + 0.03, high.z))
    add_box(bm, (low.x + 0.02, low.y + 0.02, low.z), (high.x - 0.02, high.y - 0.02, high.z - 0.05))
    for x in (low.x, high.x - 0.06):
        for y in (low.y, high.y - 0.06):
            add_box(bm, (x, y, low.z), (x + 0.06, y + 0.06, high.z - 0.04))


def notebook_cover(bm):
    turn = Matrix.Rotation(math.radians(NOTEBOOK_YAW_DEG), 4, "Z")
    top = BEDSIDE_HIGH.z
    add_rotated_box(bm, (NOTEBOOK_CENTER.x, NOTEBOOK_CENTER.y, top + 0.005), (0.30, 0.20, 0.010), turn)
    add_rotated_box(bm, (NOTEBOOK_CENTER.x, NOTEBOOK_CENTER.y, top + 0.015), (0.020, 0.20, 0.024), turn)


def notebook_pages(bm):
    turn = Matrix.Rotation(math.radians(NOTEBOOK_YAW_DEG), 4, "Z")
    top = BEDSIDE_HIGH.z
    for side in (-1, 1):
        tilt = Matrix.Rotation(side * 0.10, 4, "Y")
        center = Vector((NOTEBOOK_CENTER.x, NOTEBOOK_CENTER.y, 0.0)) + turn.to_3x3() @ Vector((side * 0.070, 0.0, 0.0))
        add_rotated_box(bm, (center.x, center.y, top + 0.021), (0.132, 0.184, 0.020), turn @ tilt)


def notebook_writing(bm):
    turn = Matrix.Rotation(math.radians(NOTEBOOK_YAW_DEG), 4, "Z")
    top = BEDSIDE_HIGH.z
    for side in (-1, 1):
        tilt = Matrix.Rotation(side * 0.10, 4, "Y")
        page_origin = Vector((NOTEBOOK_CENTER.x, NOTEBOOK_CENTER.y, top + 0.021)) + turn.to_3x3() @ Vector((side * 0.070, 0.0, 0.0))
        frame_rot = turn @ tilt
        for row in range(4):
            local = Vector((0.0, 0.052 - row * 0.032, 0.011))
            center = page_origin + frame_rot.to_3x3() @ local
            width = 0.088 if (row < 3 or side < 0) else 0.052
            add_rotated_box(bm, center, (width, 0.0038, 0.0012), frame_rot)


def ink_pot(bm):
    add_cylinder(bm, (INK_POT_CENTER.x, INK_POT_CENTER.y, BEDSIDE_HIGH.z), 0.024, 0.020, 0.042, 7)


def bedside_mat(bm):
    low, high = BEDSIDE_MAT
    center = (low + high) / 2
    turned_about(bm, center, BEDSIDE_MAT_YAW_DEG, lambda b: add_box(b, low, high))


def bedside_paper_point(u, v):
    half_x, half_y = 0.036, 0.031
    edge_jitter = 0.004 * math.sin(u * 2.7 + v * 1.9)
    lx = u * (half_x + edge_jitter) + 0.003 * v * v
    ly = v * (half_y - edge_jitter * 0.7)
    curl = 0.0035 * max(0.0, u * v) + 0.0020 * max(0.0, -u - 0.3) * (v * v)
    ripple = 0.0012 * (1.0 - min(1.0, u * u + v * v))
    yaw = math.radians(BEDSIDE_PAPER_YAW_DEG)
    cos_a, sin_a = math.cos(yaw), math.sin(yaw)
    wx = BEDSIDE_PAPER_CENTER.x + lx * cos_a - ly * sin_a
    wy = BEDSIDE_PAPER_CENTER.y + lx * sin_a + ly * cos_a
    wz = BEDSIDE_MAT[1].z + 0.001 + curl + ripple
    return Vector((wx, wy, wz))


def bedside_paper(bm):
    before = set(bm.verts)
    grid = []
    for iu in range(4):
        u = (iu / 3.0) * 2.0 - 1.0
        row = []
        for iv in range(4):
            v = (iv / 3.0) * 2.0 - 1.0
            row.append(bedside_paper_point(u, v))
        grid.append(row)
    add_sheet(bm, grid)
    faces = [face for face in bm.faces if all(vertex not in before for vertex in face.verts)]
    bmesh.ops.solidify(bm, geom=faces, thickness=0.0018)


def bedside_paper_blood(bm):
    spots = (
        (0.08, -0.05, 0.017, 1.25, 0.4),
        (-0.22, 0.16, 0.009, 1.35, -0.7),
        (0.28, 0.18, 0.006, 1.15, 0.9),
    )
    for u, v, radius, stretch, yaw in spots:
        point = bedside_paper_point(u, v) + Vector((0, 0, 0.0018))
        shape = Matrix.Rotation(yaw, 4, "Z") @ Matrix.Diagonal((stretch, 1.0, 1.0, 1.0))
        add_cylinder(bm, point, radius, radius, 0.0012, 7, shape)


def bedside_paper_blood_core(bm):
    point = bedside_paper_point(0.12, -0.08) + Vector((0, 0, 0.0024))
    shape = Matrix.Rotation(-0.3, 4, "Z") @ Matrix.Diagonal((1.3, 1.0, 1.0, 1.0))
    add_cylinder(bm, point, 0.009, 0.009, 0.0012, 7, shape)


def shelf(bm):
    low, high = SHELF_LOW, SHELF_HIGH
    for x in (low.x, high.x - 0.055):
        for y in (low.y, high.y - 0.055):
            add_box(bm, (x, y, low.z), (x + 0.055, y + 0.055, high.z))
    for z in SHELF_BOARDS:
        add_box(bm, (low.x - 0.02, low.y, z), (high.x + 0.02, high.y, z + 0.04))


def bed_frame(bm):
    low, high = BED_LOW, BED_HIGH
    for x in (low.x, high.x - 0.08):
        for y in (low.y, high.y - 0.08):
            top = high.z + (0.24 if y > 0.4 else 0.06)
            add_box(bm, (x, y, low.z), (x + 0.08, y + 0.08, top))
    add_box(bm, (low.x, low.y, high.z - 0.14), (high.x, high.y, high.z))
    add_box(bm, (low.x + 0.04, high.y - 0.07, high.z), (high.x - 0.04, high.y - 0.01, high.z + 0.22))


def bedding(bm):
    low, high = BED_LOW, BED_HIGH
    add_box(bm, (low.x + 0.06, low.y + 0.05, high.z), (high.x - 0.06, high.y - 0.08, high.z + 0.14))
    add_box(bm, (low.x + 0.14, high.y - 0.34, high.z + 0.12), (high.x - 0.14, high.y - 0.10, high.z + 0.25))


def crates(bm):
    for low, high in CRATES:
        add_box(bm, low, high)
        add_box(bm, low - Vector((0.02, 0.02, 0.0)), Vector((high.x + 0.02, high.y + 0.02, low.z + 0.06)))
        add_box(bm, Vector((low.x - 0.02, low.y - 0.02, high.z - 0.06)), high + Vector((0.02, 0.02, 0.0)))


def barrel(center):
    def build(bm):
        add_cylinder(bm, center, BARREL_RADIUS, BARREL_RADIUS, BARREL_HEIGHT, 12)

    return build


def lantern_iron(bm):
    for pos, hang_z in LANTERNS:
        x, y, z = pos
        post_top = Vector((LANTERN_POST.x, LANTERN_POST.y, hang_z))
        arm_tip = Vector((x, y, hang_z))
        brace_foot = Vector((LANTERN_POST.x, LANTERN_POST.y, hang_z - 0.24))
        brace_join = post_top.lerp(arm_tip, 0.72)
        add_bar(bm, post_top, arm_tip, 0.024)
        add_bar(bm, brace_foot, brace_join, 0.020)
        add_cylinder(bm, (-HALF_WIDTH, -HALF_DEPTH, hang_z - 0.03), POST_SIZE * 0.62, POST_SIZE * 0.62, 0.05, 4, Matrix.Rotation(math.pi / 4, 4, "Z"))
        add_cylinder(bm, (-HALF_WIDTH, -HALF_DEPTH, hang_z - 0.27), POST_SIZE * 0.62, POST_SIZE * 0.62, 0.05, 4, Matrix.Rotation(math.pi / 4, 4, "Z"))
        add_bar(bm, (x, y, z + 0.26), (x, y, hang_z), 0.018)
        add_box(bm, (x - 0.08, y - 0.08, z), (x + 0.08, y + 0.08, z + 0.03))
        for sx in (-1, 1):
            for sy in (-1, 1):
                add_bar(bm, (x + sx * 0.06, y + sy * 0.06, z + 0.025), (x + sx * 0.05, y + sy * 0.05, z + 0.19), 0.016)
        add_cylinder(bm, (x, y, z + 0.18), 0.095, 0.035, 0.06, 6)
        add_cylinder(bm, (x, y, z + 0.24), 0.035, 0.018, 0.03, 6)


def lantern_flame(index):
    def build(bm):
        x, y, z = LANTERNS[index][0]
        add_cylinder(bm, (x, y, z + 0.03), 0.044, 0.038, 0.13, 6)
        add_sphere(bm, (x, y, z + 0.10), 0.034, 6, 4, 1.3)
    return build


def candle(bm):
    add_cylinder(bm, CANDLE_BASE, 0.05, 0.05, 0.012, 8)
    add_cylinder(bm, CANDLE_BASE + Vector((0, 0, 0.012)), 0.025, 0.022, 0.07, 7)
    add_sphere(bm, CANDLE_BASE + Vector((0.02, 0.0, 0.05)), 0.012, 5, 3, 1.8)


def candle_top():
    return CANDLE_BASE + Vector((0, 0, 0.082))


def candle_wick(bm):
    add_cylinder(bm, candle_top(), 0.003, 0.003, 0.015, 4)


def candle_flame(bm):
    add_cylinder(bm, candle_top() + Vector((0, 0, 0.01)), 0.01, 0.0, 0.03, 5)


def shelf_buckets_wood(bm):
    add_cylinder(bm, (-1.66, 0.18, SHELF_BOARDS[1] + 0.04), 0.105, 0.125, 0.24, 10)
    add_cylinder(bm, (-1.66, -0.18, SHELF_BOARDS[0] + 0.04), 0.12, 0.14, 0.27, 10)


def shelf_buckets_iron(bm):
    for y, z, r, h in (
        (0.18, SHELF_BOARDS[1] + 0.04, 0.128, 0.24),
        (-0.18, SHELF_BOARDS[0] + 0.04, 0.143, 0.27),
    ):
        for offset in (0.05, h - 0.06):
            add_cylinder(bm, (-1.66, y, z + offset), r, r, 0.024, 10)


def add_folded_towel(bm, center, width, depth, thickness, yaw_deg):
    cx, cy, cz = center
    rot = Matrix.Translation((cx, cy, cz)) @ Matrix.Rotation(math.radians(yaw_deg), 4, "Z")
    add_box(bm, (-width / 2, -depth / 2, 0.0), (width / 2, depth / 2, thickness), rot)
    add_box(
        bm,
        (width / 2 - 0.015, -depth / 2 + 0.01, thickness * 0.15),
        (width / 2 + 0.018, depth / 2 - 0.01, thickness * 0.85),
        rot,
    )


def shelf_towels(bm):
    rng = random.Random(101)
    z = SHELF_BOARDS[1] + 0.04
    for i in range(4):
        t = 0.038
        add_folded_towel(
            bm,
            (-1.66 + rng.uniform(-0.01, 0.01), -0.22 + rng.uniform(-0.01, 0.01), z + i * t),
            0.30 - i * 0.008,
            0.28 - i * 0.006,
            t * 0.92,
            rng.uniform(-7.0, 7.0),
        )
    z = SHELF_BOARDS[0] + 0.04
    for i in range(5):
        t = 0.040
        add_folded_towel(
            bm,
            (-1.66 + rng.uniform(-0.01, 0.01), 0.34 + rng.uniform(-0.01, 0.01), z + i * t),
            0.32 - i * 0.008,
            0.34 - i * 0.008,
            t * 0.92,
            rng.uniform(-9.0, 9.0),
        )


def corner_cloth_pile(bm):
    base_x, base_y, base_z = -0.74, 1.12, FLOOR_Z
    layers = (
        (0.00, 0.00, 0.02, 0.44, 0.34, 0.06, 12.0),
        (0.14, 0.06, 0.04, 0.36, 0.30, 0.07, -24.0),
        (-0.14, 0.04, 0.05, 0.36, 0.28, 0.07, 28.0),
        (-0.02, -0.08, 0.08, 0.34, 0.26, 0.08, -12.0),
        (0.06, 0.08, 0.13, 0.28, 0.24, 0.08, 35.0),
        (-0.04, 0.06, 0.19, 0.24, 0.20, 0.06, -18.0),
    )
    for idx, (dx, dy, dz, rx, ry, mound, yaw) in enumerate(layers):
        rng = random.Random(200 + idx)
        cos_a, sin_a = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
        grid = []
        for iu in range(5):
            row = []
            u = (iu / 4.0) * 2.0 - 1.0
            for iv in range(5):
                v = (iv / 4.0) * 2.0 - 1.0
                r2 = u * u + v * v
                h = max(0.0, 1.0 - r2 * 0.72) * mound + rng.uniform(-0.012, 0.016)
                lx, ly = u * rx, v * ry
                wx = base_x + dx + lx * cos_a - ly * sin_a
                wy = base_y + dy + lx * sin_a + ly * cos_a
                row.append(Vector((wx, wy, base_z + dz + h)))
            grid.append(row)
        add_sheet(bm, grid)


def corner_blood_cloths(bm):
    base_x, base_y, base_z = -0.74, 1.12, FLOOR_Z
    patches = (
        (-0.10, -0.02, 0.12, 0.18, 0.14, 0.04, 22.0),
        (0.10, 0.06, 0.14, 0.16, 0.14, 0.04, -30.0),
        (-0.02, 0.07, 0.22, 0.16, 0.13, 0.035, 10.0),
    )
    for idx, (dx, dy, dz, rx, ry, mound, yaw) in enumerate(patches):
        rng = random.Random(300 + idx)
        cos_a, sin_a = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
        grid = []
        for iu in range(4):
            row = []
            u = (iu / 3.0) * 2.0 - 1.0
            for iv in range(4):
                v = (iv / 3.0) * 2.0 - 1.0
                r2 = u * u + v * v
                h = max(0.0, 1.0 - r2 * 0.7) * mound + rng.uniform(-0.006, 0.008)
                lx, ly = u * rx, v * ry
                wx = base_x + dx + lx * cos_a - ly * sin_a
                wy = base_y + dy + lx * sin_a + ly * cos_a
                row.append(Vector((wx, wy, base_z + dz + h)))
            grid.append(row)
        add_sheet(bm, grid)


def add_patient(collection):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(PATIENT_FBX), ignore_leaf_bones=True)
    imported = [obj for obj in bpy.data.objects if obj not in before]
    armature = next(obj for obj in imported if obj.type == "ARMATURE")
    body = next(obj for obj in imported if obj.type == "MESH")
    bpy.context.view_layer.update()

    aim_bone(armature, "mixamorig:LeftArm", Vector((0.18, -0.04, -1.0)))
    aim_bone(armature, "mixamorig:LeftForeArm", Vector((0.02, -0.14, -1.0)))
    aim_bone(armature, "mixamorig:RightArm", Vector((-0.18, -0.04, -1.0)))
    aim_bone(armature, "mixamorig:RightForeArm", Vector((-0.02, -0.14, -1.0)))
    rotate_about(armature, "mixamorig:Head", Vector((0.0, 0.0, 1.0)), -16.0)
    bpy.context.view_layer.update()

    depsgraph = bpy.context.evaluated_depsgraph_get()
    evaluated = body.evaluated_get(depsgraph)
    mesh = bpy.data.meshes.new_from_object(evaluated)
    patient = bpy.data.objects.new("infirmary_patient", mesh)
    collection.objects.link(patient)
    patient.data.transform(body.matrix_world)

    for obj in imported:
        bpy.data.objects.remove(obj, do_unlink=True)

    low, high = bounds(patient)
    center = (low + high) * 0.5
    height = high.z - low.z
    scale = 1.66 / max(height, 1e-4)
    bed_cx = (BED_LOW.x + BED_HIGH.x) * 0.5
    bed_cy = (BED_LOW.y + BED_HIGH.y) * 0.5 - 0.04
    mattress_top = BED_HIGH.z + 0.14
    transform = (
        Matrix.Translation((bed_cx, bed_cy, mattress_top))
        @ Matrix.Rotation(math.radians(-90.0), 4, "X")
        @ Matrix.Scale(scale, 4)
        @ Matrix.Translation(-center)
    )
    patient.data.transform(transform)
    p_low, _ = bounds(patient)
    patient.data.transform(Matrix.Translation((0.0, 0.0, mattress_top - p_low.z - 0.015)))
    flat_shade(patient)
    for material in patient.data.materials:
        if material and material.node_tree:
            matte(material)
    for image in bpy.data.images:
        if not image.packed_file:
            try:
                image.pack()
            except RuntimeError:
                pass
    return patient


def patient_bandages(bm):
    bed_cx = (BED_LOW.x + BED_HIGH.x) * 0.5
    mattress_top = BED_HIGH.z + 0.14
    for y_offset, tilt, sx, sz in (
        (0.14, 6.0, 1.10, 0.86),
        (0.21, -5.0, 1.13, 0.89),
        (0.28, 5.0, 1.15, 0.90),
        (0.35, -4.0, 1.12, 0.88),
    ):
        rot = (
            Matrix.Translation((bed_cx, y_offset, mattress_top + 0.142))
            @ Matrix.Rotation(math.radians(90.0), 4, "X")
            @ Matrix.Rotation(math.radians(tilt), 4, "Y")
            @ Matrix.Diagonal((sx, sz, 1.0, 1.0))
        )
        add_cylinder(bm, (0.0, 0.0, -0.036), 0.148, 0.148, 0.072, 12, rot)
    for y_offset, leg_x, radius, tilt in (
        (-0.56, 0.155, 0.062, 5.0),
        (-0.47, 0.148, 0.068, -4.0),
        (-0.38, 0.140, 0.074, 4.0),
        (-0.29, 0.132, 0.080, -5.0),
    ):
        rot = (
            Matrix.Translation((bed_cx - leg_x, y_offset, mattress_top + 0.102))
            @ Matrix.Rotation(math.radians(90.0), 4, "X")
            @ Matrix.Rotation(math.radians(tilt), 4, "Y")
        )
        add_cylinder(bm, (0.0, 0.0, -0.044), radius, radius, 0.088, 10, rot)


def patient_blood_seepage(bm):
    bed_cx = (BED_LOW.x + BED_HIGH.x) * 0.5
    mattress_top = BED_HIGH.z + 0.14
    chest_rot = (
        Matrix.Translation((bed_cx + 0.03, 0.25, mattress_top + 0.145))
        @ Matrix.Rotation(math.radians(90.0), 4, "X")
        @ Matrix.Rotation(math.radians(-5.0), 4, "Y")
        @ Matrix.Diagonal((0.92, 0.905, 1.0, 1.0))
    )
    add_cylinder(bm, (0.0, 0.0, -0.042), 0.149, 0.149, 0.084, 12, chest_rot)
    leg_rot = (
        Matrix.Translation((bed_cx - 0.144, -0.42, mattress_top + 0.104))
        @ Matrix.Rotation(math.radians(90.0), 4, "X")
        @ Matrix.Rotation(math.radians(4.0), 4, "Y")
        @ Matrix.Diagonal((0.95, 1.01, 1.0, 1.0))
    )
    add_cylinder(bm, (0.0, 0.0, -0.045), 0.075, 0.075, 0.090, 10, leg_rot)


def lying_along_x(start_x, y, z, radius, length, segments):
    def build(bm):
        add_cylinder(bm, (start_x, y, z), radius, radius, length, segments, Matrix.Rotation(math.pi / 2, 4, "Y"))

    return build


def bandage_rolls(bm):
    top = SHELF_BOARDS[2] + 0.04
    for y in BANDAGE_ROLL_YS:
        lying_along_x(-1.74, y, top + BANDAGE_ROLL_RADIUS, BANDAGE_ROLL_RADIUS, 0.13, 8)(bm)
    lying_along_x(-1.72, -0.28, top + 3 * BANDAGE_ROLL_RADIUS - 0.01, BANDAGE_ROLL_RADIUS, 0.13, 8)(bm)


def splints(bm):
    top = SHELF_BOARDS[2] + 0.04
    for index, x in enumerate((-1.76, -1.68, -1.60)):
        add_box(bm, (x, 0.12, top + index * 0.004), (x + 0.05, 0.62, top + 0.018 + index * 0.004))


def salve_pots(bm):
    z = SHELF_BOARDS[1] + 0.04
    for y in SALVE_POT_YS:
        add_cylinder(bm, (-1.66, y, z), 0.055, 0.065, 0.06, 8)
        add_cylinder(bm, (-1.66, y, z + 0.06), 0.065, 0.05, 0.06, 8)
    add_cylinder(bm, JUG_CENTER, 0.065, 0.075, 0.08, 8)
    add_cylinder(bm, JUG_CENTER + Vector((0, 0, 0.08)), 0.075, 0.035, 0.07, 8)
    add_cylinder(bm, JUG_CENTER + Vector((0, 0, 0.15)), 0.035, 0.04, 0.04, 8)
    add_cylinder(bm, BEDSIDE_POT_CENTER, 0.042, 0.050, 0.046, 8)
    add_cylinder(bm, BEDSIDE_POT_CENTER + Vector((0, 0, 0.046)), 0.050, 0.038, 0.044, 8)


def salve_pot_caps(bm):
    z = SHELF_BOARDS[1] + 0.04
    for y in SALVE_POT_YS:
        add_cylinder(bm, (-1.66, y, z + 0.115), 0.058, 0.052, 0.025, 8)
    add_cylinder(bm, BEDSIDE_POT_CENTER + Vector((0, 0, 0.088)), 0.044, 0.040, 0.020, 8)


def turned_about(bm, base, yaw_deg, build):
    before = set(bm.verts)
    build(bm)
    added = [vertex for vertex in bm.verts if vertex not in before]
    bmesh.ops.rotate(bm, verts=added, cent=(base.x, base.y, 0.0), matrix=Matrix.Rotation(math.radians(yaw_deg), 3, "Z"))


def roll_center():
    low, high = SURGERY_ROLL
    return (low + high) / 2


def surgery_roll(bm):
    low, high = SURGERY_ROLL

    def flat_roll(bm):
        add_box(bm, low, high)
        add_cylinder(bm, (high.x, low.y, low.z + 0.03), 0.03, 0.03, high.y - low.y, 8, Matrix.Rotation(-math.pi / 2, 4, "X"))

    turned_about(bm, roll_center(), ROLL_YAW_DEG, flat_roll)


def blood_smears(bm):
    rng = random.Random(SEED + 500)
    top = SURGERY_ROLL[1].z
    spots = [(KNIFE_BASE + Vector((0.12, 0.02)), 0.035, 5), (SAW_BASE + Vector((0.06, -0.06)), 0.05, 7)]
    for center, reach, drops in spots:
        for index in range(drops):
            radius = rng.uniform(0.006, 0.018) if index else 0.024
            offset = Vector((rng.uniform(-reach, reach), rng.uniform(-reach, reach) * 0.6)) if index else Vector((0, 0))
            squash = Matrix.Diagonal((rng.uniform(1.0, 1.8), 1.0, 1.0, 1.0))
            add_cylinder(bm, (center.x + offset.x, center.y + offset.y, top), radius, radius, 0.0015, 7, Matrix.Rotation(rng.uniform(0.0, math.pi), 4, "Z") @ squash)


def bloody_rag(bm):
    rng = random.Random(SEED + 600)
    top = COUNTER_HIGH.z
    for layer in range(4):
        size = Vector((rng.uniform(0.07, 0.11), rng.uniform(0.05, 0.08), 0.012))
        offset = Vector((rng.uniform(-0.02, 0.02), rng.uniform(-0.02, 0.02), 0.006 + layer * 0.009))
        rotation = Matrix.Rotation(rng.uniform(0.0, math.pi), 4, "Z") @ Matrix.Rotation(rng.uniform(-0.25, 0.25), 4, "X")
        add_rotated_box(bm, (BLOODY_RAG_CENTER.x + offset.x, BLOODY_RAG_CENTER.y + offset.y, top + offset.z), size, rotation)


def bloody_rag_stain(bm):
    rng = random.Random(SEED + 600)
    top = COUNTER_HIGH.z
    for layer in range(4):
        size = Vector((rng.uniform(0.07, 0.11), rng.uniform(0.05, 0.08), 0.012))
        offset = Vector((rng.uniform(-0.02, 0.02), rng.uniform(-0.02, 0.02), 0.006 + layer * 0.009))
        rotation = Matrix.Rotation(rng.uniform(0.0, math.pi), 4, "Z") @ Matrix.Rotation(rng.uniform(-0.25, 0.25), 4, "X")
        if layer % 2:
            stain = Vector((size.x * 0.6, size.y * 0.7, size.z + 0.002))
            add_rotated_box(bm, (BLOODY_RAG_CENTER.x + offset.x, BLOODY_RAG_CENTER.y + offset.y, top + offset.z), stain, rotation)


def sword_blade(sword):
    low, high = bounds(sword)
    slices = {}
    for vertex in sword.data.vertices:
        key = round(vertex.co.z, 2)
        span = slices.setdefault(key, [vertex.co.x, vertex.co.x])
        span[0] = min(span[0], vertex.co.x)
        span[1] = max(span[1], vertex.co.x)
    guard_z = max(slices, key=lambda key: slices[key][1] - slices[key][0])
    blade_down = guard_z - low.z > high.z - guard_z
    margin = (high.z - low.z) * BLADE_CUT_MARGIN
    bm = bmesh.new()
    bm.from_mesh(sword.data)
    beyond_guard = [
        face
        for face in bm.faces
        if any((vertex.co.z > guard_z - margin) if blade_down else (vertex.co.z < guard_z + margin) for vertex in face.verts)
    ]
    bmesh.ops.delete(bm, geom=beyond_guard, context="FACES")
    bm.to_mesh(sword.data)
    bm.free()
    flip = Matrix.Identity(4) if blade_down else Matrix.Rotation(math.pi, 4, "X")
    sword.data.transform(flip)
    low, high = bounds(sword)
    sword.data.transform(Matrix.Translation((-(low.x + high.x) / 2, -(low.y + high.y) / 2, -high.z)))
    return sword


def blade_tool(blade, name, collection, length, width_scale, base, yaw_deg):
    tool = blade.copy()
    tool.data = blade.data.copy()
    tool.name = name
    low, high = bounds(tool)
    scale = length / (high.z - low.z)
    thickness = (high.y - low.y) * scale * BLADE_THICKNESS_SCALE
    lying = Matrix(((0, 0, 1, 0), (1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
    resize = Matrix.Diagonal((scale * width_scale, scale * BLADE_THICKNESS_SCALE, scale, 1.0))
    place = Matrix.Translation((base.x, base.y, base.z + thickness / 2)) @ Matrix.Rotation(math.radians(yaw_deg), 4, "Z")
    tool.data.transform(place @ lying @ resize)
    tool.matrix_world = Matrix.Identity(4)
    collection.objects.link(tool)
    return tool


def grip_texture(box):
    u_low, v_low, u_high, v_high = box
    long_along_v = v_high - v_low > u_high - u_low

    def project(bm):
        uv_layer = bm.loops.layers.uv.verify()
        for face in bm.faces:
            points = [loop.vert.co for loop in face.loops]
            spans = sorted(range(3), key=lambda axis: max(p[axis] for p in points) - min(p[axis] for p in points), reverse=True)
            long_axis, short_axis = spans[0], spans[1]
            lows = [min(p[axis] for p in points) for axis in range(3)]
            extents = [max(max(p[axis] for p in points) - lows[axis], 1e-6) for axis in range(3)]
            for loop in face.loops:
                along = (loop.vert.co[long_axis] - lows[long_axis]) / extents[long_axis]
                across = (loop.vert.co[short_axis] - lows[short_axis]) / extents[short_axis]
                if long_along_v:
                    loop[uv_layer].uv = (u_low + across * (u_high - u_low), v_low + along * (v_high - v_low))
                else:
                    loop[uv_layer].uv = (u_low + along * (u_high - u_low), v_low + across * (v_high - v_low))

    return project


def turn_object(obj, base, yaw_deg):
    obj.data.transform(Matrix.Translation((base.x, base.y, 0.0)) @ Matrix.Rotation(math.radians(yaw_deg), 4, "Z") @ Matrix.Translation((-base.x, -base.y, 0.0)))


def surgery_tools(collection, steel):
    blade = sword_blade(append_weapons((SWORD_MATERIAL,))[SWORD_MATERIAL])
    top = SURGERY_ROLL[1].z
    bedside_top = BEDSIDE_MAT[1].z
    knife = blade_tool(blade, "infirmary_surgery_knife", collection, 0.13, 1.2, Vector((KNIFE_BASE.x, KNIFE_BASE.y, top)), 0.0)
    saw = blade_tool(blade, "infirmary_surgery_saw", collection, 0.20, 3.6, Vector((SAW_BASE.x, SAW_BASE.y, top)), 0.0)
    pincers = [
        blade_tool(blade, f"infirmary_surgery_pincers_{side}", collection, 0.12, 0.35, Vector((PINCER_BASE.x, PINCER_BASE.y, top)), spread)
        for side, spread in (("left", -PINCER_SPREAD_DEG), ("right", PINCER_SPREAD_DEG))
    ]
    bedside_knife = blade_tool(blade, "infirmary_bedside_knife", collection, 0.11, 1.6, Vector((BEDSIDE_KNIFE_BASE.x, BEDSIDE_KNIFE_BASE.y, bedside_top)), 0.0)
    bedside_pincers = [
        blade_tool(blade, f"infirmary_bedside_pincers_{side}", collection, 0.11, 0.35, Vector((BEDSIDE_PINCER_BASE.x, BEDSIDE_PINCER_BASE.y, bedside_top)), spread)
        for side, spread in (("left", -PINCER_SPREAD_DEG), ("right", PINCER_SPREAD_DEG))
    ]
    grip_material = blade.data.materials[0]
    bpy.data.objects.remove(blade, do_unlink=True)

    low, high = bounds(saw)
    length = high.x - low.x
    blade_edge = [vertex.co for vertex in saw.data.vertices if low.x + length * 0.06 <= vertex.co.x <= high.x - length * 0.04]
    edge_y = min(point.y for point in blade_edge)
    blade_z = sum(point.z for point in blade_edge) / len(blade_edge)
    saw_middle_y = (low.y + high.y) / 2
    teeth_low, teeth_high = low.x + length * 0.08, high.x - length * 0.04
    teeth_count = 10
    tooth = (teeth_high - teeth_low) / teeth_count

    def saw_teeth(bm):
        for index in range(teeth_count):
            x = teeth_low + index * tooth
            triangle = [
                Vector((x, edge_y + 0.008, blade_z - 0.002)),
                Vector((x + tooth, edge_y + 0.008, blade_z - 0.002)),
                Vector((x + tooth * 0.2, edge_y - 0.012, blade_z - 0.002)),
            ]
            add_prism(bm, triangle, Vector((0, 0, 0.004)))

    def teeth(bm):
        turned_about(bm, SAW_BASE, SAW_YAW_DEG, saw_teeth)

    def rivet(bm):
        def pin(bm):
            add_cylinder(bm, (PINCER_BASE.x - 0.008, PINCER_BASE.y, top), 0.009, 0.009, 0.012, 8)

        def bedside_pin(bm):
            add_cylinder(bm, (BEDSIDE_PINCER_BASE.x - 0.008, BEDSIDE_PINCER_BASE.y, bedside_top), 0.008, 0.008, 0.011, 8)

        turned_about(bm, PINCER_BASE, PINCER_YAW_DEG, pin)
        turned_about(bm, BEDSIDE_PINCER_BASE, BEDSIDE_PINCER_YAW_DEG, bedside_pin)

    def knife_handle(bm):
        add_cylinder(bm, (KNIFE_BASE.x - 0.004, KNIFE_BASE.y, top + 0.012), 0.012, 0.012, 0.09, 8, Matrix.Rotation(-math.pi / 2, 4, "Y"))

    def bedside_knife_handle(bm):
        add_cylinder(bm, (BEDSIDE_KNIFE_BASE.x - 0.004, BEDSIDE_KNIFE_BASE.y, bedside_top + 0.010), 0.010, 0.010, 0.08, 8, Matrix.Rotation(math.pi / 2, 4, "Y"))

    def saw_handle(bm):
        add_box(bm, (SAW_BASE.x - 0.004, saw_middle_y - 0.016, top), (SAW_BASE.x + 0.08, saw_middle_y + 0.016, top + 0.018))
        add_box(bm, (SAW_BASE.x + 0.08, saw_middle_y - 0.024, top), (SAW_BASE.x + 0.092, saw_middle_y + 0.024, top + 0.02))

    def handles(bm):
        turned_about(bm, KNIFE_BASE, KNIFE_YAW_DEG, knife_handle)
        turned_about(bm, SAW_BASE, SAW_YAW_DEG, saw_handle)
        turned_about(bm, BEDSIDE_KNIFE_BASE, BEDSIDE_KNIFE_YAW_DEG, bedside_knife_handle)

    turn_object(knife, KNIFE_BASE, KNIFE_YAW_DEG)
    turn_object(saw, SAW_BASE, SAW_YAW_DEG)
    for arm in pincers:
        turn_object(arm, PINCER_BASE, PINCER_YAW_DEG)
    turn_object(bedside_knife, BEDSIDE_KNIFE_BASE, BEDSIDE_KNIFE_YAW_DEG)
    for arm in bedside_pincers:
        turn_object(arm, BEDSIDE_PINCER_BASE, BEDSIDE_PINCER_YAW_DEG)
    make_object("infirmary_surgery_saw_teeth", teeth, collection, [steel])
    make_object("infirmary_surgery_rivet", rivet, collection, [steel])
    make_object("infirmary_surgery_handles", handles, collection, [grip_material], uvs=grip_texture(GRIP_UV_BOX))


def stool(bm):
    seat = STOOL_CENTER + Vector((0, 0, STOOL_HEIGHT - 0.04))
    add_cylinder(bm, seat, 0.18, 0.18, 0.04, 8)
    for angle in (0.3, 2.4, 4.5):
        foot = STOOL_CENTER + Vector((0.15 * math.cos(angle), 0.15 * math.sin(angle), 0.0))
        add_bar(bm, foot, seat + Vector((0.09 * math.cos(angle), 0.09 * math.sin(angle), 0.0)), 0.035)


def basin_base():
    return STOOL_CENTER + Vector((0, 0, STOOL_HEIGHT))


def basin_inner_radius(height):
    return BASIN_INNER_BOTTOM + (BASIN_INNER_TOP - BASIN_INNER_BOTTOM) * (height - BASIN_FLOOR) / (BASIN_DEPTH - BASIN_FLOOR)


def ring(bm, radius, height):
    base = basin_base()
    return [
        bm.verts.new(base + Vector((radius * math.cos(angle), radius * math.sin(angle), height)))
        for angle in (2 * math.pi * index / BASIN_SEGMENTS for index in range(BASIN_SEGMENTS))
    ]


def basin(bm):
    rings = [
        ring(bm, BASIN_INNER_BOTTOM, BASIN_FLOOR),
        ring(bm, BASIN_INNER_TOP, BASIN_DEPTH),
        ring(bm, BASIN_OUTER_TOP, BASIN_DEPTH),
        ring(bm, BASIN_OUTER_BOTTOM, 0.0),
    ]
    for lower, upper in zip(rings[:-1], rings[1:]):
        for index in range(BASIN_SEGMENTS):
            following = (index + 1) % BASIN_SEGMENTS
            bm.faces.new([lower[index], lower[following], upper[following], upper[index]])
    bm.faces.new(rings[0])
    bm.faces.new(list(reversed(rings[-1])))


def basin_water(bm):
    radius = basin_inner_radius(BASIN_LIQUID)
    add_cylinder(bm, basin_base() + Vector((0, 0, BASIN_FLOOR)), BASIN_INNER_BOTTOM - 0.002, radius - 0.002, BASIN_LIQUID - BASIN_FLOOR, BASIN_SEGMENTS)


def basin_blood_line(bm):
    low, high = BASIN_LIQUID, BASIN_LIQUID + 0.014
    lower = ring(bm, basin_inner_radius(low) - 0.002, low)
    upper = ring(bm, basin_inner_radius(high) - 0.002, high)
    for index in range(BASIN_SEGMENTS):
        following = (index + 1) % BASIN_SEGMENTS
        bm.faces.new([lower[index], upper[index], upper[following], lower[following]])


def basin_sheen(bm):
    base = basin_base()
    for offset, radius, stretch, yaw in ((Vector((-0.035, 0.05)), 0.03, 2.4, 0.5), (Vector((-0.075, 0.0)), 0.014, 2.0, 1.1)):
        shape = Matrix.Rotation(yaw, 4, "Z") @ Matrix.Diagonal((stretch, 1.0, 1.0, 1.0))
        add_cylinder(bm, base + Vector((offset.x, offset.y, BASIN_LIQUID)), radius, radius, 0.0012, 8, shape)


def towel_path():
    return [
        (0.07, BASIN_LIQUID - 0.006),
        (0.12, BASIN_LIQUID + 0.004),
        (basin_inner_radius(BASIN_DEPTH) - 0.004, BASIN_DEPTH + 0.006),
        (BASIN_OUTER_TOP + 0.008, BASIN_DEPTH + 0.004),
        (BASIN_OUTER_TOP + 0.014, BASIN_DEPTH - 0.05),
        (BASIN_OUTER_TOP + 0.008, BASIN_DEPTH - 0.11),
        (BASIN_OUTER_TOP + 0.016, BASIN_DEPTH - 0.16),
    ]


def towel_strip(bm, start, stop):
    base = basin_base()
    path = towel_path()[start:stop]
    half = BASIN_TOWEL_WIDTH / 2
    rows = []
    for index, (reach, height) in enumerate(path):
        sag = 0.006 * math.sin(index * 1.7)
        rows.append([base + Vector((reach + sag * side, side * half * (1.0 - 0.08 * index), height + 0.004 * side * side)) for side in (-1.0, -0.3, 0.3, 1.0)])
    before = set(bm.verts)
    add_sheet(bm, rows)
    faces = [face for face in bm.faces if all(vertex not in before for vertex in face.verts)]
    bmesh.ops.solidify(bm, geom=faces, thickness=BASIN_TOWEL_THICKNESS)
    added = [vertex for vertex in bm.verts if vertex not in before]
    bmesh.ops.rotate(bm, verts=added, cent=base, matrix=Matrix.Rotation(math.radians(BASIN_TOWEL_YAW_DEG), 3, "Z"))


def basin_towel(bm):
    towel_strip(bm, 1, 7)


def basin_towel_soaked(bm):
    towel_strip(bm, 0, 2)


def brazier_iron(bm):
    bowl = BRAZIER_CENTER + Vector((0, 0, BRAZIER_BOWL_Z))
    for angle in (0.5, 2.6, 4.7):
        foot = BRAZIER_CENTER + Vector((0.26 * math.cos(angle), 0.26 * math.sin(angle), 0.0))
        add_bar(bm, foot, bowl + Vector((0.14 * math.cos(angle), 0.14 * math.sin(angle), 0.02)), 0.03)
    add_cylinder(bm, bowl, 0.15, 0.24, BRAZIER_BOWL_HEIGHT, 10)
    for start, reach in CAUTERY_TIPS:
        tip = bowl + Vector((0, 0, BRAZIER_BOWL_HEIGHT)) + start
        add_bar(bm, tip, tip + reach * 0.75, 0.018)


def brazier_handles(bm):
    bowl = BRAZIER_CENTER + Vector((0, 0, BRAZIER_BOWL_Z + BRAZIER_BOWL_HEIGHT))
    for start, reach in CAUTERY_TIPS:
        add_bar(bm, bowl + start + reach * 0.75, bowl + start + reach, 0.035)


def ember_bed_center():
    return BRAZIER_CENTER + Vector((0, 0, BRAZIER_BOWL_Z + BRAZIER_BOWL_HEIGHT - 0.01))


def ember_bed_height(reach):
    rise = EMBER_BED_RADIUS * EMBER_BED_SQUASH * math.sqrt(max(0.0, 1.0 - (reach / EMBER_BED_RADIUS) ** 2))
    return ember_bed_center().z + rise


def charcoal(bm):
    rng = random.Random(SEED + 400)
    for _ in range(CHARCOAL_LUMPS):
        angle = rng.uniform(0.0, 2 * math.pi)
        reach = math.sqrt(rng.random()) * 0.18
        center = BRAZIER_CENTER + Vector((reach * math.cos(angle), reach * math.sin(angle), 0.0))
        center.z = ember_bed_height(reach) + rng.uniform(0.0, 0.008)
        size = Vector((rng.uniform(0.022, 0.04), rng.uniform(0.018, 0.032), rng.uniform(0.014, 0.024)))
        rotation = Matrix.Rotation(rng.uniform(0.0, math.pi), 4, "Z") @ Matrix.Rotation(rng.uniform(-0.5, 0.5), 4, "X")
        add_rotated_box(bm, center, size, rotation)


def brazier_embers(bm):
    add_sphere(bm, ember_bed_center(), EMBER_BED_RADIUS, 10, 5, EMBER_BED_SQUASH)


def build_infirmary():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    canvas, wood, planks, staves, red, bed_cloth, bandage_cloth, leather = (
        texture_material(name, TEXTURES)
        for name in (
            "infirmary_canvas",
            "infirmary_wood",
            "infirmary_planks",
            "infirmary_barrel",
            "infirmary_red",
            "infirmary_bedding",
            "infirmary_bandage",
            "infirmary_leather",
        )
    )
    iron = color_material("infirmary_iron", IRON_COLOR)
    piece("infirmary_floor", floor_platform, [planks])
    piece("infirmary_frame", frame, [wood])
    piece("infirmary_upper_frame", upper_frame, [wood])
    piece("infirmary_ropes", ropes, [color_material("infirmary_rope", ROPE_COLOR)])
    piece("infirmary_stakes", stakes, [wood])
    piece("infirmary_roof", roof, [canvas])
    piece("infirmary_front_gable", front_gable, [canvas])
    piece("infirmary_back_wall", back_wall, [canvas])
    piece("infirmary_side_walls", side_walls, [canvas])
    piece("infirmary_front_curtains", front_curtains, [canvas])
    piece("infirmary_banner", banner_cloth, [canvas])
    piece("infirmary_crosses", red_crosses, [red])
    piece("infirmary_counter", counter, [planks])
    piece("infirmary_bedside_counter", bedside_counter, [planks])
    piece("infirmary_shelf", shelf, [wood])
    piece("infirmary_shelf_buckets_wood", shelf_buckets_wood, [wood])
    piece("infirmary_shelf_buckets_iron", shelf_buckets_iron, [color_material("infirmary_bucket_iron", IRON_COLOR)])
    make_object("infirmary_shelf_towels", shelf_towels, collection, [bed_cloth], 0.45)
    make_object("infirmary_corner_cloths", corner_cloth_pile, collection, [bed_cloth], 0.50)
    make_object("infirmary_corner_blood", corner_blood_cloths, collection, [red], 0.40)
    piece("infirmary_bed_frame", bed_frame, [wood])
    piece("infirmary_bedding", bedding, [bed_cloth])
    piece("infirmary_crates", crates, [planks])
    piece(
        "infirmary_front_barrel",
        barrel(FRONT_BARREL),
        [staves, wood],
        cylinder_uvs(FRONT_BARREL, BARREL_HEIGHT, 3.0, TILE_METERS["infirmary_wood"]),
    )
    piece(
        "infirmary_back_barrel",
        barrel(BACK_BARREL),
        [staves, wood],
        cylinder_uvs(BACK_BARREL, BARREL_HEIGHT, 3.0, TILE_METERS["infirmary_wood"]),
    )
    piece("infirmary_lanterns_iron", lantern_iron, [iron])
    flame = color_material("infirmary_flame", FLAME_COLOR, FLAME_COLOR, 5.0)
    for index in range(len(LANTERNS)):
        piece(f"infirmary_lantern_flame_{index}", lantern_flame(index), [flame])
    piece("infirmary_candle", candle, [color_material("infirmary_wax", WAX_COLOR)])
    ink = color_material("infirmary_candle_wick", WICK_COLOR)
    piece("infirmary_candle_wick", candle_wick, [ink])
    piece("infirmary_candle_flame", candle_flame, [color_material("infirmary_candle_flame", FLAME_COLOR, FLAME_COLOR, 4.0)])
    parchment = color_material("infirmary_parchment", PARCHMENT_COLOR)
    blood_sheen = color_material("infirmary_blood_sheen", BLOOD_SHEEN_COLOR)
    piece("infirmary_notebook_cover", notebook_cover, [leather])
    piece("infirmary_notebook_pages", notebook_pages, [parchment])
    piece("infirmary_notebook_writing", notebook_writing, [color_material("infirmary_notebook_writing", NOTEBOOK_WRITING_COLOR)])
    piece("infirmary_ink_pot", ink_pot, [ink])
    piece("infirmary_bedside_mat", bedside_mat, [leather])
    piece("infirmary_bedside_paper", bedside_paper, [parchment])
    piece("infirmary_bedside_paper_blood", bedside_paper_blood, [blood_sheen])
    clay = color_material("infirmary_clay", CLAY_COLOR)
    steel = color_material("infirmary_steel", STEEL_COLOR)
    piece("infirmary_bandage_rolls", bandage_rolls, [bandage_cloth])
    piece("infirmary_splints", splints, [wood])
    piece("infirmary_salve_pots", salve_pots, [clay])
    piece("infirmary_salve_pot_caps", salve_pot_caps, [bandage_cloth])
    piece("infirmary_surgery_roll", surgery_roll, [leather])
    blood = color_material("infirmary_blood", BLOOD_COLOR)
    piece("infirmary_bedside_paper_blood_core", bedside_paper_blood_core, [blood])
    piece("infirmary_blood_smears", blood_smears, [blood])
    piece("infirmary_bloody_rag", bloody_rag, [bandage_cloth])
    piece("infirmary_bloody_rag_stain", bloody_rag_stain, [blood])
    surgery_tools(collection, steel)
    piece("infirmary_stool", stool, [wood])
    piece("infirmary_basin", basin, [color_material("infirmary_pewter", PEWTER_COLOR)])
    piece("infirmary_basin_water", basin_water, [color_material("infirmary_blood_water", BLOOD_WATER_COLOR)])
    piece("infirmary_basin_blood_line", basin_blood_line, [blood])
    piece("infirmary_basin_sheen", basin_sheen, [blood_sheen])
    piece("infirmary_basin_towel", basin_towel, [bandage_cloth])
    piece("infirmary_basin_towel_soaked", basin_towel_soaked, [blood])
    piece("infirmary_brazier_iron", brazier_iron, [iron])
    piece("infirmary_brazier_handles", brazier_handles, [wood])
    piece("infirmary_charcoal", charcoal, [color_material("infirmary_charcoal", CHARCOAL_COLOR)])
    piece("infirmary_brazier_embers", brazier_embers, [color_material("infirmary_embers", EMBER_COLOR, EMBER_COLOR, EMBER_GLOW)])
    return collection


INFIRMARY_CLOSE_UPS = {
    "interior": ((0.1, -3.4, 1.55), (0.3, 0.4, 0.9)),
    "counter": ((-1.3, -2.2, 1.45), (-1.4, -1.1, 0.95)),
    "shelf": ((-0.4, -0.3, 1.6), (-1.66, 0.1, 1.3)),
    "brazier": ((-0.6, 0.2, 1.2), (-1.55, 1.08, 0.6)),
    "basin": ((-0.3, -0.2, 1.2), (0.3, 0.75, 0.5)),
    "banner": ((2.6, -3.1, 2.2), (BANNER_X, BANNER_Y, 2.05)),
    "bed": ((0.4, -1.7, 1.35), (0.85, 0.35, 0.6)),
    "bedside": ((0.75, 0.15, 1.55), (1.08, 1.22, 0.90)),
    "lantern": ((-0.95, -0.55, 2.05), (-1.82, -1.32, 1.85)),
}

run(build_infirmary, "infirmary", (0.1, 0.0, 1.55), 6.2, INFIRMARY_CLOSE_UPS)
