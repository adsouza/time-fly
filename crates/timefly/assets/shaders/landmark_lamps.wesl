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
    // rgb: its light on a white surface facing it close by; w: unused.
    light: vec4<f32>,
}

// The most lamps a landmark has (`timefly_landmarks::doors::MAX_LAMPS`).
const MAX_LAMPS: u32 = 56u;

struct LampLook {
    // x: how much of a lamp's light reaches a surface edge on to it (0 to 1); y: how far (m) its
    // light fades out past its room's edge; z: the share that reaches every surface deep in a
    // mine; w: how many lamps there are.
    fall: vec4<f32>,
    // xy: the unit vector (model x, z) into a mine; z: the mouth's distance along it (m); w: how
    // fast daylight dies away past it (1/m), 0 for a building in the open.
    dusk: vec4<f32>,
    lamps: array<Lamp, MAX_LAMPS>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: LampLook;

// The share of daylight left at `p` (model space).
fn daylight(p: vec3<f32>) -> f32 {
    let inside = dot(p.xz, look.dusk.xy) - look.dusk.z;
    return exp(-max(inside, 0.0) * look.dusk.w);
}

// The share of one lamp's light that a surface at `p` facing `n` (model space) takes, and at
// least `stray` of what reaches the place.
fn lamp_share(lamp: Lamp, p: vec3<f32>, n: vec3<f32>, stray: f32) -> f32 {
    let d = p - lamp.room.xyz;
    let s = lamp.room.w;
    let c = lamp.half.w;
    let turned = vec3<f32>(c * d.x - s * d.z, d.y, s * d.x + c * d.z);
    let off = length(max(abs(turned) - lamp.half.xyz, vec3<f32>(0.0)));
    let inside = 1.0 - smoothstep(0.0, look.fall.y, off);
    if inside <= 0.0 { return 0.0; }
    let to = lamp.at.xyz - p;
    let dist = length(to);
    let wrap = look.fall.x;
    let facing = clamp((dot(n, to / max(dist, 1e-3)) + wrap) / (1.0 + wrap), 0.0, 1.0);
    let far = dist / lamp.at.w;
    return inside * max(facing, stray) / (1.0 + far * far);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    {
        let level = f32(get_tag(in.instance_index)) / 255.0;
        if level > 0.0 || look.dusk.w > 0.0 {
            // A landmark is turned and moved but never scaled, so its inverse is its transpose.
            let world_from_local = get_world_from_local(in.instance_index);
            let turn = transpose(mat3x3<f32>(
                world_from_local[0].xyz,
                world_from_local[1].xyz,
                world_from_local[2].xyz,
            ));
            let p = turn * (in.world_position.xyz - world_from_local[3].xyz);
            let n = turn * normalize(pbr_input.N);
            let day = daylight(p);
            var lit = 0.0;
            var light = vec3<f32>(0.0);
            let count = min(u32(look.fall.w), MAX_LAMPS);
            for (var i = 0u; i < count; i += 1u) {
                let share = lamp_share(look.lamps[i], p, n, look.fall.z * (1.0 - day));
                lit += share;
                light += share * look.lamps[i].light.rgb;
            }
            // Many lamps together brighten a wall without washing it out.
            light *= level / (1.0 + 0.35 * lit);
            let glow = pbr_input.material.base_color.rgb * light;
            let emissive = pbr_input.material.emissive;
            pbr_input.material.emissive = vec4<f32>(emissive.rgb * day + glow, emissive.a);
            // Neither sun nor sky reaches into the rock.
            let colour = pbr_input.material.base_color;
            pbr_input.material.base_color = vec4<f32>(colour.rgb * day, colour.a);
            pbr_input.material.reflectance *= day;
        }
    }

    var out: FragmentOutput;
    let lit_colour = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, lit_colour);
    return out;
}
