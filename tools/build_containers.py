import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from relief_materials import add_relief_to

ASSETS = Path("assets")
CHEST_FBX = ASSETS / "containers/chest/chest.fbx"
PART_NAMES = {"chest": "chest_body", "top": "chest_lid", "lock": "chest_lock"}
PREVIEW_LID_ANGLE = math.radians(-105.0)


def import_fbx(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(path))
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


def matte(obj):
    for slot in obj.material_slots:
        material = slot.material
        if not material or not material.use_nodes:
            continue
        for node in material.node_tree.nodes:
            if node.type == "BSDF_PRINCIPLED":
                node.inputs["Metallic"].default_value = 0.0
                node.inputs["Roughness"].default_value = 1.0


def bounds(objects):
    points = [obj.matrix_world @ vertex.co for obj in objects for vertex in obj.data.vertices]
    low = Vector((min(p.x for p in points), min(p.y for p in points), min(p.z for p in points)))
    high = Vector((max(p.x for p in points), max(p.y for p in points), max(p.z for p in points)))
    return low, high


def select_only(obj):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj


def set_origin(obj, point):
    bpy.context.scene.cursor.location = point
    select_only(obj)
    bpy.ops.object.origin_set(type="ORIGIN_CURSOR")


def build_chest():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    imported = import_fbx(CHEST_FBX)
    parts = {}
    for obj in imported:
        if obj.type != "MESH":
            bpy.data.objects.remove(obj, do_unlink=True)
            continue
        world = obj.matrix_world.copy()
        obj.parent = None
        obj.matrix_world = world
        parts[PART_NAMES[obj.name]] = obj

    meshes = list(parts.values())
    low, high = bounds(meshes)
    offset = Vector((-(low.x + high.x) * 0.5, -(low.y + high.y) * 0.5, -low.z))
    for obj in meshes:
        obj.matrix_world.translation += offset
        select_only(obj)
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        flat_shade(obj)
        matte(obj)

    body, lid, lock = parts["chest_body"], parts["chest_lid"], parts["chest_lock"]
    _, body_high = bounds([body])
    _, lid_high = bounds([lid])
    hinge = Vector((0.0, lid_high.y, body_high.z))
    set_origin(lid, hinge)
    lock_low, lock_high = bounds([lock])
    set_origin(lock, (lock_low + lock_high) * 0.5)
    set_origin(body, Vector((0.0, 0.0, 0.0)))

    for name, obj in parts.items():
        obj.name = name
        obj.data.name = name
    size = high - low
    print(f"CHEST size=({size.x:.3f}, {size.y:.3f}, {size.z:.3f}) hinge={tuple(round(c, 3) for c in hinge)}")
    print(f"LOCK center={tuple(round(c, 3) for c in lock.location)} bottom={lock_low.z:.3f}")
    return parts


def render_previews(parts, preview_dir):
    preview_dir = preview_dir.resolve()
    preview_dir.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.render.resolution_x = 560
    scene.render.resolution_y = 480
    camera = bpy.data.objects.new("PreviewCamera", bpy.data.cameras.new("PreviewCamera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    target = Vector((0.0, 0.0, 0.35))
    views = {
        "front": Vector((1.1, -2.2, 1.3)),
        "back": Vector((-1.4, 2.0, 1.3)),
    }
    lid = parts["chest_lid"]
    for state, angle in (("closed", 0.0), ("open", PREVIEW_LID_ANGLE)):
        lid.rotation_euler.x = angle
        for view, position in views.items():
            camera.location = position
            camera.rotation_euler = (target - position).to_track_quat("-Z", "Y").to_euler()
            scene.render.filepath = str(preview_dir / f"chest_{state}_{view}.png")
            bpy.ops.render.render(write_still=True)
    lid.rotation_euler.x = 0.0
    bpy.data.objects.remove(camera, do_unlink=True)


args = sys.argv[sys.argv.index("--") + 1 :]
output_dir = Path(args[0])
preview_dir = Path(args[1]) if len(args) > 1 else None
output_dir.mkdir(parents=True, exist_ok=True)

chest_parts = build_chest()
if preview_dir:
    render_previews(chest_parts, preview_dir)
output_path = output_dir / "chest.glb"
has_relief = add_relief_to(list(chest_parts.values()))
bpy.ops.export_scene.gltf(
    filepath=str(output_path),
    export_format="GLB",
    export_animations=False,
    export_yup=True,
    export_tangents=has_relief,
)
print(f"EXPORTED {output_path}")
