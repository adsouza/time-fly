// Running water up close: how lively a stream is, the chop its flow carries, and the drops it
// throws. Plain WGSL over noise.wesl, registered as `package::stream`: water.wesl moves and
// shades the rivers' surface with it, and scatter.wesl throws the drops off the rapids' rocks.
//
// Mirrored by water/stream.rs, function for function (tests/region_gpu/white_water.rs holds the
// two together on the GPU).
//
// Positions near the eye must hold to a millimetre, but region-local ones are good to about a
// centimetre at a region's edge. So the chop takes a render-space position `p` (small) and the
// render origin `o` (region-local) apart, and adds them as whole cells and fractions
// (`stream_cell`): every scale is a power of two, so the division is exact.

import package::noise::{gradient_noise2, gradient_noise2_grad, gradient_noise3, hash2};

// Flow speeds (m/s) over which a stream goes from glassy to lively.
const STREAM_BRISK_MPS: vec2<f32> = vec2<f32>(0.35, 1.6);
// Half-widths (m) over which a river outgrows its liveliness: a broad river runs deep, and
// chops less than a brook as fast...
const STREAM_WIDE_M: vec2<f32> = vec2<f32>(15.0, 90.0);
// ...by up to this share.
const STREAM_WIDE_CALM: f32 = 0.7;
// Riffles and runs: a stream tumbles in still patches about this far (m) across, and runs
// smoother (this share as lively) between them.
const RIFFLE_M: f32 = 16.0;
const RIFFLE_FLOOR: f32 = 0.3;
// The chop's octaves: their cells (m) and their heights (m) in the liveliest water.
const CHOP_SCALE_M: vec3<f32> = vec3<f32>(2.0, 1.0, 0.5);
const CHOP_HEIGHT_M: vec3<f32> = vec3<f32>(0.22, 0.11, 0.045);
// The chop's flow map restarts every this many seconds (it divides the render clock's wrap).
const CHOP_PERIOD_S: f32 = 2.0;
// The froth's octaves, finer than the grid can carry: their cells (m), and the heights (m) of the
// ripples they shade the water with.
const FROTH_SCALE_M: vec2<f32> = vec2<f32>(0.5, 0.125);
const FROTH_RIPPLE_M: vec2<f32> = vec2<f32>(0.012, 0.004);
// How the octaves share the lace.
const FROTH_SHARE: vec2<f32> = vec2<f32>(0.6, 0.4);
// A web of froth is this many times narrower than its cell, and the lace's mean is this.
const FROTH_WEB: f32 = 3.0;
const FROTH_MEAN: f32 = 0.44;
// How deep the lace bites into white water, and the cover's soft edge.
const FROTH_BITE: f32 = 2.2;
const FROTH_EDGE: vec2<f32> = vec2<f32>(0.4, 0.62);
// Half of gravity (m/s²): a drop falls this times its age squared.
const HALF_GRAVITY_MPS2: f32 = 4.905;
// A spatter's cells a side (a droplet each, if any), a droplet's radius (in cells), at its
// smallest and what its hash adds, and how many of the cells hold one in the thick of it.
const SPATTER_CELLS: f32 = 8.0;
const SPATTER_DROP: vec2<f32> = vec2<f32>(0.12, 0.2);
const SPATTER_FULL: f32 = 0.75;
// A droplet is no wider than this many pixels to its rim, so one by the eye is no white ball.
const SPATTER_PIXELS: f32 = 3.0;

// How lively a river flowing at `speed` (m/s), `half_width` (m) wide to its middle, is: 0 to 1.
fn stream_life(speed: f32, half_width: f32) -> f32 {
    let brisk = smoothstep(STREAM_BRISK_MPS.x, STREAM_BRISK_MPS.y, speed);
    let wide = smoothstep(STREAM_WIDE_M.x, STREAM_WIDE_M.y, half_width);
    return brisk * (1.0 - STREAM_WIDE_CALM * wide);
}

// How much of its liveliness a stream shows at region-local xz: 1 in a riffle, RIFFLE_FLOOR in
// the runs between.
fn riffle_at(xz: vec2<f32>) -> f32 {
    let q = xz / RIFFLE_M;
    let n = gradient_noise2(vec2<i32>(floor(q)), fract(q), 401u);
    return RIFFLE_FLOOR + (1.0 - RIFFLE_FLOOR) * smoothstep(-0.15, 0.3, n);
}

// The flow maps' phase shift at region-local xz: over 400 m, so the restarts don't sweep a river
// in step.
fn flow_jitter(xz: vec2<f32>) -> f32 {
    let q = xz / 400.0;
    let c = floor(q);
    return gradient_noise3(vec3<i32>(vec2<i32>(c), 0), vec3<f32>(q - c, 0.0), 139u);
}

// The noise and its gradient (per m) at `p` from the render origin `o`, in cells of `s` m.
fn stream_cell(p: vec2<f32>, o: vec2<f32>, s: f32, seed: u32) -> vec3<f32> {
    let whole = floor(o / s);
    let q = p / s + (o / s - whole);
    let c = floor(q);
    let n = gradient_noise2_grad(vec2<i32>(c) + vec2<i32>(whole), q - c, seed);
    return vec3<f32>(n.x, n.yz / s);
}

// The chop at `p` from the render origin `o`, carried downstream by `flow` (m/s) at time `t`
// (s): its height (m) and slope (rise over run, x and z), each octave by its weight in `octaves`
// (0 skips it). Two flow-map phases half a period apart, each 0 where it restarts, normalised so
// the chop keeps its height through the cross-fade; `jitter` shifts them so a river's restarts
// never fall in step.
fn stream_chop(
    p: vec2<f32>,
    o: vec2<f32>,
    flow: vec2<f32>,
    t: f32,
    jitter: f32,
    octaves: vec3<f32>,
) -> vec3<f32> {
    let a = fract(t / CHOP_PERIOD_S + jitter);
    let b = fract(a + 0.5);
    var w = vec2<f32>(1.0 - abs(2.0 * a - 1.0), 1.0 - abs(2.0 * b - 1.0));
    w *= inverseSqrt(dot(w, w));
    let pa = p - flow * (CHOP_PERIOD_S * a);
    let pb = p - flow * (CHOP_PERIOD_S * b);
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < 3u; i++) {
        let weight = octaves[i];
        if weight > 0.0 {
            let s = CHOP_SCALE_M[i];
            let n = w.x * stream_cell(pa, o, s, 409u + 2u * i) + w.y * stream_cell(pb, o, s, 410u + 2u * i);
            sum += weight * CHOP_HEIGHT_M[i] * n;
        }
    }
    return sum;
}

// The froth at `p`, placed and carried as `stream_chop`'s water is: its lace (webs of bubbles
// along the noise's zero lines; 0 on average, about -0.3 to 0.7) and the slope (x and z) of the
// ripples under it, each octave by its weight in `weights` (0 skips it).
fn stream_froth(p: vec2<f32>, o: vec2<f32>, flow: vec2<f32>, t: f32, jitter: f32, weights: vec2<f32>) -> vec3<f32> {
    let a = fract(t / CHOP_PERIOD_S + jitter);
    let b = fract(a + 0.5);
    let w = vec2<f32>(1.0 - abs(2.0 * a - 1.0), 1.0 - abs(2.0 * b - 1.0));
    let pa = p - flow * (CHOP_PERIOD_S * a);
    let pb = p - flow * (CHOP_PERIOD_S * b);
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < 2u; i++) {
        let weight = weights[i];
        if weight > 0.0 {
            let s = FROTH_SCALE_M[i];
            let na = stream_cell(pa, o, s, 415u + 2u * i);
            let nb = stream_cell(pb, o, s, 416u + 2u * i);
            let webs = 1.0 - min(FROTH_WEB * abs(vec2<f32>(na.x, nb.x)), vec2<f32>(1.0));
            sum += weight * vec3<f32>(
                FROTH_SHARE[i] * (dot(w, webs) - FROTH_MEAN),
                FROTH_RIPPLE_M[i] * (w.x * na.yz + w.y * nb.yz),
            );
        }
    }
    return sum;
}

// How far each of the froth's octaves is resolved, `footprint` metres to a pixel.
fn froth_weights(footprint: f32) -> vec2<f32> {
    return 1.0 - smoothstep(vec2<f32>(0.25), vec2<f32>(0.6), footprint / FROTH_SCALE_M);
}

// How white water is that has `amount` (0 to 1) of foam, broken up by the froth's `lace`: a
// little foam is a few webs, and a lot is white with holes in it.
fn froth_cover(amount: f32, lace: f32) -> f32 {
    return smoothstep(FROTH_EDGE.x, FROTH_EDGE.y, amount * (1.0 + FROTH_BITE * lace));
}

// A hashed value in [0, 1) for a splash's lattice cell and a seed.
fn splash_unit(cell: vec2<i32>, seed: u32) -> f32 {
    return f32(hash2(cell, seed) >> 8u) / 16777216.0;
}

// The upward speed (m/s) of a drop thrown by water flowing at `speed` (m/s), `h` its hash.
fn splash_rise(speed: f32, h: f32) -> f32 {
    return (0.7 + 1.9 * h * h) * (0.55 + 0.25 * min(speed, 6.0));
}

// Where a drop thrown at `v` (m/s) is after `age` seconds, from where it left the water.
fn splash_path(v: vec3<f32>, age: f32) -> vec3<f32> {
    return v * age - vec3<f32>(0.0, HALF_GRAVITY_MPS2 * age * age, 0.0);
}

// How much of a pixel a spatter covers at `p` (-1 to 1 across its quad), `pixel` of those units
// to a pixel: a cloud of droplets, thick in the middle and none at its edge, each spatter its own
// by `seed`. Droplets finer than a pixel are drawn a pixel wide, and fewer.
fn splash_spatter(p: vec2<f32>, seed: u32, pixel: f32) -> f32 {
    let q = (0.5 * p + 0.5) * SPATTER_CELLS;
    let c = floor(q);
    let cell = vec2<i32>(c) + vec2<i32>(16 * i32(seed), 0);
    let h = vec2<f32>(splash_unit(cell, 471u), splash_unit(cell, 473u));
    let middle = c + 0.35 + 0.3 * h;
    let cells = 0.5 * SPATTER_CELLS * pixel;
    let own = min(SPATTER_DROP.x + SPATTER_DROP.y * pow(splash_unit(cell, 477u), 3.0), SPATTER_PIXELS * cells);
    let radius = max(own, min(0.7 * cells, 0.65));
    let out = 2.0 * middle / SPATTER_CELLS - 1.0;
    let share = SPATTER_FULL * (1.0 - dot(out, out)) * own / radius;
    if splash_unit(cell, 479u) >= share {
        return 0.0;
    }
    return 1.0 - smoothstep(0.5 * radius, radius, distance(q, middle));
}
