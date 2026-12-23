// What grows on walls, piers and hulls that stand in the water: weed and algae thick near the light
// and thinning into a brown film below, silt on every ledge, and pale crusts under the waterline.
// Drawn only while the camera is under water, so nothing changes in the air.

import package::daylight::{under_water, water_depth};
import package::noise::gradient_noise3;

const WEED: vec3<f32> = vec3<f32>(0.030, 0.056, 0.012);
const FILM: vec3<f32> = vec3<f32>(0.062, 0.050, 0.026);
const SILT: vec3<f32> = vec3<f32>(0.115, 0.098, 0.066);
const CRUST: vec3<f32> = vec3<f32>(0.40, 0.38, 0.32);
// The weed thins out over this depth (m), as the bed's algae does.
const WEED_DEPTH_M: f32 = 7.0;

fn growth_noise(p: vec3<f32>, seed: u32) -> f32 {
    let cell = floor(p);
    return gradient_noise3(vec3<i32>(cell), p - cell, seed);
}

// The colour (linear) of a surface of `colour` at `p` (render space) facing `n`, grown over.
fn grown(colour: vec3<f32>, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    if !under_water() {
        return colour;
    }
    let depth = water_depth(p.y);
    let wet = smoothstep(0.0, 0.25, depth);
    let light = exp(-depth / WEED_DEPTH_M);
    let broad = growth_noise(p * 0.55, 91u);
    // Streaming down the wall: finer across than along.
    let fine = growth_noise(p * vec3<f32>(5.5, 2.6, 5.5), 92u);
    let weed = smoothstep(-0.25, 0.35, broad + 0.55 * fine + 0.45 * light - 0.12);
    let green = mix(FILM, WEED, light) * (1.0 + 0.7 * fine);
    var out = mix(colour * 0.72, green, wet * weed * mix(0.55, 0.92, light));
    let crust = smoothstep(0.30, 0.42, growth_noise(p * 26.0, 93u))
        * wet * (1.0 - smoothstep(0.8, 3.0, depth));
    out = mix(out, CRUST, 0.5 * crust);
    let ledge = smoothstep(0.45, 0.85, n.y) * wet;
    return mix(out, SILT * (1.0 + 0.4 * fine), 0.75 * ledge);
}
