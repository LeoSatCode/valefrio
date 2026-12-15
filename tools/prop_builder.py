import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

PREVIEW_RESOLUTION = (900, 640)


def box_matrix(center, size, rotation=Matrix.Identity(4)):
    return Matrix.Translation(center) @ rotation @ Matrix.Diagonal((*size, 1.0))


def add_box(bm, low, high, rotation=Matrix.Identity(4)):
    low, high = Vector(low), Vector(high)
    bmesh.ops.create_cube(bm, size=1.0, matrix=box_matrix((low + high) / 2, high - low, rotation))


def add_rotated_box(bm, center, size, rotation):
    bmesh.ops.create_cube(bm, size=1.0, matrix=box_matrix(Vector(center), Vector(size), rotation))


def add_cylinder(bm, center, radius_bottom, radius_top, height, segments, rotation=Matrix.Identity(4)):
    matrix = Matrix.Translation(Vector(center)) @ rotation @ Matrix.Translation((0, 0, height / 2))
    bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        segments=segments,
        radius1=radius_bottom,
        radius2=radius_top,
        depth=height,
        matrix=matrix,
    )


def add_sphere(bm, center, radius, segments=8, rings=5, squash=1.0):
    matrix = Matrix.Translation(Vector(center)) @ Matrix.Diagonal((1.0, 1.0, squash, 1.0))
    bmesh.ops.create_uvsphere(bm, u_segments=segments, v_segments=rings, radius=radius, matrix=matrix)


def add_frustum(bm, bottom_low, bottom_high, top_low, top_high, z_bottom, z_top):
    corners = []
    for (low, high), z in (((bottom_low, bottom_high), z_bottom), ((top_low, top_high), z_top)):
        corners.append(
            [
                bm.verts.new((low.x, low.y, z)),
                bm.verts.new((high.x, low.y, z)),
                bm.verts.new((high.x, high.y, z)),
                bm.verts.new((low.x, high.y, z)),
            ]
        )
    bottom, top = corners
    bm.faces.new(list(reversed(bottom)))
    bm.faces.new(top)
    for index in range(4):
        following = (index + 1) % 4
        bm.faces.new([bottom[index], bottom[following], top[following], top[index]])


def add_prism(bm, bottom_points, offset):
    bottom = [bm.verts.new(point) for point in bottom_points]
    top = [bm.verts.new(point + offset) for point in bottom_points]
    bm.faces.new(list(reversed(bottom)))
    bm.faces.new(top)
    count = len(bottom)
    for index in range(count):
        following = (index + 1) % count
        bm.faces.new([bottom[index], bottom[following], top[following], top[index]])


def add_bar(bm, start, end, thickness):
    start, end = Vector(start), Vector(end)
    direction = end - start
    rotation = direction.to_track_quat("Z", "Y").to_matrix().to_4x4()
    add_rotated_box(bm, (start + end) / 2, (thickness, thickness, direction.length), rotation)


def add_sheet(bm, rows):
    verts = [[bm.verts.new(point) for point in row] for row in rows]
    for lower, upper in zip(verts[:-1], verts[1:]):
        for index in range(len(lower) - 1):
            bm.faces.new([lower[index], lower[index + 1], upper[index + 1], upper[index]])


def fresh_node_material(name):
    material = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    if material.node_tree is None:
        material.use_nodes = True
    material.node_tree.nodes.clear()
    output = material.node_tree.nodes.new("ShaderNodeOutputMaterial")
    shader = material.node_tree.nodes.new("ShaderNodeBsdfPrincipled")
    shader.inputs["Metallic"].default_value = 0.0
    shader.inputs["Roughness"].default_value = 1.0
    material.node_tree.links.new(shader.outputs["BSDF"], output.inputs["Surface"])
    material.use_backface_culling = False
    return material, shader


def texture_material(name, textures_dir):
    material, shader = fresh_node_material(name)
    image = material.node_tree.nodes.new("ShaderNodeTexImage")
    image.image = bpy.data.images.load(str(Path(textures_dir) / f"{name}.png"), check_existing=True)
    image.interpolation = "Closest"
    material.node_tree.links.new(image.outputs["Color"], shader.inputs["Base Color"])
    return material


def color_material(name, color, glow_color=None, glow_strength=0.0):
    material, shader = fresh_node_material(name)
    shader.inputs["Base Color"].default_value = color
    if glow_color:
        shader.inputs["Emission Color"].default_value = glow_color
        shader.inputs["Emission Strength"].default_value = glow_strength
    material.diffuse_color = color
    return material


def world_uvs(bm, tile):
    layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        axis = max(range(3), key=lambda index: abs(face.normal[index]))
        for loop in face.loops:
            point = loop.vert.co
            if axis == 2:
                u, v = point.x, point.y
            elif axis == 0:
                u, v = point.y, point.z
            else:
                u, v = point.x, point.z
            loop[layer].uv = (u / tile, v / tile)


def cylinder_uvs(center, height, repeats, cap_tile):
    def apply(bm):
        layer = bm.loops.layers.uv.verify()
        for face in bm.faces:
            is_cap = abs(face.normal.z) > 0.9
            face.material_index = 1 if is_cap else 0
            for loop in face.loops:
                offset = loop.vert.co - Vector(center)
                if is_cap:
                    loop[layer].uv = (offset.x / cap_tile, offset.y / cap_tile)
                    continue
                angle = math.atan2(offset.y, offset.x) % (2 * math.pi)
                loop[layer].uv = (repeats * angle / (2 * math.pi), offset.z / height)
            if not is_cap:
                us = [loop[layer].uv.x for loop in face.loops]
                if max(us) - min(us) > repeats / 2:
                    for loop in face.loops:
                        if loop[layer].uv.x < repeats / 2:
                            loop[layer].uv.x += repeats

    return apply


def make_object(name, build, collection, materials, tile=1.0, uvs=None):
    bm = bmesh.new()
    build(bm)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if uvs:
        uvs(bm)
    else:
        world_uvs(bm, tile)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for material in materials:
        mesh.materials.append(material)
    mesh.polygons.foreach_set("use_smooth", [False] * len(mesh.polygons))
    obj = bpy.data.objects.new(name, mesh)
    collection.objects.link(obj)
    return obj


def fresh_collection(name):
    old = bpy.data.collections.get(name)
    if old:
        for obj in list(old.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.collections.remove(old)
    collection = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(collection)
    return collection


def preview_camera(scene, name, location, target, orthographic_scale=None):
    camera = bpy.data.objects.new(name, bpy.data.cameras.new(name))
    scene.collection.objects.link(camera)
    camera.location = location
    camera.rotation_euler = (Vector(target) - Vector(location)).to_track_quat("-Z", "Y").to_euler()
    if orthographic_scale:
        camera.data.type = "ORTHO"
        camera.data.ortho_scale = orthographic_scale
    return camera


def render_previews(preview_dir, prefix, center, scale, close_ups=None):
    preview_dir = Path(preview_dir).resolve()
    preview_dir.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.show_specular_highlight = False
    scene.render.resolution_x, scene.render.resolution_y = PREVIEW_RESOLUTION
    x, y, z = center
    distance = max(10.0, 1.6 * scale)
    views = {
        "front": ((x, y - distance, z), center, scale),
        "side": ((x + distance, y, z), center, scale),
        "back": ((x, y + distance, z), center, scale),
        "top": ((x, y - 0.001, z + distance), (x, y, 0.0), scale),
        "three_quarter": ((x + 0.52 * distance, y - 0.64 * distance, z + 1.9), center, None),
    }
    for name, (location, target) in (close_ups or {}).items():
        views[f"close_{name}"] = (location, target, None)
    for view, (location, target, ortho) in views.items():
        camera = preview_camera(scene, f"Preview_{view}", location, target, ortho)
        scene.camera = camera
        scene.render.filepath = str(preview_dir / f"{prefix}_{view}.png")
        bpy.ops.render.render(write_still=True)
        bpy.data.objects.remove(camera, do_unlink=True)


def run(build, prefix, center, scale, close_ups=None):
    if bpy.app.background:
        for obj in list(bpy.data.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
    build()
    if "--" not in sys.argv:
        return
    args = sys.argv[sys.argv.index("--") + 1 :]
    output = Path(args[0]).resolve()
    if len(args) > 1:
        render_previews(Path(args[1]), prefix, center, scale, close_ups)
    output.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(output))
    bpy.ops.file.make_paths_relative()
    bpy.ops.wm.save_as_mainfile(filepath=str(output))
    print(f"SAVED {output}")
