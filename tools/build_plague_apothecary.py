import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

ROOT = Path(__file__).resolve().parent.parent
BASE_BLEND = ROOT / "Models" / "character_base" / "character_base.blend"
ATLAS_PATH = ROOT / "Models" / "plague_apothecary" / "textures" / "plague_apothecary_atlas.png"
ARGUMENTS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
OUTPUT_BLEND = Path(ARGUMENTS[0]).resolve() if ARGUMENTS else ROOT / "Models" / "plague_apothecary" / "plague_apothecary.blend"
RENDERS_DIR = Path(ARGUMENTS[1]).resolve() if len(ARGUMENTS) > 1 else None

BODY_NAME = "BASE_Low Poly Man"
COLLECTION_NAME = "PlagueApothecary"
PART_PREFIX = "apothecary_"
UV_NAME = "projection"
ATLAS_MATERIAL_NAME = "apothecary_atlas"

IMAGE_WIDTH = 1536
IMAGE_HEIGHT = 1024
METERS_PER_PIXEL = 1.79 / 980.5
FRONT_CENTER_PX = 431.0
BACK_CENTER_PX = 1137.0
GROUND_PY = 1005.5
FACING_THRESHOLD = 0.15
DEPTH_NEIGHBOURS = 12
OPEN_SHEETS = {PART_PREFIX + "coat", PART_PREFIX + "mantle", PART_PREFIX + "collar"}

HEAD_CENTER = Vector((0.0, -0.09, 1.70))
WAIST_AXIS_Y = -0.108
SEED = 19

IRON_COLOR = (0.08, 0.08, 0.08, 1.0)
BRASS_COLOR = (0.34, 0.25, 0.11, 1.0)
LENS_COLOR = (0.28, 0.32, 0.30, 1.0)
GLASS_COLOR = (0.30, 0.34, 0.32, 1.0)
POTION_RED = (0.36, 0.06, 0.04, 1.0)
POTION_GREEN = (0.14, 0.24, 0.10, 1.0)
POTION_AMBER = (0.38, 0.21, 0.06, 1.0)
CORK_COLOR = (0.34, 0.24, 0.14, 1.0)


def around(degrees, elevation=0.0):
    phi = math.radians(degrees)
    tilt = math.radians(elevation)
    return Vector((math.cos(phi) * math.cos(tilt), -math.sin(phi) * math.cos(tilt), math.sin(tilt)))


def load_character_base():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    with bpy.data.libraries.load(str(BASE_BLEND), link=False) as (source, target):
        target.objects = [BODY_NAME]
    bpy.context.scene.collection.objects.link(target.objects[0])


def apply_mirror_and_repose_arms():
    body = bpy.data.objects[BODY_NAME]
    bpy.context.view_layer.objects.active = body
    for mod in list(body.modifiers):
        if mod.type == "MIRROR":
            bpy.ops.object.modifier_apply(modifier=mod.name)
    for empty in list(bpy.data.objects):
        if empty.type == "EMPTY":
            bpy.data.objects.remove(empty, do_unlink=True)
    angle = math.radians(6.5)
    for vert in body.data.vertices:
        world = body.matrix_world @ vert.co
        if abs(world.x) > 0.22 and world.z < 1.48 and world.z > 0.60:
            side = 1.0 if world.x > 0 else -1.0
            pivot = Vector((side * 0.20, -0.09, 1.44))
            weight = min(1.0, (abs(world.x) - 0.22) / 0.08)
            rot = Euler((0.0, -side * angle * weight, 0.0), "XYZ").to_matrix()
            moved = pivot + rot @ (world - pivot)
            vert.co = body.matrix_world.inverted() @ moved
    body.data.update()
    return body


def combined_tree(objects):
    bm = bmesh.new()
    for obj in objects:
        temp = bmesh.new()
        temp.from_mesh(obj.data)
        temp.transform(obj.matrix_world)
        verts = [bm.verts.new(v.co) for v in temp.verts]
        for face in temp.faces:
            try:
                bm.faces.new([verts[v.index] for v in face.verts])
            except ValueError:
                pass
        temp.free()
    bm.normal_update()
    tree = BVHTree.FromBMesh(bm)
    bm.free()
    return tree


def radial_hit(tree, center, direction, max_dist=0.45):
    direction = direction.normalized()
    hit, _, _, _ = tree.ray_cast(center, direction, max_dist)
    return hit if hit is not None else center + direction * 0.12


def push_out(tree, point, margin):
    nearest, normal, _, _ = tree.find_nearest(point)
    if nearest is None:
        return point
    if (point - nearest).dot(normal) < margin:
        return nearest + normal * margin
    return point


def ensure_collection():
    old = bpy.data.collections.get(COLLECTION_NAME)
    if old:
        for obj in list(old.objects):
            if obj.name != BODY_NAME:
                bpy.data.objects.remove(obj, do_unlink=True)
        return old
    col = bpy.data.collections.new(COLLECTION_NAME)
    bpy.context.scene.collection.children.link(col)
    return col


def new_object(col, name, bm):
    data = bpy.data.meshes.new(PART_PREFIX + name)
    bm.normal_update()
    if all(len(edge.link_faces) == 2 for edge in bm.edges):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(data)
    bm.free()
    data.polygons.foreach_set("use_smooth", [False] * len(data.polygons))
    obj = bpy.data.objects.new(PART_PREFIX + name, data)
    col.objects.link(obj)
    return obj


def slab(outer_rows, inner_rows, closed=False):
    bm = bmesh.new()
    outer = [[bm.verts.new(p) for p in row] for row in outer_rows]
    columns = len(outer_rows[0])
    spans = columns if closed else columns - 1
    for r in range(len(outer) - 1):
        for c in range(spans):
            n = (c + 1) % columns
            face = bm.faces.new((outer[r][c], outer[r][n], outer[r + 1][n], outer[r + 1][c]))
            outward = sum(
                (Vector(outer_rows[rr][cc]) - Vector(inner_rows[rr][cc]) for rr, cc in ((r, c), (r, n), (r + 1, n), (r + 1, c))),
                Vector(),
            )
            face.normal_update()
            if face.normal.dot(outward) < 0.0:
                face.normal_flip()
    return bm


def add_box(bm, center, half, rot=Matrix.Identity(4), taper=1.0):
    corners = []
    for z in (-1, 1):
        scale = taper if z > 0 else 1.0
        for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            local = Vector((x * half.x * scale, y * half.y, z * half.z))
            corners.append(bm.verts.new(Vector(center) + (rot @ local)))
    bottom, top = corners[:4], corners[4:]
    bm.faces.new(bottom[::-1])
    bm.faces.new(top)
    for i in range(4):
        n = (i + 1) % 4
        bm.faces.new((bottom[i], bottom[n], top[n], top[i]))


def add_cylinder(bm, center, r1, r2, depth, segments=8, rot=Matrix.Identity(4)):
    mat = Matrix.Translation(Vector(center)) @ rot @ Matrix.Translation((0, 0, depth / 2))
    bmesh.ops.create_cone(bm, cap_ends=True, segments=segments, radius1=r1, radius2=r2, depth=depth, matrix=mat)


def add_sphere(bm, center, radius, segments=8, rings=5, squash=1.0):
    mat = Matrix.Translation(Vector(center)) @ Matrix.Diagonal((1.0, 1.0, squash, 1.0))
    bmesh.ops.create_uvsphere(bm, u_segments=segments, v_segments=rings, radius=radius, matrix=mat)


def add_bar(bm, start, end, thickness):
    start, end = Vector(start), Vector(end)
    direction = end - start
    rot = direction.to_track_quat("Z", "Y").to_matrix().to_4x4()
    add_box(bm, (start + end) / 2, Vector((thickness / 2, thickness / 2, direction.length / 2)), rot)


def build_cap_and_beak(col, tree):
    segments = 10
    elevations = (None, 42.0, 64.0, 80.0)
    outer_rows, inner_rows = [], []
    for elevation in elevations:
        outer, inner = [], []
        for i in range(segments):
            degrees = 360.0 * i / segments + 90.0
            if elevation is None:
                facing = (math.sin(math.radians(degrees)) + 1.0) / 2.0
                tilt = 4.0 + (22.0 - 4.0) * facing
            else:
                tilt = elevation
            hit = radial_hit(tree, HEAD_CENTER, around(degrees, tilt))
            outward = (hit - HEAD_CENTER).normalized()
            outer.append(hit + outward * 0.020)
            inner.append(hit + outward * 0.011)
        outer_rows.append(outer)
        inner_rows.append(inner)
    bm = slab(outer_rows, inner_rows, closed=True)
    top_outer = radial_hit(tree, HEAD_CENTER, Vector((0, 0, 1))) + Vector((0, 0, 0.024))
    apex = bm.verts.new(top_outer)
    bm.verts.ensure_lookup_table()
    ring = [bm.verts[(len(elevations) - 1) * segments + i] for i in range(segments)]
    for i in range(segments):
        bm.faces.new((ring[i], ring[(i + 1) % segments], apex))

    strap_out, strap_in = [], []
    for z in (1.712, 1.734):
        center = Vector((0, HEAD_CENTER.y, z))
        row_o, row_i = [], []
        for i in range(segments):
            hit = radial_hit(tree, center, around(360.0 * i / segments + 90.0))
            out = (hit - center).normalized()
            row_o.append(hit + out * 0.024)
            row_i.append(hit + out * 0.016)
        strap_out.append(row_o)
        strap_in.append(row_i)
    strap_bm = slab(strap_out, strap_in, closed=True)
    new_object(col, "cap_strap", strap_bm)

    beak_bm = bmesh.new()
    rings = [
        (Vector((0.012, -0.175, 1.746)), 0.052, 0.040, -0.25, 0.42),
        (Vector((0.048, -0.215, 1.742)), 0.042, 0.033, -0.35, 0.55),
        (Vector((0.088, -0.246, 1.728)), 0.028, 0.023, -0.50, 0.65),
        (Vector((0.125, -0.264, 1.700)), 0.013, 0.011, -0.68, 0.72),
        (Vector((0.146, -0.270, 1.678)), 0.004, 0.004, -0.80, 0.75),
    ]
    ring_verts = []
    beak_sides = 6
    for center, rx, rz, pitch, yaw in rings:
        rot = Euler((pitch, 0.0, yaw), "XYZ").to_matrix()
        verts = []
        for k in range(beak_sides):
            ang = 2 * math.pi * k / beak_sides
            local = Vector((rx * math.cos(ang), 0.0, rz * math.sin(ang)))
            verts.append(beak_bm.verts.new(center + rot @ local))
        ring_verts.append(verts)
    for r in range(len(ring_verts) - 1):
        for k in range(beak_sides):
            nk = (k + 1) % beak_sides
            beak_bm.faces.new((ring_verts[r][k], ring_verts[r][nk], ring_verts[r + 1][nk], ring_verts[r + 1][k]))
    beak_bm.faces.new(ring_verts[0][::-1])
    beak_bm.faces.new(ring_verts[-1])
    new_object(col, "mask_beak", beak_bm)
    return new_object(col, "cap", bm)


def build_goggles(col):
    brass_bm = bmesh.new()
    lens_bm = bmesh.new()
    specs = (
        (Vector((-0.024, -0.194, 1.768)), Euler((math.radians(74), 0.0, math.radians(-22)), "XYZ").to_matrix().to_4x4()),
        (Vector((0.028, -0.210, 1.772)), Euler((math.radians(72), 0.0, math.radians(16)), "XYZ").to_matrix().to_4x4()),
    )
    for pos, rot in specs:
        add_cylinder(brass_bm, pos, 0.024, 0.024, 0.020, 6, rot)
        add_cylinder(lens_bm, pos + (rot @ Vector((0, 0, 0.014))), 0.018, 0.018, 0.010, 6, rot)
    return new_object(col, "goggles_brass", brass_bm), new_object(col, "goggles_lens", lens_bm)


def build_face_and_hair(col, tree):
    face_bm = bmesh.new()
    bridge = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.702)), around(90.0))
    base = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.652)), around(90.0))
    top = face_bm.verts.new(bridge + Vector((0, -0.004, 0)))
    tip = face_bm.verts.new(base + Vector((0, -0.028, 0.010)))
    under = face_bm.verts.new(base + Vector((0, -0.008, -0.002)))
    left = face_bm.verts.new(base + Vector((-0.018, 0.004, 0.006)))
    right = face_bm.verts.new(base + Vector((0.018, 0.004, 0.006)))
    root = face_bm.verts.new(bridge.lerp(base, 0.5) + Vector((0, 0.012, 0)))
    for face in (
        (top, right, tip),
        (top, tip, left),
        (tip, right, under),
        (tip, under, left),
        (top, left, root),
        (top, root, right),
        (left, under, root),
        (under, right, root),
    ):
        face_bm.faces.new(face)
    for side in (-1, 1):
        brow = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.724)), around(90.0 - side * 30.0))
        rot = Euler((0.0, 0.0, side * 0.42), "XYZ").to_matrix().to_4x4()
        add_box(face_bm, brow + Vector((0, -0.006, 0)), Vector((0.024, 0.010, 0.007)), rot, taper=0.6)
    new_object(col, "face", face_bm)

    hair_bm = bmesh.new()
    for side in (-1, 1):
        for deg, z in ((90.0 + side * 66.0, 1.69), (90.0 + side * 98.0, 1.68)):
            pt = radial_hit(tree, Vector((0, HEAD_CENTER.y, z)), around(deg))
            out = (pt - Vector((0, HEAD_CENTER.y, z))).normalized()
            rot = Euler((0.0, 0.0, math.atan2(out.y, out.x)), "XYZ").to_matrix().to_4x4()
            add_box(hair_bm, pt + out * 0.010, Vector((0.012, 0.018, 0.044)), rot, taper=0.7)
    nape = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.67)), around(270.0))
    add_box(hair_bm, nape + Vector((0, 0.010, 0)), Vector((0.056, 0.014, 0.048)), taper=0.85)
    new_object(col, "hair", hair_bm)


def build_collar(col, tree):
    cols = 10
    outer_rows, inner_rows = [], []
    levels = ((1.47, 0.020, 0.0), (1.53, 0.030, 0.010), (1.585, 0.036, 0.016))
    for z, margin, flare in levels:
        o_row, i_row = [], []
        for c in range(cols):
            deg = 90.0 + 360.0 * c / cols
            direction = around(deg)
            center = Vector((0.0, -0.092, min(z, 1.52)))
            hit = radial_hit(tree, center, direction)
            out = Vector((direction.x, direction.y, 0.0)).normalized()
            pt = Vector((hit.x, hit.y, z)) + out * (margin + flare)
            o_row.append(pt)
            i_row.append(pt - out * 0.014)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    return new_object(col, "collar", slab(outer_rows, inner_rows, closed=True))


def build_mantle(col, tree):
    rng = random.Random(SEED + 2)
    segments = 14
    rows_z = (1.505, 1.445, 1.365, 1.275)
    rx_list = (0.125, 0.245, 0.315, 0.360)
    ry_list = (0.115, 0.165, 0.195, 0.215)
    outer_rows, inner_rows = [], []
    for r_idx, (z, rx, ry) in enumerate(zip(rows_z, rx_list, ry_list)):
        o_row, i_row = [], []
        for i in range(segments):
            deg = 360.0 * i / segments + 90.0
            phi = math.radians(deg)
            jag = rng.uniform(-0.016, 0.016) if r_idx == len(rows_z) - 1 else 0.0
            pt = Vector((rx * math.cos(phi), WAIST_AXIS_Y - ry * math.sin(phi), z + jag))
            pt = push_out(tree, pt, 0.022)
            out = Vector((pt.x, pt.y - WAIST_AXIS_Y, 0.0)).normalized()
            o_row.append(pt)
            i_row.append(pt - out * 0.012)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    return new_object(col, "mantle", slab(outer_rows, inner_rows, closed=True))


def build_coat(col, tree):
    rng = random.Random(SEED + 5)
    cols = 13
    top_z = 1.42
    waist_z = 1.07
    hem_z = 0.32
    row_specs = [
        (1.42, 0.018, 0.0, 0.0),
        (1.26, 0.018, 0.0, 0.0),
        (1.08, 0.020, 0.0, 0.0),
        (0.92, 0.028, 0.032, 0.024),
        (0.72, 0.036, 0.088, 0.056),
        (0.52, 0.044, 0.148, 0.086),
        (0.33, 0.052, 0.205, 0.112),
    ]
    outer_rows, inner_rows = [], []
    for r_idx, (z, base_pad, flare_x, flare_y) in enumerate(row_specs):
        o_row, i_row = [], []
        open_gap = 10.0 if z >= waist_z else 8.0 + 8.0 * ((waist_z - z) / (waist_z - hem_z))
        start_deg = 90.0 + open_gap
        end_deg = 450.0 - open_gap
        for c in range(cols):
            deg = start_deg + (end_deg - start_deg) * c / (cols - 1)
            direction = around(deg)
            if z >= waist_z:
                center = Vector((0.0, WAIST_AXIS_Y, z))
                hit = radial_hit(tree, center, direction)
                out = Vector((direction.x, direction.y, 0.0)).normalized()
                pt = hit + out * base_pad
            else:
                waist_center = Vector((0.0, WAIST_AXIS_Y, waist_z))
                waist_hit = radial_hit(tree, waist_center, direction)
                out = Vector((direction.x, direction.y, 0.0)).normalized()
                base_pt = waist_hit + out * 0.022
                rx = abs(base_pt.x) + flare_x
                ry = abs(base_pt.y - WAIST_AXIS_Y) + flare_y
                jag = 0.0
                if r_idx == len(row_specs) - 1:
                    jag = rng.uniform(-0.048, 0.042) if c % 2 == 0 else rng.uniform(-0.015, 0.065)
                pt = Vector(
                    (
                        direction.x * (0.165 + flare_x),
                        WAIST_AXIS_Y + direction.y * (0.115 + flare_y),
                        z + jag,
                    )
                )
                pt = push_out(tree, pt, 0.026)
            out_n = Vector((pt.x, pt.y - WAIST_AXIS_Y, 0.0)).normalized()
            o_row.append(pt)
            i_row.append(pt - out_n * 0.012)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    lining_bm = bmesh.new()
    lining_y = WAIST_AXIS_Y + 0.02
    lining_rows = []
    for row, (z, _, _, _) in zip(outer_rows, row_specs):
        if z > waist_z:
            continue
        left = min(row[0].x, row[-1].x) - 0.03
        right = max(row[0].x, row[-1].x) + 0.03
        hem = min(row[0].z, row[-1].z) - 0.02
        lining_rows.append(
            (lining_bm.verts.new((left, lining_y, hem)), lining_bm.verts.new((right, lining_y, hem)))
        )
    for (top_left, top_right), (bottom_left, bottom_right) in zip(lining_rows[:-1], lining_rows[1:]):
        lining_bm.faces.new((top_left, bottom_left, bottom_right, top_right))
    new_object(col, "coat_lining", lining_bm)
    return new_object(col, "coat", slab(outer_rows, inner_rows, closed=False))


def build_sleeves(col, tree):
    rng = random.Random(SEED + 9)
    objs = []
    for side_idx, side in enumerate((-1.0, 1.0)):
        shoulder = Vector((side * 0.285, -0.105, 1.315))
        wrist = Vector((side * 0.495, -0.145, 0.99))
        axis = (wrist - shoulder).normalized()
        up_ref = Vector((0.0, 0.0, 1.0))
        u_dir = axis.cross(up_ref).normalized()
        v_dir = u_dir.cross(axis).normalized()
        rings = 4
        segs = 7
        outer_rows, inner_rows = [], []
        for r in range(rings):
            t = r / (rings - 1)
            center = shoulder.lerp(wrist, t)
            rad = 0.072 - 0.014 * t + (0.012 if r == rings - 1 else 0.0)
            o_row, i_row = [], []
            for s in range(segs):
                ang = 2 * math.pi * s / segs
                radial = u_dir * math.cos(ang) + v_dir * math.sin(ang)
                jag = axis * rng.uniform(-0.022, 0.018) if r == rings - 1 else Vector((0, 0, 0))
                pt = center + radial * rad + jag
                pt = push_out(tree, pt, 0.014)
                o_row.append(pt)
                i_row.append(pt - radial * 0.010)
            outer_rows.append(o_row)
            inner_rows.append(i_row)
        objs.append(new_object(col, f"sleeve_{'left' if side > 0 else 'right'}", slab(outer_rows, inner_rows, closed=True)))
    return objs


def build_boots(col, body, tree):
    verts = [body.matrix_world @ v.co for v in body.data.vertices]
    objs = []
    for side in (-1.0, 1.0):
        levels = ((0.12, 0.008), (0.24, 0.011), (0.36, 0.016), (0.42, 0.020))
        segs = 10
        outer_rows, inner_rows = [], []
        for z, pad in levels:
            nearby = [p for p in verts if side * p.x > 0.06 and abs(p.z - z) < 0.14]
            cx = sum(p.x for p in nearby) / len(nearby)
            cy = sum(p.y for p in nearby) / len(nearby)
            center = Vector((cx, cy, z))
            o_row, i_row = [], []
            for s in range(segs):
                ang = 2 * math.pi * s / segs
                direction = Vector((math.cos(ang), math.sin(ang), 0.0))
                hit = radial_hit(tree, center, direction, 0.18)
                out = (hit - center).normalized()
                pt = hit + out * pad
                o_row.append(pt)
                i_row.append(pt - out * 0.008)
            outer_rows.append(o_row)
            inner_rows.append(i_row)
        objs.append(new_object(col, f"boot_{'left' if side > 0 else 'right'}", slab(outer_rows, inner_rows, closed=True)))
    return objs


def build_belt_and_buckle(col, tree):
    segs = 12
    outer_rows, inner_rows = [], []
    for z in (1.035, 1.115):
        center = Vector((0.0, WAIST_AXIS_Y, z))
        o_row, i_row = [], []
        for i in range(segs):
            hit = radial_hit(tree, center, around(360.0 * i / segs + 90.0))
            out = (hit - center).normalized()
            o_row.append(hit + out * 0.042)
            i_row.append(hit + out * 0.026)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    belt_obj = new_object(col, "belt", slab(outer_rows, inner_rows, closed=True))

    buckle_bm = bmesh.new()
    front = outer_rows[0][0].lerp(outer_rows[1][0], 0.5)
    for x, z, hx, hz in (
        (0.0, 0.040, 0.044, 0.009),
        (0.0, -0.040, 0.044, 0.009),
        (-0.038, 0.0, 0.009, 0.036),
        (0.038, 0.0, 0.009, 0.036),
    ):
        add_box(buckle_bm, front + Vector((x, -0.008, z)), Vector((hx, 0.009, hz)))
    add_box(buckle_bm, front + Vector((0.005, -0.013, 0.0)), Vector((0.004, 0.006, 0.032)))
    buckle_obj = new_object(col, "buckle", buckle_bm)
    return belt_obj, buckle_obj


def point_along(points, t):
    scaled = t * (len(points) - 1)
    index = min(int(scaled), len(points) - 2)
    return points[index].lerp(points[index + 1], scaled - index)


def build_bandolier_and_vials(col, body_bvh, garment_bvh):
    strap_bm = bmesh.new()
    glass_bm = bmesh.new()
    red_bm = bmesh.new()
    green_bm = bmesh.new()
    amber_bm = bmesh.new()
    cork_bm = bmesh.new()

    front_pts = []
    for k in range(6):
        t = k / 5.0
        x = -0.145 + 0.275 * t
        z = 1.48 - 0.37 * t
        origin = Vector((x, -0.50, z))
        hit, normal, _, _ = garment_bvh.ray_cast(origin, Vector((0.0, 1.0, 0.0)), 0.60)
        pt = (hit + Vector((0.0, -0.016, 0.0))) if hit is not None else Vector((x, -0.26, z))
        front_pts.append(pt)
    for a, b in zip(front_pts[:-1], front_pts[1:]):
        add_bar(strap_bm, a, b, 0.042)

    back_pts = []
    for k in range(6):
        t = k / 5.0
        x = 0.125 - 0.265 * t
        z = 1.11 + 0.37 * t
        origin = Vector((x, 0.35, z))
        hit, normal, _, _ = garment_bvh.ray_cast(origin, Vector((0.0, -1.0, 0.0)), 0.60)
        pt = (hit + Vector((0.0, 0.016, 0.0))) if hit is not None else Vector((x, 0.06, z))
        back_pts.append(pt)
    for a, b in zip(back_pts[:-1], back_pts[1:]):
        add_bar(strap_bm, a, b, 0.040)

    liquid_bms = (red_bm, amber_bm, red_bm, green_bm, amber_bm)
    for idx, t in enumerate((0.20, 0.35, 0.50, 0.65, 0.80)):
        rot = Euler((0.0, math.radians(48), 0.0), "XYZ").to_matrix().to_4x4()
        p = point_along(front_pts, t) + Vector((0.0, -0.022, 0.0)) - (rot @ Vector((0, 0, 0.032)))
        add_cylinder(liquid_bms[idx], p, 0.013, 0.013, 0.036, 5, rot)
        add_cylinder(glass_bm, p + (rot @ Vector((0, 0, 0.036))), 0.013, 0.010, 0.022, 5, rot)
        add_cylinder(cork_bm, p + (rot @ Vector((0, 0, 0.056))), 0.009, 0.011, 0.014, 4, rot)

    for idx, t in enumerate((0.18, 0.34)):
        rot = Euler((0.0, math.radians(-48), 0.0), "XYZ").to_matrix().to_4x4()
        p = point_along(back_pts, t) + Vector((0.0, 0.020, 0.0)) - (rot @ Vector((0, 0, 0.028)))
        add_cylinder(amber_bm if idx == 0 else red_bm, p, 0.012, 0.012, 0.032, 5, rot)
        add_cylinder(glass_bm, p + (rot @ Vector((0, 0, 0.032))), 0.012, 0.009, 0.020, 5, rot)
        add_cylinder(cork_bm, p + (rot @ Vector((0, 0, 0.050))), 0.008, 0.010, 0.013, 4, rot)

    hip_left = radial_hit(body_bvh, Vector((0, WAIST_AXIS_Y, 0.96)), around(18.0))
    satchel_center = hip_left + Vector((0.038, -0.015, 0.0))
    satchel_rot = Euler((0.0, 0.0, math.radians(12.0)), "XYZ").to_matrix().to_4x4()
    satchel_bm = bmesh.new()
    add_box(satchel_bm, satchel_center, Vector((0.034, 0.058, 0.084)), satchel_rot)
    add_box(satchel_bm, satchel_center + Vector((0.008, -0.002, 0.046)), Vector((0.038, 0.062, 0.032)), satchel_rot)
    for dy in (-0.020, 0.020):
        vp = satchel_center + Vector((-0.004, dy, 0.072))
        add_cylinder(amber_bm, vp, 0.013, 0.013, 0.044, 5)
        add_cylinder(glass_bm, vp + Vector((0, 0, 0.044)), 0.013, 0.011, 0.026, 5)
        add_cylinder(cork_bm, vp + Vector((0, 0, 0.068)), 0.010, 0.012, 0.015, 4)

    hip_right = radial_hit(body_bvh, Vector((0, WAIST_AXIS_Y, 0.90)), around(164.0))
    flask_pos = hip_right + Vector((-0.052, -0.022, -0.045))
    add_sphere(red_bm, flask_pos, 0.048, 6, 4, 0.92)
    add_cylinder(glass_bm, flask_pos + Vector((0, 0, 0.036)), 0.020, 0.015, 0.054, 5)
    add_cylinder(cork_bm, flask_pos + Vector((0, 0, 0.088)), 0.014, 0.017, 0.018, 4)
    add_cylinder(satchel_bm, flask_pos + Vector((0, 0, 0.034)), 0.032, 0.032, 0.018, 8)
    add_bar(satchel_bm, flask_pos + Vector((0.028, 0.0, 0.04)), hip_right + Vector((-0.02, -0.02, 0.14)), 0.024)

    for ox, oy, oz, liq in (
        (-0.012, -0.062, 0.088, green_bm),
        (-0.042, -0.028, 0.095, amber_bm),
    ):
        vp = hip_right + Vector((ox, oy, oz))
        add_cylinder(liq, vp, 0.017, 0.017, 0.058, 5)
        add_cylinder(glass_bm, vp + Vector((0, 0, 0.058)), 0.017, 0.013, 0.030, 5)
        add_cylinder(cork_bm, vp + Vector((0, 0, 0.086)), 0.012, 0.015, 0.016, 4)

    return (
        new_object(col, "bandolier", strap_bm),
        new_object(col, "satchel", satchel_bm),
        new_object(col, "vials_glass", glass_bm),
        new_object(col, "potions_red", red_bm),
        new_object(col, "potions_green", green_bm),
        new_object(col, "potions_amber", amber_bm),
        new_object(col, "vials_cork", cork_bm),
    )


def front_uv(point):
    px = FRONT_CENTER_PX + point.x / METERS_PER_PIXEL
    py = GROUND_PY - point.z / METERS_PER_PIXEL
    return px / IMAGE_WIDTH, 1.0 - py / IMAGE_HEIGHT


def back_uv(point):
    px = BACK_CENTER_PX - point.x / METERS_PER_PIXEL
    py = GROUND_PY - point.z / METERS_PER_PIXEL
    return px / IMAGE_WIDTH, 1.0 - py / IMAGE_HEIGHT


def body_depth_tree(body):
    points = [body.matrix_world @ v.co for v in body.data.vertices]
    tree = KDTree(len(points))
    for index, point in enumerate(points):
        tree.insert(Vector((point.x, 0.0, point.z)), index)
    tree.balance()
    return tree, points


def local_depth(tree, points, center):
    found = tree.find_n(Vector((center.x, 0.0, center.z)), DEPTH_NEIGHBOURS)
    return sum(points[index].y for _, index, _ in found) / len(found)


def make_atlas_material():
    mat = bpy.data.materials.get(ATLAS_MATERIAL_NAME) or bpy.data.materials.new(ATLAS_MATERIAL_NAME)
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    nodes.clear()
    output = nodes.new("ShaderNodeOutputMaterial")
    shader = nodes.new("ShaderNodeBsdfPrincipled")
    shader.inputs["Roughness"].default_value = 1.0
    shader.inputs["Metallic"].default_value = 0.0
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(ATLAS_PATH), check_existing=True)
    tex.image.reload()
    tex.interpolation = "Closest"
    links = mat.node_tree.links
    links.new(tex.outputs["Color"], shader.inputs["Base Color"])
    links.new(shader.outputs["BSDF"], output.inputs["Surface"])
    mat.use_backface_culling = False
    return mat


def make_color_material(name, color):
    mat = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    nodes.clear()
    output = nodes.new("ShaderNodeOutputMaterial")
    shader = nodes.new("ShaderNodeBsdfPrincipled")
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = 0.9
    shader.inputs["Metallic"].default_value = 0.0
    mat.node_tree.links.new(shader.outputs["BSDF"], output.inputs["Surface"])
    mat.diffuse_color = color
    return mat


def project_atlas(obj, material, tree, points):
    mesh = obj.data
    layer = mesh.uv_layers.get(UV_NAME) or mesh.uv_layers.new(name=UV_NAME)
    mesh.uv_layers.active = layer
    mesh.polygons.foreach_set("use_smooth", [False] * len(mesh.polygons))
    normal_matrix = obj.matrix_world.to_3x3().inverted().transposed()
    for polygon in mesh.polygons:
        normal = (normal_matrix @ polygon.normal).normalized()
        center = obj.matrix_world @ polygon.center
        if obj.name in OPEN_SHEETS:
            from_back = center.y > local_depth(tree, points, center)
        elif normal.y > FACING_THRESHOLD:
            from_back = True
        elif normal.y < -FACING_THRESHOLD:
            from_back = False
        else:
            from_back = center.y > local_depth(tree, points, center)
        to_uv = back_uv if from_back else front_uv
        for loop_index in polygon.loop_indices:
            point = obj.matrix_world @ mesh.vertices[mesh.loops[loop_index].vertex_index].co
            layer.data[loop_index].uv = to_uv(point)
    mesh.materials.clear()
    mesh.materials.append(material)


def render_previews():
    RENDERS_DIR.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.show_specular_highlight = False
    scene.render.resolution_x = 900
    scene.render.resolution_y = 900
    center = Vector((0.0, -0.10, 0.92))
    views = {
        "front": ((0.0, -5.0, 0.92), center, 2.2),
        "back": ((0.0, 5.0, 0.92), center, 2.2),
        "side_right": ((-5.0, -0.10, 0.92), center, 2.2),
        "side_left": ((5.0, -0.10, 0.92), center, 2.2),
        "three_quarter_front": ((2.1, -3.2, 1.25), center, None),
        "three_quarter_back": ((-2.1, 3.2, 1.25), center, None),
        "close_head": ((0.45, -1.05, 1.72), Vector((0.02, -0.12, 1.66)), None),
        "close_waist": ((0.35, -1.45, 1.12), Vector((0.0, -0.12, 1.05)), None),
    }
    for name, (loc, target, ortho) in views.items():
        cam = bpy.data.objects.new(f"Cam_{name}", bpy.data.cameras.new(f"Cam_{name}"))
        scene.collection.objects.link(cam)
        cam.location = loc
        cam.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        if ortho:
            cam.data.type = "ORTHO"
            cam.data.ortho_scale = ortho
        scene.camera = cam
        scene.render.filepath = str(RENDERS_DIR / f"apothecary_{name}.png")
        bpy.ops.render.render(write_still=True)
        bpy.data.objects.remove(cam, do_unlink=True)


def export_mixamo_upload(output_path):
    meshes = [obj for obj in bpy.data.objects if obj.type == "MESH"]
    bpy.ops.object.select_all(action="DESELECT")
    for obj in meshes:
        obj.select_set(True)
    body = bpy.data.objects[BODY_NAME]
    bpy.context.view_layer.objects.active = body
    bpy.ops.object.join()
    body.name = "plague_apothecary"
    bpy.ops.export_scene.fbx(
        filepath=str(output_path),
        use_selection=True,
        object_types={"MESH"},
        apply_scale_options="FBX_SCALE_ALL",
        path_mode="COPY",
        embed_textures=True,
        mesh_smooth_type="FACE",
        add_leaf_bones=False,
    )
    print(f"EXPORTED {output_path} vertices={len(body.data.vertices)}")


def main():
    load_character_base()
    body = apply_mirror_and_repose_arms()
    tree = combined_tree([body])
    col = ensure_collection()

    build_cap_and_beak(col, tree)
    goggles_brass, goggles_lens = build_goggles(col)
    build_face_and_hair(col, tree)
    build_collar(col, tree)
    mantle = build_mantle(col, tree)
    coat = build_coat(col, tree)
    build_sleeves(col, tree)
    _, buckle = build_belt_and_buckle(col, tree)
    garment_bvh = combined_tree([body, mantle, coat])
    _, _, vials_glass, potions_red, potions_green, potions_amber, vials_cork = build_bandolier_and_vials(col, tree, garment_bvh)

    atlas_mat = make_atlas_material()
    color_overrides = {
        goggles_brass.name: make_color_material("apothecary_brass", BRASS_COLOR),
        goggles_lens.name: make_color_material("apothecary_lens", LENS_COLOR),
        buckle.name: make_color_material("apothecary_iron", IRON_COLOR),
        vials_glass.name: make_color_material("apothecary_glass", GLASS_COLOR),
        potions_red.name: make_color_material("apothecary_potion_red", POTION_RED),
        potions_green.name: make_color_material("apothecary_potion_green", POTION_GREEN),
        potions_amber.name: make_color_material("apothecary_potion_amber", POTION_AMBER),
        vials_cork.name: make_color_material("apothecary_cork", CORK_COLOR),
    }

    kd_tree, kd_points = body_depth_tree(body)
    for obj in list(bpy.data.objects):
        if obj.type != "MESH":
            continue
        if obj.name in color_overrides:
            obj.data.materials.clear()
            obj.data.materials.append(color_overrides[obj.name])
        elif obj.name == BODY_NAME or obj.name.startswith(PART_PREFIX):
            project_atlas(obj, atlas_mat, kd_tree, kd_points)

    OUTPUT_BLEND.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT_BLEND))
    bpy.ops.file.make_paths_relative()
    bpy.ops.wm.save_as_mainfile(filepath=str(OUTPUT_BLEND))
    if RENDERS_DIR:
        render_previews()
    print(f"SAVED {OUTPUT_BLEND}")
    export_mixamo_upload(OUTPUT_BLEND.with_suffix(".fbx"))


if __name__ == "__main__":
    main()
