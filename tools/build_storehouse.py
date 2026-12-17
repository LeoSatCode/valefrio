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
    cylinder_uvs,
    fresh_collection,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "Models/storehouse/textures"
COLLECTION_NAME = "Storehouse"
SEED = 67

MAIN_LEFT = -2.20
MAIN_RIGHT = 2.20
ANNEX_RIGHT = 3.12
HALF_DEPTH = 1.40
FLOOR_Z = 0.06
EAVE_Z = 2.38
RIDGE_Z = 3.38
ROOF_SLOPE = math.atan2(RIDGE_Z - EAVE_Z, MAIN_RIGHT)
POST_SIZE = 0.15

LANTERN_POS = Vector((-1.52, -1.30, 1.68))
WHEEL_CENTER = Vector((-1.58, -1.54, 0.45))
WHEEL_RADIUS = 0.45

CRATE_SPECS = (
    (Vector((-2.02, -1.16, FLOOR_Z)), Vector((-1.26, -0.52, 0.78))),
    (Vector((-1.02, -0.28, FLOOR_Z)), Vector((-0.20, 0.46, 0.84))),
    (Vector((-0.94, -0.20, 0.84)), Vector((-0.28, 0.38, 1.42))),
    (Vector((-1.96, 0.56, FLOOR_Z)), Vector((-1.04, 1.24, 0.90))),
    (Vector((-0.88, 0.58, FLOOR_Z)), Vector((0.04, 1.24, 0.82))),
    (Vector((1.22, -0.26, FLOOR_Z)), Vector((1.98, 0.44, 0.78))),
    (Vector((0.26, 0.58, FLOOR_Z)), Vector((1.16, 1.24, 0.92))),
    (Vector((0.36, 0.64, 0.92)), Vector((1.06, 1.18, 1.44))),
    (Vector((2.34, 0.04, FLOOR_Z)), Vector((2.98, 0.68, 0.66))),
    (Vector((2.38, 0.84, FLOOR_Z)), Vector((2.98, 1.34, 0.56))),
    (Vector((-2.12, 1.46, 0.0)), Vector((-1.36, 2.04, 0.72))),
    (Vector((-1.32, 1.46, 0.0)), Vector((-0.68, 1.98, 0.64))),
    (Vector((-1.98, 1.48, 0.72)), Vector((-1.38, 1.98, 1.18))),
    (Vector((1.38, 1.46, 0.0)), Vector((2.08, 2.02, 0.68))),
    (Vector((1.44, 1.48, 0.68)), Vector((2.04, 1.98, 1.16))),
)

BARREL_SPECS = (
    ("front_left", Vector((-2.54, -1.04, 0.0)), 0.27, 0.74),
    ("bay_front_a", Vector((-0.88, -0.96, FLOOR_Z)), 0.26, 0.74),
    ("bay_front_b", Vector((-0.40, -0.78, FLOOR_Z)), 0.25, 0.68),
    ("bay_mid_left", Vector((-1.76, -0.06, FLOOR_Z)), 0.27, 0.76),
    ("bay_back_top", Vector((-1.50, 0.90, 0.90)), 0.25, 0.68),
    ("bay_center", Vector((0.24, 0.34, FLOOR_Z)), 0.25, 0.70),
    ("bay_right_top", Vector((1.60, 0.10, 0.78)), 0.25, 0.66),
    ("bay_back_right_a", Vector((1.46, 0.92, FLOOR_Z)), 0.26, 0.76),
    ("bay_back_right_b", Vector((1.90, 0.96, FLOOR_Z)), 0.25, 0.70),
    ("annex_front", Vector((2.68, -0.94, FLOOR_Z)), 0.27, 0.74),
    ("side_a", Vector((3.42, -0.42, 0.0)), 0.27, 0.74),
    ("side_b", Vector((3.42, 0.22, 0.0)), 0.27, 0.74),
    ("back_mid", Vector((-0.24, 1.74, 0.0)), 0.27, 0.74),
    ("back_annex", Vector((2.66, 1.72, 0.0)), 0.27, 0.74),
)

LYING_SACK_SPECS = (
    ((-1.64, -0.84, 0.78 + 0.145), 0.25),
    ((-0.42, 0.90, 0.82 + 0.145), -0.18),
    ((0.54, -0.02, FLOOR_Z + 0.145), 0.12),
    ((0.58, 0.04, FLOOR_Z + 0.40), -0.22),
    ((1.56, -1.12, FLOOR_Z + 0.145), 0.08),
    ((1.60, -1.08, FLOOR_Z + 0.40), -0.14),
    ((2.66, 0.36, 0.66 + 0.145), 0.32),
    ((0.48, 1.72, 0.145), -0.06),
    ((0.52, 1.70, 0.40), 0.12),
)

STANDING_SACK_SPECS = (
    ((-1.32, 0.16, FLOOR_Z), -0.25),
    ((0.98, 0.18, FLOOR_Z), 0.15),
    ((1.92, -0.74, FLOOR_Z), 0.20),
    ((2.66, -0.34, FLOOR_Z), -0.15),
    ((1.02, 1.74, 0.0), 0.30),
    ((3.44, 0.78, 0.0), -0.20),
)

TILE_METERS = {
    "storehouse_wall": 1.15,
    "storehouse_wood": 0.75,
    "storehouse_planks": 0.75,
    "storehouse_roof": 1.10,
    "storehouse_sack": 0.55,
    "storehouse_banner": 0.85,
    "storehouse_red": 0.45,
}
IRON_COLOR = (0.025, 0.024, 0.024, 1.0)
ROPE_COLOR = (0.30, 0.22, 0.13, 1.0)
FLAME_COLOR = (1.0, 0.50, 0.12, 1.0)


def spaced(start, end, count):
    return [start + (end - start) * index / (count - 1) for index in range(count)]


def torn(rng, base, depth):
    return base + rng.uniform(0.0, depth) if rng.random() > 0.22 else base + depth * 2.2


def roof_height(x):
    return RIDGE_Z - (RIDGE_Z - EAVE_Z) * abs(x) / MAIN_RIGHT


def floor_deck(bm):
    add_box(bm, (MAIN_LEFT - 0.06, -HALF_DEPTH - 0.06, 0.0), (ANNEX_RIGHT + 0.06, HALF_DEPTH + 0.06, FLOOR_Z))


def frame(bm):
    half = POST_SIZE / 2
    for x in (MAIN_LEFT, 0.0, MAIN_RIGHT):
        for y in (-HALF_DEPTH, HALF_DEPTH):
            top = roof_height(x) if x == 0.0 and y > 0 else (EAVE_Z if x != 0.0 else EAVE_Z)
            add_box(bm, (x - half, y - half, 0.0), (x + half, y + half, top))
    add_box(bm, (-half, HALF_DEPTH - half, EAVE_Z), (half, HALF_DEPTH + half, RIDGE_Z - 0.04))
    for x in (MAIN_LEFT, MAIN_RIGHT):
        add_box(bm, (x - half, -half, 0.0), (x + half, half, EAVE_Z))
    annex_z = roof_height(ANNEX_RIGHT) - 0.04
    for y in (-HALF_DEPTH, 0.0, HALF_DEPTH):
        add_box(bm, (ANNEX_RIGHT - half * 0.9, y - half * 0.9, 0.0), (ANNEX_RIGHT + half * 0.9, y + half * 0.9, annex_z))
    add_box(bm, (MAIN_LEFT - 0.12, -HALF_DEPTH - 0.07, EAVE_Z - 0.14), (MAIN_RIGHT + 0.12, -HALF_DEPTH + 0.07, EAVE_Z))
    add_box(bm, (MAIN_LEFT - 0.12, HALF_DEPTH - 0.07, EAVE_Z - 0.14), (MAIN_RIGHT + 0.12, HALF_DEPTH + 0.07, EAVE_Z))
    add_box(bm, (MAIN_LEFT - 0.06, HALF_DEPTH - 0.06, 1.48), (MAIN_RIGHT + 0.06, HALF_DEPTH + 0.08, 1.62))
    add_box(bm, (MAIN_LEFT - 0.06, HALF_DEPTH - 0.06, 0.10), (MAIN_RIGHT + 0.06, HALF_DEPTH + 0.08, 0.22))
    for x, z in ((MAIN_LEFT, EAVE_Z), (MAIN_RIGHT, EAVE_Z), (ANNEX_RIGHT, annex_z)):
        add_box(bm, (x - 0.06, -HALF_DEPTH - 0.14, z - 0.12), (x + 0.06, HALF_DEPTH + 0.14, z))
    add_box(bm, (-0.07, -HALF_DEPTH - 0.18, RIDGE_Z - 0.16), (0.07, HALF_DEPTH + 0.18, RIDGE_Z - 0.02))
    for y in (-HALF_DEPTH, 0.0, HALF_DEPTH):
        add_bar(bm, (0.0, y, RIDGE_Z - 0.06), (MAIN_LEFT - 0.26, y, roof_height(MAIN_LEFT - 0.26) - 0.06), 0.11)
    add_bar(bm, (MAIN_LEFT, -HALF_DEPTH, EAVE_Z - 0.72), (MAIN_LEFT + 0.72, -HALF_DEPTH, EAVE_Z - 0.06), 0.10)
    add_bar(bm, (MAIN_RIGHT, -HALF_DEPTH, EAVE_Z - 0.72), (MAIN_RIGHT - 0.72, -HALF_DEPTH, EAVE_Z - 0.06), 0.10)
    add_bar(bm, (0.0, -HALF_DEPTH, EAVE_Z - 0.56), (-0.56, -HALF_DEPTH, EAVE_Z - 0.06), 0.09)
    add_bar(bm, (0.0, -HALF_DEPTH, EAVE_Z - 0.56), (0.56, -HALF_DEPTH, EAVE_Z - 0.06), 0.09)
    add_bar(bm, (MAIN_LEFT, -HALF_DEPTH, EAVE_Z - 0.62), (MAIN_LEFT, -HALF_DEPTH + 0.62, EAVE_Z - 0.06), 0.09)
    add_bar(bm, (ANNEX_RIGHT, -HALF_DEPTH, annex_z - 0.48), (ANNEX_RIGHT, -HALF_DEPTH + 0.48, annex_z - 0.06), 0.08)
    add_bar(bm, (MAIN_LEFT + 0.04, -0.60, 0.92), (MAIN_LEFT + 0.04, HALF_DEPTH, 0.92), 0.08)
    add_bar(bm, (-0.82, -HALF_DEPTH - 0.10, 3.00), (0.82, -HALF_DEPTH - 0.10, 3.00), 0.05)


def right_rafters(bm):
    for y in (-HALF_DEPTH, 0.0, HALF_DEPTH):
        add_bar(bm, (0.0, y, RIDGE_Z - 0.06), (ANNEX_RIGHT + 0.24, y, roof_height(ANNEX_RIGHT + 0.24) - 0.06), 0.11)


def walls(bm):
    add_box(bm, (MAIN_LEFT + 0.02, HALF_DEPTH - 0.05, FLOOR_Z), (MAIN_RIGHT - 0.02, HALF_DEPTH + 0.03, EAVE_Z - 0.02))
    gable = [
        Vector((MAIN_LEFT, HALF_DEPTH - 0.05, EAVE_Z - 0.04)),
        Vector((MAIN_RIGHT, HALF_DEPTH - 0.05, EAVE_Z - 0.04)),
        Vector((0.0, HALF_DEPTH - 0.05, RIDGE_Z - 0.04)),
    ]
    add_prism(bm, gable, Vector((0.0, 0.08, 0.0)))
    add_box(bm, (MAIN_LEFT - 0.02, -0.62, FLOOR_Z), (MAIN_LEFT + 0.06, HALF_DEPTH - 0.02, EAVE_Z - 0.04))
    add_box(bm, (MAIN_RIGHT - 0.04, -0.25, FLOOR_Z), (MAIN_RIGHT + 0.04, HALF_DEPTH - 0.02, EAVE_Z - 0.04))


def roof_slopes(left_bm, right_bm):
    rng = random.Random(SEED)
    board_w = 0.25
    depth = 2 * HALF_DEPTH + 0.44
    left_rot = Euler((0.0, -ROOF_SLOPE, 0.0), "XYZ").to_matrix().to_4x4()
    right_rot = Euler((0.0, ROOF_SLOPE, 0.0), "XYZ").to_matrix().to_4x4()
    left_len = (MAIN_RIGHT + 0.34) / math.cos(ROOF_SLOPE)
    right_len = (ANNEX_RIGHT + 0.30) / math.cos(ROOF_SLOPE)
    lx = -(MAIN_RIGHT + 0.34) / 2
    rx = (ANNEX_RIGHT + 0.30) / 2
    add_rotated_box(left_bm, (lx, 0.0, roof_height(lx) - 0.01), (left_len - 0.04, depth - 0.08, 0.03), left_rot)
    add_rotated_box(right_bm, (rx, 0.0, roof_height(rx) - 0.01), (right_len - 0.04, depth - 0.08, 0.03), right_rot)
    count = int(depth / board_w)
    for index in range(count):
        y = -HALF_DEPTH - 0.22 + (index + 0.5) * (depth / count)
        jitter_z = rng.uniform(-0.012, 0.018)
        jitter_l = rng.uniform(-0.08, 0.08)
        lz = roof_height(lx) + 0.03 + jitter_z
        add_rotated_box(left_bm, (lx, y, lz), (left_len + jitter_l, board_w - 0.008, 0.045), left_rot)
        rz = roof_height(rx) + 0.03 + rng.uniform(-0.012, 0.018)
        add_rotated_box(right_bm, (rx, y, rz), (right_len + rng.uniform(-0.08, 0.08), board_w - 0.008, 0.045), right_rot)
    add_box(left_bm, (-0.11, -HALF_DEPTH - 0.24, RIDGE_Z + 0.02), (0.11, HALF_DEPTH + 0.24, RIDGE_Z + 0.09))
    for offset_y in (-0.36, 0.02, 0.38):
        px = 0.72
        pz = roof_height(px) + 0.075
        patch_rot = Euler((0.0, ROOF_SLOPE, rng.uniform(-0.06, 0.06)), "XYZ").to_matrix().to_4x4()
        add_rotated_box(right_bm, (px, offset_y, pz), (1.35, 0.22, 0.035), patch_rot)


def roof_left(bm):
    dummy = bmesh.new()
    roof_slopes(bm, dummy)
    dummy.free()


def roof_right(bm):
    dummy = bmesh.new()
    roof_slopes(dummy, bm)
    dummy.free()


def banner_cloth(bm):
    rng = random.Random(SEED + 5)
    xs = spaced(-0.74, 0.74, 13)
    y = -HALF_DEPTH - 0.11
    columns = []
    for x in xs:
        fold = 0.022 * math.sin(x * 7.5)
        bottom = torn(rng, 2.24, 0.10)
        columns.append([(x, y + fold, bottom + (2.98 - bottom) * t) for t in spaced(0.0, 1.0, 5)])
    add_sheet(bm, [list(row) for row in zip(*columns)])


def banner_cross(bm):
    cx, cy, cz = 0.0, -HALF_DEPTH - 0.145, 2.66
    span = 0.46
    bar = 0.15
    depth = 0.022
    add_box(bm, (cx - bar / 2, cy - depth / 2, cz - span / 2), (cx + bar / 2, cy + depth / 2, cz + span / 2))
    add_box(bm, (cx - span / 2, cy - depth / 2, cz - bar / 2), (cx + span / 2, cy + depth / 2, cz + bar / 2))


def crates_body(bm):
    for low, high in CRATE_SPECS:
        add_box(bm, low + Vector((0.02, 0.02, 0.0)), high - Vector((0.02, 0.02, 0.0)))


def crates_trim(bm):
    for low, high in CRATE_SPECS:
        rail = 0.055
        add_box(bm, low, Vector((high.x, high.y, low.z + rail)))
        add_box(bm, Vector((low.x, low.y, high.z - rail)), high)
        for x in (low.x, high.x - rail):
            for y in (low.y, high.y - rail):
                add_box(bm, (x, y, low.z), (x + rail, y + rail, high.z))
        for face_y in (low.y + 0.015, high.y - 0.015):
            add_bar(bm, (low.x + rail, face_y, low.z + rail), (high.x - rail, face_y, high.z - rail), 0.045)
            add_bar(bm, (high.x - rail, face_y, low.z + rail), (low.x + rail, face_y, high.z - rail), 0.045)


def crates_iron(bm):
    for low, high in CRATE_SPECS:
        for x in (low.x + 0.02, high.x - 0.02):
            for y in (low.y - 0.005, high.y + 0.005):
                for z in (low.z + 0.03, high.z - 0.03):
                    add_box(bm, (x - 0.025, y - 0.012, z - 0.025), (x + 0.025, y + 0.012, z + 0.025))


def barrel(center, radius, height):
    def build(bm):
        add_cylinder(bm, center, radius, radius, height, 12)

    return build


def add_lying_sack(sack_bm, rope_bm, center, yaw):
    center = Vector(center)
    rot = Euler((0.0, 0.0, yaw), "XYZ").to_matrix().to_4x4()
    body = Matrix.Translation(center) @ rot @ Matrix.Diagonal((0.36, 0.23, 0.145, 1.0))
    bmesh.ops.create_uvsphere(sack_bm, u_segments=8, v_segments=5, radius=1.0, matrix=body)
    neck_dir = rot @ Vector((1.0, 0.0, 0.0))
    neck_rot = neck_dir.to_track_quat("Z", "Y").to_matrix().to_4x4()
    add_cylinder(sack_bm, center + neck_dir * 0.30, 0.08, 0.11, 0.10, 7, neck_rot)
    add_cylinder(rope_bm, center + neck_dir * 0.29, 0.095, 0.095, 0.035, 7, neck_rot)


def add_standing_sack(sack_bm, rope_bm, base, yaw):
    base = Vector(base)
    add_sphere(sack_bm, base + Vector((0.0, 0.0, 0.21)), 0.23, 8, 6, 0.90)
    add_cylinder(sack_bm, base + Vector((0.0, 0.0, 0.38)), 0.088, 0.135, 0.12, 7)
    add_cylinder(rope_bm, base + Vector((0.0, 0.0, 0.37)), 0.102, 0.102, 0.04, 7)


def sacks_cloth(bm):
    dummy = bmesh.new()
    for center, yaw in LYING_SACK_SPECS:
        add_lying_sack(bm, dummy, center, yaw)
    for base, yaw in STANDING_SACK_SPECS:
        add_standing_sack(bm, dummy, base, yaw)
    dummy.free()


def sacks_ropes(bm):
    dummy = bmesh.new()
    for center, yaw in LYING_SACK_SPECS:
        add_lying_sack(dummy, bm, center, yaw)
    for base, yaw in STANDING_SACK_SPECS:
        add_standing_sack(dummy, bm, base, yaw)
    dummy.free()


def wheel_wood(bm):
    tilt = Euler((-0.30, 0.0, 0.10), "XYZ").to_matrix().to_4x4()
    hub_rot = tilt @ Euler((math.pi / 2, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
    add_cylinder(bm, WHEEL_CENTER - (hub_rot @ Vector((0.0, 0.0, 0.065))), 0.095, 0.095, 0.13, 8, hub_rot)
    segments = 12
    for index in range(segments):
        a0 = 2 * math.pi * index / segments
        a1 = 2 * math.pi * (index + 1) / segments
        p0 = WHEEL_CENTER + (tilt @ Vector((WHEEL_RADIUS * math.cos(a0), 0.0, WHEEL_RADIUS * math.sin(a0))))
        p1 = WHEEL_CENTER + (tilt @ Vector((WHEEL_RADIUS * math.cos(a1), 0.0, WHEEL_RADIUS * math.sin(a1))))
        add_bar(bm, p0, p1, 0.064)
    for index in range(8):
        angle = 2 * math.pi * index / 8
        rim = WHEEL_CENTER + (tilt @ Vector(((WHEEL_RADIUS - 0.02) * math.cos(angle), 0.0, (WHEEL_RADIUS - 0.02) * math.sin(angle))))
        add_bar(bm, WHEEL_CENTER, rim, 0.038)


def wheel_iron(bm):
    tilt = Euler((-0.30, 0.0, 0.10), "XYZ").to_matrix().to_4x4()
    segments = 12
    r = WHEEL_RADIUS + 0.032
    for index in range(segments):
        a0 = 2 * math.pi * index / segments
        a1 = 2 * math.pi * (index + 1) / segments
        p0 = WHEEL_CENTER + (tilt @ Vector((r * math.cos(a0), 0.0, r * math.sin(a0))))
        p1 = WHEEL_CENTER + (tilt @ Vector((r * math.cos(a1), 0.0, r * math.sin(a1))))
        add_bar(bm, p0, p1, 0.026)


def lantern_iron(bm):
    x, y, z = LANTERN_POS
    add_bar(bm, (x, y, z + 0.27), (x, y, EAVE_Z - 0.08), 0.018)
    add_box(bm, (x - 0.085, y - 0.085, z), (x + 0.085, y + 0.085, z + 0.032))
    for sx in (-1, 1):
        for sy in (-1, 1):
            add_bar(bm, (x + sx * 0.062, y + sy * 0.062, z + 0.028), (x + sx * 0.052, y + sy * 0.052, z + 0.20), 0.016)
    add_cylinder(bm, (x, y, z + 0.19), 0.10, 0.038, 0.06, 6)
    add_cylinder(bm, (x, y, z + 0.25), 0.038, 0.020, 0.032, 6)


def lantern_flame(bm):
    x, y, z = LANTERN_POS
    add_cylinder(bm, (x, y, z + 0.032), 0.045, 0.038, 0.14, 6)
    add_sphere(bm, (x, y, z + 0.105), 0.035, 6, 4, 1.3)


def build_storehouse():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    wall, wood, planks, roof, barrel_tex, sack, banner, red = (
        texture_material(name, TEXTURES)
        for name in (
            "storehouse_wall",
            "storehouse_wood",
            "storehouse_planks",
            "storehouse_roof",
            "storehouse_barrel",
            "storehouse_sack",
            "storehouse_banner",
            "storehouse_red",
        )
    )
    iron = color_material("storehouse_iron", IRON_COLOR)
    rope = color_material("storehouse_rope", ROPE_COLOR)
    flame = color_material("storehouse_flame", FLAME_COLOR, FLAME_COLOR, 5.0)

    piece("storehouse_floor", floor_deck, [planks])
    piece("storehouse_frame", frame, [wood])
    piece("storehouse_walls", walls, [wall])
    piece("storehouse_roof", roof_left, [roof])
    piece("storehouse_roof_right", roof_right, [roof])
    piece("storehouse_right_rafters", right_rafters, [wood])
    piece("storehouse_banner", banner_cloth, [banner])
    piece("storehouse_cross", banner_cross, [red])
    piece("storehouse_crates_body", crates_body, [planks])
    piece("storehouse_crates_trim", crates_trim, [wood])
    piece("storehouse_crates_iron", crates_iron, [iron])
    for name, center, radius, height in BARREL_SPECS:
        piece(
            f"storehouse_barrel_{name}",
            barrel(center, radius, height),
            [barrel_tex, wood],
            cylinder_uvs(center, height, 3.0, TILE_METERS["storehouse_wood"]),
        )
    piece("storehouse_sacks", sacks_cloth, [sack])
    piece("storehouse_sack_ropes", sacks_ropes, [rope])
    piece("storehouse_wheel_wood", wheel_wood, [wood])
    piece("storehouse_wheel_iron", wheel_iron, [iron])
    piece("storehouse_lantern_iron", lantern_iron, [iron])
    piece("storehouse_lantern_flame", lantern_flame, [flame])
    return collection


STOREHOUSE_CLOSE_UPS = {
    "wheel_lantern": ((-1.55, -4.40, 1.25), (-1.55, -1.35, 1.12)),
    "banner": ((0.0, -3.50, 2.70), (0.0, -HALF_DEPTH, 2.62)),
    "sacks_crates": ((1.55, -3.20, 0.95), (1.45, -1.00, 0.55)),
    "side_supplies": ((5.60, -0.60, 1.25), (2.95, 0.0, 0.65)),
}

run(build_storehouse, "storehouse", (0.45, 0.15, 1.70), 7.6, STOREHOUSE_CLOSE_UPS)
