import importlib
import math
import random
import sys
from pathlib import Path

from mathutils import Euler, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder

importlib.reload(prop_builder)
from prop_builder import (
    add_bar,
    add_box,
    add_cylinder,
    add_rotated_box,
    add_sphere,
    color_material,
    cylinder_uvs,
    fresh_collection,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "Models/well/textures"
COLLECTION_NAME = "Well"
SEED = 79

WELL_INNER_R = 0.62
WELL_OUTER_R = 0.88
WELL_WALL_Z = 0.82
RIM_INNER_R = 0.60
RIM_OUTER_R = 0.94
RIM_TOP_Z = 0.96

POST_X = 0.86
POST_SIZE = 0.16
EAVE_Z = 2.14
RIDGE_Z = 2.74
ROOF_HALF_Y = 1.02
ROOF_HALF_X = 1.22
ROOF_SLOPE = math.atan2(RIDGE_Z - EAVE_Z, ROOF_HALF_Y)

WINDLASS_Z = 1.66
BUCKET_Z = 0.94
BUCKET_HEIGHT = 0.28
BUCKET_BOT_R = 0.155
BUCKET_TOP_R = 0.195
BAIL_TOP_Z = 1.44

TILE_METERS = {
    "well_stone": 0.95,
    "well_roof": 0.95,
    "well_wood": 0.65,
}
IRON_COLOR = (0.025, 0.024, 0.024, 1.0)
ROPE_COLOR = (0.13, 0.085, 0.045, 1.0)
WATER_COLOR = (0.03, 0.05, 0.06, 1.0)
BUCKET_INSIDE_COLOR = (0.05, 0.04, 0.03, 1.0)


def add_hollow_ring(bm, inner_r, outer_r, z_bot, z_top, segments=12):
    add_hollow_taper(bm, inner_r, inner_r, outer_r, outer_r, z_bot, z_top, segments)


def add_hollow_taper(bm, in_bot_r, in_top_r, out_bot_r, out_top_r, z_bot, z_top, segments=12):
    in_bot, in_top, out_bot, out_top = [], [], [], []
    for index in range(segments):
        angle = 2 * math.pi * index / segments
        ca, sa = math.cos(angle), math.sin(angle)
        in_bot.append(bm.verts.new((in_bot_r * ca, in_bot_r * sa, z_bot)))
        in_top.append(bm.verts.new((in_top_r * ca, in_top_r * sa, z_top)))
        out_bot.append(bm.verts.new((out_bot_r * ca, out_bot_r * sa, z_bot)))
        out_top.append(bm.verts.new((out_top_r * ca, out_top_r * sa, z_top)))
    for index in range(segments):
        nxt = (index + 1) % segments
        bm.faces.new([out_bot[index], out_bot[nxt], out_top[nxt], out_top[index]])
        bm.faces.new([in_bot[nxt], in_bot[index], in_top[index], in_top[nxt]])
        bm.faces.new([in_top[index], out_top[index], out_top[nxt], in_top[nxt]])
        bm.faces.new([out_bot[index], in_bot[index], in_bot[nxt], out_bot[nxt]])


def stone_curb(bm):
    add_hollow_ring(bm, WELL_INNER_R, WELL_OUTER_R, 0.0, WELL_WALL_Z, 12)
    add_hollow_ring(bm, RIM_INNER_R, RIM_OUTER_R, WELL_WALL_Z, RIM_TOP_Z, 12)
    rng = random.Random(SEED)
    for index in range(16):
        angle = 2 * math.pi * index / 16 + rng.uniform(-0.12, 0.12)
        dist = WELL_OUTER_R + rng.uniform(0.05, 0.15)
        size = rng.uniform(0.09, 0.15)
        squash = rng.uniform(0.52, 0.70)
        add_sphere(bm, (dist * math.cos(angle), dist * math.sin(angle), size * squash * 0.85), size, 6, 4, squash)


def well_water(bm):
    add_cylinder(bm, (0.0, 0.0, 0.24), WELL_INNER_R + 0.02, WELL_INNER_R + 0.02, 0.04, 12)


def timber_frame(bm):
    half = POST_SIZE / 2
    for side in (-1, 1):
        px = side * POST_X
        add_box(bm, (px - half, -half, 0.0), (px + half, half, RIDGE_Z - 0.02))
        add_box(bm, (px - 0.055, -ROOF_HALF_Y + 0.06, EAVE_Z - 0.10), (px + 0.055, ROOF_HALF_Y - 0.06, EAVE_Z + 0.02))
        for sy in (-1, 1):
            add_bar(bm, (px, 0.0, 1.54), (px, sy * 0.56, EAVE_Z - 0.04), 0.095)
    for x in (-POST_X, 0.0, POST_X):
        for sy in (-1, 1):
            add_bar(bm, (x, 0.0, RIDGE_Z - 0.06), (x, sy * (ROOF_HALF_Y + 0.04), EAVE_Z - 0.06), 0.09)
    for sy in (-1, 1):
        add_box(bm, (-ROOF_HALF_X + 0.04, sy * (ROOF_HALF_Y - 0.06) - 0.045, EAVE_Z - 0.10), (ROOF_HALF_X - 0.04, sy * (ROOF_HALF_Y - 0.06) + 0.045, EAVE_Z))
    add_box(bm, (-ROOF_HALF_X - 0.02, -0.055, RIDGE_Z - 0.12), (ROOF_HALF_X + 0.02, 0.055, RIDGE_Z))
    rot_x = Euler((0.0, math.pi / 2, 0.0), "XYZ").to_matrix().to_4x4()
    add_cylinder(bm, (-POST_X - 0.04, 0.0, WINDLASS_Z), 0.082, 0.082, 2 * POST_X + 0.18, 8, rot_x)
    add_cylinder(bm, (POST_X + 0.22, 0.0, WINDLASS_Z - 0.26), 0.032, 0.026, 0.26, 7, rot_x)


def roof_planks(bm):
    rng = random.Random(SEED + 6)
    board_count = 12
    board_w = (2 * ROOF_HALF_X) / board_count
    slope_len = math.hypot(ROOF_HALF_Y + 0.08, RIDGE_Z - EAVE_Z) + 0.08
    mid_y = (ROOF_HALF_Y + 0.06) / 2
    mid_z = (RIDGE_Z + EAVE_Z) / 2 + 0.02
    front_holes = {3, 8}
    back_holes = {9}
    for sy in (-1, 1):
        rot = Euler((-sy * ROOF_SLOPE, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
        holes = front_holes if sy < 0 else back_holes
        for index in range(board_count):
            x = -ROOF_HALF_X + (index + 0.5) * board_w
            jz = rng.uniform(-0.012, 0.018)
            jl = rng.uniform(-0.07, 0.07)
            if index in holes:
                top_c = Vector((x, sy * mid_y * 0.42, mid_z + (RIDGE_Z - mid_z) * 0.56 + jz))
                bot_c = Vector((x, sy * mid_y * 1.62, mid_z - (mid_z - EAVE_Z) * 0.60 + jz))
                add_rotated_box(bm, top_c, (board_w + 0.002, slope_len * 0.34, 0.042), rot)
                add_rotated_box(bm, bot_c, (board_w + 0.002, slope_len * 0.30, 0.042), rot)
            else:
                add_rotated_box(bm, (x, sy * mid_y, mid_z + jz), (board_w + 0.004, slope_len + jl, 0.045), rot)
    add_box(bm, (-ROOF_HALF_X - 0.03, -0.09, RIDGE_Z + 0.01), (ROOF_HALF_X + 0.03, 0.09, RIDGE_Z + 0.08))
    back_rot = Euler((-ROOF_SLOPE, 0.0, 0.0), "XYZ").to_matrix().to_4x4()
    for frac in (0.36, 0.64):
        py = ROOF_HALF_Y * frac
        pz = RIDGE_Z - (RIDGE_Z - EAVE_Z) * frac + 0.065
        add_rotated_box(bm, (0.28, py, pz), (0.95, 0.16, 0.032), back_rot)


def rope_coil(bm):
    for index in range(8):
        x = -0.20 + index * 0.053
        rad = 0.114 + 0.009 * math.sin(index * 1.6)
        tilt = Euler((0.08 * math.cos(index), math.pi / 2 + 0.06 * math.sin(index), 0.0), "XYZ").to_matrix().to_4x4()
        add_cylinder(bm, (x, 0.0, WINDLASS_Z), rad, rad, 0.056, 10, tilt)
    add_bar(bm, (0.0, 0.0, WINDLASS_Z - 0.06), (0.0, 0.0, BAIL_TOP_Z - 0.01), 0.030)


def iron_hardware(bm):
    rot_x = Euler((0.0, math.pi / 2, 0.0), "XYZ").to_matrix().to_4x4()
    for side in (-1, 1):
        px = side * POST_X
        add_cylinder(bm, (px - 0.10, 0.0, WINDLASS_Z), 0.11, 0.11, 0.20, 8, rot_x)
        for y in (-0.65, 0.0, 0.65):
            add_box(bm, (px - 0.09, y - 0.025, EAVE_Z - 0.065), (px + 0.09, y + 0.025, EAVE_Z - 0.015))
    add_bar(bm, (POST_X + 0.14, 0.0, WINDLASS_Z), (POST_X + 0.22, 0.0, WINDLASS_Z), 0.055)
    add_bar(bm, (POST_X + 0.20, 0.0, WINDLASS_Z + 0.02), (POST_X + 0.20, 0.0, WINDLASS_Z - 0.28), 0.048)
    segments = 10
    prev = None
    for index in range(segments + 1):
        angle = math.pi * index / segments
        x = (BUCKET_TOP_R + 0.012) * math.cos(angle)
        z = BUCKET_Z + BUCKET_HEIGHT - 0.02 + (BAIL_TOP_Z - (BUCKET_Z + BUCKET_HEIGHT - 0.02)) * math.sin(angle)
        point = Vector((x, 0.0, z))
        if prev is not None:
            add_bar(bm, prev, point, 0.018)
        prev = point


def bucket_body(bm):
    add_hollow_taper(bm, BUCKET_BOT_R - 0.022, BUCKET_TOP_R - 0.022, BUCKET_BOT_R, BUCKET_TOP_R, BUCKET_Z, BUCKET_Z + BUCKET_HEIGHT, 12)


def bucket_inside(bm):
    add_cylinder(bm, (0.0, 0.0, BUCKET_Z + 0.02), BUCKET_BOT_R - 0.015, BUCKET_BOT_R - 0.015, 0.02, 12)
    add_cylinder(bm, (0.0, 0.0, BUCKET_Z + BUCKET_HEIGHT - 0.07), BUCKET_TOP_R - 0.026, BUCKET_TOP_R - 0.026, 0.015, 12)


def build_well():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    stone, roof, wood, bucket_tex = (
        texture_material(name, TEXTURES) for name in ("well_stone", "well_roof", "well_wood", "well_bucket")
    )
    iron = color_material("well_iron", IRON_COLOR)
    rope = color_material("well_rope", ROPE_COLOR)
    water = color_material("well_water", WATER_COLOR)
    inside = color_material("well_bucket_inside", BUCKET_INSIDE_COLOR)

    piece("well_stone_curb", stone_curb, [stone])
    piece("well_water", well_water, [water])
    piece("well_frame", timber_frame, [wood])
    piece("well_roof", roof_planks, [roof])
    piece("well_rope", rope_coil, [rope])
    piece("well_iron", iron_hardware, [iron])
    piece(
        "well_bucket",
        bucket_body,
        [bucket_tex, wood],
        cylinder_uvs((0.0, 0.0, BUCKET_Z), BUCKET_HEIGHT, 3.0, TILE_METERS["well_wood"]),
    )
    piece("well_bucket_inside", bucket_inside, [inside])
    return collection


WELL_CLOSE_UPS = {
    "windlass_bucket": ((0.0, -2.05, 1.55), (0.0, 0.0, 1.32)),
    "crank": ((1.45, -1.65, 1.65), (0.95, 0.0, 1.52)),
    "roof_holes": ((0.45, -2.35, 2.55), (0.0, -0.35, 2.38)),
    "curb_inside": ((1.35, -1.55, 1.65), (0.0, 0.0, 0.72)),
}

run(build_well, "well", (0.05, 0.0, 1.40), 4.6, WELL_CLOSE_UPS)
