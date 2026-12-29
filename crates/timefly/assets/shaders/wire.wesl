// The wires of power lines (settlement/power.rs): each a ribbon along its sagging way, turned to
// the viewer and lit as the round thing it is. One thinner than a pixel is drawn a pixel wide and as
// much fainter, so that a line across a valley neither flickers nor thickens.

import bevy_pbr::render::mesh_functions::{get_world_from_local, mesh_position_local_to_world};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;
import bevy_pbr::render::pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::daylight::daylight_share;

struct WireLook {
    // rgb: the metal in the full sun; w: how much of that its shaded side keeps.
    metal: vec4<f32>,
    // xyz: towards the sun; w: how much stronger than its share of a pixel a far wire shows.
    sun: vec4<f32>,
    // x: from how far (m) it fades, and y: by where it has gone.
    fades: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: WireLook;

struct Vertex {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    // The way the wire runs here.
    @location(1) along: vec3<f32>,
    // x: the ribbon's side, -1 or 1; y: the wire's radius (m).
    @location(2) side: vec2<f32>,
}

struct Ribbon {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    // xyz: across the ribbon as it is seen; w: which side of it, -1 to 1.
    @location(1) across: vec4<f32>,
    // How much of its pixels it fills.
    @location(2) fills: f32,
}

@vertex
fn vertex(v: Vertex) -> Ribbon {
    let world_from_local = get_world_from_local(v.instance);
    var world = mesh_position_local_to_world(world_from_local, vec4<f32>(v.position, 1.0)).xyz;
    let along = normalize((world_from_local * vec4<f32>(v.along, 0.0)).xyz);
    let ray = view.world_position - world;
    let range = length(ray);
    let across = normalize(cross(along, ray / max(range, 1e-3)) + vec3<f32>(0.0, 1e-5, 0.0));
    let pixel = 2.0 * range / (view.clip_from_view[1][1] * view.viewport.w);
    let drawn = max(v.side.y, 0.7 * pixel);
    world += across * (v.side.x * drawn);

    var out: Ribbon;
    out.position = position_world_to_clip(world);
    out.world = world;
    out.across = vec4<f32>(across, v.side.x);
    let share = v.side.y / drawn;
    out.fills = pow(share, look.sun.w) * (1.0 - smoothstep(look.fades.x, look.fades.y, range));
    return out;
}

@fragment
fn fragment(in: Ribbon) -> @location(0) vec4<f32> {
    let ray = normalize(view.world_position - in.world);
    let side = clamp(in.across.w, -1.0, 1.0);
    let normal = normalize(in.across.xyz) * side + ray * sqrt(1.0 - side * side);
    // The strands scatter the light along the wire as well.
    let lit = mix(look.metal.w, 1.0, saturate(0.25 + 0.75 * dot(normal, look.sun.xyz)));

    var fogged = pbr_input_new();
    fogged.frag_coord = in.position;
    fogged.world_position = vec4<f32>(in.world, 1.0);
    fogged.material.flags = STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    let colour = look.metal.rgb * lit * daylight_share();
    return main_pass_post_lighting_processing(fogged, vec4<f32>(colour, in.fills));
}
