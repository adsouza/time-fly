// What the water itself shows the nymph under it (`crate::underwater`): the surface seen from
// below and the specks that hang in the water. The world down there is the region's own, drawn
// through the water's fog; the backdrop is the sky's dome in the fog's colour.
//
// - The surface (`state.x` 0): a disc at the water's level round the eye. Straight up it is a
//   window onto the sky, the whole of it squeezed into a cone of 48.6 degrees by refraction
//   (Snell's window); past its edge the surface is a mirror of the dark water. Ripples tilt it, so
//   the window's edge shivers and the sun breaks up.
// - The specks (`state.x` 1): one mesh of quads facing the eye, whose places repeat in a box
//   (`state.y` metres) wrapped round it, so they stand still as the nymph swims by and there are
//   always as many. They drift, twinkle a little, and thin out at the box's edge.
//
// Colours are linear and exposure-applied like the sky's and the fog's, and tone-map with them.

import bevy_pbr::render::mesh_view_bindings::{globals, view};
import bevy_pbr::render::view_transformations::position_world_to_clip;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;
import package::noise::{gradient_noise2_grad, hash2};

struct UnderParams {
    // x: 0 the surface, 1 the specks; y: the specks' box (m); z: the surface's height in render
    // space (m); w: the share of the surface's daylight left at the eye.
    state: vec4<f32>,
    // xyz: the eye's place in the water (m), wrapped small enough to keep its precision; w: the
    // sine of the height over level at which the water starts to brighten (`glow_from`).
    eye: vec4<f32>,
    // rgb: the water's colour in the distance; w: its fog's density (1/m), exponential squared.
    fog: vec4<f32>,
    // The sky over the water, overhead and at the horizon.
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    // xyz: direction toward the sun; w: its glare.
    sun: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> under: UnderParams;

const WATER_INDEX: f32 = 1.33;
// The ripples: x: waves per metre, y: slope, z: drift (cells/s), w: seed.
const RIPPLES = array<vec4<f32>, 3>(
    vec4<f32>(0.45, 0.10, 0.30, 611.0),
    vec4<f32>(1.30, 0.09, 0.55, 613.0),
    vec4<f32>(3.70, 0.06, 0.90, 617.0),
);

struct UnderVertex {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
}

struct UnderOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    // The specks' place on their quad, -1 to 1.
    @location(1) uv: vec2<f32>,
    // The specks' opacity.
    @location(2) @interpolate(flat) alpha: f32,
}

// How far through its box a speck lies from the eye along each axis (-half to half a box).
fn wrapped(at: vec3<f32>, box_m: f32) -> vec3<f32> {
    return (fract(at / box_m + 0.5) - 0.5) * box_m;
}

@vertex
fn vertex(v: UnderVertex) -> UnderOut {
    var out: UnderOut;
    out.uv = v.uv;
    if under.state.x < 0.5 {
        out.world = vec3<f32>(view.world_position.x, under.state.z, view.world_position.z) + v.position;
        out.alpha = 1.0;
        out.clip = position_world_to_clip(out.world);
        return out;
    }
    let box_m = under.state.y;
    let t = globals.time;
    // A speck's own numbers from its place in the box.
    let h = hash2(vec2<i32>(v.position.xz * 4096.0), 619u);
    let a = f32(h & 1023u) / 1023.0;
    let b = f32((h >> 10u) & 1023u) / 1023.0;
    let c = f32((h >> 20u) & 1023u) / 1023.0;
    let drift = vec3<f32>(0.03 * sin(t * (0.2 + 0.3 * a) + 40.0 * b), -0.012 * t, 0.03 * cos(t * (0.2 + 0.3 * b) + 40.0 * a));
    let from_eye = wrapped(v.position * box_m + drift - under.eye.xyz, box_m);
    let centre = view.world_position + from_eye;
    let distance = max(length(from_eye), 0.01);
    // Mostly dust, now and then a flake; never thinner than about a pixel, fading instead.
    let radius = mix(0.0012, 0.0055, c * c * c * c);
    let pixel = 1.2 * distance / (view.clip_from_view[1][1] * 0.5 * view.viewport.w);
    let drawn = max(radius, pixel);
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    out.world = centre + (right * v.uv.x + up * v.uv.y) * drawn;
    let edge = 1.0 - smoothstep(0.35, 0.5, distance / box_m);
    let near = smoothstep(0.12, 0.45, distance);
    let below = select(0.0, 1.0, centre.y < under.state.z - 0.02);
    let thin = (radius / drawn) * (radius / drawn);
    out.alpha = edge * near * below * (0.35 + 0.65 * a) * max(thin, 0.12);
    out.clip = position_world_to_clip(out.world);
    return out;
}

// The surface's normal (up) at `p`, tilted by the ripples; far ones, finer than the eye can see,
// are left out.
fn rippled(p: vec2<f32>, distance: f32) -> vec3<f32> {
    var slope = vec2<f32>(0.0);
    for (var k = 0u; k < 3u; k += 1u) {
        let r = RIPPLES[k];
        let q = p * r.x + vec2<f32>(1.0, 0.6) * globals.time * r.z * select(1.0, -1.0, k == 1u);
        let cell = floor(q);
        let n = gradient_noise2_grad(vec2<i32>(cell), q - cell, u32(r.w));
        slope += n.yz * r.y * (1.0 - smoothstep(8.0, 30.0, distance * r.x / 3.7));
    }
    return normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
}

// The water's own colour along `dir`: brighter toward the light above, as the backdrop's dome
// (`sky.wesl`) eases from its horizon to its zenith (`UP_GLOW` in `crate::underwater`).
const UP_GLOW: f32 = 1.8;
fn murk(dir: vec3<f32>) -> vec3<f32> {
    let t = 1.0 - pow(1.0 - clamp((dir.y - under.eye.w) / (1.0 - under.eye.w), 0.0, 1.0), 3.0);
    return under.fog.rgb * mix(1.0, UP_GLOW, t);
}

// The surface from below along `dir` (up from the eye), `distance` away at `p`.
fn underside(dir: vec3<f32>, p: vec2<f32>, distance: f32) -> vec3<f32> {
    let n = rippled(p, distance);
    let cos_in = max(dot(dir, n), 0.0);
    // Snell: the sine grows by the water's index on the way out; past 1 nothing gets out.
    let sin2_out = WATER_INDEX * WATER_INDEX * (1.0 - cos_in * cos_in);
    // The mirror shows the water below, a little lighter than its distance.
    let mirror = under.fog.rgb * 0.75;
    let open = 1.0 - smoothstep(0.90, 1.0, sin2_out);
    let cos_out = sqrt(max(1.0 - sin2_out, 0.0));
    let sky = mix(under.horizon.rgb, under.zenith.rgb, 1.0 - pow(1.0 - cos_out, 3.0));
    let out_dir = normalize(dir * WATER_INDEX + n * (cos_out - WATER_INDEX * cos_in));
    let s = max(dot(out_dir, normalize(under.sun.xyz)), 0.0);
    let glare = under.sun.w * (pow(s, 24.0) + 5.0 * pow(s, 400.0));
    let window = (sky + vec3<f32>(1.0, 0.95, 0.85) * glare) * under.state.w;
    return mix(mirror, window, open);
}

@fragment
fn fragment(in: UnderOut) -> @location(0) vec4<f32> {
    let to = in.world - view.world_position;
    let distance = length(to);
    let fogged = 1.0 - exp(-(distance * under.fog.w) * (distance * under.fog.w));
    var out: vec4<f32>;
    if under.state.x < 0.5 {
        let dir = to / distance;
        let p = under.eye.xz + to.xz;
        out = vec4<f32>(mix(underside(dir, p, distance), murk(dir), fogged), 1.0);
    } else {
        let r = length(in.uv);
        let lit = under.fog.rgb * 1.8 + vec3<f32>(0.10, 0.11, 0.10) * under.state.w;
        let alpha = in.alpha * (1.0 - smoothstep(0.35, 1.0, r)) * (1.0 - fogged);
        out = vec4<f32>(lit, alpha);
    }
    @if(TONEMAP_IN_SHADER)
    out = tone_mapping(out, view.color_grading);
    return out;
}
