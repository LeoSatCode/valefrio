import math

import bpy
from mathutils import Matrix, Quaternion, Vector

HIPS = "mixamorig:Hips"
SPINE = "mixamorig:Spine1"
RIGHT_ARM = "mixamorig:RightArm"
RIGHT_FOREARM = "mixamorig:RightForeArm"
RIGHT_HAND = "mixamorig:RightHand"
LEFT_ARM = "mixamorig:LeftArm"
LEFT_FOREARM = "mixamorig:LeftForeArm"
HAND_BONES = ["mixamorig:LeftHand", "mixamorig:RightHand"]
ARM_BONES = [
    f"mixamorig:{side}{part}" for side in ("Left", "Right") for part in ("Shoulder", "Arm", "ForeArm", "Hand")
]
WORLD_UP = Vector((0.0, 0.0, 1.0))
WORLD_SIDE = Vector((1.0, 0.0, 0.0))

CUT_SECONDS = 1.0
CLIP_SECONDS = 7.0 / 3.0

SLASH_TIMELINE = [
    (0.0, 1.0, "smooth"),
    (0.8, 12.0, "smooth"),
    (0.84, 13.0, "linear"),
    (CUT_SECONDS, 20.0, "accelerate"),
    (CLIP_SECONDS, 46.0, "decelerate"),
]

LUNGE_SCALE = 0.4
RAISE_DEGREES = 55.0
RAISE_WEIGHT = [(0.13, 0.0), (0.67, 1.0), (0.84, 1.0), (0.97, 0.0)]
WRIST_COUNTER = 0.7
TREMBLE_SECONDS = (0.6, 0.84)
TREMBLE_DEGREES = 1.6
TREMBLE_HERTZ = 11.0
SHIELD_RAISE_DEGREES = 20.0
SHIELD_RAISE_WEIGHT = [(0.3, 0.0), (0.75, 1.0), (1.15, 1.0), (1.7, 0.0)]
HUNCH_DEGREES = [(0.0, 0.0), (0.33, 0.0), (0.8, -6.0), (CUT_SECONDS, 4.0), (1.15, 12.0), (2.0, 10.0), (CLIP_SECONDS, 0.0)]


def key_bone(pose_bone, frame):
    pose_bone.keyframe_insert("location", frame=frame)
    if pose_bone.rotation_mode == "QUATERNION":
        pose_bone.keyframe_insert("rotation_quaternion", frame=frame)
    else:
        pose_bone.keyframe_insert("rotation_euler", frame=frame)


def middle_frame(action):
    first, last = action.frame_range
    return int(first + (last - first) * 0.5)


def world_matrix(armature, name):
    return armature.matrix_world @ armature.pose.bones[name].matrix


def set_world_matrix(armature, name, matrix):
    armature.pose.bones[name].matrix = armature.matrix_world.inverted() @ matrix
    bpy.context.view_layer.update()


def rotate_about(armature, name, axis, degrees):
    if abs(degrees) < 1e-4 or axis.length < 1e-6:
        return
    current = world_matrix(armature, name)
    pivot = current.to_translation()
    turn = Matrix.Rotation(math.radians(degrees), 4, axis.normalized())
    set_world_matrix(armature, name, Matrix.Translation(pivot) @ turn @ Matrix.Translation(-pivot) @ current)


def smoothstep(t):
    return t * t * (3.0 - 2.0 * t)


SHAPES = {
    "smooth": smoothstep,
    "linear": lambda t: t,
    "accelerate": lambda t: t ** 1.6,
    "decelerate": lambda t: 1.0 - (1.0 - t) ** 2,
}


def source_frame(seconds):
    for (start, start_frame, _), (end, end_frame, shape) in zip(SLASH_TIMELINE, SLASH_TIMELINE[1:]):
        if seconds <= end:
            t = (seconds - start) / (end - start)
            return start_frame + (end_frame - start_frame) * SHAPES[shape](t)
    return SLASH_TIMELINE[-1][1]


def curve(points, seconds):
    if seconds <= points[0][0]:
        return points[0][1]
    for (start, start_value), (end, end_value) in zip(points, points[1:]):
        if seconds <= end:
            t = smoothstep((seconds - start) / (end - start))
            return start_value + (end_value - start_value) * t
    return points[-1][1]


def elevation_axis(armature, upper, lower):
    direction = world_matrix(armature, lower).to_translation() - world_matrix(armature, upper).to_translation()
    return direction.cross(WORLD_UP)


def tremble(seconds):
    start, end = TREMBLE_SECONDS
    if not start <= seconds <= end:
        return 0.0
    fade = math.sin(math.pi * (seconds - start) / (end - start))
    return TREMBLE_DEGREES * fade * math.sin(2.0 * math.pi * TREMBLE_HERTZ * seconds)


def shorten_lunge(armature, start):
    hips = world_matrix(armature, HIPS)
    travel = hips.to_translation() - start
    shortened = Vector((start.x + travel.x * LUNGE_SCALE, start.y + travel.y * LUNGE_SCALE, hips.to_translation().z))
    set_world_matrix(armature, HIPS, Matrix.Translation(shortened - hips.to_translation()) @ hips)


def tired_pose(armature, seconds):
    rotate_about(armature, SPINE, WORLD_SIDE, curve(HUNCH_DEGREES, seconds))
    raise_degrees = RAISE_DEGREES * curve(RAISE_WEIGHT, seconds) + tremble(seconds)
    raise_axis = elevation_axis(armature, RIGHT_ARM, RIGHT_FOREARM)
    rotate_about(armature, RIGHT_ARM, raise_axis, raise_degrees)
    rotate_about(armature, RIGHT_HAND, raise_axis, -WRIST_COUNTER * raise_degrees)
    shield_degrees = SHIELD_RAISE_DEGREES * curve(SHIELD_RAISE_WEIGHT, seconds)
    rotate_about(armature, LEFT_ARM, elevation_axis(armature, LEFT_ARM, LEFT_FOREARM), shield_degrees)


def build_tired_slash(armature, slash_action):
    scene = bpy.context.scene
    fps = scene.render.fps
    last_frame = round(CLIP_SECONDS * fps)
    names = [bone.name for bone in armature.pose.bones]
    armature.animation_data.action = slash_action
    scene.frame_set(int(SLASH_TIMELINE[0][1]))
    lunge_start = world_matrix(armature, HIPS).to_translation()
    poses = []
    for frame in range(last_frame + 1):
        seconds = frame / fps
        source = source_frame(seconds)
        for bone in armature.pose.bones:
            bone.matrix_basis = Matrix()
        scene.frame_set(int(source), subframe=source - int(source))
        shorten_lunge(armature, lunge_start)
        tired_pose(armature, seconds)
        poses.append({name: armature.pose.bones[name].matrix_basis.copy() for name in names})
    attack = bpy.data.actions.new("attack")
    armature.animation_data.action = attack
    previous = {}
    for frame, pose in enumerate(poses):
        for name in names:
            bone = armature.pose.bones[name]
            bone.matrix_basis = pose[name]
            if bone.rotation_mode == "QUATERNION" and name in previous:
                bone.rotation_quaternion.make_compatible(previous[name])
            previous[name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"TIRED SLASH frames=0-{last_frame} cut={round(CUT_SECONDS * fps)}")
    return attack


def blend_matrices(source, target, weight):
    source_location, source_rotation, source_scale = source.decompose()
    target_location, target_rotation, target_scale = target.decompose()
    return Matrix.LocRotScale(
        source_location.lerp(target_location, weight),
        source_rotation.slerp(target_rotation, weight),
        source_scale.lerp(target_scale, weight),
    )


def guard_weight(frame, first, release_frames):
    if release_frames is None:
        return 1.0
    return 1.0 - smoothstep(min(1.0, (frame - first) / release_frames))


def move_from_the_guard_arms(armature, action, idle_action, release_frames=None):
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    guard = {name: armature.pose.bones[name].matrix_basis.copy() for name in ARM_BONES}
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    bpy.context.scene.frame_set(first)
    start = {name: armature.pose.bones[name].matrix_basis.inverted() for name in ARM_BONES}
    poses = []
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        weight = guard_weight(frame, first, release_frames)
        poses.append(
            {
                name: blend_matrices(
                    armature.pose.bones[name].matrix_basis,
                    guard[name] @ start[name] @ armature.pose.bones[name].matrix_basis,
                    weight,
                )
                for name in ARM_BONES
            }
        )
    previous = {}
    for frame, pose in zip(range(first, last + 1), poses):
        for name in ARM_BONES:
            bone = armature.pose.bones[name]
            bone.matrix_basis = pose[name]
            if bone.rotation_mode == "QUATERNION" and name in previous:
                bone.rotation_quaternion.make_compatible(previous[name])
            previous[name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"ARMS of {action.name} move from the guard arms for frames {first}-{last}")


def hold_weapons_like_the_guard(armature, action, idle_action):
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    hips = world_matrix(armature, HIPS).to_quaternion()
    guard_grip = {
        name: hips.inverted() @ world_matrix(armature, name).to_quaternion() for name in HAND_BONES
    }
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        hips = world_matrix(armature, HIPS).to_quaternion()
        for name in HAND_BONES:
            wrist = world_matrix(armature, name).to_translation()
            grip = (hips @ guard_grip[name]).to_matrix().to_4x4()
            set_world_matrix(armature, name, Matrix.Translation(wrist) @ grip)
            key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"HANDS hold the guard grip in {action.name} for frames {first}-{last}")


HANGING_BLADE = Vector((0.0, -0.45, -1.0)).normalized()


def let_the_sword_hang(armature, action, idle_action):
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    idle_hand = world_matrix(armature, RIGHT_HAND).to_3x3().normalized()
    blade_local = max(
        (sign * axis for axis in (Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0)))
         for sign in (1.0, -1.0)),
        key=lambda axis: (idle_hand @ axis).dot(WORLD_UP),
    )
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        hand = world_matrix(armature, RIGHT_HAND)
        blade = (hand.to_3x3().normalized() @ blade_local).normalized()
        turn = blade.rotation_difference(HANGING_BLADE).to_matrix().to_4x4()
        wrist = hand.to_translation()
        set_world_matrix(armature, RIGHT_HAND, Matrix.Translation(wrist) @ turn @ Matrix.Translation(-wrist) @ hand)
        key_bone(armature.pose.bones[RIGHT_HAND], frame)
    armature.animation_data.action = None
    print(f"SWORD hangs in {action.name} for frames {first}-{last}")


def keep_hips_in_place(armature, action):
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    bpy.context.scene.frame_set(first)
    anchor = world_matrix(armature, HIPS).to_translation()
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        hips = world_matrix(armature, HIPS)
        position = hips.to_translation()
        planted = Vector((anchor.x, anchor.y, position.z))
        set_world_matrix(armature, HIPS, Matrix.Translation(planted - position) @ hips)
        key_bone(armature.pose.bones[HIPS], frame)
    armature.animation_data.action = None
    print(f"HIPS stay in place in {action.name} for frames {first}-{last}")


def pose_of(armature, action, frame):
    armature.animation_data.action = action
    bpy.context.scene.frame_set(frame)
    pose = {bone.name: bone.matrix_basis.copy() for bone in armature.pose.bones}
    armature.animation_data.action = None
    return pose


def build_pose_sequence(armature, name, keys):
    sequence = bpy.data.actions.new(name)
    armature.animation_data.action = sequence
    previous = {}
    last_frame = keys[-1][0]
    for (start, start_pose), (end, end_pose) in zip(keys, keys[1:]):
        for frame in range(start, end + 1 if end == last_frame else end):
            weight = smoothstep((frame - start) / (end - start))
            for bone_name, start_matrix in start_pose.items():
                bone = armature.pose.bones[bone_name]
                bone.matrix_basis = blend_matrices(start_matrix, end_pose[bone_name], weight)
                if bone.rotation_mode == "QUATERNION" and bone_name in previous:
                    bone.rotation_quaternion.make_compatible(previous[bone_name])
                previous[bone_name] = Quaternion(bone.rotation_quaternion)
                key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"POSES of {name} at frames {[frame for frame, _ in keys]}")
    return sequence


def cut_action(armature, action, first, last, name):
    names = [bone.name for bone in armature.pose.bones]
    armature.animation_data.action = action
    poses = []
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        poses.append({bone: armature.pose.bones[bone].matrix_basis.copy() for bone in names})
    cut = bpy.data.actions.new(name)
    armature.animation_data.action = cut
    previous = {}
    for frame, pose in enumerate(poses, start=1):
        for bone_name in names:
            bone = armature.pose.bones[bone_name]
            bone.matrix_basis = pose[bone_name]
            if bone.rotation_mode == "QUATERNION" and bone_name in previous:
                bone.rotation_quaternion.make_compatible(previous[bone_name])
            previous[bone_name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"CUT {name} from {action.name} frames {first}-{last}")
    return cut
