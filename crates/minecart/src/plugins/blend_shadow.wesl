// The shadow of what `blend.wesl` draws. While one size of a thing gives way to the next, both
// are there, some way in front of each other or behind, and each would throw patches of shadow
// on the other. So meanwhile what throws the shadow is moved away from the lamp by as much as
// the two may lie apart: they shade what is behind them both, and not each other.

import bevy_pbr::{
    prepass::io::{Vertex, decompress_vertex},
    render::{
        mesh_functions::{
            get_visibility_range_dither_level, get_world_from_local, mesh_position_local_to_world,
        },
        mesh_view_bindings::view,
        view_transformations::position_world_to_clip,
    },
};

// How far apart the two may lie, metres.
const APART: f32 = 2.0;
// Over this much of the change, at its beginning and at its end, the shadow moves.
const EASE: f32 = 0.25;

@vertex
fn vertex(vertex: Vertex) -> @builtin(position) vec4<f32> {
    let i = vertex.instance_index;
    let world = get_world_from_local(i);
    let local = decompress_vertex(vertex, i).position;
    var at = mesh_position_local_to_world(world, vec4(local, 1.0)).xyz;
    // 0 where it is there alone, 1 where it is all but gone.
    let gone = abs(f32(get_visibility_range_dither_level(i, world[3]))) / 16.0;
    let away = at - view.world_position;
    at += away * (APART * min(gone / EASE, 1.0) / max(length(away), 0.1));
    return position_world_to_clip(at);
}
