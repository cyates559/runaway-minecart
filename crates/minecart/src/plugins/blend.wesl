// The game's flat timber and steel, lit just as the engine lights them; but where one size of a
// thing gives way to the next, the two share out the samples of every pixel between them, and
// the pixel comes out as a true blend of both. (The engine gives each whole pixel to one or the
// other, in a pattern of dots that stays put on the screen while the picture moves.)

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

// Four by four pixels, each with a number of its own from 0 to 15, neighbours far apart.
const ORDER: vec4<u32> = vec4(0x0a020800, 0x060e040c, 0x09010b03, 0x050d070f);

// The samples of a pixel that are this thing's. `fade` is the engine's: from 0 up to 16 for the
// size that goes, from -16 up to 0 for the one that comes, both at the same step at any moment;
// what the one has of a pixel the other has not.
//
// Half a sample more is had by every other pixel, like the black squares of a chessboard, and
// by the white ones in the next picture: so it is gone before the eye can hold on to it. With a
// single sample to a pixel there is no more to be done than the engine does, dots.
fn share(fade: i32, pixel: vec2<f32>) -> u32 {
    let samples = i32(constants::SAMPLES);
    let at = vec2<u32>(floor(pixel));
    var order = i32((ORDER[at.y % 4u] >> ((at.x % 4u) * 8u)) & 0xffu);
    if samples > 1 {
        order = i32((at.x + at.y + view.frame_count) % 2u) * 8 / samples;
    }
    var goes = 0u;
    let step = select(fade, fade + 16, fade < 0);
    for (var i = 0; i < samples; i++) {
        if step + i * (16 / samples) + order < 16 {
            goes |= 1u << u32(i);
        }
    }
    let all = (1u << u32(samples)) - 1u;
    return select(goes, all & ~goes, fade < 0);
}

struct Out {
    @location(0) color: vec4<f32>,
    @builtin(sample_mask) samples: u32,
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> Out {
    var out: Out;
    out.samples = 0xffffffffu;
@if(VISIBILITY_RANGE_DITHER) {
    if in.visibility_range_dither != 0 {
        out.samples = share(in.visibility_range_dither, in.position.xy);
        if out.samples == 0u {
            discard;
        }
    }
}
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(
        pbr.material.flags,
        pbr.material.alpha_cutoff,
        pbr.material.base_color,
    );
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
