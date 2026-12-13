import sys

import bpy

SIDES = (("Left", 1.0), ("Right", -1.0))
INSIDE_SPREAD = 0.9
INSIDE_DEPTH = 0.6
DEEP_SPREAD = 0.5
TABLE_COLUMNS = 8


def find_bone(armature, suffix):
    return armature.pose.bones[next(bone.name for bone in armature.pose.bones if bone.name.endswith(suffix))]


def elbow_placements(armature):
    left = find_bone(armature, "LeftArm").head
    right = find_bone(armature, "RightArm").head
    middle = (left + right) / 2.0
    half_width = (left - right).length / 2.0
    across = (left - right).normalized()
    up = (find_bone(armature, "Neck").head - find_bone(armature, "Spine").head).normalized()
    forward = up.cross(across).normalized()
    placements = {}
    for side, sign in SIDES:
        offset = find_bone(armature, f"{side}ForeArm").head - middle
        placements[side] = (sign * offset.dot(across) / half_width, offset.dot(forward) / half_width)
    return placements


def inside_torso(placement):
    spread, depth = placement
    return spread < INSIDE_SPREAD and abs(depth) < INSIDE_DEPTH


def deep_in_torso(placement):
    spread, depth = placement
    return spread < DEEP_SPREAD and abs(depth) < INSIDE_DEPTH


def sample_action(armature, action):
    armature.animation_data.action = action
    first, last = (int(frame) for frame in action.frame_range)
    frames = {}
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        frames[frame] = elbow_placements(armature)
    armature.animation_data.action = None
    return first, last, frames


def problems_in(first, last, frames):
    problems = []
    for side, _ in SIDES:
        for edge in (first, last):
            if inside_torso(frames[edge][side]):
                spread, depth = frames[edge][side]
                problems.append(f"{side} elbow inside the torso at edge frame {edge} (spread {spread:.2f}, depth {depth:+.2f})")
        deep = [frame for frame in frames if deep_in_torso(frames[frame][side])]
        if deep:
            problems.append(f"{side} elbow deep in the torso on frames {deep[0]}-{deep[-1]}")
    return problems


def check_arm_spread(armature, actions):
    failed = []
    for name, action in actions.items():
        first, last, frames = sample_action(armature, action)
        problems = problems_in(first, last, frames)
        step = max(1, (last - first) // TABLE_COLUMNS)
        samples = " ".join(
            f"{frame}:{frames[frame]['Left'][0]:.2f}/{frames[frame]['Right'][0]:.2f}"
            for frame in range(first, last + 1, step)
        )
        print(f"ARMS {'FAIL' if problems else 'OK'} {name} | {samples}")
        for problem in problems:
            print(f"ARMS   {name}: {problem}")
        if problems:
            failed.append(name)
    print(f"ARMS SUMMARY {len(actions) - len(failed)} ok, {len(failed)} fail {failed}")
    return failed


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=arguments[0])
    armature = next(obj for obj in bpy.data.objects if obj.type == "ARMATURE")
    if armature.animation_data is None:
        armature.animation_data_create()
    wanted = set(arguments[1:])
    actions = {action.name: action for action in bpy.data.actions if not wanted or action.name in wanted}
    if check_arm_spread(armature, actions):
        sys.exit(1)


if __name__ == "__main__":
    main()
