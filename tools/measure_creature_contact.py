import sys

import bpy

RIG_NAME = "thing_rig"
BODY_NAME = "thing_body"
DEFAULT_ACTIONS = ("lurk_idle", "crawl", "crawl_left", "crawl_right", "dash")
HAND_MARKERS = ("claw", "hand")
FOOT_MARKERS = ("foot", "toe")


def requested_actions():
    if "--" not in sys.argv:
        return DEFAULT_ACTIONS
    names = sys.argv[sys.argv.index("--") + 1:]
    return tuple(names) or DEFAULT_ACTIONS


def limb_of(vertex, group_names):
    strongest = max(vertex.groups, key=lambda group: group.weight, default=None)
    name = group_names[strongest.group] if strongest else ""
    if any(marker in name for marker in HAND_MARKERS):
        return "hands"
    if any(marker in name for marker in FOOT_MARKERS):
        return "feet"
    return "body"


def lowest_points(body, rig, action):
    rig.animation_data.action = action
    group_names = {group.index: group.name for group in body.vertex_groups}
    limbs = [limb_of(vertex, group_names) for vertex in body.data.vertices]
    lowest = {"hands": float("inf"), "feet": float("inf"), "body": float("inf")}
    first, last = (int(frame) for frame in action.frame_range)
    for frame in range(first, last):
        bpy.context.scene.frame_set(frame)
        evaluated = body.evaluated_get(bpy.context.evaluated_depsgraph_get())
        mesh = evaluated.to_mesh()
        for vertex, limb in zip(mesh.vertices, limbs):
            height = (body.matrix_world @ vertex.co).z
            lowest[limb] = min(lowest[limb], height)
        evaluated.to_mesh_clear()
    return lowest


def main():
    body = bpy.data.objects[BODY_NAME]
    rig = bpy.data.objects[RIG_NAME]
    if rig.animation_data is None:
        rig.animation_data_create()
    for name in requested_actions():
        lowest = lowest_points(body, rig, bpy.data.actions[name])
        summary = ", ".join(f"{limb} {height:+.3f} m" for limb, height in lowest.items())
        print(f"{name}: {summary}")


main()
