// Animal coats (wildlife/coat.rs): StandardMaterial lighting over colour painted in the model's
// own space. The mesh carries its model-space position in its UVs (UV_0 = x, y; UV_1 = z, 0:
// geometry's `smooth_mesh`), so markings stay put on the skin whatever the animal's yaw, scale
// or pose.
//
// Every part takes soft gradients: darker toward the feet and along the back, and a paler belly
// (`look.under`). The striped and spotted species add their markings: zebra stripes across the
// body and rings round the legs, broken tiger stripes, leopard rosettes (solid spots on the
// legs), giraffe patches parted by pale lines, a pinto's big white patches, and a Gila monster's
// black bands and blotches, each of its beads one colour or the other. Markings finer than a pixel
// fade to their average tint, so a far-off zebra greys instead of shimmering.
//
// A perentie's and a tegu's take two colours, a dark and a pale one: a perentie's pale spots lie in
// dark rings in rows across its back, a tegu's between its black bands.
//
// Under it all lies the skin (`look.skin`): fur streaks running back along the body and down
// the legs, wavy shaggy locks, rounded scales parted by dark seams, beads side by side, or a
// mottled, wrinkled hide.
// The fine grain fades to the plain colour as it shrinks toward a pixel.
//
// A snake's body is straight in model space, however it bends, and its markings lie along that: a
// python's blotches and a boa's saddles.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import package::daylight::daylight_share;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The pattern codes (coat.rs `Pattern::code`).
const ZEBRA: f32 = 1.0;
const TIGER: f32 = 2.0;
const LEOPARD: f32 = 3.0;
const GIRAFFE: f32 = 4.0;
const PIED: f32 = 5.0;
const GILA: f32 = 6.0;

// The skin codes (coat.rs `Skin::code`).
const FUR: f32 = 1.0;
const SHAG: f32 = 2.0;
const SCALES: f32 = 3.0;
const HIDE: f32 = 4.0;
const BEADS: f32 = 5.0;
const FINE_SCALES: f32 = 6.0;

// Beads per metre: a Gila monster's are some 5 mm across.
const BEADS_PER_M: f32 = 170.0;

struct CoatLook {
    // rgb: the markings' colour (linear); w: the pattern code.
    mark: vec4<f32>,
    // rgb: the belly's colour (linear); w: how far it replaces the coat on the underside.
    under: vec4<f32>,
    // x: the model's height (m; 0: no gradients); y: where the legs start (m); z: the pattern's
    // frequency (per m); w: the shade floor the emissive keeps.
    shape: vec4<f32>,
    // x: the skin code; y: how strongly its grain shows.
    skin: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: CoatLook;

// PCG3D integer hash, three floats in [0, 1).
fn hash3(c: vec3<i32>) -> vec3<f32> {
    var v = bitcast<vec3<u32>>(c) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v = v ^ (v >> vec3<u32>(16u));
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    return vec3<f32>(v >> vec3<u32>(8u)) * (1.0 / 16777216.0);
}

// Smooth value noise in [-1, 1].
fn noise(p: vec3<f32>) -> f32 {
    let i = vec3<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash3(i).x, hash3(i + vec3<i32>(1, 0, 0)).x, u.x);
    let b = mix(hash3(i + vec3<i32>(0, 1, 0)).x, hash3(i + vec3<i32>(1, 1, 0)).x, u.x);
    let c = mix(hash3(i + vec3<i32>(0, 0, 1)).x, hash3(i + vec3<i32>(1, 0, 1)).x, u.x);
    let d = mix(hash3(i + vec3<i32>(0, 1, 1)).x, hash3(i + vec3<i32>(1, 1, 1)).x, u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z) * 2.0 - 1.0;
}

// Distances to the nearest and second-nearest jittered cell points (cells of size 1).
fn cells(p: vec3<f32>) -> vec2<f32> {
    let i = vec3<i32>(floor(p));
    var f1 = 9.0;
    var f2 = 9.0;
    for (var z = -1; z <= 1; z++) {
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let c = i + vec3<i32>(x, y, z);
                let point = vec3<f32>(c) + 0.15 + 0.7 * hash3(c);
                let d = length(p - point);
                if d < f1 {
                    f2 = f1;
                    f1 = d;
                } else if d < f2 {
                    f2 = d;
                }
            }
        }
    }
    return vec2<f32>(f1, f2);
}

// The jittered cell point nearest `p`.
fn nearest(p: vec3<f32>) -> vec3<f32> {
    let i = vec3<i32>(floor(p));
    var best = p;
    var least = 9.0;
    for (var z = -1; z <= 1; z++) {
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let c = i + vec3<i32>(x, y, z);
                let point = vec3<f32>(c) + 0.15 + 0.7 * hash3(c);
                let d = length(p - point);
                if d < least {
                    least = d;
                    best = point;
                }
            }
        }
    }
    return best;
}

// How much of a pixel lies where `v` < `edge`, with `aa` the pixel's footprint in `v`: a hard
// edge up close, then, as the pattern shrinks toward a pixel, its average cover `mean`.
fn cover(v: f32, edge: f32, aa: f32, mean: f32) -> f32 {
    let w = max(aa, 1e-4);
    let sharp = clamp((edge - v) / w + 0.5, 0.0, 1.0);
    return mix(sharp, mean, smoothstep(0.25, 0.6, w));
}

// Stripes along `c` (cycles): 1 on a stripe `width` (of a cycle) wide.
fn stripes(c: f32, width: f32) -> f32 {
    let band = abs(fract(c) - 0.5) * 2.0;
    let aa = max(2.0 * fwidth(c), 1e-4);
    // Bold as they are, they show until a pixel is half as wide as a stripe and its gap.
    let sharp = clamp((band + width - 1.0) / aa + 0.5, 0.0, 1.0);
    return mix(sharp, width, smoothstep(0.5, 1.1, aa));
}

// The markings' cover at model-space `p`, 0 to 1.
fn markings(kind: f32, p: vec3<f32>) -> f32 {
    let freq = look.shape.z;
    // 0 down the legs, 1 on the body.
    let body = smoothstep(look.shape.y - 0.1, look.shape.y + 0.06, p.y);
    if kind == ZEBRA {
        let warp = 0.09 * noise(p * 1.8) + 0.035 * noise(p * 4.7 + 3.1);
        // Across the body; on the haunch they sweep back toward the tail; round the legs.
        let haunch = max(-p.x - 0.35, 0.0) * (p.y - look.shape.y) * 0.9;
        let c = mix(p.y * 1.2, p.x + haunch, body) + warp;
        let width = 0.46 + 0.1 * noise(p * 2.3 + 7.0);
        return stripes(c * freq, width);
    }
    if kind == TIGER {
        let warp = 0.12 * noise(p * 2.2) + 0.05 * noise(p * 6.1 + 1.7);
        let c = (p.x + warp) * freq;
        let width = 0.2 + 0.1 * noise(p * 3.1 + 5.0);
        // Broken into fragments, fading out down the flank toward the white belly, sparse on
        // the legs.
        let broken = smoothstep(-0.45, -0.2, noise(p * 2.7 + 13.0));
        let legs = mix(0.35, 1.0, body);
        return stripes(c, width) * broken * legs;
    }
    if kind == LEOPARD {
        let q = p * freq + 0.3 * vec3<f32>(noise(p * 3.0), noise(p * 3.0 + 4.0), noise(p * 3.0 + 9.0));
        let f = cells(q);
        let aa = fwidth(f.x);
        // A ring round each cell's point, gapped here and there; on the legs, solid spots.
        let gap = smoothstep(-0.55, -0.15, noise(q * 1.3 + 2.0));
        let ring = (cover(f.x, 0.43, aa, 0.25) - cover(f.x, 0.27, aa, 0.1)) * gap;
        let spot = cover(f.x, 0.3, aa, 0.2);
        return mix(spot, ring, body);
    }
    if kind == GIRAFFE {
        let q = p * freq + 0.2 * vec3<f32>(noise(p * 2.0), noise(p * 2.0 + 4.0), noise(p * 2.0 + 9.0));
        let f = cells(q);
        let e = f.y - f.x;
        // Patches fill each cell short of a pale line; they fade out down the lower legs.
        let fill = 1.0 - cover(e, 0.14, fwidth(e), 0.2);
        let legs = smoothstep(look.shape.y * 0.35, look.shape.y, p.y);
        return fill * legs;
    }
    if kind == PIED {
        // Big patches with ragged edges, one or two to a flank and different on either side.
        let v = noise(p * freq + 5.3) + 0.16 * noise(p * 9.0);
        return 1.0 - cover(v, 0.04, fwidth(v), 0.5);
    }
    if kind == GILA {
        // Every bead takes the colour at its middle, until the beads shrink toward a pixel.
        let bead = nearest(p * BEADS_PER_M) / BEADS_PER_M;
        let q = mix(p, bead, grain_fade(p, BEADS_PER_M));
        // Bands across the body and the tail, broken up into blotches.
        let band = cos(6.2832 * (q.x + 0.012 * noise(q * 31.0)) * freq);
        let blotch = noise(q * 52.0 + 5.0) + 0.45 * noise(q * 118.0 + 2.0);
        return smoothstep(-0.12, 0.12, 0.62 * band + 0.95 * blotch + 0.02);
    }
    return 0.0;
}

// The walking lizards' patterns and then the snakes' come last: any code from PYTHON on has a snake's
// small scales and belly.
const PERENTIE: f32 = 7.0;
const TEGU: f32 = 8.0;
const PYTHON: f32 = 9.0;
const BOA: f32 = 10.0;

// A walking lizard's markings at model-space `p`: how much of them is in the mark's dark colour (x)
// and in the belly's pale one (y), over the coat. Its legs are at the height of its body, so
// `look.shape.y` tells them apart: over all of a leg, under all of the rest.
fn lizard_marks(kind: f32, p: vec3<f32>) -> vec2<f32> {
    let freq = look.shape.z;
    let warp = vec3<f32>(noise(p * freq * 0.7), noise(p * freq * 0.7 + 4.0), noise(p * freq * 0.7 + 9.0));
    // Spots in cells of a third of a row.
    let speck = cells(p * freq * 3.0 + 0.25 * warp);
    let fine = fwidth(speck.x);
    // Dark legs with small pale spots.
    let size = select(0.34, 0.27, kind == TEGU);
    let leg = vec2<f32>(0.0, 0.85 * cover(speck.x, size, fine, 0.16));
    // Chosen at the end, not returned here: `fwidth` may not follow a branch on the place.
    let on_leg = p.y < look.shape.y;
    // How far round the body: 0 along the back, 1 along the belly.
    let around = atan2(abs(p.z), p.y - 0.6 * look.shape.x) / 3.14159265;
    if kind == PERENTIE {
        // The sizes here are its model's: the neck starts at 0.2 m and the tail at -0.3.
        let neck = smoothstep(0.17, 0.24, p.x + 0.02 * warp.x);
        let tail = smoothstep(-0.27, -0.36, p.x + 0.03 * warp.x);
        // Rows of spots, every other row shifted by half, no two quite alike.
        let ragged = 0.5 * vec2<f32>(noise(p * freq * 2.6 + 3.0), noise(p * freq * 2.6 + 8.0));
        let u = p.x * freq + 0.3 * warp.x;
        let row = floor(u);
        let v = around * 8.5 + fract(row * 0.5) + 0.3 * warp.y;
        let own = hash3(vec3<i32>(vec2<i32>(vec2<f32>(row, floor(v))), select(0, 1, p.z > 0.0)));
        let off = vec2<f32>(fract(u) - 0.5, fract(v) - 0.5) + 0.3 * ragged;
        let spot = length(off / vec2<f32>(0.40, 0.44)) / (0.8 + 0.3 * own.x);
        let aa = fwidth(spot);
        let flank = 1.0 - smoothstep(0.6, 0.8, around);
        let inside = cover(spot, 0.58, aa, 0.3);
        // The rings are broken here and there.
        let gap = smoothstep(-0.75, -0.3, noise(p * freq * 1.9 + 21.0));
        let ring = (cover(spot, 1.0, aa, 0.7) - inside) * flank * gap;
        let specks = 0.6 * cover(speck.x, 0.24, fine, 0.1);
        let back = vec2<f32>(max(0.92 * ring, specks * (1.0 - inside)), 0.78 * inside * flank);
        // A black net over the neck, the cheeks and the throat, finer on top of the head.
        let mesh = cells(p * mix(66.0, 105.0, smoothstep(0.36, 0.46, p.x)) + 0.3 * warp);
        let seam = mesh.y - mesh.x;
        let net = cover(seam, 0.17, fwidth(seam), 0.35) * (1.0 - smoothstep(0.51, 0.56, p.x));
        let bare = smoothstep(0.24, 0.45, around);
        let nape = vec2<f32>(0.9 * net, mix(0.25, 0.85, bare) * (1.0 - net));
        // Bands of dark blotches down the tail, the last of it pale.
        let band = cos(6.2832 * (p.x * freq * 0.72 + 0.12 * warp.x)) + 1.1 * ragged.x;
        let dark = smoothstep(-0.15, 0.2, band) * (1.0 - smoothstep(-0.95, -1.2, p.x));
        let rings = vec2<f32>(0.85 * dark, 0.6 * (1.0 - dark));
        return select(mix(mix(back, nape, neck), rings, tail), leg, on_leg);
    }
    // A tegu: crossbands of pale spots over black, wide pale bands down the tail, and a mottled
    // head. The coat itself is the black.
    let u = p.x * freq + 0.1 * warp.x;
    let across = cos(6.2832 * u);
    let head = smoothstep(0.13, 0.16, p.x);
    let tail = smoothstep(-0.16, -0.2, p.x);
    let bead = cells(p * freq * 5.0);
    let edge = 0.30 + 0.24 * across + 0.1 * warp.y;
    let spots = cover(bead.x, max(edge, 0.0), fwidth(bead.x), clamp(edge, 0.0, 1.0));
    let bands = smoothstep(-0.05, 0.4, cos(6.2832 * u * 0.62) + 0.25 * noise(p * freq * 6.0));
    let cheek = smoothstep(0.2, 0.55, around + 0.12 * warp.z);
    let face = max(0.75 * cheek, 0.7 * cover(bead.x, 0.36, fwidth(bead.x), 0.3));
    let body = mix(spots, 0.85 * bands, tail);
    let pale = 0.92 * mix(body, face * (0.6 + 0.4 * step(-0.2, across)), head);
    return select(vec2<f32>(0.0, pale), leg, on_leg);
}

// How far round a snake's body model-space `p` lies: 0 along the back, 1 along the belly. The
// middle of the body is at the height `look.shape.y`.
fn round_body(p: vec3<f32>) -> f32 {
    return atan2(abs(p.z), p.y - look.shape.y) / 3.14159265;
}

// A snake's markings at model-space `p`: how much of the mark's colour covers the coat (x), how
// far that is darkened toward the mark's edge (y) and how red it is, toward a boa's tail (z).
fn snake_marks(kind: f32, p: vec3<f32>) -> vec3<f32> {
    let freq = look.shape.z;
    let ragged = p * freq;
    let along = p.x * freq + 0.13 * noise(ragged * vec3<f32>(1.1, 3.0, 3.0));
    let around = round_body(p) + 0.035 * noise(ragged * vec3<f32>(2.6, 6.0, 6.0) + 4.0);
    // How far along from the middle of the nearest blotch on the back, and of the nearest on the
    // flank, which lie between those.
    let back = fract(along) - 0.5;
    let flank = fract(along + 0.5) - 0.5;
    // On the head, a dark arrow that points at the snout.
    let arrow = around - 0.27 + 0.17 * p.x * freq;
    let head = vec3<f32>(cover(arrow, 0.0, fwidth(arrow), 0.3), 0.25, 0.0);
    if kind == PYTHON {
        let a = vec2<f32>(back / 0.41, around / 0.34);
        let b = vec2<f32>(flank / 0.3, (around - 0.55) / 0.125);
        let on_back = pow(dot(a * a, a * a), 0.25);
        let v = min(on_back, length(b));
        let rim = smoothstep(0.62, 0.86, v);
        let blotch = vec3<f32>(cover(v, 1.0, fwidth(v), 0.5), rim, 0.0);
        return select(blotch, head, p.x > 0.0);
    }
    // A boa: a dark band down the back, open in a pale oval between each saddle and the next.
    let oval = length(vec2<f32>(back / 0.37, around / 0.23));
    let band = around / 0.33;
    let saddle = cover(band, 1.0, fwidth(band), 0.33) * (1.0 - cover(oval, 1.0, fwidth(oval), 0.5));
    let spot = length(vec2<f32>(flank / 0.17, (around - 0.54) / 0.09));
    let red = smoothstep(16.5, 18.0, -p.x * freq);
    let rim = max(smoothstep(0.75, 0.95, band), 1.0 - smoothstep(1.05, 1.3, oval));
    let mark = max(saddle, 0.8 * cover(spot, 1.0, fwidth(spot), 0.1));
    return select(vec3<f32>(mark, rim, red), head, p.x > 0.0);
}

// 1 while a grain of `freq` per metre is larger than a pixel or two, then down to 0 as it
// shrinks toward one, so far-off skins turn plain instead of shimmering.
fn grain_fade(p: vec3<f32>, freq: f32) -> f32 {
    let footprint = length(fwidth(p)) * freq;
    return 1.0 - smoothstep(0.35, 0.9, footprint);
}

// The skin's grain at model-space `p`, about -1 (darker) to 1 (lighter); `up` is the surface
// normal's height.
fn skin_grain(kind: f32, p: vec3<f32>, up: f32) -> f32 {
    let height = look.shape.x;
    // 0 down the legs, 1 on the body.
    let body = smoothstep(look.shape.y - 0.1, look.shape.y + 0.06, p.y);
    if kind == FUR || kind == SHAG {
        let shag = kind == SHAG;
        let freq = select(64.0, 24.0, shag);
        // Long hair waves in locks.
        let wave = select(0.0, 0.08, shag);
        let stretch = select(0.16, 0.11, shag);
        let q = p + wave * vec3<f32>(noise(p * 3.0), noise(p * 3.0 + 5.0), noise(p * 3.0 + 11.0));
        // Hair lies back along the body and down the legs: the noise is stretched along it.
        let along_body = vec3<f32>(q.x * stretch, q.y, q.z) * freq;
        let along_legs = vec3<f32>(q.x, q.y * stretch, q.z) * freq;
        // Value noise sits mostly near its middle: sharpen it into distinct strands.
        let strands = clamp(1.7 * mix(noise(along_legs), noise(along_body), body), -1.0, 1.0);
        let clumps = noise(q * freq * 0.2 + 3.7);
        return 0.65 * strands * grain_fade(p, freq) + 0.35 * clumps * grain_fade(p, freq * 0.2);
    }
    if kind == SCALES {
        // About 4 cm scales on a lizard, larger on a big dinosaur, and twice as large in rows
        // along the back. A snake's are small and all alike.
        var freq = 30.0 / sqrt(max(height, 0.3));
        let back = smoothstep(0.35, 0.8, up) * smoothstep(0.45 * height, 0.75 * height, p.y);
        if look.mark.w >= PYTHON {
            freq = 105.0;
        } else if back > 0.5 {
            freq *= 0.5;
        }
        let f = cells(p * freq);
        let e = f.y - f.x;
        let seam = cover(e, 0.1, fwidth(e), 0.2);
        let dome = 0.5 - f.x;
        return (0.5 * dome - seam) * grain_fade(p, freq);
    }
    if kind == FINE_SCALES {
        // Some 4 mm across on a tegu, 7 on a perentie and 17 on a five metre monitor.
        let freq = 62.0 * pow(max(height, 0.1), -0.65);
        let f = cells(p * freq);
        let e = f.y - f.x;
        return (0.7 * (0.5 - f.x) - 0.8 * cover(e, 0.12, fwidth(e), 0.2)) * grain_fade(p, freq);
    }
    if kind == BEADS {
        let f = cells(p * BEADS_PER_M);
        // Domes that touch, dark where they meet.
        let dome = 1.0 - 1.7 * f.x;
        let seam = 1.0 - smoothstep(0.05, 0.3, f.y - f.x);
        return (0.55 * dome - 0.75 * seam) * grain_fade(p, BEADS_PER_M);
    }
    if kind == HIDE {
        // Grey-on-grey blotches half a metre to a metre across...
        let blotch = clamp(1.6 * (0.6 * noise(p * 1.7) + 0.4 * noise(p * 4.6 + 2.0)), -1.0, 1.0);
        // ...over a network of fine creases, the cells wider than tall like an elephant's.
        let freq = 18.0;
        let f = cells(p * vec3<f32>(0.55, 1.0, 0.55) * freq);
        let e = f.y - f.x;
        let crease = cover(e, 0.06, fwidth(e), 0.12);
        return 0.9 * blotch - 0.6 * crease * grain_fade(p, freq);
    }
    return 0.0;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    var p = vec3<f32>(0.0);
    @if(VERTEX_UVS_A)
    p = vec3<f32>(in.uv, 0.0);
    @if(VERTEX_UVS_B)
    p.z = in.uv_b.x;
    var colour = pbr_input.material.base_color.rgb;
    let height = look.shape.x;
    if height > 0.0 {
        // Animals turn only about the vertical, so the world normal's y is the model's.
        let up = normalize(in.world_normal).y;
        if look.mark.w >= PYTHON {
            colour = mix(colour, look.under.rgb, smoothstep(0.6, 0.76, round_body(p)) * look.under.w);
            let mark = snake_marks(look.mark.w, p);
            let tint = mix(look.mark.rgb, vec3<f32>(0.3, 0.055, 0.03), mark.z);
            colour = mix(colour, tint * (1.0 - 0.7 * mark.y), mark.x);
        } else {
            // A lizard's legs are as dark below.
            let sprawled = p.y + 5.0 < look.shape.y;
            let underside = select(1.0, 0.25, sprawled) * smoothstep(0.15, -0.65, up)
                * smoothstep(0.03 * height, 0.2 * height, p.y);
            colour = mix(colour, look.under.rgb, underside * look.under.w);
            if look.mark.w >= PERENTIE {
                let mark = lizard_marks(look.mark.w, p);
                colour = mix(mix(colour, look.under.rgb, mark.y), look.mark.rgb, mark.x);
            } else {
                colour = mix(colour, look.mark.rgb, markings(look.mark.w, p));
            }
        }
        colour = colour * max(1.0 + look.skin.y * skin_grain(look.skin.x, p, up), 0.0);
        let back = smoothstep(0.35, 0.95, up) * smoothstep(0.45 * height, 0.8 * height, p.y);
        let feet = smoothstep(0.0, 0.3 * height, p.y);
        colour = colour * (1.0 - 0.14 * back) * mix(0.72, 1.0, feet);
    }
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);
    pbr_input.material.emissive = vec4<f32>(colour * look.shape.w * daylight_share(), pbr_input.material.emissive.a);
    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
