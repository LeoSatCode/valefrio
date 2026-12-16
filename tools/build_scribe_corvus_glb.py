import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deserter_animation import key_bone, set_world_matrix, world_matrix
from held_weapons import flat_shade, matte
from hero_heavy_attacks import (
    HIPS,
    LEFT_ARM,
    LEFT_FOREARM,
    LEFT_HAND,
    LEGS,
    RIGHT_ARM,
    RIGHT_FOREARM,
    RIGHT_HAND,
    apply_pose,
    bend_spine,
    reach_planted_foot,
    reach_with_limb,
    turn_bone,
)
from measure_arm_spread import check_arm_spread

SOURCE = Path("Models/scribe_corvus").resolve()
WRITING = SOURCE / "mixamo/Writing.fbx"
ATLAS = SOURCE / "textures/scribe_corvus_atlas.png"
DESK_BLEND = Path("Models/scribe/scribe.blend").resolve()
CLIP_NAME = "write"
NECK = "mixamorig:Neck"
SIDE = Vector((1.0, 0.0, 0.0))

SEATED_HIPS = Vector((0.0, 0.02, 0.60))
HANDS_ON_BOOK = Vector((0.07, -0.44, 0.98))
SPINE_LEAN_DEGREES = 8.0
NECK_RAISE_DEGREES = -24.0
LEFT_ELBOW_HINT = Vector((0.9, 0.15, -0.45))
RIGHT_ELBOW_HINT = Vector((-0.9, 0.15, -0.45))
DESK_STOOL_CENTER = Vector((-0.36, -0.70, 0.0))
PREVIEW_HIDDEN_DESK_PARTS = ("scribe_canopy", "scribe_frame", "scribe_ropes", "scribe_backdrop", "scribe_map", "scribe_map_rods")


def import_fbx(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(path), ignore_leaf_bones=False)
    return [obj for obj in bpy.data.objects if obj not in before]


def prepare_body(armature):
    atlas = bpy.data.images.load(str(ATLAS), check_existing=True)
    for obj in armature.children:
        if obj.type != "MESH":
            continue
        flat_shade(obj)
        for slot in obj.material_slots:
            material = slot.material
            if not material or not material.node_tree:
                continue
            for node in material.node_tree.nodes:
                if node.type == "TEX_IMAGE":
                    node.image = atlas
                    node.interpolation = "Closest"
            matte(material)
        print(f"BODY {obj.name} vertices={len(obj.data.vertices)}")


def source_frames(armature, action):
    first, last = (int(frame) for frame in action.frame_range)
    armature.animation_data.action = action
    frames = {}
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        frames[frame] = {
            "pose": {bone.name: bone.matrix_basis.copy() for bone in armature.pose.bones},
            "hips": world_matrix(armature, HIPS).to_translation(),
            "feet": {foot: world_matrix(armature, foot) for _, _, foot in LEGS},
        }
    armature.animation_data.action = None
    return first, last, frames


def mean(vectors):
    vectors = list(vectors)
    return sum(vectors, Vector()) / len(vectors)


def seat_and_straighten(armature, shift, feet):
    set_world_matrix(armature, HIPS, Matrix.Translation(shift) @ world_matrix(armature, HIPS))
    for thigh, shin, foot in LEGS:
        planted = feet[foot].copy()
        planted.translation = planted.translation + Vector((shift.x, shift.y, 0.0))
        reach_planted_foot(armature, thigh, shin, foot, planted)
    bend_spine(armature, 0.0, SPINE_LEAN_DEGREES)
    turn_bone(armature, NECK, Matrix.Rotation(math.radians(NECK_RAISE_DEGREES), 3, SIDE))


def hands_now(armature):
    return {hand: world_matrix(armature, hand) for hand in (LEFT_HAND, RIGHT_HAND)}


def build_writing_action(armature, source_action):
    first, last, frames = source_frames(armature, source_action)
    shift = SEATED_HIPS - mean(data["hips"] for data in frames.values())

    seated_hands = {}
    for frame, data in frames.items():
        apply_pose(armature, data["pose"])
        seat_and_straighten(armature, shift, data["feet"])
        seated_hands[frame] = hands_now(armature)
    hands_center = mean(
        (seated[LEFT_HAND].to_translation() + seated[RIGHT_HAND].to_translation()) * 0.5 for seated in seated_hands.values()
    )
    lift = HANDS_ON_BOOK - hands_center
    print(f"SEAT shift={tuple(round(c, 3) for c in shift)} hands_lift={tuple(round(c, 3) for c in lift)}")

    action = bpy.data.actions.new(CLIP_NAME)
    armature.animation_data.action = action
    previous = {}
    limbs = (
        (LEFT_ARM, LEFT_FOREARM, LEFT_HAND, LEFT_ELBOW_HINT),
        (RIGHT_ARM, RIGHT_FOREARM, RIGHT_HAND, RIGHT_ELBOW_HINT),
    )
    for frame, data in frames.items():
        apply_pose(armature, data["pose"])
        seat_and_straighten(armature, shift, data["feet"])
        for upper, lower, hand, hint in limbs:
            wanted = seated_hands[frame][hand].copy()
            wanted.translation = wanted.translation + lift
            reach_with_limb(armature, upper, lower, hand, wanted.to_translation(), hint, hint)
            set_world_matrix(armature, hand, wanted)
        for bone in armature.pose.bones:
            if bone.rotation_mode == "QUATERNION" and bone.name in previous:
                bone.rotation_quaternion.make_compatible(previous[bone.name])
            previous[bone.name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    print(f"CLIP {CLIP_NAME} frames={first}-{last}")
    return action


def push_clip(armature, action):
    action.use_fake_user = True
    first, last = (int(frame) for frame in action.frame_range)
    track = armature.animation_data.nla_tracks.new()
    track.name = action.name
    strip = track.strips.new(action.name, first, action)
    strip.action_frame_start = first
    strip.action_frame_end = last
    track.mute = True


def place_desk_for_preview():
    with bpy.data.libraries.load(str(DESK_BLEND), link=False) as (source, target):
        target.objects = list(source.objects)
    holder = bpy.data.objects.new("DeskPreview", None)
    bpy.context.scene.collection.objects.link(holder)
    for obj in target.objects:
        if obj is None or obj.type != "MESH" or obj.name in PREVIEW_HIDDEN_DESK_PARTS:
            continue
        bpy.context.scene.collection.objects.link(obj)
        if obj.parent is None:
            obj.parent = holder
    holder.matrix_world = Matrix.Rotation(math.pi, 4, "Z") @ Matrix.Translation(-DESK_STOOL_CENTER)
    return holder


def render_previews(armature, action, preview_dir):
    preview_dir.mkdir(parents=True, exist_ok=True)
    holder = place_desk_for_preview()
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.show_xray = False
    scene.render.resolution_x = 700
    scene.render.resolution_y = 700
    camera = bpy.data.objects.new("PreviewCamera", bpy.data.cameras.new("PreviewCamera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    target = Vector((0.0, -0.25, 0.85))
    views = {
        "side": Vector((2.2, -0.25, 1.0)),
        "three_quarter": Vector((1.5, 1.6, 1.5)),
        "front_over_desk": Vector((0.5, -2.2, 1.7)),
        "close_hands": Vector((0.9, 0.35, 1.45)),
    }
    for frame in (first, (first + last) // 2):
        scene.frame_set(frame)
        for view, location in views.items():
            camera.location = location
            camera.rotation_euler = (target - location).to_track_quat("-Z", "Y").to_euler()
            scene.render.filepath = str(preview_dir / f"write_{view}_{frame}.png")
            bpy.ops.render.render(write_still=True)
    armature.animation_data.action = None
    for obj in list(holder.children):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.objects.remove(holder, do_unlink=True)
    bpy.data.objects.remove(camera, do_unlink=True)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_path = Path(arguments[0]).resolve()
    preview_dir = Path(arguments[1]).resolve() if len(arguments) > 1 else None

    bpy.ops.wm.read_factory_settings(use_empty=True)
    armature = next(obj for obj in import_fbx(WRITING) if obj.type == "ARMATURE")
    prepare_body(armature)
    source_action = armature.animation_data.action
    action = build_writing_action(armature, source_action)
    check_arm_spread(armature, {CLIP_NAME: action})
    bpy.data.actions.remove(source_action)

    if preview_dir:
        render_previews(armature, action, preview_dir)

    push_clip(armature, action)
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


main()
