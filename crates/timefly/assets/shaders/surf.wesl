// The surf at the edge of the sea and the lakes up close: a ragged front of bubbles that the wash
// pushes up the beach, and the net of old foam it trails, torn by the backwash. Plain WGSL over
// noise.wesl and stream.wesl, registered as `package::surf` for water.wesl, which from farther
// off draws a plain band and line instead.
//
// Everything lies at a place `p` from the render origin that rides with the wash (`wash_place`),
// so the foam keeps its shape as the edge runs up and down; the scales are powers of two and `o`
// (the origin, region-local) comes apart, as in stream.wesl (`stream_cell`).

import package::noise::hash2;
import package::stream::{froth_weights, stream_cell, stream_froth};

// The farthest (m) the foam is carried with the edge.
const SURF_RIDE_M: f32 = 25.0;
// The beach's slope is measured over this far (m) out from a place.
const SURF_PROBE_M: f32 = 3.0;
// The edge of the wash runs in tongues, this far (m) between the tips and the bays at most. The
// floor's slope counts for no more than this in it, or the bays of a steep shore would lie bare.
const SURF_TONGUE_M: f32 = 1.7;
const SURF_TONGUE_SLOPE: f32 = 0.08;
// The front of bubbles is this wide (m), at its thinnest and what the tongues add.
const SURF_FRONT_M: vec2<f32> = vec2<f32>(0.35, 1.5);
// The net behind it reaches this far (m) out, at its shortest and longest.
const SURF_NET_M: vec2<f32> = vec2<f32>(3.5, 11.0);
// Its meshes are this wide (m), and the webs between them this thick (in meshes), at the
// thinnest and the thickest.
const SURF_MESH_M: f32 = 1.0;
const SURF_WEB: vec2<f32> = vec2<f32>(0.15, 0.55);
// Its bubbles, big and small: their size (m), and how deep each eats into the foam.
const SURF_BUBBLE_M: vec2<f32> = vec2<f32>(0.125, 0.03125);
const SURF_BUBBLE_BITE: vec2<f32> = vec2<f32>(0.8, 0.7);
// A cell's mean distance from its walls (`cell_wall`).
const CELL_MEAN: f32 = 0.33;
// How thick foam is drawn white: the cover's soft edge, and how deep the lace bites into it.
const SURF_EDGE: vec2<f32> = vec2<f32>(0.4, 0.7);
const SURF_BITE: f32 = 2.0;
// How far the meshes are bent: this times a noise's slope (per m).
const SURF_BEND_M2: f32 = 0.12;
// The surf is drawn up close where a pixel is under the first of these (m), and not at all from
// the second on.
const SURF_NEAR_M: vec2<f32> = vec2<f32>(0.3, 0.9);
// How steep the heaps of bubbles look beside a stream's froth.
const SURF_HEAP: f32 = 3.0;

struct Surf {
    // How much of the water the foam hides.
    cover: f32,
    // How bright it is: dark between the bubbles' heaps.
    shade: f32,
    // The heaps' slope (x and z).
    tilt: vec2<f32>,
}

// How much of the close surf shows, `footprint` metres to a pixel.
fn surf_near(footprint: f32) -> f32 {
    return 1.0 - smoothstep(SURF_NEAR_M.x, SURF_NEAR_M.y, footprint);
}

// Where the water at `p` was before the wash carried it `level` metres up a beach of this `slope`
// that falls away `seaward`.
fn wash_place(p: vec2<f32>, seaward: vec2<f32>, slope: f32, level: f32) -> vec2<f32> {
    return p + seaward * clamp(level / slope, -SURF_RIDE_M, SURF_RIDE_M);
}

// How far (0 to 1) the bays reach back from the tongues' tips at `p`.
fn surf_bays(p: vec2<f32>, o: vec2<f32>) -> f32 {
    let n = stream_cell(p, o, 8.0, 431u).x + 0.7 * stream_cell(p, o, 2.0, 433u).x
        + 0.3 * stream_cell(p, o, 0.5, 435u).x;
    return 0.5 + 0.5 * tanh(1.5 * n);
}

// How far (in cells) `p` lies from the wall between the two nearest of a froth of cells `s` m
// across: each lattice cell holds one's middle, anywhere in it.
fn cell_wall(p: vec2<f32>, o: vec2<f32>, s: f32, seed: u32) -> f32 {
    let whole = floor(o / s);
    let q = p / s + (o / s - whole);
    let c = floor(q);
    var nearest = 9.0;
    var next = 9.0;
    for (var i = -1; i <= 1; i++) {
        for (var j = -1; j <= 1; j++) {
            let cell = vec2<i32>(c) + vec2<i32>(whole) + vec2<i32>(i, j);
            let h = hash2(cell, seed);
            let middle = vec2<f32>(f32(h & 0xffffu), f32(h >> 16u)) / 65536.0;
            let d = distance(q - c, vec2<f32>(f32(i), f32(j)) + middle);
            next = select(min(next, d), nearest, d < nearest);
            nearest = min(nearest, d);
        }
    }
    return next - nearest;
}

// The surf `out_m` metres out from the water's edge, with the `bays` there, while the edge runs
// up the beach (`surge` 1) or back down it (-1), at time `t`; `toward` is the way to the shore.
fn surf_at(
    p: vec2<f32>, o: vec2<f32>, out_m: f32, bays: f32, surge: f32, toward: vec2<f32>, t: f32,
    footprint: f32,
) -> Surf {
    let fine = froth_weights(footprint);
    // The bubbles slip back a little as they pop.
    let froth = stream_froth(p, o, -0.3 * toward, 0.5 * t, 0.0, fine);
    // Thick at the tongues' tips, thin in the bays, and thinner everywhere on the way back.
    let push = 0.5 + 0.5 * surge;
    let front_m = SURF_FRONT_M.x + SURF_FRONT_M.y * (1.0 - bays) * mix(0.5, 1.0, push);
    let front = 1.0 - smoothstep(0.3 * front_m, 1.5 * front_m, out_m);
    // The net, in patches that reach farther out or less far, drawn out by the backwash.
    let patches = clamp(0.5 + 1.5 * stream_cell(p, o, 16.0, 437u).x, 0.0, 1.0);
    let reach = mix(SURF_NET_M.x, SURF_NET_M.y, patches) * mix(1.0, 0.6, push);
    let near = 1.0 - smoothstep(0.0, reach, out_m);
    var net = 0.0;
    if near > 0.0 {
        let bent = p + SURF_BEND_M2 * stream_cell(p, o, 1.0, 443u).yz;
        let thick = clamp(0.5 + 0.9 * stream_cell(p, o, 2.0, 445u).x, 0.0, 1.0);
        var web = 1.0 - cell_wall(bent, o, SURF_MESH_M, 447u) / mix(SURF_WEB.x, SURF_WEB.y, thick);
        // Their mean where a pixel holds a mesh.
        web = mix(0.4 * thick, web, 1.0 - smoothstep(0.25, 0.6, footprint / SURF_MESH_M));
        net = near * (0.37 + 0.63 * clamp(web, 0.0, 1.0));
    }
    let amount = max(front, net);
    // Heaps of bubbles, thinning out to single webs, each of bubbles big and small.
    var bubbles = vec2<f32>(0.0);
    let seen = 1.0 - smoothstep(vec2<f32>(0.25), vec2<f32>(0.6), footprint / SURF_BUBBLE_M);
    if amount > 0.12 {
        if seen.x > 0.0 {
            bubbles.x = seen.x * (CELL_MEAN - cell_wall(p, o, SURF_BUBBLE_M.x, 451u));
        }
        if seen.y > 0.0 {
            bubbles.y = seen.y * (CELL_MEAN - cell_wall(p, o, SURF_BUBBLE_M.y, 453u));
        }
    }
    let bite = froth.x + dot(SURF_BUBBLE_BITE, bubbles);
    let foamy = smoothstep(SURF_EDGE.x, SURF_EDGE.y, amount * (1.0 + SURF_BITE * bite));
    let lace = mix(0.7 * amount * amount, foamy, fine.x);
    var out: Surf;
    out.cover = lace * mix(0.8, 0.97, front);
    out.shade = clamp(1.0 + 0.3 * froth.x + 0.35 * bubbles.x + 0.3 * bubbles.y, 0.6, 1.15);
    out.tilt = SURF_HEAP * froth.yz * lace;
    return out;
}
