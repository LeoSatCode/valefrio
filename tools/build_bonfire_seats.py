import importlib
import math
import random
import sys
from pathlib import Path

import bmesh
from mathutils import Euler, Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prop_builder

importlib.reload(prop_builder)
from prop_builder import (
    add_rotated_box,
    cylinder_uvs,
    fresh_collection,
    make_object,
    run,
    texture_material,
)

ROOT = Path(__file__).resolve().parents[1]
BONFIRE_TEXTURES = ROOT / "Models/bonfire/textures"
FORGE_TEXTURES = ROOT / "Models/forge/textures"
COLLECTION_NAME = "BonfireSeats"


def add_faceted_rock(bm, center, rx, ry, rz, seed):
    rng = random.Random(seed)
    result = bmesh.ops.create_icosphere(bm, subdivisions=2, radius=1.0)
    for vert in result["verts"]:
        point = vert.co.copy()
        jitter = 1.0 + rng.uniform(-0.12, 0.12)
        point.x *= rx * jitter
        point.y *= ry * jitter
        if point.z > 0.35:
            point.z = 0.35 + (point.z - 0.35) * 0.22
        elif point.z < -0.55:
            point.z = -0.55
        point.z = (point.z + 0.55) / 1.05 * rz
        point.x += rng.uniform(-0.025, 0.025)
        point.y += rng.uniform(-0.025, 0.025)
        vert.co = point + Vector(center)


def stone_seat(bm):
    add_faceted_rock(bm, (0.0, 0.0, 0.0), 0.52, 0.36, 0.46, seed=17)
    add_faceted_rock(bm, (0.36, -0.14, 0.0), 0.20, 0.16, 0.20, seed=29)


def stump_seat(bm):
    rng = random.Random(7)
    radius = 0.26
    height = 0.41
    segments = 10
    rings = [
        (0.0, radius * 1.18),
        (height * 0.22, radius * 1.03),
        (height * 0.72, radius * 0.98),
        (height, radius * 1.01),
    ]
    ring_verts = []
    for ring_index, (z, ring_radius) in enumerate(rings):
        row = []
        for index in range(segments):
            angle = 2.0 * math.pi * index / segments
            flute = (
                1.0 + 0.09 * math.sin(angle * 3.0 + 7)
                if ring_index == 0
                else 1.0 + rng.uniform(-0.03, 0.03)
            )
            x = math.cos(angle) * ring_radius * flute
            y = math.sin(angle) * ring_radius * flute
            row.append(bm.verts.new((x, y, z)))
        ring_verts.append(row)
    for ring_index in range(len(ring_verts) - 1):
        low, high = ring_verts[ring_index], ring_verts[ring_index + 1]
        for index in range(segments):
            following = (index + 1) % segments
            face = bm.faces.new([low[index], low[following], high[following], high[index]])
            face.material_index = 0
    top_face = bm.faces.new(ring_verts[-1])
    top_face.material_index = 1
    bottom_face = bm.faces.new(list(reversed(ring_verts[0])))
    bottom_face.material_index = 1


def log_bench(bm):
    length = 1.48
    radius = 0.215
    segments = 10
    sections = 5
    ring_verts = []
    rng = random.Random(41)
    for section in range(sections):
        blend = section / (sections - 1)
        x = -length / 2 + length * blend
        taper = 1.0 + 0.06 * (blend - 0.5)
        row = []
        for index in range(segments):
            angle = 2.0 * math.pi * index / segments
            y = math.cos(angle) * radius * taper
            z = math.sin(angle) * radius * taper + radius * 0.96
            if z > radius * 1.72:
                z = radius * 1.72 + (z - radius * 1.72) * 0.35
            y += rng.uniform(-0.008, 0.008)
            row.append(bm.verts.new((x, y, max(0.0, z))))
        ring_verts.append(row)
    for section in range(sections - 1):
        a_ring, b_ring = ring_verts[section], ring_verts[section + 1]
        for index in range(segments):
            following = (index + 1) % segments
            face = bm.faces.new([a_ring[index], b_ring[index], b_ring[following], a_ring[following]])
            face.material_index = 0
    left_face = bm.faces.new(list(reversed(ring_verts[0])))
    left_face.material_index = 1
    right_face = bm.faces.new(ring_verts[-1])
    right_face.material_index = 1

    for cx in (-0.48, 0.48):
        for cy in (-0.17, 0.17):
            rot = Euler((0.0, 0.0, 0.2 * (1 if cy > 0 else -1))).to_matrix().to_4x4()
            add_rotated_box(bm, (cx, cy, 0.055), (0.12, 0.09, 0.11), rot)


def wood_bench(bm):
    for lx in (-0.46, 0.46):
        result = bmesh.ops.create_cone(
            bm,
            cap_ends=True,
            segments=8,
            radius1=0.145,
            radius2=0.13,
            depth=0.38,
            matrix=Matrix.Translation((lx, 0.0, 0.19)),
        )
        for vert in result["verts"]:
            for face in vert.link_faces:
                face.material_index = 2 if abs(face.normal.z) > 0.7 else 1

    for py, tilt in ((-0.095, -0.015), (0.095, 0.012)):
        rot = Euler((tilt, 0.0, 0.0)).to_matrix().to_4x4()
        result = bmesh.ops.create_cube(
            bm,
            size=1.0,
            matrix=Matrix.Translation((0.0, py, 0.415)) @ rot @ Matrix.Diagonal((1.38, 0.175, 0.072, 1.0)),
        )
        for vert in result["verts"]:
            for face in vert.link_faces:
                face.material_index = 0

    for lx in (-0.46, 0.46):
        result = bmesh.ops.create_cube(
            bm,
            size=1.0,
            matrix=Matrix.Translation((lx, 0.0, 0.355)) @ Matrix.Diagonal((0.09, 0.34, 0.055, 1.0)),
        )
        for vert in result["verts"]:
            for face in vert.link_faces:
                face.material_index = 0


def build_bonfire_seats():
    collection = fresh_collection(COLLECTION_NAME)
    stone = texture_material("bonfire_stone", BONFIRE_TEXTURES)
    bark = texture_material("forge_post", FORGE_TEXTURES)
    cut_wood = texture_material("bonfire_wood", BONFIRE_TEXTURES)
    planks = texture_material("forge_planks", FORGE_TEXTURES)

    make_object("log_bench_body", log_bench, collection, [bark, cut_wood], 0.65)
    make_object("wood_bench_body", wood_bench, collection, [planks, bark, cut_wood], 0.65)
    make_object("stone_seat_body", stone_seat, collection, [stone], 0.55)
    make_object(
        "stump_seat_body",
        stump_seat,
        collection,
        [bark, cut_wood],
        0.65,
        cylinder_uvs(Vector((0.0, 0.0, 0.0)), 0.41, 2.0, 0.65),
    )
    return collection


run(build_bonfire_seats, "bonfire_seats", (0.0, 0.0, 0.25), 3.0)
