import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> flame: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> palette: vec4<f32>;

const EMBER_RED: vec3<f32> = vec3<f32>(0.5, 0.05, 0.01);
const ORANGE: vec3<f32> = vec3<f32>(1.0, 0.32, 0.04);
const YELLOW: vec3<f32> = vec3<f32>(1.0, 0.7, 0.18);
const PALE_CORE: vec3<f32> = vec3<f32>(1.0, 0.92, 0.62);
const VISIBLE_HEAT: f32 = 0.16;

fn hash(cell: vec2<f32>) -> f32 {
    let scrambled = fract(vec3<f32>(cell.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    let mixed = scrambled + dot(scrambled, scrambled.yzx + 33.33);
    return fract((mixed.x + mixed.y) * mixed.z);
}

fn value_noise(point: vec2<f32>) -> f32 {
    let cell = floor(point);
    let local = fract(point);
    let blend = local * local * (3.0 - 2.0 * local);
    let bottom = mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), blend.x);
    let top = mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), blend.x);
    return mix(bottom, top, blend.y);
}

fn layered_noise(start: vec2<f32>) -> f32 {
    var point = start;
    var total = 0.0;
    var amplitude = 0.5;
    for (var octave = 0; octave < 3; octave++) {
        total += amplitude * value_noise(point);
        point = point * 2.03 + vec2<f32>(1.7, 9.2);
        amplitude *= 0.5;
    }
    return total / 0.875;
}

fn heat_color(heat: f32) -> vec3<f32> {
    let warm = mix(EMBER_RED, ORANGE, smoothstep(0.15, 0.45, heat));
    let bright = mix(warm, YELLOW, smoothstep(0.45, 0.72, heat));
    return mix(bright, PALE_CORE, smoothstep(0.72, 0.95, heat));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seed = flame.x;
    let time = globals.time * flame.y + seed * 13.0;
    let height = 1.0 - in.uv.y;
    let sway = (value_noise(vec2<f32>(height * 1.5 - time * 0.9, seed)) - 0.5) * 0.5 * height;
    let lick = (value_noise(vec2<f32>(height * 4.0 - time * 2.2, seed + 3.7)) - 0.5) * 0.35 * height;
    let across = in.uv.x * 2.0 - 1.0 + sway + lick;
    let rising = layered_noise(vec2<f32>(across * 2.4 + seed, height * 3.0 - time * 2.6));
    let detail = layered_noise(vec2<f32>(across * 5.0 - seed, height * 6.0 - time * 4.1));
    let width = mix(0.95, 0.12, pow(height, 0.7));
    let body = 1.0 - smoothstep(width * 0.45, width, abs(across));
    let base_fade = smoothstep(0.0, 0.08, height);
    let shaped = body * base_fade * (1.25 - height * 1.35) + (rising - 0.5) * 0.9 + (detail - 0.5) * 0.35;
    let heat = clamp(shaped * body, 0.0, 1.0);
    if heat < VISIBLE_HEAT {
        discard;
    }
    let levels = palette.y;
    let stepped = floor(heat * levels) / levels;
    let cooled = clamp(stepped * (1.0 - 0.35 * palette.x), 0.0, 1.0);
    let energy = flame.z * flame.w * (0.6 + stepped);
    return vec4<f32>(heat_color(cooled) * energy, 0.0);
}
