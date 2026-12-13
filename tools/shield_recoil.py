import math

import bpy
from mathutils import Matrix, Vector

from deserter_animation import curve, key_bone, middle_frame, rotate_about, world_matrix

SHIELD_ARM_BONES = ("mixamorig:LeftShoulder", "mixamorig:LeftArm", "mixamorig:LeftForeArm", "mixamorig:LeftHand")
UPPER_ARM = "mixamorig:LeftArm"
FOREARM = "mixamorig:LeftForeArm"
HAND = "mixamorig:LeftHand"
CHEST = "mixamorig:Spine2"
HIPS = "mixamorig:Hips"
SPINE = "mixamorig:Spine"
WORLD_UP = Vector((0.0, 0.0, 1.0))
MODEL_FORWARD = Vector((0.0, -1.0))
PUSH_BACK_DEGREES = 18.0
ELBOW_FOLD_DEGREES = 10.0
SHIELD_FACING_HOLD = 0.8
RECOIL_WEIGHT = [(0.0, 0.0), (0.1, 1.0), (0.3, 0.75), (0.8, 0.0)]


def guard_arm_bases(armature, guard_action):
    armature.animation_data.action = guard_action
    bpy.context.scene.frame_set(middle_frame(guard_action))
    return {name: armature.pose.bones[name].matrix_basis.copy() for name in SHIELD_ARM_BONES}


def chest_axes(armature):
    chest = world_matrix(armature, CHEST).to_3x3()
    return chest @ Vector((0.0, 1.0, 0.0)), chest @ Vector((0.0, 0.0, 1.0))


def backward_turn(axis, offset, forward):
    turned = Matrix.Rotation(math.radians(1.0), 3, axis.normalized()) @ offset
    return axis if turned.dot(forward) < offset.dot(forward) else -axis


def push_shield_back(armature, weight):
    up, forward = chest_axes(armature)
    shoulder = world_matrix(armature, UPPER_ARM).to_translation()
    elbow = world_matrix(armature, FOREARM).to_translation()
    push_axis = backward_turn(up, elbow - shoulder, forward)
    rotate_about(armature, UPPER_ARM, push_axis, PUSH_BACK_DEGREES * weight)
    elbow = world_matrix(armature, FOREARM).to_translation()
    wrist = world_matrix(armature, HAND).to_translation()
    hinge = (elbow - shoulder).cross(wrist - elbow)
    fold_axis = backward_turn(hinge, wrist - elbow, forward)
    rotate_about(armature, FOREARM, fold_axis, ELBOW_FOLD_DEGREES * weight)
    rotate_about(armature, HAND, push_axis, -PUSH_BACK_DEGREES * weight * SHIELD_FACING_HOLD)
    rotate_about(armature, HAND, fold_axis, -ELBOW_FOLD_DEGREES * weight * SHIELD_FACING_HOLD)


def steady_shield_arm(armature, recoil_action, guard_action):
    guard = guard_arm_bases(armature, guard_action)
    armature.animation_data.action = recoil_action
    scene = bpy.context.scene
    first, last = (int(frame) for frame in recoil_action.frame_range)
    for frame in range(first, last + 1):
        for pose_bone in armature.pose.bones:
            pose_bone.matrix_basis = Matrix()
        scene.frame_set(frame)
        for name, basis in guard.items():
            armature.pose.bones[name].matrix_basis = basis.copy()
        bpy.context.view_layer.update()
        seconds = (frame - first) / scene.render.fps
        push_shield_back(armature, curve(RECOIL_WEIGHT, seconds))
        for name in SHIELD_ARM_BONES:
            key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"SHIELD ARM steadied in {recoil_action.name} for frames {first}-{last}")


def walking_hips_basis(armature, walk_action):
    armature.animation_data.action = walk_action
    bpy.context.scene.frame_set(middle_frame(walk_action))
    return armature.pose.bones[HIPS].matrix_basis.copy()


def put_spine_over_walking_hips(armature, walking_hips):
    hips = armature.pose.bones[HIPS]
    spine = armature.pose.bones[SPINE]
    spine_rotation = spine.matrix.to_quaternion()
    hips_location = hips.matrix_basis.to_translation()
    hips.matrix_basis = Matrix.Translation(hips_location) @ walking_hips.to_quaternion().to_matrix().to_4x4()
    bpy.context.view_layer.update()
    spine.matrix = Matrix.Translation(spine.matrix.to_translation()) @ spine_rotation.to_matrix().to_4x4()
    bpy.context.view_layer.update()


def shield_ahead_degrees(armature):
    spine = world_matrix(armature, SPINE).to_translation()
    hand = world_matrix(armature, HAND).to_translation()
    offset = Vector((hand.x - spine.x, hand.y - spine.y))
    return math.degrees(math.atan2(offset.x * MODEL_FORWARD.y - offset.y * MODEL_FORWARD.x, offset.dot(MODEL_FORWARD)))


def pose_frame(armature, frame):
    for pose_bone in armature.pose.bones:
        pose_bone.matrix_basis = Matrix()
    bpy.context.scene.frame_set(frame)


def shield_ahead_turn(armature, guard_action, walking_hips):
    armature.animation_data.action = guard_action
    pose_frame(armature, middle_frame(guard_action))
    put_spine_over_walking_hips(armature, walking_hips)
    return shield_ahead_degrees(armature)


def upper_body_over_walking_hips(armature, source_action, guard_action, walk_action, name):
    walking_hips = walking_hips_basis(armature, walk_action)
    turn = shield_ahead_turn(armature, guard_action, walking_hips)
    upper = source_action.copy()
    upper.name = name
    armature.animation_data.action = upper
    spine = armature.pose.bones[SPINE]
    first, last = (int(frame) for frame in upper.frame_range)
    for frame in range(first, last + 1):
        pose_frame(armature, frame)
        put_spine_over_walking_hips(armature, walking_hips)
        rotate_about(armature, SPINE, WORLD_UP, turn)
        key_bone(spine, frame)
    armature.animation_data.action = None
    print(f"UPPER BODY {name} over the walking hips, turned {turn:.1f} degrees to hold the shield ahead")
    return upper
