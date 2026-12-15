import os

import bpy
from mathutils import Vector
from mathutils.kdtree import KDTree

BODY_NAME = "BASE_Low Poly Man"
PART_PREFIX = "blacksmith_"
UV_NAME = "projection"
MATERIAL_NAME = "blacksmith_atlas"
ATLAS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "Models", "blacksmith", "textures", "blacksmith_atlas.png")

IMAGE_WIDTH = 1536
IMAGE_HEIGHT = 1024
METERS_PER_PIXEL = 2.91375 / IMAGE_WIDTH
FRONT_CENTER_PX = 402.5
BACK_CENTER_PX = 1136.0
GROUND_PY = 1024 - 0.082 / METERS_PER_PIXEL
FACING_THRESHOLD = 0.15
DEPTH_NEIGHBOURS = 12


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


def atlas_material():
    material = bpy.data.materials.get(MATERIAL_NAME) or bpy.data.materials.new(MATERIAL_NAME)
    material.use_nodes = True
    nodes = material.node_tree.nodes
    nodes.clear()
    output = nodes.new("ShaderNodeOutputMaterial")
    shader = nodes.new("ShaderNodeBsdfPrincipled")
    shader.inputs["Roughness"].default_value = 1.0
    texture = nodes.new("ShaderNodeTexImage")
    texture.image = bpy.data.images.load(os.path.abspath(ATLAS), check_existing=True)
    texture.image.reload()
    texture.interpolation = "Closest"
    links = material.node_tree.links
    links.new(texture.outputs["Color"], shader.inputs["Base Color"])
    links.new(shader.outputs["BSDF"], output.inputs["Surface"])
    return material


def project(obj, material, tree, points):
    mesh = obj.data
    layer = mesh.uv_layers.get(UV_NAME) or mesh.uv_layers.new(name=UV_NAME)
    mesh.uv_layers.active = layer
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


def build():
    active = bpy.context.view_layer.objects.active
    mode = active.mode if active else "OBJECT"
    if mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    body = bpy.data.objects[BODY_NAME]
    tree, points = body_depth_tree(body)
    material = atlas_material()
    for obj in bpy.data.objects:
        if obj.type == "MESH" and (obj.name == BODY_NAME or obj.name.startswith(PART_PREFIX)):
            project(obj, material, tree, points)
    if mode != "OBJECT":
        bpy.ops.object.mode_set(mode=mode)


if __name__ == "__main__":
    build()
