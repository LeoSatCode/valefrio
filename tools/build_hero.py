import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure_arm_spread import check_arm_spread
from shield_recoil import steady_shield_arm, upper_body_over_walking_hips
from deserter_animation import (
    ARM_BONES,
    WORLD_SIDE,
    build_pose_sequence,
    cut_action,
    hang_arms,
    keep_held_item_off_the_ground,
    keep_hips_in_place,
    key_bone,
    lean_back,
    let_the_sword_hang,
    middle_frame,
    move_from_the_guard_arms,
    point_bone_at,
    pose_of,
    set_world_matrix,
    smoothstep,
    turn_held_item,
    world_matrix,
)
from hero_heavy_attacks import THRUST_LUNGE_FRAMES, adapt_mixamo_slash, cut_and_return, hips_travel
from held_weapons import SHIELD_MATERIAL, SWORD_MATERIAL, append_weapons, attach_shield, attach_sword as attach_short_sword

ASSETS = Path("assets")
ANIMATIONS = ASSETS / "characters/animations"
BODY = ASSETS / "characters/Character_Base.fbx"
ARMOR = sorted((ASSETS / "equippments/StarterArmor").glob("*.fbx"))
SWORD = ASSETS / "weapons/GreatSword.fbx"
SWORD_AND_SHIELD_ANIMATIONS = ANIMATIONS / "sword_and_shield"

BASE_CLIP = "idle"
CLIPS = [
    ("idle", "Great Sword Idle.fbx"),
    ("walk", "Great Sword Walk.fbx"),
    ("run", "Great Sword Run.fbx"),
    ("attack", "Great Sword Slash.fbx"),
    ("unarmed_idle", "Unarmed Idle.fbx"),
    ("unarmed_walk", "Unarmed Walk Forward.fbx"),
    ("unarmed_run", "Unarmed Run Forward.fbx"),
    ("unarmed_walk_back", "Unarmed Walk Back.fbx"),
    ("unarmed_strafe_left", "Unarmed Strafe Left.fbx"),
    ("unarmed_strafe_right", "Unarmed Strafe Right.fbx"),
    ("sit_idle", "Sitting Idle.fbx"),
    ("sit_down", "Stand To Sit.fbx"),
    ("stand_up", "Sit To Stand.fbx"),
]
SWORD_AND_SHIELD_CLIPS = [
    ("sword_idle", "idle.fbx"),
    ("sword_walk", "walk.fbx"),
    ("sword_walk_back", "walk_back.fbx"),
    ("sword_strafe_left", "strafe_left.fbx"),
    ("sword_strafe_right", "strafe_right.fbx"),
    ("sword_run", "run.fbx"),
    ("sword_attack", "slash.fbx"),
    ("sword_block", "block.fbx"),
    ("sword_block_impact", "block_impact.fbx"),
    ("sword_hit", "hit.fbx"),
    ("sword_death", "death.fbx"),
]
SWORD_AND_SHIELD_BASE_CLIP = "sword_idle"
THRUST_SOURCE = "thrust_slash.fbx"
GREAT_SWORD_HEAVY_SOURCE = "Great Sword Heavy Slash.fbx"
GREAT_SWORD_VARIANTS = {"grabbed": "great_sword_grabbed", "shove": "great_sword_shove"}
GRABBED_SOURCE = "Being Strangled.fbx"
GRABBED_FRAMES = (218, 266)
GRABBED_ARMS_HANG = (0.25, 20.0, 6.0, 1.3)
HERO_FORWARD = Vector((0.0, -1.0, 0.0))
GRABBED_SHIELD_FACING = Vector((0.85, -0.5, 0.0))
GRABBED_LEAN_DEGREES = (("mixamorig:Spine", 7.0), ("mixamorig:Spine1", 5.0), ("mixamorig:Spine2", 3.0))
GRABBED_LEAN_WEIGHT = [(0.0, 0.0), (0.12, 1.2), (0.3, 1.0), (1.0, 1.0)]
SHOVE_POSE_SOURCE = "Pushing With Both Hands.fbx"
SHOVE_THRUST_FRAME = 6
SHOVE_HOLD_FRAME = 11
SHOVE_GUARD_FRAME = 26
SWORD_AND_SHIELD_PREVIEWS = ("grabbed", "shove")
UNARMED_PREVIEWS = ("sit_idle", "sit_down", "stand_up")
SEATED_ARM_OUTWARD = 0.28
SEATED_ARM_FORWARD = 0.22
SEATED_HAND_ABOVE_KNEE = 0.16
SEATED_HAND_BACK_FROM_KNEE = 0.15
STANDING_ARM_OUTWARD = 0.26
STANDING_ELBOW_BEND_DEGREES = 15.0
HERO_MODEL_SCALE = 0.46
HERO_SWORD_GRIP_ALONG = 0.7
HIPS = "mixamorig:Hips"
SPINE = "mixamorig:Spine"
DIRECTIONAL_WALKS = {
    "unarmed_walk": ("unarmed_walk_back", "unarmed_strafe_left", "unarmed_strafe_right"),
    "sword_walk": ("sword_walk_back", "sword_strafe_left", "sword_strafe_right"),
}
PREVIEW_FRACTIONS = {
    "heavy_attack": (0.0, 0.25, 0.38, 0.48, 0.56, 0.65, 0.8, 1.0),
    "sword_heavy_attack": (0.0, 0.12, 0.24, 0.32, 0.4, 0.47, 0.56, 0.7, 0.85, 1.0),
    "sword_attack": (0.0, 0.25, 0.42, 0.55, 0.75),
    "sword_block_impact": (0.0, 0.2, 0.35, 0.5, 0.75, 1.0),
    "grabbed": (0.0, 0.15, 0.4, 0.7, 1.0),
    "shove": (0.0, 0.2, 0.35, 0.6, 1.0),
    "sword_hit": (0.0, 0.2, 0.35, 0.5, 0.75, 1.0),
    "sword_death": (0.0, 0.2, 0.4, 0.6, 0.8, 1.0),
    "sit_down": (0.0, 0.35, 0.7, 1.0),
    "stand_up": (0.0, 0.3, 0.65, 1.0),
}

SWORD_GRIP_Z = 2.55
RIGHT_HAND = "mixamorig:RightHand"
LEFT_HAND = "mixamorig:LeftHand"
PALM_TOWARD_FINGERS = 0.6


def import_fbx(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(path), ignore_leaf_bones=True)
    return [obj for obj in bpy.data.objects if obj not in before]


def find_armature(objects):
    return next(obj for obj in objects if obj.type == "ARMATURE")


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


def inherit_neighbor_weights(obj):
    mesh = obj.data
    neighbors = {vertex.index: set() for vertex in mesh.vertices}
    for edge in mesh.edges:
        first, second = edge.vertices
        neighbors[first].add(second)
        neighbors[second].add(first)
    weighted = {v.index for v in mesh.vertices if any(g.weight > 0 for g in v.groups)}
    pending = [index for index in neighbors if index not in weighted]
    while pending:
        progressed = []
        for index in pending:
            donors = [n for n in neighbors[index] if n in weighted]
            if not donors:
                continue
            totals = {}
            for donor in donors:
                for group in mesh.vertices[donor].groups:
                    totals[group.group] = totals.get(group.group, 0.0) + group.weight / len(donors)
            for group_index, weight in totals.items():
                obj.vertex_groups[group_index].add([index], weight, "REPLACE")
            progressed.append(index)
        if not progressed:
            break
        weighted.update(progressed)
        pending = [index for index in pending if index not in weighted]
        print(f"WEIGHTS {obj.name} inherited={sorted(progressed)}")
    if pending:
        print(f"WEIGHTS {obj.name} still_unweighted={sorted(pending)}")


def rig_offset(armature, other):
    worst = 0.0
    for bone in other.data.bones:
        reference = armature.data.bones.get(bone.name)
        if reference is None:
            print(f"RIG missing_bone={bone.name}")
            return float("inf")
        worst = max(worst, (reference.matrix_local.translation - bone.matrix_local.translation).length)
    return worst


def add_skin(armature, fbx_path):
    imported = import_fbx(fbx_path)
    source = find_armature(imported)
    print(f"RIG {fbx_path.name} max_offset={rig_offset(armature, source):.5f}")
    for obj in imported:
        if obj.type != "MESH":
            continue
        world = obj.matrix_world.copy()
        obj.parent = armature
        obj.matrix_world = world
        for modifier in obj.modifiers:
            if modifier.type == "ARMATURE":
                modifier.object = armature
        inherit_neighbor_weights(obj)
        flat_shade(obj)
        matte(obj)
        print(f"SKIN {fbx_path.stem} mesh={obj.name} vertices={len(obj.data.vertices)}")
    bpy.data.objects.remove(source, do_unlink=True)


def palm(armature, hand_name):
    hand = armature.pose.bones[hand_name]
    wrist = armature.matrix_world @ hand.head
    knuckles = armature.matrix_world @ hand.tail
    return wrist.lerp(knuckles, PALM_TOWARD_FINGERS)


def attach_sword(armature):
    imported = import_fbx(SWORD)
    sword = next(obj for obj in imported if obj.type == "MESH")
    for obj in imported:
        if obj is not sword:
            bpy.data.objects.remove(obj, do_unlink=True)
    bpy.context.view_layer.objects.active = sword
    sword.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    flat_shade(sword)
    matte(sword)

    bpy.context.view_layer.update()
    right = palm(armature, RIGHT_HAND)
    left = palm(armature, LEFT_HAND)
    blade = (right - left).normalized()
    hand_matrix = armature.matrix_world @ armature.pose.bones[RIGHT_HAND].matrix
    across = hand_matrix.to_3x3() @ Vector((1.0, 0.0, 0.0))
    across = (across - blade * across.dot(blade)).normalized()
    pommel = -blade
    third = pommel.cross(across).normalized()
    rotation = Matrix((across, third, pommel)).transposed().to_4x4()
    grip_center = (right + left) * 0.5
    target = Matrix.Translation(grip_center) @ rotation @ Matrix.Translation((0.0, 0.0, -SWORD_GRIP_Z))

    sword.parent = armature
    sword.parent_type = "BONE"
    sword.parent_bone = RIGHT_HAND
    bpy.context.view_layer.update()
    sword.matrix_world = target
    sword.name = "GreatSword"
    print(f"SWORD grip={tuple(round(c, 3) for c in grip_center)} blade={tuple(round(c, 3) for c in blade)}")


def push_clip(armature, clip_name, action):
    action.name = clip_name
    action.use_fake_user = True
    first, last = (int(frame) for frame in action.frame_range)
    track = armature.animation_data.nla_tracks.new()
    track.name = clip_name
    strip = track.strips.new(clip_name, first, action)
    strip.action_frame_start = first
    strip.action_frame_end = last
    track.mute = True
    print(f"CLIP {clip_name} frames={first}-{last}")


def action_fcurves(action):
    return [
        fcurve
        for layer in action.layers
        for strip in layer.strips
        for channelbag in strip.channelbags
        for fcurve in channelbag.fcurves
    ]


def scale_hips_travel(action, factor):
    for fcurve in action_fcurves(action):
        if HIPS in fcurve.data_path and fcurve.data_path.endswith("location"):
            for point in fcurve.keyframe_points:
                point.co.y *= factor
                point.handle_left.y *= factor
                point.handle_right.y *= factor


def upper_body_bones(armature):
    def above_the_hips(bone):
        while bone is not None:
            if bone.name == SPINE:
                return True
            bone = bone.parent
        return False

    return [bone for bone in armature.pose.bones if above_the_hips(bone)]


def with_upper_body_of(armature, legs_action, upper_action):
    upper_bones = upper_body_bones(armature)
    legs_first, legs_last = legs_action.frame_range
    upper_first, upper_last = upper_action.frame_range
    scene = bpy.context.scene
    for frame in range(int(legs_first), int(legs_last) + 1):
        phase = (frame - legs_first) / max(legs_last - legs_first, 1.0)
        upper_frame = upper_first + phase * (upper_last - upper_first)
        armature.animation_data.action = upper_action
        scene.frame_set(int(upper_frame), subframe=upper_frame - int(upper_frame))
        pose = {bone.name: bone.matrix_basis.copy() for bone in upper_bones}
        spine_rotation = armature.pose.bones[SPINE].matrix.to_quaternion()
        armature.animation_data.action = legs_action
        scene.frame_set(frame)
        spine = armature.pose.bones[SPINE]
        location, _, scale = spine.matrix.decompose()
        spine.matrix = Matrix.LocRotScale(location, spine_rotation, scale)
        bpy.context.view_layer.update()
        key_bone(spine, frame)
        for bone in upper_bones:
            if bone.name != SPINE:
                bone.matrix_basis = pose[bone.name]
                key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"LEGS {legs_action.name} under the upper body of {upper_action.name}")


def load_clip_action(armature, path):
    imported = import_fbx(path)
    source = find_armature(imported)
    action = source.animation_data.action
    hips_ratio = armature.data.bones[HIPS].head_local.length / source.data.bones[HIPS].head_local.length
    if abs(hips_ratio - 1.0) > 0.01:
        scale_hips_travel(action, hips_ratio)
    for obj in imported:
        bpy.data.objects.remove(obj, do_unlink=True)
    return action


def show_held_weapons(sword_and_shield, unarmed=False):
    for name, visible in (
        ("GreatSword", not unarmed and not sword_and_shield),
        ("ShortSword", not unarmed and sword_and_shield),
        ("BrokenShield", not unarmed and sword_and_shield),
    ):
        bpy.data.objects[name].hide_render = not visible


def pose_seated_arms(armature, seated_weight):
    for side, sign in (("Left", 1.0), ("Right", -1.0)):
        upper, lower, hand = (f"mixamorig:{side}{part}" for part in ("Arm", "ForeArm", "Hand"))
        knee = world_matrix(armature, f"mixamorig:{side}Leg").to_translation()
        hip = world_matrix(armature, f"mixamorig:{side}UpLeg").to_translation()
        shoulder = world_matrix(armature, upper).to_translation()
        elbow = world_matrix(armature, lower).to_translation()
        wrist = world_matrix(armature, hand).to_translation()
        upper_len = (elbow - shoulder).length
        lower_len = (wrist - elbow).length
        outward = STANDING_ARM_OUTWARD + (SEATED_ARM_OUTWARD - STANDING_ARM_OUTWARD) * seated_weight
        forward = SEATED_ARM_FORWARD * seated_weight
        upper_direction = Vector((sign * outward, -forward, -1.0)).normalized()
        point_bone_at(armature, upper, lower, shoulder + upper_direction * upper_len)
        elbow = world_matrix(armature, lower).to_translation()
        standing_forearm = (
            Matrix.Rotation(math.radians(-STANDING_ELBOW_BEND_DEGREES), 3, WORLD_SIDE)
            @ upper_direction
        )
        standing_target = elbow + standing_forearm * lower_len
        seated_target = knee.lerp(hip, SEATED_HAND_BACK_FROM_KNEE) + Vector(
            (0.0, 0.0, SEATED_HAND_ABOVE_KNEE)
        )
        point_bone_at(armature, lower, hand, standing_target.lerp(seated_target, seated_weight))


def rest_seated_arms(armature, action, rest_action):
    armature.animation_data.action = rest_action
    bpy.context.scene.frame_set(middle_frame(rest_action))
    rest = {name: armature.pose.bones[name].matrix_basis.copy() for name in ARM_BONES}
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        for name in ARM_BONES:
            armature.pose.bones[name].matrix_basis = rest[name]
        bpy.context.view_layer.update()
        pose_seated_arms(armature, 1.0)
        for name in ARM_BONES:
            key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"SEATED ARMS in {action.name} frames {first}-{last}")


def shift_hips_xy(armature, action, anchor_frame, target_xy):
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    bpy.context.scene.frame_set(anchor_frame)
    anchor = world_matrix(armature, HIPS).to_translation()
    shift = Vector((target_xy[0] - anchor.x, target_xy[1] - anchor.y, 0.0))
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        hips = world_matrix(armature, HIPS)
        set_world_matrix(armature, HIPS, Matrix.Translation(shift) @ hips)
        key_bone(armature.pose.bones[HIPS], frame)
    bpy.context.scene.frame_set(first)
    start_pos = world_matrix(armature, HIPS).to_translation()
    bpy.context.scene.frame_set(last)
    end_pos = world_matrix(armature, HIPS).to_translation()
    armature.animation_data.action = None
    print(
        f"HIPS SHIFTED {action.name} start_y={start_pos.y * HERO_MODEL_SCALE:.3f} m"
        f" end_y={end_pos.y * HERO_MODEL_SCALE:.3f} m"
    )
    return (end_pos.x, end_pos.y)


def transition_seated_arms(armature, action, rest_action, sitting_down):
    armature.animation_data.action = rest_action
    bpy.context.scene.frame_set(middle_frame(rest_action))
    rest = {name: armature.pose.bones[name].matrix_basis.copy() for name in ARM_BONES}
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    span = max(last - first, 1)
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        for name in ARM_BONES:
            armature.pose.bones[name].matrix_basis = rest[name]
        bpy.context.view_layer.update()
        progress = (frame - first) / span
        seated_weight = smoothstep(progress if sitting_down else 1.0 - progress)
        pose_seated_arms(armature, seated_weight)
        for name in ARM_BONES:
            key_bone(armature.pose.bones[name], frame)
    armature.animation_data.action = None
    print(f"TRANSITION SEATED ARMS in {action.name} frames {first}-{last}")


def render_previews(armature, actions, preview_dir):
    preview_dir.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.render.resolution_x = 640
    scene.render.resolution_y = 800
    camera_data = bpy.data.cameras.new("PreviewCamera")
    camera = bpy.data.objects.new("PreviewCamera", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    views = {
        "front": Vector((0.0, -9.0, 2.2)),
        "side": Vector((9.0, -1.0, 2.2)),
        "above": Vector((3.0, -7.0, 8.0)),
    }
    for clip_name, action in actions.items():
        armature.animation_data.action = action
        show_held_weapons(
            clip_name.startswith("sword_") or clip_name in SWORD_AND_SHIELD_PREVIEWS,
            unarmed=clip_name in UNARMED_PREVIEWS,
        )
        first, last = action.frame_range
        fractions = PREVIEW_FRACTIONS.get(clip_name)
        for fraction in fractions or (0.5,):
            frame = int(round(first + (last - first) * fraction))
            scene.frame_set(frame)
            suffix = f"_{frame:02d}" if fractions else ""
            for view, position in views.items():
                camera.location = position
                direction = Vector((0.0, 0.0, 2.0)) - position
                camera.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
                scene.render.filepath = str(preview_dir / f"{clip_name}{suffix}_{view}.png")
                bpy.ops.render.render(write_still=True)
    show_held_weapons(False)
    for name in ("ShortSword", "BrokenShield"):
        bpy.data.objects[name].hide_render = False
    armature.animation_data.action = None


args = sys.argv[sys.argv.index("--") + 1:]
output_path = Path(args[0])
preview_dir = Path(args[1]) if len(args) > 1 else None
preview_only = set(args[2].split(",")) if len(args) > 2 else None

bpy.ops.wm.read_factory_settings(use_empty=True)
base_file = dict(CLIPS)[BASE_CLIP]
base_objects = import_fbx(ANIMATIONS / base_file)
armature = find_armature(base_objects)
for obj in base_objects:
    if obj.type == "MESH":
        bpy.data.objects.remove(obj, do_unlink=True)

add_skin(armature, BODY)
for piece in ARMOR:
    add_skin(armature, piece)

actions = {BASE_CLIP: armature.animation_data.action}
bpy.context.scene.frame_set(int(actions[BASE_CLIP].frame_range[0]))
attach_sword(armature)
for clip_name, file_name in CLIPS:
    if clip_name != BASE_CLIP:
        actions[clip_name] = load_clip_action(armature, ANIMATIONS / file_name)
for clip_name, file_name in SWORD_AND_SHIELD_CLIPS:
    actions[clip_name] = load_clip_action(armature, SWORD_AND_SHIELD_ANIMATIONS / file_name)
seated_hips_xy = shift_hips_xy(
    armature, actions["sit_down"], int(actions["sit_down"].frame_range[0]), (0.0, 0.0)
)
transition_seated_arms(armature, actions["sit_down"], actions[SWORD_AND_SHIELD_BASE_CLIP], True)
shift_hips_xy(
    armature, actions["sit_idle"], int(actions["sit_idle"].frame_range[0]), seated_hips_xy
)
rest_seated_arms(armature, actions["sit_idle"], actions[SWORD_AND_SHIELD_BASE_CLIP])
shift_hips_xy(
    armature, actions["stand_up"], int(actions["stand_up"].frame_range[0]), seated_hips_xy
)
transition_seated_arms(armature, actions["stand_up"], actions[SWORD_AND_SHIELD_BASE_CLIP], False)
strangled = load_clip_action(armature, ANIMATIONS / GRABBED_SOURCE)
actions["grabbed"] = cut_action(armature, strangled, *GRABBED_FRAMES, "grabbed")
bpy.data.actions.remove(strangled)
keep_hips_in_place(armature, actions["grabbed"])
lean_back(armature, actions["grabbed"], GRABBED_LEAN_DEGREES, GRABBED_LEAN_WEIGHT)
hang_arms(armature, actions["grabbed"], actions[SWORD_AND_SHIELD_BASE_CLIP], *GRABBED_ARMS_HANG)
let_the_sword_hang(armature, actions["grabbed"], actions[SWORD_AND_SHIELD_BASE_CLIP])
turn_held_item(armature, actions["grabbed"], actions[SWORD_AND_SHIELD_BASE_CLIP], "mixamorig:LeftHand", HERO_FORWARD, GRABBED_SHIELD_FACING)
pushing = load_clip_action(armature, ANIMATIONS / SHOVE_POSE_SOURCE)
thrust = pose_of(armature, pushing, int(pushing.frame_range[0]))
bpy.data.actions.remove(pushing)
guard = actions[SWORD_AND_SHIELD_BASE_CLIP]
actions["shove"] = build_pose_sequence(armature, "shove", [
    (1, pose_of(armature, actions["grabbed"], int(actions["grabbed"].frame_range[1]))),
    (SHOVE_THRUST_FRAME, thrust),
    (SHOVE_HOLD_FRAME, thrust),
    (SHOVE_GUARD_FRAME, pose_of(armature, guard, int(sum(guard.frame_range) / 2))),
])
keep_hips_in_place(armature, actions["shove"])
keep_hips_in_place(armature, actions["sword_hit"])
overhead_source = load_clip_action(armature, ANIMATIONS / GREAT_SWORD_HEAVY_SOURCE)
move_from_the_guard_arms(armature, overhead_source, actions[BASE_CLIP])
actions["heavy_attack"] = adapt_mixamo_slash(armature, overhead_source, actions[BASE_CLIP], "heavy_attack")
bpy.data.actions.remove(overhead_source)
thrust_source = load_clip_action(armature, SWORD_AND_SHIELD_ANIMATIONS / THRUST_SOURCE)
actions["sword_heavy_attack"] = cut_and_return(armature, thrust_source, actions[SWORD_AND_SHIELD_BASE_CLIP], "sword_heavy_attack")
bpy.data.actions.remove(thrust_source)
lunge = hips_travel(armature, actions["sword_heavy_attack"], THRUST_LUNGE_FRAMES)
print(f"THRUST LUNGE {lunge:.3f} model units = {lunge * HERO_MODEL_SCALE:.3f} m in the game, frames {THRUST_LUNGE_FRAMES}, clip frames {actions['sword_heavy_attack'].frame_range[:]}, fps {bpy.context.scene.render.fps}")
keep_hips_in_place(armature, actions["sword_heavy_attack"])
for clip_name in ("sword_hit", "sword_death"):
    move_from_the_guard_arms(armature, actions[clip_name], actions[SWORD_AND_SHIELD_BASE_CLIP])
for clip_name, variant_name in GREAT_SWORD_VARIANTS.items():
    variant = actions[clip_name].copy()
    variant.name = variant_name
    keep_held_item_off_the_ground(armature, variant, bpy.data.objects["GreatSword"], RIGHT_HAND)
    actions[variant.name] = variant
for walk_name, directional_names in DIRECTIONAL_WALKS.items():
    for directional_name in directional_names:
        with_upper_body_of(armature, actions[directional_name], actions[walk_name])
steady_shield_arm(armature, actions["sword_block_impact"], actions["sword_block"])
for clip_name in ("sword_block", "sword_block_impact"):
    actions[f"{clip_name}_upper"] = upper_body_over_walking_hips(
        armature, actions[clip_name], actions["sword_block"], actions["sword_walk"], f"{clip_name}_upper"
    )
held = append_weapons((SWORD_MATERIAL, SHIELD_MATERIAL), 1.0 / HERO_MODEL_SCALE)
attach_short_sword(armature, held[SWORD_MATERIAL], actions[SWORD_AND_SHIELD_BASE_CLIP], HERO_SWORD_GRIP_ALONG)
attach_shield(armature, held[SHIELD_MATERIAL], actions[SWORD_AND_SHIELD_BASE_CLIP], 1.0 / HERO_MODEL_SCALE)
check_arm_spread(armature, actions)

if preview_dir:
    render_previews(armature, {name: action for name, action in actions.items() if not preview_only or name in preview_only}, preview_dir)

armature.animation_data.action = None
for clip_name, action in actions.items():
    push_clip(armature, clip_name, action)

bpy.context.scene.frame_set(0)
output_path.parent.mkdir(parents=True, exist_ok=True)
bpy.ops.export_scene.gltf(
    filepath=str(output_path),
    export_format="GLB",
    export_animations=True,
    export_animation_mode="NLA_TRACKS",
    export_yup=True,
)
print(f"EXPORTED {output_path}")
