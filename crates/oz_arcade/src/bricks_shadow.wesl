// The shadows of walls (see `bricks.rs`): leaves and flowers do not throw that of a full square.

import bevy_pbr::prepass::io as prepass_io;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var sheets: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var sheets_sampler: sampler;

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput) -> prepass_io::FragmentOutput {
    @if(MAY_DISCARD && VERTEX_UVS_A && VERTEX_UVS_B) {
        let sheet = i32(in.uv_b.x + 0.5);
        let paint = textureSample(sheets, sheets_sampler, in.uv, sheet);
        if (sheet > 0 && paint.a < 0.5) {
            discard;
        }
    }
    var out: prepass_io::FragmentOutput;
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}
@else
@fragment
fn fragment(in: prepass_io::VertexOutput) {
    @if(MAY_DISCARD && VERTEX_UVS_A && VERTEX_UVS_B) {
        let sheet = i32(in.uv_b.x + 0.5);
        let paint = textureSample(sheets, sheets_sampler, in.uv, sheet);
        if (sheet > 0 && paint.a < 0.5) {
            discard;
        }
    }
}
