import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deserter_animation import key_bone, rotate_about, smoothstep
from held_weapons import bounds, flat_shade, matte, place
from hero_heavy_attacks import aim_bone, apply_pose, current_pose
from measure_arm_spread import check_arm_spread
from prop_builder import add_cylinder, texture_material, world_uvs

ROOT = Path(__file__).resolve().parents[1]
PATIENT_FBX = ROOT / "assets/characters/Character_Base.fbx"
INFIRMARY_TEXTURES = ROOT / "Models/infirmary/textures"
TARGET_HEIGHT = 1.66
FPS = 30
IDLE_FRAMES = 90
COUGH_FRAMES = 60


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = FPS


def world_mesh_bounds(obj):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    evaluated = obj.evaluated_get(depsgraph)
    mesh = evaluated.to_mesh()
    points = [obj.matrix_world @ v.co for v in mesh.vertices]
    evaluated.to_mesh_clear()
    low = Vector((min(p.x for p in points), min(p.y for p in points), min(p.z for p in points)))
    high = Vector((max(p.x for p in points), max(p.y for p in points), max(p.z for p in points)))
    return low, high, points


def import_patient():
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(PATIENT_FBX), ignore_leaf_bones=False)
    imported = [obj for obj in bpy.data.objects if obj not in before]
    armature = next(obj for obj in imported if obj.type == "ARMATURE")
    body = next(obj for obj in imported if obj.type == "MESH")
    bpy.context.view_layer.update()

    low, high, _ = world_mesh_bounds(body)
    scale_factor = TARGET_HEIGHT / max(high.z - low.z, 1e-4)
    armature.scale = armature.scale * scale_factor
    bpy.context.view_layer.update()
    low, high, _ = world_mesh_bounds(body)
    armature.location.z -= low.z
    bpy.context.view_layer.update()

    flat_shade(body)
    for material in body.data.materials:
        if material and material.node_tree:
            matte(material)
    return armature, body


def attach_bone_mesh(name, build_fn, material, tile, armature, bone_name):
    bm = bmesh.new()
    build_fn(bm)
    world_uvs(bm, tile)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(material)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    flat_shade(obj)

    armature.data.pose_position = "REST"
    bpy.context.view_layer.update()
    mesh.transform(armature.matrix_world.inverted())
    obj.parent = armature
    obj.matrix_parent_inverse = Matrix.Identity(4)
    group = obj.vertex_groups.new(name=bone_name)
    group.add(list(range(len(mesh.vertices))), 1.0, "REPLACE")
    modifier = obj.modifiers.new(name="Armature", type="ARMATURE")
    modifier.object = armature
    armature.data.pose_position = "POSE"
    return obj


def attach_bandages(armature, body):
    bandage_mat = texture_material("infirmary_bandage", INFIRMARY_TEXTURES)
    blood_mat = texture_material("infirmary_red", INFIRMARY_TEXTURES)

    armature.data.pose_position = "REST"
    bpy.context.view_layer.update()
    _, _, body_points = world_mesh_bounds(body)

    spine = armature.data.bones["mixamorig:Spine1"]
    spine_head = armature.matrix_world @ spine.head_local
    spine_tail = armature.matrix_world @ spine.tail_local
    chest_mid = spine_head.lerp(spine_tail, 0.50)

    chest_pts = [
        p for p in body_points
        if abs(p.z - chest_mid.z) < 0.14 and abs(p.x - chest_mid.x) < 0.155
    ]
    chest_cx = (min(p.x for p in chest_pts) + max(p.x for p in chest_pts)) * 0.5
    chest_cy = (min(p.y for p in chest_pts) + max(p.y for p in chest_pts)) * 0.5
    chest_rx = 0.156
    chest_ry = (max(p.y for p in chest_pts) - min(p.y for p in chest_pts)) * 0.5 + 0.010

    r_leg = armature.data.bones["mixamorig:RightLeg"]
    r_knee = armature.matrix_world @ r_leg.head_local
    r_ankle = armature.matrix_world @ r_leg.tail_local

    def build_chest_bandages(bm):
        for dz, tilt, scale in (
            (-0.13, 5.0, 0.94),
            (-0.07, -4.0, 0.98),
            (-0.01, 4.0, 1.00),
            (0.05, -3.5, 0.98),
        ):
            rot = (
                Matrix.Translation((chest_cx, chest_cy, chest_mid.z + dz))
                @ Matrix.Rotation(math.radians(tilt), 4, "Y")
                @ Matrix.Diagonal((chest_rx * scale, chest_ry * scale, 1.0, 1.0))
            )
            add_cylinder(bm, (0.0, 0.0, -0.034), 1.0, 1.0, 0.068, 14, rot)

    def build_chest_blood(bm):
        rot = (
            Matrix.Translation((chest_cx + 0.025, chest_cy - 0.004, chest_mid.z - 0.04))
            @ Matrix.Rotation(math.radians(-4.0), 4, "Y")
            @ Matrix.Diagonal((chest_rx * 0.85, chest_ry * 1.02, 1.0, 1.0))
        )
        add_cylinder(bm, (0.0, 0.0, -0.038), 1.0, 1.0, 0.076, 14, rot)

    def build_leg_bandages(bm):
        for blend, radius, tilt in (
            (0.22, 0.072, -5.0),
            (0.41, 0.066, 4.0),
            (0.60, 0.060, -4.0),
            (0.79, 0.055, 5.0),
        ):
            center = r_knee.lerp(r_ankle, blend)
            rot = (
                Matrix.Translation(center)
                @ Matrix.Rotation(math.radians(tilt), 4, "Y")
            )
            add_cylinder(bm, (0.0, 0.0, -0.042), radius, radius, 0.084, 10, rot)

    def build_leg_blood(bm):
        center = r_knee.lerp(r_ankle, 0.50)
        rot = (
            Matrix.Translation((center.x, center.y - 0.003, center.z))
            @ Matrix.Rotation(math.radians(4.0), 4, "Y")
            @ Matrix.Diagonal((0.95, 1.03, 1.0, 1.0))
        )
        add_cylinder(bm, (0.0, 0.0, -0.044), 0.066, 0.066, 0.088, 10, rot)

    attach_bone_mesh("patient_chest_bandages", build_chest_bandages, bandage_mat, 0.30, armature, "mixamorig:Spine1")
    attach_bone_mesh("patient_chest_blood", build_chest_blood, blood_mat, 0.30, armature, "mixamorig:Spine1")
    attach_bone_mesh("patient_leg_bandages", build_leg_bandages, bandage_mat, 0.30, armature, "mixamorig:RightLeg")
    attach_bone_mesh("patient_leg_blood", build_leg_blood, blood_mat, 0.30, armature, "mixamorig:RightLeg")


def pose_lying_base(armature):
    for bone in armature.pose.bones:
        bone.rotation_mode = "QUATERNION"
        bone.rotation_quaternion = Quaternion()
        bone.location = Vector((0.0, 0.0, 0.0))
    bpy.context.view_layer.update()
    aim_bone(armature, "mixamorig:LeftArm", Vector((0.18, -0.04, -1.0)))
    aim_bone(armature, "mixamorig:LeftForeArm", Vector((0.02, -0.14, -1.0)))
    aim_bone(armature, "mixamorig:RightArm", Vector((-0.18, -0.04, -1.0)))
    aim_bone(armature, "mixamorig:RightForeArm", Vector((-0.02, -0.14, -1.0)))
    rotate_about(armature, "mixamorig:Head", Vector((0.0, 0.0, 1.0)), -16.0)
    bpy.context.view_layer.update()
    return current_pose(armature)


def key_pose_frame(armature, frame, previous):
    for bone in armature.pose.bones:
        if bone.rotation_mode == "QUATERNION" and bone.name in previous:
            bone.rotation_quaternion.make_compatible(previous[bone.name])
        previous[bone.name] = Quaternion(bone.rotation_quaternion)
        key_bone(bone, frame)


def build_idle_action(armature, base_pose):
    action = bpy.data.actions.new("idle")
    if armature.animation_data is None:
        armature.animation_data_create()
    armature.animation_data.action = action
    previous = {}
    for frame in range(1, IDLE_FRAMES + 1):
        phase = 2.0 * math.pi * (frame - 1) / IDLE_FRAMES
        breath = 0.5 - 0.5 * math.cos(phase)
        apply_pose(armature, base_pose)
        rotate_about(armature, "mixamorig:Spine1", Vector((1.0, 0.0, 0.0)), -2.2 * breath)
        rotate_about(armature, "mixamorig:Spine2", Vector((1.0, 0.0, 0.0)), -2.6 * breath)
        rotate_about(armature, "mixamorig:LeftShoulder", Vector((1.0, 0.0, 0.0)), -2.0 * breath)
        rotate_about(armature, "mixamorig:RightShoulder", Vector((1.0, 0.0, 0.0)), -2.0 * breath)
        rotate_about(armature, "mixamorig:Head", Vector((1.0, 0.0, 0.0)), 1.5 * breath)
        key_pose_frame(armature, frame, previous)
    armature.animation_data.action = None
    return action


def cough_envelope(t):
    def pulse(center, width, amp):
        x = (t - center) / width
        return amp * math.exp(-x * x)

    spasm = (
        pulse(0.24, 0.14, 0.90)
        + pulse(0.50, 0.14, 0.78)
        + pulse(0.74, 0.15, 0.48)
    )
    fade_in = smoothstep(min(t / 0.18, 1.0))
    fade_out = smoothstep(min((1.0 - t) / 0.28, 1.0))
    return min(spasm, 1.0) * fade_in * fade_out


def build_cough_action(armature, base_pose):
    action = bpy.data.actions.new("cough")
    armature.animation_data.action = action
    previous = {}
    for frame in range(1, COUGH_FRAMES + 1):
        t = (frame - 1) / (COUGH_FRAMES - 1)
        spasm = cough_envelope(t)
        side = math.sin(t * math.pi * 3.0) * spasm
        apply_pose(armature, base_pose)
        rotate_about(armature, "mixamorig:Spine", Vector((1.0, 0.0, 0.0)), 2.2 * spasm)
        rotate_about(armature, "mixamorig:Spine1", Vector((1.0, 0.0, 0.0)), 3.2 * spasm)
        rotate_about(armature, "mixamorig:Spine2", Vector((1.0, 0.0, 0.0)), 2.8 * spasm)
        rotate_about(armature, "mixamorig:Spine1", Vector((0.0, 0.0, 1.0)), 1.5 * side)
        rotate_about(armature, "mixamorig:Neck", Vector((1.0, 0.0, 0.0)), 5.5 * spasm)
        rotate_about(armature, "mixamorig:Head", Vector((1.0, 0.0, 0.0)), 8.5 * spasm)
        rotate_about(armature, "mixamorig:Head", Vector((0.0, 0.0, 1.0)), 9.0 * spasm + 5.0 * side)
        rotate_about(armature, "mixamorig:LeftShoulder", Vector((1.0, 0.0, 0.0)), 3.0 * spasm)
        rotate_about(armature, "mixamorig:RightShoulder", Vector((1.0, 0.0, 0.0)), 3.0 * spasm)
        rotate_about(armature, "mixamorig:LeftArm", Vector((1.0, 0.0, 0.0)), 2.0 * spasm)
        rotate_about(armature, "mixamorig:RightArm", Vector((1.0, 0.0, 0.0)), 2.0 * spasm)
        rotate_about(armature, "mixamorig:LeftForeArm", Vector((1.0, 0.0, 0.0)), 3.5 * spasm)
        rotate_about(armature, "mixamorig:RightForeArm", Vector((1.0, 0.0, 0.0)), 3.5 * spasm)
        rotate_about(armature, "mixamorig:LeftUpLeg", Vector((1.0, 0.0, 0.0)), 1.2 * spasm)
        rotate_about(armature, "mixamorig:LeftLeg", Vector((1.0, 0.0, 0.0)), -2.0 * spasm)
        key_pose_frame(armature, frame, previous)
    armature.animation_data.action = None
    return action


def push_clip(armature, action, name):
    action.name = name
    action.use_fake_user = True
    first, last = (int(frame) for frame in action.frame_range)
    track = armature.animation_data.nla_tracks.new()
    track.name = name
    strip = track.strips.new(name, first, action)
    strip.action_frame_start = first
    strip.action_frame_end = last
    track.mute = True
    print(f"CLIP {name} frames={first}-{last}")


def main():
    output_path = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
    output_path.parent.mkdir(parents=True, exist_ok=True)
    clear_scene()
    armature, body = import_patient()
    attach_bandages(armature, body)
    base_pose = pose_lying_base(armature)
    idle_action = build_idle_action(armature, base_pose)
    cough_action = build_cough_action(armature, base_pose)

    check_arm_spread(armature, {"idle": idle_action, "cough": cough_action})

    push_clip(armature, idle_action, "idle")
    push_clip(armature, cough_action, "cough")
    armature.animation_data.action = None

    for image in bpy.data.images:
        if not image.packed_file:
            try:
                image.pack()
            except RuntimeError:
                pass

    bpy.ops.export_scene.gltf(
        filepath=str(output_path),
        export_format="GLB",
        export_animations=True,
        export_animation_mode="NLA_TRACKS",
        export_yup=True,
    )
    print(f"EXPORTED {output_path}")


main()
