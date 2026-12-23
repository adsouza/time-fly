// A plain material's surface seen from under the water (`underwater/drowned.rs`): its own colour,
// grown over, with its shade floor sunk to the daylight there is and the ripples' light over it.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import package::daylight::{caustics, daylight_share};
import package::growth::grown;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct DrownedLook {
    // x: how much of the growth it takes; y, z, w: unused.
    growth: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: DrownedLook;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let own = pbr_input.material.base_color;
    let colour = mix(own.rgb, grown(own.rgb, in.world_position.xyz, pbr_input.N), look.growth.x);
    pbr_input.material.base_color = vec4<f32>(colour, own.a);
    // The floor is a share of the surface's own colour: it follows what has grown over it.
    let glow = pbr_input.material.emissive;
    let turned = colour / max(own.rgb, vec3<f32>(0.01));
    pbr_input.material.emissive = vec4<f32>(glow.rgb * min(turned, vec3<f32>(1.0)) * daylight_share(), glow.a);
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(color.rgb * caustics(in.world_position.xyz, pbr_input.N), color.a);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
