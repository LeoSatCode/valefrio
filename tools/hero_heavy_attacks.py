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
SHIELD_PULL_FRAMES = (6, 22)
SHIELD_ARM_BONES = (LEFT_ARM, LEFT_FOREARM, LEFT_HAND)
SHIELD_PULLED_UPPER_ARM = Vector((0.3, 0.25, -0.92))
SHIELD_PULLED_FOREARM = Vector((0.12, -1.0, -0.15))
SHIELD_PULLED_FACING = Vector((1.0, 0.0, 0.0))
SWORD_ARM_BONES = (RIGHT_SHOULDER, RIGHT_ARM, RIGHT_FOREARM, RIGHT_HAND)
SWORD_ARM_FRAMES = (13, 21)
RAISED = {
    "hips_forward": -0.04,
    "hips_drop": 0.02,
    "lean": -8.0,
    "hands_forward": 0.3,
    "hands_up": 0.72,
    "elbows_out": 1.0,
    "blade": Vector((0.0, 0.55, 1.0)),
}
CUT = {
    "hips_forward": 0.12,
    "hips_drop": 0.12,
    "lean": 20.0,
    "hands_forward": 0.85,
    "hands_up": -0.5,
    "elbows_out": 0.6,
    "blade": Vector((0.0, -1.0, -0.4)),
}
CUT_KEYS = ((1, "guard"), (18, "raised"), (24, "raised"), (28, "cut"), (34, "cut"), (46, "guard"))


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


def shield_pulled_back(armature, strike_pose, guard_pose):
    shield_face = guard_axis(armature, guard_pose, LEFT_HAND, FORWARD)
    apply_pose(armature, strike_pose)
    aim_bone(armature, LEFT_ARM, SHIELD_PULLED_UPPER_ARM)
    aim_bone(armature, LEFT_FOREARM, SHIELD_PULLED_FOREARM)
    roll_bone_toward(armature, LEFT_FOREARM, shield_face, SHIELD_PULLED_FACING.normalized())
    pulled = current_pose(armature)
    return {name: pulled[name] for name in SHIELD_ARM_BONES}


def cut_and_return(armature, source, guard_action, name):
    if armature.animation_data is None:
        armature.animation_data_create()
    first, last = THRUST_SOURCE_FRAMES
    guard = pose_of(armature, guard_action, middle_frame(guard_action))
    pulled = shield_pulled_back(armature, pose_of(armature, source, THRUST_STRIKE_FRAME), guard)
    guard_arm = {bone: guard[bone] for bone in SHIELD_ARM_BONES}
    keys = []
    for frame in range(first, last + 1):
        source_pose = pose_of(armature, source, frame)
        pose = blend_poses(guard, source_pose, ramp(frame, first, first + THRUST_ENTRY_FRAMES))
        sword_arm = blend_poses(guard, source_pose, ramp(frame, *SWORD_ARM_FRAMES), SWORD_ARM_BONES)
        pose.update({bone: sword_arm[bone] for bone in SWORD_ARM_BONES})
        shield_arm = blend_poses(guard_arm, pulled, ramp(frame, *SHIELD_PULL_FRAMES))
        pose.update(shield_arm)
        keys.append((frame - first + 1, pose))
    keys.append((last - first + 1 + THRUST_RETURN_FRAMES, guard))
    armature.animation_data.action = None
    print(f"THRUST cut {first}-{last} of {source.name}, shield arm pulled back, back to the guard in {THRUST_RETURN_FRAMES} frames")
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


def two_handed_pose(armature, guard, blade_local, shape):
    apply_pose(armature, guard)
    right = world_matrix(armature, RIGHT_HAND)
    left_from_right = right.inverted() @ world_matrix(armature, LEFT_HAND)
    shift_hips_over_planted_feet(armature, shape["hips_forward"], shape["hips_drop"])
    bend_spine(armature, 0.0, shape["lean"])
    length = arm_length(armature)
    shoulders = (world_matrix(armature, RIGHT_ARM).to_translation() + world_matrix(armature, LEFT_ARM).to_translation()) / 2.0
    grip = shoulders + FORWARD * shape["hands_forward"] * length + UP * shape["hands_up"] * length
    reach_with_limb(armature, RIGHT_ARM, RIGHT_FOREARM, RIGHT_HAND, grip, -UP, elbow_hint(-SIDE, shape["elbows_out"]))
    aim_blade(armature, blade_local, shape["blade"])
    held = world_matrix(armature, RIGHT_HAND) @ left_from_right
    reach_with_limb(armature, LEFT_ARM, LEFT_FOREARM, LEFT_HAND, held.to_translation(), -UP, elbow_hint(SIDE, shape["elbows_out"]))
    place_rotation(armature, LEFT_HAND, held.to_3x3())
    pose = current_pose(armature)
    apply_pose(armature, guard)
    return pose


def build_overhead_cut(armature, guard_action, name):
    if armature.animation_data is None:
        armature.animation_data_create()
    blade_local = blade_axis(armature, guard_action)
    guard = pose_of(armature, guard_action, middle_frame(guard_action))
    armature.animation_data.action = None
    poses = {
        "guard": guard,
        "raised": two_handed_pose(armature, guard, blade_local, RAISED),
        "cut": two_handed_pose(armature, guard, blade_local, CUT),
    }
    return build_pose_sequence(armature, name, [(frame, poses[key]) for frame, key in CUT_KEYS])
