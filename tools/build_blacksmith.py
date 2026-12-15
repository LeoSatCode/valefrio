import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deserter_animation import key_bone, middle_frame, set_world_matrix, smoothstep, world_matrix
from held_weapons import (
    RIGHT_HAND,
    WORLD_UP,
    best_local_axis,
    flat_shade,
    frame_matrix,
    hand_center,
    matte,
    place,
    posed_rotation,
    rest_frame,
)
from hero_heavy_attacks import (
    LEFT_ARM,
    LEFT_FOREARM,
    LEFT_HAND,
    RIGHT_ARM,
    RIGHT_FOREARM,
    apply_pose,
    bend_spine,
    blend_poses,
    current_pose,
    reach_with_limb,
)
from measure_arm_spread import check_arm_spread
from prop_builder import add_box, texture_material

SOURCE = Path("Models/blacksmith").resolve()
FORGE_TEXTURES = Path("Models/forge/textures").resolve()
IDLE = SOURCE / "mixamo/idle.fbx"
ATLAS = SOURCE / "textures/blacksmith_atlas.png"
CLIP_NAME = "idle"
HAMMER_CLIP_NAME = "hammer"
HAMMER_STRIKES = 3
HAMMER_INTRO_FRAMES = 14
HAMMER_STRIKE_FRAMES = 30
HAMMER_OUTRO_FRAMES = 16
LEFT_HOLD_TARGET = Vector((0.20, -0.58, 0.90))
LEFT_ELBOW_HINT = Vector((0.85, 0.4, -0.4))
RIGHT_READY_TARGET = Vector((-0.14, -0.44, 1.18))
RIGHT_HIGH_TARGET = Vector((-0.18, -0.32, 1.46))
RIGHT_STRIKE_TARGET = Vector((-0.06, -0.50, 0.96))
RIGHT_ELBOW_HINT = Vector((-0.85, 0.3, -0.45))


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


def build_hammer_mesh():
    handle_material = texture_material("forge_post", FORGE_TEXTURES)
    iron_material = texture_material("forge_iron", FORGE_TEXTURES)
    bm = bmesh.new()
    add_box(bm, (-0.014, -0.014, -0.06), (0.014, 0.014, 0.30))
    handle_faces = list(bm.faces)
    for face in handle_faces:
        face.material_index = 0
    add_box(bm, (-0.032, -0.075, 0.255), (0.032, 0.075, 0.32))
    for face in bm.faces:
        if face not in handle_faces:
            face.material_index = 1
    uv_layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        for loop in face.loops:
            p = loop.vert.co
            loop[uv_layer].uv = (p.x + p.y, p.z)
    mesh = bpy.data.meshes.new("BlacksmithHammer")
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(handle_material)
    mesh.materials.append(iron_material)
    obj = bpy.data.objects.new("BlacksmithHammer", mesh)
    bpy.context.scene.collection.objects.link(obj)
    flat_shade(obj)
    return obj


def attach_hammer(armature, idle_action):
    hammer = build_hammer_mesh()
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    bpy.context.view_layer.update()
    posed = world_matrix(armature, RIGHT_HAND).to_3x3().normalized()
    rest_rot, head, tail = rest_frame(armature, RIGHT_HAND)
    to_rest = rest_rot @ posed.inverted()
    z_axis = (to_rest @ Vector((-0.08, -0.96, -0.25)).normalized()).normalized()
    up_rest = (to_rest @ WORLD_UP).normalized()
    y_axis = (up_rest - z_axis * up_rest.dot(z_axis)).normalized()
    x_axis = y_axis.cross(z_axis).normalized()
    palm = hand_center(armature, RIGHT_HAND, 0.72) + (tail - head).normalized() * 0.055
    armature.animation_data.action = None
    place(hammer, armature, RIGHT_HAND, frame_matrix(palm, x_axis, y_axis, z_axis, Vector((0.0, 0.0, 0.03))))
    return hammer, (posed.inverted() @ Vector((-0.08, -0.96, -0.25)).normalized()).normalized()


def aim_hammer_head(armature, shaft_local, direction):
    current = (world_matrix(armature, RIGHT_HAND).to_3x3().normalized() @ shaft_local).normalized()
    turn = current.rotation_difference(direction.normalized()).to_matrix()
    matrix = world_matrix(armature, RIGHT_HAND)
    pivot = matrix.to_translation()
    set_world_matrix(
        armature,
        RIGHT_HAND,
        Matrix.Translation(pivot) @ turn.to_4x4() @ Matrix.Translation(-pivot) @ matrix,
    )


def hammer_phase(frame):
    intro_end = HAMMER_INTRO_FRAMES
    strikes_end = intro_end + HAMMER_STRIKES * HAMMER_STRIKE_FRAMES
    total = strikes_end + HAMMER_OUTRO_FRAMES
    if frame <= intro_end:
        weight = smoothstep((frame - 1) / max(intro_end - 1, 1))
        return weight, RIGHT_READY_TARGET, Vector((0.0, -0.7, 0.7)), 14.0, -8.0
    if frame <= strikes_end:
        local = (frame - intro_end - 1) % HAMMER_STRIKE_FRAMES
        if local < 14:
            t = smoothstep(local / 14.0)
            target = RIGHT_READY_TARGET.lerp(RIGHT_HIGH_TARGET, t)
            shaft = Vector((0.0, -0.7, 0.7)).lerp(Vector((0.0, 0.15, 0.98)), t)
            lean = 14.0 - 8.0 * t
            twist = -8.0 - 6.0 * t
        elif local < 19:
            t = ((local - 14) / 5.0) ** 1.8
            target = RIGHT_HIGH_TARGET.lerp(RIGHT_STRIKE_TARGET, t)
            shaft = Vector((0.0, 0.15, 0.98)).lerp(Vector((0.0, -0.96, -0.25)), t)
            lean = 6.0 + 14.0 * t
            twist = -14.0 + 18.0 * t
        else:
            t = smoothstep((local - 19) / 11.0)
            target = RIGHT_STRIKE_TARGET.lerp(RIGHT_READY_TARGET, t)
            shaft = Vector((0.0, -0.96, -0.25)).lerp(Vector((0.0, -0.7, 0.7)), t)
            lean = 20.0 - 6.0 * t
            twist = 4.0 - 12.0 * t
        return 1.0, target, shaft, lean, twist
    weight = 1.0 - smoothstep((frame - strikes_end) / max(total - strikes_end, 1))
    return weight, RIGHT_READY_TARGET, Vector((0.0, -0.7, 0.7)), 14.0, -8.0


def build_hammer_action(armature, idle_action, shaft_local):
    armature.animation_data.action = idle_action
    bpy.context.scene.frame_set(middle_frame(idle_action))
    base_pose = current_pose(armature)
    armature.animation_data.action = None

    total_frames = HAMMER_INTRO_FRAMES + HAMMER_STRIKES * HAMMER_STRIKE_FRAMES + HAMMER_OUTRO_FRAMES
    action = bpy.data.actions.new(HAMMER_CLIP_NAME)
    armature.animation_data.action = action
    previous = {}
    for frame in range(1, total_frames + 1):
        weight, right_target, shaft_dir, lean, twist = hammer_phase(frame)
        apply_pose(armature, base_pose)
        bend_spine(armature, twist, lean)
        reach_with_limb(
            armature,
            LEFT_ARM,
            LEFT_FOREARM,
            LEFT_HAND,
            LEFT_HOLD_TARGET,
            LEFT_ELBOW_HINT,
            LEFT_ELBOW_HINT,
        )
        reach_with_limb(
            armature,
            RIGHT_ARM,
            RIGHT_FOREARM,
            RIGHT_HAND,
            right_target,
            RIGHT_ELBOW_HINT,
            RIGHT_ELBOW_HINT,
        )
        aim_hammer_head(armature, shaft_local, shaft_dir)
        target_pose = current_pose(armature)
        blended = blend_poses(base_pose, target_pose, weight)
        apply_pose(armature, blended)
        for bone in armature.pose.bones:
            if bone.rotation_mode == "QUATERNION" and bone.name in previous:
                bone.rotation_quaternion.make_compatible(previous[bone.name])
            previous[bone.name] = Quaternion(bone.rotation_quaternion)
            key_bone(bone, frame)
    armature.animation_data.action = None
    return action


def push_clip(armature, action, name):
    action.name = name
    action.use_fake_user = True
    first, last = (int(frame) for frame in action.frame_range)
    track = armature.animation_data.nla_tracks.new()
    track.name = name
    strip = track.strips.new(name, first, action)
    strip.action_frame_start = first
    strip.action_frame_end = last
    track.mute = True
    print(f"CLIP {name} frames={first}-{last}")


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
    _, shaft_local = attach_hammer(armature, action)
    hammer_action = build_hammer_action(armature, action, shaft_local)
    check_arm_spread(armature, {CLIP_NAME: action, HAMMER_CLIP_NAME: hammer_action})

    if preview_dir:
        render_previews(armature, action, preview_dir)

    armature.animation_data.action = None
    push_clip(armature, action, CLIP_NAME)
    push_clip(armature, hammer_action, HAMMER_CLIP_NAME)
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
