// What a line of sight through a shop's window meets (settlement/shops.rs), for whatever stands in
// a room that is drawn inside a building with no hole in its wall: the room itself
// (shop_window.wesl) and those in it (people.wesl). A fragment is drawn only where the line from
// the eye to it goes in through the window, at the glass's own depth or a hair before it, so that
// the glass drawn there gives way and whatever stands in the street before it still hides it. The
// hair is less for what is farther in, which sorts the room.

import bevy_pbr::render::mesh_view_bindings::{view, fog};

struct Seen {
    // Whether it is seen through the window at all.
    through: bool,
    depth: f32,
    // The share of the street's sky that the glass mirrors there.
    mirrored: f32,
}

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

// What is at `world` and drawn at the pixel `at`, in the room whose axes meet at `foot` and are
// `turn`'s columns: the glass is at its z = 0 and the room behind it. `window` is the middle of the
// glass along the front and half its width; `rect` as `WindowLook`'s in shop_window.wesl.
fn seen_through(
    at: vec2<f32>,
    world: vec3<f32>,
    foot: vec3<f32>,
    turn: mat3x3<f32>,
    window: vec2<f32>,
    rect: vec4<f32>,
) -> Seen {
    // The room is only moved and turned, so the way back is the turn's transpose.
    let eye = (view.world_position - foot) * turn;
    let here = (world - foot) * turn;
    // The line of sight comes from the pixel and not from the fragment, so that everything that is
    // drawn at one pixel meets the glass at the very same point: what sorts the room is far finer
    // than places some hundred metres from the origin are held.
    let across = (at - view.viewport.xy) / view.viewport.zw;
    let ahead = view.view_from_clip
        * vec4<f32>(across.x * 2.0 - 1.0, 1.0 - across.y * 2.0, 1.0, 1.0);
    let ray = normalize(ahead.xyz / ahead.w);
    let axes = view.world_from_view;
    let sight = (mat3x3<f32>(axes[0].xyz, axes[1].xyz, axes[2].xyz) * ray) * turn;
    let off = eye.z / max(-sight.z, 1e-4);
    let glass = eye + sight * off;
    let aside = abs(glass.x - window.x) - window.y;
    // The rooms farthest off go a pixel at a time.
    let cell = vec2<u32>(at) % 4u;
    let grain = f32(((cell.x ^ cell.y) * 4u + cell.y * 2u + cell.x) % 16u) / 16.0;
    let left = (rect.z - off) / max(rect.w, 1e-3);

    let behind = length(here - eye) - off;
    let hair = mix(NEAR_HAIR_M, FAR_HAIR_M, clamp(behind / DEEP_M, 0.0, 1.0));
    let clip = view.clip_from_view * vec4<f32>(ray * (off - min(hair, 0.5 * off)), 1.0);

    var seen: Seen;
    seen.through = eye.z > 0.0 && aside <= 0.0 && glass.y >= rect.x && glass.y <= rect.y
        && left > grain;
    seen.depth = clip.z / clip.w;
    seen.mirrored = GLASS_F0 + (1.0 - GLASS_F0) * pow(1.0 - abs(sight.z), 5.0);
    return seen;
}

// The colour of the room under what the glass mirrors.
fn under_glass(room: vec3<f32>, mirrored: f32) -> vec3<f32> {
    let sky = select(vec3<f32>(0.0), fog.base_color.rgb, fog.mode != FOG_OFF);
    return mix(room, sky * STREET, mirrored);
}
