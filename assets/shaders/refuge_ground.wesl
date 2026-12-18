import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::mesh_view_bindings::globals;

const MUD: u32 = 0u;
const DIRT: u32 = 1u;
const SNOW: u32 = 2u;
const GRAVEL: u32 = 3u;
const GRASS: u32 = 4u;
const LAYERS: u32 = 5u;
const TILE_METRES: f32 = 2.0;
const EDGE_RAGGEDNESS: f32 = 0.55;
const EDGE_SOFTNESS: f32 = 0.07;
const SHARPENING_BIAS: f32 = -0.5;
const REPEAT_BREAK_SCALE: f32 = 0.43;
const SLUSH_MUD_SHARE: f32 = 0.42;
const RUT_HALF_GAUGE: f32 = 0.6;
const RUT_HALF_WIDTH: f32 = 0.1;
const RUT_DEPTH: f32 = 0.044;
const RUT_LIP: f32 = 0.3;
const RUT_WOBBLE: f32 = 0.042;
const RUT_STEP: f32 = 0.02;
const RUT_PASSES: u32 = 4u;
const RUT_ROUTE_PHASE: f32 = 2.3;
const RUT_PASS_WEAR_SCALE: f32 = 0.52;
const RUT_PATCH_BROAD_SCALE: f32 = 0.75;
const RUT_PATCH_FINE_SCALE: f32 = 1.9;
const RUT_MUD_SHADE: f32 = 0.6;
const RUT_COLOR_SHARE: f32 = 0.72;
const RUT_WET_ROUGHNESS: f32 = 0.54;
const RUT_ROUGHNESS_SHARE: f32 = 0.9;
const PUDDLE_BLOB_SCALE: f32 = 0.55;
const PUDDLE_DETAIL_SCALE: f32 = 1.4;
const PUDDLE_SPOT_THRESHOLD: f32 = 0.64;
const PUDDLE_SPOT_SHARPNESS: f32 = 4.0;
const PUDDLE_HOLLOW_PULL: f32 = 0.3;
const PUDDLE_RUT_PATCH_SCALE: f32 = 0.8;
const PUDDLE_RUT_THRESHOLD: f32 = 0.4;
const PUDDLE_RUT_SHARPNESS: f32 = 3.5;
const PUDDLE_RAGGEDNESS: f32 = 0.25;
const PUDDLE_WET_MARGIN: f32 = 0.3;
const PUDDLE_WET_SHADE: f32 = 0.6;
const PUDDLE_WET_ROUGHNESS: f32 = 0.45;
const PUDDLE_SHORE: f32 = 0.06;
const WATER_DEEP_COLOR: vec3<f32> = vec3<f32>(0.022, 0.03, 0.036);
const WATER_SHALLOW_MUD: f32 = 0.35;
const WATER_SHALLOW_DEPTH: f32 = 0.35;
const WATER_ROUGHNESS: f32 = 0.1;
const WATER_FRAME_RATE: f32 = 12.0;
const RIPPLE_SCALE: f32 = 7.0;
const RIPPLE_STEP: f32 = 0.03;
const RIPPLE_STRENGTH: f32 = 0.05;
const GLINT_SCALE: f32 = 5.5;
const GLINT_WIDTH: f32 = 0.07;
const GLINT_STRENGTH: f32 = 0.05;
const GLINT_COLOR: vec3<f32> = vec3<f32>(0.55, 0.7, 0.78);
const ICE_REACH: f32 = 1.3;
const ICE_EDGE: f32 = 0.06;
const ICE_COLOR: vec3<f32> = vec3<f32>(0.42, 0.48, 0.53);
const ICE_CLOUD_SCALE: f32 = 2.6;
const ICE_ROUGHNESS: f32 = 0.3;
const ICE_CRUST_DEPTH: f32 = 0.14;
const ICE_CRUST_ROUGHNESS: f32 = 0.85;
const ICE_CRACK_SCALE: f32 = 2.2;
const ICE_CRACK_WIDTH: f32 = 0.035;
const ICE_CRACK_COLOR: vec3<f32> = vec3<f32>(0.7, 0.76, 0.8);
const RUT_ROUTE_STRENGTH = array<f32, 4>(1.0, 0.9, 0.8, 0.72);
const RUT_PASS_STRENGTH = array<f32, 4>(1.0, 0.75, 0.55, 0.4);
const RUT_PASS_BIAS = array<f32, 4>(0.0, 0.4, -0.45, 0.15);
const RUT_PASS_WAVE = array<f32, 4>(0.31, 0.47, 0.23, 0.39);
const RUT_PASS_PHASE = array<f32, 4>(0.0, 1.7, 3.9, 5.2);

struct GroundSettings {
    area: vec4<f32>,
    relief: vec4<f32>,
    rut_bounds: vec4<f32>,
    rut_ends: vec4<f32>,
    puddles: vec4<f32>,
    rut_points: array<vec4<f32>, 88>,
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

fn cell_edges(point: vec2<f32>) -> f32 {
    let cell = floor(point);
    var nearest = 10.0;
    var second = 10.0;
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            let neighbour = cell + vec2<f32>(f32(x), f32(y));
            let seed = neighbour + vec2<f32>(hash(neighbour), hash(neighbour + 17.0));
            let distance = length(point - seed);
            if distance < nearest {
                second = nearest;
                nearest = distance;
            } else if distance < second {
                second = distance;
            }
        }
    }
    return second - nearest;
}

fn ripple_height(point: vec2<f32>, time: f32) -> f32 {
    return value_noise(point * RIPPLE_SCALE + vec2<f32>(time * 0.4, time * 0.25))
        + value_noise(point * RIPPLE_SCALE * 1.33 - vec2<f32>(time * 0.3, -time * 0.35));
}

fn puddle_level(point: vec2<f32>, hollow: f32, rut: f32, wet_ground: f32, ragged: f32) -> f32 {
    let blobs = value_noise(point * PUDDLE_BLOB_SCALE + vec2<f32>(23.1, 7.9)) * 0.6
        + value_noise(point * PUDDLE_DETAIL_SCALE + vec2<f32>(3.3, 41.7)) * 0.4;
    let spot = (blobs + (hollow - 0.5) * PUDDLE_HOLLOW_PULL - PUDDLE_SPOT_THRESHOLD) * PUDDLE_SPOT_SHARPNESS;
    let rut_patch = value_noise(point * PUDDLE_RUT_PATCH_SCALE + vec2<f32>(31.7, 13.3));
    let groove = (clamp(rut, 0.0, 1.0) * rut_patch - PUDDLE_RUT_THRESHOLD) * PUDDLE_RUT_SHARPNESS;
    let level = max(spot, groove) + (ragged - 0.5) * PUDDLE_RAGGEDNESS;
    return mix(-1.0, level, wet_ground);
}

fn sample_layer(layer: u32, uv: vec2<f32>, turned_share: f32) -> LayerSample {
    let turned_uv = vec2<f32>(uv.y, -uv.x) + vec2<f32>(0.375, 0.625);
    let straight = textureSampleBias(layer_colors, layer_sampler, uv, layer, SHARPENING_BIAS);
    let turned = textureSampleBias(layer_colors, layer_sampler, turned_uv, layer, SHARPENING_BIAS);
    let straight_normal = textureSampleBias(layer_normals, layer_sampler, uv, layer, SHARPENING_BIAS).xyz * 2.0 - 1.0;
    let turned_normal = textureSampleBias(layer_normals, layer_sampler, turned_uv, layer, SHARPENING_BIAS).xyz * 2.0 - 1.0;
    let share = smoothstep(0.46, 0.54, turned_share + (turned.a - straight.a) * 0.3);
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

fn route_grooves(point: vec2<f32>, begin: u32, end: u32, route: f32) -> vec2<f32> {
    var closest = 1000.0;
    var lateral = 0.0;
    var along = 0.0;
    var spread = 0.0;
    var past_an_end = false;
    for (var index = begin + 1u; index < end; index++) {
        let start = ground.rut_points[index - 1u];
        let finish = ground.rut_points[index];
        let course = finish.xy - start.xy;
        let reach = dot(point - start.xy, course) / max(dot(course, course), 0.0001);
        let share = clamp(reach, 0.0, 1.0);
        let away = point - start.xy - course * share;
        let distance = length(away);
        if distance < closest {
            closest = distance;
            lateral = sign(course.x * away.y - course.y * away.x) * distance;
            along = mix(start.z, finish.z, share);
            spread = mix(start.w, finish.w, share);
            past_an_end = (index == begin + 1u && reach < 0.0) || (index + 1u == end && reach > 1.0);
        }
    }
    if past_an_end || closest > RUT_HALF_GAUGE + RUT_HALF_WIDTH * 3.0 + spread {
        return vec2<f32>(0.0);
    }
    let wobble = (value_noise(point * 3.1 + route * 7.3) - 0.5) * RUT_WOBBLE;
    var sunk = 0.0;
    var lip = 0.0;
    for (var trip = 0u; trip < RUT_PASSES; trip++) {
        let phase = RUT_PASS_PHASE[trip] + route * RUT_ROUTE_PHASE;
        let drift = RUT_PASS_BIAS[trip] + 0.55 * sin(along * RUT_PASS_WAVE[trip] + phase);
        let center = lateral - spread * clamp(drift, -1.0, 1.0);
        let groove = min(abs(center - RUT_HALF_GAUGE), abs(center + RUT_HALF_GAUGE)) + wobble;
        let pass_wear = 0.45 + 0.55 * smoothstep(
            0.2,
            0.65,
            value_noise(vec2<f32>(along * RUT_PASS_WEAR_SCALE + phase * 2.3, f32(trip) * 3.7 + route * 6.1)),
        );
        let strength = RUT_PASS_STRENGTH[trip] * RUT_ROUTE_STRENGTH[u32(route)] * pass_wear;
        sunk = max(sunk, strength * (1.0 - smoothstep(RUT_HALF_WIDTH * 0.3, RUT_HALF_WIDTH * 1.05, groove)));
        lip = max(lip, strength * smoothstep(RUT_HALF_WIDTH * 0.8, RUT_HALF_WIDTH * 1.3, groove)
            * (1.0 - smoothstep(RUT_HALF_WIDTH * 1.3, RUT_HALF_WIDTH * 2.4, groove)));
    }
    return vec2<f32>(sunk, lip);
}

fn rut_profile(point: vec2<f32>) -> f32 {
    var sunk = 0.0;
    var lip = 0.0;
    var begin = 0u;
    for (var path = 0u; path < 4u; path++) {
        let end = u32(ground.rut_ends[path]);
        let grooves = route_grooves(point, begin, end, f32(path));
        sunk = max(sunk, grooves.x);
        lip = max(lip, grooves.y);
        begin = end;
    }
    let broad_patch = value_noise(point * RUT_PATCH_BROAD_SCALE + vec2<f32>(11.3, 4.7));
    let fine_patch = value_noise(point * RUT_PATCH_FINE_SCALE + vec2<f32>(2.9, 19.1));
    let patch_keep = smoothstep(0.18, 0.52, broad_patch * 0.65 + fine_patch * 0.35);
    return (sunk - RUT_LIP * lip * (1.0 - sunk)) * patch_keep;
}

fn near_the_ruts(point: vec2<f32>) -> bool {
    return ground.rut_ends.w > 1.0 && all(point >= ground.rut_bounds.xy) && all(point <= ground.rut_bounds.zw);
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

    let ground_softness = clamp(
        mud + snow * 0.95 + weights[DIRT] * 0.72 + weights[GRAVEL] * 0.55 + weights[GRASS] * 0.65,
        0.55,
        1.0,
    );
    var rut = 0.0;
    var rut_slope = vec2<f32>(0.0);
    if near_the_ruts(point) {
        rut = rut_profile(point) * ground_softness;
        rut_slope = vec2<f32>(
            rut_profile(point + vec2<f32>(RUT_STEP, 0.0)) * ground_softness - rut,
            rut_profile(point + vec2<f32>(0.0, RUT_STEP)) * ground_softness - rut,
        ) * RUT_DEPTH / RUT_STEP;
    }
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
    let rut_mud = layers[MUD].color * RUT_MUD_SHADE * total;
    color = mix(color, rut_mud, clamp(rut, 0.0, 1.0) * RUT_COLOR_SHARE);
    roughness = mix(roughness, RUT_WET_ROUGHNESS * total, clamp(rut, 0.0, 1.0) * RUT_ROUGHNESS_SHARE);
    let broad_shade = 0.86 + 0.28 * value_noise(point * 0.31 + vec2<f32>(17.0, 5.0));
    var albedo = color / total * broad_shade * in.color.r;
    var surface_roughness = roughness / total;
    let relief = mix(vec3<f32>(0.0, 1.0, 0.0), normal / total, ground.relief.x);
    let slope = normalize(in.world_normal);
    let rise = slope.xz / max(slope.y, 0.1) + relief.xz / max(relief.y, 0.1) + rut_slope;
    var surface_normal = normalize(vec3<f32>(rise.x, 1.0, rise.y));

    let hollow = 1.0 - smoothstep(0.78, 1.02, in.color.r);
    let wet_ground = smoothstep(0.35, 0.7, mud + weights[DIRT] * 0.4) * (1.0 - smoothstep(0.45, 0.8, snow));
    let level = puddle_level(point, hollow, rut, wet_ground, layers[MUD].height);
    if level > -PUDDLE_WET_MARGIN {
        let wet = smoothstep(-PUDDLE_WET_MARGIN, 0.0, level);
        albedo *= mix(1.0, PUDDLE_WET_SHADE, wet);
        surface_roughness = mix(surface_roughness, PUDDLE_WET_ROUGHNESS, wet);
        let water = smoothstep(0.0, PUDDLE_SHORE, level);
        if water > 0.0 {
            let time = floor(globals.time * WATER_FRAME_RATE) / WATER_FRAME_RATE;
            let ripple = ripple_height(point, time);
            let ripple_slope = vec2<f32>(
                ripple_height(point + vec2<f32>(RIPPLE_STEP, 0.0), time) - ripple,
                ripple_height(point + vec2<f32>(0.0, RIPPLE_STEP), time) - ripple,
            ) * RIPPLE_STRENGTH / RIPPLE_STEP;
            let glint = 1.0 - smoothstep(0.0, GLINT_WIDTH, cell_edges(point * GLINT_SCALE + vec2<f32>(time * 0.11, time * 0.07)));
            let shallow = layers[MUD].color * WATER_SHALLOW_MUD * in.color.r;
            let liquid = mix(shallow, WATER_DEEP_COLOR, smoothstep(0.0, WATER_SHALLOW_DEPTH, level)) + GLINT_COLOR * glint * GLINT_STRENGTH;
            let warmth = length(point - ground.puddles.xy);
            let freeze = smoothstep(ground.puddles.z, ground.puddles.w, warmth);
            let ice = (1.0 - smoothstep(freeze * ICE_REACH - ICE_EDGE, freeze * ICE_REACH + ICE_EDGE, level)) * smoothstep(0.0, 0.08, freeze);
            let cloud = smoothstep(0.25, 0.8, value_noise(point * ICE_CLOUD_SCALE + vec2<f32>(5.1, 9.7)));
            let crack = 1.0 - smoothstep(0.0, ICE_CRACK_WIDTH, cell_edges(point * ICE_CRACK_SCALE + vec2<f32>(37.0, 11.0)));
            let crust = 1.0 - smoothstep(0.0, ICE_CRUST_DEPTH, level);
            var frozen = mix(WATER_DEEP_COLOR, ICE_COLOR, 0.35 + 0.4 * cloud);
            frozen = mix(frozen, ICE_CRACK_COLOR, crack * 0.6);
            frozen = mix(frozen, layers[SNOW].color, crust);
            let frozen_roughness = mix(ICE_ROUGHNESS, ICE_CRUST_ROUGHNESS, crust);
            albedo = mix(albedo, mix(liquid, frozen, ice), water);
            surface_roughness = mix(surface_roughness, mix(WATER_ROUGHNESS, frozen_roughness, ice), water);
            let still_normal = normalize(vec3<f32>(ripple_slope.x * (1.0 - ice), 1.0, ripple_slope.y * (1.0 - ice)));
            surface_normal = normalize(mix(surface_normal, still_normal, water));
        }
    }
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0);
    pbr_input.material.perceptual_roughness = surface_roughness;
    pbr_input.N = surface_normal;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
