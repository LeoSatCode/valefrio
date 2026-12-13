import sys

import bpy

glb_path = sys.argv[sys.argv.index("--") + 1]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=glb_path)

armature = next(obj for obj in bpy.data.objects if obj.type == "ARMATURE")
scene = bpy.context.scene
fps = scene.render.fps / scene.render.fps_base
print("FPS", fps)
print("BONES", [bone.name for bone in armature.pose.bones if any(k in bone.name for k in ("Hand", "Foot", "Toe"))])


def bone_world(name):
    bone = armature.pose.bones[name]
    return armature.matrix_world @ bone.head


def find(fragment):
    return next(b.name for b in armature.pose.bones if b.name.endswith(fragment))


right_hand = find("RightHand")
left_foot = find("LeftFoot")
right_foot = find("RightFoot")

if armature.animation_data is None:
    armature.animation_data_create()

for action in bpy.data.actions:
    armature.animation_data.action = action
    if hasattr(armature.animation_data, "action_slot") and action.slots:
        armature.animation_data.action_slot = action.slots[0]
    start, end = (int(v) for v in action.frame_range)
    rows = []
    for frame in range(start, end + 1):
        scene.frame_set(frame)
        rows.append((frame, bone_world(right_hand).copy(), bone_world(left_foot).z, bone_world(right_foot).z))
    print(f"ACTION {action.name} frames {start}-{end}")
    if "attack" in action.name:
        speeds = []
        for (f0, h0, _, _), (f1, h1, _, _) in zip(rows, rows[1:]):
            speeds.append((f1, (h1 - h0).length * fps))
        for frame, speed in speeds:
            print(f"  hand_speed {frame} {speed:.2f}")
    if any(gait in action.name for gait in ("walk", "run", "strafe")):
        for frame, _, lz, rz in rows:
            print(f"  feet {frame} L={lz:.3f} R={rz:.3f}")
        for side, column in (("L", 2), ("R", 3)):
            heights = [row[column] for row in rows]
            floor = min(heights)
            landings = [
                rows[index][0]
                for index in range(1, len(rows))
                if heights[index] <= floor + 0.01 < heights[index - 1]
            ]
            print(f"  CONTACT {action.name} {side} {landings}")
