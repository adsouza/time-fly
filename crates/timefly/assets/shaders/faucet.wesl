// The late water's faucet (ui::notices::faucet): a brass tap pours into a valley in a block of
// land, whose lake rises while the region is redrawn with its rivers and lakes. Once full, it
// spills through a notch in the lower bank, off the land and down out of the view for as long as
// the wait lasts, and the block turns a quarter round to bring that side to the front.
//
// Everything is drawn in a square across the node's top (y down, side 1). The tap and the
// falling water are signed distances, so they stay sharp at any UI scale; the block is a solid,
// seen a little from above, that each pixel looks along a few rays into. The node reaches on
// below the square, to the foot of the view, and only the falling water is drawn there.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct FaucetParams {
    // (how full the lake is 0 to 1, seconds the water has run, opacity, seconds it has spilled).
    pour: vec4<f32>,
    // (cosine and sine of the block's turn, seconds since something splashed into the lake or
    // out of it, its distance along the block from the stream).
    turn: vec4<f32>,
}

@group(1) @binding(0) var<uniform> faucet: FaucetParams;

// The stream's middle, and where it leaves the spout.
const STREAM_X: f32 = 0.6;
const SPOUT_Y: f32 = 0.4;
// The lake's surface when empty and when full.
const LAKE_LOW_Y: f32 = 0.862;
const LAKE_FULL_Y: f32 = BANK_Y - SPILL_DEPTH;
// The block turns about the stream. Its left side, bottom and half its depth, and the sine and
// cosine of how far from above it is seen; points at the height of the full lake keep their
// place.
const BLOCK_X: f32 = 0.07;
const BLOCK_Y: f32 = 0.94;
const BLOCK_Z: f32 = 0.26;
const ABOVE_SIN: f32 = 0.309;
const ABOVE_COS: f32 = 0.951;
// The rays a pixel looks along, and the steps each takes through the block.
const RAYS: i32 = 4;
const STEPS: i32 = 14;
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
// How long a splash's drops fly (s).
const SPLASH_S: f32 = 0.8;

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

// The land's surface: a high hill under the tap, the valley under the stream, open at the
// block's front and closed at its back, then the lower bank, which has a notch in its middle and
// falls away to the land's edge.
fn ground_y(x: f32, z: f32) -> f32 {
    let hill = 0.625 - 0.03 * smoothstep(0.08, 0.25, x) + 0.012 * sin(x * 21.0 + z * 9.0);
    let notch = 0.045 * smoothstep(0.04, 0.13, abs(z));
    let bank = BANK_Y + 3.0 * (x - BANK_X) * (x - BANK_X) - notch;
    let v = (x - STREAM_X + 0.01) / 0.165;
    let valley = exp(-v * v * v * v) * smoothstep(-0.24, -0.1, z);
    return mix(mix(hill, bank, smoothstep(0.42, 0.72, x)), 0.875, valley);
}

// The water's surface: the lake, and past the bank's crest the overflow, which hugs the slope
// as far as it has run.
fn water_y(x: f32, lake_y: f32) -> f32 {
    let past = x - BANK_X;
    let run = clamp(faucet.pour.w / BANK_RUN_S, 0.0, 1.0) * (EDGE_X - BANK_X + 0.001);
    return select(lake_y, select(1.0, BANK_Y + 3.0 * past * past - SPILL_DEPTH, past < run), past > 0.0);
}

// The colour of water `sunk` below its surface.
fn water_color(sunk: f32) -> vec3<f32> {
    return mix(srgb(98.0, 180.0, 200.0), srgb(31.0, 92.0, 138.0), smoothstep(0.0, 0.16, sunk));
}

// The colour of the land cut open `depth` below its surface at `y`: grass over soil over rock.
fn land_color(depth: f32, y: f32, along: f32) -> vec3<f32> {
    var soil = mix(srgb(140.0, 98.0, 62.0), srgb(92.0, 66.0, 48.0), smoothstep(0.02, 0.22, depth));
    let seam = 0.006 * sin(along * 34.0);
    soil = mix(soil, srgb(112.0, 104.0, 100.0), smoothstep(0.892, 0.897, y + seam) * 0.8);
    let turf = 1.0 - smoothstep(0.016, 0.024, depth + 0.004 * sin(along * 90.0));
    return mix(soil, srgb(96.0, 138.0, 66.0), turf);
}

// The block along the ray through `p`: its colour, and whether the ray meets it.
fn block_along(p: vec2<f32>, lake_y: f32) -> vec4<f32> {
    let turn = faucet.turn.xy;
    // A point `near` towards the viewer is at `from + near * to` (x and z from the stream).
    let from_stream = (p.x - STREAM_X) * vec2<f32>(turn.x, -turn.y);
    let to_viewer = turn.yx;
    let lo = vec2<f32>(BLOCK_X - STREAM_X, -BLOCK_Z);
    let hi = vec2<f32>(EDGE_X - STREAM_X, BLOCK_Z);
    // The turn's ends would divide by nothing.
    let safe = max(to_viewer, vec2<f32>(1e-4));
    let nearest = (hi - from_stream) / safe;
    let farthest = (lo - from_stream) / safe;
    // The ray's height falls as it goes away from the viewer, down to the block's bottom.
    let level = LAKE_FULL_Y + (p.y - LAKE_FULL_Y) / ABOVE_COS;
    let fall = ABOVE_SIN / ABOVE_COS;
    let enter = min(nearest.x, nearest.y);
    let leave = max(max(farthest.x, farthest.y), (level - BLOCK_Y) / fall);
    if enter <= leave {
        return vec4<f32>(0.0);
    }
    // How far the ray is above the ground and the water, at the last step and at this one.
    var above = vec2<f32>(0.0);
    var surfaces = vec2<f32>(0.0);
    var near = enter;
    var share = -1.0;
    var wet = false;
    for (var i = 0; i <= STEPS; i++) {
        let next = mix(enter, leave, f32(i) / f32(STEPS));
        let at = from_stream + next * to_viewer;
        let now = vec2<f32>(ground_y(STREAM_X + at.x, at.y), water_y(STREAM_X + at.x, lake_y));
        let clear = now - (level - next * fall);
        if min(clear.x, clear.y) <= 0.0 {
            // Where between the two steps it meets each, as if both were flat there.
            let met = above / max(above - clear, vec2<f32>(1e-5));
            let meets = select(vec2<f32>(2.0), met, clear <= vec2<f32>(0.0));
            wet = meets.y < meets.x || (i == 0 && now.y < now.x);
            share = select(min(meets.x, meets.y), 1.0, i == 0);
            near = mix(near, next, share);
            surfaces = mix(surfaces, now, share);
            break;
        }
        above = clear;
        surfaces = now;
        near = next;
    }
    if share < 0.0 {
        return vec4<f32>(0.0);
    }
    let ground = surfaces.x;
    let water = surfaces.y;
    let at = from_stream + near * to_viewer;
    let y = level - near * fall;
    var color = vec3<f32>(0.0);
    if near >= enter {
        // On a side: the end past the bank, or the front.
        let end = nearest.x < nearest.y;
        let along = select(at.x, at.y + 0.4, end);
        color = land_color(y - ground, y, along);
        if y < ground {
            color = water_color(y - water);
            // Bubbles carried down under the stream.
            let churn = 0.5 + 0.5 * sin(at.x * 190.0 + sin(y * 80.0 - faucet.pour.y * 14.0) * 2.0);
            let sunk = 1.0 - smoothstep(0.0, 0.085, y - water);
            color += vec3<f32>(0.35) * churn * (1.0 - smoothstep(0.0, 0.045, abs(at.x))) * sunk;
        }
        // Lit from the front, a little from the left.
        color *= mix(0.62, 1.0, select(turn.x, turn.y, end));
    } else if wet {
        let away = length(at);
        let rings = sin(away * 75.0 - faucet.pour.y * 11.0) * exp(-away * 9.0);
        let sunk = clamp(ground - water, 0.0, 0.2);
        color = water_color(0.4 * sunk) + vec3<f32>(0.10) * rings;
        // Pale at the shore, and streaked where it runs out over the bank.
        color += vec3<f32>(0.25) * (1.0 - smoothstep(0.0, 0.012, sunk));
        let run = smoothstep(BANK_X - STREAM_X - 0.12, EDGE_X - STREAM_X, at.x);
        color += vec3<f32>(0.1) * run * sin(at.y * 120.0 + 2.0 * sin(at.x * 30.0 - faucet.pour.y * 9.0));
        // The ring a splash leaves.
        let from_splash = length(at - vec2<f32>(faucet.turn.w, 0.0)) - 0.16 * faucet.turn.z;
        color += vec3<f32>(0.5) * exp(-from_splash * from_splash * 9000.0) * max(1.0 - faucet.turn.z, 0.0);
    } else {
        let tuft = sin(at.x * 97.0 + 3.0 * sin(at.y * 41.0)) * sin(at.y * 83.0 + 2.0 * sin(at.x * 37.0));
        let low = smoothstep(0.56, 0.75, ground);
        color = mix(srgb(136.0, 172.0, 84.0), srgb(98.0, 140.0, 66.0), low) * (1.0 + 0.08 * tuft);
        // Bare earth down the valley's sides.
        color = mix(color, srgb(140.0, 98.0, 62.0), smoothstep(0.72, 0.8, ground));
    }
    return vec4<f32>(color, 1.0);
}

// The water falling off the land's edge, `p` from its middle: xyz its colour, w its cover. It
// leaves the edge rounded, hangs as a sheet, and tears into strands and drops as it speeds up.
fn falling_water(p: vec2<f32>, fallen: f32, t: f32, cover: f32) -> vec4<f32> {
    let dropped = p.y;
    // When the water here left the edge: what is drawn on it so speeds up as it falls.
    let since = (sqrt(FALL_SPEED * FALL_SPEED + 4.0 * FALL_PULL * max(dropped, 0.0)) - FALL_SPEED) / (2.0 * FALL_PULL);
    let left_at = t - since;
    let torn = smoothstep(0.25, 1.1, dropped);
    let facing = faucet.turn.y;
    // Broad falls draw in as they speed up.
    let half_width = mix(0.018 + 0.012 * torn, 0.075 - 0.025 * smoothstep(0.0, 0.6, dropped), facing);
    let out_by = 0.024 * sqrt(clamp(dropped / 0.05, 0.0, 1.0)) * faucet.turn.x;
    let across = (p.x - out_by - 0.0015 * sin(left_at * 23.0)) / half_width;
    let sheet = max((abs(across) - 1.0) * half_width, max(-dropped, dropped - fallen));
    let strands = mix(2.5, 4.5, facing);
    // Strands side by side, each breaking up in its own time.
    let strand = floor(across * strands + 0.4 * sin(left_at * 5.0));
    let strand_mid = cos((across * strands + 0.4 * sin(left_at * 5.0)) * 6.283) * -0.5 + 0.5;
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
    let lake_y = mix(LAKE_LOW_Y, LAKE_FULL_Y, clamp(faucet.pour.x, 0.0, 1.0));

    // The block of land and its lake: the pixel's four rays go through a turned square.
    var block = vec4<f32>(0.0);
    for (var i = 0; i < RAYS; i++) {
        let corner = vec2<f32>(f32(i % 2) - 0.5, f32(i / 2) - 0.5);
        let aside = vec2<f32>(corner.x * 0.5 - corner.y * 0.25, corner.y * 0.5 + corner.x * 0.25);
        block += block_along(p + aside / cover, lake_y);
    }
    out = over(out, block.rgb / max(block.a, 1.0), block.a / f32(RAYS));

    // Off the land's edge the overflow falls to the foot of the view: a thin sheet from the
    // side, broad from in front.
    let falls_for = max(faucet.pour.w - BANK_RUN_S, 0.0);
    let fallen = (FALL_SPEED + FALL_PULL * falls_for) * falls_for;
    let edge = vec2<f32>(EDGE_X - STREAM_X, BANK_Y + 3.0 * (EDGE_X - BANK_X) * (EDGE_X - BANK_X) - SPILL_DEPTH);
    let edge_at = vec2<f32>(
        STREAM_X + edge.x * faucet.turn.x,
        LAKE_FULL_Y + (edge.y - LAKE_FULL_Y) * ABOVE_COS + edge.x * faucet.turn.y * ABOVE_SIN,
    );
    let falling = falling_water(p - edge_at, fallen, t, cover);
    out = over(out, falling.rgb, falling.a);

    // Where the stream meets the lake.
    let rings = 0.003 * sin(t * 11.0);
    let lands_y = LAKE_FULL_Y + (lake_y - LAKE_FULL_Y) * ABOVE_COS;

    // The stream: it narrows as it falls, and its light and dark streaks run down with it.
    let fall = clamp((p.y - SPOUT_Y) / (lands_y + rings - SPOUT_Y), 0.0, 1.0);
    let wobble = 0.0022 * sin(p.y * 42.0 - t * 19.0) * fall;
    let half_width = 0.028 - 0.011 * sqrt(fall) + 0.0018 * sin(p.y * 67.0 - t * 27.0);
    let across = (p.x - STREAM_X - wobble) / half_width;
    let stream = max((abs(across) - 1.0) * half_width, max(SPOUT_Y - 0.012 - p.y, p.y - lands_y - rings - 0.004));
    out = over(out, srgb(40.0, 96.0, 140.0), clamp(0.5 - (stream - 0.004) * cover, 0.0, 1.0) * 0.55);
    let streaks = sin(across * 5.0 + 2.0 * sin(p.y * 17.0 - t * 12.0)) * sin(p.y * 31.0 - t * 24.0);
    var pouring = mix(srgb(92.0, 178.0, 214.0), srgb(196.0, 232.0, 244.0), 0.5 + 0.4 * streaks);
    pouring = mix(pouring, vec3<f32>(1.0), smoothstep(0.28, 0.0, abs(across + 0.45)) * 0.7);
    out = over(out, pouring, clamp(0.5 - stream * cover, 0.0, 1.0));

    // Foam and drops thrown up where it lands.
    let foam_at = (p - vec2<f32>(STREAM_X, lands_y + rings)) / vec2<f32>(0.05 + 0.006 * sin(t * 17.0), 0.016);
    out = over(out, vec3<f32>(0.95), smoothstep(1.0, 0.5, length(foam_at)) * 0.85);
    let splash_at = vec2<f32>(
        STREAM_X + faucet.turn.w * faucet.turn.x,
        lands_y + faucet.turn.w * faucet.turn.y * ABOVE_SIN,
    );
    for (var i = 0; i < 2 * DROPS; i++) {
        // The stream's drops fly for ever; a splash throws as many once.
        let splash = i >= DROPS;
        if splash && faucet.turn.z > SPLASH_S {
            break;
        }
        let turn = select(t / DROP_S + f32(i) / f32(DROPS), faucet.turn.z / SPLASH_S, splash);
        let flown = fract(turn);
        let source = select(vec2<f32>(STREAM_X, lands_y), splash_at, splash);
        let far = select(1.0, 1.9, splash);
        // Each flight is thrown a little differently from the last.
        let reach = fract(sin(f32(i) * 12.99 + floor(turn) * 78.23) * 437.58);
        let side = select(-1.0, 1.0, i % 2 == 0);
        let at = vec2<f32>(
            source.x + side * (0.02 + far * (0.05 + 0.06 * reach) * flown),
            source.y - far * (0.16 + 0.14 * reach) * flown * (1.0 - flown) * 2.0,
        );
        let drop = length(p - at) - select(0.0075, 0.012, splash) * (1.0 - 0.4 * flown);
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
