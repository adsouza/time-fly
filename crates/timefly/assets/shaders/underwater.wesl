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
//   always as many. They drift, twinkle a little, and thin out at the box's edge. A river carries
//   them past the eye, a fast one so quickly that each is drawn out into a streak.
// - The bubbles (`state.x` 2): the same quads in a smaller box, thickest under the surface, in the
//   gusts a rough river (`flow.z`) carries by: small bright ones, and soft puffs of many.
//
// Colours are linear and exposure-applied like the sky's and the fog's, and tone-map with them.

import bevy_pbr::render::mesh_view_bindings::{globals, view};
import bevy_pbr::render::view_transformations::position_world_to_clip;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;
import package::noise::{gradient_noise2_grad, hash2};

struct UnderParams {
    // x: 0 the surface, 1 the specks, 2 the bubbles; y: their box (m); z: the surface's height in render
    // space (m); w: the share of the surface's daylight left at the eye.
    state: vec4<f32>,
    // xyz: the eye's place in the water (m), which the current carries past it, wrapped small
    // enough to keep its precision; w: the
    // sine of the height over level at which the water starts to brighten (`glow_from`).
    eye: vec4<f32>,
    // rgb: the water's colour in the distance; w: its fog's density (1/m), exponential squared.
    fog: vec4<f32>,
    // The sky over the water, overhead and at the horizon.
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    // xyz: direction toward the sun; w: its glare.
    sun: vec4<f32>,
    // xy: how the water flows, along x and z (m/s); z: how rough that makes it, 0 to 1; w: how
    // far down (m) it carries bubbles.
    flow: vec4<f32>,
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

// The eye sees what passes as a streak as long as it goes in this time (s).
const STREAK_S: f32 = 0.04;
// This share of the bubbles are puffs.
const PUFFS: f32 = 0.2;

// How far through its box a speck lies from the eye along each axis (-half to half a box).
fn wrapped(at: vec3<f32>, box_m: f32) -> vec3<f32> {
    return (fract(at / box_m + 0.5) - 0.5) * box_m;
}

// The corner `uv` of a quad of radius `r` that faces the eye along `dir`, drawn out along the way
// the water goes by as seen from there, `share` as far as it goes in `STREAK_S`.
fn streak(dir: vec3<f32>, uv: vec2<f32>, r: f32, share: f32) -> vec3<f32> {
    let path = vec3<f32>(under.flow.x, 0.0, under.flow.y) * (STREAK_S * share);
    let seen = path - dir * dot(path, dir);
    let long = length(seen);
    let along = select(view.world_from_view[1].xyz, seen / max(long, 1e-6), long > 0.2 * r);
    let across = normalize(cross(along, dir));
    return across * (uv.x * r) + along * (uv.y * (r + 0.5 * long));
}

// How thick with bubbles the water is at `p` (m, running with it), 0 to 1: gusts a few metres
// across.
fn gust(p: vec2<f32>) -> f32 {
    let q = p * 0.45;
    let cell = floor(q);
    let n = gradient_noise2_grad(vec2<i32>(cell), q - cell, 631u).x;
    return smoothstep(-0.30, 0.35, n);
}

fn bubble(v: UnderVertex) -> UnderOut {
    var out: UnderOut;
    out.uv = v.uv;
    let box_m = under.state.y;
    let t = globals.time;
    let h = hash2(vec2<i32>(v.position.xz * 4096.0), 641u);
    let a = f32(h & 1023u) / 1023.0;
    let b = f32((h >> 10u) & 1023u) / 1023.0;
    let c = f32((h >> 20u) & 1023u) / 1023.0;
    let puff = a < PUFFS;
    // They rise, the big ones faster, while the eddies tumble them about.
    let up = fract(v.position.y + t * (0.06 + 0.10 * c) / under.flow.w);
    let tumble = 0.10 * vec3<f32>(sin(t * (2.0 + 3.0 * b) + 40.0 * a), sin(t * (3.0 + 2.0 * c) + 40.0 * b), cos(t * (2.0 + 3.0 * c) + 40.0 * b));
    var from_eye = wrapped(v.position * box_m + tumble - under.eye.xyz, box_m);
    let down = under.flow.w * pow(1.0 - up, 1.7);
    from_eye.y = under.state.z - down + 0.5 * tumble.y - view.world_position.y;
    let centre = view.world_position + from_eye;
    let distance = max(length(from_eye), 0.01);
    let radius = select(mix(0.002, 0.009, c * c * c), mix(0.10, 0.30, c), puff);
    let pixel = 1.2 * distance / (view.clip_from_view[1][1] * 0.5 * view.viewport.w);
    let drawn = max(radius, pixel);
    out.world = centre + streak(from_eye / distance, v.uv, drawn, 1.0);
    let edge = 1.0 - smoothstep(0.33, 0.5, length(from_eye.xz) / box_m);
    let near = smoothstep(select(0.12, 0.5, puff), select(0.45, 1.4, puff), distance);
    let below = select(0.0, 1.0, centre.y < under.state.z - 0.02);
    // It comes up and goes out softly.
    let life = smoothstep(0.0, 0.08, up) * (1.0 - smoothstep(0.94, 1.0, up));
    let thin = (radius / drawn) * (radius / drawn);
    let thick = gust(under.eye.xz + from_eye.xz) * under.flow.z;
    out.alpha = edge * near * below * life * thick * max(thin, 0.3) * select(1.0, 0.20, puff);
    out.clip = position_world_to_clip(out.world);
    return out;
}

@vertex
fn vertex(v: UnderVertex) -> UnderOut {
    var out: UnderOut;
    out.uv = v.uv;
    if under.state.x > 1.5 {
        return bubble(v);
    }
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
    out.world = centre + streak(from_eye / distance, v.uv, drawn, 1.0);
    let edge = 1.0 - smoothstep(0.35, 0.5, distance / box_m);
    let near = smoothstep(0.12, 0.45, distance);
    let below = select(0.0, 1.0, centre.y < under.state.z - 0.02);
    let thin = (radius / drawn) * (radius / drawn);
    // A streak shows more than the speck it is of.
    let fast = smoothstep(0.5, 3.0, length(under.flow.xy));
    out.alpha = edge * near * below * (0.35 + 0.65 * a) * max(thin, mix(0.12, 0.45, fast));
    out.clip = position_world_to_clip(out.world);
    return out;
}

// The surface's normal (up) at `p`, tilted by the ripples, which a rough river throws up higher;
// far ones, finer than the eye can see, are left out.
fn rippled(p: vec2<f32>, distance: f32) -> vec3<f32> {
    var slope = vec2<f32>(0.0);
    for (var k = 0u; k < 3u; k += 1u) {
        let r = RIPPLES[k];
        let q = p * r.x + vec2<f32>(1.0, 0.6) * globals.time * r.z * select(1.0, -1.0, k == 1u);
        let cell = floor(q);
        let n = gradient_noise2_grad(vec2<i32>(cell), q - cell, u32(r.w));
        slope += n.yz * r.y * (1.0 + 1.2 * under.flow.z) * (1.0 - smoothstep(8.0, 30.0, distance * r.x / 3.7));
    }
    return normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
}

// Foam and bubbles: the sky's light, scattered.
fn white() -> vec3<f32> {
    let sky = dot(0.5 * (under.horizon.rgb + under.zenith.rgb), vec3<f32>(0.21, 0.72, 0.07));
    return (1.05 * sky + 0.12) * vec3<f32>(0.90, 1.0, 0.95) * under.state.w;
}

// The water's own colour along `dir`: brighter toward the light above, as the backdrop's dome
// (`sky.wesl`) eases from its horizon to its zenith (`UP_GLOW` in `crate::underwater`).
const UP_GLOW: f32 = 1.8;
fn murk(dir: vec3<f32>) -> vec3<f32> {
    let t = 1.0 - pow(1.0 - clamp((dir.y - under.eye.w) / (1.0 - under.eye.w), 0.0, 1.0), 3.0);
    return under.fog.rgb * mix(1.0, UP_GLOW, t);
}

// One octave of the foam's lace at `p`: `k` cells to the metre, lost where they are finer than the eye
// can see from `distance`.
fn lace(p: vec2<f32>, k: f32, distance: f32, seed: u32) -> f32 {
    let q = p * k;
    let cell = floor(q);
    let n = gradient_noise2_grad(vec2<i32>(cell), q - cell, seed).x;
    return n * (1.0 - smoothstep(18.0, 45.0, distance * k));
}

// The foam on a rough river, seen from below at `p`: how much of the light it scatters, 0 to 1. Rafts
// of it a metre or two across, torn into lace, thickest where the bubbles are.
fn foam_over(p: vec2<f32>, distance: f32) -> f32 {
    if under.flow.z <= 0.0 {
        return 0.0;
    }
    let bent = p + 0.25 * vec2<f32>(lace(p, 1.7, distance, 653u), lace(p, 1.7, distance, 659u));
    let rafts = lace(bent, 0.7, 0.0, 643u) + 0.4 * (gust(p) - 0.5);
    let torn = abs(lace(bent, 2.6, distance, 647u)) + 0.7 * abs(lace(bent, 7.0, distance, 661u));
    return smoothstep(-0.28, 0.32, rafts + 0.25 * under.flow.z - 0.9 * torn) * under.flow.z;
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
    let foam = foam_over(p, distance);
    return mix(mix(mirror, window, open), white(), 0.8 * foam);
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
        let speck = under.fog.rgb * 1.8 + vec3<f32>(0.10, 0.11, 0.10) * under.state.w;
        let lit = select(speck, white(), under.state.x > 1.5);
        // A puff has no edge.
        let soft = saturate(1.0 - r);
        let disc = select(1.0 - smoothstep(0.35, 1.0, r), soft * soft * (3.0 - 2.0 * soft), under.state.x > 1.5);
        let alpha = in.alpha * disc * (1.0 - fogged);
        out = vec4<f32>(lit, alpha);
    }
    @if(TONEMAP_IN_SHADER)
    out = tone_mapping(out, view.color_grading);
    return out;
}
