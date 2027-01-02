// Waving flags on landmarks (landmarks/flag.rs): displaces each vertex in the flag's own
// (fly, down, side) frame with travelling wind waves, gust envelope, trailing-edge flutter,
// calm-air gravity drape, and inextensibility foreshortening, then computes the deformed normal
// analytically so ripples catch sunlight like fabric.
//
// Vertex layout (timefly_landmarks_kit::flags::mesh):
//   position: rest pose in model space
//   normal:   `side = fly × down` (so `down × side == fly`)
//   uv:       (u, v) in [0, 1]²
//   uv_b:     (signed_fly_m, hoist_m), negative x for top-pinned `Shape::Hanging` banners.

import bevy_pbr::render::forward_io::{Vertex, VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::daylight::daylight_share;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct FlagLook {
    // x: shade floor emissive scalar; y: wave amplitude (share of span);
    // z: base wave angular speed (rad/s at 5 m span); w: calm-air gravity sag (share of fly).
    cloth: vec4<f32>,
    // x: gust depth; y: trailing-edge flutter share; z: weave tile size (m); w: weave contrast.
    wind: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: FlagLook;

// Displacement in the flag's (fly, down, side) basis, in metres.
fn cloth_offset(
    u: f32,
    v: f32,
    fly_len: f32,
    hoist_len: f32,
    hanging: bool,
    seed: f32,
    time: f32,
) -> vec3<f32> {
    let span = select(fly_len, hoist_len, hanging);
    let freq = clamp(sqrt(5.0 / max(span, 0.5)), 0.55, 2.2);
    let omega = look.cloth.z * freq;
    let gust = clamp(
        0.75 + look.wind.x * (0.62 * sin(0.41 * time + seed) + 0.38 * sin(0.97 * time + 2.3 * seed)),
        0.35,
        1.15,
    );
    if hanging {
        let env = v * (0.25 + 0.75 * v);
        let w1 = sin(6.8 * v - 0.9 * u - omega * time + seed);
        let w2 = 0.40 * sin(13.0 * v + 2.2 * u - 1.65 * omega * time + 1.9 * seed);
        let flutter = look.wind.y * v * v * sin(21.0 * v - 2.8 * omega * time + 3.7 * seed);
        let side_m = hoist_len * look.cloth.y * gust * env * (0.55 + w1 + w2 + flutter);
        let lift_m = -0.22 * (side_m * side_m) / max(hoist_len * max(v, 0.2), 0.2);
        return vec3<f32>(0.0, lift_m, side_m);
    }
    let env = u * (0.28 + 0.72 * u);
    let w1 = sin(7.2 * u - 1.1 * v - omega * time + seed);
    let w2 = 0.42 * sin(13.5 * u + 2.4 * v - 1.68 * omega * time + 1.9 * seed);
    let flutter = look.wind.y * u * u * sin(23.0 * u - 3.1 * v - 2.9 * omega * time + 3.7 * seed);
    let drift = 0.18 * sin(0.29 * time + 0.7 * seed);
    let side_m = fly_len * look.cloth.y * gust * env * (w1 + w2 + flutter + drift);
    let sag_m = fly_len * look.cloth.w * (1.15 - 0.55 * gust) * u * u * (0.85 + 0.30 * v)
        + 0.08 * side_m * (0.5 - v);
    let pull_m = -0.22 * (side_m * side_m + 0.5 * sag_m * sag_m) / max(fly_len * max(u, 0.2), 0.2);
    return vec3<f32>(pull_m, sag_m, side_m);
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var uv = vec2<f32>(0.0);
    @if(VERTEX_UVS_A)
    uv = v.uv;
    var uv_b = vec2<f32>(1.0, 1.0);
    @if(VERTEX_UVS_B)
    uv_b = v.uv_b;

    let side = normalize(v.normal);
    let down = vec3<f32>(0.0, -1.0, 0.0);
    let fly = normalize(cross(down, side));
    let hanging = uv_b.x < 0.0;
    let fly_len = max(abs(uv_b.x), 0.05);
    let hoist_len = max(uv_b.y, 0.05);

    // Identical across every vertex of a single flag (Rect, Pennant, or Hanging).
    let hoist_xz = v.position.xz - fly.xz * (uv.x * fly_len);
    let seed = fract(sin(dot(hoist_xz, vec2<f32>(12.9898, 78.233))) * 43758.547) * 6.2831853;
    let time = globals.time;

    let eps = 0.01;
    let p0 = cloth_offset(uv.x, uv.y, fly_len, hoist_len, hanging, seed, time);
    let pu = cloth_offset(uv.x + eps, uv.y, fly_len, hoist_len, hanging, seed, time);
    let pv = cloth_offset(uv.x, uv.y + eps, fly_len, hoist_len, hanging, seed, time);

    let local_pos = v.position + fly * p0.x + down * p0.y + side * p0.z;
    let tu = vec3<f32>(fly_len * eps, 0.0, 0.0) + (pu - p0);
    let tv = vec3<f32>(0.0, hoist_len * eps, 0.0) + (pv - p0);
    let nb = normalize(cross(tu, tv));
    let local_normal = normalize(fly * nb.x + down * nb.y + side * nb.z);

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
    var uv_b = vec2<f32>(1.0, 1.0);
    @if(VERTEX_UVS_B)
    uv_b = in.uv_b;

    // Subtle anti-aliased woven cloth texture up close.
    let cloth_m = uv * vec2<f32>(abs(uv_b.x), uv_b.y);
    let tile = max(look.wind.z, 0.01);
    let foot = max(fwidth(cloth_m.x), fwidth(cloth_m.y));
    let weave_fade = 1.0 - smoothstep(0.2 * tile, tile, foot);
    let thread = sin(cloth_m.x * (6.2831853 / tile)) * sin(cloth_m.y * (6.2831853 / tile));
    let weave = 1.0 + look.wind.w * weave_fade * thread;

    let colour = clamp(pbr_input.material.base_color.rgb * weave, vec3<f32>(0.0), vec3<f32>(1.0));
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);
    pbr_input.material.emissive = vec4<f32>(colour * look.cloth.x * daylight_share(), 0.0);

    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
