import math

import bpy
from mathutils import Matrix, Vector

from deserter_animation import blend_matrices, build_pose_sequence, middle_frame, pose_of, set_world_matrix, smoothstep, world_matrix

UP = Vector((0.0, 0.0, 1.0))
SIDE = Vector((1.0, 0.0, 0.0))
HIPS = "mixamorig:Hips"
SPINE_BONES = ("mixamorig:Spine", "mixamorig:Spine1", "mixamorig:Spine2")
RIGHT_SHOULDER = "mixamorig:RightShoulder"
RIGHT_ARM = "mixamorig:RightArm"
RIGHT_FOREARM = "mixamorig:RightForeArm"
RIGHT_HAND = "mixamorig:RightHand"
LEFT_ARM = "mixamorig:LeftArm"
LEFT_FOREARM = "mixamorig:LeftForeArm"
LEFT_HAND = "mixamorig:LeftHand"
FORWARD = Vector((0.0, -1.0, 0.0))
LEGS = (
    ("mixamorig:LeftUpLeg", "mixamorig:LeftLeg", "mixamorig:LeftFoot"),
    ("mixamorig:RightUpLeg", "mixamorig:RightLeg", "mixamorig:RightFoot"),
)
BONE_AXIS = Vector((0.0, 1.0, 0.0))

THRUST_SOURCE_FRAMES = (1, 30)
THRUST_LUNGE_FRAMES = (7, 29)
THRUST_RETURN_FRAMES = 22
THRUST_ENTRY_FRAMES = 10
THRUST_STRIKE_FRAME = 27
THRUST_HOLD_END_FRAME = 30
THRUST_EXTEND_START_FRAME = 10
THRUST_REACH_FACTOR = 0.97
THRUST_HAND_INWARD_FACTOR = 0.55
THRUST_ELBOW_OUTWARD = 0.75
SHIELD_PULL_FRAMES = (6, 20)
SHIELD_RETURN_FRAMES = (30, 48)
SHIELD_ARM_BONES = (LEFT_ARM, LEFT_FOREARM, LEFT_HAND)
SHIELD_PULLED_UPPER_ARM = Vector((0.72, 0.35, -0.60))
SHIELD_PULLED_FOREARM = Vector((0.45, -0.88, -0.10))
SHIELD_PULLED_FACING = Vector((0.92, -0.38, 0.0))
SWORD_ARM_BONES = (RIGHT_SHOULDER, RIGHT_ARM, RIGHT_FOREARM, RIGHT_HAND)
OVERHEAD_ENTRY_FRAMES = 6
OVERHEAD_EXIT_FRAMES = 8


def apply_pose(armature, pose):
    for name, matrix in pose.items():
        armature.pose.bones[name].matrix_basis = matrix
    bpy.context.view_layer.update()


def current_pose(armature):
    return {bone.name: bone.matrix_basis.copy() for bone in armature.pose.bones}


def turn_bone(armature, name, turn):
    current = world_matrix(armature, name)
    pivot = current.to_translation()
    set_world_matrix(armature, name, Matrix.Translation(pivot) @ turn.to_4x4() @ Matrix.Translation(-pivot) @ current)


def aim_bone(armature, name, direction):
    pointing = (world_matrix(armature, name).to_3x3().normalized() @ BONE_AXIS).normalized()
    turn_bone(armature, name, pointing.rotation_difference(direction.normalized()).to_matrix())


def aim_at(armature, name, target):
    aim_bone(armature, name, target - world_matrix(armature, name).to_translation())


def blade_axis(armature, guard_action):
    armature.animation_data.action = guard_action
    bpy.context.scene.frame_set(middle_frame(guard_action))
    hand = world_matrix(armature, RIGHT_HAND).to_3x3().normalized()
    armature.animation_data.action = None
    axes = (Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0)))
    return max((sign * axis for axis in axes for sign in (1.0, -1.0)), key=lambda axis: (hand @ axis).dot(UP))


def aim_blade(armature, blade_local, direction):
    blade = (world_matrix(armature, RIGHT_HAND).to_3x3().normalized() @ blade_local).normalized()
    turn_bone(armature, RIGHT_HAND, blade.rotation_difference(direction.normalized()).to_matrix())


def bend_spine(armature, twist, lean):
    share = 1.0 / len(SPINE_BONES)
    for name in SPINE_BONES:
        turn_bone(armature, name, Matrix.Rotation(math.radians(twist * share), 3, UP))
        turn_bone(armature, name, Matrix.Rotation(math.radians(lean * share), 3, SIDE))


def leg_length(armature):
    thigh, shin, foot = LEGS[0]
    hip = world_matrix(armature, thigh).to_translation()
    knee = world_matrix(armature, shin).to_translation()
    ankle = world_matrix(armature, foot).to_translation()
    return (knee - hip).length + (ankle - knee).length


def reach_with_limb(armature, root, middle, end, target, fallback_bend, preferred_bend=None):
    start = world_matrix(armature, root).to_translation()
    joint = world_matrix(armature, middle).to_translation()
    upper = (joint - start).length
    lower = (world_matrix(armature, end).to_translation() - joint).length
    to_target = target - start
    distance = min(to_target.length, upper + lower - 1e-4)
    along = to_target.normalized()
    hint = preferred_bend if preferred_bend is not None else joint - start
    bend = hint - along * hint.dot(along)
    bend = bend.normalized() if bend.length > 1e-6 else fallback_bend
    reach = (upper * upper - lower * lower + distance * distance) / (2.0 * distance)
    height = math.sqrt(max(upper * upper - reach * reach, 0.0))
    aim_at(armature, root, start + along * reach + bend * height)
    aim_at(armature, middle, start + along * distance)


def place_rotation(armature, name, rotation):
    position = world_matrix(armature, name).to_translation()
    set_world_matrix(armature, name, Matrix.Translation(position) @ rotation.to_4x4())


def reach_planted_foot(armature, thigh, shin, foot, planted):
    reach_with_limb(armature, thigh, shin, foot, planted.to_translation(), FORWARD)
    place_rotation(armature, foot, planted.to_3x3())


def shift_hips_over_planted_feet(armature, forward, drop):
    planted = {foot: world_matrix(armature, foot) for _, _, foot in LEGS}
    length = leg_length(armature)
    offset = Vector((0.0, -forward * length, -drop * length))
    set_world_matrix(armature, HIPS, Matrix.Translation(offset) @ world_matrix(armature, HIPS))
    for thigh, shin, foot in LEGS:
        reach_planted_foot(armature, thigh, shin, foot, planted[foot])


def ramp(frame, start, end):
    return smoothstep(min(max((frame - start) / (end - start), 0.0), 1.0))


def blend_poses(start_pose, end_pose, weight, bones=None):
    blended = dict(start_pose)
    for name in bones or start_pose:
        blended[name] = blend_matrices(start_pose[name], end_pose[name], weight)
    return blended


def guard_axis(armature, guard_pose, bone, direction):
    apply_pose(armature, guard_pose)
    rotation = world_matrix(armature, bone).to_3x3().normalized()
    axes = (Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0)))
    return max((sign * axis for axis in axes for sign in (1.0, -1.0)), key=lambda axis: (rotation @ axis).dot(direction))


def roll_bone_toward(armature, name, local_axis, facing):
    along = (world_matrix(armature, name).to_3x3().normalized() @ BONE_AXIS).normalized()
    current = world_matrix(armature, LEFT_HAND).to_3x3().normalized() @ local_axis
    current = (current - along * current.dot(along)).normalized()
    wanted = (facing - along * facing.dot(along)).normalized()
    angle = current.angle(wanted)
    if current.cross(wanted).dot(along) < 0.0:
        angle = -angle
    turn_bone(armature, name, Matrix.Rotation(angle, 3, along))


def shield_pulled_pose(armature, body_pose, guard_pose, shield_face):
    apply_pose(armature, body_pose)
    for bone in SHIELD_ARM_BONES:
        armature.pose.bones[bone].matrix_basis = guard_pose[bone]
    bpy.context.view_layer.update()
    aim_bone(armature, LEFT_ARM, SHIELD_PULLED_UPPER_ARM)
    aim_bone(armature, LEFT_FOREARM, SHIELD_PULLED_FOREARM)
    roll_bone_toward(armature, LEFT_FOREARM, shield_face, SHIELD_PULLED_FACING.normalized())
    pulled = current_pose(armature)
    return {name: pulled[name] for name in SHIELD_ARM_BONES}


def transfer_wrist_twist(armature, blade_local, direction):
    hand = armature.pose.bones[RIGHT_HAND]
    aim_blade(armature, blade_local, direction)
    quaternion = hand.matrix_basis.to_quaternion()
    twist = 2.0 * math.atan2(quaternion.y, quaternion.w)
    if abs(twist) > 1e-4:
        for bone_name in (RIGHT_ARM, RIGHT_FOREARM):
            along = (world_matrix(armature, bone_name).to_3x3().normalized() @ BONE_AXIS).normalized()
            turn_bone(armature, bone_name, Matrix.Rotation(twist * 0.5, 3, along))
        hand.matrix_basis = Matrix.Identity(4)
        bpy.context.view_layer.update()
        aim_blade(armature, blade_local, direction)


def sword_thrust_pose(armature, body_pose, guard_pose, guard_hand_z, blade_local, reach, extend_weight):
    if extend_weight <= 0.0:
        return {name: guard_pose[name] for name in SWORD_ARM_BONES}
    apply_pose(armature, body_pose)
    for bone in SWORD_ARM_BONES:
        armature.pose.bones[bone].matrix_basis = guard_pose[bone]
    bpy.context.view_layer.update()
    shoulder = world_matrix(armature, RIGHT_ARM).to_translation()
    target_x = shoulder.x * THRUST_HAND_INWARD_FACTOR
    dx = target_x - shoulder.x
    dz = guard_hand_z - shoulder.z
    forward_span = math.sqrt(max(reach * reach - dx * dx - dz * dz, 0.01))
    thrust_target = Vector((target_x, shoulder.y - forward_span, guard_hand_z))
    reach_with_limb(
        armature,
        RIGHT_ARM,
        RIGHT_FOREARM,
        RIGHT_HAND,
        thrust_target,
        -UP,
        elbow_hint(-SIDE, THRUST_ELBOW_OUTWARD),
    )
    armature.pose.bones[RIGHT_HAND].matrix_basis = guard_pose[RIGHT_HAND]
    bpy.context.view_layer.update()
    transfer_wrist_twist(armature, blade_local, FORWARD)
    extended = current_pose(armature)
    return {name: blend_matrices(guard_pose[name], extended[name], extend_weight) for name in SWORD_ARM_BONES}


def pulse_weight(frame, rise_start, rise_end, fall_start, fall_end):
    if frame <= fall_start:
        return ramp(frame, rise_start, rise_end)
    return 1.0 - ramp(frame, fall_start, fall_end)


def cut_and_return(armature, source, guard_action, name):
    if armature.animation_data is None:
        armature.animation_data_create()
    first, last = THRUST_SOURCE_FRAMES
    clip_end = last - first + 1
    total_frames = clip_end + THRUST_RETURN_FRAMES
    guard = pose_of(armature, guard_action, middle_frame(guard_action))
    blade_local = blade_axis(armature, guard_action)
    shield_face = guard_axis(armature, guard, LEFT_HAND, FORWARD)
    apply_pose(armature, guard)
    guard_hand_z = world_matrix(armature, RIGHT_HAND).to_translation().z
    reach = arm_length(armature) * THRUST_REACH_FACTOR
    guard_arm = {bone: guard[bone] for bone in SHIELD_ARM_BONES}
    last_body = blend_poses(guard, pose_of(armature, source, last), ramp(last, first, first + THRUST_ENTRY_FRAMES))
    keys = []
    for clip_frame in range(1, total_frames + 1):
        if clip_frame <= clip_end:
            source_frame = first + clip_frame - 1
            source_pose = pose_of(armature, source, source_frame)
            body = blend_poses(guard, source_pose, ramp(source_frame, first, first + THRUST_ENTRY_FRAMES))
        else:
            body = blend_poses(last_body, guard, ramp(clip_frame, clip_end, total_frames))
        extend_weight = pulse_weight(
            clip_frame,
            THRUST_EXTEND_START_FRAME,
            THRUST_STRIKE_FRAME,
            THRUST_HOLD_END_FRAME,
            total_frames,
        )
        shield_weight = pulse_weight(
            clip_frame,
            SHIELD_PULL_FRAMES[0],
            SHIELD_PULL_FRAMES[1],
            SHIELD_RETURN_FRAMES[0],
            SHIELD_RETURN_FRAMES[1],
        )
        sword_arm = sword_thrust_pose(
            armature,
            body,
            guard,
            guard_hand_z,
            blade_local,
            reach,
            extend_weight,
        )
        pulled = shield_pulled_pose(armature, body, guard, shield_face)
        shield_arm = blend_poses(guard_arm, pulled, shield_weight)
        pose = dict(body)
        pose.update(sword_arm)
        pose.update(shield_arm)
        keys.append((clip_frame, pose))
    armature.animation_data.action = None
    print(f"THRUST cut {first}-{last} of {source.name}, level thrust at z={guard_hand_z:.2f}, shield arm out, back to the guard in {THRUST_RETURN_FRAMES} frames")
    return build_pose_sequence(armature, name, keys)


def hips_travel(armature, action, frames):
    start, end = frames
    armature.animation_data.action = action
    bpy.context.scene.frame_set(start)
    begin = world_matrix(armature, HIPS).to_translation()
    bpy.context.scene.frame_set(end)
    travel = world_matrix(armature, HIPS).to_translation() - begin
    armature.animation_data.action = None
    return Vector((travel.x, travel.y, 0.0)).length


def arm_length(armature):
    shoulder = world_matrix(armature, RIGHT_ARM).to_translation()
    elbow = world_matrix(armature, RIGHT_FOREARM).to_translation()
    wrist = world_matrix(armature, RIGHT_HAND).to_translation()
    return (elbow - shoulder).length + (wrist - elbow).length


def elbow_hint(outward, weight):
    return (outward * weight - UP).normalized()


def tilt_overhead_plane(armature, pose, tilt_weight, clear_weight, follow_weight):
    if tilt_weight <= 0.0 and clear_weight <= 0.0 and follow_weight <= 0.0:
        return pose
    apply_pose(armature, pose)
    if tilt_weight > 0.0:
        for bone_name, degrees in OVERHEAD_SPINE_TILT:
            turn_bone(armature, bone_name, Matrix.Rotation(math.radians(degrees * tilt_weight), 3, -FORWARD))
    if follow_weight > 0.0:
        pitch = Matrix.Rotation(math.radians(OVERHEAD_FOLLOW_PITCH_DEGREES * follow_weight), 3, SIDE)
        turn_bone(armature, RIGHT_ARM, pitch)
        turn_bone(armature, LEFT_ARM, pitch)
    if clear_weight > 0.0:
        turn_bone(armature, RIGHT_ARM, Matrix.Rotation(math.radians(OVERHEAD_RIGHT_ELBOW_CLEAR_DEGREES * clear_weight), 3, UP))
    return current_pose(armature)


def adapt_mixamo_slash(armature, source, guard_action, name):
    if armature.animation_data is None:
        armature.animation_data_create()
    first, last = (int(frame) for frame in source.frame_range)
    guard = pose_of(armature, guard_action, middle_frame(guard_action))
    keys = []
    for frame in range(first, last + 1):
        source_pose = pose_of(armature, source, frame)
        active = pulse_weight(
            frame,
            first,
            first + OVERHEAD_ENTRY_FRAMES,
            last - OVERHEAD_EXIT_FRAMES,
            last,
        )
        pose = blend_poses(guard, source_pose, active)
        keys.append((frame - first + 1, pose))
    armature.animation_data.action = None
    print(f"OVERHEAD raw Mixamo {first}-{last} of {source.name}")
    return build_pose_sequence(armature, name, keys)
