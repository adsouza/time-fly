// The bed under the nymph, close by: rippled sand, soft mud, gravel and bare rock, by the rules of
// `timefly_core::flight::bed` (`BedGround::mix`, mirrored here). The region's own ground paint knows
// nothing of what lies under water; only its hue shows through.
//
// Every pattern is laid on the terrain's lattice of finest cells (0.286 m) and repeats in whole
// powers of two of them, or in none, so it is exact anywhere in the region.

import package::noise::{gradient_noise2, gradient_noise2_grad, hash3};

// `flight::bed::BedGround`, as `TerrainParams` carries it.
struct BedGround {
    // rgb: mud, sand and gravel at the water's edge; w: the way the ripples run (radians).
    shallow: vec4<f32>,
    // rgb: the same in deep water; w: how green the stones grow where light reaches (0 to 1).
    deep: vec4<f32>,
    // x, y: the depths (m) between which the one becomes the other; z: 1 while under water.
    depths: vec4<f32>,
}

// The ground at a pixel.
struct BedPoint {
    cell: vec2<i32>,
    offset: vec2<f32>,
    // The finest cell (m), the depth below the surface (m), the ground's slope (rise over run) and
    // the pixel's size on the ground (m).
    quad: f32,
    depth: f32,
    slope: f32,
    footprint: f32,
}

struct BedLook {
    // Shares of mud, sand, gravel and rock.
    shares: vec4<f32>,
    // The loose ground's colour, without the gravel's and the rock's own detail.
    albedo: vec3<f32>,
    // Its relief: the rise per metre along x and z.
    slope: vec2<f32>,
}

const ROCK_SLOPE_FROM: f32 = 0.35;
const ROCK_SLOPE_TO: f32 = 0.8;
const PATCH_SHIFT: f32 = 0.9;
// The patches' noise repeats its lattice every 2^5 cells (9.2 m) and, finer, every 2^3 (2.3 m).
const PATCH_SEED: u32 = 0x5eabedu;

const MUD: vec3<f32> = vec3<f32>(0.105, 0.088, 0.062);
const SAND: vec3<f32> = vec3<f32>(0.40, 0.335, 0.225);
const GRAVEL: vec3<f32> = vec3<f32>(0.215, 0.20, 0.175);
const ROCK: vec3<f32> = vec3<f32>(0.175, 0.17, 0.155);
const ALGAE: vec3<f32> = vec3<f32>(0.075, 0.115, 0.03);

// Noise on a lattice of 2^`k` cells.
fn bed_noise(at: BedPoint, k: u32, seed: u32) -> f32 {
    let side = 1 << k;
    let inside = vec2<f32>(at.cell & vec2<i32>(side - 1)) + at.offset;
    return gradient_noise2(at.cell >> vec2<u32>(k), inside / f32(side), seed);
}

// How coarse this patch of the bed is, -1 to 1 (`flight::bed::patch`).
fn bed_patch(at: BedPoint) -> f32 {
    return clamp(1.3 * bed_noise(at, 5u, PATCH_SEED) + 0.5 * bed_noise(at, 3u, PATCH_SEED + 1u), -1.0, 1.0);
}

// `BedGround::mix`.
fn bed_mix(ground: BedGround, depth: f32, slope: f32, patch_at: f32) -> vec4<f32> {
    let t = smoothstep(ground.depths.x, ground.depths.y, depth);
    var w = mix(ground.shallow.rgb, ground.deep.rgb, t);
    w.x *= exp(-PATCH_SHIFT * 2.0 * patch_at);
    w.z *= exp(PATCH_SHIFT * 2.0 * patch_at);
    let rock = smoothstep(ROCK_SLOPE_FROM, ROCK_SLOPE_TO, slope);
    let loose = (1.0 - rock) / max(w.x + w.y + w.z, 1e-6);
    return vec4<f32>(w * loose, rock);
}

// How well a pattern this wide (m) shows in a pixel: 1 whole, 0 lost.
fn bed_seen(width: f32, footprint: f32) -> f32 {
    return 1.0 - smoothstep(0.12 * width, 0.45 * width, footprint);
}

// Ripples the water has combed into the sand: sharp crests, broad troughs, their lines bent and
// broken off. The slope (xz) and, in z, the height (0 to 1).
fn bed_ripples(at: BedPoint, way: f32) -> vec3<f32> {
    // A whole number of waves in 64 cells, so the lattice wraps on one.
    let waves = round(vec2<f32>(cos(way), sin(way)) * 122.0);
    let p = (vec2<f32>(at.cell & vec2<i32>(63)) + at.offset) / 64.0;
    let bend = 0.75 * bed_noise(at, 3u, 11u) + 0.35 * bed_noise(at, 1u, 12u);
    let phase = fract(dot(p, waves) + bend);
    // A steep lee side and a gentle one.
    let up = phase < 0.62;
    let t = select((1.0 - phase) / 0.38, phase / 0.62, up);
    let height = t * t * (2.0 - t);
    let rise = t * (4.0 - 3.0 * t) * select(-1.0 / 0.38, 1.0 / 0.62, up);
    // The waves' direction, and how many there are to a metre.
    let per_m = waves / (64.0 * at.quad);
    let strength = 0.016 * smoothstep(-0.35, 0.25, bed_noise(at, 4u, 13u));
    return vec3<f32>(per_m * (rise * strength), height);
}

// A burrow's mouth on soft ground: dark in its middle, in a low ring of what came out of it.
fn bed_burrow(at: BedPoint) -> vec2<f32> {
    let h = hash3(vec3<i32>(at.cell, 7), 0x6a09e667u);
    if (h & 3u) != 0u {
        return vec2<f32>(0.0);
    }
    let centre = vec2<f32>(f32((h >> 4u) & 255u), f32((h >> 12u) & 255u)) / 255.0 * 0.6 + 0.2;
    let size = 0.012 + 0.018 * f32((h >> 20u) & 255u) / 255.0;
    let r = length(at.offset - centre) * at.quad / size;
    return vec2<f32>(1.0 - smoothstep(0.35, 0.6, r), smoothstep(0.5, 0.9, r) * (1.0 - smoothstep(0.9, 2.2, r)));
}

// The bed at a pixel of ground `ground`.
fn bed_look(ground: BedGround, at: BedPoint) -> BedLook {
    var out: BedLook;
    let coarse = bed_patch(at);
    var w = bed_mix(ground, at.depth, at.slope, coarse);
    // Where two grounds meet, the finer one fills the hollows of the other.
    let grain = bed_noise(at, 1u, 21u) * 0.6 + bed_noise(at, 0u, 22u) * 0.4;
    w *= exp(vec4<f32>(-1.2, -0.4, 1.6, 1.6) * grain * bed_seen(0.3, at.footprint));
    w *= w;
    w /= max(dot(w, vec4<f32>(1.0)), 1e-6);
    out.shares = w;

    let broad = bed_noise(at, 4u, 31u);
    var mud = MUD * (1.0 + 0.25 * broad + 0.15 * grain);
    var sand = SAND * (1.0 + 0.12 * broad + 0.05 * grain);
    // Low swells in every loose ground, a few centimetres over a lattice of 2^2 cells (1.1 m).
    let swell = gradient_noise2_grad(
        at.cell >> vec2<u32>(2u), (vec2<f32>(at.cell & vec2<i32>(3)) + at.offset) / 4.0, 41u,
    );
    out.slope = swell.yz / (4.0 * at.quad) * 0.09 * bed_seen(1.0, at.footprint);
    let fine = bed_seen(0.15, at.footprint);
    if fine > 0.0 {
        if w.y > 0.05 {
            let ripples = bed_ripples(at, ground.shallow.w);
            out.slope += ripples.xy * (w.y * fine);
            // Silt settles in the troughs.
            sand *= mix(1.0, 0.8 + 0.27 * ripples.z, fine);
        }
        if w.x > 0.05 {
            let burrow = bed_burrow(at);
            mud *= 1.0 - fine * 0.85 * burrow.x + fine * 0.35 * burrow.y;
        }
    }
    let lit = exp(-at.depth / 7.0) * ground.deep.w;
    let grown = lit * smoothstep(-0.2, 0.5, broad + 0.6 * grain);
    out.albedo = mud * w.x + sand * w.y
        + mix(GRAVEL, ALGAE, 0.6 * grown) * w.z + mix(ROCK, ALGAE, 0.75 * grown) * w.w;
    return out;
}
