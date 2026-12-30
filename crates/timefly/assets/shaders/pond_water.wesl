// A landmark's lake or swimming pool (landmarks/pond.rs): dark deep water under small ripples that drift with a
// light breeze and mirror more of the sky the lower one looks over them. Model-space coordinates
// come in UV_0 (x, y) and UV_1.x (z), as in landmark_surface.wesl.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import package::noise::gradient_noise2_grad;

struct PondLook {
    // x: a ripple's length (m); y: how fast (m/s) it drifts; z: how steep it is.
    ripples: vec4<f32>,
    // rgb: the sky that the water mirrors; w: the shade floor's emissive.
    sky: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: PondLook;

// The slope of ripples `long` metres long at `p` that drift along `way`; ripples finer than a
// pixel of `pixel_m` are gone.
fn ripples(p: vec2<f32>, way: vec2<f32>, long: f32, pixel_m: f32, seed: u32) -> vec2<f32> {
    let q = (p - way * look.ripples.y * globals.time) / long;
    let cell = floor(q);
    let slope = gradient_noise2_grad(vec2<i32>(cell), q - cell, seed).yz;
    return slope * (1.0 - smoothstep(0.25 * long, long, pixel_m));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    var p = vec2<f32>(0.0);
    @if(VERTEX_UVS_A)
    p.x = in.uv.x;
    @if(VERTEX_UVS_B)
    p.y = in.uv_b.x;

    let long = max(look.ripples.x, 0.05);
    let pixel_m = max(length(dpdx(p)), length(dpdy(p)));
    let slope = look.ripples.z * (
        ripples(p, vec2<f32>(1.0, 0.35), long, pixel_m, 11u)
        + ripples(p, vec2<f32>(0.6, -0.8), 2.3 * long, pixel_m, 29u)
        + 0.6 * ripples(p, vec2<f32>(0.9, 0.7), 7.0 * long, pixel_m, 47u)
    );
    // The sides of the sheet keep their own normal.
    let level = smoothstep(0.7, 0.95, pbr_input.N.y);
    let n = normalize(pbr_input.N - level * vec3<f32>(slope.x, 0.0, slope.y));
    let facing = clamp(dot(n, pbr_input.V), 0.0, 1.0);
    // Wider than a still mirror's: the ripples too small to draw tilt some of the water to the sky.
    let mirrored = 0.05 + 0.95 * pow(1.0 - facing, 3.5);
    let colour = mix(pbr_input.material.base_color.rgb, look.sky.rgb, mirrored);

    pbr_input.N = n;
    // Clear water hides what is under it where it mirrors the sky.
    let hides = mix(pbr_input.material.base_color.a, 1.0, mirrored);
    pbr_input.material.base_color = vec4<f32>(colour, hides);
    pbr_input.material.emissive = vec4<f32>(colour * look.sky.w, pbr_input.material.emissive.a);
    pbr_input.material.perceptual_roughness = 0.22;

    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
