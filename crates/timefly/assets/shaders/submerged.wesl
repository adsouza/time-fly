// What lies, grows and swims under water (`underwater/submerged.rs`): the plain painted surface,
// under the net of light the ripples cast.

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
