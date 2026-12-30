// What is behind a shop's window (settlement/shops.rs): a room that stands inside a building
// with no hole in its wall, drawn as shop_glass.wesl says. The room's axes have the glass at z = 0
// with the room behind it, and each vertex carries its window: the middle along the front and half
// the width.
//
// The room comes lit (timefly_homes::light); here the glass mirrors some of the street's sky.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_functions::get_world_from_local;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;
import package::shop_glass::{seen_through, under_glass};

struct WindowLook {
    // x, y: the window's foot and head (m); z: how far off (m) rooms are gone; w: over how many
    // metres they fade.
    rect: vec4<f32>,
}

struct WindowOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: WindowLook;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> WindowOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = get_world_from_local(in.instance_index);
    let turn = mat3x3<f32>(place[0].xyz, place[1].xyz, place[2].xyz);
    let seen = seen_through(
        in.position.xy, in.world_position.xyz, place[3].xyz, turn, in.uv_b, look.rect);
    if !seen.through {
        discard;
    }
    let room = pbr_input.material.base_color;
    let colour = under_glass(room.rgb, seen.mirrored);

    var out: WindowOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(colour, room.a));
    out.depth = seen.depth;
    return out;
}
