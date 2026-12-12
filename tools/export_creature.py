import os
import sys

import bpy

RIG_NAME = "thing_rig"
BODY_NAME = "thing_body"
EXPORTED_ACTIONS = ("lurk_idle", "crawl", "crawl_left", "crawl_right", "dash")


def flat_shade(body):
    body.data.polygons.foreach_set("use_smooth", [False] * len(body.data.polygons))
    body.data.update()


def matte(body):
    for slot in body.material_slots:
        material = slot.material
        if not material or not material.node_tree:
            continue
        for node in material.node_tree.nodes:
            if node.type == "BSDF_PRINCIPLED":
                node.inputs["Metallic"].default_value = 0.0
                node.inputs["Roughness"].default_value = 1.0


def push_actions_to_tracks(rig):
    animation = rig.animation_data_create()
    for track in list(animation.nla_tracks):
        animation.nla_tracks.remove(track)
    for name in EXPORTED_ACTIONS:
        action = bpy.data.actions[name]
        track = animation.nla_tracks.new()
        track.name = name
        strip = track.strips.new(name, int(action.frame_start), action)
        strip.name = name
    animation.action = None


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_path = os.path.abspath(arguments[0])
    os.makedirs(os.path.dirname(output_path), exist_ok=True)
    rig = bpy.data.objects[RIG_NAME]
    body = bpy.data.objects[BODY_NAME]
    flat_shade(body)
    matte(body)
    push_actions_to_tracks(rig)
    bpy.context.scene.frame_set(1)
    bpy.ops.export_scene.gltf(
        filepath=output_path,
        export_format="GLB",
        export_animations=True,
        export_animation_mode="NLA_TRACKS",
        export_def_bones=True,
        export_force_sampling=True,
        export_yup=True,
    )
    print(f"EXPORTED {output_path}")


main()
