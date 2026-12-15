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
TEXTURES = ROOT / "Models/palisade/textures"
COLLECTION_NAME = "Palisade"
SEED = 53

SEGMENT_POS = Vector((-12.0, 0.0, 0.0))
DAMAGED_POS = Vector((-7.2, 0.0, 0.0))
CORNER_POS = Vector((-2.4, -0.4, 0.0))
GATE_POS = Vector((2.8, 0.0, 0.0))
TOWER_POS = Vector((7.4, 0.0, 0.0))
BARRICADE_POS = Vector((12.2, 0.0, 0.0))

BARREL_LOCAL = Vector((1.22, -0.28, 0.0))
BARREL_RADIUS = 0.27
BARREL_HEIGHT = 0.74

TILE_METERS = {
    "palisade_bark": 0.65,
    "palisade_tip": 0.45,
    "palisade_planks": 0.75,
    "palisade_canvas": 0.95,
}
ROPE_COLOR = (0.34, 0.25, 0.15, 1.0)
IRON_COLOR = (0.12, 0.12, 0.13, 1.0)
STONE_COLOR = (0.20, 0.19, 0.16, 1.0)


def spaced(start, end, count):
    return [start + (end - start) * index / (count - 1) for index in range(count)]


def torn(rng, base, depth):
    return base + rng.uniform(0.0, depth) if rng.random() > 0.22 else base + depth * 2.1


def add_stake(shaft_bm, tip_bm, base, radius, shaft_h, tip_h, rot=Matrix.Identity(4)):
    base = Vector(base)
    add_cylinder(shaft_bm, base, radius, radius * 0.92, shaft_h, 7, rot)
    if tip_h > 0.01:
        tip_base = base + (rot @ Vector((0.0, 0.0, shaft_h)))
        add_cylinder(tip_bm, tip_base, radius * 0.92, 0.012, tip_h, 7, rot)


def add_rope_x(bm, center, axis_x, normal_y, size=0.14):
    center = Vector(center)
    up = Vector((0.0, 0.0, 1.0))
    for sign in (-1, 1):
        a = center - axis_x * (size * 0.65) - up * (size * 0.55 * sign) + normal_y * 0.055
        b = center + axis_x * (size * 0.65) + up * (size * 0.55 * sign) + normal_y * 0.055
        add_bar(bm, a, b, 0.032)


def build_fence_segment(origin, seed_offset):
    def parts():
        rng = random.Random(SEED + seed_offset)
        shafts, tips, ropes = [], [], []
        count = 16
        width = 4.0
        step = width / count
        for index in range(count):
            x = -width / 2 + (index + 0.5) * step + rng.uniform(-0.02, 0.02)
            y = rng.uniform(-0.025, 0.025)
            rad = rng.uniform(0.095, 0.118)
            shaft_h = rng.uniform(1.78, 2.24)
            tip_h = rng.uniform(0.36, 0.48)
            tilt = Euler((rng.uniform(-0.04, 0.04), rng.uniform(-0.04, 0.04), rng.uniform(0, 6.28)), "XYZ").to_matrix().to_4x4()
            shafts.append((origin + Vector((x, y, 0.0)), rad, shaft_h, tip_h, tilt))
        return shafts, width

    def shaft_fn(bm):
        stakes, width = parts()
        for base, rad, shaft_h, _, tilt in stakes:
            add_cylinder(bm, base, rad, rad * 0.92, shaft_h, 7, tilt)
        for z in (0.62, 1.58):
            for side in (-1, 1):
                add_bar(
                    bm,
                    origin + Vector((-width / 2 - 0.08, side * 0.13, z)),
                    origin + Vector((width / 2 + 0.08, side * 0.13, z)),
                    0.10,
                )

    def tip_fn(bm):
        stakes, _ = parts()
        for base, rad, shaft_h, tip_h, tilt in stakes:
            tip_base = base + (tilt @ Vector((0.0, 0.0, shaft_h)))
            add_cylinder(bm, tip_base, rad * 0.92, 0.012, tip_h, 7, tilt)

    def rope_fn(bm):
        _, width = parts()
        for z in (0.62, 1.58):
            for x in (-1.55, -0.52, 0.52, 1.55):
                for side in (-1, 1):
                    add_rope_x(bm, origin + Vector((x, side * 0.13, z)), Vector((1, 0, 0)), Vector((0, side, 0)))

    return shaft_fn, tip_fn, rope_fn


def build_damaged_fence(origin):
    def stake_specs():
        rng = random.Random(SEED + 20)
        count = 16
        width = 4.0
        step = width / count
        specs = []
        for index in range(count):
            if index in (4, 9):
                continue
            x = -width / 2 + (index + 0.5) * step + rng.uniform(-0.02, 0.02)
            rad = rng.uniform(0.095, 0.115)
            if index in (3, 5):
                shaft_h = rng.uniform(0.75, 1.25)
                tip_h = 0.0
                tilt = Euler((rng.uniform(-0.08, 0.08), rng.uniform(-0.12, 0.12), rng.uniform(0, 6.28)), "XYZ").to_matrix().to_4x4()
            elif index in (7, 8):
                shaft_h = rng.uniform(1.65, 2.05)
                tip_h = 0.34
                tilt = Euler((rng.uniform(-0.10, 0.10), -0.34 if index == 8 else -0.18, rng.uniform(0, 6.28)), "XYZ").to_matrix().to_4x4()
            else:
                shaft_h = rng.uniform(1.72, 2.18)
                tip_h = rng.uniform(0.36, 0.46)
                tilt = Euler((rng.uniform(-0.05, 0.05), rng.uniform(-0.05, 0.05), rng.uniform(0, 6.28)), "XYZ").to_matrix().to_4x4()
            specs.append((origin + Vector((x, rng.uniform(-0.03, 0.03), 0.0)), rad, shaft_h, tip_h, tilt))
        return specs

    def shaft_fn(bm):
        for base, rad, shaft_h, _, tilt in stake_specs():
            add_cylinder(bm, base, rad, rad * 0.92, shaft_h, 7, tilt)
        for side in (-1, 1):
            add_bar(bm, origin + Vector((-2.06, side * 0.13, 0.58)), origin + Vector((2.06, side * 0.13, 0.55)), 0.10)
        add_bar(bm, origin + Vector((-2.06, -0.13, 1.56)), origin + Vector((-0.95, -0.13, 1.54)), 0.095)
        add_bar(bm, origin + Vector((-1.35, -0.15, 1.22)), origin + Vector((0.35, -0.15, 0.88)), 0.095)
        add_bar(bm, origin + Vector((0.45, -0.13, 1.48)), origin + Vector((2.06, -0.13, 1.58)), 0.095)
        add_bar(bm, origin + Vector((-0.10, -0.18, 0.25)), origin + Vector((0.45, -0.18, 1.05)), 0.09)

    def tip_fn(bm):
        for base, rad, shaft_h, tip_h, tilt in stake_specs():
            if tip_h > 0.01:
                tip_base = base + (tilt @ Vector((0.0, 0.0, shaft_h)))
                add_cylinder(bm, tip_base, rad * 0.92, 0.012, tip_h, 7, tilt)

    def rope_fn(bm):
        for x, z in ((-1.65, 1.55), (-1.65, 0.58), (-0.40, 0.57), (0.85, 1.51), (1.55, 1.56), (1.55, 0.56)):
            add_rope_x(bm, origin + Vector((x, -0.13, z)), Vector((1, 0, 0)), Vector((0, -1, 0)))

    return shaft_fn, tip_fn, rope_fn


def build_corner(origin):
    def stake_specs():
        rng = random.Random(SEED + 40)
        specs = []
        corner = origin + Vector((-0.75, -0.75, 0.0))
        specs.append((corner, 0.145, 2.25, 0.45, Matrix.Identity(4)))
        for arm in range(2):
            for step in range(1, 9):
                offset = Vector((step * 0.25, 0.0, 0.0)) if arm == 0 else Vector((0.0, step * 0.25, 0.0))
                rad = rng.uniform(0.095, 0.115)
                shaft_h = rng.uniform(1.80, 2.18)
                tip_h = rng.uniform(0.36, 0.46)
                tilt = Euler((rng.uniform(-0.04, 0.04), rng.uniform(-0.04, 0.04), rng.uniform(0, 6.28)), "XYZ").to_matrix().to_4x4()
                specs.append((corner + offset, rad, shaft_h, tip_h, tilt))
        return corner, specs

    def shaft_fn(bm):
        corner, specs = stake_specs()
        for base, rad, shaft_h, _, tilt in specs:
            add_cylinder(bm, base, rad, rad * 0.92, shaft_h, 7, tilt)
        for z in (0.62, 1.58):
            for side in (-1, 1):
                add_bar(bm, corner + Vector((0.0, side * 0.13, z)), corner + Vector((2.10, side * 0.13, z)), 0.095)
                add_bar(bm, corner + Vector((side * 0.13, 0.0, z)), corner + Vector((side * 0.13, 2.10, z)), 0.095)

    def tip_fn(bm):
        _, specs = stake_specs()
        for base, rad, shaft_h, tip_h, tilt in specs:
            tip_base = base + (tilt @ Vector((0.0, 0.0, shaft_h)))
            add_cylinder(bm, tip_base, rad * 0.92, 0.012, tip_h, 7, tilt)

    def rope_fn(bm):
        corner, _ = stake_specs()
        for z in (0.62, 1.58):
            add_cylinder(bm, corner + Vector((0.0, 0.0, z - 0.06)), 0.18, 0.18, 0.12, 8)
            for dist in (0.85, 1.70):
                add_rope_x(bm, corner + Vector((dist, -0.13, z)), Vector((1, 0, 0)), Vector((0, -1, 0)))
                add_rope_x(bm, corner + Vector((-0.13, dist, z)), Vector((0, 1, 0)), Vector((-1, 0, 0)))

    return shaft_fn, tip_fn, rope_fn


def build_gate(origin):
    wing_stakes = []
    rng = random.Random(SEED + 60)
    for side in (-1, 1):
        for index in range(3):
            x = side * (1.68 + index * 0.24)
            wing_stakes.append((origin + Vector((x, 0.0, 0.0)), 0.10, rng.uniform(1.62, 1.95), 0.36))

    def frame_fn(bm):
        for side in (-1, 1):
            add_cylinder(bm, origin + Vector((side * 1.40, 0.0, 0.0)), 0.165, 0.155, 2.48, 8)
            for z in (0.58, 1.50):
                add_bar(bm, origin + Vector((side * 1.40, -0.12, z)), origin + Vector((side * 2.26, -0.12, z)), 0.09)
        for base, rad, shaft_h, _ in wing_stakes:
            add_cylinder(bm, base, rad, rad * 0.92, shaft_h, 7)

    def tip_fn(bm):
        for base, rad, shaft_h, tip_h in wing_stakes:
            add_cylinder(bm, base + Vector((0.0, 0.0, shaft_h)), rad * 0.92, 0.012, tip_h, 7)

    def doors_fn(bm):
        for side in (-1, 1):
            x0 = 0.03 if side > 0 else -1.24
            x1 = 1.24 if side > 0 else -0.03
            planks = 6
            plank_w = (x1 - x0) / planks
            for index in range(planks):
                px0 = x0 + index * plank_w
                px1 = px0 + plank_w - 0.012
                dist_center = abs((px0 + px1) / 2) / 1.24
                height = 2.26 - 0.14 * dist_center
                add_box(bm, origin + Vector((px0, -0.05, 0.04)), origin + Vector((px1, 0.05, height)))
            for z in (0.36, 1.84):
                add_box(bm, origin + Vector((x0 + 0.02, -0.105, z - 0.065)), origin + Vector((x1 - 0.02, 0.105, z + 0.065)))
            diag_a = origin + Vector((x0 + 0.08 if side < 0 else x1 - 0.08, -0.10, 0.38))
            diag_b = origin + Vector((x1 - 0.08 if side < 0 else x0 + 0.08, -0.10, 1.82))
            add_bar(bm, diag_a, diag_b, 0.11)

    def iron_fn(bm):
        for side in (-1, 1):
            for z in (0.36, 1.88):
                hinge_x = side * 1.24
                add_box(bm, origin + Vector((hinge_x - 0.16, -0.115, z - 0.03)), origin + Vector((hinge_x + 0.16, -0.085, z + 0.03)))
            for z in (0.36, 1.88):
                for rx in (0.28, 0.64, 0.98):
                    add_box(bm, origin + Vector((side * rx - 0.02, -0.12, z - 0.02)), origin + Vector((side * rx + 0.02, -0.09, z + 0.02)))

    def rope_fn(bm):
        for side in (-1, 1):
            for z in (0.42, 1.98, 2.28):
                add_cylinder(bm, origin + Vector((side * 1.40, 0.0, z - 0.05)), 0.19, 0.19, 0.10, 8)

    return frame_fn, tip_fn, doors_fn, iron_fn, rope_fn


def build_watchtower(origin):
    base_half = 0.94
    top_half = 0.84
    deck_z = 2.45
    parapet_z = 3.35
    roof_z = 4.60

    def corner_pt(sx, sy, z):
        t = min(z / deck_z, 1.0)
        h = base_half + (top_half - base_half) * t
        return origin + Vector((sx * h, sy * h, z))

    def frame_fn(bm):
        for sx in (-1, 1):
            for sy in (-1, 1):
                add_bar(bm, corner_pt(sx, sy, 0.0), corner_pt(sx, sy, deck_z + 0.08), 0.15)
                add_bar(bm, corner_pt(sx, sy, deck_z), origin + Vector((sx * top_half, sy * top_half, roof_z + 0.10)), 0.13)
        for z in (0.45, deck_z - 0.08, parapet_z, roof_z):
            for side in (-1, 1):
                add_bar(bm, corner_pt(-1, side, z), corner_pt(1, side, z), 0.10)
                add_bar(bm, corner_pt(side, -1, z), corner_pt(side, 1, z), 0.10)
        for side in (-1, 1):
            add_bar(bm, corner_pt(-1, side, 0.45), corner_pt(1, side, deck_z - 0.10), 0.095)
            add_bar(bm, corner_pt(1, side, 0.45), corner_pt(-1, side, deck_z - 0.10), 0.095)
            add_bar(bm, corner_pt(side, -1, 0.45), corner_pt(side, 1, deck_z - 0.10), 0.095)
            add_bar(bm, corner_pt(side, 1, 0.45), corner_pt(side, -1, deck_z - 0.10), 0.095)
        add_bar(bm, origin + Vector((top_half, 0.0, 4.18)), origin + Vector((top_half + 0.88, 0.0, 4.18)), 0.065)

    def planks_fn(bm):
        add_box(bm, origin + Vector((-1.04, -1.04, deck_z - 0.08)), origin + Vector((1.04, 1.04, deck_z + 0.06)))
        for side in (-1, 1):
            add_box(bm, origin + Vector((-0.92, side * 0.86 - 0.05, deck_z + 0.06)), origin + Vector((0.92, side * 0.86 + 0.05, parapet_z - 0.05)))
            add_box(bm, origin + Vector((side * 0.86 - 0.05, -0.92, deck_z + 0.06)), origin + Vector((side * 0.86 + 0.05, 0.92, parapet_z - 0.05)))
        add_box(bm, origin + Vector((-0.52, 0.56, parapet_z)), origin + Vector((0.52, 0.66, roof_z - 0.18)))

    def canvas_fn(bm):
        rng = random.Random(SEED + 80)
        xs = spaced(-1.14, 1.14, 9)
        ys = spaced(-1.14, 1.14, 9)
        rows = []
        for y in ys:
            row = []
            for x in xs:
                peak = 0.24 * max(0.0, 1.0 - max(abs(x), abs(y)) / 1.14)
                row.append(origin + Vector((x, y, roof_z + 0.06 + peak + rng.uniform(-0.02, 0.02))))
            rows.append(row)
        add_sheet(bm, rows)
        for edge, outward in ((0, -1), (len(ys) - 1, 1)):
            y = ys[edge]
            hem = [origin + Vector((x, y + outward * 0.03, roof_z + 0.05 - torn(rng, 0.16, 0.12))) for x in xs]
            add_sheet(bm, [hem, rows[edge]] if outward < 0 else [rows[edge], hem])
        b_xs = spaced(top_half + 0.20, top_half + 0.78, 7)
        cols = []
        for x in b_xs:
            fold = 0.025 * math.sin(x * 12.0)
            bottom = torn(rng, 2.75, 0.16)
            cols.append([origin + Vector((x, fold, bottom + (4.15 - bottom) * t)) for t in spaced(0.0, 1.0, 6)])
        add_sheet(bm, [list(row) for row in zip(*cols)])

    def rope_fn(bm):
        for sx in (-1, 1):
            for sy in (-1, 1):
                for z in (0.45, deck_z - 0.08, roof_z):
                    add_cylinder(bm, corner_pt(sx, sy, z - 0.06), 0.125, 0.125, 0.12, 6)

    def stone_fn(bm):
        rng = random.Random(SEED + 85)
        for index in range(14):
            angle = 2 * math.pi * index / 14
            r = rng.uniform(0.85, 1.18)
            size = rng.uniform(0.14, 0.22)
            add_sphere(bm, origin + Vector((r * math.cos(angle), r * math.sin(angle), size * 0.35)), size, 6, 4, 0.55)

    return frame_fn, planks_fn, canvas_fn, rope_fn, stone_fn


def build_barricade(origin):
    def log_specs():
        rng = random.Random(SEED + 95)
        specs = []
        for index in range(9):
            x = -1.55 + index * 0.34 + rng.uniform(-0.05, 0.05)
            pitch = rng.uniform(-0.62, -0.32) if index % 2 == 0 else rng.uniform(0.28, 0.52)
            roll = rng.uniform(-0.42, 0.42)
            rot = Euler((pitch, roll, rng.uniform(-0.25, 0.25)), "XYZ").to_matrix().to_4x4()
            base = origin + Vector((x, rng.uniform(-0.22, 0.22), 0.0))
            specs.append((base, rng.uniform(0.075, 0.095), rng.uniform(1.12, 1.52), 0.30, rot))
        return specs

    def shaft_fn(bm):
        for base, rad, shaft_h, _, rot in log_specs():
            add_cylinder(bm, base, rad, rad * 0.9, shaft_h, 7, rot)
        add_bar(bm, origin + Vector((-1.75, -0.18, 0.32)), origin + Vector((1.20, -0.14, 0.36)), 0.11)
        add_bar(bm, origin + Vector((-1.65, -0.14, 0.98)), origin + Vector((0.95, -0.10, 0.84)), 0.10)
        add_bar(bm, origin + Vector((-0.20, 0.12, 0.72)), origin + Vector((1.55, 0.12, 1.05)), 0.10)

    def tip_fn(bm):
        for base, rad, shaft_h, tip_h, rot in log_specs():
            tip_base = base + (rot @ Vector((0.0, 0.0, shaft_h)))
            add_cylinder(bm, tip_base, rad * 0.9, 0.012, tip_h, 7, rot)

    def crate_fn(bm):
        low = origin + Vector((1.54, -0.45, 0.0))
        high = origin + Vector((1.98, -0.02, 0.42))
        add_box(bm, low, high)
        add_box(bm, low - Vector((0.02, 0.02, 0.0)), Vector((high.x + 0.02, high.y + 0.02, low.z + 0.06)))
        add_box(bm, Vector((low.x - 0.02, low.y - 0.02, high.z - 0.06)), high + Vector((0.02, 0.02, 0.0)))

    def barrel_fn(bm):
        add_cylinder(bm, origin + BARREL_LOCAL, BARREL_RADIUS, BARREL_RADIUS, BARREL_HEIGHT, 12)

    def rope_fn(bm):
        specs = log_specs()
        for index in (1, 3, 5, 7):
            base, _, _, _, rot = specs[index]
            mid = base + (rot @ Vector((0.0, 0.0, 0.36)))
            add_rope_x(bm, Vector((mid.x, origin.y - 0.17, 0.34)), Vector((1, 0, 0)), Vector((0, -1, 0)))
        for index in (2, 4, 6):
            base, _, _, _, rot = specs[index]
            mid = base + (rot @ Vector((0.0, 0.0, 0.92)))
            add_rope_x(bm, Vector((mid.x, origin.y - 0.14, 0.90)), Vector((1, 0, 0)), Vector((0, -1, 0)))

    return shaft_fn, tip_fn, crate_fn, barrel_fn, rope_fn


def build_palisade():
    collection = fresh_collection(COLLECTION_NAME)

    def piece(name, build, materials, uvs=None):
        make_object(name, build, collection, materials, TILE_METERS.get(materials[0].name, 1.0), uvs)

    bark, tip, planks, canvas, barrel = (
        texture_material(name, TEXTURES)
        for name in ("palisade_bark", "palisade_tip", "palisade_planks", "palisade_canvas", "palisade_barrel")
    )
    rope = color_material("palisade_rope", ROPE_COLOR)
    iron = color_material("palisade_iron", IRON_COLOR)
    stone = color_material("palisade_stone", STONE_COLOR)

    seg_s, seg_t, seg_r = build_fence_segment(SEGMENT_POS, 0)
    piece("palisade_segment_wood", seg_s, [bark])
    piece("palisade_segment_tips", seg_t, [tip])
    piece("palisade_segment_ropes", seg_r, [rope])

    dmg_s, dmg_t, dmg_r = build_damaged_fence(DAMAGED_POS)
    piece("palisade_damaged_wood", dmg_s, [bark])
    piece("palisade_damaged_tips", dmg_t, [tip])
    piece("palisade_damaged_ropes", dmg_r, [rope])

    cor_s, cor_t, cor_r = build_corner(CORNER_POS)
    piece("palisade_corner_wood", cor_s, [bark])
    piece("palisade_corner_tips", cor_t, [tip])
    piece("palisade_corner_ropes", cor_r, [rope])

    gate_f, gate_t, gate_d, gate_i, gate_r = build_gate(GATE_POS)
    piece("palisade_gate_frame", gate_f, [bark])
    piece("palisade_gate_tips", gate_t, [tip])
    piece("palisade_gate_doors", gate_d, [planks])
    piece("palisade_gate_iron", gate_i, [iron])
    piece("palisade_gate_ropes", gate_r, [rope])

    tw_f, tw_p, tw_c, tw_r, tw_s = build_watchtower(TOWER_POS)
    piece("palisade_watchtower_frame", tw_f, [bark])
    piece("palisade_watchtower_planks", tw_p, [planks])
    piece("palisade_watchtower_canvas", tw_c, [canvas])
    piece("palisade_watchtower_ropes", tw_r, [rope])
    piece("palisade_watchtower_stones", tw_s, [stone])

    bar_s, bar_t, bar_c, bar_b, bar_r = build_barricade(BARRICADE_POS)
    piece("palisade_barricade_wood", bar_s, [bark])
    piece("palisade_barricade_tips", bar_t, [tip])
    piece("palisade_barricade_crate", bar_c, [planks])
    piece(
        "palisade_barricade_barrel",
        bar_b,
        [barrel, bark],
        cylinder_uvs(BARRICADE_POS + BARREL_LOCAL, BARREL_HEIGHT, 3.0, TILE_METERS["palisade_bark"]),
    )
    piece("palisade_barricade_ropes", bar_r, [rope])
    return collection


PALISADE_CLOSE_UPS = {
    "segment": ((SEGMENT_POS.x, SEGMENT_POS.y - 5.6, 1.45), (SEGMENT_POS.x, SEGMENT_POS.y, 1.25)),
    "damaged": ((DAMAGED_POS.x, DAMAGED_POS.y - 5.6, 1.45), (DAMAGED_POS.x, DAMAGED_POS.y, 1.20)),
    "corner": ((CORNER_POS.x - 3.6, CORNER_POS.y - 4.0, 2.20), (CORNER_POS.x + 0.1, CORNER_POS.y + 0.1, 1.25)),
    "gate": ((GATE_POS.x, GATE_POS.y - 5.8, 1.45), (GATE_POS.x, GATE_POS.y, 1.20)),
    "watchtower": ((TOWER_POS.x + 2.8, TOWER_POS.y - 9.8, 3.0), (TOWER_POS.x + 0.25, TOWER_POS.y, 2.55)),
    "barricade": ((BARRICADE_POS.x + 0.2, BARRICADE_POS.y - 5.2, 1.15), (BARRICADE_POS.x + 0.2, BARRICADE_POS.y, 0.72)),
}

run(build_palisade, "palisade", (0.2, 0.0, 2.2), 29.0, PALISADE_CLOSE_UPS)
