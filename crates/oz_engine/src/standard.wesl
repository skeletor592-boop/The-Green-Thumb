// `StandardMaterial`, under the light of `lean.wgsl`: a colour, a picture for it if it has one,
// how rough and how metallic, and what it gives off. Put in the place of Bevy's own.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_bindings::mesh,
    mesh_view_bindings::view,
    pbr_bindings,
    pbr_functions::{alpha_discard, prepare_world_normal},
    pbr_types,
};
import oz_engine::lean::{Skin, Seen, painted};

@if(BINDLESS) import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d};

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(BINDLESS)
    let slot = mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    @if(BINDLESS)
    let it = &pbr_bindings::material_array[pbr_bindings::material_indices[slot].material];
    @if(!BINDLESS)
    let it = &pbr_bindings::material;
    let flags = (*it).flags;
    var color = (*it).base_color;
    @if(VERTEX_COLORS)
    color *= in.color;
    @if(VERTEX_UVS_A)
    if ((flags & pbr_types::STANDARD_MATERIAL_FLAGS_BASE_COLOR_TEXTURE_BIT) != 0u) {
        let uv = ((*it).uv_transform * vec3<f32>(in.uv, 1.0)).xy;
        @if(BINDLESS)
        color *= textureSampleBias(bindless_textures_2d[pbr_bindings::material_indices[slot].base_color_texture], bindless_samplers_filtering[pbr_bindings::material_indices[slot].base_color_sampler], uv, view.mip_bias);
        @if(!BINDLESS)
        color *= textureSampleBias(pbr_bindings::base_color_texture, pbr_bindings::base_color_sampler, uv, view.mip_bias);
    }
    color = alpha_discard(flags, (*it).alpha_cutoff, color);

    let n = prepare_world_normal(in.world_normal, (flags & pbr_types::STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) != 0u, is_front);
    let skin = Skin(color, (*it).emissive, (*it).reflectance, (*it).metallic, (*it).perceptual_roughness, flags);
    var out: FragmentOutput;
    out.color = painted(skin, Seen(in.position, in.world_position, n, normalize(n), in.instance_index));
    return out;
}
