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
ATLAS_PATH = ROOT / "Models" / "nurse" / "textures" / "nurse_atlas.png"
ARGUMENTS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
OUTPUT_BLEND = Path(ARGUMENTS[0]).resolve() if ARGUMENTS else ROOT / "Models" / "nurse" / "nurse.blend"
RENDERS_DIR = Path(ARGUMENTS[1]).resolve() if len(ARGUMENTS) > 1 else None

BODY_NAME = "BASE_Low Poly Man"
RENAMED_BODY = "BASE_Low Poly Woman"
COLLECTION_NAME = "Nurse"
PART_PREFIX = "nurse_"
UV_NAME = "projection"
ATLAS_MATERIAL_NAME = "nurse_atlas"

IMAGE_WIDTH = 1024
IMAGE_HEIGHT = 682
METERS_PER_PIXEL = 1.68 / 658.0
FRONT_CENTER_PX = 282.5
BACK_CENTER_PX = 761.5
GROUND_PY = 670.0
FACING_THRESHOLD = 0.15
DEPTH_NEIGHBOURS = 12

HEAD_CENTER = Vector((0.0, -0.085, 1.565))
WAIST_AXIS_Y = -0.098
WAIST_Z = 1.04
SEED = 31

IRON_COLOR = (0.07, 0.07, 0.07, 1.0)
GLASS_COLOR = (0.30, 0.34, 0.32, 1.0)
POTION_GREEN = (0.14, 0.24, 0.10, 1.0)
POTION_AMBER = (0.36, 0.19, 0.06, 1.0)
CORK_COLOR = (0.34, 0.24, 0.14, 1.0)


def around(degrees, elevation=0.0):
    phi = math.radians(degrees)
    tilt = math.radians(elevation)
    return Vector((math.cos(phi) * math.cos(tilt), -math.sin(phi) * math.cos(tilt), math.sin(tilt)))


def gauss(value, center, width):
    return math.exp(-(((value - center) / width) ** 2))


def is_arm_point(point):
    return (abs(point.x) > 0.205 and point.z >= 1.10) or (abs(point.x) > 0.28 and 0.70 < point.z < 1.40)


def load_character_base():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    with bpy.data.libraries.load(str(BASE_BLEND), link=False) as (source, target):
        target.objects = [BODY_NAME]
    bpy.context.scene.collection.objects.link(target.objects[0])


def reshape_to_feminine():
    body = bpy.data.objects[BODY_NAME]
    bpy.context.view_layer.objects.active = body
    for mod in list(body.modifiers):
        if mod.type == "MIRROR":
            bpy.ops.object.modifier_apply(modifier=mod.name)
    for empty in list(bpy.data.objects):
        if empty.type == "EMPTY":
            bpy.data.objects.remove(empty, do_unlink=True)
    body.name = RENAMED_BODY

    scale_z = 1.645 / 1.800
    arm_rot_angle = math.radians(7.5)

    for vert in body.data.vertices:
        p = body.matrix_world @ vert.co
        p.z = max(0.0, (p.z + 0.009) * scale_z)
        p.y = WAIST_AXIS_Y + (p.y + 0.108) * 0.90

        if not is_arm_point(p):
            shoulder_w = gauss(p.z, 1.34, 0.11)
            waist_w = gauss(p.z, 1.04, 0.10)
            hip_w = gauss(p.z, 0.85, 0.10)
            head_w = 1.0 if p.z > 1.44 else 0.0

            sx = 1.0 - 0.16 * shoulder_w - 0.24 * waist_w + 0.06 * hip_w - 0.12 * head_w
            sy = 1.0 - 0.10 * shoulder_w - 0.16 * waist_w + 0.04 * hip_w
            if p.z < 0.85:
                t_leg = max(0.0, min(1.0, (0.85 - p.z) / 0.85))
                sx *= 1.0 - 0.37 * (t_leg**0.85)
            p.x *= sx
            p.y = WAIST_AXIS_Y + (p.y - WAIST_AXIS_Y) * sy

            bust_w = gauss(p.z, 1.24, 0.065)
            if bust_w > 0.05 and p.y < WAIST_AXIS_Y - 0.02 and abs(p.x) < 0.14:
                mound = math.exp(-(((abs(p.x) - 0.052) / 0.055) ** 2))
                p.y -= 0.024 * bust_w * mound
            if hip_w > 0.1 and p.y > WAIST_AXIS_Y:
                p.y += 0.012 * hip_w
        else:
            side = 1.0 if p.x > 0 else -1.0
            pivot = Vector((side * 0.175, WAIST_AXIS_Y, 1.335))
            p.x -= side * 0.024
            weight = min(1.0, max(0.0, (abs(p.x) - 0.165) / 0.08))
            rot = Euler((0.0, -side * arm_rot_angle * weight, 0.0), "XYZ").to_matrix()
            p = pivot + rot @ (p - pivot)
            axis_dir = Vector((side * 0.56, -0.10, -0.82)).normalized()
            rel = p - pivot
            along = axis_dir * rel.dot(axis_dir)
            perp = rel - along
            along_scale = 1.0 - 0.14 * weight
            perp_scale = 1.0 - 0.22 * weight
            p = pivot + along * along_scale + perp * perp_scale

        vert.co = body.matrix_world.inverted() @ p
    body.data.update()
    return body


def combined_tree(objects, exclude_arms=False):
    bm = bmesh.new()
    for obj in objects:
        temp = bmesh.new()
        temp.from_mesh(obj.data)
        temp.transform(obj.matrix_world)
        verts = [bm.verts.new(v.co) for v in temp.verts]
        for face in temp.faces:
            if exclude_arms:
                fc = face.calc_center_median()
                if (abs(fc.x) > 0.20 and fc.z >= 1.08) or (abs(fc.x) > 0.24 and fc.z > 0.72):
                    continue
            try:
                bm.faces.new([verts[v.index] for v in face.verts])
            except ValueError:
                pass
        temp.free()
    tree = BVHTree.FromBMesh(bm)
    bm.free()
    return tree


def radial_hit(tree, center, direction, max_dist=0.45):
    direction = direction.normalized()
    hit, _, _, _ = tree.ray_cast(center, direction, max_dist)
    return hit if hit is not None else center + direction * 0.10


def outside_in_hit(tree, center, direction, max_dist=0.55):
    direction = direction.normalized()
    origin = center + direction * max_dist
    hit, _, _, _ = tree.ray_cast(origin, -direction, max_dist)
    return hit


def radial_clamped_point(tree, center, direction, target_r, margin, max_dist=0.55):
    direction = direction.normalized()
    hit = outside_in_hit(tree, center, direction, max_dist)
    radius = target_r
    if hit is not None:
        hit_r = (hit - center).dot(direction)
        radius = max(radius, hit_r + margin)
    return center + direction * radius


def ensure_collection():
    old = bpy.data.collections.get(COLLECTION_NAME)
    if old:
        for obj in list(old.objects):
            if obj.name != RENAMED_BODY:
                bpy.data.objects.remove(obj, do_unlink=True)
        return old
    col = bpy.data.collections.new(COLLECTION_NAME)
    bpy.context.scene.collection.children.link(col)
    return col


def new_object(col, name, bm):
    data = bpy.data.meshes.new(PART_PREFIX + name)
    bm.normal_update()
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
            bm.faces.new((outer[r][c], outer[r][n], outer[r + 1][n], outer[r + 1][c]))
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


def add_bar(bm, start, end, thickness):
    start, end = Vector(start), Vector(end)
    direction = end - start
    if direction.length < 1e-5:
        return
    rot = direction.to_track_quat("Z", "Y").to_matrix().to_4x4()
    add_box(bm, (start + end) / 2, Vector((thickness / 2, thickness / 2, direction.length / 2)), rot)


def build_face(col, tree):
    bm = bmesh.new()
    bridge = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.565)), around(90.0))
    base = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.522)), around(90.0))
    top = bm.verts.new(bridge + Vector((0, -0.003, 0)))
    tip = bm.verts.new(base + Vector((0, -0.020, 0.008)))
    under = bm.verts.new(base + Vector((0, -0.005, -0.001)))
    left = bm.verts.new(base + Vector((-0.013, 0.003, 0.004)))
    right = bm.verts.new(base + Vector((0.013, 0.003, 0.004)))
    root = bm.verts.new(bridge.lerp(base, 0.5) + Vector((0, 0.010, 0)))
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
        bm.faces.new(face)
    return new_object(col, "face", bm)


def build_wimple(col, torso_tree):
    segs = 12
    outer_rows, inner_rows = [], []
    for z_base, front_drop, pad in ((1.380, 0.0, 0.015), (1.430, 0.025, 0.014), (1.478, 0.050, 0.010)):
        o_row, i_row = [], []
        for i in range(segs):
            deg = 360.0 * i / segs + 90.0
            phi = math.radians(deg)
            front_w = max(0.0, math.sin(phi))
            z = z_base - front_drop * (front_w**1.6)
            center = Vector((0.0, HEAD_CENTER.y, z))
            direction = around(deg)
            hit = outside_in_hit(torso_tree, center, direction, 0.30)
            pt = (hit + direction * pad) if hit is not None else center + direction * 0.075
            o_row.append(pt)
            i_row.append(pt - direction * 0.009)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    return new_object(col, "wimple", slab(outer_rows, inner_rows, closed=True))


def build_veil(col, torso_tree):
    cols = 11
    outer_rows, inner_rows = [], []
    row_specs = [
        (1.646, 0.052, 0.058, 0.0),
        (1.612, 0.094, 0.104, 0.0),
        (1.520, 0.115, 0.125, 0.010),
        (1.420, 0.162, 0.152, 0.025),
        (1.335, 0.192, 0.172, 0.095),
    ]
    for r_idx, (z_base, rx, ry, back_v_drop) in enumerate(row_specs):
        o_row, i_row = [], []
        open_gap = 14.0 if r_idx == 0 else (38.0 if r_idx == 1 else (46.0 if r_idx == 2 else 54.0))
        start_deg = 90.0 + open_gap
        end_deg = 450.0 - open_gap
        for c in range(cols):
            deg = start_deg + (end_deg - start_deg) * c / (cols - 1)
            phi = math.radians(deg)
            back_factor = max(0.0, -math.sin(phi))
            z = z_base - back_v_drop * (back_factor**1.6)
            target = Vector((rx * math.cos(phi), -ry * math.sin(phi), 0.0))
            direction = target.normalized()
            center = Vector((0.0, HEAD_CENTER.y, z))
            pt = radial_clamped_point(torso_tree, center, direction, target.length, 0.018, 0.35)
            out = Vector((direction.x, direction.y, 0.18 if r_idx == 0 else 0.0)).normalized()
            o_row.append(pt)
            i_row.append(pt - out * 0.010)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    bm = slab(outer_rows, inner_rows, closed=False)
    crown = Vector((0.0, HEAD_CENTER.y + 0.008, 1.656))
    c_vert = bm.verts.new(crown)
    bm.verts.ensure_lookup_table()
    top_ring = [bm.verts[i] for i in range(cols)]
    for i in range(cols - 1):
        bm.faces.new((top_ring[i], top_ring[i + 1], c_vert))
    return new_object(col, "veil", bm)


def build_dress_and_sleeves(col, torso_tree, body_tree):
    rng = random.Random(SEED + 4)
    segs = 16
    row_specs = [
        (1.38, 0.158, 0.114),
        (1.24, 0.144, 0.114),
        (1.04, 0.120, 0.100),
        (0.86, 0.180, 0.142),
        (0.62, 0.245, 0.182),
        (0.38, 0.295, 0.216),
        (0.20, 0.330, 0.240),
    ]
    outer_rows, inner_rows = [], []
    for r_idx, (z, rx, ry) in enumerate(row_specs):
        o_row, i_row = [], []
        for i in range(segs):
            deg = 360.0 * i / segs + 90.0
            phi = math.radians(deg)
            jag = rng.uniform(-0.022, 0.026) if r_idx == len(row_specs) - 1 else 0.0
            fold = 0.014 * math.sin(i * 3.0) if r_idx >= 3 else 0.0
            offset = Vector(((rx + fold) * math.cos(phi), -(ry + fold) * math.sin(phi), 0.0))
            direction = offset.normalized()
            center = Vector((0.0, WAIST_AXIS_Y, z))
            pt = radial_clamped_point(torso_tree, center, direction, offset.length, 0.018, 0.55)
            pt.z = z + jag
            o_row.append(pt)
            i_row.append(pt - direction * 0.010)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    dress = new_object(col, "dress", slab(outer_rows, inner_rows, closed=True))

    sleeves = []
    for side in (-1.0, 1.0):
        shoulder = Vector((side * 0.148, WAIST_AXIS_Y + 0.004, 1.332))
        elbow = Vector((side * 0.340, WAIST_AXIS_Y - 0.020, 1.115))
        axis = (elbow - shoulder).normalized()
        u_dir = axis.cross(Vector((0, 0, 1))).normalized()
        v_dir = u_dir.cross(axis).normalized()
        segs_s = 7
        s_out, s_in = [], []
        for t, rad in ((0.0, 0.046), (0.24, 0.058), (0.62, 0.052), (1.0, 0.044)):
            c = shoulder.lerp(elbow, t)
            o_row, i_row = [], []
            for s in range(segs_s):
                ang = 2 * math.pi * s / segs_s
                radial = u_dir * math.cos(ang) + v_dir * math.sin(ang)
                pt = radial_clamped_point(body_tree, c, radial, rad, 0.014, 0.16)
                o_row.append(pt)
                i_row.append(pt - radial * 0.009)
            s_out.append(o_row)
            s_in.append(i_row)
        sleeves.append(new_object(col, f"sleeve_{'left' if side > 0 else 'right'}", slab(s_out, s_in, closed=True)))
    return dress, sleeves


def build_apron(col, dress_tree):
    rng = random.Random(SEED + 10)

    bib_cols = 5
    bib_out, bib_in = [], []
    for z, span_deg in ((1.35, 34.0), (1.25, 38.0), (1.14, 36.0), (1.04, 35.0)):
        o_row, i_row = [], []
        center = Vector((0.0, WAIST_AXIS_Y, z))
        for c in range(bib_cols):
            deg = 90.0 - span_deg + 2 * span_deg * c / (bib_cols - 1)
            direction = around(deg)
            hit = outside_in_hit(dress_tree, center, direction, 0.55)
            pt = (hit + direction * 0.013) if hit is not None else center + direction * 0.12
            o_row.append(pt)
            i_row.append(pt - direction * 0.008)
        bib_out.append(o_row)
        bib_in.append(i_row)
    apron_bib = new_object(col, "apron_bib", slab(bib_out, bib_in, closed=False))

    front_cols = 9
    f_out, f_in = [], []
    for r_idx, (z, span_deg) in enumerate(((1.05, 42.0), (0.86, 44.0), (0.60, 44.0), (0.35, 43.0))):
        o_row, i_row = [], []
        center = Vector((0.0, WAIST_AXIS_Y, z))
        for c in range(front_cols):
            deg = 90.0 - span_deg + 2 * span_deg * c / (front_cols - 1)
            direction = around(deg)
            jag = rng.uniform(-0.022, 0.026) if r_idx == 3 else 0.0
            hit = outside_in_hit(dress_tree, center, direction, 0.55)
            pt = (hit + direction * 0.015) if hit is not None else center + direction * 0.16
            pt.z = z + jag
            o_row.append(pt)
            i_row.append(pt - direction * 0.009)
        f_out.append(o_row)
        f_in.append(i_row)
    apron_front = new_object(col, "apron_front", slab(f_out, f_in, closed=False))

    back_cols = 7
    b_out, b_in = [], []
    for r_idx, (z, span_deg) in enumerate(((1.04, 30.0), (0.84, 31.0), (0.58, 31.0), (0.36, 30.0))):
        o_row, i_row = [], []
        center = Vector((0.0, WAIST_AXIS_Y, z))
        for c in range(back_cols):
            deg = 270.0 - span_deg + 2 * span_deg * c / (back_cols - 1)
            direction = around(deg)
            jag = rng.uniform(-0.018, 0.020) if r_idx == 3 else 0.0
            hit = outside_in_hit(dress_tree, center, direction, 0.55)
            pt = (hit + direction * 0.015) if hit is not None else center + direction * 0.16
            pt.z = z + jag
            o_row.append(pt)
            i_row.append(pt - direction * 0.009)
        b_out.append(o_row)
        b_in.append(i_row)
    apron_back = new_object(col, "apron_back", slab(b_out, b_in, closed=False))
    return apron_bib, apron_front, apron_back


def surface_point(tree, z, deg, offset):
    center = Vector((0.0, WAIST_AXIS_Y, z))
    direction = around(deg)
    hit = outside_in_hit(tree, center, direction, 0.55)
    return (hit + direction * offset) if hit is not None else center + direction * (0.14 + offset)


def build_gear(col, garment_bvh):
    segs = 12
    belt_out, belt_in = [], []
    for z in (1.015, 1.080):
        o_row, i_row = [], []
        for i in range(segs):
            deg = 360.0 * i / segs + 90.0
            direction = around(deg)
            pt = surface_point(garment_bvh, z, deg, 0.014)
            o_row.append(pt)
            i_row.append(pt - direction * 0.012)
        belt_out.append(o_row)
        belt_in.append(i_row)
    belt_obj = new_object(col, "belt", slab(belt_out, belt_in, closed=True))

    buckle_bm = bmesh.new()
    front = belt_out[0][0].lerp(belt_out[1][0], 0.5)
    for x, z, hx, hz in (
        (0.0, 0.030, 0.032, 0.007),
        (0.0, -0.030, 0.032, 0.007),
        (-0.028, 0.0, 0.007, 0.026),
        (0.028, 0.0, 0.007, 0.026),
    ):
        add_box(buckle_bm, front + Vector((x, -0.006, z)), Vector((hx, 0.007, hz)))
    add_box(buckle_bm, front + Vector((0.003, -0.010, 0.0)), Vector((0.003, 0.005, 0.024)))
    buckle_obj = new_object(col, "buckle", buckle_bm)

    rope_bm = bmesh.new()
    back_knot = belt_out[0][segs // 2].lerp(belt_out[1][segs // 2], 0.5) + Vector((0.0, 0.014, 0.0))
    add_box(rope_bm, back_knot, Vector((0.030, 0.016, 0.020)))
    for deg_offset in (-6.0, 6.0):
        tail_pts = [surface_point(garment_bvh, z, 270.0 + deg_offset, 0.016) for z in (1.03, 0.94, 0.84, 0.72)]
        for a, b in zip(tail_pts[:-1], tail_pts[1:]):
            add_bar(rope_bm, a, b, 0.016)
    rope_obj = new_object(col, "back_tie", rope_bm)

    strap_bm = bmesh.new()
    front_pts = []
    for k in range(6):
        t = k / 5.0
        deg = 44.0 + 92.0 * t
        z = 1.35 - 0.31 * t
        front_pts.append(surface_point(garment_bvh, z, deg, 0.015))
    for a, b in zip(front_pts[:-1], front_pts[1:]):
        add_bar(strap_bm, a, b, 0.026)

    back_pts = []
    for k in range(6):
        t = k / 5.0
        deg = 316.0 - 60.0 * t
        z = 1.35 - 0.30 * t
        back_pts.append(surface_point(garment_bvh, z, deg, 0.015))
    for a, b in zip(back_pts[:-1], back_pts[1:]):
        add_bar(strap_bm, a, b, 0.026)

    shoulder_top = front_pts[0].lerp(back_pts[0], 0.5) + Vector((0.0, 0.0, 0.024))
    add_bar(strap_bm, front_pts[0], shoulder_top, 0.026)
    add_bar(strap_bm, shoulder_top, back_pts[0], 0.026)
    strap_obj = new_object(col, "strap", strap_bm)

    satchel_bm = bmesh.new()
    hit_r = surface_point(garment_bvh, 0.92, 162.0, 0.0)
    satchel_c = hit_r + Vector((-0.036, -0.014, 0.0))
    satchel_rot = Euler((0.0, math.radians(-10.0), math.radians(-14.0)), "XYZ").to_matrix().to_4x4()
    add_box(satchel_bm, satchel_c, Vector((0.036, 0.068, 0.086)), satchel_rot)
    add_box(satchel_bm, satchel_c + Vector((-0.008, -0.004, 0.042)), Vector((0.040, 0.072, 0.032)), satchel_rot)

    hip_l = surface_point(garment_bvh, 0.96, 20.0, 0.0)
    holster_c = hip_l + Vector((0.038, 0.012, -0.115))
    holster_rot = Euler((0.0, math.radians(14.0), 0.0), "XYZ").to_matrix().to_4x4()
    add_cylinder(satchel_bm, holster_c - (holster_rot @ Vector((0, 0, 0.075))), 0.034, 0.038, 0.140, 8, holster_rot)

    glass_bm = bmesh.new()
    green_bm = bmesh.new()
    amber_bm = bmesh.new()
    cork_bm = bmesh.new()

    bottle_base = holster_c + (holster_rot @ Vector((0, 0, 0.055)))
    add_cylinder(green_bm, bottle_base, 0.022, 0.022, 0.032, 7, holster_rot)
    add_cylinder(glass_bm, bottle_base + (holster_rot @ Vector((0, 0, 0.032))), 0.022, 0.014, 0.034, 7, holster_rot)
    add_cylinder(cork_bm, bottle_base + (holster_rot @ Vector((0, 0, 0.064))), 0.012, 0.014, 0.018, 6, holster_rot)

    for deg_v, oz, liq in (
        (60.0, -0.044, amber_bm),
        (38.0, -0.048, green_bm),
    ):
        vp = surface_point(garment_bvh, 1.00, deg_v, 0.024) + Vector((0, 0, oz))
        add_cylinder(liq, vp, 0.018, 0.018, 0.062, 7)
        add_cylinder(glass_bm, vp + Vector((0, 0, 0.062)), 0.018, 0.012, 0.030, 7)
        add_cylinder(cork_bm, vp + Vector((0, 0, 0.090)), 0.010, 0.013, 0.015, 6)
        add_cylinder(satchel_bm, vp + Vector((0, 0, 0.044)), 0.021, 0.021, 0.014, 7)

    satchel_obj = new_object(col, "satchel_holster", satchel_bm)
    return (
        belt_obj,
        buckle_obj,
        rope_obj,
        strap_obj,
        satchel_obj,
        new_object(col, "vials_glass", glass_bm),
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
        if normal.y > FACING_THRESHOLD:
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
    center = Vector((0.0, -0.09, 0.86))
    views = {
        "front": ((0.0, -5.0, 0.86), center, 2.05),
        "back": ((0.0, 5.0, 0.86), center, 2.05),
        "side_right": ((-5.0, -0.09, 0.86), center, 2.05),
        "side_left": ((5.0, -0.09, 0.86), center, 2.05),
        "three_quarter_front": ((2.0, -3.1, 1.15), center, None),
        "three_quarter_back": ((-2.0, 3.1, 1.15), center, None),
        "close_head": ((0.40, -1.00, 1.56), Vector((0.0, -0.10, 1.50)), None),
        "close_waist": ((0.30, -1.45, 1.05), Vector((0.0, -0.10, 1.02)), None),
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
        scene.render.filepath = str(RENDERS_DIR / f"nurse_{name}.png")
        bpy.ops.render.render(write_still=True)
        bpy.data.objects.remove(cam, do_unlink=True)


def export_mixamo_upload(output_path):
    meshes = [obj for obj in bpy.data.objects if obj.type == "MESH"]
    bpy.ops.object.select_all(action="DESELECT")
    for obj in meshes:
        obj.select_set(True)
    body = bpy.data.objects[RENAMED_BODY]
    bpy.context.view_layer.objects.active = body
    bpy.ops.object.join()
    body.name = "nurse"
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
    body = reshape_to_feminine()
    body_tree = combined_tree([body], exclude_arms=False)
    torso_tree = combined_tree([body], exclude_arms=True)
    col = ensure_collection()

    build_face(col, torso_tree)
    build_wimple(col, torso_tree)
    build_veil(col, torso_tree)
    dress, _ = build_dress_and_sleeves(col, torso_tree, body_tree)
    dress_bvh = combined_tree([dress])
    bib, front_apron, back_apron = build_apron(col, dress_bvh)
    garment_bvh = combined_tree([dress, bib, front_apron, back_apron])
    _, buckle, _, _, _, vials_glass, potions_green, potions_amber, vials_cork = build_gear(col, garment_bvh)

    atlas_mat = make_atlas_material()
    color_overrides = {
        buckle.name: make_color_material("nurse_iron", IRON_COLOR),
        vials_glass.name: make_color_material("nurse_glass", GLASS_COLOR),
        potions_green.name: make_color_material("nurse_potion_green", POTION_GREEN),
        potions_amber.name: make_color_material("nurse_potion_amber", POTION_AMBER),
        vials_cork.name: make_color_material("nurse_cork", CORK_COLOR),
    }

    kd_tree, kd_points = body_depth_tree(body)
    for obj in list(bpy.data.objects):
        if obj.type != "MESH":
            continue
        if obj.name in color_overrides:
            obj.data.materials.clear()
            obj.data.materials.append(color_overrides[obj.name])
        elif obj.name == RENAMED_BODY or obj.name.startswith(PART_PREFIX):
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
