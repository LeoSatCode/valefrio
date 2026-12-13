import os
import sys

import bpy

BODY_COLLECTION = "Collection 1"
TEXTURES_FOLDER = "textures"


def relink_images_to_textures_folder():
    blend_folder = os.path.dirname(bpy.data.filepath)
    for image in bpy.data.images:
        if image.source != "FILE" or not image.filepath:
            continue
        file_name = os.path.basename(bpy.path.abspath(image.filepath).replace("\\", "/"))
        local_path = os.path.join(blend_folder, TEXTURES_FOLDER, file_name)
        if os.path.exists(local_path):
            image.filepath = f"//{TEXTURES_FOLDER}/{file_name}"
            image.reload()
        else:
            print(f"MISSING_TEXTURE {file_name}")


def visible_body_meshes():
    collection = bpy.data.collections[BODY_COLLECTION]
    return [
        obj
        for obj in collection.all_objects
        if obj.type == "MESH" and not obj.hide_get() and not obj.hide_viewport and not obj.hide_render
    ]


def export_upload(output_path, meshes):
    if bpy.context.object and bpy.context.object.mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.select_all(action="DESELECT")
    for obj in meshes:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    os.makedirs(os.path.dirname(output_path), exist_ok=True)
    bpy.ops.export_scene.fbx(
        filepath=output_path,
        use_selection=True,
        object_types={"MESH"},
        apply_scale_options="FBX_SCALE_ALL",
        path_mode="COPY",
        embed_textures=True,
        mesh_smooth_type="FACE",
        add_leaf_bones=False,
    )
    for obj in meshes:
        print(f"UPLOAD_MESH {obj.name} vertices={len(obj.data.vertices)}")
    print(f"EXPORTED {output_path}")


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_path = os.path.abspath(arguments[0])
    relink_images_to_textures_folder()
    bpy.ops.wm.save_mainfile()
    export_upload(output_path, visible_body_meshes())


main()
