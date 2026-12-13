import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

SOURCE = Path("Models/deserter").resolve()
MIXAMO = SOURCE / "mixamo"
BLEND = SOURCE / "deserter.blend"
ATLAS = SOURCE / "textures/hungry-desertor-atlas.png"

BASE_CLIP = "idle"
CLIPS = [
    ("idle", "idle.fbx"),
    ("walk", "walk.fbx"),
    ("run", "run.fbx"),
    ("attack", "slash.fbx"),
    ("block", "block.fbx"),
    ("impact", "impact.fbx"),
    ("death", "death.fbx"),
]

RIGHT_HAND = "mixamorig:RightHand"
LEFT_HAND = "mixamorig:LeftHand"
SWORD_MATERIAL = "Mat_ShortSword"
SHIELD_MATERIAL = "Mat_Shield_Front"
HAND_WEIGHT_THRESHOLD = 0.5
SHIELD_FROM_WRIST = 0.06
WORLD_FORWARD = Vector((0.0, -1.0, 0.0))
WORLD_UP = Vector((0.0, 0.0, 1.0))


def import_fbx(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=str(path), ignore_leaf_bones=False)
    return [obj for obj in bpy.data.objects if obj not in before]


def find_armature(objects):
    return next(obj for obj in objects if obj.type == "ARMATURE")


def flat_shade(obj):
    bpy.context.view_layer.objects.active = obj
    if obj.data.has_custom_normals:
        bpy.ops.mesh.customdata_custom_splitnormals_clear()
    obj.data.polygons.foreach_set("use_smooth", [False] * len(obj.data.polygons))
    obj.data.update()


def matte(material):
    for node in material.node_tree.nodes:
        if node.type == "BSDF_PRINCIPLED":
            node.inputs["Metallic"].default_value = 0.0
            node.inputs["Roughness"].default_value = 1.0
            node.inputs["Normal"].default_value = (0.0, 0.0, 0.0)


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


def append_weapons(material_names):
    with bpy.data.libraries.load(str(BLEND)) as (source, target):
        target.objects = list(source.objects)
    weapons = {}
    for obj in target.objects:
        if obj is None:
            continue
        names = [material.name for material in obj.data.materials if material] if obj.type == "MESH" else []
        wanted = next((name for name in material_names if name in names and name not in weapons), None)
        if wanted is None:
            bpy.data.objects.remove(obj, do_unlink=True)
            continue
        weapons[wanted] = obj
        bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.update()
    for image in bpy.data.images:
        if image.filepath.startswith("//"):
            image.filepath = str(SOURCE / image.filepath[2:])
            image.reload()
    for obj in weapons.values():
        obj.data = obj.data.copy()
        obj.data.transform(obj.matrix_world)
        obj.matrix_world = Matrix.Identity(4)
        flat_shade(obj)
        for material in obj.data.materials:
            if material and material.node_tree:
                matte(material)
    return weapons


def bounds(obj):
    points = [vertex.co for vertex in obj.data.vertices]
    low = Vector((min(p.x for p in points), min(p.y for p in points), min(p.z for p in points)))
    high = Vector((max(p.x for p in points), max(p.y for p in points), max(p.z for p in points)))
    return low, high


def sword_grip(sword):
    points = [vertex.co for vertex in sword.data.vertices]
    low, high = bounds(sword)
    slices = {}
    for point in points:
        key = round(point.z, 2)
        span = slices.setdefault(key, [point.x, point.x])
        span[0] = min(span[0], point.x)
        span[1] = max(span[1], point.x)
    guard_z = max(slices, key=lambda key: slices[key][1] - slices[key][0])
    guard_span = slices[guard_z]
    pommel_z = high.z if high.z - guard_z < guard_z - low.z else low.z
    grip_z = (guard_z + pommel_z) * 0.5
    blade_down = pommel_z > guard_z
    center = Vector(((guard_span[0] + guard_span[1]) * 0.5, (low.y + high.y) * 0.5, grip_z))
    print(f"SWORD guard_z={guard_z:.3f} pommel_z={pommel_z:.3f} grip={tuple(round(c, 3) for c in center)}")
    return center, blade_down


def rest_frame(armature, bone_name):
    bone = armature.data.bones[bone_name]
    matrix = armature.matrix_world @ bone.matrix_local
    head = armature.matrix_world @ bone.head_local
    tail = armature.matrix_world @ bone.tail_local
    return matrix.to_3x3().normalized(), head, tail


def posed_rotation(armature, bone_name, action):
    armature.animation_data.action = action
    first, last = action.frame_range
    bpy.context.scene.frame_set(int(first + (last - first) * 0.5))
    return (armature.matrix_world @ armature.pose.bones[bone_name].matrix).to_3x3().normalized()


def best_local_axis(posed, direction, excluded=None):
    candidates = [
        sign * axis
        for axis in (Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0)))
        for sign in (1.0, -1.0)
    ]
    if excluded is not None:
        candidates = [axis for axis in candidates if abs(axis.dot(excluded)) < 0.5]
    return max(candidates, key=lambda axis: (posed @ axis).dot(direction))


def place(obj, armature, bone_name, world_matrix):
    armature.data.pose_position = "REST"
    obj.parent = armature
    obj.parent_type = "BONE"
    obj.parent_bone = bone_name
    bpy.context.view_layer.update()
    obj.matrix_world = world_matrix
    bpy.context.view_layer.update()
    armature.data.pose_position = "POSE"


def frame_matrix(origin, x_axis, y_axis, z_axis, pivot):
    orientation = Matrix((x_axis, y_axis, z_axis)).transposed().to_4x4()
    return Matrix.Translation(origin) @ orientation @ Matrix.Translation(-pivot)


def hand_center(armature, bone_name):
    armature.data.pose_position = "REST"
    bpy.context.view_layer.update()
    points = []
    for body in (child for child in armature.children if child.type == "MESH"):
        group = body.vertex_groups.get(bone_name)
        if group is None:
            continue
        for vertex in body.data.vertices:
            if any(
                element.group == group.index and element.weight > HAND_WEIGHT_THRESHOLD
                for element in vertex.groups
            ):
                points.append(body.matrix_world @ vertex.co)
    armature.data.pose_position = "POSE"
    return sum(points, Vector()) / len(points)


def attach_sword(armature, sword, held_action):
    grip, blade_down = sword_grip(sword)
    posed = posed_rotation(armature, RIGHT_HAND, held_action)
    blade_local = best_local_axis(posed, WORLD_UP)
    rotation, head, tail = rest_frame(armature, RIGHT_HAND)
    blade = (rotation @ blade_local).normalized()
    fingers = (tail - head).normalized()
    z_axis = -blade if blade_down else blade
    x_axis = (fingers - z_axis * fingers.dot(z_axis)).normalized()
    y_axis = z_axis.cross(x_axis).normalized()
    palm = hand_center(armature, RIGHT_HAND)
    place(sword, armature, RIGHT_HAND, frame_matrix(palm, x_axis, y_axis, z_axis, grip))
    sword.name = "ShortSword"
    print(f"SWORD palm={tuple(round(c, 3) for c in palm)} blade_local={tuple(blade_local)}")


def attach_shield(armature, shield, held_action):
    low, high = bounds(shield)
    center = (low + high) * 0.5
    posed = posed_rotation(armature, LEFT_HAND, held_action)
    facing_local = best_local_axis(posed, WORLD_FORWARD)
    upright_local = best_local_axis(posed, WORLD_UP, facing_local)
    rotation, head, tail = rest_frame(armature, LEFT_HAND)
    facing = (rotation @ facing_local).normalized()
    upright = (rotation @ upright_local).normalized()
    y_axis = -facing
    z_axis = upright
    x_axis = y_axis.cross(z_axis).normalized()
    anchor = head + facing * SHIELD_FROM_WRIST
    place(shield, armature, LEFT_HAND, frame_matrix(anchor, x_axis, y_axis, z_axis, center))
    shield.name = "BrokenShield"
    print(f"SHIELD anchor={tuple(round(c, 3) for c in anchor)} facing_local={tuple(facing_local)} upright_local={tuple(upright_local)}")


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
        scene.frame_set(int(first + (last - first) * 0.5))
        for view, direction in views.items():
            offset = direction.normalized() * 6.0
            camera.location = target + offset
            camera.rotation_euler = (-offset).to_track_quat("-Z", "Y").to_euler()
            scene.render.filepath = str(preview_dir / f"{clip_name}_{view}.png")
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
    weapons = append_weapons((SWORD_MATERIAL, SHIELD_MATERIAL))
    attach_sword(armature, weapons[SWORD_MATERIAL], actions[BASE_CLIP])
    attach_shield(armature, weapons[SHIELD_MATERIAL], actions[BASE_CLIP])

    if preview_dir:
        render_previews(armature, actions, preview_dir)

    armature.animation_data.action = None
    for clip_name, _ in CLIPS:
        push_clip(armature, clip_name, actions[clip_name])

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
