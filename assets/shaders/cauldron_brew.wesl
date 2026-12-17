import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> deep: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> bright: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> pattern: vec4<f32>;

const BUBBLE_POP_START: f32 = 0.82;

fn hash(cell: vec3<f32>) -> f32 {
    let scrambled = fract(cell * vec3<f32>(0.1031, 0.1030, 0.0973));
    let mixed = scrambled + dot(scrambled, scrambled.yxz + 33.33);
    return fract((mixed.x + mixed.y) * mixed.z);
}

fn value_noise(point: vec3<f32>) -> f32 {
    let cell = floor(point);
    let local = fract(point);
    let blend = local * local * (3.0 - 2.0 * local);
    let near_bottom = mix(hash(cell), hash(cell + vec3<f32>(1.0, 0.0, 0.0)), blend.x);
    let far_bottom = mix(hash(cell + vec3<f32>(0.0, 0.0, 1.0)), hash(cell + vec3<f32>(1.0, 0.0, 1.0)), blend.x);
    let near_top = mix(hash(cell + vec3<f32>(0.0, 1.0, 0.0)), hash(cell + vec3<f32>(1.0, 1.0, 0.0)), blend.x);
    let far_top = mix(hash(cell + vec3<f32>(0.0, 1.0, 1.0)), hash(cell + vec3<f32>(1.0, 1.0, 1.0)), blend.x);
    return mix(mix(near_bottom, far_bottom, blend.z), mix(near_top, far_top, blend.z), blend.y);
}

fn layered_noise(start: vec3<f32>) -> f32 {
    var point = start;
    var total = 0.0;
    var amplitude = 0.5;
    for (var octave = 0; octave < 3; octave++) {
        total += amplitude * value_noise(point);
        point = point * 2.07 + vec3<f32>(1.7, 9.2, 3.1);
        amplitude *= 0.5;
    }
    return total / 0.875;
}

fn swirled(point: vec2<f32>, time: f32) -> vec2<f32> {
    let angle = time * 0.12 + length(point) * 0.08;
    let turn = mat2x2<f32>(cos(angle), -sin(angle), sin(angle), cos(angle));
    return turn * point;
}

fn bubbles(point: vec2<f32>, time: f32, seed: f32, rate: f32) -> vec2<f32> {
    let cell = floor(point);
    let local = fract(point) - 0.5;
    let pick = hash(vec3<f32>(cell, seed));
    if (pick < 0.45) {
        return vec2<f32>(0.0);
    }
    let center = vec2<f32>(hash(vec3<f32>(cell, seed + 3.1)), hash(vec3<f32>(cell, seed + 7.7))) * 0.4 - 0.2;
    let life = fract(time * rate * (0.7 + pick * 0.6) + pick * 13.0);
    let distance = length(local - center);
    if (life < BUBBLE_POP_START) {
        let radius = 0.06 + 0.22 * life / BUBBLE_POP_START;
        let dome = 1.0 - smoothstep(radius * 0.75, radius, distance);
        let rim = smoothstep(radius * 0.55, radius * 0.85, distance) * dome;
        let shine = 1.0 - smoothstep(0.0, radius * 0.3, length(local - center - vec2<f32>(-radius * 0.35, radius * 0.35)));
        return vec2<f32>(dome * 0.35 + rim * 0.8, shine);
    }
    let burst = (life - BUBBLE_POP_START) / (1.0 - BUBBLE_POP_START);
    let ring_radius = 0.28 + burst * 0.22;
    let ring = 1.0 - smoothstep(0.0, 0.04, abs(distance - ring_radius));
    return vec2<f32>(ring * (1.0 - burst) * 0.9, 0.0);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seed = pattern.z;
    let time = globals.time * pattern.y;
    let surface = swirled(in.world_position.xz * pattern.x, time);
    let churn = layered_noise(vec3<f32>(surface.x, time * 0.35 + seed, surface.y));
    let scum = smoothstep(0.55, 0.8, layered_noise(vec3<f32>(surface.x * 0.6 + 4.0, time * 0.1, surface.y * 0.6)));
    let large = bubbles(surface * 0.9, time, seed, 0.45);
    let small = bubbles(surface * 1.9 + vec2<f32>(5.3, 1.7), time, seed + 11.0, 0.8);
    let foam = large.x + small.x * 0.7;
    let shine = max(large.y, small.y * 0.6);
    let liquid = mix(deep.rgb, bright.rgb, smoothstep(0.25, 0.85, churn)) * (1.0 - scum * 0.45);
    let glow = bright.rgb * bright.a * (0.35 + churn * 0.4 + foam * 1.2) + mix(bright.rgb, vec3<f32>(1.0), 0.65) * shine * bright.a;
    return vec4<f32>(liquid + glow * pattern.w, 1.0);
}
