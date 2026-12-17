import importlib
import math
import random
import sys

import bpy
from pathlib import Path

from mathutils import Euler, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder

importlib.reload(prop_builder)
from prop_builder import (
    add_bar,
    add_cylinder,
    add_rotated_box,
    add_sphere,
    color_material,
    fresh_collection,
    fresh_node_material,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "Models/bonfire/textures"
COLLECTION_NAME = "Bonfire"
SEED = 41

RING_RADIUS = 0.86
STONE_COUNT = 14
TRIPOD_BASE_RADIUS = 0.90
APEX_Z = 1.92
POLE_EXTEND = 0.26
CAULDRON_Z = 0.89
CAULDRON_RADIUS = 0.27
RIM_Z = 1.09
BAIL_TOP_Z = 1.39

TILE_METERS = {
    "bonfire_stone": 0.45,
    "bonfire_wood": 0.45,
    "bonfire_charred": 0.40,
    "bonfire_iron": 0.50,
}
ROPE_COLOR = (0.34, 0.24, 0.14, 1.0)
ASH_COLOR = (0.09, 0.07, 0.06, 1.0)
POT_INSIDE_COLOR = (0.04, 0.04, 0.04, 1.0)
STEW_COLOR = (0.78, 0.50, 0.24, 1.0)
LOG_CRACKS_FROM = 0.5
LOG_CRACKS_GLOW = 3.0
EMBER_COLOR = (0.95, 0.28, 0.04, 1.0)
FLAME_OUTER_COLOR = (1.0, 0.36, 0.05, 1.0)
FLAME_INNER_COLOR = (1.0, 0.78, 0.20, 1.0)


def stone_ring(bm):
    rng = random.Random(SEED)
    for index in range(STONE_COUNT):
        angle = 2 * math.pi * index / STONE_COUNT + rng.uniform(-0.08, 0.08)
        radius = RING_RADIUS + rng.uniform(-0.05, 0.06)
        size = rng.uniform(0.20, 0.27)
        squash = rng.uniform(0.65, 0.85)
        cx = radius * math.cos(angle)
        cy = radius * math.sin(angle)
        add_sphere(bm, (cx, cy, size * squash * 0.52), size, 7, 4, squash)
        if index % 2 == 0:
            sub_angle = angle + math.pi / STONE_COUNT
            sub_r = RING_RADIUS + rng.uniform(0.02, 0.09)
            sx = sub_r * math.cos(sub_angle)
            sy = sub_r * math.sin(sub_angle)
            sub_s = rng.uniform(0.13, 0.17)
            add_sphere(bm, (sx, sy, sub_s * 0.45), sub_s, 6, 4, 0.7)


def ash_bed(bm):
    add_cylinder(bm, (0.0, 0.0, 0.0), RING_RADIUS - 0.08, RING_RADIUS - 0.18, 0.09, 12)


def embers(bm):
    rng = random.Random(SEED + 2)
    for _ in range(68):
        angle = rng.uniform(0.0, 2 * math.pi)
        dist = rng.uniform(0.03, RING_RADIUS - 0.18)
        size = rng.uniform(0.04, 0.075)
        x = dist * math.cos(angle)
        y = dist * math.sin(angle)
        z = 0.075 + 0.045 * (1.0 - dist / RING_RADIUS)
        add_sphere(bm, (x, y, z), size, 6, 4, 0.55)


def firewood_logs():
    rng = random.Random(SEED + 4)
    for index in range(7):
        angle = 2 * math.pi * index / 7 + rng.uniform(-0.14, 0.14)
        outer_r = rng.uniform(0.56, 0.68)
        inner_r = rng.uniform(0.04, 0.14)
        start = Vector((outer_r * math.cos(angle), outer_r * math.sin(angle), rng.uniform(0.08, 0.14)))
        end = Vector((inner_r * math.cos(angle + 0.35), inner_r * math.sin(angle + 0.35), rng.uniform(0.38, 0.50)))
        rad = rng.uniform(0.055, 0.075)
        yield start, end, rad


def log_split(start, end):
    return start + (end - start) * LOG_CRACKS_FROM


def firewood(bm):
    for start, end, rad in firewood_logs():
        split = log_split(start, end)
        direction = split - start
        rot = direction.to_track_quat("Z", "Y").to_matrix().to_4x4()
        middle_rad = rad + (rad * 0.88 - rad) * LOG_CRACKS_FROM
        add_cylinder(bm, start, rad, middle_rad, direction.length, 7, rot)


def cracked_log_ends(bm):
    for start, end, rad in firewood_logs():
        split = log_split(start, end)
        direction = end - split
        rot = direction.to_track_quat("Z", "Y").to_matrix().to_4x4()
        middle_rad = rad + (rad * 0.88 - rad) * LOG_CRACKS_FROM
        add_cylinder(bm, split, middle_rad, rad * 0.88, direction.length, 7, rot)


def cracked_log_uvs(bm):
    logs = []
    for start, end, rad in firewood_logs():
        split = log_split(start, end)
        axis = (end - split).normalized()
        side = axis.cross(Vector((0.0, 0.0, 1.0))).normalized()
        up = side.cross(axis)
        logs.append((split, end, axis, side, up))
    layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        center = face.calc_center_median()
        split, end, axis, side, up = min(
            logs, key=lambda log: ((center - log[0]) - log[2] * (center - log[0]).dot(log[2])).length
        )
        length = (end - split).length
        coords = []
        for loop in face.loops:
            offset = loop.vert.co - split
            along = max(0.0, min(1.0, offset.dot(axis) / length))
            around = (math.atan2(offset.dot(up), offset.dot(side)) / (2 * math.pi)) % 1.0
            coords.append([around, along])
        arounds = [coord[0] for coord in coords]
        if max(arounds) - min(arounds) > 0.5:
            for coord in coords:
                if coord[0] < 0.5:
                    coord[0] += 1.0
        for loop, coord in zip(face.loops, coords):
            loop[layer].uv = (coord[0], coord[1])


def cracked_log_material():
    material, shader = fresh_node_material("bonfire_log_cracks")
    nodes = material.node_tree.nodes
    links = material.node_tree.links
    color = nodes.new("ShaderNodeTexImage")
    color.image = bpy.data.images.load(str(TEXTURES / "bonfire_log_cracks.png"), check_existing=True)
    color.interpolation = "Closest"
    glow = nodes.new("ShaderNodeTexImage")
    glow.image = bpy.data.images.load(str(TEXTURES / "bonfire_log_cracks_glow.png"), check_existing=True)
    glow.interpolation = "Closest"
    links.new(color.outputs["Color"], shader.inputs["Base Color"])
    links.new(glow.outputs["Color"], shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = LOG_CRACKS_GLOW
    return material


def flames(inner):
    def build(bm):
        rng = random.Random(SEED + (12 if inner else 8))
        count = 5 if inner else 10
        for index in range(count):
            angle = 2 * math.pi * index / count + rng.uniform(-0.25, 0.25)
            dist = rng.uniform(0.0, 0.12 if inner else 0.26)
            base_z = rng.uniform(0.14, 0.22)
            height = rng.uniform(0.28, 0.42) if inner else rng.uniform(0.34, 0.52)
            rad = rng.uniform(0.045, 0.07) if inner else rng.uniform(0.06, 0.095)
            tilt = Euler((rng.uniform(-0.22, 0.22), rng.uniform(-0.22, 0.22), angle), "XYZ").to_matrix().to_4x4()
            add_cylinder(bm, (dist * math.cos(angle), dist * math.sin(angle), base_z), rad, 0.005, height, 5, tilt)

    return build


def tripod(bm):
    rng = random.Random(SEED + 16)
    angles = (-2.52, -0.62, math.pi / 2)
    apex = Vector((0.0, 0.0, APEX_Z))
    for index, angle in enumerate(angles):
        base = Vector((TRIPOD_BASE_RADIUS * math.cos(angle), TRIPOD_BASE_RADIUS * math.sin(angle), -0.02))
        offset_apex = apex + Vector((0.045 * math.cos(angle + 1.2), 0.045 * math.sin(angle + 1.2), 0.0))
        direction = (offset_apex - base).normalized()
        top = offset_apex + direction * POLE_EXTEND
        length = (top - base).length
        rot = (top - base).to_track_quat("Z", "Y").to_matrix().to_4x4()
        add_cylinder(bm, base, 0.052, 0.038, length, 6, rot)
        for frac in (0.35, 0.68):
            knot_base = base + direction * (length * frac)
            out = Vector((math.cos(angle), math.sin(angle), 0.4)).normalized()
            add_bar(bm, knot_base, knot_base + out * rng.uniform(0.05, 0.08), 0.024)


def rope_lashing(bm):
    for step, z in enumerate((1.83, 1.875, 1.92, 1.965)):
        rad = 0.095 + 0.008 * math.sin(step * 1.4)
        tilt = Euler((0.08 * math.cos(step), 0.08 * math.sin(step), step * 0.5), "XYZ").to_matrix().to_4x4()
        add_cylinder(bm, (0.0, 0.0, z), rad, rad, 0.042, 8, tilt)
    add_bar(bm, (-0.07, -0.04, 1.84), (-0.13, -0.07, 1.72), 0.022)
    add_bar(bm, (-0.13, -0.07, 1.72), (-0.14, -0.08, 1.62), 0.020)


def cauldron_and_chain(bm):
    add_sphere(bm, (0.0, 0.0, CAULDRON_Z), CAULDRON_RADIUS, 12, 8, 0.82)
    add_cylinder(bm, (0.0, 0.0, 1.01), 0.23, 0.22, 0.07, 12)
    add_cylinder(bm, (0.0, 0.0, 1.07), 0.255, 0.255, 0.04, 12)
    for side in (-1, 1):
        add_bar(bm, (side * 0.24, 0.0, 1.05), (side * 0.29, 0.0, 1.07), 0.024)
        add_bar(bm, (side * 0.29, 0.0, 1.07), (side * 0.28, 0.0, 1.02), 0.022)
    segments = 10
    prev = None
    for index in range(segments + 1):
        angle = math.pi * index / segments
        x = 0.275 * math.cos(angle)
        z = 1.06 + (BAIL_TOP_Z - 1.06) * math.sin(angle)
        point = Vector((x, 0.0, z))
        if prev is not None:
            add_bar(bm, prev, point, 0.022)
        prev = point
    link_zs = (1.42, 1.51, 1.60, 1.69, 1.78)
    for index, z in enumerate(link_zs):
        yaw = 0.0 if index % 2 == 0 else math.pi / 2
        rot = Euler((0.0, 0.0, yaw), "XYZ").to_matrix().to_4x4()
        w = 0.032
        h = 0.062
        t = 0.015
        for side in (-1, 1):
            offset = rot @ Vector((side * w, 0.0, 0.0))
            add_rotated_box(bm, Vector((0.0, 0.0, z)) + offset, (t, t, h), rot)
        for end in (-1, 1):
            add_rotated_box(bm, Vector((0.0, 0.0, z + end * h / 2)), (w * 2 + t, t, t), rot)


def cauldron_inside(bm):
    add_cylinder(bm, (0.0, 0.0, 1.092), 0.215, 0.215, 0.022, 12)


def stew(bm):
    add_cylinder(bm, (0.0, 0.0, 1.094), 0.19, 0.19, 0.024, 12)


def build_bonfire():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    stone, wood, charred, iron = (
        texture_material(name, TEXTURES)
        for name in ("bonfire_stone", "bonfire_wood", "bonfire_charred", "bonfire_iron")
    )
    piece("bonfire_stones", stone_ring, [stone])
    piece("bonfire_ash", ash_bed, [color_material("bonfire_ash", ASH_COLOR)])
    piece("bonfire_embers", embers, [color_material("bonfire_embers", EMBER_COLOR, EMBER_COLOR, 4.5)])
    piece("bonfire_firewood", firewood, [charred])
    piece("bonfire_log_cracks", cracked_log_ends, [cracked_log_material()], cracked_log_uvs)
    piece("bonfire_flame_outer", flames(False), [color_material("bonfire_flame_outer", FLAME_OUTER_COLOR, FLAME_OUTER_COLOR, 4.0)])
    piece("bonfire_flame_inner", flames(True), [color_material("bonfire_flame_inner", FLAME_INNER_COLOR, FLAME_INNER_COLOR, 6.0)])
    piece("bonfire_tripod", tripod, [wood])
    piece("bonfire_rope", rope_lashing, [color_material("bonfire_rope", ROPE_COLOR)])
    piece("bonfire_cauldron", cauldron_and_chain, [iron])
    piece("bonfire_cauldron_inside", cauldron_inside, [color_material("bonfire_pot_inside", POT_INSIDE_COLOR)])
    piece("bonfire_stew", stew, [color_material("bonfire_stew", STEW_COLOR)])
    return collection


BONFIRE_CLOSE_UPS = {
    "cauldron": ((0.0, -1.1, 1.75), (0.0, 0.0, 1.02)),
    "lashing": ((0.45, -1.10, 1.95), (0.0, 0.0, 1.82)),
    "fire_bed": ((0.55, -1.45, 0.65), (0.0, 0.0, 0.28)),
}

run(build_bonfire, "bonfire", (0.0, 0.0, 1.10), 3.6, BONFIRE_CLOSE_UPS)
