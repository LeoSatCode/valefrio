import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};

const MUD: u32 = 0u;
const DIRT: u32 = 1u;
const SNOW: u32 = 2u;
const GRAVEL: u32 = 3u;
const GRASS: u32 = 4u;
const LAYERS: u32 = 5u;
const TILE_METRES: f32 = 2.0;
const EDGE_RAGGEDNESS: f32 = 0.55;
const EDGE_SOFTNESS: f32 = 0.14;
const REPEAT_BREAK_SCALE: f32 = 0.43;
const SLUSH_MUD_SHARE: f32 = 0.42;

struct GroundSettings {
    area: vec4<f32>,
    relief: vec4<f32>,
}

struct LayerSample {
    color: vec3<f32>,
    height: f32,
    normal: vec3<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ground: GroundSettings;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var layer_colors: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var layer_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var layer_normals: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var cover_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var cover_sampler: sampler;

fn hash(cell: vec2<f32>) -> f32 {
    let scrambled = fract(vec3<f32>(cell.xyx) * 0.1031);
    let mixed = scrambled + dot(scrambled, scrambled.yzx + 33.33);
    return fract((mixed.x + mixed.y) * mixed.z);
}

fn value_noise(point: vec2<f32>) -> f32 {
    let cell = floor(point);
    let local = fract(point);
    let blend = local * local * (3.0 - 2.0 * local);
    let near = mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), blend.x);
    let far = mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), blend.x);
    return mix(near, far, blend.y);
}

fn sample_layer(layer: u32, uv: vec2<f32>, turned_share: f32) -> LayerSample {
    let turned_uv = vec2<f32>(uv.y, -uv.x) + vec2<f32>(0.375, 0.625);
    let straight = textureSample(layer_colors, layer_sampler, uv, layer);
    let turned = textureSample(layer_colors, layer_sampler, turned_uv, layer);
    let straight_normal = textureSample(layer_normals, layer_sampler, uv, layer).xyz * 2.0 - 1.0;
    let turned_normal = textureSample(layer_normals, layer_sampler, turned_uv, layer).xyz * 2.0 - 1.0;
    let share = smoothstep(0.35, 0.65, turned_share + (turned.a - straight.a) * 0.3);
    var sampled: LayerSample;
    sampled.color = mix(straight.rgb, turned.rgb, share);
    sampled.height = mix(straight.a, turned.a, share);
    sampled.normal = mix(
        vec3<f32>(straight_normal.x, straight_normal.z, -straight_normal.y),
        vec3<f32>(turned_normal.y, turned_normal.z, turned_normal.x),
        share,
    );
    return sampled;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let point = in.world_position.xz;
    let cover = textureSample(cover_map, cover_sampler, (point - ground.area.xy) / ground.area.zw);
    let snow = max(cover.g, in.color.g);
    let keep = (1.0 - snow) / max(1.0 - cover.g, 0.001);
    let mud = max(1.0 - cover.r - cover.g - cover.b - cover.a, 0.0) * keep;
    var weights = array<f32, 5>(mud, cover.r * keep, snow, cover.b * keep, cover.a * keep);
    var layers: array<LayerSample, 5>;
    var scores: array<f32, 5>;
    var highest = -1.0;
    let turned_share = value_noise(point * REPEAT_BREAK_SCALE);
    for (var layer = 0u; layer < LAYERS; layer++) {
        layers[layer] = sample_layer(layer, point / TILE_METRES, turned_share);
        let raggedness = EDGE_RAGGEDNESS * min(weights[layer] * 4.0, 1.0);
        scores[layer] = weights[layer] + (layers[layer].height - 0.5) * raggedness;
        highest = max(highest, scores[layer]);
    }

    let slush = SLUSH_MUD_SHARE * (1.0 - smoothstep(0.45, 0.85, snow));
    layers[SNOW].color = mix(layers[SNOW].color, layers[MUD].color, slush);
    let dampness = smoothstep(0.0, 0.35, snow);
    layers[MUD].color *= 1.0 - 0.25 * dampness;

    let roughness_by_layer = array<f32, 5>(mix(0.78, 0.55, dampness), 0.97, mix(0.88, 0.7, slush), 0.92, 0.97);
    var color = vec3<f32>(0.0);
    var normal = vec3<f32>(0.0);
    var roughness = 0.0;
    var total = 0.0;
    for (var layer = 0u; layer < LAYERS; layer++) {
        let share = max(scores[layer] - highest + EDGE_SOFTNESS, 0.0) * step(0.002, weights[layer]);
        color += layers[layer].color * share;
        normal += layers[layer].normal * share;
        roughness += roughness_by_layer[layer] * share;
        total += share;
    }
    total = max(total, 0.0001);
    let broad_shade = 0.86 + 0.28 * value_noise(point * 0.31 + vec2<f32>(17.0, 5.0));
    pbr_input.material.base_color = vec4<f32>(color / total * broad_shade * in.color.r, 1.0);
    pbr_input.material.perceptual_roughness = roughness / total;
    let relief = mix(vec3<f32>(0.0, 1.0, 0.0), normal / total, ground.relief.x);
    let slope = normalize(in.world_normal);
    let rise = slope.xz / max(slope.y, 0.1) + relief.xz / max(relief.y, 0.1);
    pbr_input.N = normalize(vec3<f32>(rise.x, 1.0, rise.y));

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
