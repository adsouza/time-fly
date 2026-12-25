// The late water's faucet (ui::notices::faucet): a brass tap pours into a valley cut through the
// middle, whose lake rises while the region is redrawn with its rivers and lakes. Once full, it
// spills over the lower bank, off the land and down out of the view for as long as the wait
// lasts.
//
// Everything is drawn from signed distances in a square across the node's top (y down, side 1),
// so it stays sharp at any UI scale. The node reaches on below the square, to the foot of the
// view, and only the falling water is drawn there.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct FaucetParams {
    // (how full the lake is 0 to 1, seconds the water has run, opacity, seconds it has spilled).
    pour: vec4<f32>,
}

@group(1) @binding(0) var<uniform> faucet: FaucetParams;

// The stream's middle, and where it leaves the spout.
const STREAM_X: f32 = 0.6;
const SPOUT_Y: f32 = 0.4;
// The lake's surface when empty and when full.
const LAKE_LOW_Y: f32 = 0.862;
const LAKE_FULL_Y: f32 = BANK_Y - SPILL_DEPTH;
// The lower bank's crest, the land's edge past it, and how deep the overflow runs over both.
const BANK_X: f32 = 0.82;
const BANK_Y: f32 = 0.712;
const EDGE_X: f32 = 0.9;
const SPILL_DEPTH: f32 = 0.019;
// How long the overflow takes from the bank to the land's edge (s), and how it falls from there:
// its speed over the edge (sides a second) and half its pull (sides a second squared).
const BANK_RUN_S: f32 = 0.8;
const FALL_SPEED: f32 = 0.3;
const FALL_PULL: f32 = 0.75;
// Drops thrown up where the stream lands, and how long each flies (s).
const DROPS: i32 = 6;
const DROP_S: f32 = 0.55;

fn srgb(r: f32, g: f32, b: f32) -> vec3<f32> {
    let c = vec3<f32>(r, g, b) / 255.0;
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// Straight-alpha "over" in linear light.
fn over(dst: vec4<f32>, rgb: vec3<f32>, a: f32) -> vec4<f32> {
    let alpha = a + dst.a * (1.0 - a);
    return vec4<f32>((rgb * a + dst.rgb * dst.a * (1.0 - a)) / max(alpha, 1e-4), alpha);
}

fn capsule(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let along = clamp(dot(p - a, b - a) / dot(b - a, b - a), 0.0, 1.0);
    return length(p - mix(a, b, along)) - r;
}

fn rounded_box(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, r: f32) -> f32 {
    let q = abs(p - 0.5 * (lo + hi)) - (0.5 * (hi - lo) - r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// The pipe from the wall plate, over its bend and down to the spout.
fn pipe_sd(p: vec2<f32>) -> f32 {
    let bend = vec2<f32>(STREAM_X - 0.1, 0.34);
    let q = p - bend;
    var sd = abs(length(q) - 0.1) - 0.036;
    if q.x < 0.0 || q.y > 0.0 {
        sd = min(
            capsule(p, vec2<f32>(0.17, 0.24), vec2<f32>(bend.x, 0.24), 0.036),
            capsule(p, vec2<f32>(STREAM_X, 0.34), vec2<f32>(STREAM_X, 0.36), 0.036),
        );
    }
    return sd;
}

// The tap: the pipe, its wall plate, valve, spout ring and cross handle.
fn tap_sd(p: vec2<f32>) -> f32 {
    var sd = pipe_sd(p);
    sd = min(sd, rounded_box(p, vec2<f32>(0.13, 0.155), vec2<f32>(0.172, 0.325), 0.014));
    sd = min(sd, length(p - vec2<f32>(0.35, 0.236)) - 0.064);
    sd = min(sd, rounded_box(p, vec2<f32>(STREAM_X - 0.047, 0.365), vec2<f32>(STREAM_X + 0.047, SPOUT_Y), 0.01));
    sd = min(sd, capsule(p, vec2<f32>(0.35, 0.1), vec2<f32>(0.35, 0.2), 0.017));
    sd = min(sd, capsule(p, vec2<f32>(0.27, 0.095), vec2<f32>(0.43, 0.095), 0.014));
    sd = min(sd, length(p - vec2<f32>(0.262, 0.095)) - 0.024);
    sd = min(sd, length(p - vec2<f32>(0.438, 0.095)) - 0.024);
    return min(sd, length(p - vec2<f32>(0.35, 0.09)) - 0.026);
}

// The land's surface: a high hill under the tap, the valley under the stream, then the lower
// bank, which falls away to the land's edge.
fn ground_y(x: f32) -> f32 {
    let hill = 0.595 + 0.03 * smoothstep(0.25, 0.08, x) + 0.012 * sin(x * 21.0);
    let bank = BANK_Y + 3.0 * (x - BANK_X) * (x - BANK_X);
    let v = (x - STREAM_X + 0.01) / 0.165;
    let land = mix(hill, bank, smoothstep(0.42, 0.72, x));
    return mix(land, 0.875, exp(-v * v * v * v));
}

// The water falling off the land's edge, `dropped` below it: xyz its colour, w its cover. It
// leaves the edge rounded, hangs as a sheet, and tears into strands and drops as it speeds up.
fn falling_water(p: vec2<f32>, dropped: f32, fallen: f32, t: f32, cover: f32) -> vec4<f32> {
    // When the water here left the edge: what is drawn on it so speeds up as it falls.
    let since = (sqrt(FALL_SPEED * FALL_SPEED + 4.0 * FALL_PULL * max(dropped, 0.0)) - FALL_SPEED) / (2.0 * FALL_PULL);
    let left_at = t - since;
    let torn = smoothstep(0.25, 1.1, dropped);
    let half_width = 0.018 + 0.012 * torn;
    let sheet_x = EDGE_X + 0.024 * sqrt(clamp(dropped / 0.05, 0.0, 1.0)) + 0.0015 * sin(left_at * 23.0);
    let across = (p.x - sheet_x) / half_width;
    let sheet = max((abs(across) - 1.0) * half_width, max(-dropped, dropped - fallen));
    // Strands side by side, each breaking up in its own time.
    let strand = floor(across * 2.5 + 0.4 * sin(left_at * 5.0));
    let strand_mid = cos((across * 2.5 + 0.4 * sin(left_at * 5.0)) * 6.283) * -0.5 + 0.5;
    let beat = 0.5 + 0.5 * sin(left_at * (15.0 + 2.0 * strand) + strand * 2.4);
    let whole = mix(1.0, smoothstep(0.35, 0.65, beat) * smoothstep(0.1, 0.5, strand_mid), torn);
    let streaks = sin(across * 4.7 + 2.0 * sin(left_at * 11.0)) * sin(left_at * 26.0);
    let color = mix(srgb(92.0, 178.0, 214.0), srgb(214.0, 240.0, 248.0), 0.5 + 0.5 * streaks);
    let body = clamp(0.5 - sheet * cover, 0.0, 1.0);
    let edge = clamp(0.5 - (sheet - 0.004) * cover, 0.0, 1.0) * 0.55 * (1.0 - torn);
    let shaded = mix(srgb(40.0, 96.0, 140.0), color, body);
    return vec4<f32>(shaded, max(body, edge) * whole * step(0.001, fallen));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let cover = in.size.x;
    let p = in.uv * in.size / in.size.x;
    let t = faucet.pour.y;
    let outline = srgb(30.0, 38.0, 52.0);
    var out = vec4<f32>(0.0);

    // The block of land, cut open: grass over soil over rock.
    let block = rounded_box(p, vec2<f32>(0.07, 0.5), vec2<f32>(EDGE_X, 0.965), 0.04);
    let ground = ground_y(p.x);
    // The slope makes the vertical distance too long on the valley's sides.
    let slope = (ground_y(p.x + 0.004) - ground_y(p.x - 0.004)) / 0.008;
    let land = max(block, (ground - p.y) / sqrt(1.0 + slope * slope));
    out = over(out, outline, clamp(0.5 - (land - 0.006) * cover, 0.0, 1.0) * 0.5);
    let depth = p.y - ground;
    let seam = 0.006 * sin(p.x * 34.0);
    var soil = mix(srgb(140.0, 98.0, 62.0), srgb(92.0, 66.0, 48.0), smoothstep(0.02, 0.22, depth));
    soil = mix(soil, srgb(112.0, 104.0, 100.0), smoothstep(0.915, 0.92, p.y + seam) * 0.8);
    let grass = mix(srgb(132.0, 168.0, 82.0), srgb(88.0, 128.0, 62.0), smoothstep(0.0, 0.024, depth));
    let turf = smoothstep(0.03, 0.022, depth + 0.004 * sin(p.x * 90.0));
    out = over(out, mix(soil, grass, turf), clamp(0.5 - land * cover, 0.0, 1.0));

    // The lake, with rings running out from where the stream lands.
    let away = abs(p.x - STREAM_X);
    let lake_y = mix(LAKE_LOW_Y, LAKE_FULL_Y, clamp(faucet.pour.x, 0.0, 1.0));
    let rings = 0.005 * sin(away * 75.0 - t * 11.0) * exp(-away * 9.0);
    // Past the bank's crest the overflow hugs the slope, as far as it has run.
    let spill = clamp(faucet.pour.w / BANK_RUN_S, 0.0, 1.0);
    let spilled_x = mix(BANK_X, EDGE_X, spill);
    let ripple = 0.0025 * sin(p.x * 95.0 - t * 16.0) * smoothstep(BANK_X - 0.05, BANK_X + 0.03, p.x);
    let surface = max(lake_y + rings, select(0.0, ground - SPILL_DEPTH, p.x > BANK_X)) + ripple * spill;
    let reach_x = select(BANK_X, spilled_x, spill > 0.0);
    let lake = max(max(surface - p.y, (p.y - ground) / sqrt(1.0 + slope * slope)), p.x - reach_x);
    let lake_a = clamp(0.5 - lake * cover, 0.0, 1.0);
    var water = mix(srgb(98.0, 180.0, 200.0), srgb(31.0, 92.0, 138.0), smoothstep(0.0, 0.16, p.y - surface));
    water += vec3<f32>(0.5) * smoothstep(0.009, 0.003, p.y - surface);
    // Bubbles carried down under the stream.
    let sunk = p.y - surface;
    let churn = 0.5 + 0.5 * sin(p.x * 190.0 + sin(p.y * 80.0 - t * 14.0) * 2.0);
    water += vec3<f32>(0.35) * churn * smoothstep(0.045, 0.0, away) * smoothstep(0.085, 0.0, sunk);
    out = over(out, water, lake_a);

    // Off the land's edge the overflow falls to the foot of the view.
    let falls_for = max(faucet.pour.w - BANK_RUN_S, 0.0);
    let fallen = (FALL_SPEED + FALL_PULL * falls_for) * falls_for;
    let dropped = p.y - (ground_y(EDGE_X) - SPILL_DEPTH);
    let falling = falling_water(p, dropped, fallen, t, cover);
    out = over(out, falling.rgb, falling.a);

    // The stream: it narrows as it falls, and its light and dark streaks run down with it.
    let fall = clamp((p.y - SPOUT_Y) / (lake_y + rings - SPOUT_Y), 0.0, 1.0);
    let wobble = 0.0022 * sin(p.y * 42.0 - t * 19.0) * fall;
    let half_width = 0.028 - 0.011 * sqrt(fall) + 0.0018 * sin(p.y * 67.0 - t * 27.0);
    let across = (p.x - STREAM_X - wobble) / half_width;
    let stream = max((abs(across) - 1.0) * half_width, max(SPOUT_Y - 0.012 - p.y, p.y - lake_y - rings - 0.004));
    out = over(out, srgb(40.0, 96.0, 140.0), clamp(0.5 - (stream - 0.004) * cover, 0.0, 1.0) * 0.55);
    let streaks = sin(across * 5.0 + 2.0 * sin(p.y * 17.0 - t * 12.0)) * sin(p.y * 31.0 - t * 24.0);
    var pouring = mix(srgb(92.0, 178.0, 214.0), srgb(196.0, 232.0, 244.0), 0.5 + 0.4 * streaks);
    pouring = mix(pouring, vec3<f32>(1.0), smoothstep(0.28, 0.0, abs(across + 0.45)) * 0.7);
    out = over(out, pouring, clamp(0.5 - stream * cover, 0.0, 1.0));

    // Foam and drops thrown up where it lands.
    let foam_at = (p - vec2<f32>(STREAM_X, lake_y + rings)) / vec2<f32>(0.05 + 0.006 * sin(t * 17.0), 0.011);
    out = over(out, vec3<f32>(0.95), smoothstep(1.0, 0.5, length(foam_at)) * 0.85);
    for (var i = 0; i < DROPS; i++) {
        let turn = t / DROP_S + f32(i) / f32(DROPS);
        let flown = fract(turn);
        // Each flight is thrown a little differently from the last.
        let reach = fract(sin(f32(i) * 12.99 + floor(turn) * 78.23) * 437.58);
        let side = select(-1.0, 1.0, i % 2 == 0);
        let at = vec2<f32>(
            STREAM_X + side * (0.02 + (0.05 + 0.06 * reach) * flown),
            lake_y - (0.16 + 0.14 * reach) * flown * (1.0 - flown) * 2.0,
        );
        let drop = length(p - at) - 0.0075 * (1.0 - 0.4 * flown);
        out = over(out, srgb(60.0, 128.0, 170.0), clamp(0.5 - (drop - 0.003) * cover, 0.0, 1.0) * 0.6);
        out = over(out, srgb(205.0, 236.0, 246.0), clamp(0.5 - drop * cover, 0.0, 1.0));
    }

    // The tap, over the stream's top: rounded brass, lit from the upper left.
    let tap = tap_sd(p);
    out = over(out, outline, clamp(0.5 - (tap - 0.006) * cover, 0.0, 1.0) * 0.8);
    if tap < 0.004 {
        let e = 0.002;
        let out_from = vec2<f32>(
            tap_sd(p + vec2<f32>(e, 0.0)) - tap_sd(p - vec2<f32>(e, 0.0)),
            tap_sd(p + vec2<f32>(0.0, e)) - tap_sd(p - vec2<f32>(0.0, e)),
        ) / (2.0 * e);
        let rim = clamp(1.0 + tap / 0.036, 0.0, 1.0);
        let n = normalize(vec3<f32>(out_from * rim, sqrt(max(1.0 - rim * rim, 0.02))));
        let light = normalize(vec3<f32>(-0.4, -0.7, 0.6));
        let lit = max(dot(n, light), 0.0);
        var brass = mix(srgb(112.0, 70.0, 30.0), srgb(232.0, 178.0, 84.0), lit);
        brass += srgb(255.0, 240.0, 200.0) * pow(max(dot(n, normalize(light + vec3<f32>(0.0, 0.0, 1.0))), 0.0), 40.0) * 0.8;
        out = over(out, brass, clamp(0.5 - tap * cover, 0.0, 1.0));
    }
    return vec4<f32>(out.rgb, out.a * faucet.pour.z);
}
