import math
import os
import sys

import bpy
from mathutils import Vector

SOURCE_MESH_NAME = "BASE_Low Poly Man"
BODY_NAME = "thing_body"
RIG_NAME = "thing_rig"

CENTER_BONES = [
    ("hips", (0.0, -0.07, 1.40), (0.0, -0.08, 1.55), None),
    ("spine", (0.0, -0.08, 1.55), (0.0, -0.09, 1.72), "hips"),
    ("chest", (0.0, -0.09, 1.72), (0.0, -0.08, 1.95), "spine"),
    ("neck", (0.0, -0.08, 1.95), (0.0, -0.11, 2.08), "chest"),
    ("head", (0.0, -0.11, 2.08), (0.0, -0.11, 2.34), "neck"),
]

LEFT_BONES = [
    ("shoulder", (0.06, -0.07, 1.97), (0.29, -0.05, 1.99), "chest"),
    ("upper_arm", (0.29, -0.05, 1.99), (0.51, -0.04, 1.57), "shoulder"),
    ("forearm", (0.51, -0.04, 1.57), (0.71, -0.23, 1.14), "upper_arm"),
    ("hand", (0.71, -0.23, 1.14), (0.73, -0.26, 1.02), "forearm"),
    ("claw_inner", (0.64, -0.33, 1.01), (0.603, -0.395, 0.945), "hand"),
    ("claw_inner_tip", (0.603, -0.395, 0.945), (0.597, -0.44, 0.89), "claw_inner"),
    ("claw_middle", (0.70, -0.27, 1.03), (0.728, -0.28, 0.89), "hand"),
    ("claw_middle_tip", (0.728, -0.28, 0.89), (0.676, -0.327, 0.79), "claw_middle"),
    ("claw_ring", (0.79, -0.23, 0.98), (0.828, -0.226, 0.89), "hand"),
    ("claw_ring_tip", (0.828, -0.226, 0.89), (0.812, -0.212, 0.743), "claw_ring"),
    ("claw_outer", (0.81, -0.21, 0.99), (0.892, -0.207, 0.908), "hand"),
    ("claw_outer_tip", (0.892, -0.207, 0.908), (0.895, -0.196, 0.813), "claw_outer"),
    ("thigh", (0.15, -0.07, 1.40), (0.19, -0.10, 0.95), "hips"),
    ("shin", (0.19, -0.10, 0.95), (0.25, -0.04, 0.30), "thigh"),
    ("foot", (0.25, -0.04, 0.30), (0.28, -0.20, 0.07), "shin"),
    ("toe", (0.28, -0.20, 0.07), (0.30, -0.36, 0.04), "foot"),
]

LEFT_CONTROLS = [
    ("ik_hand", (0.71, -0.23, 1.14), (0.73, -0.26, 1.02)),
    ("pole_elbow", (0.51, 0.50, 1.57), (0.51, 0.60, 1.57)),
    ("ik_foot", (0.25, -0.04, 0.30), (0.28, -0.20, 0.07)),
    ("pole_knee", (0.19, -0.80, 0.95), (0.19, -0.90, 0.95)),
]

IK_CHAINS = [
    ("forearm", "hand", "ik_hand", "pole_elbow", math.radians(-90.0)),
    ("shin", "foot", "ik_foot", "pole_knee", math.radians(-90.0)),
]


def mirrored(point):
    return (-point[0], point[1], point[2])


def side_name(name, side):
    return f"{name}.{side}"


def relink_textures(blend_path):
    texture_dir = os.path.join(os.path.dirname(blend_path), "textures")
    for image in bpy.data.images:
        candidate = os.path.join(texture_dir, image.name)
        if os.path.exists(candidate):
            image.filepath = candidate


def remove_everything_but(mesh_object):
    for obj in list(bpy.data.objects):
        if obj is not mesh_object:
            bpy.data.objects.remove(obj, do_unlink=True)


def prepare_body():
    body = bpy.data.objects[SOURCE_MESH_NAME]
    remove_everything_but(body)
    body.name = BODY_NAME
    body.data.name = BODY_NAME
    bpy.context.view_layer.objects.active = body
    body.select_set(True)
    if bpy.context.object.mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    for modifier in list(body.modifiers):
        bpy.ops.object.modifier_apply(modifier=modifier.name)
    lowest = min(vertex.co.z for vertex in body.data.vertices)
    for vertex in body.data.vertices:
        vertex.co.z -= lowest
    return body


def add_bone(edit_bones, name, head, tail, parent, deform=True):
    bone = edit_bones.new(name)
    bone.head = Vector(head)
    bone.tail = Vector(tail)
    bone.use_deform = deform
    if parent:
        bone.parent = edit_bones[parent]
        bone.use_connect = (bone.parent.tail - bone.head).length < 1e-4
    return bone


def build_armature():
    armature = bpy.data.armatures.new(RIG_NAME)
    rig = bpy.data.objects.new(RIG_NAME, armature)
    bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    edit_bones = armature.edit_bones
    add_bone(edit_bones, "root", (0.0, 0.0, 0.0), (0.0, -0.3, 0.0), None, deform=False)
    for name, head, tail, parent in CENTER_BONES:
        add_bone(edit_bones, name, head, tail, parent or "root")
    for side, transform in (("L", lambda p: p), ("R", mirrored)):
        for name, head, tail, parent in LEFT_BONES:
            parent_name = parent if parent in {"chest", "hips"} else side_name(parent, side)
            add_bone(edit_bones, side_name(name, side), transform(head), transform(tail), parent_name)
        for name, head, tail in LEFT_CONTROLS:
            add_bone(edit_bones, side_name(name, side), transform(head), transform(tail), "root", deform=False)
    for bone in edit_bones:
        bone.roll = 0.0
    bpy.ops.object.mode_set(mode="POSE")
    for side in ("L", "R"):
        for chain_end, end_effector, target, pole, pole_angle in IK_CHAINS:
            constraint = rig.pose.bones[side_name(chain_end, side)].constraints.new("IK")
            constraint.target = rig
            constraint.subtarget = side_name(target, side)
            constraint.pole_target = rig
            constraint.pole_subtarget = side_name(pole, side)
            constraint.pole_angle = pole_angle
            constraint.chain_count = 2
            orientation = rig.pose.bones[side_name(end_effector, side)].constraints.new("COPY_ROTATION")
            orientation.target = rig
            orientation.subtarget = side_name(target, side)
    bpy.ops.object.mode_set(mode="OBJECT")
    return rig


def bind(body, rig):
    bpy.ops.object.select_all(action="DESELECT")
    body.select_set(True)
    rig.select_set(True)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.parent_set(type="ARMATURE_AUTO")
    unweighted = [vertex.index for vertex in body.data.vertices if not any(group.weight > 0.0 for group in vertex.groups)]
    print(f"vertices without weight: {len(unweighted)} of {len(body.data.vertices)}")
    return unweighted


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_path = os.path.abspath(arguments[0])
    relink_textures(bpy.data.filepath)
    body = prepare_body()
    rig = build_armature()
    bind(body, rig)
    bpy.ops.file.make_paths_relative()
    bpy.ops.wm.save_as_mainfile(filepath=output_path, relative_remap=True)
    print(f"saved {output_path}")


main()
