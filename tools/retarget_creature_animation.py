import math
import os
import sys

import bpy
from mathutils import Matrix, Vector

RIG_NAME = "thing_rig"
SOURCE_PREFIX = "mixamorig:"
FRAMES_PER_SECOND = 24
ROTATED_BONES = (
    ("hips", "Hips"),
    ("spine", "Spine1"),
    ("chest", "Spine2"),
    ("neck", "Neck"),
    ("head", "Head"),
    ("shoulder.L", "LeftShoulder"),
    ("shoulder.R", "RightShoulder"),
)
PLACED_CONTROLS = (
    ("ik_hand.L", "LeftHand", ("upper_arm.L", "forearm.L"), ("LeftArm", "LeftForeArm"), 0.166),
    ("ik_hand.R", "RightHand", ("upper_arm.R", "forearm.R"), ("RightArm", "RightForeArm"), 0.166),
    ("ik_foot.L", "LeftFoot", ("thigh.L", "shin.L"), ("LeftUpLeg", "LeftLeg"), 0.181),
    ("ik_foot.R", "RightFoot", ("thigh.R", "shin.R"), ("RightUpLeg", "RightLeg"), 0.181),
)
POLES = (
    ("pole_elbow.L", "shoulder.L", ("LeftArm", "LeftForeArm", "LeftHand")),
    ("pole_elbow.R", "shoulder.R", ("RightArm", "RightForeArm", "RightHand")),
    ("pole_knee.L", "thigh.L", ("LeftUpLeg", "LeftLeg", "LeftFoot")),
    ("pole_knee.R", "thigh.R", ("RightUpLeg", "RightLeg", "RightFoot")),
)
POLE_DISTANCE = 0.5
CLAWS = ("claw_inner", "claw_middle", "claw_ring", "claw_outer")
CLAW_CURL = 10.0
CLAW_TIP_CURL = 20.0
FOOT_CONTACT_HEIGHT = 0.03


def import_source(fbx_path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=fbx_path)
    imported = [obj for obj in bpy.data.objects if obj not in before]
    source = next(obj for obj in imported if obj.type == "ARMATURE")
    for obj in imported:
        obj.hide_render = True
    return source, imported


def source_bone(source, name):
    return source.pose.bones[SOURCE_PREFIX + name]


def rest_rotation(armature, bone_name):
    bone = armature.data.bones[bone_name]
    return (armature.matrix_world @ bone.matrix_local).to_quaternion()


def posed_matrix(armature, pose_bone):
    return armature.matrix_world @ pose_bone.matrix


def source_delta(source, name):
    pose_bone = source_bone(source, name)
    posed = posed_matrix(source, pose_bone).to_quaternion()
    return posed @ rest_rotation(source, pose_bone.name).inverted()


def source_point(source, name, scale):
    return posed_matrix(source, source_bone(source, name)).translation * scale


def limb_length(armature, bone_names):
    world_scale = armature.matrix_world.to_scale().x
    return sum(armature.data.bones[name].length for name in bone_names) * world_scale


def place_bone(rig, name, world_point, world_rotation):
    bpy.context.view_layer.update()
    world = Matrix.Translation(world_point) @ world_rotation.to_matrix().to_4x4()
    rig.pose.bones[name].matrix = rig.matrix_world.inverted() @ world


def rotate_bone_in_place(rig, name, world_rotation):
    bpy.context.view_layer.update()
    head = posed_matrix(rig, rig.pose.bones[name]).translation
    place_bone(rig, name, head, world_rotation)


def reset_pose(rig):
    for bone in rig.pose.bones:
        bone.rotation_mode = "XYZ"
        bone.location = (0.0, 0.0, 0.0)
        bone.rotation_euler = (0.0, 0.0, 0.0)
        bone.scale = (1.0, 1.0, 1.0)


def curl_claws(rig):
    for side in ("L", "R"):
        for claw in CLAWS:
            rig.pose.bones[f"{claw}.{side}"].rotation_euler = (math.radians(CLAW_CURL), 0.0, 0.0)
            rig.pose.bones[f"{claw}_tip.{side}"].rotation_euler = (
                math.radians(CLAW_TIP_CURL),
                0.0,
                0.0,
            )


def pose_frame(rig, source, scale):
    reset_pose(rig)
    curl_claws(rig)
    hips_point = source_point(source, "Hips", scale)
    hips_rotation = source_delta(source, "Hips") @ rest_rotation(rig, "hips")
    place_bone(rig, "hips", hips_point, hips_rotation)
    for target, source_name in ROTATED_BONES[1:]:
        rotation = source_delta(source, source_name) @ rest_rotation(rig, target)
        rotate_bone_in_place(rig, target, rotation)
    for target, source_name, target_limb, source_limb, ground_lift in PLACED_CONTROLS:
        bpy.context.view_layer.update()
        rotation = source_delta(source, source_name) @ rest_rotation(rig, target)
        source_bones = tuple(SOURCE_PREFIX + name for name in source_limb)
        limb_scale = limb_length(rig, target_limb) / limb_length(source, source_bones)
        root = posed_matrix(rig, rig.pose.bones[target_limb[0]]).translation
        reach = source_point(source, source_name, 1.0) - source_point(source, source_limb[0], 1.0)
        point = root + reach * limb_scale
        point.z = source_point(source, source_name, scale).z + ground_lift
        place_bone(rig, target, point, rotation)
    for pole, chain_root, (upper, middle, end) in POLES:
        bpy.context.view_layer.update()
        root = posed_matrix(rig, rig.pose.bones[chain_root]).translation
        source_upper = source_point(source, upper, scale)
        source_joint = source_point(source, middle, scale)
        source_end = source_point(source, end, scale)
        bend = (source_joint - (source_upper + source_end) * 0.5).normalized()
        pole_point = (root + source_end) * 0.5 + bend * POLE_DISTANCE
        place_bone(rig, pole, pole_point, rest_rotation(rig, pole))


def key_frame(rig, frame, previous_eulers):
    for bone in rig.pose.bones:
        previous = previous_eulers.get(bone.name)
        if previous is not None:
            euler = bone.rotation_euler.copy()
            euler.make_compatible(previous)
            bone.rotation_euler = euler
        previous_eulers[bone.name] = bone.rotation_euler.copy()
        bone.keyframe_insert("location", frame=frame)
        bone.keyframe_insert("rotation_euler", frame=frame)


def set_source_time(source_frame):
    whole = math.floor(source_frame)
    bpy.context.scene.frame_set(whole, subframe=source_frame - whole)


def stance_speed(source, source_action, scale):
    start, end = (int(value) for value in source_action.frame_range)
    speeds = []
    for foot in ("LeftFoot", "RightFoot"):
        track = []
        for frame in range(start, end + 1):
            set_source_time(frame)
            track.append(source_point(source, foot, scale))
        floor = min(point.z for point in track)
        for previous, point in zip(track, track[1:]):
            if max(previous.z, point.z) < floor + FOOT_CONTACT_HEIGHT:
                speeds.append(point.y - previous.y)
    if not speeds:
        return 0.0
    speeds.sort()
    return speeds[len(speeds) // 2] * 30.0


def retarget(rig, source, action_name):
    source_action = source.animation_data.action
    source_start, source_end = source_action.frame_range
    source_length = source_end - source_start
    frame_count = round(source_length * FRAMES_PER_SECOND / 30.0)
    rig_hip_height = (rig.matrix_world @ rig.data.bones["hips"].head_local).z
    source_hip_height = (source.matrix_world @ source.data.bones[SOURCE_PREFIX + "Hips"].head_local).z
    scale = rig_hip_height / source_hip_height
    rig.animation_data_create()
    existing = bpy.data.actions.get(action_name)
    if existing:
        bpy.data.actions.remove(existing)
    action = bpy.data.actions.new(action_name)
    action.use_fake_user = True
    rig.animation_data.action = action
    previous_eulers = {}
    for frame in range(1, frame_count + 2):
        progress = ((frame - 1) % frame_count) / frame_count
        set_source_time(source_start + progress * source_length)
        pose_frame(rig, source, scale)
        key_frame(rig, frame, previous_eulers)
    action.use_frame_range = True
    action.frame_start = 1
    action.frame_end = frame_count + 1
    speed = stance_speed(source, source_action, scale)
    print(f"RETARGETED {action_name}: {frame_count} frames, scale {scale:.3f}, model speed {speed:.3f} m/s")
    return action


def remove_source(imported):
    for obj in imported:
        data = obj.data
        bpy.data.objects.remove(obj, do_unlink=True)
        if data is not None and data.users == 0:
            if isinstance(data, bpy.types.Armature):
                bpy.data.armatures.remove(data)
            elif isinstance(data, bpy.types.Mesh):
                bpy.data.meshes.remove(data)
    for action in list(bpy.data.actions):
        if action.users == 0 and not action.use_fake_user:
            bpy.data.actions.remove(action)


def render_preview(rig, action, output_dir):
    os.makedirs(output_dir, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.render.resolution_x = 540
    scene.render.resolution_y = 540
    scene.render.resolution_percentage = 100
    camera_data = bpy.data.cameras.new("preview_camera")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = 2.4
    camera = bpy.data.objects.new("preview_camera", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.location = (3.0, -4.0, 2.6)
    target = Vector((0.0, -0.3, 0.6))
    camera.rotation_euler = (target - camera.location).to_track_quat("-Z", "Y").to_euler()
    rig.animation_data.action = action
    scene.frame_start = int(action.frame_start)
    scene.frame_end = int(action.frame_end) - 1
    scene.render.fps = FRAMES_PER_SECOND
    scene.render.filepath = os.path.join(output_dir, f"{action.name}_")
    bpy.ops.render.render(animation=True)
    bpy.data.objects.remove(camera, do_unlink=True)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    fbx_path = os.path.abspath(arguments[0])
    action_name = arguments[1]
    output_path = os.path.abspath(arguments[2])
    preview_dir = os.path.abspath(arguments[3]) if len(arguments) > 3 else None
    rig = bpy.data.objects[RIG_NAME]
    source, imported = import_source(fbx_path)
    bpy.context.scene.render.fps = 30
    action = retarget(rig, source, action_name)
    remove_source(imported)
    bpy.context.scene.render.fps = FRAMES_PER_SECOND
    if preview_dir:
        render_preview(rig, action, preview_dir)
    bpy.ops.wm.save_as_mainfile(filepath=output_path, relative_remap=True)
    print(f"saved {output_path}")


main()
