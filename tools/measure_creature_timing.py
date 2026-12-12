import sys

import bpy

RIG_NAME = "thing_rig"
DEFAULT_ACTIONS = ("crawl", "dash")
LIMB_BONES = ("hand.L", "hand.R", "foot.L", "foot.R")
CONTACT_MARGIN = 0.03


def requested_actions():
    if "--" not in sys.argv:
        return DEFAULT_ACTIONS
    return tuple(sys.argv[sys.argv.index("--") + 1:]) or DEFAULT_ACTIONS


def limb_heights(rig, action):
    rig.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    heights = {bone: [] for bone in LIMB_BONES}
    for frame in range(first, last):
        bpy.context.scene.frame_set(frame)
        for bone in LIMB_BONES:
            heights[bone].append((rig.matrix_world @ rig.pose.bones[bone].head).z)
    return first, heights


def touchdown_frames(first, heights):
    floor = min(heights)
    grounded = [height < floor + CONTACT_MARGIN for height in heights]
    count = len(grounded)
    return [first + index for index in range(count) if grounded[index] and not grounded[index - 1]]


def main():
    rig = bpy.data.objects[RIG_NAME]
    if rig.animation_data is None:
        rig.animation_data_create()
    for name in requested_actions():
        action = bpy.data.actions[name]
        first, heights = limb_heights(rig, action)
        frames = {bone: touchdown_frames(first, track) for bone, track in heights.items()}
        summary = ", ".join(f"{bone} {track}" for bone, track in frames.items())
        print(f"{name} ({len(heights[LIMB_BONES[0]])} frames, starts at {first}): {summary}")


main()
