// How much of the surface's daylight reaches the camera's water, and how it dances on what lies there.
//
// The painterly materials never let a shaded surface fall under a floor, a fixed share of the full
// sun's light. Under water that floor must sink with the daylight, or the deepest bed would glow.
// The region camera's fog says so to every lit material at once (`underwater::water_look`): its sun
// glow is off there, so the glow's exponent carries the daylight's share instead, below zero.

import bevy_pbr::render::mesh_view_bindings::{fog, globals, view};
import package::noise::gradient_noise3;

// True while the camera is under water.
fn under_water() -> bool {
    return fog.directional_light_exponent < 0.0;
}

// The share of the surface's daylight there is, 1 in the air.
fn daylight_share() -> f32 {
    return select(1.0, -fog.directional_light_exponent, under_water());
}

// How deep (m) the height `y` (render space) lies in the camera's water: the glow's red carries the
// water's level.
fn water_depth(y: f32) -> f32 {
    return max(fog.directional_light_color.r - y, 0.0);
}

// How far the current has carried the water past the ground (m, render x and z), and all that shows
// in it: 0 in still water (`Current` in underwater/current.rs). The glow's green and blue say so.
fn carried() -> vec2<f32> {
    return select(vec2<f32>(0.0), fog.directional_light_color.gb, under_water());
}

// The way the region's sun shines on down through the water, over a metre of depth: refracted, so
// steeper than in the air (`REGION_SUN_DIRECTION`, checked in underwater/tests.rs).
const SUN_LEAN: vec2<f32> = vec2<f32>(-0.751, 0.543);

// One moving net of light, its lines the zeros of a noise bent by another.
fn light_net(p: vec2<f32>, t: f32, scale: f32, turn: f32, seed: u32) -> f32 {
    let c = cos(turn);
    let s = sin(turn);
    let q = vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c) * scale;
    let at = vec3<f32>(q * 0.7, 0.3 * t);
    let cell = floor(at);
    let bend = gradient_noise3(vec3<i32>(cell), at - cell, seed + 5u);
    let bent = vec3<f32>(q + vec2<f32>(0.5 * bend + 0.2 * t, -0.45 * bend - 0.13 * t), 0.45 * t);
    let bent_cell = floor(bent);
    return saturate(1.0 - 2.6 * abs(gradient_noise3(vec3<i32>(bent_cell), bent - bent_cell, seed)));
}

// How bright the nets of light are at `at` (m, on the surface where the light came in), mean 0.45.
fn light_nets(at: vec2<f32>, t: f32) -> f32 {
    let a = light_net(at, t, 1.1, 0.3, 71u);
    let b = light_net(at, t, 1.7, 1.9, 73u);
    return 0.9 * pow(a, 4.0) + 0.6 * pow(b, 4.0) + 1.2 * a * a * b * b;
}

// What the ripples of the surface do to the light at `p` (render space) on ground facing `n`: a net
// of bright lines, sharpest from half a metre to two down and gone in the deep. A factor of mean 1; 1 in the
// air and where the net is too small to see.
fn caustics(p: vec3<f32>, n: vec3<f32>) -> f32 {
    if !under_water() {
        return 1.0;
    }
    let depth = water_depth(p.y);
    let away = distance(p, view.world_position.xyz);
    let strength = smoothstep(0.05, 0.6, depth) * exp(-depth / 6.0) * saturate(n.y)
        * (1.0 - smoothstep(10.0, 28.0, away));
    if strength < 0.01 {
        return 1.0;
    }
    let net = light_nets(p.xz - SUN_LEAN * depth - carried(), globals.time);
    return max(1.0 + 1.1 * strength * (net - 0.45), 0.0);
}
