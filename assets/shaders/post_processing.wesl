import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0) var<uniform> resolution_and_palette: vec4<f32>;
@group(1) @binding(1) var<uniform> grading: vec4<f32>;
@group(1) @binding(2) var screen_texture: texture_2d<f32>;
@group(1) @binding(3) var screen_sampler: sampler;

const GAMMA: f32 = 2.2;

fn bayer_threshold(pixel: vec2<u32>) -> f32 {
    var matrix = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    let index = (pixel.y % 4u) * 4u + (pixel.x % 4u);
    return matrix[index] / 16.0 - 0.5;
}

const LUMA_WEIGHTS: vec3<f32> = vec3(0.2126, 0.7152, 0.0722);
const DARKNESS_KEPT_BELOW: f32 = 0.05;
const MAX_LIFT_GAIN: f32 = 2.5;

fn lift_shadows(perceptual: vec3<f32>, lift: f32) -> vec3<f32> {
    let luma = dot(perceptual, LUMA_WEIGHTS);
    let reach = smoothstep(0.0, DARKNESS_KEPT_BELOW, luma) * lift * (1.0 - luma);
    let lifted_luma = mix(luma, sqrt(luma), reach);
    let gain = min(lifted_luma / max(luma, 0.0001), MAX_LIFT_GAIN);
    return perceptual * gain;
}

const COLD_SHADOW_TINT: vec3<f32> = vec3(0.82, 0.94, 1.2);
const COLD_BELOW: f32 = 0.04;
const WARM_ABOVE: f32 = 0.3;

fn chill_shadows(perceptual: vec3<f32>, desaturation: f32, cooling: f32) -> vec3<f32> {
    let luma = dot(perceptual, LUMA_WEIGHTS);
    let darkness = 1.0 - smoothstep(COLD_BELOW, WARM_ABOVE, luma);
    let muted = mix(perceptual, vec3(luma), darkness * desaturation);
    return muted * mix(vec3(1.0), COLD_SHADOW_TINT, darkness * cooling);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let resolution = resolution_and_palette.xy;
    let color_levels = resolution_and_palette.z;
    let dither_strength = resolution_and_palette.w;
    let vignette_strength = grading.x;
    let shadow_lift = grading.y;
    let shadow_desaturation = grading.z;
    let shadow_cooling = grading.w;

    let pixel = floor(in.uv * resolution);
    let sample_uv = (pixel + 0.5) / resolution;
    let linear_color = textureSample(screen_texture, screen_sampler, sample_uv).rgb;

    let lifted = lift_shadows(pow(max(linear_color, vec3(0.0)), vec3(1.0 / GAMMA)), shadow_lift);
    let perceptual = chill_shadows(lifted, shadow_desaturation, shadow_cooling);

    let centered = in.uv - 0.5;
    let vignette = clamp(1.0 - dot(centered, centered) * vignette_strength * 2.0, 0.0, 1.0);

    let dithered = perceptual * vignette + bayer_threshold(vec2<u32>(pixel)) * dither_strength / color_levels;
    let quantized = floor(clamp(dithered, vec3(0.0), vec3(1.0)) * (color_levels - 1.0) + 0.5) / (color_levels - 1.0);

    return vec4(pow(quantized, vec3(GAMMA)), 1.0);
}
