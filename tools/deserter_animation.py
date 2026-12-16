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
LEFT_HAND = "mixamorig:LeftHand"
HAND_BONES = [LEFT_HAND, "mixamorig:RightHand"]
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
GUARD_SHIELD_RAISE_DEGREES = 80.0
GUARD_SHIELD_WRIST_COUNTER = 1.0
GRIP_HOLD = 0.9
GRIP_TUG_METERS = 0.025
GRIP_SQUEEZE_METERS = 0.02
GRIP_TUG_HERTZ = 1.6
GRIP_PHASES = (0.0, 0.35)
GRIP_HOOK_DEGREES = 35.0
GRIP_CLENCH_DEGREES = 15.0
SHIELD_RAISE_WEIGHT = [(0.3, 0.0), (0.75, 1.0), (1.15, 1.0), (1.7, 0.0)]
HUNCH_DEGREES = [(0.0, 0.0), (0.33, 0.0), (0.8, -6.0), (CUT_SECONDS, 4.0), (1.15, 12.0), (2.0, 10.0), (CLIP_SECONDS, 0.0)]
BLOCK_IMPACT_FRAMES = 18
BLOCK_IMPACT_WEIGHT = [(0.0, 0.0), (0.10, 1.0), (0.24, 0.72), (0.60, 0.0)]
BLOCK_IMPACT_SPINE_LEAN = (
    ("mixamorig:Spine", 6.0),
    ("mixamorig:Spine1", 6.0),
    ("mixamorig:Spine2", 4.0),
    ("mixamorig:Neck", 6.0),
)
BLOCK_IMPACT_SPINE_TWIST = 10.0
BLOCK_IMPACT_SHIELD_BACK_DEGREES = 16.0
BLOCK_IMPACT_SHIELD_WRIST_COUNTER = 0.75
BLOCK_IMPACT_SWORD_BACK_DEGREES = 10.0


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


def move_from_the_guard_arms(armature, action, idle_action, release_frames=None, bones=ARM_BONES):
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    guard = {name: armature.pose.bones[name].matrix_basis.copy() for name in bones}
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    bpy.context.scene.frame_set(first)
    start = {name: armature.pose.bones[name].matrix_basis.inverted() for name in bones}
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
                for name in bones
            }
        )
    previous = {}
    for frame, pose in zip(range(first, last + 1), poses):
        for name in bones:
            bone = armature.pose.bones[name]
            bone.matrix_basis = pose[name]
            if bone.rotation_mode == "QUATERNION" and name in previous:
                bone.rotation_quaternion.make_compatible(previous[name])
            previous[name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"ARMS of {action.name} move from the guard arms for frames {first}-{last}")


def raise_the_shield(armature, action, degrees=GUARD_SHIELD_RAISE_DEGREES):
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    bones = (LEFT_ARM, LEFT_HAND)
    poses = []
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        axis = elevation_axis(armature, LEFT_ARM, LEFT_FOREARM)
        rotate_about(armature, LEFT_ARM, axis, degrees)
        rotate_about(armature, LEFT_HAND, axis, -GUARD_SHIELD_WRIST_COUNTER * degrees)
        poses.append({name: armature.pose.bones[name].matrix_basis.copy() for name in bones})
    previous = {}
    for frame, pose in zip(range(first, last + 1), poses):
        for name in bones:
            bone = armature.pose.bones[name]
            bone.matrix_basis = pose[name]
            if bone.rotation_mode == "QUATERNION" and name in previous:
                bone.rotation_quaternion.make_compatible(previous[name])
            previous[name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"SHIELD of {action.name} raised {degrees} degrees for frames {first}-{last}")


def build_block_impact(armature, block_action, name="block_impact"):
    base_frame = middle_frame(block_action)
    base_pose = pose_of(armature, block_action, base_frame)
    fps = bpy.context.scene.render.fps
    keys = []
    for frame in range(1, BLOCK_IMPACT_FRAMES + 1):
        for bone_name, matrix in base_pose.items():
            armature.pose.bones[bone_name].matrix_basis = matrix.copy()
        bpy.context.view_layer.update()
        seconds = (frame - 1) / max(fps, 1)
        weight = curve(BLOCK_IMPACT_WEIGHT, seconds)
        if weight > 0.0:
            for bone_name, degrees in BLOCK_IMPACT_SPINE_LEAN:
                rotate_about(armature, bone_name, WORLD_SIDE, -degrees * weight)
            rotate_about(armature, "mixamorig:Spine2", WORLD_UP, BLOCK_IMPACT_SPINE_TWIST * weight)
            rotate_about(armature, LEFT_ARM, WORLD_UP, BLOCK_IMPACT_SHIELD_BACK_DEGREES * weight)
            rotate_about(
                armature,
                LEFT_HAND,
                WORLD_UP,
                -BLOCK_IMPACT_SHIELD_BACK_DEGREES * BLOCK_IMPACT_SHIELD_WRIST_COUNTER * weight,
            )
            rotate_about(armature, RIGHT_ARM, WORLD_UP, -BLOCK_IMPACT_SWORD_BACK_DEGREES * weight)
        keys.append((frame, {bone.name: bone.matrix_basis.copy() for bone in armature.pose.bones}))
    print(f"BLOCK IMPACT {name} built for {BLOCK_IMPACT_FRAMES} frames")
    return build_pose_sequence(armature, name, keys)


def hang_arms(armature, action, rest_action, outward, elbow_bend_degrees, sway_degrees, sway_hertz):
    armature.animation_data.action = rest_action
    bpy.context.scene.frame_set(middle_frame(rest_action))
    rest = {name: armature.pose.bones[name].matrix_basis.copy() for name in ARM_BONES}
    armature.animation_data.action = action
    fps = bpy.context.scene.render.fps
    first, last = (int(frame) for frame in action.frame_range)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        for name in ARM_BONES:
            armature.pose.bones[name].matrix_basis = rest[name]
        bpy.context.view_layer.update()
        for side, sign, phase in (("Left", 1.0, 0.0), ("Right", -1.0, 0.5)):
            upper, lower, hand = (f"mixamorig:{side}{part}" for part in ("Arm", "ForeArm", "Hand"))
            shoulder = world_matrix(armature, upper).to_translation()
            elbow = world_matrix(armature, lower).to_translation()
            wrist = world_matrix(armature, hand).to_translation()
            sway = sway_degrees * math.sin(2.0 * math.pi * (sway_hertz * (frame - first) / fps + phase))
            upper_direction = Matrix.Rotation(math.radians(sway), 3, WORLD_SIDE) @ Vector((sign * outward, 0.0, -1.0)).normalized()
            point_bone_at(armature, upper, lower, shoulder + upper_direction * (elbow - shoulder).length)
            forearm_direction = Matrix.Rotation(math.radians(-elbow_bend_degrees), 3, WORLD_SIDE) @ upper_direction
            elbow = world_matrix(armature, lower).to_translation()
            point_bone_at(armature, lower, hand, elbow + forearm_direction * (wrist - elbow).length)
        for name in ARM_BONES:
            key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"ARMS HANG in {action.name} frames {first}-{last}")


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


def turn_held_item(armature, action, idle_action, hand_name, idle_direction, wanted):
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    idle_hand = world_matrix(armature, hand_name).to_3x3().normalized()
    item_local = max(
        (sign * axis for axis in (Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0)))
         for sign in (1.0, -1.0)),
        key=lambda axis: (idle_hand @ axis).dot(idle_direction),
    )
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        hand = world_matrix(armature, hand_name)
        item = (hand.to_3x3().normalized() @ item_local).normalized()
        turn = item.rotation_difference(wanted.normalized()).to_matrix().to_4x4()
        wrist = hand.to_translation()
        set_world_matrix(armature, hand_name, Matrix.Translation(wrist) @ turn @ Matrix.Translation(-wrist) @ hand)
        key_bone(armature.pose.bones[hand_name], frame)
    armature.animation_data.action = None
    print(f"{hand_name} item turned in {action.name} for frames {first}-{last}")


def let_the_sword_hang(armature, action, idle_action):
    turn_held_item(armature, action, idle_action, RIGHT_HAND, WORLD_UP, HANGING_BLADE)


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


def lean_back(armature, action, bone_degrees, weight_points):
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        weight = curve(weight_points, (frame - first) / max(last - first, 1))
        for name, degrees in bone_degrees:
            rotate_about(armature, name, WORLD_SIDE, -degrees * weight)
        for name, _ in bone_degrees:
            key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"LEAN BACK {action.name} frames {first}-{last}")


def point_bone_at(armature, name, child_name, goal):
    head = world_matrix(armature, name).to_translation()
    current = world_matrix(armature, child_name).to_translation() - head
    wanted = goal - head
    if current.length < 1e-6 or wanted.length < 1e-6:
        return
    rotate_about(armature, name, current.cross(wanted), math.degrees(current.angle(wanted)))


def reach_hand(armature, upper, lower, hand, goal):
    shoulder = world_matrix(armature, upper).to_translation()
    elbow = world_matrix(armature, lower).to_translation()
    wrist = world_matrix(armature, hand).to_translation()
    upper_length = (elbow - shoulder).length
    lower_length = (wrist - elbow).length
    toward = goal - shoulder
    distance = min(toward.length, (upper_length + lower_length) * 0.999)
    along = toward.normalized()
    bend = (elbow - shoulder) - along * (elbow - shoulder).dot(along)
    if bend.length < 1e-6:
        bend = WORLD_UP.cross(along)
    bend.normalize()
    cosine = (upper_length ** 2 + distance ** 2 - lower_length ** 2) / (2.0 * upper_length * distance)
    angle = math.acos(max(-1.0, min(1.0, cosine)))
    new_elbow = shoulder + (along * math.cos(angle) + bend * math.sin(angle)) * upper_length
    point_bone_at(armature, upper, lower, new_elbow)
    point_bone_at(armature, lower, hand, shoulder + along * distance)


def grip_pulse(seconds, phase):
    return 0.5 - 0.5 * math.cos(2.0 * math.pi * (GRIP_TUG_HERTZ * seconds + phase))


def hook_hand(armature, lower, hand, degrees):
    forearm = world_matrix(armature, hand).to_translation() - world_matrix(armature, lower).to_translation()
    fingers = world_matrix(armature, hand).to_3x3() @ Vector((0.0, 1.0, 0.0))
    wanted = Matrix.Rotation(math.radians(degrees), 3, WORLD_UP.cross(forearm)) @ forearm
    rotate_about(armature, hand, fingers.cross(wanted), math.degrees(fingers.angle(wanted)))


def hands_on(armature, action, hand_goals, weight_points, follow_points):
    armature.animation_data.action = action
    fps = bpy.context.scene.render.fps
    first, last = (int(frame) for frame in action.frame_range)
    chains = [(f"mixamorig:{side}Arm", f"mixamorig:{side}ForeArm", f"mixamorig:{side}Hand", goal, phase)
              for (side, goal), phase in zip(hand_goals, GRIP_PHASES)]
    for frame in range(first, last + 1):
        weight = curve(weight_points, frame)
        if weight <= 0.0:
            continue
        bpy.context.scene.frame_set(frame)
        follow = Vector((0.0, curve(follow_points, frame), 0.0))
        for upper, lower, hand, goal, phase in chains:
            pulse = grip_pulse(frame / fps, phase)
            tug = Vector((0.0, GRIP_TUG_METERS * pulse, -GRIP_SQUEEZE_METERS * pulse))
            wrist = world_matrix(armature, hand).to_translation()
            reach_hand(armature, upper, lower, hand, wrist.lerp(goal + follow + tug, weight * GRIP_HOLD))
            hook_hand(armature, lower, hand, weight * (GRIP_HOOK_DEGREES + GRIP_CLENCH_DEGREES * pulse))
        for upper, lower, hand, _, _ in chains:
            for name in (upper, lower, hand):
                key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"HANDS ON {action.name} frames {first}-{last}")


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


def lowest_point(meshes):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    lowest = math.inf
    for obj in meshes:
        evaluated = obj.evaluated_get(depsgraph)
        mesh = evaluated.to_mesh()
        for vertex in mesh.vertices:
            lowest = min(lowest, (evaluated.matrix_world @ vertex.co).z)
        evaluated.to_mesh_clear()
    return lowest


def smoothed_cover(values, radius):
    frames = sorted(values)
    covered = {
        frame: max(values[other] for other in frames if abs(other - frame) <= radius)
        for frame in frames
    }
    return {
        frame: max(
            values[frame],
            sum(covered[other] for other in frames if abs(other - frame) <= radius)
            / sum(1 for other in frames if abs(other - frame) <= radius),
        )
        for frame in frames
    }


def nod_needed(armature, head, rigid_meshes, clearance, max_degrees, step_degrees):
    axis = world_matrix(armature, head).to_3x3().col[0]
    original = armature.pose.bones[head].matrix.copy()
    best = 0.0
    if lowest_point(rigid_meshes) >= clearance:
        return best
    degrees = step_degrees
    while degrees <= max_degrees:
        for sign in (1.0, -1.0):
            rotate_about(armature, head, axis, sign * degrees)
            clear = lowest_point(rigid_meshes) >= clearance
            armature.pose.bones[head].matrix = original
            bpy.context.view_layer.update()
            if clear:
                return sign * degrees
        degrees += step_degrees
    return max_degrees


def rest_on_the_ground(armature, action, body_meshes, rigid_meshes, head,
                       clearance=0.005, smoothing_frames=4, max_nod_degrees=30.0, nod_step_degrees=1.0):
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    needed = {}
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        needed[frame] = max(0.0, clearance - lowest_point(body_meshes))
    lifts = smoothed_cover(needed, smoothing_frames)
    nods = {}
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        hips = world_matrix(armature, HIPS)
        set_world_matrix(armature, HIPS, Matrix.Translation(Vector((0.0, 0.0, lifts[frame]))) @ hips)
        key_bone(armature.pose.bones[HIPS], frame)
        nods[frame] = nod_needed(armature, head, rigid_meshes, clearance, max_nod_degrees, nod_step_degrees)
    signs = [math.copysign(1.0, nod) for nod in nods.values() if nod]
    direction = 1.0 if sum(signs) >= 0 else -1.0
    turns = smoothed_cover({frame: abs(nod) for frame, nod in nods.items()}, smoothing_frames)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        axis = world_matrix(armature, head).to_3x3().col[0]
        rotate_about(armature, head, axis, direction * turns[frame])
        key_bone(armature.pose.bones[head], frame)
    armature.animation_data.action = None
    print(f"GROUND {action.name}: hips lifted up to {max(lifts.values()):.3f} m, "
          f"head nodded up to {max(turns.values()):.0f} degrees")


def item_turn_needed(armature, hand, item, clearance, max_degrees, step_degrees):
    if lowest_point([item]) >= clearance:
        return 0.0
    original = armature.pose.bones[hand].matrix.copy()
    degrees = step_degrees
    while degrees <= max_degrees:
        lift_held_tip(armature, hand, item, degrees)
        clear = lowest_point([item]) >= clearance
        armature.pose.bones[hand].matrix = original
        bpy.context.view_layer.update()
        if clear:
            return degrees
        degrees += step_degrees
    return max_degrees


def lift_held_tip(armature, hand, item, degrees):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    evaluated = item.evaluated_get(depsgraph)
    wrist = world_matrix(armature, hand).to_translation()
    tip = min((evaluated.matrix_world @ vertex.co for vertex in item.data.vertices), key=lambda point: point.z)
    blade = tip - wrist
    axis = blade.cross(WORLD_UP)
    if axis.length < 1e-6:
        axis = WORLD_SIDE.copy()
    rotate_about(armature, hand, axis, degrees)


def keep_held_item_off_the_ground(armature, action, item, hand, clearance=0.0,
                                  smoothing_frames=4, max_degrees=120.0, step_degrees=2.0):
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    needed = {}
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        needed[frame] = item_turn_needed(armature, hand, item, clearance, max_degrees, step_degrees)
    turns = smoothed_cover(needed, smoothing_frames)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        lift_held_tip(armature, hand, item, turns[frame])
        key_bone(armature.pose.bones[hand], frame)
    armature.animation_data.action = None
    print(f"HELD {item.name} kept off the ground in {action.name}: wrist turned up to {max(turns.values()):.0f} degrees")
