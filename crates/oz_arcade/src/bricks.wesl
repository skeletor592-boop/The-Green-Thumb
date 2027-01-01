// Walls of blocks (see `bricks.rs`). The second UV holds the number of the picture and the shade
// of the corner, the vertex color what lamps give (red, green, blue) and how much of the sky is seen.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types,
    mesh_view_bindings::view,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var sheets: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var sheets_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<uniform> strength: vec4<f32>;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let sheet = i32(in.uv_b.x + 0.5);
    let light = in.color;
    var white = in;
    white.color = vec4<f32>(1.0);
    var pbr = pbr_input_from_standard_material(white, is_front);

    // (Asked for before any branch: how large a pixel is there is only known here.)
    var paint = textureSample(sheets, sheets_sampler, in.uv, sheet);
    if (sheet == 0) {
        let both = floor(in.uv.x);
        let c = vec3<f32>(floor(both / 256.0), both % 256.0, floor(in.uv.y)) / 255.0;
        paint = vec4<f32>(c * c, 1.0);
    }
    let shade = min(in.uv_b.y, 1.0);
    let shine = max(in.uv_b.y - 1.0, 0.0);
    pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * paint.rgb * shade, pbr.material.base_color.a * paint.a);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);

    // Corner by corner light fades in even steps; to the eye it halves with each of them.
    let sky = light.a * light.a * (3.0 - 2.0 * light.a);
    // (A lamp far off is a weaker one, not a redder one.)
    let warm = mix(vec3<f32>(max(light.r, max(light.g, light.b))), light.rgb, 0.5);
    let lamps = warm * warm * strength.x;
    pbr.diffuse_occlusion *= vec3<f32>(sky);
    pbr.specular_occlusion *= sky;
    // The sun is held back by its shadows where it has them; far away and without them, by this.
    pbr.directional_shadow_factor *= smoothstep(0.0, 0.4, light.a);
    let own = pbr.material.base_color.rgb * (lamps + strength.y) + paint.rgb * shine;
    pbr.material.emissive = vec4<f32>(own, 0.0);

    var out: FragmentOutput;
    let lit = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, lit);
    // The haze is bright from the sky; there is none in a cave.
    if (light.a < 0.5) {
        let far = length(in.world_position.xyz - view.world_position);
        let haze = max(smoothstep(0.0, 0.5, light.a), smoothstep(30.0, 80.0, far));
        pbr.material.flags &= ~pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
        out.color = mix(main_pass_post_lighting_processing(pbr, lit), out.color, haze);
    }
    return out;
}
