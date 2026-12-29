//! GPU parity test for `terrain.wesl`'s `fields_at` against `timefly_core::landuse::parcels`.
use super::noise::NOISE;
use super::white_water::{evaluate, wesl_const, wesl_fn, wesl_struct};
use super::*;
use timefly_core::landuse::parcels::{
    PARCEL_BLOCK_M, PARCEL_M, block_coords, farmed, in_wood_margin, parcel_at, row_angle,
    wood_margin_share,
};

const TERRAIN: &str = include_str!("../../assets/shaders/terrain.wesl");

const PARCELS_ENTRY: &str = r#"
fn parcel_meets_landmark(_c: vec2<f32>, _a: vec2<f32>, _h: vec2<f32>, _r: vec2<u32>) -> bool { return false; }
fn parcel_meets_town(_c: vec2<f32>, _a: vec2<f32>, _h: vec2<f32>, _r: vec2<u32>) -> bool { return false; }
fn grown_colour(_p: vec2<f32>, _k: vec2<i32>, _a: f32, _f: f32) -> vec3<f32> { return RIPE_CROP; }
fn orchard_at(_p: vec2<f32>, _k: vec2<i32>, _q: vec2<f32>, _f: f32) -> vec4<f32> { return vec4<f32>(0.0); }
fn mean_crop_colour(_p: vec2<f32>) -> vec3<f32> { return (TILLED_SOIL + YOUNG_CROP + RIPE_CROP) / 3.0; }

@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (x, z, crop, pasture)
    let q = queries[n];
    let f = fields_at(
        q.xy,
        q.z,
        q.w,
        0.0,
        0.8,
        vec3<f32>(0.2, 0.25, 0.1),
        0.2,
        vec3<f32>(0.0),
        vec2<u32>(0u, 0u),
        vec2<u32>(0u, 0u),
    );
    out[n] = vec4<f32>(f.weight, f.tilled, f.cover, f.colour.x);
}
"#;

/// Distance from the nearest block or parcel boundary (m), so f32 sin/cos ULP flips at exact
/// borders do not fail a parity check against CPU `f32` trig (see `landuse/parcels.rs`).
fn boundary_clearance_m(xz: [f32; 2]) -> f32 {
    let b = block_coords(xz);
    let block = [b[0].floor() as i32, b[1].floor() as i32];
    let bf = [b[0] - b[0].floor(), b[1] - b[1].floor()];
    let block_d = bf[0].min(1.0 - bf[0]).min(bf[1].min(1.0 - bf[1])) * PARCEL_BLOCK_M;
    let angle = row_angle(block);
    let (s, c) = angle.sin_cos();
    let q = [xz[0] * c + xz[1] * s, xz[0] * -s + xz[1] * c];
    let size = [
        PARCEL_M[0] * (0.6 + 0.8 * timefly_core::landuse::parcels::unit_hash(block, 0x51a7e5)),
        PARCEL_M[1] * (0.7 + 0.6 * timefly_core::landuse::parcels::unit_hash(block, 0x51a7e6)),
    ];
    let p = [q[0] / size[0], q[1] / size[1]];
    let pf = [p[0] - p[0].floor(), p[1] - p[1].floor()];
    let parcel_d = (pf[0].min(1.0 - pf[0]) * size[0]).min(pf[1].min(1.0 - pf[1]) * size[1]);
    block_d.min(parcel_d)
}

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_fields_at_matches_rust() {
    let mut src = String::from(NOISE);
    src += &format!("{}\n", wesl_struct(TERRAIN, "Fields"));
    for c in [
        "PI",
        "PARCEL_M",
        "PARCEL_BLOCK_M",
        "BLOCK_WARP_M",
        "BLOCK_WARP_SCALE_M",
        "TRACK_M",
        "TRACK",
        "WOOD_EDGE_M",
        "WOOD_EDGE_SCALE_M",
        "WOOD_MARGIN_COVER",
        "WOOD_MARGIN_NEAR_EDGE",
        "CROP_ROW_M",
        "TILLED_SOIL",
        "YOUNG_CROP",
        "RIPE_CROP",
        "PASTURE",
        "FIELD_STRENGTH",
    ] {
        src += &format!("{}\n", wesl_const(TERRAIN, c));
    }
    for f in [
        "unit_hash",
        "parcel_hash",
        "brush",
        "brushes",
        "octave_weight",
        "fields_at",
    ] {
        src += &format!("{}\n", wesl_fn(TERRAIN, f));
    }
    src += PARCELS_ENTRY;

    let mut rng = SplitMix(0x51A7E1);
    let mut queries = Vec::with_capacity(4096);
    while queries.len() < 4096 {
        let x = -4000.0 + 8000.0 * rng.unit();
        let z = -4000.0 + 8000.0 * rng.unit();
        // Stay clear of exact parcel/block borders (and wood-margin ramp) for stable f32 trig.
        if boundary_clearance_m([x, z]) < 15.0 {
            continue;
        }
        let crop = 0.25 + 0.35 * rng.unit();
        let pasture = 0.15 + 0.20 * rng.unit();
        queries.push([x, z, crop, pasture]);
    }

    // A pasture outside Angkor crossed the farmed threshold partway across
    // a holding. The first trace of grazing should blend into the grass.
    let [x, z] = [15_694.4, 162.6];
    let sparse = parcel_at([x, z]).h + 0.002;
    assert!(sparse < 0.04);
    let random_count = queries.len();
    queries.extend([[x, z, 0., sparse], [x, z, 0., 0.25], [x, z, sparse, 0.]]);
    let got = evaluate(src, &queries);
    let [edge, pasture, crop] = &got[random_count..] else {
        panic!("missing parcel samples");
    };
    assert!(edge[0] < 0.05 && edge[2] > 0.9, "{edge:?}");
    for sample in [pasture, crop] {
        assert!(
            (sample[0] - 0.75).abs() < 1e-3 && sample[2] < 1e-3,
            "{sample:?}"
        );
    }
    let (mut crops, mut pastures, mut wilds, mut margins) = (0usize, 0usize, 0usize, 0usize);
    for (q, g) in queries[..random_count].iter().zip(&got) {
        let xz = [q[0], q[1]];
        let (crop, pasture) = (q[2], q[3]);
        let p = parcel_at(xz);
        let is_farmed = farmed(xz, crop, pasture);
        let is_crop = p.h < crop;
        let is_pasture = !is_crop && is_farmed;
        let margin = in_wood_margin(xz, crop, pasture);

        if is_crop {
            crops += 1;
            assert!(
                (g[0] - 0.75).abs() < 1e-3,
                "crop weight mismatch at {q:?}: {g:?}"
            );
            assert!(g[2] < 1e-3, "crop cover must be 0 at {q:?}: {g:?}");
        } else if is_pasture {
            pastures += 1;
            assert!(
                (g[0] - 0.75).abs() < 1e-3,
                "pasture weight mismatch at {q:?}: {g:?}"
            );
            assert!(g[1] < 1e-3, "pasture tilled must be 0 at {q:?}: {g:?}");
            assert!(g[2] < 1e-3, "pasture cover must be 0 at {q:?}: {g:?}");
        } else {
            wilds += 1;
            if !margin {
                let want_cover =
                    (1.0 / (1.0 - wood_margin_share(crop + pasture)).max(1e-3)).min(1.0);
                // Far from the field edge, wild parcels keep zero field weight and full cover.
                assert!(g[0] < 1e-3, "wild weight mismatch at {q:?}: {g:?}");
                assert!(
                    (g[2] - want_cover).abs() < 2e-2 || (g[2] - 1.0).abs() < 2e-2,
                    "wild cover mismatch at {q:?}: got {}, want {want_cover}",
                    g[2]
                );
            } else {
                margins += 1;
            }
        }
    }
    println!("parcels parity: {crops} crop, {pastures} pasture, {wilds} wild ({margins} margin)");
    assert!(crops > 500 && pastures > 200 && wilds > 200);
}
