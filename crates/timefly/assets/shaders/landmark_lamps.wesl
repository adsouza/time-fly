// The surfaces of a building the fly may enter (landmarks/lamps.rs): StandardMaterial lighting,
// with the light of the building's lamps on whatever faces them within their rooms. The region's
// clustered lights are off, so the lamps' light is added here as emitted light. How bright the
// lamps burn is the mesh's tag, 0 (out) to 255, so a building lights up without a new material.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct Lamp {
    // xyz: where it hangs (m, model space); w: where its light has fallen to half (m).
    at: vec4<f32>,
    // xyz: its room's centre (m); w: the sine of the room's yaw.
    room: vec4<f32>,
    // xyz: its room's half extents (m); w: the cosine of the room's yaw.
    half: vec4<f32>,
}

// The most lamps a landmark has (`timefly_landmarks::doors::MAX_LAMPS`).
const MAX_LAMPS: u32 = 12u;

struct LampLook {
    // rgb: the lamps' light on a white surface facing one close by; w: how many lamps there are.
    light: vec4<f32>,
    // x: how much of a lamp's light reaches a surface edge on to it (0 to 1); y: how far (m) its
    // light fades out past its room's edge; z, w: unused.
    fall: vec4<f32>,
    lamps: array<Lamp, MAX_LAMPS>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: LampLook;

// The share of one lamp's light that a surface at `p` facing `n` (model space) takes.
fn lamp_share(lamp: Lamp, p: vec3<f32>, n: vec3<f32>) -> f32 {
    let d = p - lamp.room.xyz;
    let s = lamp.room.w;
    let c = lamp.half.w;
    let turned = vec3<f32>(c * d.x - s * d.z, d.y, s * d.x + c * d.z);
    let off = length(max(abs(turned) - lamp.half.xyz, vec3<f32>(0.0)));
    let inside = 1.0 - smoothstep(0.0, look.fall.y, off);
    let to = lamp.at.xyz - p;
    let dist = length(to);
    let wrap = look.fall.x;
    let facing = clamp((dot(n, to / max(dist, 1e-3)) + wrap) / (1.0 + wrap), 0.0, 1.0);
    let far = dist / lamp.at.w;
    return inside * facing / (1.0 + far * far);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    {
        let level = f32(get_tag(in.instance_index)) / 255.0;
        if level > 0.0 {
            // A landmark is turned and moved but never scaled, so its inverse is its transpose.
            let world_from_local = get_world_from_local(in.instance_index);
            let turn = transpose(mat3x3<f32>(
                world_from_local[0].xyz,
                world_from_local[1].xyz,
                world_from_local[2].xyz,
            ));
            let p = turn * (in.world_position.xyz - world_from_local[3].xyz);
            let n = turn * normalize(pbr_input.N);
            var lit = 0.0;
            let count = min(u32(look.light.w), MAX_LAMPS);
            for (var i = 0u; i < count; i += 1u) {
                lit += lamp_share(look.lamps[i], p, n);
            }
            // Many lamps together brighten a wall without washing it out.
            lit = level * lit / (1.0 + 0.35 * lit);
            let glow = pbr_input.material.base_color.rgb * look.light.rgb * lit;
            let emissive = pbr_input.material.emissive;
            pbr_input.material.emissive = vec4<f32>(emissive.rgb + glow, emissive.a);
        }
    }

    var out: FragmentOutput;
    let lit_colour = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, lit_colour);
    return out;
}
