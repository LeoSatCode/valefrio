import math
import sys
from pathlib import Path

import bpy
from mathutils import Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deserter_animation import key_bone, world_matrix
from held_weapons import flat_shade, matte
from hero_heavy_attacks import LEGS, apply_pose, reach_planted_foot
from measure_arm_spread import check_arm_spread

ROOT = Path(__file__).resolve().parent.parent
DONOR_IDLE = ROOT / "Models" / "blacksmith" / "mixamo" / "idle.fbx"
CLIP_NAME = "idle"
FPS = 30

NPCS = {
    "nurse": {
        "fbx": ROOT / "Models" / "nurse" / "nurse.fbx",
        "atlas": ROOT / "Models" / "nurse" / "textures" / "nurse_atlas.png",
        "atlas_material": "nurse_atlas",
        "mixamo_idle": ROOT / "Models" / "nurse" / "mixamo" / "Idle.fbx",
        "output": ROOT / "assets" / "models" / "refuge" / "nurse.glb",
        "stance_x_scale": 0.58,
        "hand_relax": {"finger_curl": 0.0, "wrist_bend": 0.65},
    },
    "plague_apothecary": {
        "fbx": ROOT / "Models" / "plague_apothecary" / "plague_apothecary.fbx",
        "atlas": ROOT / "Models" / "plague_apothecary" / "textures" / "plague_apothecary_atlas.png",
        "atlas_material": "apothecary_atlas",
        "mixamo_idle": ROOT / "Models" / "plague_apothecary" / "mixamo" / "Idle.fbx",
        "output": ROOT / "assets" / "models" / "refuge" / "plague_apothecary.glb",
        "stance_x_scale": 0.58,
        "hand_relax": {"finger_curl": 0.2, "wrist_bend": 0.65},
    },
}

FINGER_BONES = [
    f"mixamorig:{side}HandIndex{joint}" for side in ("Left", "Right") for joint in (1, 2, 3)
]
WRIST_BONES = ["mixamorig:LeftHand", "mixamorig:RightHand"]


def import_fbx(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(path), ignore_leaf_bones=False)
    return [obj for obj in bpy.data.objects if obj not in before]


def mesh_z_bounds(obj):
    points = [obj.matrix_world @ v.co for v in obj.data.vertices]
    return min(p.z for p in points), max(p.z for p in points)


def prepare_materials(obj, atlas_path, atlas_material_name):
    atlas = bpy.data.images.load(str(atlas_path), check_existing=True)
    atlas.reload()
    flat_shade(obj)
    for slot in obj.material_slots:
        material = slot.material
        if not material or not material.node_tree:
            continue
        tree = material.node_tree
        for node in [node for node in tree.nodes if node.type == "NORMAL_MAP"]:
            tree.nodes.remove(node)
        has_image = False
        for node in tree.nodes:
            if node.type == "TEX_IMAGE":
                node.image = atlas
                node.interpolation = "Closest"
                has_image = True
        if has_image or material.name == atlas_material_name:
            material.use_backface_culling = False
        matte(material)


def build_from_donor(config):
    donor_objs = import_fbx(DONOR_IDLE)
    armature = next(obj for obj in donor_objs if obj.type == "ARMATURE")
    donor_mesh = next(obj for obj in donor_objs if obj.type == "MESH")
    action = armature.animation_data.action
    action.name = CLIP_NAME

    armature.data.pose_position = "REST"
    bpy.context.view_layer.update()

    target_objs = import_fbx(config["fbx"])
    target_mesh = next(obj for obj in target_objs if obj.type == "MESH")
    bpy.context.view_layer.update()

    donor_min_z, donor_max_z = mesh_z_bounds(donor_mesh)
    target_min_z, target_max_z = mesh_z_bounds(target_mesh)
    donor_height = max(donor_max_z - donor_min_z, 1e-4)
    target_height = max(target_max_z - target_min_z, 1e-4)
    scale_ratio = target_height / donor_height

    armature.scale = armature.scale * scale_ratio
    bpy.context.view_layer.update()
    donor_min_z, _ = mesh_z_bounds(donor_mesh)
    z_shift = target_min_z - donor_min_z
    armature.location.z += z_shift
    bpy.context.view_layer.update()

    if abs(target_min_z) > 1e-4:
        target_mesh.location.z -= target_min_z
        armature.location.z -= target_min_z
        bpy.context.view_layer.update()

    bpy.ops.object.select_all(action="DESELECT")
    target_mesh.select_set(True)
    bpy.context.view_layer.objects.active = target_mesh
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    for group in donor_mesh.vertex_groups:
        target_mesh.vertex_groups.new(name=group.name)

    transfer = target_mesh.modifiers.new(name="TransferWeights", type="DATA_TRANSFER")
    transfer.object = donor_mesh
    transfer.use_vert_data = True
    transfer.data_types_verts = {"VGROUP_WEIGHTS"}
    transfer.vert_mapping = "POLYINTERP_NEAREST"
    bpy.ops.object.modifier_apply(modifier=transfer.name)

    target_mesh.data.transform(armature.matrix_world.inverted())
    target_mesh.parent = armature
    target_mesh.matrix_parent_inverse.identity()
    arm_mod = target_mesh.modifiers.new(name="Armature", type="ARMATURE")
    arm_mod.object = armature

    bpy.data.objects.remove(donor_mesh, do_unlink=True)
    armature.data.pose_position = "POSE"
    bpy.context.view_layer.update()

    prepare_materials(target_mesh, config["atlas"], config["atlas_material"])
    print(
        f"RIGGED {target_mesh.name} vertices={len(target_mesh.data.vertices)} "
        f"scale_ratio={scale_ratio:.4f}"
    )
    return armature, action


def build_from_mixamo(config):
    imported = import_fbx(config["mixamo_idle"])
    armature = next(obj for obj in imported if obj.type == "ARMATURE")
    action = armature.animation_data.action
    action.name = CLIP_NAME
    for obj in armature.children:
        if obj.type == "MESH":
            prepare_materials(obj, config["atlas"], config["atlas_material"])
            print(f"BODY {obj.name} vertices={len(obj.data.vertices)}")
    return armature, action


def narrow_stance(armature, source_action, x_scale):
    first, last = (int(frame) for frame in source_action.frame_range)
    armature.animation_data.action = source_action
    frames = {}
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        frames[frame] = {
            "pose": {bone.name: bone.matrix_basis.copy() for bone in armature.pose.bones},
            "feet": {foot: world_matrix(armature, foot) for _, _, foot in LEGS},
        }
    armature.animation_data.action = None

    action = bpy.data.actions.new(CLIP_NAME)
    armature.animation_data.action = action
    previous = {}
    for frame, data in frames.items():
        apply_pose(armature, data["pose"])
        for thigh, shin, foot in LEGS:
            planted = data["feet"][foot].copy()
            planted.translation.x *= x_scale
            reach_planted_foot(armature, thigh, shin, foot, planted)
        for bone in armature.pose.bones:
            if bone.rotation_mode == "QUATERNION" and bone.name in previous:
                bone.rotation_quaternion.make_compatible(previous[bone.name])
            previous[bone.name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    bpy.data.actions.remove(source_action)
    action.name = CLIP_NAME
    print(f"STANCE narrowed x_scale={x_scale:.2f} frames={first}-{last}")
    return action


def relax_hands(armature, action, finger_curl, wrist_bend):
    first, last = (int(frame) for frame in action.frame_range)
    armature.animation_data.action = action
    kept_share = {name: finger_curl for name in FINGER_BONES}
    kept_share.update({name: wrist_bend for name in WRIST_BONES})
    relaxed = {}
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        relaxed[frame] = {
            name: Quaternion().slerp(armature.pose.bones[name].rotation_quaternion, share)
            for name, share in kept_share.items()
            if name in armature.pose.bones
        }
    for frame, rotations in relaxed.items():
        for name, rotation in rotations.items():
            bone = armature.pose.bones[name]
            bone.rotation_quaternion = rotation
            bone.keyframe_insert("rotation_quaternion", frame=frame)
    print(f"HANDS relaxed finger_curl={finger_curl:.2f} wrist_bend={wrist_bend:.2f}")


def push_clip(armature, action):
    action.use_fake_user = True
    first, last = (int(frame) for frame in action.frame_range)
    track = armature.animation_data.nla_tracks.new()
    track.name = action.name
    strip = track.strips.new(action.name, first, action)
    strip.action_frame_start = first
    strip.action_frame_end = last
    track.mute = True


def render_previews(name, armature, action, preview_dir):
    preview_dir.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.show_specular_highlight = False
    scene.render.resolution_x = 700
    scene.render.resolution_y = 700

    camera = bpy.data.objects.new("PreviewCamera", bpy.data.cameras.new("PreviewCamera"))
    scene.collection.objects.link(camera)
    scene.camera = camera

    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    mid = (first + last) // 2
    target = Vector((0.0, -0.08, 0.90))
    views = {
        "front": Vector((0.0, -3.1, 1.05)),
        "three_quarter": Vector((1.9, -2.5, 1.25)),
        "back": Vector((0.0, 3.1, 1.05)),
    }
    for frame in (first, mid):
        scene.frame_set(frame)
        for view, location in views.items():
            camera.location = location
            camera.rotation_euler = (target - location).to_track_quat("-Z", "Y").to_euler()
            scene.render.filepath = str(preview_dir / f"{name}_{view}_{frame}.png")
            bpy.ops.render.render(write_still=True)

    armature.animation_data.action = None
    bpy.data.objects.remove(camera, do_unlink=True)


def build_npc(name, preview_dir):
    config = NPCS[name]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = FPS

    if config["mixamo_idle"].exists():
        armature, action = build_from_mixamo(config)
    else:
        armature, action = build_from_donor(config)

    if "stance_x_scale" in config:
        action = narrow_stance(armature, action, config["stance_x_scale"])

    if "hand_relax" in config:
        relax_hands(armature, action, **config["hand_relax"])

    failed = check_arm_spread(armature, {CLIP_NAME: action})
    if failed:
        raise SystemExit(f"{name}: arm spread check failed for {failed}")

    if preview_dir:
        render_previews(name, armature, action, preview_dir)

    push_clip(armature, action)
    bpy.context.scene.frame_set(0)
    output_path = config["output"]
    output_path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(output_path),
        export_format="GLB",
        export_animations=True,
        export_animation_mode="NLA_TRACKS",
        export_yup=True,
    )
    print(f"EXPORTED {output_path}")


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    preview_dir = None
    names = []
    index = 0
    while index < len(arguments):
        if arguments[index] == "--previews" and index + 1 < len(arguments):
            preview_dir = Path(arguments[index + 1]).resolve()
            index += 2
        else:
            names.append(arguments[index])
            index += 1
    if not names:
        names = list(NPCS.keys())
    for name in names:
        build_npc(name, preview_dir)


if __name__ == "__main__":
    main()
