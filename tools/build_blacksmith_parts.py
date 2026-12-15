import math

import bmesh
import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree

BODY_NAME = "BASE_Low Poly Man"
COLLECTION_NAME = "Collection 1"
PART_PREFIX = "blacksmith_"

HEAD_CENTER = Vector((0.0, -0.09, 1.70))
WAIST_AXIS_Y = -0.108

BANDANA_SEGMENTS = 16
BANDANA_ELEVATIONS = (None, 42.0, 64.0, 80.0)
BANDANA_FRONT_ELEVATION = 24.0
BANDANA_BACK_ELEVATION = 6.0
BANDANA_OFFSET = 0.012
BANDANA_THICKNESS = 0.007

BEARD_ROWS = (1.690, 1.660, 1.630, 1.600, 1.575)
BEARD_SPAN_DEGREES = (8.0, 172.0)
BEARD_COLUMNS = 11
BEARD_TOP_THICKNESS = 0.006
BEARD_CHIN_THICKNESS = 0.030
BEARD_TIP_DROP = 0.022

BELT_BOTTOM = 1.022
BELT_TOP = 1.080
BELT_SEGMENTS = 16
BELT_OFFSET = 0.016
BELT_THICKNESS = 0.010

APRON_TOP = 1.045
APRON_THICKNESS = 0.006
APRON_CLEARANCE = 0.014
FRONT_PANEL_DEGREES = (-14.0, 194.0)
FRONT_PANEL_COLUMNS = 13
FRONT_PANEL_HEM_SIDE = 0.700
FRONT_PANEL_HEM_CENTER = 0.545
FRONT_PANEL_MARGIN = 0.040
BACK_PANEL_DEGREES = (172.0, 368.0)
BACK_PANEL_COLUMNS = 11
BACK_PANEL_HEM_SIDE = 0.720
BACK_PANEL_HEM_CENTER = 0.660
BACK_PANEL_MARGIN = 0.028
PANEL_ROWS = 5
HEM_JAG = 0.022


def body_tree():
    body = bpy.data.objects[BODY_NAME]
    mesh = bmesh.new()
    mesh.from_mesh(body.data)
    mesh.transform(body.matrix_world)
    tree = BVHTree.FromBMesh(mesh)
    mesh.free()
    return tree


def radial_hit(tree, center, direction):
    direction = direction.normalized()
    hit, _, _, _ = tree.ray_cast(center, direction, 0.4)
    return hit if hit is not None else center + direction * 0.1


def push_out(tree, point, margin):
    nearest, normal, _, _ = tree.find_nearest(point)
    if nearest is None:
        return point
    if (point - nearest).dot(normal) < margin:
        return nearest + normal * margin
    return point


def remove_old_parts():
    for obj in list(bpy.data.objects):
        if obj.name.startswith(PART_PREFIX):
            bpy.data.objects.remove(obj, do_unlink=True)
    for mesh in list(bpy.data.meshes):
        if mesh.name.startswith(PART_PREFIX) and mesh.users == 0:
            bpy.data.meshes.remove(mesh)


def new_object(name, mesh):
    data = bpy.data.meshes.new(PART_PREFIX + name)
    mesh.normal_update()
    bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
    mesh.to_mesh(data)
    mesh.free()
    obj = bpy.data.objects.new(PART_PREFIX + name, data)
    bpy.data.collections[COLLECTION_NAME].objects.link(obj)
    return obj


def slab(outer_rows, inner_rows, closed=False):
    mesh = bmesh.new()
    outer = [[mesh.verts.new(p) for p in row] for row in outer_rows]
    inner = [[mesh.verts.new(p) for p in row] for row in inner_rows]
    columns = len(outer_rows[0])
    spans = columns if closed else columns - 1
    for r in range(len(outer) - 1):
        for c in range(spans):
            n = (c + 1) % columns
            mesh.faces.new((outer[r][c], outer[r][n], outer[r + 1][n], outer[r + 1][c]))
            mesh.faces.new((inner[r][c], inner[r + 1][c], inner[r + 1][n], inner[r][n]))
    for row in (0, len(outer) - 1):
        for c in range(spans):
            n = (c + 1) % columns
            mesh.faces.new((outer[row][c], inner[row][c], inner[row][n], outer[row][n]))
    if not closed:
        for c in (0, columns - 1):
            for r in range(len(outer) - 1):
                mesh.faces.new((outer[r][c], outer[r + 1][c], inner[r + 1][c], inner[r][c]))
    return mesh


def box(mesh, center, half, yaw=0.0, taper=1.0):
    cos, sin = math.cos(yaw), math.sin(yaw)
    corners = []
    for z in (-1, 1):
        scale = taper if z > 0 else 1.0
        for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            local = Vector((x * half.x * scale, y * half.y, z * half.z))
            turned = Vector((local.x * cos - local.y * sin, local.x * sin + local.y * cos, local.z))
            corners.append(mesh.verts.new(center + turned))
    bottom, top = corners[:4], corners[4:]
    mesh.faces.new(bottom[::-1])
    mesh.faces.new(top)
    for i in range(4):
        n = (i + 1) % 4
        mesh.faces.new((bottom[i], bottom[n], top[n], top[i]))


def around(degrees, elevation=0.0):
    phi = math.radians(degrees)
    tilt = math.radians(elevation)
    return Vector((math.cos(phi) * math.cos(tilt), -math.sin(phi) * math.cos(tilt), math.sin(tilt)))


def build_bandana(tree):
    outer_rows, inner_rows = [], []
    for elevation in BANDANA_ELEVATIONS:
        outer, inner = [], []
        for i in range(BANDANA_SEGMENTS):
            degrees = 360.0 * i / BANDANA_SEGMENTS + 90.0
            if elevation is None:
                facing = (math.sin(math.radians(degrees)) + 1.0) / 2.0
                tilt = BANDANA_BACK_ELEVATION + (BANDANA_FRONT_ELEVATION - BANDANA_BACK_ELEVATION) * facing
            else:
                tilt = elevation
            direction = around(degrees, tilt)
            hit = radial_hit(tree, HEAD_CENTER, direction)
            outward = (hit - HEAD_CENTER).normalized()
            outer.append(hit + outward * (BANDANA_OFFSET + BANDANA_THICKNESS))
            inner.append(hit + outward * BANDANA_OFFSET)
        outer_rows.append(outer)
        inner_rows.append(inner)
    mesh = slab(outer_rows, inner_rows, closed=True)
    top_outer = radial_hit(tree, HEAD_CENTER, Vector((0, 0, 1))) + Vector((0, 0, BANDANA_OFFSET + BANDANA_THICKNESS))
    apex = mesh.verts.new(top_outer)
    mesh.verts.ensure_lookup_table()
    ring = [mesh.verts[(len(BANDANA_ELEVATIONS) - 1) * BANDANA_SEGMENTS + i] for i in range(BANDANA_SEGMENTS)]
    for i in range(BANDANA_SEGMENTS):
        mesh.faces.new((ring[i], ring[(i + 1) % BANDANA_SEGMENTS], apex))
    back = radial_hit(tree, HEAD_CENTER, around(270.0, 14.0))
    knot = back + Vector((0, 0.018, 0))
    box(mesh, knot, Vector((0.013, 0.010, 0.011)))
    for side in (-1, 1):
        box(mesh, knot + Vector((side * 0.024, 0.002, 0.003)), Vector((0.014, 0.007, 0.010)), taper=0.6)
        tail = knot + Vector((side * 0.014, 0.006, -0.036))
        box(mesh, tail, Vector((0.009, 0.004, 0.028)), yaw=side * 0.2, taper=1.5)
    return new_object("bandana", mesh)


def build_beard(tree):
    first, last = BEARD_SPAN_DEGREES
    outer_rows, inner_rows = [], []
    for index, z in enumerate(BEARD_ROWS):
        depth = index / (len(BEARD_ROWS) - 1)
        outer, inner = [], []
        for c in range(BEARD_COLUMNS):
            degrees = first + (last - first) * c / (BEARD_COLUMNS - 1)
            front = math.sin(math.radians(degrees))
            direction = around(degrees)
            center = Vector((0, HEAD_CENTER.y, z))
            hit = radial_hit(tree, center, direction)
            outward = (hit - center).normalized()
            thickness = BEARD_TOP_THICKNESS + (BEARD_CHIN_THICKNESS - BEARD_TOP_THICKNESS) * depth * front**2
            outer.append(hit + outward * thickness)
            inner.append(hit - outward * 0.004)
        outer_rows.append(outer)
        inner_rows.append(inner)
    tip_outer, tip_inner = [], []
    for c in range(BEARD_COLUMNS):
        degrees = first + (last - first) * c / (BEARD_COLUMNS - 1)
        front = math.sin(math.radians(degrees))
        above = outer_rows[-1][c]
        under = inner_rows[-1][c]
        drop = Vector((0, 0, -BEARD_TIP_DROP * front**3 - 0.01))
        tip_outer.append(above + drop + Vector((0, -0.006 * front, 0)))
        tip_inner.append(under.lerp(above, 0.5) + drop * 0.8)
    outer_rows.append(tip_outer)
    inner_rows.append(tip_inner)
    mesh = slab(outer_rows, inner_rows)
    lip = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.632)), around(90.0))
    box(mesh, lip + Vector((0, -0.022, 0.004)), Vector((0.034, 0.010, 0.008)), taper=0.75)
    return new_object("beard", mesh)


def build_face(tree):
    mesh = bmesh.new()
    bridge = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.705)), around(90.0))
    base = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.652)), around(90.0))
    top = mesh.verts.new(bridge + Vector((0, -0.004, 0)))
    tip = mesh.verts.new(base + Vector((0, -0.030, 0.010)))
    under = mesh.verts.new(base + Vector((0, -0.010, -0.002)))
    left = mesh.verts.new(base + Vector((-0.019, 0.004, 0.006)))
    right = mesh.verts.new(base + Vector((0.019, 0.004, 0.006)))
    root = mesh.verts.new(bridge.lerp(base, 0.5) + Vector((0, 0.012, 0)))
    for face in ((top, right, tip), (top, tip, left), (tip, right, under), (tip, under, left), (top, left, root), (top, root, right), (left, under, root), (under, right, root)):
        mesh.faces.new(face)
    for side in (-1, 1):
        brow = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.728)), around(90.0 - side * 32.0))
        box(mesh, brow + Vector((0, -0.006, 0)), Vector((0.026, 0.010, 0.007)), yaw=side * 0.45, taper=0.6)
    return new_object("face", mesh)


def build_hair(tree):
    mesh = bmesh.new()
    for side in (-1, 1):
        for degrees, z in ((90.0 + side * 62.0, 1.728), (90.0 + side * 92.0, 1.722)):
            point = radial_hit(tree, Vector((0, HEAD_CENTER.y, z)), around(degrees))
            outward = (point - Vector((0, HEAD_CENTER.y, z))).normalized()
            box(mesh, point + outward * 0.006, Vector((0.006, 0.014, 0.016)), yaw=math.atan2(outward.y, outward.x), taper=1.6)
    nape = radial_hit(tree, Vector((0, HEAD_CENTER.y, 1.705)), around(270.0))
    box(mesh, nape + Vector((0, 0.006, 0)), Vector((0.045, 0.007, 0.018)), taper=1.25)
    return new_object("hair", mesh)


def build_belt(tree):
    rows = []
    for z in (BELT_BOTTOM, BELT_TOP):
        center = Vector((0, WAIST_AXIS_Y, z))
        hits = []
        for i in range(BELT_SEGMENTS):
            direction = around(360.0 * i / BELT_SEGMENTS + 90.0)
            hits.append((center, radial_hit(tree, center, direction)))
        rows.append(hits)
    outer = [[h + (h - c).normalized() * (BELT_OFFSET + BELT_THICKNESS) for c, h in row] for row in rows]
    inner = [[h + (h - c).normalized() * BELT_OFFSET for c, h in row] for row in rows]
    belt = new_object("belt", slab(outer, inner, closed=True))
    mesh = bmesh.new()
    front = outer[0][0].lerp(outer[1][0], 0.5)
    for x, z, hx, hz in ((0, 0.028, 0.034, 0.006), (0, -0.028, 0.034, 0.006), (-0.030, 0, 0.006, 0.024), (0.030, 0, 0.006, 0.024)):
        box(mesh, front + Vector((x, -0.004, z)), Vector((hx, 0.006, hz)))
    box(mesh, front + Vector((0.004, -0.008, 0)), Vector((0.003, 0.004, 0.022)))
    new_object("buckle", mesh)
    return belt


def panel(tree, degrees_range, columns, hem_side, hem_center, margin, name):
    first, last = degrees_range
    top_center = Vector((0, WAIST_AXIS_Y, APRON_TOP))
    outer_rows = [[] for _ in range(PANEL_ROWS + 1)]
    for c in range(columns):
        degrees = first + (last - first) * c / (columns - 1)
        direction = around(degrees)
        facing = abs(math.sin(math.radians(degrees)))
        top = radial_hit(tree, top_center, direction) + direction * 0.006
        hem = hem_side + (hem_center - hem_side) * facing**2
        if 0 < c < columns - 1:
            hem += HEM_JAG * (1 if c % 2 else -1) * (0.5 + facing)
        bottom = Vector((direction.x * (0.250 + margin), WAIST_AXIS_Y + direction.y * (0.118 + margin), hem))
        for r in range(PANEL_ROWS + 1):
            t = r / PANEL_ROWS
            flare = math.sin(t * math.pi / 2) ** 0.5
            point = top.lerp(bottom, flare)
            point.z = APRON_TOP + (hem - APRON_TOP) * t
            if r > 0:
                point = push_out(tree, point, APRON_CLEARANCE)
            outer_rows[r].append(point)
    inner_rows = []
    for r, row in enumerate(outer_rows):
        inner = []
        for c, point in enumerate(row):
            out = Vector((point.x, point.y - WAIST_AXIS_Y, 0)).normalized()
            inner.append(point - out * APRON_THICKNESS)
        inner_rows.append(inner)
    return new_object(name, slab(outer_rows, inner_rows))


def build_pouch(tree):
    mesh = bmesh.new()
    side = radial_hit(tree, Vector((0, WAIST_AXIS_Y, 0.985)), around(172.0))
    center = side + Vector((-0.050, -0.012, 0))
    yaw = math.radians(-8.0)
    box(mesh, center, Vector((0.018, 0.045, 0.072)), yaw=yaw)
    box(mesh, center + Vector((-0.004, 0, 0.050)), Vector((0.020, 0.048, 0.026)), yaw=yaw)
    return new_object("pouch", mesh)


def build():
    mode = bpy.context.object.mode if bpy.context.object else "OBJECT"
    if mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    remove_old_parts()
    tree = body_tree()
    build_bandana(tree)
    build_beard(tree)
    build_face(tree)
    build_hair(tree)
    build_belt(tree)
    panel(tree, FRONT_PANEL_DEGREES, FRONT_PANEL_COLUMNS, FRONT_PANEL_HEM_SIDE, FRONT_PANEL_HEM_CENTER, FRONT_PANEL_MARGIN, "apron_front")
    panel(tree, BACK_PANEL_DEGREES, BACK_PANEL_COLUMNS, BACK_PANEL_HEM_SIDE, BACK_PANEL_HEM_CENTER, BACK_PANEL_MARGIN, "apron_back")
    build_pouch(tree)
    body = bpy.data.objects[BODY_NAME]
    bpy.context.view_layer.objects.active = body
    if mode != "OBJECT":
        bpy.ops.object.mode_set(mode=mode)


if __name__ == "__main__":
    build()
