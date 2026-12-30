// The ride, drawn into the top left corner of the picture, stretched over all of it: every pixel
// of the screen is a blend of the four drawn ones round it.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Stretch {
    size: vec2<f32>,
    percent: u32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
// (The engine's own sampler takes the nearest pixel, which comes out in blocks: not used.)
@group(0) @binding(1) var nearest: sampler;
@group(0) @binding(2) var<uniform> stretch: Stretch;

// (Not past the last pixel drawn: beyond it lies what was not.)
fn drawn(at: vec2<i32>) -> vec4<f32> {
    return textureLoad(picture, clamp(at, vec2(0), vec2<i32>(stretch.size) - 1), 0);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = in.uv * stretch.size - 0.5;
    let first = vec2<i32>(floor(at));
    let part = fract(at);
    let above = mix(drawn(first), drawn(first + vec2(1, 0)), part.x);
    let below = mix(drawn(first + vec2(0, 1)), drawn(first + vec2(1, 1)), part.x);
    return mix(above, below, part.y);
}
