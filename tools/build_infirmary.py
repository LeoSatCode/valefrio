import importlib
import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder
from deserter_animation import rotate_about
from held_weapons import bounds, flat_shade, matte
from hero_heavy_attacks import aim_bone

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

LANTERNS = (
    (Vector((-1.42, -1.10, 1.72)), 2.18),
    (Vector((-0.34, -0.52, 1.78)), 2.52),
)

TILE_METERS = {
    "infirmary_canvas": 1.25,
    "infirmary_wood": 0.6,
    "infirmary_planks": 0.7,
    "infirmary_red": 0.45,
    "infirmary_bedding": 0.55,
    "infirmary_bandage": 0.30,
}
ROPE_COLOR = (0.28, 0.20, 0.12, 1.0)
IRON_COLOR = (0.11, 0.11, 0.12, 1.0)
FLAME_COLOR = (1.0, 0.48, 0.12, 1.0)
CORK_COLOR = (0.42, 0.30, 0.18, 1.0)
GLASS_COLORS = {
    "glass_green": (0.22, 0.32, 0.22, 1.0),
    "glass_blue": (0.28, 0.36, 0.42, 1.0),
    "glass_amber": (0.46, 0.28, 0.10, 1.0),
    "glass_red": (0.58, 0.09, 0.08, 1.0),
}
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
        add_bar(bm, (x, -HALF_DEPTH - 0.08, EAVE), (x, HALF_DEPTH + 0.08, EAVE), 0.085)
    add_bar(bm, (0.0, -HALF_DEPTH - 0.12, RIDGE_FRONT - 0.04), (0.0, HALF_DEPTH + 0.12, RIDGE_BACK - 0.04), 0.08)
    add_cylinder(bm, (0.0, -HALF_DEPTH - 0.02, RIDGE_FRONT - 0.05), 0.06, 0.04, 0.22, 6)
    for y in (-HALF_DEPTH, HALF_DEPTH):
        for side in (-1, 1):
            add_bar(bm, (side * HALF_WIDTH, y, EAVE), (0.0, y, ridge_z(y) - 0.04), 0.07)
    add_box(bm, (-0.90, -HALF_DEPTH - 0.04, FLOOR_Z), (-0.80, -HALF_DEPTH + 0.06, EAVE + 0.04))
    add_cylinder(bm, (BANNER_X, BANNER_Y, 0.0), 0.055, 0.048, BANNER_TOP, 8)
    add_bar(bm, (BANNER_X - 0.36, BANNER_Y - 0.06, BANNER_BAR_Z), (BANNER_X + 0.36, BANNER_Y - 0.06, BANNER_BAR_Z), 0.05)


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
        add_bar(bm, (x, y, z + 0.26), (x, y, hang_z), 0.018)
        add_box(bm, (x - 0.08, y - 0.08, z), (x + 0.08, y + 0.08, z + 0.03))
        for sx in (-1, 1):
            for sy in (-1, 1):
                add_bar(bm, (x + sx * 0.06, y + sy * 0.06, z + 0.025), (x + sx * 0.05, y + sy * 0.05, z + 0.19), 0.016)
        add_cylinder(bm, (x, y, z + 0.18), 0.095, 0.035, 0.06, 6)
        add_cylinder(bm, (x, y, z + 0.24), 0.035, 0.018, 0.03, 6)


def lantern_flames(bm):
    for pos, _ in LANTERNS:
        x, y, z = pos
        add_cylinder(bm, (x, y, z + 0.03), 0.044, 0.038, 0.13, 6)
        add_sphere(bm, (x, y, z + 0.10), 0.034, 6, 4, 1.3)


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


def bottle_spots():
    spots = [
        (Vector((-1.64, -1.10, COUNTER_HIGH.z)), "glass_green", True),
        (Vector((-1.42, -1.06, COUNTER_HIGH.z)), "glass_blue", False),
        (Vector((-1.18, -1.12, COUNTER_HIGH.z)), "glass_amber", True),
        (Vector((-1.64, -0.30, SHELF_BOARDS[2] + 0.04)), "glass_red", False),
        (Vector((-1.68, -0.02, SHELF_BOARDS[2] + 0.04)), "glass_blue", True),
        (Vector((-1.64, 0.26, SHELF_BOARDS[2] + 0.04)), "glass_green", False),
        (Vector((-1.68, 0.56, SHELF_BOARDS[2] + 0.04)), "glass_amber", True),
        (Vector((-1.64, 0.52, SHELF_BOARDS[1] + 0.04)), "glass_red", True),
        (Vector((-1.68, 0.66, SHELF_BOARDS[1] + 0.04)), "glass_amber", False),
    ]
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
                add_cylinder(bm, base, 0.048, 0.048, 0.16, 7)
                add_cylinder(bm, base + Vector((0, 0, 0.16)), 0.048, 0.02, 0.05, 7)
                add_cylinder(bm, base + Vector((0, 0, 0.21)), 0.02, 0.02, 0.05, 6)

    return build


def corks(bm):
    for base, _, round_flask in bottle_spots():
        top = base + Vector((0, 0, 0.22 if round_flask else 0.26))
        add_cylinder(bm, top, 0.022, 0.026, 0.035, 6)


def build_infirmary():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    canvas, wood, planks, staves, red, bed_cloth, bandage_cloth = (
        texture_material(name, TEXTURES)
        for name in (
            "infirmary_canvas",
            "infirmary_wood",
            "infirmary_planks",
            "infirmary_barrel",
            "infirmary_red",
            "infirmary_bedding",
            "infirmary_bandage",
        )
    )
    iron = color_material("infirmary_iron", IRON_COLOR)
    piece("infirmary_floor", floor_platform, [planks])
    piece("infirmary_frame", frame, [wood])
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
    piece("infirmary_lanterns_flame", lantern_flames, [color_material("infirmary_flame", FLAME_COLOR, FLAME_COLOR, 5.0)])
    for name, color in GLASS_COLORS.items():
        piece(f"infirmary_{name}", bottles(name), [color_material(f"infirmary_{name}", color)])
    piece("infirmary_corks", corks, [color_material("infirmary_cork", CORK_COLOR)])
    return collection


INFIRMARY_CLOSE_UPS = {
    "interior": ((0.1, -3.4, 1.55), (0.3, 0.4, 0.9)),
    "counter": ((-1.3, -2.7, 1.55), (-1.4, -1.05, 1.15)),
    "banner": ((2.6, -3.1, 2.2), (BANNER_X, BANNER_Y, 2.05)),
    "bed": ((0.4, -1.7, 1.35), (0.85, 0.35, 0.6)),
}

run(build_infirmary, "infirmary", (0.1, 0.0, 1.55), 6.2, INFIRMARY_CLOSE_UPS)
