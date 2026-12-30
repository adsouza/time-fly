// A room with an open fire in it (timefly_materials' firelight.rs). It comes lit, in its vertices'
// colours (timefly_homes' light.rs), and their alpha is how much of the red of that light is
// steady. The rest is the fire's, and grows and shrinks as its flames do.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;

const TAU: f32 = 6.2831853;

struct FirelightLook {
    // x: turns a second; y: where in its turn a wave is at first; z: how far from the mean it goes.
    waves: array<vec4<f32>, 3>,
    // rgb: the fire's colour, whose red is 1.
    colour: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: FirelightLook;

// How much more light than its mean the fire gives `t` seconds in.
fn flicker(t: f32) -> f32 {
    var up = 0.0;
    for (var k = 0u; k < 3u; k += 1u) {
        let wave = look.waves[k];
        up += wave.z * sin(TAU * fract(t * wave.x + wave.y));
    }
    return up;
}

// The fire's part of each colour of the light, where `still` of its red is steady: the steady
// light is near white.
fn fires_share(still: f32) -> vec3<f32> {
    let fire = (1.0 - still) * look.colour.rgb;
    return fire / (fire + vec3<f32>(max(still, 1e-3)));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    var colour = pbr_input.material.base_color;
    @if(VERTEX_COLORS) {
        let still = clamp(in.color.a, 0.0, 1.0);
        colour = vec4<f32>(colour.rgb * (1.0 + fires_share(still) * flicker(globals.time)), colour.a);
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, colour);
    return out;
}
