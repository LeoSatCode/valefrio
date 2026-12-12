import math
import os
import sys

import bpy
from mathutils import Matrix, Vector

RIG_NAME = "thing_rig"
FRAMES_PER_SECOND = 24
LURK_IDLE_FRAMES = 96
CRAWL_FRAMES = 40
CRAWL_STRIDE = 0.6
CRAWL_DUTY = 0.75
CRAWL_HAND_LIFT = 0.14
CRAWL_FOOT_LIFT = 0.10
CRAWL_HAND_DROP = 0.032
SIDESTEP_STRIDE = 0.4

SIDES = ("L", "R")
CLAWS = ("claw_inner", "claw_middle", "claw_ring", "claw_outer")

CROUCH_HIPS_OFFSET = (0.0, -0.6, 0.15)
CROUCH_ROTATIONS = {
    "hips": (35.0, 0.0, 0.0),
    "spine": (20.0, 0.0, 0.0),
    "chest": (20.0, 0.0, 0.0),
    "neck": (-40.0, 0.0, 0.0),
    "head": (-35.0, 0.0, 0.0),
}
CROUCH_CLAW_CURL = 10.0
CROUCH_CLAW_TIP_CURL = 20.0
CROUCH_HAND_TARGET = (0.45, -0.75, 0.196)
CROUCH_HAND_PITCH = -85.0
REST_ANKLE = (0.25, -0.04, 0.30)


def mirrored_x(point, side):
    return (point[0] if side == "L" else -point[0], point[1], point[2])


def wave(frame, period, phase=0.0):
    return math.sin(2.0 * math.pi * (frame / period + phase))


def pulse(frame, start, rise, hold, fall):
    if frame < start or frame > start + rise + hold + fall:
        return 0.0
    if frame < start + rise:
        return smoothstep((frame - start) / rise)
    if frame < start + rise + hold:
        return 1.0
    return 1.0 - smoothstep((frame - start - rise - hold) / fall)


def smoothstep(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


class PoseWriter:
    def __init__(self, rig):
        self.rig = rig
        self.bones = rig.pose.bones
        for bone in self.bones:
            bone.rotation_mode = "XYZ"

    def reset(self):
        for bone in self.bones:
            bone.location = (0.0, 0.0, 0.0)
            bone.rotation_euler = (0.0, 0.0, 0.0)
            bone.scale = (1.0, 1.0, 1.0)

    def rotate(self, name, degrees):
        bone = self.bones[name]
        bone.rotation_euler = [math.radians(value) for value in degrees]

    def offset(self, name, location):
        self.bones[name].location = location

    def place(self, name, world_point, pitch_degrees=0.0):
        bpy.context.view_layer.update()
        bone = self.bones[name]
        rest_rotation = bone.bone.matrix_local.to_3x3().to_4x4()
        pitch = Matrix.Rotation(math.radians(pitch_degrees), 4, "X")
        bone.matrix = Matrix.Translation(Vector(world_point)) @ pitch @ rest_rotation

    def key_all(self, frame):
        for bone in self.bones:
            bone.keyframe_insert("location", frame=frame)
            bone.keyframe_insert("rotation_euler", frame=frame)


def lurk_idle_pose(writer, frame):
    breath = wave(frame, LURK_IDLE_FRAMES / 2)
    sway = wave(frame, LURK_IDLE_FRAMES)
    head_twitch = pulse(frame, 58, 2, 10, 14)
    claw_twitch = pulse(frame, 24, 2, 4, 10)

    hips_x, hips_y, hips_z = CROUCH_HIPS_OFFSET
    writer.offset("hips", (hips_x + 0.04 * sway, hips_y + 0.02 * breath, hips_z))
    for name, (x, y, z) in CROUCH_ROTATIONS.items():
        writer.rotate(name, (x, y, z))
    writer.rotate("hips", (35.0, -2.0 * sway, 0.0))
    writer.rotate("spine", (20.0 + 2.5 * breath, 0.0, 0.0))
    writer.rotate("chest", (20.0 + 5.0 * breath, 4.0 * sway, 0.0))
    writer.rotate("neck", (-40.0 - 1.5 * breath, 0.0, 0.0))
    head_tilt = 12.0 * wave(frame, LURK_IDLE_FRAMES, 0.25)
    writer.rotate("head", (-35.0 - 8.0 * head_twitch, 28.0 * head_twitch, head_tilt + 20.0 * head_twitch))

    for side in SIDES:
        writer.place(f"ik_hand.{side}", mirrored_x(CROUCH_HAND_TARGET, side), CROUCH_HAND_PITCH)
        for index, claw in enumerate(CLAWS):
            flex = 6.0 * wave(frame, LURK_IDLE_FRAMES / 2, index * 0.15 + (0.5 if side == "R" else 0.0))
            twitch = -25.0 * claw_twitch if side == "L" else 0.0
            writer.rotate(f"{claw}.{side}", (CROUCH_CLAW_CURL + flex + twitch, 0.0, 0.0))
            writer.rotate(f"{claw}_tip.{side}", (CROUCH_CLAW_TIP_CURL + flex + twitch, 0.0, 0.0))


def limb_step(phase):
    if phase < CRAWL_DUTY:
        return 0.5 - phase / CRAWL_DUTY, 0.0, 0.0
    swing = (phase - CRAWL_DUTY) / (1.0 - CRAWL_DUTY)
    return -0.5 + smoothstep(swing), math.sin(math.pi * swing), swing


def quadruped_step(writer, frame, direction, phases, stride):
    cycle = frame / CRAWL_FRAMES
    bob = math.cos(4.0 * math.pi * cycle)
    sway = math.sin(2.0 * math.pi * cycle)
    lateral = direction[0]

    hips_x, hips_y, hips_z = CROUCH_HIPS_OFFSET
    writer.offset("hips", (hips_x + 0.035 * sway + 0.03 * lateral, hips_y + 0.025 * bob, hips_z))
    writer.rotate("hips", (35.0, -4.0 * sway - 6.0 * lateral, 3.0 * sway))
    writer.rotate("spine", (20.0 + 1.5 * bob, 3.0 * sway + 3.0 * lateral, 0.0))
    writer.rotate("chest", (20.0 + 2.0 * bob, -7.0 * sway + 3.0 * lateral, -3.0 * sway))
    writer.rotate("neck", (-40.0 - 2.0 * bob, 4.0 * sway, 0.0))
    writer.rotate("head", (-35.0 - 1.5 * bob, 5.0 * sway, 2.0 * sway))

    for side in SIDES:
        reach, lift, swing = limb_step((cycle - phases[("hand", side)]) % 1.0)
        hand_x, hand_y, hand_z = mirrored_x(CROUCH_HAND_TARGET, side)
        writer.place(
            f"ik_hand.{side}",
            (
                hand_x + reach * stride * direction[0],
                hand_y + reach * stride * direction[1],
                hand_z - CRAWL_HAND_DROP + lift * CRAWL_HAND_LIFT,
            ),
            CROUCH_HAND_PITCH - 25.0 * lift,
        )
        clench = 40.0 * lift
        for claw in CLAWS:
            writer.rotate(f"{claw}.{side}", (CROUCH_CLAW_CURL + clench, 0.0, 0.0))
            writer.rotate(f"{claw}_tip.{side}", (CROUCH_CLAW_TIP_CURL + clench, 0.0, 0.0))

        reach, lift, swing = limb_step((cycle - phases[("foot", side)]) % 1.0)
        ankle_x, ankle_y, ankle_z = mirrored_x(REST_ANKLE, side)
        writer.place(
            f"ik_foot.{side}",
            (
                ankle_x + reach * stride * direction[0],
                ankle_y + reach * stride * direction[1],
                ankle_z + lift * CRAWL_FOOT_LIFT,
            ),
            -20.0 * lift,
        )


def lead_phases(lead):
    trail = "R" if lead == "L" else "L"
    return {("foot", lead): 0.0, ("hand", lead): 0.25, ("foot", trail): 0.5, ("hand", trail): 0.75}


def crawl_pose(writer, frame):
    quadruped_step(writer, frame, (0.0, -1.0), lead_phases("L"), CRAWL_STRIDE)


def crawl_left_pose(writer, frame):
    quadruped_step(writer, frame, (1.0, 0.0), lead_phases("L"), SIDESTEP_STRIDE)


def crawl_right_pose(writer, frame):
    quadruped_step(writer, frame, (-1.0, 0.0), lead_phases("R"), SIDESTEP_STRIDE)


def build_action(rig, name, frame_count, pose_function):
    writer = PoseWriter(rig)
    rig.animation_data_create()
    action = bpy.data.actions.get(name)
    if action:
        bpy.data.actions.remove(action)
    action = bpy.data.actions.new(name)
    action.use_fake_user = True
    rig.animation_data.action = action
    for frame in range(1, frame_count + 2):
        writer.reset()
        pose_function(writer, (frame - 1) % frame_count)
        writer.key_all(frame)
    action.use_frame_range = True
    action.frame_start = 1
    action.frame_end = frame_count + 1
    return action


def render_preview(rig, action, output_dir):
    os.makedirs(output_dir, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.render.resolution_x = 540
    scene.render.resolution_y = 540
    scene.render.resolution_percentage = 100
    camera_data = bpy.data.cameras.new("preview_camera")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = 2.4
    camera = bpy.data.objects.new("preview_camera", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.location = (3.0, -4.0, 2.6)
    target = Vector((0.0, -0.3, 0.6))
    camera.rotation_euler = (target - camera.location).to_track_quat("-Z", "Y").to_euler()
    rig.animation_data.action = action
    scene.frame_start = int(action.frame_start)
    scene.frame_end = int(action.frame_end) - 1
    scene.render.fps = FRAMES_PER_SECOND
    scene.render.filepath = os.path.join(output_dir, f"{action.name}_")
    bpy.ops.render.render(animation=True)
    bpy.data.objects.remove(camera, do_unlink=True)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_path = os.path.abspath(arguments[0])
    preview_dir = os.path.abspath(arguments[1]) if len(arguments) > 1 else None
    rig = bpy.data.objects[RIG_NAME]
    bpy.context.scene.render.fps = FRAMES_PER_SECOND
    lurk_idle = build_action(rig, "lurk_idle", LURK_IDLE_FRAMES, lurk_idle_pose)
    crawl = build_action(rig, "crawl", CRAWL_FRAMES, crawl_pose)
    crawl_left = build_action(rig, "crawl_left", CRAWL_FRAMES, crawl_left_pose)
    crawl_right = build_action(rig, "crawl_right", CRAWL_FRAMES, crawl_right_pose)
    if preview_dir:
        for action in (lurk_idle, crawl, crawl_left, crawl_right):
            render_preview(rig, action, preview_dir)
    bpy.ops.wm.save_as_mainfile(filepath=output_path, relative_remap=True)
    print(f"saved {output_path}")


main()
