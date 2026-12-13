"""Exporta modelos estáticos (.glb) dos itens deitados no chão para exibição no mundo.

Uso (Blender headless, a partir da raiz do repositório):
    blender -b --factory-startup --python tools/build_items.py -- assets/models/items [pasta_de_previews]
"""

import json
import math
import struct
import sys
import tempfile
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from held_weapons import SHIELD_MATERIAL, SWORD_MATERIAL, append_weapons

ASSETS = Path("assets")
HERO_GLB = ASSETS / "models/hero.glb"
HERO_ITEM_SCALE = 0.46
DESERTER_ITEM_SCALE = 1.0
GROUND_CLEARANCE = 0.005

ITEMS = [
    ("great_sword", ASSETS / "weapons/GreatSword.fbx"),
    ("old_pants", ASSETS / "equippments/StarterArmor/Old_Pants.fbx"),
    ("rusty_boots", ASSETS / "equippments/StarterArmor/Rusty_Boots.fbx"),
    ("rusty_gloves", ASSETS / "equippments/StarterArmor/Rusty_Gloves.fbx"),
    ("rusty_shoulders", ASSETS / "equippments/StarterArmor/Rusty_Shoulders.fbx"),
    ("rusty_torso", ASSETS / "equippments/StarterArmor/Rusty_Torso.fbx"),
]
DESERTER_ITEMS = [
    ("short_sword", SWORD_MATERIAL),
    ("cracked_shield", SHIELD_MATERIAL),
]


def import_fbx(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(path), ignore_leaf_bones=True)
    return [obj for obj in bpy.data.objects if obj not in before]


def flat_shade(obj):
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(obj.data)
    bm.free()
    bpy.context.view_layer.objects.active = obj
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
    obj.data.polygons.foreach_set("use_smooth", [False] * len(obj.data.polygons))
    obj.data.update()


def extract_glb_image_bytes(glb_path, target_stem):
    if not glb_path.exists():
        return None
    with open(glb_path, "rb") as handle:
        handle.read(12)
        json_len, _ = struct.unpack("<II", handle.read(8))
        gltf = json.loads(handle.read(json_len))
        bin_len, _ = struct.unpack("<II", handle.read(8))
        bin_chunk = handle.read(bin_len)
    for image in gltf.get("images", []):
        if image.get("name") == target_stem and "bufferView" in image:
            view = gltf["bufferViews"][image["bufferView"]]
            offset = view.get("byteOffset", 0)
            length = view["byteLength"]
            return bin_chunk[offset : offset + length]
    return None


def resolve_missing_textures():
    for img in bpy.data.images:
        if img.source != "FILE" or img.size[0] > 0:
            continue
        stem = Path(img.name).stem
        png_bytes = extract_glb_image_bytes(HERO_GLB, stem)
        if not png_bytes:
            continue
        with tempfile.TemporaryDirectory() as tmp_dir:
            tmp_path = Path(tmp_dir) / f"{stem}.png"
            tmp_path.write_bytes(png_bytes)
            img.filepath = str(tmp_path)
            img.reload()
            img.pack()


def matte(obj):
    for slot in obj.material_slots:
        material = slot.material
        if not material or not material.use_nodes:
            continue
        for node in material.node_tree.nodes:
            if node.type == "BSDF_PRINCIPLED":
                node.inputs["Metallic"].default_value = 0.0
                node.inputs["Roughness"].default_value = 1.0


def world_bounds(meshes):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    points = []
    for obj in meshes:
        evaluated = obj.evaluated_get(depsgraph)
        temp_mesh = evaluated.to_mesh()
        points.extend(obj.matrix_world @ vertex.co for vertex in temp_mesh.vertices)
        evaluated.to_mesh_clear()
    min_pt = Vector((min(p.x for p in points), min(p.y for p in points), min(p.z for p in points)))
    max_pt = Vector((max(p.x for p in points), max(p.y for p in points), max(p.z for p in points)))
    return min_pt, max_pt


def load_fbx_meshes(fbx_path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    imported = import_fbx(fbx_path)
    meshes = [obj for obj in imported if obj.type == "MESH"]
    armatures = [obj for obj in imported if obj.type == "ARMATURE"]

    for obj in meshes:
        world = obj.matrix_world.copy()
        obj.parent = None
        obj.matrix_world = world
        for modifier in list(obj.modifiers):
            if modifier.type == "ARMATURE":
                obj.modifiers.remove(modifier)
        obj.vertex_groups.clear()

    for armature in armatures:
        bpy.data.objects.remove(armature, do_unlink=True)
    return meshes


def load_deserter_weapon(material_name):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    return [append_weapons((material_name,))[material_name]]


def bake_static_ground_meshes(meshes, item_name, scale):
    lay_flat = Matrix.Rotation(-math.pi / 2.0, 4, "X")
    scale_matrix = Matrix.Scale(scale, 4)
    transform = scale_matrix @ lay_flat

    for obj in meshes:
        obj.matrix_world = transform @ obj.matrix_world

    bpy.context.view_layer.update()
    min_pt, max_pt = world_bounds(meshes)
    center_x = (min_pt.x + max_pt.x) * 0.5
    center_y = (min_pt.y + max_pt.y) * 0.5
    offset = Vector((-center_x, -center_y, -min_pt.z + GROUND_CLEARANCE))

    bpy.ops.object.select_all(action="DESELECT")
    for obj in meshes:
        obj.matrix_world = Matrix.Translation(offset) @ obj.matrix_world
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    for obj in meshes:
        flat_shade(obj)
        matte(obj)
        obj.name = item_name if len(meshes) == 1 else f"{item_name}_{obj.name}"

    resolve_missing_textures()

    final_min, final_max = world_bounds(meshes)
    size = final_max - final_min
    print(
        f"ITEM {item_name} size=({size.x:.3f}, {size.y:.3f}, {size.z:.3f}) "
        f"min_z={final_min.z:.3f}"
    )
    return meshes


def render_item_previews(meshes, item_name, preview_dir):
    preview_dir = preview_dir.resolve()
    preview_dir.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.render.resolution_x = 480
    scene.render.resolution_y = 480

    camera_data = bpy.data.cameras.new("PreviewCamera")
    camera = bpy.data.objects.new("PreviewCamera", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera

    min_pt, max_pt = world_bounds(meshes)
    target = (min_pt + max_pt) * 0.5
    span = max((max_pt - min_pt).length, 0.5)
    views = {
        "above": target + Vector((0.0, -span * 0.35, span * 1.4)),
        "angle": target + Vector((span * 0.9, -span * 0.9, span * 0.7)),
    }
    for view, position in views.items():
        camera.location = position
        direction = target - position
        camera.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
        scene.render.filepath = str(preview_dir / f"{item_name}_{view}.png")
        bpy.ops.render.render(write_still=True)

    bpy.data.objects.remove(camera, do_unlink=True)


args = sys.argv[sys.argv.index("--") + 1 :]
output_dir = Path(args[0])
preview_dir = Path(args[1]) if len(args) > 1 else None
output_dir.mkdir(parents=True, exist_ok=True)

loaders = [
    (item_name, lambda path=fbx_path: load_fbx_meshes(path), HERO_ITEM_SCALE)
    for item_name, fbx_path in ITEMS
] + [
    (item_name, lambda material=material: load_deserter_weapon(material), DESERTER_ITEM_SCALE)
    for item_name, material in DESERTER_ITEMS
]
for item_name, load, scale in loaders:
    meshes = bake_static_ground_meshes(load(), item_name, scale)
    if preview_dir:
        render_item_previews(meshes, item_name, preview_dir)
    output_path = output_dir / f"{item_name}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(output_path),
        export_format="GLB",
        export_animations=False,
        export_yup=True,
    )
    print(f"EXPORTED {output_path}")
