import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from held_weapons import flat_shade
from prop_builder import add_bar, add_cylinder, texture_material, world_uvs

ROOT = Path(__file__).resolve().parent.parent
PALISADE_TEXTURES = ROOT / "Models" / "palisade" / "textures"
BONFIRE_TEXTURES = ROOT / "Models" / "bonfire" / "textures"
OUTPUT_GLB = ROOT / "assets" / "models" / "refuge" / "gate_torch.glb"

POLE_HEIGHT = 1.42
POLE_BOTTOM_RADIUS = 0.058
POLE_TOP_RADIUS = 0.044
CUP_BOTTOM_Z = 1.32
CUP_TOP_Z = 1.56
CUP_BOTTOM_RADIUS = 0.068
CUP_TOP_RADIUS = 0.115
EMBER_Z = 1.44
EMBER_HEIGHT = 0.13
EMBER_RADIUS = 0.088
FLAME_Z = 1.53


def solid_material(name, color):
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    shader = material.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = 0.9
    shader.inputs["Metallic"].default_value = 0.0
    return material


def make_piece(name, build_fn, material, tile=0.5):
    bm = bmesh.new()
    build_fn(bm)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    world_uvs(bm, tile)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(material)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    flat_shade(obj)
    return obj


def build_pole(bm):
    add_cylinder(
        bm,
        Vector((0.0, 0.0, 0.0)),
        POLE_BOTTOM_RADIUS,
        POLE_TOP_RADIUS,
        POLE_HEIGHT,
        8,
    )


def build_iron(bm):
    for z, radius, height in (
        (0.18, 0.062, 0.045),
        (1.12, 0.052, 0.045),
        (CUP_BOTTOM_Z, CUP_BOTTOM_RADIUS, 0.04),
        (CUP_TOP_Z - 0.03, CUP_TOP_RADIUS, 0.035),
    ):
        add_cylinder(bm, Vector((0.0, 0.0, z)), radius, radius, height, 8)
    for index in range(6):
        angle = 2.0 * math.pi * index / 6.0
        bottom = Vector((
            math.cos(angle) * (CUP_BOTTOM_RADIUS - 0.008),
            math.sin(angle) * (CUP_BOTTOM_RADIUS - 0.008),
            CUP_BOTTOM_Z,
        ))
        top = Vector((
            math.cos(angle) * (CUP_TOP_RADIUS - 0.006),
            math.sin(angle) * (CUP_TOP_RADIUS - 0.006),
            CUP_TOP_Z,
        ))
        add_bar(bm, bottom, top, 0.022)


def build_embers(bm):
    add_cylinder(
        bm,
        Vector((0.0, 0.0, EMBER_Z)),
        EMBER_RADIUS * 0.78,
        EMBER_RADIUS,
        EMBER_HEIGHT,
        7,
    )


def build_flame_anchor(bm):
    add_cylinder(
        bm,
        Vector((0.0, 0.0, FLAME_Z)),
        0.065,
        0.008,
        0.24,
        6,
    )


def render_preview(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.show_specular_highlight = False
    scene.render.resolution_x = 600
    scene.render.resolution_y = 800
    cam = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    scene.collection.objects.link(cam)
    scene.camera = cam
    loc = Vector((1.15, -2.05, 1.10))
    target = Vector((0.0, 0.0, 0.90))
    cam.location = loc
    cam.rotation_euler = (target - loc).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(cam, do_unlink=True)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    output_path = Path(arguments[0]).resolve() if arguments else OUTPUT_GLB
    preview_path = Path(arguments[1]).resolve() if len(arguments) > 1 else None

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bark = texture_material("palisade_bark", PALISADE_TEXTURES)
    iron = texture_material("bonfire_iron", BONFIRE_TEXTURES)
    embers = solid_material("torch_embers", (0.28, 0.09, 0.03, 1.0))
    flame = solid_material("torch_flame", (1.0, 0.45, 0.1, 1.0))

    make_piece("gate_torch_pole", build_pole, bark, 0.55)
    make_piece("gate_torch_iron", build_iron, iron, 0.35)
    make_piece("gate_torch_embers", build_embers, embers, 0.3)
    make_piece("gate_torch_flame", build_flame_anchor, flame, 0.3)

    if preview_path:
        render_preview(preview_path)

    output_path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(output_path),
        export_format="GLB",
        export_yup=True,
    )
    print(f"EXPORTED {output_path}")


if __name__ == "__main__":
    main()
