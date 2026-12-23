// How much of the surface's daylight reaches the camera's water.
//
// The painterly materials never let a shaded surface fall under a floor, a fixed share of the full
// sun's light. Under water that floor must sink with the daylight, or the deepest bed would glow.
// The region camera's fog says so to every lit material at once (`underwater::water_look`): its sun
// glow is off there, so the glow's exponent carries the daylight's share instead, below zero.

import bevy_pbr::render::mesh_view_bindings::fog;

// True while the camera is under water.
fn under_water() -> bool {
    return fog.directional_light_exponent < 0.0;
}

// The share of the surface's daylight there is, 1 in the air.
fn daylight_share() -> f32 {
    return select(1.0, -fog.directional_light_exponent, under_water());
}
