// The Sphere in Las Vegas (landmarks/led_sphere.rs): a ball whose whole outside is one screen of
// LED pucks. It shows a picture for a while, then another, breaking up tile by tile between them:
// an eyeball that watches the fly, a smiling face, a planet, the moon, a basketball, fireworks,
// a jack-o'-lantern and drifting colours. A face turns to the fly, wherever it is. Every picture
// is worked out from the way the ball's skin looks, so no image is loaded.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import package::noise::{gradient_noise3, hash2};

struct ScreenLook {
    // x: the light of a puck that is full on; y: the ball's radius (m); z: from one puck to the
    // next (m); w: the number of the picture to hold for good, or below 0 to show them in turn.
    pucks: vec4<f32>,
    // x: how long (s) a picture shows; y: how long (s) one takes to give way to the next; z: the
    // tiles it breaks into from pole to pole; w: unused.
    turns: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: ScreenLook;

const PICTURES: i32 = 8;
const TAU: f32 = 6.2831853;

// Where on the ball a pixel lies, as the pictures ask for it.
struct Spot {
    // Out from the ball's middle, y up.
    out: vec3<f32>,
    // The same, with z toward the fly along the ground and x to the fly's right.
    face: vec3<f32>,
    // The way from the middle to the fly.
    fly: vec3<f32>,
    // How far (radians) one pixel reaches over the ball.
    px: f32,
}

fn unit(a: i32, b: i32, seed: u32) -> f32 {
    return f32(hash2(vec2<i32>(a, b), seed) & 65535u) / 65535.0;
}

fn noise(p: vec3<f32>, seed: u32) -> f32 {
    let cell = floor(p);
    return gradient_noise3(vec3<i32>(cell), p - cell, seed);
}

// Four octaves, about -1 to 1.
fn cloudy(p: vec3<f32>, seed: u32) -> f32 {
    return 0.55 * noise(p, seed) + 0.28 * noise(2.03 * p, seed + 1u)
        + 0.15 * noise(4.1 * p, seed + 2u) + 0.08 * noise(8.3 * p, seed + 3u);
}

// 1 where `d` is below 0, over a pixel's width.
fn inside(d: f32, px: f32) -> f32 {
    return 1.0 - smoothstep(-0.7 * px, 0.7 * px, d);
}

fn spun(p: vec3<f32>, turn: f32) -> vec3<f32> {
    let c = cos(turn);
    let s = sin(turn);
    return vec3<f32>(c * p.x + s * p.z, p.y, c * p.z - s * p.x);
}

fn eyeball(s: Spot, t: f32) -> vec3<f32> {
    // It watches the fly, and now and then glances aside.
    let beat = t / 2.6;
    let n = i32(floor(beat));
    let moved = smoothstep(0.0, 0.08, fract(beat));
    let was = select(vec2<f32>(0.0), vec2<f32>(unit(n - 1, 3, 5u), unit(n - 1, 4, 5u)) - 0.5, (n - 1) % 3 == 1);
    let now = select(vec2<f32>(0.0), vec2<f32>(unit(n, 3, 5u), unit(n, 4, 5u)) - 0.5, n % 3 == 1);
    let aside = mix(was, now, moved);
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), s.fly) + vec3<f32>(1e-4, 0.0, 0.0));
    let up = cross(s.fly, right);
    // Not so high that the lids hide it.
    var way = s.fly + 1.5 * aside.x * right + 0.7 * aside.y * up;
    way.y = min(way.y, 0.75 * length(way.xz) + 0.05);
    let gaze = normalize(way);
    let off = acos(clamp(dot(s.out, gaze), -1.0, 1.0));
    let e1 = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), gaze) + vec3<f32>(1e-4, 0.0, 0.0));
    let e2 = cross(gaze, e1);
    let q = vec2<f32>(dot(s.out, e1), dot(s.out, e2));
    let round = normalize(q + vec2<f32>(1e-5, 0.0));

    // The white, pinker away from the iris, with veins that thin toward it.
    let vein = abs(noise(vec3<f32>(9.0 * round, 1.6 * off), 41u) + 0.35 * noise(9.0 * s.out, 42u));
    let veins = (1.0 - smoothstep(0.0, 0.055 + s.px, vein)) * smoothstep(0.75, 1.9, off);
    var c = mix(vec3<f32>(0.92, 0.90, 0.88), vec3<f32>(0.80, 0.42, 0.38), 0.55 * smoothstep(0.9, 2.4, off));
    c = mix(c, vec3<f32>(0.62, 0.05, 0.04), 0.7 * veins);
    // The iris: fibres that run in to the pupil, a dark ring round it and a gold one within.
    let iris = 0.62;
    let pupil = 0.24 + 0.035 * sin(0.9 * t) + 0.02 * sin(2.3 * t);
    let fibre = noise(vec3<f32>(14.0 * round, 2.2 * off), 7u) + 0.5 * noise(vec3<f32>(31.0 * round, 4.0 * off), 8u);
    let deep = clamp((off - pupil) / (iris - pupil), 0.0, 1.0);
    var i = mix(vec3<f32>(0.55, 0.36, 0.06), vec3<f32>(0.02, 0.34, 0.62), smoothstep(0.05, 0.42, deep));
    i = i * (0.75 + 0.75 * fibre) * (1.0 - 0.85 * smoothstep(0.78, 1.0, deep));
    c = mix(c, max(i, vec3<f32>(0.0)), inside(off - iris, s.px));
    c = mix(c, vec3<f32>(0.0), inside(off - pupil, s.px));
    c = mix(c, vec3<f32>(1.0), inside(length(q - vec2<f32>(0.17, 0.20)) - 0.075, s.px));
    c = mix(c, vec3<f32>(1.0), 0.6 * inside(length(q - vec2<f32>(-0.15, -0.14)) - 0.03, s.px));
    // The lids, which blink.
    let wink = fract(t / 4.7);
    let shut = 1.0 - smoothstep(0.0, 0.022, abs(wink - 0.5));
    let upper = mix(0.93, -0.12, shut);
    let lower = mix(-0.93, -0.10, shut);
    let sag = 0.10 * (1.0 - s.face.z);
    let lid = max(s.out.y - upper + sag, lower - s.out.y + 0.5 * sag);
    let skin = vec3<f32>(0.78, 0.38, 0.24) * (0.85 + 0.25 * s.out.y);
    c = mix(c, vec3<f32>(0.10, 0.03, 0.02), inside(-lid - 0.035, s.px));
    return mix(c, skin, inside(-lid, s.px));
}

// Two upright ovals or arcs for eyes and a wide mouth, on yellow.
fn smiley(s: Spot, t: f32) -> vec3<f32> {
    let sway = 0.35 * sin(0.7 * t);
    let f = spun(s.face, sway);
    let front = step(0.0, f.z);
    // Angles from the middle of the face.
    let p = vec2<f32>(atan2(f.x, f.z), asin(clamp(f.y, -1.0, 1.0)) - 0.12 - 0.05 * sin(1.4 * t));
    var c = mix(vec3<f32>(1.0, 0.36, 0.0), vec3<f32>(1.0, 0.66, 0.02), smoothstep(-0.9, 0.7, f.y));
    let mood = i32(floor(t / 3.6)) % 4;
    let side = vec2<f32>(abs(p.x), p.y);
    let ink = vec3<f32>(0.055, 0.018, 0.004);
    // The eyes: open, or shut in a laugh; the left one winks.
    let open = (length((side - vec2<f32>(0.33, 0.27)) / vec2<f32>(0.10, 0.19)) - 1.0) * 0.1;
    let arc = side - vec2<f32>(0.33, 0.20);
    let laugh = max(abs(length(arc) - 0.14) - 0.035, -arc.y);
    let laughs = mood == 2 || (mood == 1 && p.x < 0.0);
    let eye = select(open, laugh, laughs);
    let glint = (length((side - vec2<f32>(0.35, 0.36)) / vec2<f32>(0.035, 0.05)) - 1.0) * 0.04;
    // The mouth: a smile's line, an open laugh, or a round "oh".
    let m = p - vec2<f32>(0.0, 0.02);
    let smile = max(abs(length(m) - 0.52) - 0.038, m.y + 0.12);
    let grin = max(length(m) - 0.56, m.y + 0.10);
    let oh = (length((p - vec2<f32>(0.0, -0.36)) / vec2<f32>(0.13, 0.18)) - 1.0) * 0.13;
    var mouth = smile;
    if mood == 2 {
        mouth = grin;
    }
    if mood == 3 {
        mouth = oh;
    }
    let cheeks = 0.55 * exp(-dot(side - vec2<f32>(0.62, -0.03), side - vec2<f32>(0.62, -0.03)) / 0.02);
    c = mix(c, vec3<f32>(1.0, 0.10, 0.04), front * cheeks);
    c = mix(c, ink, front * inside(eye, s.px));
    c = mix(c, vec3<f32>(1.0), front * inside(glint, s.px) * f32(!laughs));
    c = mix(c, ink, front * inside(mouth, s.px));
    if mood == 2 {
        c = mix(c, vec3<f32>(1.0), front * inside(max(grin + 0.03, -0.24 - m.y), s.px));
        let tongue = (length((m - vec2<f32>(0.0, -0.50)) / vec2<f32>(0.26, 0.16)) - 1.0) * 0.16;
        c = mix(c, vec3<f32>(0.85, 0.05, 0.05), front * inside(max(grin + 0.03, tongue), s.px));
    }
    return c;
}

fn planet(s: Spot, t: f32) -> vec3<f32> {
    let p = spun(s.out, 0.16 * t);
    let land = cloudy(1.7 * p + vec3<f32>(3.1, 0.0, 7.7), 61u) + 0.03;
    let shore = 0.012 + s.px;
    let dry = smoothstep(0.25, 0.05, abs(abs(p.y) - 0.38));
    let green = mix(vec3<f32>(0.02, 0.21, 0.03), vec3<f32>(0.62, 0.40, 0.13), dry);
    var c = mix(vec3<f32>(0.0, 0.035, 0.24), vec3<f32>(0.0, 0.21, 0.42), smoothstep(-0.22, 0.0, land));
    c = mix(c, green * (0.8 + 1.6 * max(land, 0.0)), smoothstep(-shore, shore, land));
    c = mix(c, vec3<f32>(0.86, 0.92, 1.0), smoothstep(0.80, 0.86, abs(p.y) + 0.10 * noise(5.0 * p, 64u)));
    // Clouds in belts, which drift over it.
    let q = spun(s.out, 0.11 * t);
    let cloud = cloudy(vec3<f32>(2.4, 5.0, 2.4) * q + vec3<f32>(0.0, 0.0, 0.02 * t), 71u);
    return mix(c, vec3<f32>(0.95), 0.9 * smoothstep(0.06, 0.34, cloud));
}

fn moon(s: Spot, t: f32) -> vec3<f32> {
    let p = spun(s.out, 0.10 * t);
    let seas = smoothstep(-0.02, 0.20, cloudy(1.5 * p + vec3<f32>(9.0, 2.0, 1.0), 81u));
    var c = mix(0.62, 0.20, seas) + 0.10 * cloudy(6.0 * p, 85u);
    // Craters of two sizes: a dark floor, a bright rim.
    for (var k = 0; k < 2; k += 1) {
        let size = select(3.2, 7.5, k == 1);
        let q = p * size;
        for (var i = 0; i < 8; i += 1) {
            let corner = vec3<f32>(f32(i & 1), f32((i >> 1u) & 1), f32((i >> 2u) & 1)) - 0.5;
            let cell = vec3<i32>(floor(q + corner));
            let a = cell.x + 57 * cell.z;
            let middle = vec3<f32>(cell) + 0.3 + 0.4 * vec3<f32>(unit(a, cell.y, 91u), unit(a, cell.y, 92u), unit(a, cell.y, 93u));
            let r = 0.12 + 0.24 * unit(a, cell.y, 94u);
            let d = distance(normalize(middle) * size, q) / r;
            let here = step(0.35, unit(a, cell.y, 95u));
            c += here * (0.22 * exp(-14.0 * (d - 1.0) * (d - 1.0)) - 0.13 * (1.0 - smoothstep(0.7, 0.95, d)));
        }
    }
    return max(c, 0.03) * vec3<f32>(1.0, 0.97, 0.90);
}

fn basketball(s: Spot, t: f32) -> vec3<f32> {
    let tipped = vec3<f32>(s.out.x, 0.94 * s.out.y + 0.34 * s.out.z, 0.94 * s.out.z - 0.34 * s.out.y);
    let p = spun(tipped, 0.8 * t);
    let pebbles = 0.5 + 0.5 * noise(46.0 * p, 97u) * (1.0 - smoothstep(0.004, 0.02, s.px));
    // Two seams round it, and a pair that bow away from one of them.
    let bow = abs(p.z) - 0.50 - 0.30 * p.y * p.y;
    let seam = min(min(abs(p.x), abs(p.y)), abs(bow) * 0.86) - 0.017;
    let skin = vec3<f32>(0.86, 0.19, 0.025) * (0.72 + 0.4 * pebbles) * (0.85 + 0.25 * s.out.y);
    return mix(skin, vec3<f32>(0.012, 0.008, 0.006), inside(seam, s.px));
}

fn spectrum(turn: f32) -> vec3<f32> {
    let k = fract(vec3<f32>(turn) + vec3<f32>(0.0, 2.0 / 3.0, 1.0 / 3.0));
    let c = clamp(abs(k * 6.0 - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
    return c * c;
}

fn fireworks(s: Spot, t: f32) -> vec3<f32> {
    var c = mix(vec3<f32>(0.005, 0.006, 0.03), vec3<f32>(0.03, 0.012, 0.07), 0.5 - 0.5 * s.out.y);
    for (var k = 0; k < 9; k += 1) {
        // Each shell climbs, bursts, spreads and falls, then goes up somewhere else.
        let clock = t / 2.9 + 0.37 * f32(k);
        let n = i32(floor(clock));
        let age = fract(clock);
        let round = TAU * (f32(k) / 9.0 + 0.09 * unit(n, k, 101u));
        let high = mix(0.05, 0.75, unit(n, k, 102u));
        let burst = 0.22;
        let climbed = min(age / burst, 1.0);
        let level = mix(-0.55, high, climbed * (2.0 - climbed));
        let middle = vec3<f32>(sin(round) * sqrt(1.0 - level * level), level, cos(round) * sqrt(1.0 - level * level));
        let e1 = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), middle));
        let e2 = cross(middle, e1);
        let q = vec2<f32>(dot(s.out, e1), dot(s.out, e2));
        if dot(s.out, middle) < 0.2 {
            continue;
        }
        let hue = spectrum(unit(n, k, 103u));
        let tint = mix(hue, vec3<f32>(1.0, 0.75, 0.35), 0.25);
        if age < burst {
            let spark = 1.0 - smoothstep(0.008, 0.026 + s.px, length(q * vec2<f32>(1.0, 0.45)));
            c += spark * vec3<f32>(1.0, 0.7, 0.35);
            continue;
        }
        let since = (age - burst) / (1.0 - burst);
        let reach = 0.62 * (1.0 - exp(-3.6 * since));
        let fallen = q + vec2<f32>(0.0, 0.16 * since * since);
        let r = length(fallen);
        let fade = (1.0 - since) * (1.0 - since);
        // Stars on spokes, in three rings, each with the trail it leaves.
        let spokes = 22.0;
        let angle = atan2(fallen.y, fallen.x) / TAU * spokes + 0.5 * f32(k);
        let across = (fract(angle) - 0.5) / spokes * TAU * r;
        let own = unit(i32(floor(angle)), n * 13 + k, 104u);
        let tip = reach * (0.72 + 0.28 * own);
        let thin = 0.010 + 0.5 * s.px;
        let trail = smoothstep(tip - 0.30 * reach - 0.02, tip, r) * (1.0 - smoothstep(tip, tip + 0.02, r));
        let line = 1.0 - smoothstep(0.4 * thin, 1.6 * thin, abs(across));
        let flicker = 0.7 + 0.6 * unit(i32(floor(angle)), i32(floor(t * 14.0)), 105u);
        c += trail * line * fade * flicker * mix(tint, vec3<f32>(1.0), 0.45 * smoothstep(tip - 0.03, tip, r)) * 1.7;
        c += tint * 1.5 * exp(-r * r / 0.012) * exp(-16.0 * since);
    }
    return min(c, vec3<f32>(1.0));
}

fn pumpkin(s: Spot, t: f32) -> vec3<f32> {
    let f = spun(s.face, 0.30 * sin(0.6 * t));
    let round = atan2(f.x, f.z);
    let p = vec2<f32>(round, asin(clamp(f.y, -1.0, 1.0)));
    let rib = abs(sin(6.0 * round));
    var c = vec3<f32>(0.95, 0.20, 0.0) * (0.35 + 0.65 * sqrt(rib)) * (0.75 + 0.3 * f.y);
    // The stalk.
    let stalk = length(s.out.xz) - 0.17 - 0.03 * sin(5.0 * round);
    c = mix(c, vec3<f32>(0.05, 0.16, 0.02), step(0.0, f.y) * inside(stalk, s.px));
    let side = vec2<f32>(abs(p.x), p.y);
    let e = side - vec2<f32>(0.36, 0.20);
    let eye = max(max(-e.y - 0.02, 0.86 * e.x + 0.5 * e.y - 0.17), -0.86 * e.x + 0.5 * e.y - 0.17);
    let nose = max(-p.y - 0.06, 0.86 * side.x + 0.5 * p.y - 0.035);
    // A grin with square teeth.
    let bend = p.y + 0.36 - 0.42 * p.x * p.x;
    let teeth = step(0.5, fract(3.1 * p.x + 0.25));
    let mouth = max(max(bend - 0.13 + 0.09 * teeth, -bend - 0.13 + 0.09 * (1.0 - teeth)), side.x - 0.74);
    let hole = min(min(eye, nose), mouth);
    let glow = 0.85 + 0.15 * noise(vec3<f32>(3.0 * p, 5.0 * t), 111u) + 0.10 * noise(vec3<f32>(0.0, 0.5, 9.0 * t), 112u);
    let front = step(0.0, f.z);
    c = mix(c, vec3<f32>(0.20, 0.03, 0.0), front * inside(hole - 0.035, s.px));
    return mix(c, vec3<f32>(1.0, 0.72, 0.12) * glow, front * inside(hole, s.px));
}

fn colours(s: Spot, t: f32) -> vec3<f32> {
    let p = s.out;
    let warp = vec3<f32>(noise(1.4 * p + vec3<f32>(0.0, 0.11 * t, 0.0), 121u), noise(1.4 * p + vec3<f32>(0.13 * t, 0.0, 5.0), 122u), noise(1.4 * p + vec3<f32>(7.0, 0.0, 0.12 * t), 123u));
    let n = noise(1.9 * p + 1.7 * warp + vec3<f32>(0.0, 0.0, 0.05 * t), 124u);
    let band = 0.5 + 0.5 * sin(13.0 * n + 0.9 * t);
    let c = spectrum(0.9 * n + 0.03 * t + 0.25 * p.y);
    return c * (0.25 + 0.75 * band) + 0.35 * smoothstep(0.93, 1.0, band);
}

fn picture(k: i32, s: Spot, t: f32) -> vec3<f32> {
    switch k {
        case 0: { return eyeball(s, t); }
        case 1: { return colours(s, t); }
        case 2: { return smiley(s, t); }
        case 3: { return planet(s, t); }
        case 4: { return basketball(s, t); }
        case 5: { return fireworks(s, t); }
        case 6: { return moon(s, t); }
        default: { return pumpkin(s, t); }
    }
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let radius = look.pucks.y;
    // Derivatives first, in uniform control flow.
    let pixel_m = max(length(dpdx(in.world_position.xyz)), length(dpdy(in.world_position.xyz)));
    var s: Spot;
    s.px = max(pixel_m / radius, 1e-5);
    s.out = normalize(in.world_normal);
    let middle = in.world_position.xyz - radius * s.out;
    s.fly = normalize(view.world_position - middle);
    let ahead = normalize(vec3<f32>(s.fly.x, 0.0, s.fly.z) + vec3<f32>(0.0, 0.0, 1e-4));
    let right = vec3<f32>(ahead.z, 0.0, -ahead.x);
    s.face = vec3<f32>(dot(s.out, right), s.out.y, dot(s.out, ahead));

    let t = globals.time;
    let turn = t / look.turns.x;
    let shown = i32(floor(turn)) % PICTURES;
    let held = i32(look.pucks.w);
    let into = fract(turn) * look.turns.x;
    // Over the last moments, tile by tile, the next one.
    let row = floor((0.5 + asin(clamp(s.out.y, -1.0, 1.0)) / (0.5 * TAU)) * look.turns.z);
    let level = ((row + 0.5) / look.turns.z - 0.5) * 0.5 * TAU;
    let columns = max(floor(2.0 * look.turns.z * cos(level)), 1.0);
    let column = floor((atan2(s.out.x, s.out.z) / TAU + 0.5) * columns);
    let waits = unit(i32(row), i32(column), 131u) * look.turns.y;
    let next = into > look.turns.x - look.turns.y + waits;
    let k = select(shown, (shown + 1) % PICTURES, next);
    let colour = picture(select(k, held, held >= 0), s, t);

    // Near by, the pucks: round lights in rows with the dark between them.
    let ring = asin(clamp(s.out.y, -1.0, 1.0)) * radius / look.pucks.z;
    let around = max(floor(TAU * cos((floor(ring) + 0.5) * look.pucks.z / radius) * radius / look.pucks.z), 1.0);
    let place = vec2<f32>(fract((atan2(s.out.x, s.out.z) / TAU + 0.5) * around), fract(ring)) - 0.5;
    let puck = 1.0 - smoothstep(0.30, 0.42, length(place));
    let apart = 1.0 - smoothstep(0.25 * look.pucks.z, 0.8 * look.pucks.z, pixel_m);
    let lit = mix(1.0, 0.12 + 1.75 * puck, apart);

    pbr_input.N = s.out;
    pbr_input.material.emissive = vec4<f32>(max(colour, vec3<f32>(0.0)) * lit * look.pucks.x, 0.0);
    let shaded = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, shaded);
    return out;
}
