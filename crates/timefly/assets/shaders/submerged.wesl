// What lies, grows and swims under water (`underwater/submerged.rs`): the plain painted surface,
// under the net of light the ripples cast. What is soft gives way to the water: a vertex sways by
// up to as many metres as its colour's alpha falls short of 1 (`Shapes::push`).

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::Vertex;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import package::daylight::{caustics, daylight_share};

struct SubmergedLook {
    // x: the least light a surface shows, over the full sun's (`BOULDER_SHADE_FLOOR`); y: how much
    // of the net of light it takes; z, w: unused.
    light: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: SubmergedLook;

// Where the water has carried a soft thing at `p` (render space), -1 to 1 along x and z: a slow
// swell that passes over the bed, and a quicker flutter of each leaf's own.
fn sway(p: vec3<f32>, t: f32) -> vec2<f32> {
    let swell = sin(0.9 * t - 0.42 * p.x - 0.27 * p.z);
    let across = sin(0.63 * t + 0.31 * p.x - 0.36 * p.z + 1.7);
    let flutter = sin(2.6 * t + 5.1 * p.x + 4.3 * p.z - 3.2 * p.y);
    return vec2<f32>(0.7 * swell + 0.16 * flutter, 0.5 * across + 0.16 * flutter);
}

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    var world = mesh_functions::mesh_position_local_to_world(
        world_from_local, vec4<f32>(in.position, 1.0),
    );
    let give = 1.0 - in.color.a;
    if give > 0.0 {
        let moved = give * sway(world.xyz, globals.time);
        world.x += moved.x;
        world.z += moved.y;
        // A leaf bows as it leans.
        world.y -= 0.3 * dot(moved, moved);
    }
    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(in.normal, in.instance_index);
    out.color = vec4<f32>(in.color.rgb, 1.0);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = in.instance_index;
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let albedo = pbr_input.material.base_color.rgb;
    var color = apply_pbr_lighting(pbr_input);
    let net = mix(1.0, caustics(in.world_position.xyz, pbr_input.N), look.light.y);
    color = vec4<f32>(
        max(color.rgb * net, albedo * look.light.x * daylight_share()), color.a,
    );
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
