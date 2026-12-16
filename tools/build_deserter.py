import sys
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deserter_animation import (
    build_block_impact,
    build_tired_slash,
    cut_action,
    hands_on,
    hold_weapons_like_the_guard,
    keep_hips_in_place,
    let_the_sword_hang,
    move_from_the_guard_arms,
    raise_the_shield,
    rest_on_the_ground,
)
from measure_arm_spread import check_arm_spread
from held_weapons import (
    SHIELD_MATERIAL,
    SWORD_MATERIAL,
    append_weapons,
    attach_shield,
    attach_sword,
    flat_shade,
    matte,
)

SOURCE = Path("Models/deserter").resolve()
MIXAMO = SOURCE / "mixamo"
ATLAS = SOURCE / "textures/hungry-desertor-atlas.png"

BASE_CLIP = "idle"
SLASH_CLIP = "slash.fbx"
CLIPS = [
    ("idle", "idle.fbx"),
    ("walk", "walk.fbx"),
    ("run", "run.fbx"),
    ("block", "block.fbx"),
    ("impact", "impact.fbx"),
    ("death", "death.fbx"),
    ("winded", "winded.fbx"),
    ("scream", "scream.fbx"),
    ("lunge", "lunge.fbx"),
    ("bite", "bite.fbx"),
]
SHOVED_SOURCE = "shoved.fbx"
SHOVED_FRAMES = (10, 64)

CLIPS_IN_GAME = ("idle", "walk", "attack", "block", "block_impact", "impact", "death", "winded", "scream", "lunge", "bite", "shoved")
DEATH_ARMS_RELEASE_FRAMES = 24
BITE_HAND_GOALS = (("Left", Vector((0.17, -0.74, 1.37))), ("Right", Vector((-0.17, -0.74, 1.37))))
BITE_HANDS_WEIGHT = [(24, 0.0), (34, 1.0), (76, 1.0), (84, 0.0)]
BITE_HANDS_FOLLOW = [(24, 0.06), (36, -0.015), (46, 0.0)]
DESPERATE_CLIPS = ("scream", "lunge", "bite", "shoved")
RIGID_ON_THE_HEAD = ("deserter_helmet",)
HEAD = "mixamorig:Head"

PREVIEW_FRACTIONS = {
    "attack": (0.0, 0.17, 0.3, 0.36, 0.41, 0.43, 0.5, 0.7, 0.9),
    "block": (0.0, 0.5),
    "block_impact": (0.0, 0.2, 0.45, 1.0),
    "impact": (0.0, 0.2, 0.5, 1.0),
    "death": (0.0, 0.15, 0.35, 1.0),
    "winded": (0.0, 0.25, 0.5, 0.75),
    "scream": (0.0, 0.15, 0.45, 0.7),
    "lunge": (0.0, 0.23, 0.38, 0.5, 0.65, 0.85),
    "bite": (0.0, 0.22, 0.4, 0.6),
    "shoved": (0.0, 0.2, 0.35, 0.6, 1.0),
}


def import_fbx(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(path), ignore_leaf_bones=False)
    return [obj for obj in bpy.data.objects if obj not in before]


def find_armature(objects):
    return next(obj for obj in objects if obj.type == "ARMATURE")


def drop_normal_maps(material):
    tree = material.node_tree
    for node in [node for node in tree.nodes if node.type == "NORMAL_MAP"]:
        tree.nodes.remove(node)


def use_repository_atlas(material):
    atlas = bpy.data.images.load(str(ATLAS), check_existing=True)
    for node in material.node_tree.nodes:
        if node.type == "TEX_IMAGE":
            node.image = atlas


def prepare_body(armature):
    for obj in armature.children:
        if obj.type != "MESH":
            continue
        flat_shade(obj)
        for slot in obj.material_slots:
            if slot.material and slot.material.node_tree:
                drop_normal_maps(slot.material)
                use_repository_atlas(slot.material)
                matte(slot.material)
        print(f"BODY {obj.name} vertices={len(obj.data.vertices)}")


def load_clip_action(file_name):
    imported = import_fbx(MIXAMO / file_name)
    source = find_armature(imported)
    action = source.animation_data.action
    for obj in imported:
        bpy.data.objects.remove(obj, do_unlink=True)
    return action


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


def render_previews(armature, actions, preview_dir):
    preview_dir.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.render.resolution_x = 480
    scene.render.resolution_y = 600
    camera_data = bpy.data.cameras.new("PreviewCamera")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = 2.4
    camera = bpy.data.objects.new("PreviewCamera", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    views = {
        "front": Vector((0.0, -1.0, 0.1)),
        "side": Vector((1.0, 0.0, 0.1)),
        "above": Vector((0.5, -0.7, 0.9)),
    }
    target = Vector((0.0, 0.0, 0.9))
    for clip_name, action in actions.items():
        armature.animation_data.action = action
        first, last = action.frame_range
        fractions = PREVIEW_FRACTIONS.get(clip_name)
        for fraction in fractions or (0.5,):
            frame = int(round(first + (last - first) * fraction))
            scene.frame_set(frame)
            suffix = f"_{frame:02d}" if fractions else ""
            for view, direction in views.items():
                offset = direction.normalized() * 6.0
                camera.location = target + offset
                camera.rotation_euler = (-offset).to_track_quat("-Z", "Y").to_euler()
                scene.render.filepath = str(preview_dir / f"{clip_name}{suffix}_{view}.png")
                bpy.ops.render.render(write_still=True)
    armature.animation_data.action = None


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_path = Path(arguments[0]).resolve()
    preview_dir = Path(arguments[1]).resolve() if len(arguments) > 1 else None

    bpy.ops.wm.read_factory_settings(use_empty=True)
    base_objects = import_fbx(MIXAMO / dict(CLIPS)[BASE_CLIP])
    armature = find_armature(base_objects)
    prepare_body(armature)

    actions = {BASE_CLIP: armature.animation_data.action}
    for clip_name, file_name in CLIPS:
        if clip_name != BASE_CLIP:
            actions[clip_name] = load_clip_action(file_name)
    shove_reaction = load_clip_action(SHOVED_SOURCE)
    actions["shoved"] = cut_action(armature, shove_reaction, *SHOVED_FRAMES, "shoved")
    bpy.data.actions.remove(shove_reaction)
    weapons = append_weapons((SWORD_MATERIAL, SHIELD_MATERIAL))
    attach_sword(armature, weapons[SWORD_MATERIAL], actions[BASE_CLIP])
    attach_shield(armature, weapons[SHIELD_MATERIAL], actions[BASE_CLIP])
    hold_weapons_like_the_guard(armature, actions["walk"], actions[BASE_CLIP])
    move_from_the_guard_arms(armature, actions["impact"], actions[BASE_CLIP])
    move_from_the_guard_arms(armature, actions["block"], actions[BASE_CLIP])
    raise_the_shield(armature, actions["block"])
    actions["block_impact"] = build_block_impact(armature, actions["block"])
    move_from_the_guard_arms(armature, actions["death"], actions[BASE_CLIP], DEATH_ARMS_RELEASE_FRAMES)
    skinned = [obj for obj in armature.children if obj.type == "MESH"]
    rest_on_the_ground(
        armature,
        actions["death"],
        [obj for obj in skinned if obj.name not in RIGID_ON_THE_HEAD],
        [obj for obj in skinned if obj.name in RIGID_ON_THE_HEAD],
        HEAD,
    )
    for clip_name in DESPERATE_CLIPS:
        move_from_the_guard_arms(armature, actions[clip_name], actions["winded"])
    let_the_sword_hang(armature, actions["winded"], actions[BASE_CLIP])
    for clip_name in ("lunge", "bite", "shoved"):
        keep_hips_in_place(armature, actions[clip_name])
    hands_on(armature, actions["bite"], BITE_HAND_GOALS, BITE_HANDS_WEIGHT, BITE_HANDS_FOLLOW)
    slash = load_clip_action(SLASH_CLIP)
    move_from_the_guard_arms(armature, slash, actions[BASE_CLIP])
    actions["attack"] = build_tired_slash(armature, slash)

    check_arm_spread(armature, {name: actions[name] for name in CLIPS_IN_GAME})

    if preview_dir:
        render_previews(armature, actions, preview_dir)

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


main()
