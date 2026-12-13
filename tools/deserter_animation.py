import math
import random

import bpy
from mathutils import Matrix, Vector

ARM_BONES = [
    f"mixamorig:{side}{part}"
    for side in ("Left", "Right")
    for part in ("Shoulder", "Arm", "ForeArm", "Hand")
]
SHOULDER_BONES = ["mixamorig:LeftShoulder", "mixamorig:RightShoulder"]
SPINE_BONES = ["mixamorig:Spine", "mixamorig:Spine1", "mixamorig:Spine2"]
HIPS = "mixamorig:Hips"
HEAD_BONES = ["mixamorig:Neck", "mixamorig:Head"]
LIMBS = {
    "right_hand": ("mixamorig:RightForeArm", "mixamorig:RightHand", Vector((-0.5, 0.4, -0.4))),
    "left_hand": ("mixamorig:LeftForeArm", "mixamorig:LeftHand", Vector((0.5, 0.4, -0.4))),
    "right_foot": ("mixamorig:RightLeg", "mixamorig:RightFoot", Vector((0.0, -0.6, 0.0))),
    "left_foot": ("mixamorig:LeftLeg", "mixamorig:LeftFoot", Vector((0.0, -0.6, 0.0))),
}
AUTHORED_FPS = 24.0
TIRED_ATTACK_FRAMES = 56
TREMBLE_FRAMES = (15, 22)
TREMBLE_SIZE = 0.012

TIRED_ATTACK_KEYS = [
    {"frame": 0, "hips": (0.0, 0.0, 0.0), "hips_pitch": 0, "spine": 0, "head": 0,
     "right": None, "blade": 0, "left": (0.0, 0.0, 0.0), "shield": 0, "step": (0.0, 0.0)},
    {"frame": 6, "hips": (0.0, 0.0, -0.04), "hips_pitch": 2, "spine": 4, "head": 5,
     "right": "drop", "blade": 10, "left": (0.0, -0.02, 0.05), "shield": 5, "step": (0.0, 0.0)},
    {"frame": 14, "hips": (0.0, 0.02, -0.02), "hips_pitch": -4, "spine": -5, "head": -6,
     "right": (-0.3, -0.02, 1.45), "blade": -70, "left": (0.02, -0.08, 0.12), "shield": 10,
     "step": (0.0, 0.0)},
    {"frame": 20, "hips": (0.0, 0.04, -0.03), "hips_pitch": -5, "spine": -8, "head": -10,
     "right": (-0.22, 0.1, 1.68), "blade": -115, "left": (0.03, -0.1, 0.15), "shield": 12,
     "step": (0.0, 0.0)},
    {"frame": 21, "hips": (0.0, -0.08, -0.06), "hips_pitch": 2, "spine": 0, "head": -2,
     "right": (-0.2, -0.25, 1.55), "blade": -95, "left": (0.05, -0.12, 0.12), "shield": 10,
     "step": (-0.18, 0.09)},
    {"frame": 24, "hips": (0.0, -0.22, -0.12), "hips_pitch": 10, "spine": 10, "head": 8,
     "right": (-0.12, -0.7, 0.9), "blade": 95, "left": (0.08, -0.1, 0.05), "shield": 0,
     "step": (-0.35, 0.0)},
    {"frame": 28, "hips": (0.0, -0.26, -0.18), "hips_pitch": 14, "spine": 14, "head": 10,
     "right": (-0.1, -0.72, 0.5), "blade": 120, "left": (0.08, -0.05, 0.0), "shield": -5,
     "step": (-0.35, 0.0)},
    {"frame": 34, "hips": (0.0, -0.25, -0.2), "hips_pitch": 15, "spine": 17, "head": 12,
     "right": (-0.1, -0.7, 0.52), "blade": 118, "left": (0.06, -0.03, -0.03), "shield": -5,
     "step": (-0.35, 0.0)},
    {"frame": 40, "hips": (0.0, -0.24, -0.17), "hips_pitch": 13, "spine": 12, "head": 9,
     "right": (-0.11, -0.68, 0.56), "blade": 115, "left": (0.05, -0.02, -0.03), "shield": -4,
     "step": (-0.35, 0.0)},
    {"frame": 46, "hips": (0.0, -0.2, -0.17), "hips_pitch": 14, "spine": 16, "head": 12,
     "right": (-0.14, -0.6, 0.6), "blade": 105, "left": (0.04, 0.0, -0.04), "shield": -3,
     "step": (-0.35, 0.0)},
    {"frame": 50, "hips": (0.0, -0.1, -0.1), "hips_pitch": 8, "spine": 8, "head": 6,
     "right": (-0.3, -0.42, 0.75), "blade": 60, "left": (0.02, 0.0, -0.02), "shield": -2,
     "step": (-0.18, 0.08)},
    {"frame": 56, "hips": (0.0, 0.0, 0.0), "hips_pitch": 0, "spine": 0, "head": 0,
     "right": None, "blade": 0, "left": (0.0, 0.0, 0.0), "shield": 0, "step": (0.0, 0.0)},
]
STRIKE_FRAME = 24
ARM_REACH = 0.97
REACH_KEYS = {14: -70.0, 20: -100.0, 21: -95.0, 24: 20.0, 28: 45.0, 34: 44.0, 40: 42.0, 46: 38.0}
CHEST = "mixamorig:Spine2"
ARM_LIMBS = ("right_hand", "left_hand")


def key_bone(pose_bone, frame):
    pose_bone.keyframe_insert("location", frame=frame)
    if pose_bone.rotation_mode == "QUATERNION":
        pose_bone.keyframe_insert("rotation_quaternion", frame=frame)
    else:
        pose_bone.keyframe_insert("rotation_euler", frame=frame)


def sample_bases(armature, action, frame, bone_names):
    armature.animation_data.action = action
    bpy.context.scene.frame_set(int(frame))
    bases = {name: armature.pose.bones[name].matrix_basis.copy() for name in bone_names}
    armature.animation_data.action = None
    return bases


def middle_frame(action):
    first, last = action.frame_range
    return int(first + (last - first) * 0.5)


def guard_arms_while_walking(armature, walk_action, idle_action):
    guard = sample_bases(armature, idle_action, middle_frame(idle_action), ARM_BONES)
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    idle_shoulders = {
        name: world_matrix(armature, name).to_3x3().to_4x4() for name in SHOULDER_BONES
    }
    armature.animation_data.action = walk_action
    first, last = (int(frame) for frame in walk_action.frame_range)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        for name in ARM_BONES:
            armature.pose.bones[name].matrix_basis = guard[name]
        bpy.context.view_layer.update()
        for name in SHOULDER_BONES:
            joint = world_matrix(armature, name).to_translation()
            set_world_matrix(armature, name, Matrix.Translation(joint) @ idle_shoulders[name])
        for name in ARM_BONES:
            key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"WALK arms held in the idle guard for frames {first}-{last}")

def eased(start, end, t, strike):
    shaped = t ** 1.3 if strike else t * t * (3.0 - 2.0 * t)
    return start + (end - start) * shaped


def blend_value(a, b, t, strike):
    if isinstance(a, tuple):
        return tuple(eased(x, y, t, strike) for x, y in zip(a, b))
    return eased(a, b, t, strike)


def scene_frames():
    scene = bpy.context.scene
    return scene.render.fps / scene.render.fps_base / AUTHORED_FPS


def pose_at(frame, resolved):
    for before, after in zip(resolved, resolved[1:]):
        if before["frame"] <= frame <= after["frame"]:
            span = after["frame"] - before["frame"]
            t = (frame - before["frame"]) / span
            strike = after["strike"]
            pose = {
                key: blend_value(before[key], after[key], t, strike)
                for key in before
                if key not in ("frame", "strike", "reach")
            }
            pose["reach"] = (before["reach"], after["reach"], eased(0.0, 1.0, t, strike))
            return pose
    last = {
        key: value
        for key, value in resolved[-1].items()
        if key not in ("frame", "strike", "reach")
    }
    last["reach"] = (resolved[-1]["reach"], resolved[-1]["reach"], 0.0)
    return last


def world_matrix(armature, name):
    return armature.matrix_world @ armature.pose.bones[name].matrix


def set_world_matrix(armature, name, matrix):
    armature.pose.bones[name].matrix = armature.matrix_world.inverted() @ matrix
    bpy.context.view_layer.update()


def pitched(matrix, pivot, degrees):
    rotation = Matrix.Rotation(math.radians(degrees), 4, "X")
    return Matrix.Translation(pivot) @ rotation @ Matrix.Translation(-pivot) @ matrix


def new_empty(name):
    empty = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(empty)
    empty.rotation_mode = "QUATERNION"
    return empty


def elbow_error(armature, constraint, limb_bone, expected):
    bpy.context.view_layer.update()
    return (world_matrix(armature, limb_bone).to_translation() - expected).length


def add_limb_rig(armature, guard):
    rig = {}
    for limb, (upper_name, end_name, pole_offset) in LIMBS.items():
        limb_bone = armature.pose.bones[upper_name]
        end_bone = armature.pose.bones[end_name]
        joint = world_matrix(armature, upper_name).to_translation()
        end = world_matrix(armature, end_name)
        target = new_empty(f"{limb}_target")
        target.matrix_world = end
        pole = new_empty(f"{limb}_pole")
        pole.location = joint + pole_offset
        ik = limb_bone.constraints.new("IK")
        ik.target = target
        ik.pole_target = pole
        ik.chain_count = 2
        best = min(
            (-180.0, -90.0, 0.0, 90.0),
            key=lambda angle: set_pole_angle(ik, angle)
            or elbow_error(armature, ik, upper_name, joint),
        )
        set_pole_angle(ik, best)
        turn = end_bone.constraints.new("COPY_ROTATION")
        turn.target = target
        rig[limb] = {"target": target, "pole": pole, "rest": end.copy(), "pole_rest": pole.location.copy(), "constraints": [
            (limb_bone, ik),
            (end_bone, turn),
        ]}
        print(f"RIG {limb} pole_angle={best}")
    return rig


def set_pole_angle(constraint, degrees):
    constraint.pole_angle = math.radians(degrees)


def build_tired_attack(armature, idle_action):
    names = [bone.name for bone in armature.pose.bones]
    guard = sample_bases(armature, idle_action, middle_frame(idle_action), names)
    for name in names:
        armature.pose.bones[name].matrix_basis = guard[name]
    bpy.context.view_layer.update()
    rest = {name: world_matrix(armature, name) for name in names}
    drop = rest["mixamorig:RightHand"].to_translation() + Vector((0.0, 0.0, -0.08))
    resolved = [
        {**key, "right": tuple(drop) if key["right"] == "drop" else key["right"]}
        for key in TIRED_ATTACK_KEYS
    ]
    rest_right = tuple(rest["mixamorig:RightHand"].to_translation())
    resolved = [
        {**key, "right": rest_right if key["right"] is None else key["right"]}
        for key in resolved
    ]
    scale = scene_frames()
    resolved = [
        {
            **key,
            "frame": round(key["frame"] * scale),
            "strike": key["frame"] == STRIKE_FRAME,
            "reach": REACH_KEYS.get(key["frame"]),
        }
        for key in resolved
    ]
    last_frame = resolved[-1]["frame"]
    tremble = range(round(TREMBLE_FRAMES[0] * scale), round(TREMBLE_FRAMES[1] * scale))
    arm_length = sum(
        armature.pose.bones[name].length * armature.matrix_world.to_scale().x
        for name in ("mixamorig:RightArm", "mixamorig:RightForeArm")
    )
    rig = add_limb_rig(armature, guard)
    random.seed(7)
    source = bpy.data.actions.new("tired_attack_source")
    armature.animation_data.action = source
    for frame in range(last_frame + 1):
        pose = pose_at(frame, resolved)
        for name in names:
            armature.pose.bones[name].matrix_basis = guard[name]
        bpy.context.view_layer.update()
        hips = world_matrix(armature, HIPS)
        hips = Matrix.Translation(Vector(pose["hips"])) @ pitched(
            hips, hips.to_translation(), pose["hips_pitch"]
        )
        set_world_matrix(armature, HIPS, hips)
        for name, degrees in [(bone, pose["spine"]) for bone in SPINE_BONES] + [
            (bone, pose["head"] * 0.5) for bone in HEAD_BONES
        ]:
            current = world_matrix(armature, name)
            set_world_matrix(armature, name, pitched(current, current.to_translation(), degrees))
        for name in [HIPS, *SPINE_BONES, *HEAD_BONES]:
            key_bone(armature.pose.bones[name], frame)
        chest_motion = world_matrix(armature, CHEST) @ rest[CHEST].inverted()
        for limb in ARM_LIMBS:
            pole = rig[limb]["pole"]
            pole.location = chest_motion @ rig[limb]["pole_rest"]
            pole.keyframe_insert("location", frame=frame)
        right = reached_hand(armature, Vector(pose["right"]), pose["reach"], arm_length)
        if frame in tremble:
            right += Vector([random.uniform(-TREMBLE_SIZE, TREMBLE_SIZE) for _ in range(3)])
        place_target(rig["right_hand"], right, pose["blade"], frame)
        left = chest_motion @ rig["left_hand"]["rest"].to_translation() + Vector(pose["left"])
        place_target(rig["left_hand"], left, pose["shield"], frame)
        step_forward, step_lift = pose["step"]
        place_target(rig["right_foot"], rig["right_foot"]["rest"].to_translation(), 0.0, frame)
        left_foot = rig["left_foot"]["rest"].to_translation() + Vector((0.0, step_forward, step_lift))
        place_target(rig["left_foot"], left_foot, 0.0, frame)
    baked = bake(armature, last_frame)
    for limb in rig.values():
        for bone, constraint in limb["constraints"]:
            if constraint.name in bone.constraints:
                bone.constraints.remove(constraint)
        bpy.data.objects.remove(limb["target"], do_unlink=True)
        bpy.data.objects.remove(limb["pole"], do_unlink=True)
    bpy.data.actions.remove(source)
    armature.animation_data.action = None
    print(f"TIRED ATTACK frames=0-{last_frame} strike={round(STRIKE_FRAME * scale)}")
    return baked


def reach_point(armature, down_degrees, arm_length):
    shoulder = world_matrix(armature, "mixamorig:RightArm").to_translation()
    angle = math.radians(down_degrees)
    direction = Vector((0.15, -math.cos(angle), -math.sin(angle))).normalized()
    return shoulder + direction * arm_length * ARM_REACH


def reached_hand(armature, planned, reach, arm_length):
    start, end, t = reach
    if start is None and end is None:
        return planned
    if start is not None and end is not None:
        return reach_point(armature, start + (end - start) * t, arm_length)
    start_point = planned if start is None else reach_point(armature, start, arm_length)
    end_point = planned if end is None else reach_point(armature, end, arm_length)
    return start_point.lerp(end_point, t)


def place_target(limb, location, pitch_degrees, frame):
    rest = limb["rest"]
    rotation = Matrix.Rotation(math.radians(pitch_degrees), 4, "X") @ rest.to_3x3().to_4x4()
    limb["target"].matrix_world = Matrix.Translation(location) @ rotation
    limb["target"].keyframe_insert("location", frame=frame)
    limb["target"].keyframe_insert("rotation_quaternion", frame=frame)


def bake(armature, last_frame):
    bpy.context.view_layer.objects.active = armature
    armature.select_set(True)
    bpy.ops.object.mode_set(mode="POSE")
    bpy.ops.nla.bake(
        frame_start=0,
        frame_end=last_frame,
        only_selected=False,
        visual_keying=True,
        clear_constraints=False,
        use_current_action=False,
        bake_types={"POSE"},
    )
    bpy.ops.object.mode_set(mode="OBJECT")
    return armature.animation_data.action
