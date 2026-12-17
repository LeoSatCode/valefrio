import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> tint: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> shape: vec4<f32>;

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

fn billow(point: vec3<f32>) -> f32 {
    return value_noise(point) * 0.65 + value_noise(point * 2.3 + vec3<f32>(4.1, 1.3, 7.7)) * 0.35;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seed = shape.x;
    let age = shape.y;
    let levels = shape.w;
    let time = globals.time * 0.35;
    let centered = in.uv * 2.0 - 1.0;
    let swirl = vec2<f32>(
        billow(vec3<f32>(centered * 1.6, time + seed)) - 0.5,
        billow(vec3<f32>(centered * 1.6 + 3.7, time - seed)) - 0.5,
    );
    let warped = centered + swirl * (0.35 + age * 0.4);
    let stretched = vec2<f32>(warped.x * 1.15, warped.y * 0.85);
    let edge = length(stretched) + (billow(vec3<f32>(warped * 2.8, time * 1.3 + seed * 2.0)) - 0.5) * (0.8 + age * 0.4);
    let body = 1.0 - smoothstep(0.25 + age * 0.15, 0.95, edge);
    let thinning = mix(1.0, 0.4 + billow(vec3<f32>(warped * 3.4, time + seed)) * 0.6, age);
    let stepped = floor(body * thinning * levels) / levels;
    if (stepped <= 0.0) {
        discard;
    }
    let alpha = stepped * tint.a;
    return vec4<f32>(tint.rgb * shape.z * alpha, alpha);
}
