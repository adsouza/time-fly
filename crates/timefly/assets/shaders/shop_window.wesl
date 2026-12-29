// What is behind a shop's window (settlement/shops.rs): a room that stands inside a building
// with no hole in its wall. The room's axes have the glass at z = 0 with the room behind it, and
// each vertex carries its window: the middle along the front and half the width. A fragment is
// drawn only where the line from the eye to it goes in through the window, at the glass's own
// depth or a hair before it, so that the glass drawn there gives way and whatever stands in the
// street before it still hides it. The hair is less for what is farther in, which sorts the room.
//
// The room comes lit (timefly_homes::light); here the glass mirrors some of the street's sky.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_functions::get_world_from_local;
import bevy_pbr::render::mesh_view_bindings::{view, fog};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;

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

// How far (m) before the glass the nearest and the farthest things in a room are drawn, and how
// deep (m) that goes.
const NEAR_HAIR_M: f32 = 0.016;
const FAR_HAIR_M: f32 = 0.004;
const DEEP_M: f32 = 14.0;
// What glass mirrors face on, and the share of the sky's light that comes back from a street.
const GLASS_F0: f32 = 0.06;
const STREET: f32 = 0.7;
// The fog mode that means no fog (bevy_pbr mesh_view_types `FOG_MODE_OFF`).
const FOG_OFF: u32 = 0u;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> WindowOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = get_world_from_local(in.instance_index);
    let turn = mat3x3<f32>(place[0].xyz, place[1].xyz, place[2].xyz);
    // The room is only moved and turned, so the way back is the turn's transpose.
    let eye = (view.world_position - place[3].xyz) * turn;
    let here = (in.world_position.xyz - place[3].xyz) * turn;
    // The line of sight comes from the pixel and not from the fragment, so that everything that is
    // drawn at one pixel meets the glass at the very same point: what sorts the room is far finer
    // than places some hundred metres from the origin are held.
    let across = (in.position.xy - view.viewport.xy) / view.viewport.zw;
    let ahead = view.view_from_clip
        * vec4<f32>(across.x * 2.0 - 1.0, 1.0 - across.y * 2.0, 1.0, 1.0);
    let ray = normalize(ahead.xyz / ahead.w);
    let axes = view.world_from_view;
    let sight = (mat3x3<f32>(axes[0].xyz, axes[1].xyz, axes[2].xyz) * ray) * turn;
    let off = eye.z / max(-sight.z, 1e-4);
    let glass = eye + sight * off;
    let window = in.uv_b;
    let aside = abs(glass.x - window.x) - window.y;
    // The rooms farthest off go a pixel at a time.
    let cell = vec2<u32>(in.position.xy) % 4u;
    let grain = f32(((cell.x ^ cell.y) * 4u + cell.y * 2u + cell.x) % 16u) / 16.0;
    let left = (look.rect.z - off) / max(look.rect.w, 1e-3);
    if eye.z <= 0.0 || aside > 0.0 || glass.y < look.rect.x || glass.y > look.rect.y
        || left <= grain {
        discard;
    }

    let behind = length(here - eye) - off;
    let hair = mix(NEAR_HAIR_M, FAR_HAIR_M, clamp(behind / DEEP_M, 0.0, 1.0));
    let clip = view.clip_from_view * vec4<f32>(ray * (off - min(hair, 0.5 * off)), 1.0);

    let room = pbr_input.material.base_color;
    let sky = select(vec3<f32>(0.0), fog.base_color.rgb, fog.mode != FOG_OFF);
    let face = abs(sight.z);
    let fresnel = GLASS_F0 + (1.0 - GLASS_F0) * pow(1.0 - face, 5.0);
    let colour = mix(room.rgb, sky * STREET, fresnel);

    var out: WindowOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(colour, room.a));
    out.depth = clip.z / clip.w;
    return out;
}
