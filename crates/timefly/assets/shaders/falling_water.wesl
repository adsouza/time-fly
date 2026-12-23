// Falling water on landmarks (landmarks/falls.rs): white water that runs down its sheet in long
// strands, two layers at different speeds, with the darker water and wet rock behind showing
// between them. Model-space coordinates come in UV_0 (x, y) and UV_1.x (z), as in
// landmark_surface.wesl. On a level face the same field only changes with time, so a pool at a
// fall's foot boils.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import package::noise::gradient_noise3;

struct FallsLook {
    // x, y: how fast (m/s) the two layers of strands fall; z: a strand's width (m); w: how many
    // times longer than wide it is.
    strands: vec4<f32>,
    // rgb: what of the water's colour is left between the strands; w: the shade floor's emissive.
    gaps: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: FallsLook;

// Strands `width` metres wide at `p`, which have fallen at `speed` for `globals.time` seconds.
fn strands(p: vec3<f32>, speed: f32, width: f32, seed: u32) -> f32 {
    let q = vec3<f32>(p.x, (p.y + speed * globals.time) / look.strands.w, p.z) / width;
    let cell = floor(q);
    return gradient_noise3(vec3<i32>(cell), q - cell, seed);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    var p = vec3<f32>(0.0);
    @if(VERTEX_UVS_A)
    p = vec3<f32>(in.uv, 0.0);
    @if(VERTEX_UVS_B)
    p.z = in.uv_b.x;

    let width = max(look.strands.z, 0.05);
    let pixel_m = max(fwidth(p.x), max(fwidth(p.y) / look.strands.w, fwidth(p.z)));
    let fine = strands(p, look.strands.y, width, 7u) * (1.0 - smoothstep(0.3 * width, width, pixel_m));
    let wide = strands(p, look.strands.x, 3.5 * width, 23u)
        * (1.0 - smoothstep(width, 3.5 * width, pixel_m));
    let white = smoothstep(-0.42, 0.30, 0.6 * fine + 0.8 * wide + 0.12);

    let colour = pbr_input.material.base_color.rgb * mix(look.gaps.rgb, vec3<f32>(1.0), white);
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);
    pbr_input.material.emissive = vec4<f32>(colour * look.gaps.w, pbr_input.material.emissive.a);
    pbr_input.material.perceptual_roughness = mix(0.35, 0.9, white);

    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
