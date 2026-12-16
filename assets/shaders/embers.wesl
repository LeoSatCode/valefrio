import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> base: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> glow: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> pattern: vec4<f32>;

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

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seed = pattern.z;
    let time = globals.time * pattern.y;
    let point = in.world_position.xyz * pattern.x + vec3<f32>(seed, 0.0, seed * 0.61);
    let smolder = layered_noise(point + vec3<f32>(0.0, -time * 0.6, time * 0.3));
    let crawl = layered_noise(point * 2.3 + vec3<f32>(time * 0.4, 0.0, -time * 0.5));
    let hot = smoothstep(0.3, 0.85, smolder * 0.7 + crawl * 0.5);
    let breathing = 0.8 + 0.2 * sin(globals.time * 1.6 + smolder * 9.0 + seed);
    let amount = mix(0.25, 1.4, hot) * breathing * pattern.w;
    return vec4<f32>(base.rgb + glow.rgb * glow.a * amount, 1.0);
}
