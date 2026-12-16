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
ATLAS_PATH = ROOT / "Models" / "scribe_corvus" / "textures" / "scribe_corvus_atlas.png"
ARGUMENTS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
OUTPUT_BLEND = Path(ARGUMENTS[0]).resolve() if ARGUMENTS else ROOT / "Models" / "scribe_corvus" / "scribe_corvus.blend"
RENDERS_DIR = Path(ARGUMENTS[1]).resolve() if len(ARGUMENTS) > 1 else None

BODY_NAME = "BASE_Low Poly Man"
RENAMED_BODY = "BASE_Low Poly Scribe"
COLLECTION_NAME = "Scribe"
PART_PREFIX = "scribe_"
UV_NAME = "projection"
ATLAS_MATERIAL_NAME = "scribe_atlas"

IMAGE_WIDTH = 1024
IMAGE_HEIGHT = 682
METERS_PER_PIXEL = 1.84 / 662.0
FRONT_CENTER_PX = 283.0
BACK_CENTER_PX = 761.5
GROUND_PY = 668.0
FACING_THRESHOLD = 0.15
DEPTH_NEIGHBOURS = 12
OPEN_SHEETS = {PART_PREFIX + "hood"}

HEAD_CENTER = Vector((0.0, -0.095, 1.665))
WAIST_AXIS_Y = -0.102
WAIST_Z = 1.06
SEED = 47

IRON_COLOR = (0.11, 0.11, 0.11, 1.0)
GLASS_COLOR = (0.34, 0.37, 0.36, 1.0)
INK_COLOR = (0.04, 0.04, 0.05, 1.0)
PAGES_COLOR = (0.52, 0.45, 0.33, 1.0)
SCROLL_CORE_COLOR = (0.14, 0.10, 0.06, 1.0)


def around(degrees, elevation=0.0):
    phi = math.radians(degrees)
    tilt = math.radians(elevation)
    return Vector((math.cos(phi) * math.cos(tilt), -math.sin(phi) * math.cos(tilt), math.sin(tilt)))


def gauss(value, center, width):
    return math.exp(-(((value - center) / width) ** 2))


def is_arm_point(point):
    return (abs(point.x) > 0.215 and point.z >= 1.18) or (abs(point.x) > 0.28 and 0.75 < point.z < 1.50)


def load_character_base():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    with bpy.data.libraries.load(str(BASE_BLEND), link=False) as (source, target):
        target.objects = [BODY_NAME]
    bpy.context.scene.collection.objects.link(target.objects[0])


def reshape_to_scribe():
    body = bpy.data.objects[BODY_NAME]
    bpy.context.view_layer.objects.active = body
    for mod in list(body.modifiers):
        if mod.type == "MIRROR":
            bpy.ops.object.modifier_apply(modifier=mod.name)
    for empty in list(bpy.data.objects):
        if empty.type == "EMPTY":
            bpy.data.objects.remove(empty, do_unlink=True)
    body.name = RENAMED_BODY

    scale_z = 1.760 / 1.800
    arm_rot_angle = math.radians(9.0)

    for vert in body.data.vertices:
        p = body.matrix_world @ vert.co
        p.z = max(0.0, (p.z + 0.009) * scale_z)
        p.y = WAIST_AXIS_Y + (p.y + 0.108) * 0.94

        if not is_arm_point(p):
            shoulder_w = gauss(p.z, 1.44, 0.12)
            waist_w = gauss(p.z, 1.06, 0.12)
            sx = 1.0 - 0.07 * shoulder_w - 0.06 * waist_w
            sy = 1.0 - 0.06 * shoulder_w - 0.05 * waist_w
            if p.z < 0.90:
                t_leg = max(0.0, min(1.0, (0.90 - p.z) / 0.90))
                sx *= 1.0 - 0.23 * (t_leg**0.85)
            p.x *= sx
            p.y = WAIST_AXIS_Y + (p.y - WAIST_AXIS_Y) * sy
        else:
            side = 1.0 if p.x > 0 else -1.0
            pivot = Vector((side * 0.185, WAIST_AXIS_Y, 1.445))
            p.x -= side * 0.012
            weight = min(1.0, max(0.0, (abs(p.x) - 0.175) / 0.08))
            rot = Euler((0.0, -side * arm_rot_angle * weight, 0.0), "XYZ").to_matrix()
            p = pivot + rot @ (p - pivot)
            axis_dir = Vector((side * 0.56, -0.10, -0.82)).normalized()
            rel = p - pivot
            along = axis_dir * rel.dot(axis_dir)
            perp = rel - along
            p = pivot + along * (1.0 - 0.05 * weight) + perp * (1.0 - 0.10 * weight)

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
                if (abs(fc.x) > 0.215 and fc.z >= 1.15) or (abs(fc.x) > 0.26 and fc.z > 0.75):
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


def outside_in_hit(tree, center, direction, max_dist=0.60):
    direction = direction.normalized()
    origin = center + direction * max_dist
    hit, _, _, _ = tree.ray_cast(origin, -direction, max_dist)
    return hit


def radial_clamped_point(tree, center, direction, target_r, margin, max_dist=0.60):
    direction = direction.normalized()
    hit = outside_in_hit(tree, center, direction, max_dist)
    radius = target_r
    if hit is not None:
        hit_r = (hit - center).dot(direction)
        radius = max(radius, hit_r + margin)
    return center + direction * radius


def surface_point(tree, z, deg, offset):
    center = Vector((0.0, WAIST_AXIS_Y, z))
    direction = around(deg)
    hit = outside_in_hit(tree, center, direction, 0.60)
    return (hit + direction * offset) if hit is not None else center + direction * (0.16 + offset)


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


def add_bar(bm, start, end, thickness, depth_scale=1.0):
    start, end = Vector(start), Vector(end)
    direction = end - start
    if direction.length < 1e-5:
        return
    rot = direction.to_track_quat("Z", "Y").to_matrix().to_4x4()
    add_box(bm, (start + end) / 2, Vector((thickness / 2, thickness * depth_scale / 2, direction.length / 2)), rot)


def build_face_and_beard(col, torso_tree):
    bm = bmesh.new()
    bridge = radial_hit(torso_tree, Vector((0, HEAD_CENTER.y, 1.658)), around(90.0))
    base = radial_hit(torso_tree, Vector((0, HEAD_CENTER.y, 1.612)), around(90.0))
    top = bm.verts.new(bridge + Vector((0, -0.003, 0)))
    tip = bm.verts.new(base + Vector((0, -0.024, 0.010)))
    under = bm.verts.new(base + Vector((0, -0.006, -0.002)))
    left = bm.verts.new(base + Vector((-0.015, 0.004, 0.005)))
    right = bm.verts.new(base + Vector((0.015, 0.004, 0.005)))
    root = bm.verts.new(bridge.lerp(base, 0.5) + Vector((0, 0.012, 0)))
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
    face_obj = new_object(col, "face", bm)

    chin_hit = outside_in_hit(torso_tree, Vector((0.0, HEAD_CENTER.y, 1.565)), around(90.0), 0.30)
    chin_y = chin_hit.y if chin_hit is not None else -0.200
    beard_bm = bmesh.new()
    rings = []
    for z, hx, y_front, y_back in (
        (1.600, 0.056, chin_y - 0.006, chin_y + 0.036),
        (1.560, 0.048, chin_y - 0.022, chin_y + 0.028),
        (1.520, 0.030, chin_y - 0.024, chin_y + 0.016),
    ):
        ring = [
            beard_bm.verts.new(Vector((-hx, y_back, z))),
            beard_bm.verts.new(Vector((-hx * 0.65, y_front + 0.008, z))),
            beard_bm.verts.new(Vector((0.0, y_front, z))),
            beard_bm.verts.new(Vector((hx * 0.65, y_front + 0.008, z))),
            beard_bm.verts.new(Vector((hx, y_back, z))),
            beard_bm.verts.new(Vector((0.0, y_back + 0.012, z))),
        ]
        rings.append(ring)
    for r in range(len(rings) - 1):
        n = len(rings[r])
        for i in range(n):
            ni = (i + 1) % n
            beard_bm.faces.new((rings[r][i], rings[r][ni], rings[r + 1][ni], rings[r + 1][i]))
    beard_bm.faces.new(rings[0][::-1])
    tip_v = beard_bm.verts.new(Vector((0.0, chin_y - 0.014, 1.478)))
    last = rings[-1]
    for i in range(len(last)):
        ni = (i + 1) % len(last)
        beard_bm.faces.new((last[i], last[ni], tip_v))
    beard_obj = new_object(col, "beard", beard_bm)
    return face_obj, beard_obj


def build_hood(col, torso_tree):
    cols = 11
    outer_rows, inner_rows = [], []
    row_specs = [
        (1.790, 0.052, 0.068, 0.0, 12.0),
        (1.730, 0.098, 0.130, 0.0, 26.0),
        (1.640, 0.132, 0.156, 0.010, 42.0),
        (1.560, 0.156, 0.168, 0.012, 48.0),
        (1.500, 0.166, 0.154, -0.045, 52.0),
    ]
    for r_idx, (z_base, rx, ry, back_drop, open_gap) in enumerate(row_specs):
        o_row, i_row = [], []
        start_deg = 90.0 + open_gap
        end_deg = 450.0 - open_gap
        for c in range(cols):
            deg = start_deg + (end_deg - start_deg) * c / (cols - 1)
            phi = math.radians(deg)
            back_factor = max(0.0, -math.sin(phi))
            front_factor = max(0.0, math.sin(phi))
            z = z_base - back_drop * (back_factor**1.4)
            if r_idx == 1:
                z -= 0.028 * front_factor
            target = Vector((rx * math.cos(phi), -ry * math.sin(phi), 0.0))
            direction = target.normalized()
            center = Vector((0.0, HEAD_CENTER.y + 0.012, z))
            pt = radial_clamped_point(torso_tree, center, direction, target.length, 0.022, 0.40)
            out = Vector((direction.x, direction.y, 0.22 if r_idx == 0 else 0.0)).normalized()
            o_row.append(pt)
            i_row.append(pt - out * 0.012)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    bm = slab(outer_rows, inner_rows, closed=False)
    peak = Vector((0.0, HEAD_CENTER.y + 0.020, 1.840))
    p_vert = bm.verts.new(peak)
    bm.verts.ensure_lookup_table()
    top_ring = [bm.verts[i] for i in range(cols)]
    for i in range(cols - 1):
        bm.faces.new((top_ring[i], top_ring[i + 1], p_vert))
    return new_object(col, "hood", bm)


def build_robe_and_sleeves(col, torso_tree, body_tree):
    rng = random.Random(SEED + 4)
    segs = 16
    row_specs = [
        (1.48, 0.175, 0.125),
        (1.30, 0.172, 0.132),
        (1.06, 0.158, 0.128),
        (0.86, 0.215, 0.165),
        (0.60, 0.275, 0.202),
        (0.38, 0.315, 0.226),
        (0.20, 0.340, 0.242),
    ]
    outer_rows, inner_rows = [], []
    for r_idx, (z, rx, ry) in enumerate(row_specs):
        o_row, i_row = [], []
        for i in range(segs):
            deg = 360.0 * i / segs + 90.0
            phi = math.radians(deg)
            jag = rng.uniform(-0.042, 0.046) if r_idx == len(row_specs) - 1 else 0.0
            fold = 0.016 * math.sin(i * 2.0) if r_idx >= 3 else 0.0
            offset = Vector(((rx + fold) * math.cos(phi), -(ry + fold) * math.sin(phi), 0.0))
            direction = offset.normalized()
            center = Vector((0.0, WAIST_AXIS_Y, z))
            pt = radial_clamped_point(torso_tree, center, direction, offset.length, 0.020, 0.58)
            pt.z = z + jag
            o_row.append(pt)
            i_row.append(pt - direction * 0.012)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    robe = new_object(col, "robe", slab(outer_rows, inner_rows, closed=True))

    sleeves = []
    for side in (-1.0, 1.0):
        rng_s = random.Random(SEED + (20 if side > 0 else 21))
        shoulder = Vector((side * 0.170, WAIST_AXIS_Y + 0.004, 1.405))
        cuff = Vector((side * 0.485, WAIST_AXIS_Y - 0.042, 1.030))
        axis = (cuff - shoulder).normalized()
        u_dir = axis.cross(Vector((0, 0, 1))).normalized()
        v_dir = u_dir.cross(axis).normalized()
        if v_dir.z < 0:
            v_dir = -v_dir
        segs_s = 7
        s_out, s_in = [], []
        station_specs = [
            (0.00, 0.062, 0.000),
            (0.32, 0.072, 0.025),
            (0.68, 0.070, 0.078),
            (1.00, 0.064, 0.135),
        ]
        for r_idx, (t, base_r, droop) in enumerate(station_specs):
            c = shoulder.lerp(cuff, t)
            o_row, i_row = [], []
            for s in range(segs_s):
                ang = 2 * math.pi * s / segs_s
                radial = u_dir * math.cos(ang) + v_dir * math.sin(ang)
                down_w = max(0.0, -math.sin(ang)) ** 1.3
                rad = base_r + droop * down_w
                jag_axis = rng_s.uniform(-0.026, 0.028) if r_idx == len(station_specs) - 1 else 0.0
                base_pt = c + axis * jag_axis
                pt = radial_clamped_point(body_tree, base_pt, radial, rad, 0.016, 0.24)
                o_row.append(pt)
                i_row.append(pt - radial * 0.010)
            s_out.append(o_row)
            s_in.append(i_row)
        sleeves.append(new_object(col, f"sleeve_{'left' if side > 0 else 'right'}", slab(s_out, s_in, closed=True)))
    return robe, sleeves


def build_mantle(col, robe_sleeves_bvh):
    rng = random.Random(SEED + 12)
    segs = 14
    row_specs = [
        (1.535, 0.145, 0.125, 0.0, 0.0),
        (1.445, 0.248, 0.175, 0.012, 0.022),
        (1.345, 0.340, 0.215, 0.045, 0.105),
    ]
    outer_rows, inner_rows = [], []
    for r_idx, (z_base, rx, ry, front_drop, back_v_drop) in enumerate(row_specs):
        o_row, i_row = [], []
        for i in range(segs):
            deg = 360.0 * i / segs + 90.0
            phi = math.radians(deg)
            front_w = max(0.0, math.sin(phi))
            back_w = max(0.0, -math.sin(phi))
            jag = rng.uniform(-0.016, 0.018) if r_idx == len(row_specs) - 1 else 0.0
            z = z_base - front_drop * (front_w**1.6) - back_v_drop * (back_w**1.6) + jag
            offset = Vector((rx * math.cos(phi), -ry * math.sin(phi), 0.0))
            direction = offset.normalized()
            center = Vector((0.0, WAIST_AXIS_Y, z))
            pt = radial_clamped_point(robe_sleeves_bvh, center, direction, offset.length, 0.020, 0.58)
            pt.z = z
            o_row.append(pt)
            i_row.append(pt - direction * 0.011)
        outer_rows.append(o_row)
        inner_rows.append(i_row)
    return new_object(col, "mantle", slab(outer_rows, inner_rows, closed=True))


def build_gear(col, robe_bvh, mantle_bvh):
    segs = 12
    belt_out, belt_in = [], []
    for z in (1.038, 1.088):
        o_row, i_row = [], []
        for i in range(segs):
            deg = 360.0 * i / segs + 90.0
            direction = around(deg)
            pt = surface_point(robe_bvh, z, deg, 0.016)
            o_row.append(pt)
            i_row.append(pt - direction * 0.014)
        belt_out.append(o_row)
        belt_in.append(i_row)
    belt_bm = slab(belt_out, belt_in, closed=True)

    knot_pos = belt_out[0][0].lerp(belt_out[1][0], 0.5) + Vector((0.0, -0.014, 0.0))
    add_box(belt_bm, knot_pos, Vector((0.026, 0.018, 0.022)))
    for deg_off in (-4.5, 4.5):
        cord_pts = [surface_point(robe_bvh, z, 90.0 + deg_off, 0.016) for z in (1.03, 0.80, 0.55)]
        for a, b in zip(cord_pts[:-1], cord_pts[1:]):
            add_bar(belt_bm, a, b, 0.016)
        tassel_bot = surface_point(robe_bvh, 0.495, 90.0 + deg_off, 0.016)
        tassel_dir = cord_pts[-1] - tassel_bot
        tassel_rot = tassel_dir.to_track_quat("Z", "Y").to_matrix().to_4x4()
        add_cylinder(belt_bm, tassel_bot, 0.016, 0.010, tassel_dir.length, 5, tassel_rot)
    rope_obj = new_object(col, "rope_belt", belt_bm)

    strap_bm = bmesh.new()
    front_pts = []
    for k in range(7):
        t = k / 6.0
        deg = 136.0 - 76.0 * t
        z = 1.495 - 0.365 * t
        front_pts.append(surface_point(mantle_bvh, z, deg, 0.016))
    for a, b in zip(front_pts[:-1], front_pts[1:]):
        add_bar(strap_bm, a, b, 0.038, 0.45)

    back_pts = []
    for k in range(7):
        t = k / 6.0
        deg = 224.0 + 74.0 * t
        z = 1.495 - 0.365 * t
        back_pts.append(surface_point(mantle_bvh, z, deg, 0.016))
    for a, b in zip(back_pts[:-1], back_pts[1:]):
        add_bar(strap_bm, a, b, 0.038, 0.45)

    shoulder_top = front_pts[0].lerp(back_pts[0], 0.5) + Vector((0.0, 0.0, 0.028))
    add_bar(strap_bm, front_pts[0], shoulder_top, 0.038, 0.45)
    add_bar(strap_bm, shoulder_top, back_pts[0], 0.038, 0.45)
    strap_obj = new_object(col, "strap", strap_bm)

    buckle_bm = bmesh.new()
    b_idx = 2
    b_pt = front_pts[b_idx].lerp(front_pts[b_idx + 1], 0.55)
    b_tan = (front_pts[b_idx + 1] - front_pts[b_idx]).normalized()
    b_out = Vector((b_pt.x, b_pt.y - WAIST_AXIS_Y, 0.0)).normalized()
    b_side = b_out.cross(b_tan).normalized()
    b_norm = b_tan.cross(b_side).normalized()
    if b_norm.y > 0:
        b_norm = -b_norm
        b_side = -b_side
    b_rot = Matrix((
        (b_side.x, b_norm.x, b_tan.x, 0.0),
        (b_side.y, b_norm.y, b_tan.y, 0.0),
        (b_side.z, b_norm.z, b_tan.z, 0.0),
        (0.0, 0.0, 0.0, 1.0),
    ))
    b_center = b_pt + b_norm * 0.004
    for lx, lz, hx, hz in (
        (0.0, 0.028, 0.028, 0.006),
        (0.0, -0.028, 0.028, 0.006),
        (-0.024, 0.0, 0.006, 0.024),
        (0.024, 0.0, 0.006, 0.024),
    ):
        add_box(buckle_bm, b_center + (b_rot @ Vector((lx, 0.0, lz))), Vector((hx, 0.006, hz)), b_rot)
    add_box(buckle_bm, b_center + (b_rot @ Vector((0.0, 0.004, 0.0))), Vector((0.022, 0.004, 0.004)), b_rot)
    buckle_obj = new_object(col, "strap_buckle", buckle_bm)

    satchel_bm = bmesh.new()
    hip_l = surface_point(robe_bvh, 0.96, 26.0, 0.0)
    satchel_c = hip_l + Vector((0.044, -0.005, -0.005))
    satchel_rot = Euler((0.0, math.radians(10.0), math.radians(18.0)), "XYZ").to_matrix().to_4x4()
    add_box(satchel_bm, satchel_c, Vector((0.056, 0.095, 0.125)), satchel_rot, taper=0.92)
    add_box(satchel_bm, satchel_c + (satchel_rot @ Vector((0.012, 0.0, 0.060))), Vector((0.052, 0.098, 0.045)), satchel_rot)
    for sy in (-0.048, 0.048):
        add_box(satchel_bm, satchel_c + (satchel_rot @ Vector((0.056, sy, 0.015))), Vector((0.008, 0.012, 0.075)), satchel_rot)
    satchel_obj = new_object(col, "satchel", satchel_bm)

    scrolls_bm = bmesh.new()
    cores_bm = bmesh.new()
    scroll_specs = (
        (Vector((-0.024, -0.040, 0.095)), 0.022, 0.148, (4.0, -4.0, 0.0)),
        (Vector((0.008, 0.002, 0.095)), 0.024, 0.184, (-3.0, 7.0, 0.0)),
        (Vector((0.036, 0.038, 0.092)), 0.021, 0.136, (6.0, 14.0, 0.0)),
    )
    for local_off, rad, height, ang_deg in scroll_specs:
        s_rot = satchel_rot @ Euler([math.radians(a) for a in ang_deg], "XYZ").to_matrix().to_4x4()
        s_base = satchel_c + (satchel_rot @ local_off)
        add_cylinder(scrolls_bm, s_base, rad, rad * 1.05, height, 6, s_rot)
        add_cylinder(cores_bm, s_base + (s_rot @ Vector((0, 0, height - 0.004))), rad * 0.45, rad * 0.45, 0.008, 5, s_rot)
    scrolls_obj = new_object(col, "scrolls", scrolls_bm)
    cores_obj = new_object(col, "scroll_cores", cores_bm)

    book_bm = bmesh.new()
    pages_bm = bmesh.new()
    hip_r = surface_point(robe_bvh, 0.93, 158.0, 0.0)
    book_c = hip_r + Vector((-0.030, -0.004, 0.0))
    book_rot = Euler((math.radians(4.0), math.radians(-14.0), math.radians(-16.0)), "XYZ").to_matrix().to_4x4()
    add_box(pages_bm, book_c, Vector((0.026, 0.072, 0.100)), book_rot)
    for sx in (-0.028, 0.028):
        add_box(book_bm, book_c + (book_rot @ Vector((sx, 0.0, 0.0))), Vector((0.008, 0.078, 0.106)), book_rot)
    add_box(book_bm, book_c + (book_rot @ Vector((0.0, 0.072, 0.0))), Vector((0.034, 0.009, 0.106)), book_rot)
    for sz in (-0.050, 0.050):
        add_box(book_bm, book_c + (book_rot @ Vector((0.0, 0.0, sz))), Vector((0.039, 0.082, 0.011)), book_rot)
    book_obj = new_object(col, "book", book_bm)
    pages_obj = new_object(col, "book_pages", pages_bm)

    ink_bm = bmesh.new()
    glass_bm = bmesh.new()
    cap_bm = bmesh.new()
    ink_anchor = surface_point(robe_bvh, 0.94, 121.0, 0.022)
    add_cylinder(ink_bm, ink_anchor - Vector((0, 0, 0.056)), 0.034, 0.032, 0.052, 6)
    add_cylinder(glass_bm, ink_anchor - Vector((0, 0, 0.004)), 0.032, 0.016, 0.022, 6)
    add_cylinder(glass_bm, ink_anchor + Vector((0, 0, 0.018)), 0.016, 0.018, 0.018, 6)
    add_cylinder(cap_bm, ink_anchor + Vector((0, 0, 0.034)), 0.019, 0.019, 0.012, 6)
    belt_hook = Vector((ink_anchor.x, ink_anchor.y + 0.012, 1.055))
    add_bar(cap_bm, ink_anchor + Vector((0, 0, 0.042)), belt_hook, 0.009)
    ink_obj = new_object(col, "inkwell_ink", ink_bm)
    glass_obj = new_object(col, "inkwell_glass", glass_bm)
    cap_obj = new_object(col, "inkwell_cap", cap_bm)

    return (
        rope_obj,
        strap_obj,
        buckle_obj,
        satchel_obj,
        scrolls_obj,
        cores_obj,
        book_obj,
        pages_obj,
        ink_obj,
        glass_obj,
        cap_obj,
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
        "front": ((0.0, -5.0, 0.92), center, 2.20),
        "back": ((0.0, 5.0, 0.92), center, 2.20),
        "side_right": ((-5.0, -0.10, 0.92), center, 2.20),
        "side_left": ((5.0, -0.10, 0.92), center, 2.20),
        "three_quarter_front": ((2.1, -3.2, 1.22), center, None),
        "three_quarter_back": ((-2.1, 3.2, 1.22), center, None),
        "close_head": ((0.42, -1.05, 1.66), Vector((0.0, -0.10, 1.60)), None),
        "close_waist": ((0.35, -1.55, 1.08), Vector((0.0, -0.10, 1.06)), None),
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
        scene.render.filepath = str(RENDERS_DIR / f"scribe_{name}.png")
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
    body.name = "scribe_corvus"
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
    body = reshape_to_scribe()
    body_tree = combined_tree([body], exclude_arms=False)
    torso_tree = combined_tree([body], exclude_arms=True)
    col = ensure_collection()

    build_face_and_beard(col, torso_tree)
    build_hood(col, torso_tree)
    robe, sleeves = build_robe_and_sleeves(col, torso_tree, body_tree)
    robe_bvh = combined_tree([robe])
    robe_sleeves_bvh = combined_tree([robe] + sleeves)
    mantle = build_mantle(col, robe_sleeves_bvh)
    mantle_bvh = combined_tree([robe, mantle])
    _, _, buckle, _, _, cores, _, pages, ink, glass, cap = build_gear(col, robe_bvh, mantle_bvh)

    atlas_mat = make_atlas_material()
    iron_mat = make_color_material("scribe_iron", IRON_COLOR)
    color_overrides = {
        buckle.name: iron_mat,
        cores.name: make_color_material("scribe_scroll_core", SCROLL_CORE_COLOR),
        pages.name: make_color_material("scribe_pages", PAGES_COLOR),
        ink.name: make_color_material("scribe_ink", INK_COLOR),
        glass.name: make_color_material("scribe_glass", GLASS_COLOR),
        cap.name: iron_mat,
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
