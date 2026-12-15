import sys
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from held_weapons import flat_shade, matte
from measure_arm_spread import check_arm_spread

SOURCE = Path("Models/blacksmith").resolve()
IDLE = SOURCE / "mixamo/idle.fbx"
ATLAS = SOURCE / "textures/blacksmith_atlas.png"
CLIP_NAME = "idle"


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
            tree = material.node_tree
            for node in [node for node in tree.nodes if node.type == "NORMAL_MAP"]:
                tree.nodes.remove(node)
            for node in tree.nodes:
                if node.type == "TEX_IMAGE":
                    node.image = atlas
                    node.interpolation = "Closest"
            matte(material)
        print(f"BODY {obj.name} vertices={len(obj.data.vertices)}")


def push_clip(armature, action):
    action.name = CLIP_NAME
    action.use_fake_user = True
    first, last = (int(frame) for frame in action.frame_range)
    track = armature.animation_data.nla_tracks.new()
    track.name = CLIP_NAME
    strip = track.strips.new(CLIP_NAME, first, action)
    strip.action_frame_start = first
    strip.action_frame_end = last
    track.mute = True
    print(f"CLIP {CLIP_NAME} frames={first}-{last}")


def render_previews(armature, action, preview_dir):
    preview_dir.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "FLAT"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.show_xray = False
    scene.render.resolution_x = 480
    scene.render.resolution_y = 600
    camera_data = bpy.data.cameras.new("PreviewCamera")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = 2.2
    camera = bpy.data.objects.new("PreviewCamera", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    armature.animation_data.action = action
    first, last = action.frame_range
    scene.frame_set(int((first + last) / 2))
    target = Vector((0.0, 0.0, 0.9))
    views = {"front": Vector((0.0, -1.0, 0.1)), "side": Vector((1.0, 0.0, 0.1)), "above": Vector((0.5, -0.7, 0.9))}
    for view, direction in views.items():
        offset = direction.normalized() * 6.0
        camera.location = target + offset
        camera.rotation_euler = (-offset).to_track_quat("-Z", "Y").to_euler()
        scene.render.filepath = str(preview_dir / f"idle_{view}.png")
        bpy.ops.render.render(write_still=True)
    armature.animation_data.action = None


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_path = Path(arguments[0]).resolve()
    preview_dir = Path(arguments[1]).resolve() if len(arguments) > 1 else None

    bpy.ops.wm.read_factory_settings(use_empty=True)
    armature = next(obj for obj in import_fbx(IDLE) if obj.type == "ARMATURE")
    prepare_body(armature)
    action = armature.animation_data.action
    check_arm_spread(armature, {CLIP_NAME: action})

    if preview_dir:
        render_previews(armature, action, preview_dir)

    armature.animation_data.action = None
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
