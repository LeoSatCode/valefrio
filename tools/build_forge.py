import importlib
import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder

importlib.reload(prop_builder)
from held_weapons import SWORD_MATERIAL, append_weapons, bounds, sword_grip
from prop_builder import (
    add_bar,
    add_box,
    add_cylinder,
    add_frustum,
    add_prism,
    add_rotated_box,
    color_material,
    cylinder_uvs,
    fresh_collection,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "Models/forge/textures"
COLLECTION_NAME = "Forge"
SEED = 7

HALF_WIDTH = 2.0
HALF_DEPTH = 0.95
POST_SIZE = 0.14
FRONT_TOP = 2.1
BACK_TOP = 2.7
POST_XS = (-HALF_WIDTH, 0.35, HALF_WIDTH)
ROOF_SLOPE = math.atan2(BACK_TOP - FRONT_TOP, 2.0 * HALF_DEPTH)
ROOF_TOP_AT_CENTER = 2.62
BOARD_WIDTH = 0.28
BOARD_THICKNESS = 0.04
BOARD_LENGTH = 2.45

FURNACE_LOW = Vector((-1.3, 0.0, 0.0))
FURNACE_HIGH = Vector((0.0, 0.85, 0.95))
BELLOWS_STAND_LOW = Vector((-1.92, FURNACE_LOW.y, 0.0))
BELLOWS_STAND_HIGH = Vector((FURNACE_LOW.x + 0.02, 0.72, 0.68))
HOOD_TOP = 1.6
HEARTH_CENTER_X = (FURNACE_LOW.x + FURNACE_HIGH.x) / 2
HEARTH_RADIUS = 0.2
HEARTH_SILL = 0.34
HEARTH_SPRING = 0.52
ARCH_STONES = 7
ARCH_STONE_DEPTH = 0.12
CHIMNEY_LOW = Vector((-0.9, 0.25, HOOD_TOP))
CHIMNEY_HIGH = Vector((-0.4, 0.75, 3.35))
CHIMNEY_GAP = (0.18, 0.82)

BELLOWS_NOZZLE = Vector((FURNACE_LOW.x - 0.1, 0.3, 0.72))
BELLOWS_LENGTH = 0.56
BELLOWS_WIDTH = 0.52
BELLOWS_NECK = 0.12
BELLOWS_ROUND_STEPS = 8
BELLOWS_TILT_DEGREES = 24.0
BELLOWS_OPENING_DEGREES = 14.0
BELLOWS_BOARD_THICKNESS = 0.035
BELLOWS_HANDLE = 0.16
BELLOWS_PLEATS = 3
BELLOWS_PLEAT_DEPTH = 0.07

STUMP_CENTER = Vector((0.75, -0.25, 0.0))
STUMP_RADIUS = 0.24
STUMP_HEIGHT = 0.55
BARREL_CENTER = Vector((1.55, -0.25, 0.0))
BARREL_RADIUS = 0.3
BARREL_HEIGHT = 0.75
RACK_Y = -HALF_DEPTH + 0.04
RACK_Z = 1.77
TONG_XS = (0.02, 0.24)
HAMMER_XS = (0.72, 1.02)
HAMMER_HANDLES = (0.42, 0.36)
RASP_X = 1.32

FORGE_CLOSE_UPS = {
    "bellows": ((-2.6, -1.8, 1.4), (-1.6, 0.3, 0.9)),
    "tools": ((0.6, -3.2, 1.6), (0.65, -0.9, 1.6)),
    "hearth": ((-0.3, -2.2, 0.8), (-0.65, 0.0, 0.55)),
}
TILE_METERS = {
    "forge_stone": 0.6,
    "forge_post": 0.45,
    "forge_planks": 0.9,
    "forge_canvas": 1.1,
    "forge_iron": 0.35,
    "forge_leather": 0.45,
    "forge_barrel": 1.0,
}
EMBER_COLOR = (1.0, 0.32, 0.05, 1.0)
EMBER_STRENGTH = 4.0
SOOT_COLOR = (0.09, 0.035, 0.02, 1.0)
SOOT_GLOW = 0.35


def roof_top(y):
    return ROOF_TOP_AT_CENTER + y * math.tan(ROOF_SLOPE)


def frame(bm):
    rng = random.Random(SEED)
    half = POST_SIZE / 2
    for x in POST_XS:
        add_box(bm, (x - half, -HALF_DEPTH - half, 0), (x + half, -HALF_DEPTH + half, FRONT_TOP))
        add_box(bm, (x - half, HALF_DEPTH - half, 0), (x + half, HALF_DEPTH + half, BACK_TOP))
    add_box(bm, (-HALF_WIDTH - 0.12, -HALF_DEPTH - 0.08, FRONT_TOP - 0.1), (HALF_WIDTH + 0.12, -HALF_DEPTH + 0.08, FRONT_TOP + 0.04))
    add_box(bm, (-HALF_WIDTH - 0.12, HALF_DEPTH - 0.08, BACK_TOP - 0.1), (HALF_WIDTH + 0.12, HALF_DEPTH + 0.08, BACK_TOP + 0.04))
    rafter_center_z = (FRONT_TOP + BACK_TOP) / 2 + 0.11
    tilt = Matrix.Rotation(ROOF_SLOPE, 4, "X")
    for x in POST_XS:
        add_rotated_box(bm, (x, 0.0, rafter_center_z), (0.12, 2.0 * HALF_DEPTH + 0.3, 0.14), tilt)
    add_box(bm, (-HALF_WIDTH, HALF_DEPTH - 0.06, 0.32), (HALF_WIDTH, HALF_DEPTH + 0.06, 0.44))
    add_box(bm, (-HALF_WIDTH - 0.06, -HALF_DEPTH, 0.32), (-HALF_WIDTH + 0.06, HALF_DEPTH, 0.44))
    add_box(bm, (-0.25, RACK_Y - 0.04, RACK_Z - 0.05), (HALF_WIDTH, RACK_Y + 0.04, RACK_Z + 0.05))
    for x, side in ((-HALF_WIDTH, 1), (0.35, -1), (0.35, 1), (HALF_WIDTH, -1)):
        brace = Matrix.Rotation(side * math.radians(45 + rng.uniform(-4, 4)), 4, "Y")
        add_rotated_box(bm, (x + side * 0.2, -HALF_DEPTH, FRONT_TOP - 0.28), (0.5, 0.08, 0.09), brace)


def roof(bm):
    rng = random.Random(SEED + 1)
    count = int(round((2 * HALF_WIDTH + 0.5) / BOARD_WIDTH))
    start = -(count * BOARD_WIDTH) / 2 + BOARD_WIDTH / 2
    tilt = Matrix.Rotation(ROOF_SLOPE, 4, "X")
    for index in range(count):
        x = start + index * BOARD_WIDTH + rng.uniform(-0.02, 0.02)
        front = -BOARD_LENGTH / 2 + rng.uniform(-0.12, 0.06)
        back = BOARD_LENGTH / 2 + rng.uniform(-0.06, 0.1)
        pierced = CHIMNEY_LOW.x - 0.1 < x < CHIMNEY_HIGH.x + 0.1
        spans = [(front, CHIMNEY_GAP[0]), (CHIMNEY_GAP[1], back)] if pierced else [(front, back)]
        for low, high in spans:
            center_y = (low + high) / 2
            lift = rng.uniform(-0.012, 0.012)
            twist = Matrix.Rotation(math.radians(rng.uniform(-2.5, 2.5)), 4, "Y")
            center = (x, center_y, roof_top(center_y) + BOARD_THICKNESS / 2 + lift)
            size = (BOARD_WIDTH - 0.015, (high - low) / math.cos(ROOF_SLOPE), BOARD_THICKNESS)
            add_rotated_box(bm, center, size, tilt @ twist)


def canvas(bm):
    rng = random.Random(SEED + 2)
    xs = [-0.9 + index * 0.2 for index in range(15)]
    ys = [-1.15 + index * 0.25 for index in range(8)]
    rows = []
    for y in ys:
        rows.append([bm.verts.new((x, y, roof_top(y) + 0.06 + rng.uniform(0.0, 0.03))) for x in xs])
    flap = []
    for x in xs:
        drop = 0.12 + rng.uniform(0.0, 0.22)
        flap.append(bm.verts.new((x + rng.uniform(-0.04, 0.04), ys[0] - 0.03, roof_top(ys[0]) + 0.04 - drop)))
    rows.insert(0, flap)
    for upper, lower in zip(rows[1:], rows[:-1]):
        for index in range(len(xs) - 1):
            bm.faces.new([lower[index], lower[index + 1], upper[index + 1], upper[index]])


def furnace(bm):
    add_box(bm, FURNACE_LOW, FURNACE_HIGH)
    add_box(bm, BELLOWS_STAND_LOW, BELLOWS_STAND_HIGH)
    add_box(
        bm,
        (BELLOWS_STAND_LOW.x - 0.03, BELLOWS_STAND_LOW.y - 0.03, BELLOWS_STAND_HIGH.z - 0.05),
        (BELLOWS_STAND_HIGH.x, BELLOWS_STAND_HIGH.y + 0.02, BELLOWS_STAND_HIGH.z),
    )
    add_frustum(
        bm,
        FURNACE_LOW + Vector((0.08, 0.08, 0)),
        FURNACE_HIGH - Vector((0.08, 0.08, 0)),
        CHIMNEY_LOW,
        CHIMNEY_HIGH,
        FURNACE_HIGH.z,
        HOOD_TOP,
    )
    add_box(bm, CHIMNEY_LOW, CHIMNEY_HIGH)
    cap = Vector((0.06, 0.06, 0))
    add_box(bm, CHIMNEY_LOW - cap + Vector((0, 0, CHIMNEY_HIGH.z - CHIMNEY_LOW.z - 0.12)), CHIMNEY_HIGH + cap + Vector((0, 0, 0.06)))
    add_box(bm, (FURNACE_LOW.x - 0.04, FURNACE_LOW.y - 0.12, 0.75), (FURNACE_HIGH.x + 0.04, FURNACE_LOW.y + 0.02, 0.82))


def arch_outline(steps):
    left, right = HEARTH_CENTER_X - HEARTH_RADIUS, HEARTH_CENTER_X + HEARTH_RADIUS
    points = [(right, HEARTH_SILL), (right, HEARTH_SPRING)]
    for step in range(1, steps):
        angle = math.pi * step / steps
        points.append((HEARTH_CENTER_X + HEARTH_RADIUS * math.cos(angle), HEARTH_SPRING + HEARTH_RADIUS * math.sin(angle)))
    points += [(left, HEARTH_SPRING), (left, HEARTH_SILL)]
    return points


def hearth_frame(bm):
    y = FURNACE_LOW.y
    left, right = HEARTH_CENTER_X - HEARTH_RADIUS, HEARTH_CENTER_X + HEARTH_RADIUS
    add_box(bm, (left - 0.13, y - 0.1, HEARTH_SILL - 0.02), (left, y + 0.02, HEARTH_SPRING))
    add_box(bm, (right, y - 0.1, HEARTH_SILL - 0.02), (right + 0.13, y + 0.02, HEARTH_SPRING))
    add_box(bm, (left - 0.16, y - 0.13, HEARTH_SILL - 0.1), (right + 0.16, y + 0.02, HEARTH_SILL))
    ring = HEARTH_RADIUS + ARCH_STONE_DEPTH / 2
    length = math.pi * ring / ARCH_STONES * 0.94
    for index in range(ARCH_STONES):
        angle = math.pi * (index + 0.5) / ARCH_STONES
        center = (HEARTH_CENTER_X + ring * math.cos(angle), y - 0.04, HEARTH_SPRING + ring * math.sin(angle))
        swell = 1.25 if index == ARCH_STONES // 2 else 1.0
        rotation = Matrix.Rotation(math.pi / 2 - angle, 4, "Y")
        add_rotated_box(bm, center, (length, 0.13, ARCH_STONE_DEPTH * swell), rotation)


def hearth_mouth(bm):
    y = FURNACE_LOW.y - 0.006
    bm.faces.new([bm.verts.new((x, y, z)) for x, z in arch_outline(10)])


def embers(bm):
    y = FURNACE_LOW.y
    left, right = HEARTH_CENTER_X - HEARTH_RADIUS, HEARTH_CENTER_X + HEARTH_RADIUS
    add_box(bm, (left, y - 0.014, HEARTH_SILL), (right, y + 0.05, HEARTH_SILL + 0.07))
    rng = random.Random(SEED + 3)
    for _ in range(6):
        x = rng.uniform(left + 0.04, right - 0.04)
        size = rng.uniform(0.03, 0.05)
        add_box(bm, (x - size, y - 0.03, HEARTH_SILL + 0.05), (x + size, y + 0.01, HEARTH_SILL + 0.05 + size * 1.4))


def bellows_frame():
    tilt = math.radians(BELLOWS_TILT_DEGREES)
    along = Vector((-math.cos(tilt), 0.0, math.sin(tilt)))
    across = Vector((0.0, 1.0, 0.0))
    up = Vector((math.sin(tilt), 0.0, math.cos(tilt)))
    return along, across, up


def bellows_point(u, v, w):
    along, across, up = bellows_frame()
    return BELLOWS_NOZZLE + along * u + across * v + up * w


def bellows_outline():
    half = BELLOWS_WIDTH / 2
    round_start = BELLOWS_LENGTH - half
    points = [(0.0, -BELLOWS_NECK / 2), (round_start, -half)]
    for step in range(1, BELLOWS_ROUND_STEPS):
        angle = -math.pi / 2 + math.pi * step / BELLOWS_ROUND_STEPS
        points.append((round_start + half * math.cos(angle), half * math.sin(angle)))
    points += [(round_start, half), (0.0, BELLOWS_NECK / 2)]
    return points


def hinged(u, v, opening, lift=0.0):
    return (u * math.cos(opening), v, u * math.sin(opening) + lift)


def bellows_wood(bm):
    _, _, up = bellows_frame()
    opening = math.radians(BELLOWS_OPENING_DEGREES)
    for side in (-1, 1):
        points = [bellows_point(*hinged(u, v, side * opening)) for u, v in bellows_outline()]
        normal = (bellows_point(*hinged(0.0, 0.0, side * opening, 1.0)) - bellows_point(*hinged(0.0, 0.0, side * opening))).normalized()
        add_prism(bm, points, normal * side * BELLOWS_BOARD_THICKNESS)
        handle_start = bellows_point(*hinged(BELLOWS_LENGTH - 0.02, 0.0, side * opening, side * 0.015))
        handle_end = bellows_point(*hinged(BELLOWS_LENGTH + BELLOWS_HANDLE, 0.0, side * opening * 1.4, side * 0.015))
        add_bar(bm, handle_start, handle_end, 0.05)
    add_bar(bm, bellows_point(-0.02, 0.0, -0.06), bellows_point(-0.02, 0.0, 0.06), 0.1)


def bellows(bm):
    opening = math.radians(BELLOWS_OPENING_DEGREES)
    outline = bellows_outline()
    count = len(outline)
    rings = []
    for index, (u, v) in enumerate(outline):
        previous_u, previous_v = outline[max(index - 1, 0)]
        next_u, next_v = outline[min(index + 1, count - 1)]
        tangent = Vector((next_u - previous_u, next_v - previous_v))
        outward = Vector((tangent.y, -tangent.x)).normalized() if tangent.length else Vector((0.0, 0.0))
        reach = u / BELLOWS_LENGTH
        ring = []
        for level in range(BELLOWS_PLEATS * 2 + 1):
            blend = level / (BELLOWS_PLEATS * 2)
            opening_here = opening * (2 * blend - 1)
            bulge = BELLOWS_PLEAT_DEPTH * reach if level % 2 else 0.0
            if level in (0, BELLOWS_PLEATS * 2):
                bulge = 0.0
            ring.append(bm.verts.new(bellows_point(*hinged(u + outward.x * bulge, v + outward.y * bulge, opening_here))))
        rings.append(ring)
    for index in range(count - 1):
        for level in range(BELLOWS_PLEATS * 2):
            bm.faces.new([rings[index][level], rings[index + 1][level], rings[index + 1][level + 1], rings[index][level + 1]])


def bellows_nozzle(bm):
    along, _, _ = bellows_frame()
    tip = BELLOWS_NOZZLE - along * 0.16
    add_cylinder(bm, (0, 0, 0), 0.055, 0.03, 0.18, 6, Matrix.Translation(tip) @ (-along).to_track_quat("Z", "Y").to_matrix().to_4x4() @ Matrix.Translation((0, 0, -0.18)))
    for side in (-1, 1):
        add_bar(bm, bellows_point(0.02, side * 0.07, -0.08), bellows_point(0.02, side * 0.07, 0.08), 0.025)


def stump(bm):
    add_cylinder(bm, STUMP_CENTER, STUMP_RADIUS, STUMP_RADIUS * 0.92, STUMP_HEIGHT, 9)


def anvil(bm):
    x, y, z = STUMP_CENTER.x, STUMP_CENTER.y, STUMP_HEIGHT
    add_box(bm, (x - 0.16, y - 0.12, z), (x + 0.16, y + 0.12, z + 0.07))
    add_box(bm, (x - 0.09, y - 0.07, z + 0.07), (x + 0.09, y + 0.07, z + 0.17))
    add_box(bm, (x - 0.24, y - 0.1, z + 0.17), (x + 0.2, y + 0.1, z + 0.3))
    horn = Matrix.Rotation(math.radians(90), 4, "Y")
    add_cylinder(bm, (x + 0.2, y, z + 0.255), 0.07, 0.0, 0.2, 6, horn)


def add_anvil_sword(collection):
    sword = append_weapons([SWORD_MATERIAL])[SWORD_MATERIAL]
    low, high = bounds(sword)
    _, blade_down = sword_grip(sword)
    center = (low + high) * 0.5
    length = high.z - low.z
    scale = 0.86 / max(length, 1e-4)
    yaw_y = math.radians(90.0 if blade_down else -90.0)
    transform = (
        Matrix.Translation((STUMP_CENTER.x + 0.02, STUMP_CENTER.y, STUMP_HEIGHT + 0.30))
        @ Matrix.Diagonal((1.0, 1.0, 1.35, 1.0))
        @ Matrix.Rotation(yaw_y, 4, "Y")
        @ Matrix.Rotation(math.radians(90.0), 4, "Z")
        @ Matrix.Scale(scale, 4)
        @ Matrix.Translation(-center)
    )
    sword.data.transform(transform)
    sword_low, sword_high = bounds(sword)
    sword.data.transform(Matrix.Translation((0.0, 0.0, STUMP_HEIGHT + 0.30 - sword_low.z)))
    hot_steel = color_material("hot_steel", (0.78, 0.14, 0.04, 1.0), (0.95, 0.16, 0.03, 1.0), 2.6)
    sword.data.materials.append(hot_steel)
    hot_index = len(sword.data.materials) - 1
    hot_split_x = sword_low.x + (sword_high.x - sword_low.x) * 0.42
    hot_count = 0
    for polygon in sword.data.polygons:
        if polygon.center.x <= hot_split_x:
            polygon.material_index = hot_index
            hot_count += 1
    print(f"ANVIL_SWORD x=[{sword_low.x:.2f}, {sword_high.x:.2f}] split={hot_split_x:.2f} hot_faces={hot_count}/{len(sword.data.polygons)}")
    sword.data.update()
    sword.name = "anvil_sword"
    for other in list(sword.users_collection):
        other.objects.unlink(sword)
    collection.objects.link(sword)
    for image in bpy.data.images:
        if not image.packed_file:
            try:
                image.pack()
            except RuntimeError:
                pass
    return sword


def barrel(bm):
    add_cylinder(bm, BARREL_CENTER, BARREL_RADIUS, BARREL_RADIUS, BARREL_HEIGHT, 12)


def crucible(bm):
    x, y = STUMP_CENTER.x, STUMP_CENTER.y
    for index in range(3):
        angle = math.radians(30.0 + index * 120.0)
        foot = Vector((x + math.cos(angle) * 0.25, y + math.sin(angle) * 0.25, 0.0))
        top = Vector((x + math.cos(angle) * 0.18, y + math.sin(angle) * 0.18, 0.26))
        add_bar(bm, foot, top, 0.036)
    add_cylinder(bm, (x, y, 0.20), 0.18, 0.24, 0.44, 10)
    add_cylinder(bm, (x, y, 0.61), 0.255, 0.255, 0.045, 10)
    add_box(bm, (x - 0.05, y - 0.30, 0.59), (x + 0.05, y - 0.20, 0.65))
    for side in (-1, 1):
        lug = Vector((x + side * 0.25, y, 0.58))
        add_box(bm, lug - Vector((0.03, 0.03, 0.03)), lug + Vector((0.03, 0.03, 0.03)))
    arch = [
        Vector((x - 0.25, y, 0.58)),
        Vector((x - 0.22, y + 0.14, 0.72)),
        Vector((x, y + 0.20, 0.78)),
        Vector((x + 0.22, y + 0.14, 0.72)),
        Vector((x + 0.25, y, 0.58)),
    ]
    for start, end in zip(arch, arch[1:]):
        add_bar(bm, start, end, 0.022)
    add_bar(bm, (x - 0.26, y - 0.08, 0.66), (x + 0.34, y + 0.12, 0.72), 0.024)
    bucket_x, bucket_y = x + 0.36, y - 0.18
    for hoop_z in (0.07, 0.25):
        add_cylinder(bm, (bucket_x, bucket_y, hoop_z), 0.158, 0.158, 0.028, 10)


def crucible_molten(bm):
    add_cylinder(bm, (STUMP_CENTER.x, STUMP_CENTER.y, 0.605), 0.21, 0.21, 0.025, 10)


def flux_bucket(bm):
    add_cylinder(bm, (STUMP_CENTER.x + 0.36, STUMP_CENTER.y - 0.18, 0.0), 0.135, 0.155, 0.32, 10)


def tools(bm):
    for x in TONG_XS:
        pivot = Vector((x, RACK_Y - 0.07, RACK_Z - 0.3))
        add_bar(bm, (x, RACK_Y - 0.05, RACK_Z + 0.06), (x, RACK_Y - 0.05, RACK_Z - 0.05), 0.02)
        for side in (-1, 1):
            handle = Vector((x - side * 0.06, RACK_Y - 0.07, RACK_Z - 0.04))
            jaw = Vector((x + side * 0.035, RACK_Y - 0.07, pivot.z - 0.2))
            tip = Vector((x + side * 0.005, RACK_Y - 0.07, pivot.z - 0.27))
            add_bar(bm, handle, pivot, 0.03)
            add_bar(bm, pivot, jaw, 0.034)
            add_bar(bm, jaw, tip, 0.03)
        add_box(bm, (x - 0.025, RACK_Y - 0.1, pivot.z - 0.025), (x + 0.025, RACK_Y - 0.04, pivot.z + 0.025))
    for x in HAMMER_XS:
        add_box(bm, (x - 0.1, RACK_Y - 0.12, RACK_Z + 0.05), (x + 0.1, RACK_Y - 0.04, RACK_Z + 0.13))
        add_box(bm, (x - 0.13, RACK_Y - 0.11, RACK_Z + 0.06), (x - 0.1, RACK_Y - 0.05, RACK_Z + 0.12))
    add_bar(bm, (RASP_X, RACK_Y - 0.06, RACK_Z + 0.02), (RASP_X, RACK_Y - 0.06, RACK_Z - 0.36), 0.035)
    for x in TONG_XS + HAMMER_XS + (RASP_X,):
        add_box(bm, (x - 0.02, RACK_Y - 0.065, RACK_Z + 0.04), (x + 0.02, RACK_Y + 0.045, RACK_Z + 0.07))


def tool_handles(bm):
    for x, length in zip(HAMMER_XS, HAMMER_HANDLES):
        add_box(bm, (x - 0.025, RACK_Y - 0.105, RACK_Z + 0.08 - length), (x + 0.025, RACK_Y - 0.055, RACK_Z + 0.07))
    add_box(bm, (RASP_X - 0.03, RACK_Y - 0.09, RACK_Z - 0.5), (RASP_X + 0.03, RACK_Y - 0.03, RACK_Z - 0.34))


def build_forge():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    stone, post, planks, cloth, iron, leather, staves = (
        texture_material(name, TEXTURES)
        for name in ("forge_stone", "forge_post", "forge_planks", "forge_canvas", "forge_iron", "forge_leather", "forge_barrel")
    )
    piece("forge_frame", frame, [post])
    piece("forge_roof", roof, [planks])
    piece("forge_canvas", canvas, [cloth])
    piece("forge_furnace", furnace, [stone])
    piece("forge_hearth_frame", hearth_frame, [stone])
    piece("forge_embers", embers, [color_material("forge_embers", EMBER_COLOR, EMBER_COLOR, EMBER_STRENGTH)])
    piece("forge_hearth_mouth", hearth_mouth, [color_material("forge_soot", SOOT_COLOR, EMBER_COLOR, SOOT_GLOW)])
    piece("forge_bellows", bellows, [leather])
    piece("forge_bellows_boards", bellows_wood, [planks])
    piece("forge_bellows_nozzle", bellows_nozzle, [iron])
    piece("anvil_stump", stump, [post])
    piece("anvil_body", anvil, [iron])
    add_anvil_sword(collection)
    piece("forge_crucible", crucible, [iron])
    piece(
        "forge_crucible_molten",
        crucible_molten,
        [color_material("forge_molten", EMBER_COLOR, EMBER_COLOR, EMBER_STRENGTH * 0.85)],
    )
    piece("forge_flux_bucket", flux_bucket, [post])
    piece("forge_barrel", barrel, [staves, planks], cylinder_uvs(BARREL_CENTER, BARREL_HEIGHT, 3.0, TILE_METERS["forge_planks"]))
    piece("forge_tools", tools, [iron])
    piece("forge_tool_handles", tool_handles, [post])
    return collection


run(build_forge, "forge", (0.0, 0.0, 1.55), 5.6, FORGE_CLOSE_UPS)
