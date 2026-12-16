import bevy_pbr::render::forward_io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> glow: vec4<f32>;

const WHITE_HOT: vec3<f32> = vec3<f32>(1.0, 0.9, 0.62);
const ORANGE: vec3<f32> = vec3<f32>(1.0, 0.42, 0.07);
const EMBER_RED: vec3<f32> = vec3<f32>(0.55, 0.06, 0.015);

fn cooling_color(heat: f32, hot_share: f32) -> vec3<f32> {
    let warm = mix(EMBER_RED, ORANGE, smoothstep(0.0, 0.55, heat));
    return mix(warm, WHITE_HOT, smoothstep(1.0 - hot_share, 1.0, heat));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let across = abs(in.uv.x * 2.0 - 1.0);
    let core = 1.0 - smoothstep(0.3, 1.0, across);
    let toward_head = in.uv.y;
    let trail = mix(0.2, 1.0, toward_head * toward_head);
    let heat = in.uv_b.x;
    let fade = smoothstep(0.0, 0.3, heat);
    let energy = core * trail * fade * glow.x * (0.35 + heat * heat);
    return vec4<f32>(cooling_color(heat, glow.y) * energy, 0.0);
}
