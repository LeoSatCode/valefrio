import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure_arm_spread import check_arm_spread

GROUND_TOLERANCE_SHARE = 0.012
STRETCH_WARNING = 3.0
STRETCH_GAP_SHARE = 0.01
SQUASH_WARNING = 0.3
FINGER_CURL_WARNING_DEGREES = 60.0
ANKLE_HEIGHT_WARNING_SHARE = 0.09
LOOP_JUMP_DEGREES = 5.0
LOOP_STEP_FACTOR = 2.0
SAMPLES_PER_CLIP = 24
WORST_EDGES_SHOWN = 4
SIDES = ("Left", "Right")
FOOT_SUFFIXES = ("Foot", "ToeBase")
SKIPPED_FINGERS = ("Thumb",)


class Report:
    def __init__(self):
        self.failures = 0
        self.warnings = 0

    def line(self, level, topic, message):
        if level == "FAIL":
            self.failures += 1
        elif level == "WARN":
            self.warnings += 1
        print(f"CHECK {level} {topic}: {message}")


def parse_arguments():
    arguments = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    if not arguments:
        raise SystemExit("usage: check_rigged_model.py -- <model.glb> [--previews DIR] [--clips a,b]")
    options = {"model": Path(arguments[0]).resolve(), "previews": None, "clips": None}
    index = 1
    while index < len(arguments):
        if arguments[index] == "--previews":
            options["previews"] = Path(arguments[index + 1]).resolve()
        elif arguments[index] == "--clips":
            options["clips"] = arguments[index + 1].split(",")
        index += 2
    return options


def load_model(path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path))
    armature = next(obj for obj in bpy.data.objects if obj.type == "ARMATURE")
    skinned = [
        obj for obj in bpy.data.objects
        if obj.type == "MESH" and any(mod.type == "ARMATURE" for mod in obj.modifiers)
    ]
    attached = [
        obj for obj in bpy.data.objects
        if obj.type == "MESH" and obj.parent == armature and obj.parent_type == "BONE"
    ]
    if armature.animation_data is None:
        armature.animation_data_create()
    return armature, skinned, attached


def clip_actions(armature, wanted):
    actions = {}
    for action in bpy.data.actions:
        if getattr(action, "id_root", "OBJECT") not in ("OBJECT", None):
            continue
        if wanted and action.name not in wanted:
            continue
        actions[action.name] = action
    return actions


def bone_ending(armature, suffix):
    return next((bone for bone in armature.pose.bones if bone.name.endswith(suffix)), None)


def short(name):
    return name.split(":")[-1]


def evaluated_points(obj):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    evaluated = obj.evaluated_get(depsgraph)
    mesh = evaluated.to_mesh()
    points = [evaluated.matrix_world @ vertex.co for vertex in mesh.vertices]
    evaluated.to_mesh_clear()
    return points


def all_points(skinned):
    return {obj.name: evaluated_points(obj) for obj in skinned}


def held_points(armature, attached):
    points = {}
    importer_offset = armature.matrix_world.to_scale().y
    for obj in attached:
        bone = armature.pose.bones[obj.parent_bone]
        along = Matrix.Translation(Vector((0.0, bone.bone.length * importer_offset, 0.0)))
        placement = armature.matrix_world @ bone.matrix @ along @ obj.matrix_basis
        points[obj.name] = [placement @ vertex.co for vertex in obj.data.vertices]
    return points


def set_rest(armature, rest):
    armature.data.pose_position = "REST" if rest else "POSE"
    bpy.context.view_layer.update()


def dominant_groups(obj, vertex_index, count=2):
    names = {group.index: group.name for group in obj.vertex_groups}
    weights = sorted(
        ((names[slot.group], slot.weight) for slot in obj.data.vertices[vertex_index].groups),
        key=lambda pair: -pair[1],
    )
    return ", ".join(f"{short(name)} {weight:.2f}" for name, weight in weights[:count] if weight > 0.01)


def sampled_frames(action):
    first, last = (int(round(frame)) for frame in action.frame_range)
    step = max(1, (last - first) // SAMPLES_PER_CLIP)
    frames = list(range(first, last + 1, step))
    if frames[-1] != last:
        frames.append(last)
    return frames


def check_weights(skinned, report):
    for obj in skinned:
        unweighted = sum(
            1 for vertex in obj.data.vertices if sum(slot.weight for slot in vertex.groups) < 0.01
        )
        level = "FAIL" if unweighted else "PASS"
        report.line(level, "weights", f"{obj.name} has {unweighted} unweighted vertices of {len(obj.data.vertices)}")


def model_height(rest_points):
    heights = [point.z for points in rest_points.values() for point in points]
    return min(heights), max(heights)


def check_ankles(armature, skinned, rest_points, height, report):
    for side in SIDES:
        foot = bone_ending(armature, f"{side}Foot")
        if foot is None:
            return
        ankle = (armature.matrix_world @ foot.bone.head_local).z
        lowest = None
        for obj in skinned:
            names = {group.index: group.name for group in obj.vertex_groups}
            for index, vertex in enumerate(obj.data.vertices):
                if not vertex.groups:
                    continue
                top = max(vertex.groups, key=lambda slot: slot.weight)
                if names[top.group].endswith(tuple(f"{side}{suffix}" for suffix in FOOT_SUFFIXES)):
                    z = rest_points[obj.name][index].z
                    lowest = z if lowest is None else min(lowest, z)
        if lowest is None:
            report.line("WARN", "ankles", f"{side} foot bone has no vertices bound to it")
            continue
        share = (ankle - lowest) / height
        level = "WARN" if share > ANKLE_HEIGHT_WARNING_SHARE else "PASS"
        report.line(level, "ankles", f"{side} ankle {ankle - lowest:.3f} m above the sole ({share:.1%} of the height)")


def edge_ratios(skinned, rest_points, pose_points):
    ratios = []
    for obj in skinned:
        rest = rest_points[obj.name]
        pose = pose_points[obj.name]
        for edge in obj.data.edges:
            a, b = edge.vertices
            before = (rest[a] - rest[b]).length
            if before < 1e-4:
                continue
            after = (pose[a] - pose[b]).length
            ratios.append((after / before, after - before, obj, a, b, pose[a]))
    return ratios


def finger_chains(armature, side):
    hand = bone_ending(armature, f"{side}Hand")
    if hand is None:
        return hand, {}
    chains = {}
    for child in hand.bone.children_recursive:
        finger = short(child.name).replace(f"{side}Hand", "").rstrip("0123456789")
        if not finger or finger in SKIPPED_FINGERS or not child.use_deform:
            continue
        chains.setdefault(finger, []).append(child)
    return hand, {
        finger: armature.pose.bones[max(bones, key=lambda bone: len(bone.parent_recursive)).name]
        for finger, bones in chains.items()
    }


def bend_degrees(armature, hand, tip, rest):
    if rest:
        hand_axis = hand.bone.matrix_local.to_3x3().col[1]
        tip_axis = tip.bone.matrix_local.to_3x3().col[1]
    else:
        hand_axis = hand.matrix.to_3x3().col[1]
        tip_axis = tip.matrix.to_3x3().col[1]
    return math.degrees(hand_axis.angle(tip_axis))


def deforming_tips(armature, skinned):
    bound = {group.name for obj in skinned for group in obj.vertex_groups}
    tips = []
    for side in SIDES:
        hand, chains = finger_chains(armature, side)
        for finger, tip in chains.items():
            while tip.name not in bound and tip.parent is not None and tip.parent != hand:
                tip = tip.parent
            if tip.name in bound:
                tips.append((side, finger, hand, tip))
    return tips


def rotation_gap(armature, first_pose, last_pose):
    worst, worst_bone = 0.0, None
    for name, rotation in first_pose.items():
        gap = math.degrees(rotation.rotation_difference(last_pose[name]).angle)
        gap = min(gap, 360.0 - gap)
        if gap > worst:
            worst, worst_bone = gap, name
    return worst, worst_bone


def pose_rotations(armature):
    return {bone.name: bone.matrix.to_quaternion() for bone in armature.pose.bones}


def check_clip(name, action, armature, skinned, attached, rest_points, tips, height, report):
    armature.animation_data.action = action
    frames = sampled_frames(action)
    lowest = (math.inf, None, None, None)
    stretched = {}
    squashed = 0
    curls = {}
    poses = {}
    for frame in frames:
        bpy.context.scene.frame_set(frame)
        pose_points = all_points(skinned)
        for obj_name, points in {**pose_points, **held_points(armature, attached)}.items():
            for index, point in enumerate(points):
                if point.z < lowest[0]:
                    lowest = (point.z, frame, (obj_name, index), point.copy())
        for ratio, growth, obj, a, b, where in edge_ratios(skinned, rest_points, pose_points):
            if ratio > STRETCH_WARNING and growth > STRETCH_GAP_SHARE * height:
                key = (obj.name, a, b)
                if key not in stretched or stretched[key][0] < ratio:
                    stretched[key] = (ratio, growth, frame, obj, a, b, where)
            elif ratio < SQUASH_WARNING:
                squashed += 1
        for side, finger, hand, tip in tips:
            curl = bend_degrees(armature, hand, tip, False) - bend_degrees(armature, hand, tip, True)
            key = f"{side} {finger}"
            if key not in curls or curls[key][0] < curl:
                curls[key] = (curl, frame)
        if frame in (frames[0], frames[-1]):
            poses[frame] = pose_rotations(armature)
    bpy.context.scene.frame_set(frames[-1] - 1)
    before_last = pose_rotations(armature)

    ground_z, ground_frame, (obj_name, index), ground_point = lowest
    obj = next(obj for obj in skinned + attached if obj.name == obj_name)
    where = f"{obj.name} held by {short(obj.parent_bone)}" if obj in attached else dominant_groups(obj, index)
    level = "FAIL" if ground_z < -GROUND_TOLERANCE_SHARE * height else "PASS"
    report.line(level, f"ground {name}", f"lowest vertex {ground_z:+.3f} m at frame {ground_frame} ({where})")

    if stretched:
        worst = sorted(stretched.values(), key=lambda entry: -entry[0])
        report.line("WARN", f"stretch {name}",
                    f"{len(worst)} edges grow over {STRETCH_WARNING:.0f}x their rest length and open a gap, "
                    f"worst {worst[0][0]:.2f}x")
        for ratio, growth, frame, obj, a, b, where in worst[:WORST_EDGES_SHOWN]:
            print(f"CHECK        {obj.name} {ratio:.2f}x (+{growth:.3f} m) frame {frame} at ({where.x:+.2f}, {where.y:+.2f}, {where.z:+.2f}) "
                  f"[{dominant_groups(obj, a)}] - [{dominant_groups(obj, b)}]")
    else:
        report.line("PASS", f"stretch {name}", f"no edge grows over {STRETCH_WARNING:.0f}x into a gap")
    if squashed:
        print(f"CHECK INFO squash {name}: {squashed} edge samples shrink under {SQUASH_WARNING:.0%} of their rest length")

    for key, (curl, frame) in sorted(curls.items()):
        level = "WARN" if curl > FINGER_CURL_WARNING_DEGREES else "PASS"
        report.line(level, f"fingers {name}", f"{key} bends {curl:.0f} degrees past the rest pose at frame {frame}")

    gap, bone = rotation_gap(armature, poses[frames[0]], poses[frames[-1]])
    step, _ = rotation_gap(armature, before_last, poses[frames[-1]])
    jumps = gap > max(LOOP_JUMP_DEGREES, step * LOOP_STEP_FACTOR)
    print(f"CHECK INFO loop {name}: first and last frames differ by {gap:.1f} degrees, "
          f"one frame of motion is {step:.1f}"
          f"{f'; a looping clip would jump ({short(bone)})' if jumps else ''}")
    armature.animation_data.action = None
    curl_frame = max(curls.values(), key=lambda entry: entry[0])[1] if curls else frames[0]
    return ground_frame, ground_point, curl_frame


def check_arms(armature, actions, report):
    needed = ("LeftArm", "RightArm", "LeftForeArm", "RightForeArm", "Neck", "Spine")
    if not all(bone_ending(armature, suffix) for suffix in needed):
        print("CHECK INFO arms: no humanoid arm chain, skipped")
        return
    failed = check_arm_spread(armature, actions)
    report.line("FAIL" if failed else "PASS", "arms", f"elbows inside the torso in {failed}" if failed else "elbows clear of the torso")


def preview_camera(scene):
    camera = bpy.data.objects.new("CheckCamera", bpy.data.cameras.new("CheckCamera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    return camera


def shoot(scene, camera, path, location, target, size):
    scene.render.resolution_x, scene.render.resolution_y = size
    camera.location = location
    camera.rotation_euler = (target - location).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def render_previews(directory, stem, name, action, armature, height, ground, curl_frame):
    directory.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    camera = preview_camera(scene)
    bpy.ops.mesh.primitive_plane_add(size=max(3.0, height * 2.0))
    floor = bpy.context.active_object
    armature.animation_data.action = action
    first, last = (int(round(frame)) for frame in action.frame_range)
    distance = height * 1.9
    middle = Vector((0.0, 0.0, height * 0.52))
    prefix = f"{stem}_{name}"
    for frame in sorted({first, (first + last) // 2}):
        scene.frame_set(frame)
        for view, offset in (("front", (0, -1, 0)), ("side", (1, 0, 0)), ("back", (0, 1, 0))):
            location = middle + Vector(offset) * distance + Vector((0, 0, height * 0.08))
            shoot(scene, camera, directory / f"{prefix}_{view}_{frame}.png", location, middle, (600, 800))
    scene.frame_set(curl_frame)
    for side in SIDES:
        hand = bone_ending(armature, f"{side}Hand")
        if hand is None:
            continue
        palm = armature.matrix_world @ hand.tail
        outward = 1.0 if palm.x > 0 else -1.0
        close = height * 0.38
        shoot(scene, camera, directory / f"{prefix}_hand_{side.lower()}_front_{curl_frame}.png",
              palm + Vector((0, -close, 0.03)), palm, (600, 600))
        shoot(scene, camera, directory / f"{prefix}_hand_{side.lower()}_outside_{curl_frame}.png",
              palm + Vector((outward * close, -close * 0.2, 0.03)), palm, (600, 600))
    ground_frame, ground_point = ground
    scene.frame_set(ground_frame)
    low = Vector((ground_point.x, ground_point.y, height * 0.1))
    for view, offset in (("front", (0.2, -1.2, 0.08)), ("side", (1.2, -0.15, 0.08))):
        shoot(scene, camera, directory / f"{prefix}_ground_{view}_{ground_frame}.png",
              low + Vector(offset) * height, low, (800, 500))
    armature.animation_data.action = None
    bpy.data.objects.remove(floor, do_unlink=True)
    bpy.data.objects.remove(camera, do_unlink=True)


def main():
    options = parse_arguments()
    report = Report()
    armature, skinned, attached = load_model(options["model"])
    actions = clip_actions(armature, options["clips"])
    print(f"CHECK INFO model {options['model'].name}: {len(skinned)} skinned meshes, "
          f"{len(armature.pose.bones)} bones, held meshes {[obj.name for obj in attached]}, clips {list(actions)}")
    if not skinned or not actions:
        raise SystemExit("no skinned mesh or no clip to check")

    set_rest(armature, True)
    rest_points = all_points(skinned)
    set_rest(armature, False)
    bottom, top = model_height(rest_points)
    height = top - bottom
    print(f"CHECK INFO height {height:.3f} m, rest pose lowest vertex {bottom:+.3f} m")

    check_weights(skinned, report)
    check_ankles(armature, skinned, rest_points, height, report)
    tips = deforming_tips(armature, skinned)
    if not tips:
        print("CHECK INFO fingers: no deforming finger bones, skipped")
    for name, action in actions.items():
        ground_frame, ground_point, curl_frame = check_clip(
            name, action, armature, skinned, attached, rest_points, tips, height, report
        )
        if options["previews"]:
            render_previews(options["previews"], options["model"].stem, name, action, armature,
                            height, (ground_frame, ground_point), curl_frame)
    check_arms(armature, actions, report)
    print(f"MODEL SUMMARY {options['model'].name}: {report.failures} fail, {report.warnings} warn")
    sys.exit(1 if report.failures else 0)


if __name__ == "__main__":
    main()
