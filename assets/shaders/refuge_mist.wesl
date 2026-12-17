import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::{frag_coord_to_ndc, position_ndc_to_world};
import bevy_pbr::prepass::utils::prepass_depth;

const MAX_WARM_LIGHTS: u32 = 8u;
const MAX_FOOTPRINTS: u32 = 16u;
const MAX_STEPS: i32 = 24;

struct MistSettings {
    moonlit_color: vec4<f32>,
    motion: vec4<f32>,
    shape: vec4<f32>,
    center: vec4<f32>,
    half_extents: vec4<f32>,
    warm_positions: array<vec4<f32>, 8>,
    warm_colors: array<vec4<f32>, 8>,
    footprint_placements: array<vec4<f32>, 16>,
    footprint_sizes: array<vec4<f32>, 16>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mist: MistSettings;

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
    let bottom = mix(near_bottom, far_bottom, blend.z);
    let top = mix(near_top, far_top, blend.z);
    return mix(bottom, top, blend.y);
}

fn distance_to_footprint(point: vec2<f32>, index: u32) -> f32 {
    let placement = mist.footprint_placements[index];
    let size = mist.footprint_sizes[index];
    let offset = point - placement.xy;
    if size.z < 0.5 {
        return length(offset) - size.x;
    }
    let turn = vec2<f32>(cos(placement.z), sin(placement.z));
    let local = vec2<f32>(offset.x * turn.x - offset.y * turn.y, offset.x * turn.y + offset.y * turn.x);
    let outside = abs(local) - size.xy;
    return length(max(outside, vec2<f32>(0.0))) + min(max(outside.x, outside.y), 0.0);
}

fn open_ground(point: vec2<f32>) -> f32 {
    let clearance = mist.shape.w;
    var openness = 1.0;
    for (var index = 0u; index < MAX_FOOTPRINTS; index++) {
        if mist.footprint_placements[index].w <= 0.0 {
            break;
        }
        openness *= smoothstep(0.0, clearance, distance_to_footprint(point, index));
    }
    return openness;
}

fn two_octave_noise(point: vec3<f32>) -> f32 {
    return (value_noise(point) * 2.0 + value_noise(point * 2.07 + vec3<f32>(1.7, 9.2, 3.1))) / 3.0;
}

fn drift_layer(
    ground: vec2<f32>,
    height: f32,
    time: f32,
    turn: f32,
    speed: f32,
    elongation: f32,
    scale: f32,
    offset: f32,
) -> f32 {
    let wind = normalize(mist.motion.xy);
    let along = vec2<f32>(
        wind.x * cos(turn) - wind.y * sin(turn),
        wind.x * sin(turn) + wind.y * cos(turn),
    );
    let gust = 2.5 * sin(time * 0.07 + offset) + 1.2 * sin(time * 0.19 + offset * 2.3);
    let travelled = length(mist.motion.xy) * (time * speed + gust);
    let moved = ground - along * travelled;
    let stretch = sqrt(elongation);
    let downwind = dot(moved, along) / stretch;
    let crosswind = dot(moved, vec2<f32>(-along.y, along.x)) * stretch;
    let point = vec3<f32>(downwind, height, crosswind) * scale * mist.shape.y;
    return two_octave_noise(point + vec3<f32>(offset, time * 0.02, offset * 0.53));
}

fn mist_density(point: vec3<f32>, time: f32, openness: f32) -> f32 {
    let elongation = mist.motion.z;
    let bend = vec2<f32>(
        value_noise(vec3<f32>(point.xz * 0.16, time * 0.03)),
        value_noise(vec3<f32>(point.xz * 0.16 + 7.3, time * 0.025 + 3.1)),
    ) - 0.5;
    let ground = point.xz + bend * vec2<f32>(2.4, 1.2);
    let streaks = drift_layer(ground, point.y, time, 0.0, 1.0, elongation, 1.0, 0.0);
    let banks = drift_layer(ground, point.y, time, -0.05, 0.55, elongation * 0.35, 0.7, 11.0);
    let wisps = drift_layer(ground, point.y, time, 0.04, 1.6, elongation * 2.0, 1.7, 23.0);
    let regions = vec2<f32>(
        value_noise(vec3<f32>(point.xz * 0.07 + vec2<f32>(time * 0.012, -time * 0.009), 0.5)),
        value_noise(vec3<f32>(point.xz * 0.09 + vec2<f32>(-time * 0.01, time * 0.007), 4.5)),
    );
    let streak_share = smoothstep(0.3, 0.7, regions.x);
    let wisp_share = smoothstep(0.5, 0.8, regions.y);
    let shape = mix(banks, streaks, streak_share) + (wisps - 0.4) * 0.6 * wisp_share;
    let threshold = mix(0.42, 0.56, regions.y);
    let relative = point - mist.center.xyz;
    let margin = abs(relative.xz) - (mist.half_extents.xz - mist.shape.z);
    let edge = 1.0 - smoothstep(0.0, mist.shape.z, max(margin.x, margin.y));
    let height = clamp(0.5 + relative.y / (mist.half_extents.y * 2.0), 0.0, 1.0);
    let ground_hug = (1.0 - smoothstep(0.0, 1.0, height)) * smoothstep(0.0, 0.05, height);
    let breathing = 0.85 + 0.15 * sin(time * 0.27 + point.x * 0.11);
    return clamp((shape - threshold) * 3.2, 0.0, 1.0) * edge * ground_hug * breathing * openness;
}

fn mist_color(point: vec3<f32>) -> vec3<f32> {
    var color = mist.moonlit_color.rgb;
    for (var index = 0u; index < MAX_WARM_LIGHTS; index++) {
        let light = mist.warm_positions[index];
        if light.w <= 0.0 {
            continue;
        }
        let closeness = distance(point, light.xyz) / light.w;
        color += mist.warm_colors[index].rgb / (1.0 + closeness * closeness * 4.0);
    }
    return color;
}

fn box_span(origin: vec3<f32>, direction: vec3<f32>) -> vec2<f32> {
    let low = (mist.center.xyz - mist.half_extents.xyz - origin) / direction;
    let high = (mist.center.xyz + mist.half_extents.xyz - origin) / direction;
    let nearest = min(low, high);
    let farthest = max(low, high);
    let entry = max(max(nearest.x, nearest.y), max(nearest.z, 0.0));
    let exit = min(min(farthest.x, farthest.y), farthest.z);
    return vec2<f32>(entry, exit);
}

fn scene_distance(frag_coord: vec4<f32>, origin: vec3<f32>) -> f32 {
    @if(DEPTH_PREPASS) {
        let depth = prepass_depth(frag_coord, 0u);
        if depth > 0.0 {
            let ndc = frag_coord_to_ndc(frag_coord);
            let surface = position_ndc_to_world(vec3<f32>(ndc.xy, depth));
            return distance(origin, surface);
        }
    }
    return 1.0e6;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let origin = view.world_position;
    let direction = normalize(in.world_position.xyz - origin);
    let span = box_span(origin, direction);
    let start = span.x;
    let end = min(span.y, scene_distance(in.position, origin));
    if end <= start {
        discard;
    }
    let steps = i32(mist.motion.w);
    let step_length = (end - start) / f32(steps);
    let jitter = hash(vec3<f32>(in.position.xy, 0.0));
    let time = globals.time;
    var transmittance = 1.0;
    var gathered = vec3<f32>(0.0);
    for (var step = 0; step < MAX_STEPS; step++) {
        if step >= steps || transmittance < 0.02 {
            break;
        }
        let point = origin + direction * (start + (f32(step) + jitter) * step_length);
        let openness = open_ground(point.xz);
        if openness <= 0.0 {
            continue;
        }
        let density = mist_density(point, time, openness) * mist.shape.x;
        if density <= 0.0 {
            continue;
        }
        let absorbed = 1.0 - exp(-density * step_length);
        gathered += transmittance * absorbed * mist_color(point);
        transmittance *= 1.0 - absorbed;
    }
    return vec4<f32>(gathered, 1.0 - transmittance);
}
