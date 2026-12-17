import sys
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from relief_materials import add_relief_to

ROOT = Path(__file__).resolve().parent.parent
MODELS = ROOT / "Models"

PROPS = {
    "bonfire": ("bonfire", "bonfire_"),
    "forge": ("forge", "forge_"),
    "anvil": ("forge", "anvil_"),
    "apothecary_tent": ("apothecary", "apothecary_"),
    "scribe_desk": ("scribe", "scribe_"),
    "infirmary": ("infirmary", "infirmary_"),
    "palisade_wall": ("palisade", "palisade_segment_"),
    "palisade_damaged": ("palisade", "palisade_damaged_"),
    "palisade_gate": ("palisade", "palisade_gate_"),
    "watchtower": ("palisade", "palisade_watchtower_"),
    "barricade": ("palisade", "palisade_barricade_"),
    "log_bench": ("bonfire_seats", "log_bench_"),
    "wood_bench": ("bonfire_seats", "wood_bench_"),
    "stone_seat": ("bonfire_seats", "stone_seat_"),
    "stump_seat": ("bonfire_seats", "stump_seat_"),
    "storehouse": ("storehouse", "storehouse_"),
    "well": ("well", "well_"),
}


def clear_scene():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.orphans_purge(do_recursive=True)


def append_objects(blend_path, prefix):
    with bpy.data.libraries.load(str(blend_path), link=False) as (source, target):
        target.objects = [name for name in source.objects if name.startswith(prefix)]
    objects = [obj for obj in target.objects if obj is not None and obj.type == "MESH"]
    for obj in objects:
        bpy.context.scene.collection.objects.link(obj)
    return objects


def footprint(objects):
    low = Vector((1e9, 1e9, 1e9))
    high = Vector((-1e9, -1e9, -1e9))
    for obj in objects:
        for vertex in obj.data.vertices:
            point = obj.matrix_world @ vertex.co
            for axis in range(3):
                low[axis] = min(low[axis], point[axis])
                high[axis] = max(high[axis], point[axis])
    return low, high


def export_prop(name, source, prefix, output_dir):
    clear_scene()
    objects = append_objects(MODELS / source / f"{source}.blend", prefix)
    low, high = footprint(objects)
    center = Vector(((low.x + high.x) / 2, (low.y + high.y) / 2, 0.0))
    for obj in objects:
        obj.location -= center
    has_relief = add_relief_to(objects)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    output_path = output_dir / f"{name}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(output_path),
        export_format="GLB",
        use_selection=True,
        export_animations=False,
        export_yup=True,
        export_tangents=has_relief,
    )
    half = (high - low) / 2
    print(f"EXPORTED {name} half_width={half.x:.2f} half_depth={half.y:.2f} height={high.z:.2f}")


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    output_dir = Path(arguments[0]).resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    chosen = arguments[1:] or list(PROPS)
    for name in chosen:
        source, prefix = PROPS[name]
        export_prop(name, source, prefix, output_dir)


main()
