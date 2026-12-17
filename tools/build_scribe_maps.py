import math
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

SEED = 41
REFERENCE = Path("Models/scribe/reference")
WORLD_MAP_SOURCE = REFERENCE / "ortelius_world_map_1570.jpg"
WORLD_MAP_SIZE = (224, 153)
FLOOR_PLAN_SIZE = (128, 93)
TABLE_PLAN_SIZE = (78, 108)
PARCHMENT = np.array([150.0, 122.0, 84.0])
PARCHMENT_DARK = np.array([96.0, 72.0, 44.0])
INK = np.array([40.0, 27.0, 18.0])
KEPT_COLOR = 0.32
COLOR_LEVELS = 24


@dataclass(frozen=True)
class SketchPlan:
    canvas: tuple
    size: tuple
    walls: tuple
    stair: tuple
    columns: tuple
    marks: tuple
    notes: tuple


OVAL_CENTER = (640.0, 444.0)
OVAL_AXES = (600.0, 306.0)
TEXT_BOXES = ((262, 40, 1002, 88), (264, 792, 1012, 842))
LAND_PAPER = np.array([228.0, 210.0, 168.0])
SEA_PAPER = np.array([184.0, 190.0, 178.0])
ENGRAVING = np.array([50.0, 36.0, 26.0])
RED_LINE = np.array([150.0, 64.0, 48.0])
CITY = (600.0, 452.0)
CAMP = (612.0, 520.0)
TOWNS = ((330.0, 380.0), (420.0, 600.0), (820.0, 330.0), (900.0, 560.0), (250.0, 560.0), (720.0, 640.0))
RIVER = ((520.0, 210.0), (560.0, 300.0), (585.0, 390.0), (612.0, 452.0), (690.0, 530.0), (800.0, 600.0), (930.0, 650.0), (1040.0, 640.0))
MOUNTAIN_RANGES = (
    ((120.0, 330.0), (260.0, 250.0), (420.0, 205.0), (600.0, 180.0), (780.0, 190.0), (930.0, 235.0)),
    ((150.0, 470.0), (190.0, 560.0), (260.0, 650.0)),
    ((1000.0, 330.0), (1080.0, 420.0)),
)
FORESTS = ((380.0, 300.0), (700.0, 300.0), (330.0, 500.0), (480.0, 520.0), (820.0, 460.0), (560.0, 650.0), (230.0, 420.0))
LAKE = (300.0, 450.0, 62.0, 34.0)
SEA = (1030.0, 640.0, 360.0, 250.0)
COMPASS = (1060.0, 560.0)

PLAN_STROKE = 6
PLAN_OVERSHOOT = 14
WALL_PLAN = SketchPlan(
    canvas=(640, 465),
    size=FLOOR_PLAN_SIZE,
    walls=(
    ((60, 60), (300, 60)), ((350, 60), (580, 60)),
    ((60, 60), (60, 400)), ((580, 60), (580, 400)),
    ((60, 400), (250, 400)), ((310, 400), (580, 400)),
    ((240, 60), (240, 170)), ((240, 230), (240, 280)),
    ((240, 280), (300, 280)), ((380, 280), (420, 280)),
    ((420, 60), (420, 120)), ((420, 180), (420, 400)),
    ((60, 250), (150, 250)), ((200, 250), (240, 250)),
    ),
    stair=(340, 335, 48),
    columns=((150, 150), (500, 230)),
    marks=((500, 330),),
    notes=((120, 300, 90), (460, 110, 90), (90, 440, 200)),
)
TABLE_PLAN = SketchPlan(
    canvas=(390, 540),
    size=TABLE_PLAN_SIZE,
    walls=(
        ((50, 50), (190, 50)), ((250, 50), (340, 50)),
        ((50, 50), (50, 250)), ((340, 50), (340, 250)),
        ((50, 250), (150, 250)), ((240, 250), (340, 250)),
        ((120, 130), (270, 130)),
        ((150, 250), (150, 470)), ((240, 250), (240, 380)),
        ((150, 470), (210, 470)), ((260, 470), (340, 470)),
        ((240, 380), (340, 380)), ((340, 380), (340, 470)),
    ),
    stair=(95, 400, 34),
    columns=((95, 190), (295, 190), (290, 425)),
    marks=((200, 205),),
    notes=((250, 300, 70), (60, 510, 230), (180, 90, 60)),
)


def value_noise(rng, width, height, cells):
    grid = rng.random((cells + 1, cells + 1)).astype(np.float32)
    image = Image.fromarray((grid * 255).astype(np.uint8)).resize((width, height), Image.BILINEAR)
    return np.asarray(image, dtype=np.float32) / 255.0


def fractal(rng, width, height, octaves):
    total = np.zeros((height, width), dtype=np.float32)
    weight_sum = 0.0
    for octave, cells in enumerate(octaves):
        weight = 0.5 ** octave
        total += value_noise(rng, width, height, cells) * weight
        weight_sum += weight
    return total / weight_sum


def grow(mask, steps):
    grown = mask.copy()
    for _ in range(steps):
        padded = np.pad(grown, 1, mode="edge")
        grown = grown | padded[1:-1, :-2] | padded[1:-1, 2:] | padded[:-2, 1:-1] | padded[2:, 1:-1]
    return grown


def shrink_mask(mask, steps):
    return ~grow(~mask, steps)


def aged(rng, pixels):
    height, width, _ = pixels.shape
    blotches = fractal(rng, width, height, (3, 6, 12))
    grain = rng.random((height, width)).astype(np.float32)
    pixels = pixels * (0.84 + 0.26 * blotches + 0.07 * (grain - 0.5))[..., None]
    ys, xs = np.mgrid[0:height, 0:width]
    edge = np.minimum.reduce([xs, ys, width - 1 - xs, height - 1 - ys]).astype(np.float32)
    burn = np.clip(1.0 - edge / 9.0 + (fractal(rng, width, height, (8, 16)) - 0.5) * 1.1, 0.0, 1.0)
    return pixels * (1.0 - burn[..., None]) + PARCHMENT_DARK * 0.5 * burn[..., None]


def sepia(pixels):
    light = (pixels @ np.array([0.30, 0.59, 0.11]))[..., None] / 255.0
    toned = INK + (PARCHMENT * 1.3 - INK) * np.clip(light * 1.35 - 0.12, 0.0, 1.0)
    return toned * (1.0 - KEPT_COLOR) + (pixels * 0.82) * KEPT_COLOR


def posterize(pixels):
    step = 256.0 / COLOR_LEVELS
    return np.floor(pixels / step) * step + step / 2


def shrink(pixels, size):
    image = Image.fromarray(pixels.clip(0, 255).astype(np.uint8))
    return np.asarray(image.resize(size, Image.BOX), dtype=np.float32)


def stylized(rng, pixels, size):
    return posterize(aged(rng, sepia(shrink(pixels, size))))


class Etching:
    def __init__(self, width, height):
        self.layers = {}
        self.size = (width, height)

    def pen(self, color, strength):
        key = (tuple(color), strength)
        if key not in self.layers:
            self.layers[key] = Image.new("L", self.size, 0)
        return ImageDraw.Draw(self.layers[key])

    def print_onto(self, pixels, clip):
        for (color, strength), layer in self.layers.items():
            ink = np.asarray(layer, dtype=np.float32)[..., None] / 255.0 * strength * clip[..., None]
            pixels[:] = pixels * (1.0 - ink) + np.array(color) * ink


def oval_coordinates(width, height):
    ys, xs = np.mgrid[0:height, 0:width].astype(np.float32)
    return (xs - OVAL_CENTER[0]) / OVAL_AXES[0], (ys - OVAL_CENTER[1]) / OVAL_AXES[1]


def ellipse_falloff(xs, ys, cx, cy, rx, ry):
    return np.clip(1.0 - np.hypot((xs - cx) / rx, (ys - cy) / ry), 0.0, 1.0)


def valley_land(rng, width, height):
    ys, xs = np.mgrid[0:height, 0:width].astype(np.float32)
    nx, ny = oval_coordinates(width, height)
    inside = nx * nx + ny * ny < 1.0
    field = fractal(rng, width, height, (6, 12, 24, 48, 96))
    field = (field - field.min()) / (field.max() - field.min())
    sea = ellipse_falloff(xs, ys, *SEA)
    score = field - 1.25 * sea + 0.3 * np.clip(1.0 - np.hypot(nx, ny), 0.0, 1.0)
    land = (score > np.quantile(score[inside], 0.34)) & inside
    land &= ellipse_falloff(xs, ys, *LAKE) <= 0.0
    land = grow(shrink_mask(land, 8), 8) & inside
    return land, inside


def smooth_path(points, wobble, rng, steps=10):
    path = []
    for (x0, y0), (x1, y1) in zip(points[:-1], points[1:]):
        length = math.hypot(x1 - x0, y1 - y0)
        nx, ny = -(y1 - y0) / length, (x1 - x0) / length
        phase = rng.uniform(0.0, math.tau)
        for step in range(steps):
            t = step / steps
            bend = math.sin(t * math.pi * 2.0 + phase) * wobble * math.sin(t * math.pi)
            path.append((x0 + (x1 - x0) * t + nx * bend, y0 + (y1 - y0) * t + ny * bend))
    path.append(points[-1])
    return path


def engraved_sea(etching, land, inside):
    sea = inside & ~land
    rings = np.zeros(land.shape, dtype=np.float32)
    previous = land
    for step, strength in ((12, 0.85), (26, 0.6), (42, 0.4), (60, 0.24)):
        grown = grow(land, step)
        ring = grown & ~grow(previous, 5) & sea
        rings = np.maximum(rings, ring.astype(np.float32) * strength)
        previous = grown
    hatch = np.zeros(land.shape, dtype=np.float32)
    for offset in range(4):
        hatch[offset::17, :] = 0.3
    return np.maximum(rings, hatch * sea)


def graticule(etching, width, height, rng):
    faint = etching.pen(ENGRAVING, 0.35)
    red = etching.pen(RED_LINE, 0.7)
    cx, cy = OVAL_CENTER
    a, b = OVAL_AXES
    for row in (-0.66, -0.33, 0.0, 0.33, 0.66):
        half = a * math.sqrt(1.0 - row * row)
        faint.line([(cx - half, cy + row * b), (cx + half, cy + row * b)], fill=255, width=4)
    for row in (-0.45, 0.45):
        half = a * math.sqrt(1.0 - row * row)
        red.line([(cx - half, cy + row * b), (cx + half, cy + row * b)], fill=255, width=6)
    for column in range(-6, 7):
        points = []
        for step in range(41):
            row = -1.0 + step / 20.0
            points.append((cx + a * column / 6.5 * math.sqrt(max(0.0, 1.0 - row * row)), cy + row * b))
        faint.line(points, fill=255, width=4)
    rhumb = etching.pen(ENGRAVING, 0.3)
    for spoke in range(16):
        angle = spoke * math.tau / 16
        rhumb.line([COMPASS, (COMPASS[0] + math.cos(angle) * 900, COMPASS[1] + math.sin(angle) * 900)], fill=255, width=3)


def mountains(etching, land, rng):
    outline = etching.pen(ENGRAVING, 1.0)
    shade = etching.pen(ENGRAVING, 0.75)
    for chain in MOUNTAIN_RANGES:
        for x, y in smooth_path(chain, 20.0, rng, 3):
            px, py = x + rng.uniform(-12, 12), y + rng.uniform(-8, 8)
            if not land[int(py), int(px)]:
                continue
            width, height = rng.uniform(56, 72), rng.uniform(40, 54)
            hump = [(px - width / 2 + width * t, py - height * (1.0 - abs(2.0 * t - 1.0)) ** 0.8) for t in np.linspace(0, 1, 11)]
            outline.line(hump, fill=255, width=7)
            for t in (0.6, 0.72, 0.84):
                hx = px - width / 2 + width * t
                shade.line([(hx, py - height * (1.0 - abs(2.0 * t - 1.0)) ** 0.8 + 6), (hx, py)], fill=255, width=5)


def forests(etching, land, rng):
    pen = etching.pen(ENGRAVING, 0.9)
    for cx, cy in FORESTS:
        for _ in range(int(rng.integers(5, 9))):
            x, y = cx + rng.normal(0, 30), cy + rng.normal(0, 18)
            if not land[int(y), int(x)]:
                continue
            pen.ellipse([x - 13, y - 16, x + 13, y + 8], outline=255, width=6)
            pen.line([(x, y + 8), (x, y + 22)], fill=255, width=6)


def river(etching, rng):
    pen = etching.pen(ENGRAVING, 0.95)
    path = smooth_path(RIVER, 14.0, rng, 12)
    pen.line(path, fill=255, width=9, joint="curve")


def roads(etching, rng):
    pen = etching.pen(ENGRAVING, 0.7)
    for town in TOWNS:
        path = smooth_path((CITY, town), 10.0, rng, 16)
        for index in range(0, len(path) - 1, 2):
            pen.line([path[index], path[index + 1]], fill=255, width=5)


def settlements(etching, rng):
    pen = etching.pen(ENGRAVING, 1.0)
    red = etching.pen(RED_LINE, 1.0)
    cx, cy = CITY
    pen.ellipse([cx - 62, cy - 62, cx + 62, cy + 62], outline=255, width=8)
    for tower in range(8):
        angle = tower * math.tau / 8
        tx, ty = cx + math.cos(angle) * 62, cy + math.sin(angle) * 62
        pen.rectangle([tx - 10, ty - 10, tx + 10, ty + 10], fill=255)
    pen.rectangle([cx - 14, cy - 26, cx + 14, cy + 20], fill=255)
    pen.rectangle([cx - 5, cy - 52, cx + 5, cy - 26], fill=255)
    pen.rectangle([cx - 16, cy - 44, cx + 16, cy - 36], fill=255)
    for x, y in TOWNS:
        pen.ellipse([x - 14, y - 14, x + 14, y + 14], outline=255, width=7)
        pen.rectangle([x - 4, y - 36, x + 4, y - 12], fill=255)
        pen.polygon([(x + 4, y - 36), (x + 22, y - 30), (x + 4, y - 24)], fill=255)
    fx, fy = CAMP
    red.polygon([(fx - 16, fy + 14), (fx, fy - 22), (fx + 16, fy + 14)], fill=255)
    pen.line([(fx - 22, fy + 18), (fx + 22, fy + 18)], fill=255, width=6)


def scribbles(etching, rng):
    pen = etching.pen(ENGRAVING, 0.85)
    labels = [(x + 26, y - 8, 70) for x, y in TOWNS] + [(CITY[0] + 76, CITY[1] - 60, 120), (420.0, 260.0, 190.0), (840.0, 700.0, 160.0)]
    for x, y, length in labels:
        lettering(pen, rng, x, y - 10, x + length, y + 12)


def lettering(pen, rng, left, top, right, bottom):
    x = left
    while x < right:
        if rng.random() < 0.15:
            x += 16
            continue
        rise = rng.uniform(0.0, 0.3) * (bottom - top)
        pen.line([(x, top + rise), (x + rng.uniform(-2, 2), bottom)], fill=255, width=5)
        x += rng.uniform(9, 13)


def compass_rose(etching):
    pen = etching.pen(ENGRAVING, 1.0)
    x, y = COMPASS
    for spoke in range(8):
        angle = spoke * math.tau / 8
        length = 80 if spoke % 2 == 0 else 44
        tip = (x + math.cos(angle) * length, y + math.sin(angle) * length)
        side = (x + math.cos(angle + 0.5) * 16, y + math.sin(angle + 0.5) * 16)
        pen.polygon([(x, y), side, tip], fill=255)
    pen.ellipse([x - 26, y - 26, x + 26, y + 26], outline=255, width=7)


def faux_lettering(pixels, rng):
    for left, top, right, bottom in TEXT_BOXES:
        border = np.concatenate([pixels[top, left:right], pixels[bottom, left:right]])
        pixels[top:bottom, left:right] = np.median(border, axis=0)
        etching = Etching(pixels.shape[1], pixels.shape[0])
        lettering(etching.pen(ENGRAVING, 0.95), rng, left + 30, top + 12, right - 30, bottom - 12)
        etching.print_onto(pixels, np.ones(pixels.shape[:2], dtype=np.float32))


def world_map(rng):
    base = np.asarray(Image.open(WORLD_MAP_SOURCE).convert("RGB"), dtype=np.float32).copy()
    height, width, _ = base.shape
    land, inside = valley_land(rng, width, height)
    grain = fractal(rng, width, height, (20, 40))[..., None]
    content = np.where(land[..., None], LAND_PAPER, SEA_PAPER) * (0.92 + 0.12 * grain)
    sea_lines = engraved_sea(None, land, inside)
    content = content * (1.0 - sea_lines[..., None]) + ENGRAVING * sea_lines[..., None]
    coast = land & ~shrink_mask(land, 7)
    content[coast] = ENGRAVING
    etching = Etching(width, height)
    graticule(etching, width, height, rng)
    mountains(etching, land, rng)
    forests(etching, land, rng)
    river(etching, rng)
    roads(etching, rng)
    settlements(etching, rng)
    scribbles(etching, rng)
    compass_rose(etching)
    etching.print_onto(content, inside.astype(np.float32))
    base[inside] = content[inside]
    rim = Etching(width, height)
    pen = rim.pen(ENGRAVING, 1.0)
    cx, cy = OVAL_CENTER
    a, b = OVAL_AXES
    for grow_by in (0, 14):
        pen.ellipse([cx - a - grow_by, cy - b - grow_by, cx + a + grow_by, cy + b + grow_by], outline=255, width=7)
    rim.print_onto(base, np.ones((height, width), dtype=np.float32))
    faux_lettering(base, rng)
    return stylized(rng, base, WORLD_MAP_SIZE)


def sketched_line(pen, rng, start, end, width):
    (x0, y0), (x1, y1) = start, end
    length = math.hypot(x1 - x0, y1 - y0)
    dx, dy = (x1 - x0) / length, (y1 - y0) / length
    before, after = rng.uniform(0, PLAN_OVERSHOOT), rng.uniform(0, PLAN_OVERSHOOT)
    phase, sway = rng.uniform(0, math.tau), rng.uniform(1.0, 2.6)
    points = []
    for t in np.linspace(-before, length + after, max(4, int(length / 12))):
        bend = math.sin(t / length * math.pi * 1.4 + phase) * sway + rng.uniform(-0.6, 0.6)
        points.append((x0 + dx * t - dy * bend, y0 + dy * t + dx * bend))
    pen.line(points, fill=255, width=width)


def spiral_stair(pen, rng, stair):
    x, y, radius = stair
    pen.ellipse([x - radius, y - radius, x + radius, y + radius], outline=255, width=PLAN_STROKE)
    pen.ellipse([x - 9, y - 9, x + 9, y + 9], fill=255)
    for step in range(9):
        angle = -math.pi / 2 + step * math.tau / 12
        sketched_line(pen, rng, (x + math.cos(angle) * 10, y + math.sin(angle) * 10), (x + math.cos(angle) * radius, y + math.sin(angle) * radius), PLAN_STROKE - 2)


def sketch_plan(rng, plan):
    width, height = plan.canvas
    etching = Etching(width, height)
    pen = etching.pen(ENGRAVING, 0.95)
    faint = etching.pen(ENGRAVING, 0.4)
    red = etching.pen(RED_LINE, 0.95)
    for row in range(40, height - 30, 46):
        sketched_line(faint, rng, (30, row), (width - 30, row), 2)
    for start, end in plan.walls:
        sketched_line(pen, rng, start, end, PLAN_STROKE)
        if rng.random() < 0.5:
            sketched_line(pen, rng, start, end, PLAN_STROKE - 3)
    spiral_stair(pen, rng, plan.stair)
    for x, y in plan.columns:
        pen.rectangle([x - 9, y - 9, x + 9, y + 9], outline=255, width=PLAN_STROKE - 1)
    for x, y in plan.marks:
        sketched_line(red, rng, (x - 18, y - 18), (x + 18, y + 18), PLAN_STROKE + 1)
        sketched_line(red, rng, (x - 18, y + 18), (x + 18, y - 18), PLAN_STROKE + 1)
    for x, y, length in plan.notes:
        lettering(pen, rng, x, y - 9, x + length, y + 9)
    paper = np.broadcast_to(LAND_PAPER, (height, width, 3)).astype(np.float32).copy()
    etching.print_onto(paper, np.ones((height, width), dtype=np.float32))
    return stylized(rng, paper, plan.size)


def save(pixels, path):
    Image.fromarray(pixels.clip(0, 255).astype(np.uint8)).save(path)
    print(f"TEXTURE {Path(path).stem}")


def main():
    output_dir = Path(sys.argv[1])
    output_dir.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(SEED)
    save(world_map(rng), output_dir / "scribe_world_map.png")
    save(sketch_plan(rng, WALL_PLAN), output_dir / "scribe_floor_plan.png")
    save(sketch_plan(rng, TABLE_PLAN), output_dir / "scribe_table_plan.png")


main()
