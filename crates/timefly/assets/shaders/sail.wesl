// Billowing sails on sailboats and sailing ships (ships/mod.rs): displaces cloth vertices along
// their rest normal with slow gust breathing and higher-frequency leech flutter while keeping
// masts, yards, booms, gaffs, stays, and junk battens completely rigid (`uv == vec2(0.0)`).
//
// Vertex layout (timefly_ships::meshes::Sail + ships/mod.rs::sail_mesh):
//   position: rest pose in mast-local space
//   normal:   smooth cloth normal (yards stay rigid)
//   uv:       (belly_give, leech_flutter) in [0, 1]²; (0, 0) on spars/battens
//   uv_b:     (span_m, travel_phase)
//   color:    white on cloth, linear(spar)/linear(cloth) on yards

import bevy_pbr::render::forward_io::{Vertex, VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::view_transformations::position_world_to_clip;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct SailLook {
    // x: reserved; y: belly breathing amplitude (share of span);
    // z: base wave angular speed (rad/s at 5 m span); w: panel seam contrast.
    cloth: vec4<f32>,
    // x: gust depth; y: leech flutter amplitude ratio; z: canvas weave tile (m); w: weave contrast.
    wind: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: SailLook;

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var uv = vec2<f32>(0.0);
    @if(VERTEX_UVS_A)
    uv = v.uv;
    var uv_b = vec2<f32>(1.0, 0.0);
    @if(VERTEX_UVS_B)
    uv_b = v.uv_b;

    var seed = 0.0;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    {
        seed = f32(mesh_functions::get_tag(v.instance_index) & 0xffffu) * 0.0173;
    }

    var local_pos = v.position;
    var local_normal = normalize(v.normal);
    if uv.x > 0.0 || uv.y > 0.0 {
        let span = max(uv_b.x, 0.5);
        let freq = clamp(sqrt(5.0 / span), 0.55, 2.0);
        let omega = look.cloth.z * freq;
        let t = globals.time;
        let gust = 0.62 * sin(0.52 * t + seed) + 0.38 * sin(1.13 * t + 2.1 * seed);
        let belly_m = uv.x * span * look.cloth.y * (0.35 + look.wind.x * gust);
        let p = uv_b.y;
        let a1 = 6.5 * p - omega * t + seed;
        let a2 = 13.0 * p - 1.75 * omega * t + 2.3 * seed;
        let rip_amp = (0.22 * uv.x + look.wind.y * uv.y) * span * look.cloth.y;
        let ripple_m = rip_amp * (sin(a1) + 0.45 * sin(a2));
        let d_rip_dp = rip_amp * (6.5 * cos(a1) + 5.85 * cos(a2));
        local_pos = v.position + local_normal * (belly_m + ripple_m);

        let up_ref = select(
            vec3<f32>(0.0, 1.0, 0.0),
            vec3<f32>(1.0, 0.0, 0.0),
            abs(local_normal.y) > 0.92,
        );
        let t_dir = normalize(cross(up_ref, local_normal));
        local_normal = normalize(local_normal - t_dir * clamp(d_rip_dp / span, -0.45, 0.45));
    }

    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    out.world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(local_pos, 1.0),
    );
    out.position = position_world_to_clip(out.world_position.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(local_normal, v.instance_index);
    @if(VERTEX_UVS_A)
    out.uv = uv;
    @if(VERTEX_UVS_B)
    out.uv_b = uv_b;
    @if(VERTEX_COLORS)
    out.color = v.color;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = v.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        v.instance_index,
        world_from_local[3],
    );
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    var uv = vec2<f32>(0.0);
    @if(VERTEX_UVS_A)
    uv = in.uv;
    var uv_b = vec2<f32>(1.0, 0.0);
    @if(VERTEX_UVS_B)
    uv_b = in.uv_b;

    let cloth_m = uv_b.y * max(uv_b.x, 0.5);
    let world_y = in.world_position.y;
    let foot = max(fwidth(cloth_m), fwidth(world_y));
    let tile = max(look.wind.z, 0.01);
    let weave_fade = 1.0 - smoothstep(0.2 * tile, tile, foot);
    let seam_fade = 1.0 - smoothstep(0.08, 0.45, foot);

    let cloth_mask = smoothstep(0.0, 0.04, uv.x + uv.y);
    let seam_d = abs(fract(cloth_m * 1.4) - 0.5) * 16.0;
    let seam = exp(-seam_d * seam_d);
    let thread = sin(cloth_m * (6.2831853 / tile)) * sin(world_y * (6.2831853 / tile));
    let mod_factor = 1.0 - cloth_mask * (look.cloth.w * seam_fade * seam)
        + cloth_mask * (look.wind.w * weave_fade * thread);

    let colour = clamp(pbr_input.material.base_color.rgb * mod_factor, vec3<f32>(0.0), vec3<f32>(1.0));
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);

    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
