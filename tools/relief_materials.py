from pathlib import Path

import bmesh
import bpy

NORMAL_SUFFIX = "_normal"


def base_color_image_node(material):
    for node in material.node_tree.nodes:
        if node.type != "TEX_IMAGE" or node.image is None:
            continue
        for output in node.outputs:
            for link in output.links:
                if link.to_node.type == "BSDF_PRINCIPLED" and link.to_socket.name == "Base Color":
                    return node, link.to_node
    return None, None


def empty_normal_map(shader):
    normal_input = shader.inputs["Normal"]
    if not normal_input.is_linked:
        normal_map = shader.id_data.nodes.new("ShaderNodeNormalMap")
        shader.id_data.links.new(normal_map.outputs["Normal"], normal_input)
        return normal_map
    source = normal_input.links[0].from_node
    if source.type == "NORMAL_MAP" and not source.inputs["Color"].is_linked:
        return source
    return None


def relief_path(image):
    source = Path(bpy.path.abspath(image.filepath)).resolve()
    return source.with_name(source.stem + NORMAL_SUFFIX + ".png")


def add_relief(material):
    if material is None or not material.use_nodes:
        return False
    color_node, shader = base_color_image_node(material)
    if color_node is None:
        return False
    path = relief_path(color_node.image)
    if not path.exists():
        return False
    normal_map = empty_normal_map(shader)
    if normal_map is None:
        return False
    nodes = material.node_tree.nodes
    relief_node = nodes.new("ShaderNodeTexImage")
    relief_node.image = bpy.data.images.load(str(path), check_existing=True)
    relief_node.image.colorspace_settings.name = "Non-Color"
    relief_node.interpolation = color_node.interpolation
    relief_node.extension = color_node.extension
    links = material.node_tree.links
    uv_links = color_node.inputs["Vector"].links
    if uv_links:
        links.new(uv_links[0].from_socket, relief_node.inputs["Vector"])
    links.new(relief_node.outputs["Color"], normal_map.inputs["Color"])
    return True


def triangulate(obj):
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bm.to_mesh(obj.data)
    bm.free()
    obj.data.update()


def add_relief_to(objects):
    materials = {slot.material for obj in objects for slot in obj.material_slots if slot.material}
    with_relief = {material.name for material in materials if add_relief(material)}
    for name in sorted(with_relief):
        print(f"RELIEF {name}")
    for obj in objects:
        if any(slot.material and slot.material.name in with_relief for slot in obj.material_slots):
            triangulate(obj)
    return bool(with_relief)
