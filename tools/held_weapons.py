from pathlib import Path

import bpy
from mathutils import Matrix, Vector

DESERTER_BLEND = Path("Models/deserter/deserter.blend").resolve()
RIGHT_HAND = "mixamorig:RightHand"
LEFT_HAND = "mixamorig:LeftHand"
SWORD_MATERIAL = "Mat_ShortSword"
SHIELD_MATERIAL = "Mat_Shield_Front"
HAND_WEIGHT_THRESHOLD = 0.5
SHIELD_FROM_WRIST = 0.06
WORLD_FORWARD = Vector((0.0, -1.0, 0.0))
WORLD_UP = Vector((0.0, 0.0, 1.0))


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


def append_weapons(material_names, scale=1.0):
    with bpy.data.libraries.load(str(DESERTER_BLEND)) as (source, target):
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
            image.filepath = str(DESERTER_BLEND.parent / image.filepath[2:])
            image.reload()
    for obj in weapons.values():
        obj.data = obj.data.copy()
        obj.data.transform(Matrix.Scale(scale, 4) @ obj.matrix_world)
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


def hand_center(armature, bone_name, grip_along=0.5):
    armature.data.pose_position = "REST"
    bpy.context.view_layer.update()
    _, wrist, knuckles = rest_frame(armature, bone_name)
    toward_fingers = (knuckles - wrist).normalized()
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
                point = body.matrix_world @ vertex.co
                if (point - wrist).dot(toward_fingers) >= 0.0:
                    points.append(point)
    armature.data.pose_position = "POSE"
    mean = sum(points, Vector()) / len(points)
    reach = [(point - wrist).dot(toward_fingers) for point in points]
    grip_reach = min(reach) + (max(reach) - min(reach)) * grip_along
    return mean + toward_fingers * (grip_reach - (mean - wrist).dot(toward_fingers))


def attach_sword(armature, sword, held_action, grip_along=0.5):
    grip, blade_down = sword_grip(sword)
    posed = posed_rotation(armature, RIGHT_HAND, held_action)
    blade_local = best_local_axis(posed, WORLD_UP)
    rotation, head, tail = rest_frame(armature, RIGHT_HAND)
    blade = (rotation @ blade_local).normalized()
    fingers = (tail - head).normalized()
    z_axis = -blade if blade_down else blade
    x_axis = (fingers - z_axis * fingers.dot(z_axis)).normalized()
    y_axis = z_axis.cross(x_axis).normalized()
    palm = hand_center(armature, RIGHT_HAND, grip_along)
    place(sword, armature, RIGHT_HAND, frame_matrix(palm, x_axis, y_axis, z_axis, grip))
    sword.name = "ShortSword"
    print(f"SWORD palm={tuple(round(c, 3) for c in palm)} blade_local={tuple(blade_local)}")


def attach_shield(armature, shield, held_action, scale=1.0):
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
    anchor = head + facing * SHIELD_FROM_WRIST * scale
    place(shield, armature, LEFT_HAND, frame_matrix(anchor, x_axis, y_axis, z_axis, center))
    shield.name = "BrokenShield"
    print(f"SHIELD anchor={tuple(round(c, 3) for c in anchor)} facing_local={tuple(facing_local)} upright_local={tuple(upright_local)}")
