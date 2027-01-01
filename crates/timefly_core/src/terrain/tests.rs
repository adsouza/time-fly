use super::*;
use crate::deep_time::YearsBp;
use crate::geo::RenderDir;
use crate::hydrology::params::NO_WATER_DROP_M;
use crate::region::grid::RegionSpec;
use crate::region::{APRON_RES, APRON_SIZE_M, REGION_RES, REGION_SIZE_M};
use bevy_math::{DVec2, DVec3};
use proptest::prelude::*;

const CLEARANCE_M: f64 = 150.0;
const CEILING_M: f64 = 60_000.0;

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

/// A coordinate inside the inner field, often on a patch boundary or the field's edge.
fn region_coord() -> impl Strategy<Value = f64> {
    let half = REGION_SIZE_M / 2.0;
    let finest = LodSettings::region().finest_patch_m;
    prop_oneof![
        6 => -half..=half,
        1 => (-32i32..=32).prop_map(move |k| f64::from(k) * finest),
        1 => Just(half),
        1 => Just(-half),
        1 => Just(0.0),
    ]
}

fn altitude() -> impl Strategy<Value = f64> {
    prop_oneof![
        6 => CLEARANCE_M..=CEILING_M,
        2 => CLEARANCE_M..=2_000.0,
        1 => Just(CLEARANCE_M),
        1 => Just(CEILING_M),
    ]
}

fn camera() -> impl Strategy<Value = DVec3> {
    (region_coord(), altitude(), region_coord()).prop_map(|(x, y, z)| DVec3::new(x, y, z))
}

/// A camera 0.5–20 m above the ground (M4 Task 2) and that ground's height: sea level, a
/// 5,000 m plateau or anywhere from −400 m to 8,000 m.
fn low_camera() -> impl Strategy<Value = (DVec3, f64)> {
    let ground = prop_oneof![1 => Just(0.0), 1 => Just(5_000.0), 4 => -400.0..=8_000.0f64];
    let height = prop_oneof![4 => 0.5..=20.0f64, 1 => Just(0.5), 1 => Just(20.0)];
    (region_coord(), ground, height, region_coord())
        .prop_map(|(x, g, h, z)| (DVec3::new(x, g + h, z), g))
}

fn f32_camera(c: DVec3) -> [f32; 3] {
    [c.x as f32, c.y as f32, c.z as f32]
}

/// The render origin at the region centre, so render space is region-local space.
fn centre(s: &LodSettings) -> [u32; 2] {
    [s.centre_cells(); 2]
}

fn quad_m(p: &Patch, s: &LodSettings) -> f64 {
    p.size_m / f64::from(s.patch_quads)
}

/// Morphed vertices of `p` along one of its edges, ordered along the edge, over the part of the
/// edge in `[lo, hi]` (metres along the edge axis), with consecutive duplicates removed.
/// `vertical` edges run along z at grid column `fixed`; horizontal ones along x at row `fixed`.
fn edge_points(
    p: &Patch,
    s: &LodSettings,
    (cam, ground, origin): ([f32; 3], f32, [u32; 2]),
    vertical: bool,
    fixed: u32,
    lo: f64,
    hi: f64,
) -> Vec<(u32, u32)> {
    let q = quad_m(p, s);
    let start = if vertical {
        p.origin_m[1]
    } else {
        p.origin_m[0]
    };
    let first = ((lo - start) / q).round() as u32;
    let last = ((hi - start) / q).round() as u32;
    let mut out: Vec<(u32, u32)> = Vec::new();
    for k in first..=last {
        let idx = if vertical { [fixed, k] } else { [k, fixed] };
        let [x, z] = morph_vertex(idx, p, cam, ground, origin, s);
        let key = (x.to_bits(), z.to_bits());
        if out.last() != Some(&key) {
            out.push(key);
        }
    }
    out
}

/// Every pair of patches sharing an edge of positive length:
/// `(a, b, vertical, lo, hi)` with `a` west of (or north of) `b`.
fn shared_edges(patches: &[Patch]) -> Vec<(usize, usize, bool, f64, f64)> {
    use std::collections::HashMap;
    // Patches by their west and north edges' coordinates (exact: dyadic or whole-cell sums).
    let mut west: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut north: HashMap<u64, Vec<usize>> = HashMap::new();
    for (j, b) in patches.iter().enumerate() {
        west.entry(b.origin_m[0].to_bits()).or_default().push(j);
        north.entry(b.origin_m[1].to_bits()).or_default().push(j);
    }
    let mut out = Vec::new();
    for (i, a) in patches.iter().enumerate() {
        let (ax1, az1) = (a.origin_m[0] + a.size_m, a.origin_m[1] + a.size_m);
        for &j in west.get(&ax1.to_bits()).into_iter().flatten() {
            let b = &patches[j];
            let lo = a.origin_m[1].max(b.origin_m[1]);
            let hi = az1.min(b.origin_m[1] + b.size_m);
            if hi > lo {
                out.push((i, j, true, lo, hi));
            }
        }
        for &j in north.get(&az1.to_bits()).into_iter().flatten() {
            let b = &patches[j];
            let lo = a.origin_m[0].max(b.origin_m[0]);
            let hi = ax1.min(b.origin_m[0] + b.size_m);
            if hi > lo {
                out.push((i, j, false, lo, hi));
            }
        }
    }
    out
}

/// A vertex's distance from the camera by the selection's metric: horizontal, and the camera's
/// height above `ground_m` (never below zero).
fn vertex_distance_m(p: &Patch, s: &LodSettings, idx: [u32; 2], cam: DVec3, ground_m: f64) -> f64 {
    let q = quad_m(p, s);
    let x = p.origin_m[0] + f64::from(idx[0]) * q;
    let z = p.origin_m[1] + f64::from(idx[1]) * q;
    DVec3::new(x - cam.x, (cam.y - ground_m).max(0.0), z - cam.z).length()
}

// ---------------------------------------------------------------------------------------------
// Settings and selection
// ---------------------------------------------------------------------------------------------

#[test]
fn region_settings_match_the_plan() {
    let s = LodSettings::region();
    assert_eq!(s.patch_quads, PATCH_QUADS);
    assert_eq!((s.levels, s.patch_quads), (20, 16));
    assert_eq!(s.morph_start, MORPH_START);
    assert_eq!(s.morph_end, MORPH_END);
    // 2,400,000 / 2^19 m (M4 Task 2, ruling R2-3: 20 levels of 16 quads), so the levels tile
    // the apron exactly.
    assert_eq!(s.finest_patch_m, 4.577_636_718_75);
    assert_eq!(s.finest_quad_m(), 0.286_102_294_921_875);
    assert_eq!(s.extent_m(), APRON_SIZE_M);
    assert!(s.base_range_m > 0.0);
}

#[test]
fn ranges_double_per_level() {
    let s = LodSettings::region();
    for lod in 0..s.levels {
        assert_eq!(s.range_m(lod), s.base_range_m * f64::from(1u32 << lod));
        assert_eq!(
            s.patch_size_m(lod),
            s.finest_patch_m * f64::from(1u32 << lod)
        );
        let [start, end] = s.morph_range_m(lod);
        assert!(start < end, "lod {lod}: {start} .. {end}");
        assert!(f64::from(end) < s.range_m(lod), "lod {lod} ends at {end}");
        if lod > 0 {
            assert!(
                f64::from(start) > s.range_m(lod - 1),
                "lod {lod} starts at {start}"
            );
        }
    }
}

#[test]
fn far_camera_selects_only_the_root() {
    let s = LodSettings::region();
    let p = select_patches(DVec3::new(0.0, 1.0e9, 0.0), 0.0, &s);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].lod, s.levels - 1);
    assert_eq!(p[0].origin_m, [-APRON_SIZE_M / 2.0; 2]);
    assert_eq!(p[0].size_m, APRON_SIZE_M);
}

/// The patch under the camera is the finest whose ring reaches down to the camera's height
/// above the ground: LOD 0 (19.5 m) at half a metre, LOD 1 (38.9 m) at 20 m, LOD 3 (155.6 m) at
/// M3's 150 m clearance, over the sea or over a plateau alike.
#[test]
fn ground_camera_gets_the_finest_lod_underfoot() {
    let s = LodSettings::region();
    for (height, lod) in [(0.5, 0), (20.0, 1), (CLEARANCE_M, 3)] {
        for ground in [0.0, 4_321.0] {
            let cam = DVec3::new(1_234.0, ground + height, -5_678.0);
            let patches = select_patches(cam, ground, &s);
            let under = patches
                .iter()
                .find(|p| {
                    (p.origin_m[0]..=p.origin_m[0] + p.size_m).contains(&cam.x)
                        && (p.origin_m[1]..=p.origin_m[1] + p.size_m).contains(&cam.z)
                })
                .expect("a patch under the camera");
            assert_eq!(under.lod, lod, "{height} m over {ground} m");
            assert_eq!(under.morph_range_m, s.morph_range_m(lod));
        }
    }
}

fn assert_tiles_the_apron(patches: &[Patch], s: &LodSettings) {
    let half = APRON_SIZE_M / 2.0;
    // In finest patches, as an integer: the f64 sum of square metres is not exact over 19
    // levels.
    let mut area = 0u64;
    for p in patches {
        assert!(p.lod < s.levels);
        assert_eq!(p.size_m, s.patch_size_m(p.lod));
        assert!(
            p.origin_m[0] >= -half && p.origin_m[0] + p.size_m <= half,
            "{p:?}"
        );
        assert!(
            p.origin_m[1] >= -half && p.origin_m[1] + p.size_m <= half,
            "{p:?}"
        );
        // Aligned to its own size, as a quadtree node is.
        for c in p.origin_m {
            let k = (c + half) / p.size_m;
            assert_eq!(k, k.round(), "{p:?} is off its grid");
        }
        let side = 1u64 << p.lod;
        area += side * side;
    }
    let root = 1u64 << (s.levels - 1);
    assert_eq!(area, root * root, "gaps or overlaps");
    for (i, a) in patches.iter().enumerate() {
        for b in &patches[i + 1..] {
            let ox = (a.origin_m[0] + a.size_m).min(b.origin_m[0] + b.size_m)
                - a.origin_m[0].max(b.origin_m[0]);
            let oz = (a.origin_m[1] + a.size_m).min(b.origin_m[1] + b.size_m)
                - a.origin_m[1].max(b.origin_m[1]);
            assert!(ox <= 0.0 || oz <= 0.0, "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn patch_count_is_bounded() {
    let s = LodSettings::region();
    let half = REGION_SIZE_M / 2.0;
    let mut worst = (0, DVec3::ZERO);
    let steps = 24;
    for ix in 0..=steps {
        for iz in 0..=steps {
            for &y in &[CLEARANCE_M, 1_000.0, 8_000.0, 30_000.0, CEILING_M] {
                let x = -half + REGION_SIZE_M * f64::from(ix) / f64::from(steps);
                let z = -half + REGION_SIZE_M * f64::from(iz) / f64::from(steps);
                let cam = DVec3::new(x, y, z);
                let n = select_patches(cam, 0.0, &s).len();
                if n > worst.0 {
                    worst = (n, cam);
                }
            }
        }
    }
    // The shell's patch budget (`MAX_TERRAIN_PATCHES`, M4 Task 2).
    assert!(worst.0 <= 1_344, "{} patches at {:?}", worst.0, worst.1);
}

// ---------------------------------------------------------------------------------------------
// Morph
// ---------------------------------------------------------------------------------------------

#[test]
fn morph_is_continuous_across_rings() {
    let s = LodSettings::region();
    for lod in 0..s.levels {
        let range = s.range_m(lod);
        let morph = s.morph_range_m(lod);
        // Reaches 1 at the ring's outer range, and stays there.
        assert_eq!(morph_factor(range as f32, morph), 1.0, "lod {lod}");
        assert_eq!(morph_factor((range * 1.5) as f32, morph), 1.0, "lod {lod}");
        // Zero at the ring's inner range, where the next finer ring is fully morphed.
        let inner = if lod == 0 { 0.0 } else { s.range_m(lod - 1) };
        assert_eq!(morph_factor(inner as f32, morph), 0.0, "lod {lod}");
        // Across the boundary into the next ring the geometry matches: this ring is fully
        // morphed (it looks like the coarser LOD) and the coarser ring is not morphing yet.
        if lod + 1 < s.levels {
            assert_eq!(morph_factor(range as f32, s.morph_range_m(lod + 1)), 0.0);
        }
        // Continuous and monotone in between: no step larger than the slope allows.
        let span = f64::from(morph[1] - morph[0]);
        let n = 4_000;
        let mut prev = 0.0f32;
        for k in 0..=n {
            let d = inner + (range - inner) * f64::from(k) / f64::from(n);
            let f = morph_factor(d as f32, morph);
            assert!((0.0..=1.0).contains(&f));
            assert!(f >= prev, "lod {lod}: factor falls at {d}");
            let max_step = ((range - inner) / f64::from(n) / span) as f32 + 1e-4;
            assert!(f - prev <= max_step, "lod {lod}: jump at {d}");
            prev = f;
        }
    }
}

/// The shader reads heights at texel coordinates made from whole cells (M4 Task 1): each
/// field's first texel and its spacing are exact numbers of finest cells, at M3's 10 levels
/// and at Task 2's 19 (the region's), where an inner texel is 1,024 cells, the inner field
/// starts 3,670,016 cells from the root and an apron texel is 16,384 cells.
#[test]
fn field_texels_are_whole_finest_cells() {
    let inner = (REGION_SIZE_M, REGION_SIZE_M / f64::from(REGION_RES - 1));
    let apron = (APRON_SIZE_M, APRON_SIZE_M / f64::from(APRON_RES - 1));
    let twenty = LodSettings::region();
    assert_eq!(twenty.levels, 20);
    // M3's: ten levels of 32-quad patches.
    let ten = LodSettings {
        patch_quads: 32,
        levels: 10,
        finest_patch_m: APRON_SIZE_M / f64::from(1u32 << 9),
        ..twenty
    };
    for (s, centre, inner_cells, apron_cells) in [
        (ten, 8_192, [7_168, 2], [0, 32]),
        (twenty, 1 << 22, [3_670_016, 1_024], [0, 16_384]),
    ] {
        assert_eq!(s.centre_cells(), centre);
        for ((size, spacing), [start, per_texel]) in [(inner, inner_cells), (apron, apron_cells)] {
            assert_eq!(
                s.field_cells(size, spacing),
                Some(FieldCells { start, per_texel }),
                "{} levels, a {size} m field",
                s.levels
            );
        }
    }
    // A field off the finest grid has no such numbers.
    assert_eq!(ten.field_cells(REGION_SIZE_M, 500.0), None);
    assert_eq!(ten.field_cells(1.0, 0.5), None);
}

#[test]
fn unmorphed_vertices_sit_on_their_grid() {
    let s = LodSettings::region();
    // A camera far above: nothing below the root's range morphs, and only the root is selected.
    let far = DVec3::new(0.0, 1.0e9, 0.0);
    let cam = [0.0, 1.0e3, 0.0];
    let root = select_patches(far, 0.0, &s)[0];
    let quad = quad_m(&root, &s);
    let n = s.patch_quads;
    for idx in [[0, 0], [1, 0], [n / 2 + 1, n - 1], [n, n]] {
        let [x, z] = morph_vertex(idx, &root, cam, 0.0, centre(&s), &s);
        assert_eq!(f64::from(x), root.origin_m[0] + f64::from(idx[0]) * quad);
        assert_eq!(f64::from(z), root.origin_m[1] + f64::from(idx[1]) * quad);
    }
}

#[test]
fn fully_morphed_odd_vertices_snap_to_the_even_neighbour() {
    let s = LodSettings::region();
    let lod = 2;
    let size = s.patch_size_m(lod);
    let patch = Patch {
        origin_m: [-size * 3.0, size * 2.0],
        size_m: size,
        lod,
        morph_range_m: s.morph_range_m(lod),
    };
    // A camera well beyond the morph end: factor 1 everywhere on the patch.
    let cam = [0.0, (s.range_m(lod) * 4.0) as f32, 0.0];
    for i in 0..=s.patch_quads {
        for j in [0, 1, 2, s.patch_quads - 1, s.patch_quads] {
            let got = morph_vertex([i, j], &patch, cam, 0.0, centre(&s), &s);
            let want = morph_vertex([i & !1, j & !1], &patch, cam, 0.0, centre(&s), &s);
            assert_eq!(got, want, "index ({i}, {j})");
        }
    }
    // Even vertices never move.
    let [x, z] = morph_vertex([4, 6], &patch, cam, 0.0, centre(&s), &s);
    let q = quad_m(&patch, &s);
    assert_eq!(f64::from(x), patch.origin_m[0] + 4.0 * q);
    assert_eq!(f64::from(z), patch.origin_m[1] + 6.0 * q);
}

#[test]
fn partial_morph_moves_odd_vertices_toward_the_even_neighbour() {
    let s = LodSettings::region();
    let lod = 0;
    let size = s.patch_size_m(lod);
    let patch = Patch {
        origin_m: [0.0, 0.0],
        size_m: size,
        lod,
        morph_range_m: s.morph_range_m(lod),
    };
    let [start, end] = patch.morph_range_m;
    // Camera straight above the patch origin at the middle of the morph range: vertices near
    // the origin are at about that distance.
    let cam = [0.0, (start + end) / 2.0, 0.0];
    let [x, z] = morph_vertex([1, 0], &patch, cam, 0.0, centre(&s), &s);
    let q = quad_m(&patch, &s) as f32;
    assert_eq!(z, 0.0);
    assert!(x > 0.0 && x < q, "x = {x}");
    assert!((x - q * 0.5).abs() < q * 0.05, "x = {x}");
}

/// Every pair of selected patches sharing an edge differs by at most one LOD, and both give
/// the same morphed vertices along the edge, bit for bit, drawn from the render origin
/// `origin_m` (region-local metres, on the finest grid), for a camera over ground at
/// `ground_m`. Returns how many shared edges it compared.
fn check_shared_edges(
    cam: DVec3,
    ground_m: f64,
    s: &LodSettings,
    origin_m: [f64; 2],
) -> Result<usize, TestCaseError> {
    let patches = select_patches(cam, ground_m, s);
    let quad = s.finest_quad_m();
    let origin = origin_m.map(|o| (o / quad).round() as i64 + i64::from(s.centre_cells()));
    let origin = origin.map(|o| o as u32);
    let c = f32_camera(cam - DVec3::new(origin_m[0], 0.0, origin_m[1]));
    let n = s.patch_quads;
    let view = (c, ground_m as f32, origin);
    let edges = shared_edges(&patches);
    for &(i, j, vertical, lo, hi) in &edges {
        let (a, b) = (&patches[i], &patches[j]);
        prop_assert!(
            a.lod.abs_diff(b.lod) <= 1,
            "T-junction: {a:?} next to {b:?}"
        );
        let pa = edge_points(a, s, view, vertical, n, lo, hi);
        let pb = edge_points(b, s, view, vertical, 0, lo, hi);
        prop_assert_eq!(&pa, &pb, "crack between {:?} and {:?}", a, b);
    }
    Ok(edges.len())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(256)))]

    #[test]
    fn shared_edges_match_after_morph(cam in camera()) {
        check_shared_edges(cam, 0.0, &LodSettings::region(), [0.0, 0.0])?;
    }

    /// The same from a render origin near the camera (M4 Task 1): a whole number of 4,687.5 m
    /// steps, as the shell recentres it.
    #[test]
    fn shared_edges_match_from_a_recentred_origin(cam in camera()) {
        let step = 4_687.5;
        let origin = [(cam.x / step).round() * step, (cam.z / step).round() * step];
        check_shared_edges(cam, 0.0, &LodSettings::region(), origin)?;
    }

    /// The region's sizes are dyadic, so even patch-relative f32 positions happen to round
    /// alike; with a size that is not, only computing from whole cells keeps edges exact.
    #[test]
    fn shared_edges_match_for_a_non_dyadic_patch_size(cam in camera()) {
        let finest_patch_m = 4_687.3;
        let s = LodSettings {
            finest_patch_m,
            base_range_m: 4.25 * finest_patch_m,
            ..LodSettings::region()
        };
        check_shared_edges(cam, 0.0, &s, [0.0, 0.0])?;
    }

    #[test]
    fn selection_covers_the_apron_without_overlap(cam in camera()) {
        let s = LodSettings::region();
        assert_tiles_the_apron(&select_patches(cam, 0.0, &s), &s);
    }

    /// The same for a camera just above high ground, where the fine levels are selected.
    #[test]
    fn low_selection_covers_the_apron_without_overlap(
        (cam, ground) in low_camera(),
    ) {
        let s = LodSettings::region();
        assert_tiles_the_apron(&select_patches(cam, ground, &s), &s);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(300)))]

    /// M4 Task 2: a camera 0.5–20 m above the ground anywhere in the inner field, the render
    /// origin recentred near it (so render space is far from the region centre), selects the
    /// fine levels, and every vertex two selected patches share morphs to the same render xz in
    /// both, bit for bit: the vertical term `max(camera y − ground, 0)` is the same for every
    /// node, in the selection and in the morph.
    #[test]
    fn fine_levels_share_edges_bit_for_bit_away_from_the_centre(
        (cam, ground) in low_camera(),
    ) {
        let s = LodSettings::region();
        let step = 4_687.5;
        let origin = [(cam.x / step).round() * step, (cam.z / step).round() * step];
        let finest = select_patches(cam, ground, &s)
            .iter()
            .map(|p| p.size_m)
            .fold(f64::INFINITY, f64::min);
        // LOD 1 or finer: two 4.578 m finest patches at most (20 m above the ground is just
        // beyond LOD 0's 19.5 m range).
        prop_assert!(finest <= 9.155_273_437_5, "finest patch {finest} m at {cam}");
        let edges = check_shared_edges(cam, ground, &s, origin)?;
        prop_assert!(edges > 1_000, "only {edges} shared edges");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(256)))]

    /// Every selected vertex at or beyond its LOD's range is fully morphed, so it lies on the
    /// coarser LOD's grid where that LOD takes over.
    #[test]
    fn vertices_beyond_their_range_are_fully_morphed(cam in camera()) {
        let s = LodSettings::region();
        let c = f32_camera(cam);
        let n = s.patch_quads;
        for p in select_patches(cam, 0.0, &s) {
            let range = s.range_m(p.lod);
            for idx in [[0, 1], [1, 0], [1, 1], [n - 1, n], [n, n - 1], [n / 2 - 1, n / 2 + 1]] {
                if vertex_distance_m(&p, &s, idx, cam, 0.0) >= range {
                    let got = morph_vertex(idx, &p, c, 0.0, centre(&s), &s);
                    let want = morph_vertex([idx[0] & !1, idx[1] & !1], &p, c, 0.0, centre(&s), &s);
                    prop_assert_eq!(got, want, "{:?} at {:?}", p, idx);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Height blend and curvature
// ---------------------------------------------------------------------------------------------

fn inner_fn(x: f64, z: f64) -> f64 {
    1_000.0 + 300.0 * (x / 7_000.0).sin() * (z / 9_000.0).cos()
}

fn apron_fn(x: f64, z: f64) -> f64 {
    inner_fn(x, z) + 400.0 + 200.0 * (x / 50_000.0).sin()
}

fn field(res: u32, size_m: f64, f: fn(f64, f64) -> f64) -> Field {
    let n = (res * res) as usize;
    let mut elevation_m = Vec::with_capacity(n);
    let step = size_m / f64::from(res - 1);
    for row in 0..res {
        for col in 0..res {
            let x = -size_m / 2.0 + f64::from(col) * step;
            let z = -size_m / 2.0 + f64::from(row) * step;
            elevation_m.push(f(x, z) as f32);
        }
    }
    Field::dry(res, size_m, elevation_m, vec![[0; 4]; n])
}

fn test_grid() -> RegionGrid {
    RegionGrid {
        spec: RegionSpec::new(RenderDir(DVec3::Y), YearsBp(0.0), 1),
        inner: field(REGION_RES, REGION_SIZE_M, inner_fn),
        apron: field(APRON_RES, APRON_SIZE_M, apron_fn),
        boulders: Vec::new(),
    }
}

#[test]
fn blend_is_continuous() {
    let grid = test_grid();
    let e1 = REGION_SIZE_M / 2.0;
    let e0 = e1 - BLEND_APRON_TEXELS * grid.apron.spacing_m();
    assert_eq!(e0, 131_250.0);
    // Slopes: the fields' own (under 0.09 m/m) plus the blend's (|apron − inner| ≤ 700 m over a
    // smoothstep of max slope 1.5 / 18,750 m). A hard switch would jump about 400 m.
    let max_step = 0.25;
    // Lines `(x, z) = offset + t × direction` crossing the transition: along x at several z
    // (centre, near a corner, on the edge), westward, along z, and along the diagonal.
    let mut lines: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for c in [0.0, 100_000.0, 140_000.0, -e1] {
        lines.push(([0.0, c], [1.0, 0.0]));
        lines.push(([0.0, c], [-1.0, 0.0]));
        lines.push(([c, 0.0], [0.0, 1.0]));
    }
    lines.push(([0.0, 0.0], [1.0, 1.0]));
    for (offset, dir) in lines {
        let at = |t: f64| (offset[0] + t * dir[0], offset[1] + t * dir[1]);
        let mut t = e0 - 2_000.0;
        let (x, z) = at(t);
        let mut prev = blended_height_m(&grid, x, z);
        while t < e1 + 2_000.0 {
            t += 1.0;
            let (x, z) = at(t);
            let h = blended_height_m(&grid, x, z);
            assert!(
                (h - prev).abs() <= max_step,
                "jump of {} m at ({x}, {z})",
                h - prev
            );
            prev = h;
        }
    }
}

#[test]
fn blend_is_the_inner_field_inside_and_the_apron_outside() {
    let grid = test_grid();
    for (x, z) in [
        (0.0, 0.0),
        (-131_250.0, 5.0),
        (12_345.6, -98_765.4),
        (131_250.0, 131_250.0),
    ] {
        assert_eq!(
            blended_height_m(&grid, x, z),
            grid.inner.height_at(x, z).unwrap(),
            "({x}, {z})"
        );
    }
    for (x, z) in [
        (150_000.0, 0.0),
        (-200_000.0, 3.0),
        (0.0, 1_199_999.0),
        (500_000.0, -800_000.0),
    ] {
        let want = grid.apron.height_at(x, z).unwrap();
        assert!(
            (blended_height_m(&grid, x, z) - want).abs() < 1e-3,
            "({x}, {z})"
        );
    }
    // Beyond the apron: its edge value.
    let edge = grid.apron.height_at(APRON_SIZE_M / 2.0, 0.0).unwrap();
    assert!((blended_height_m(&grid, 2.0e6, 0.0) - edge).abs() < 1e-3);
    // Halfway through the blend: between the two.
    let mid = (131_250.0 + 150_000.0) / 2.0;
    let (hi, ha) = (
        grid.inner.height_at(mid, 0.0).unwrap(),
        grid.apron.height_at(mid, 0.0).unwrap(),
    );
    let h = blended_height_m(&grid, mid, 0.0);
    assert!((h - (hi + ha) / 2.0).abs() < 1e-2, "{h} vs {hi} and {ha}");
}

/// `f` at each texel of a field shaped like `like`.
fn texels_of<T>(like: &Field, f: impl Fn(f64, f64) -> T) -> Vec<T> {
    (0..like.res())
        .flat_map(|row| (0..like.res()).map(move |col| (row, col)))
        .map(|(row, col)| {
            let (x, z) = like.local_of(row, col);
            f(x, z)
        })
        .collect()
}

#[test]
fn blended_water_mirrors_blended_height() {
    use crate::region::grid::{decode_river, encode_river};
    let mut grid = test_grid();
    // Water levels, flows and a sub-texel river (22 m wide, along x = 1,234.5 m in the inner
    // field: its texels hold the signed offset and ribbon, the apron's none).
    let level = |x: f64, z: f64| (40.0 + 30.0 * (x / 11_000.0).cos() + z / 9_000.0) as f32;
    let east = |x: f64, _z: f64| (1.5 * (x / 20_000.0).sin()) as f32;
    let north = |_x: f64, z: f64| (0.75 * (z / 30_000.0).cos()) as f32;
    let x0 = 1_234.5;
    for (f, river) in [(&mut grid.inner, true), (&mut grid.apron, false)] {
        let water_level_m: Vec<_> = texels_of(f, level);
        f.water_level_m_mut().copy_from_slice(&water_level_m);
        let offsets = texels_of(f, |x, _| (x - x0) as f32);
        let (es, ns) = (texels_of(f, east), texels_of(f, north));
        let river: Vec<_> = (0..offsets.len())
            .map(|i| {
                // As far as a generated river's texels reach: an f16 holds no 150 km.
                let o = if river {
                    offsets[i].clamp(-30_000.0, 30_000.0)
                } else {
                    0.0
                };
                let ribbon = if river { 11.0 - o.abs() } else { 1000.0 };
                encode_river(ribbon, es[i], ns[i], o)
            })
            .collect();
        f.river_mut().copy_from_slice(&river);
    }
    // A grid whose heights are each quantity: blended_water must match
    // `blended_height_m` without the river's banks on it.
    let mirror = |pick: &dyn Fn(&Field, usize) -> f32| {
        let mut m = grid.clone();
        for f in [&mut m.inner, &mut m.apron] {
            let elevation_m: Vec<_> = (0..f.river().len()).map(|i| pick(f, i)).collect();
            f.elevation_m_mut().copy_from_slice(&elevation_m);
        }
        m
    };
    let levels = mirror(&|f, i| f.water_level_m()[i]);
    let easts = mirror(&|f, i| decode_river(f.river()[i])[1]);
    let norths = mirror(&|f, i| decode_river(f.river()[i])[2]);
    let e1 = REGION_SIZE_M / 2.0;
    let mut points: Vec<(f64, f64)> = vec![(0.0, 0.0), (e1, e1), (-e1, 3.0), (2.0e6, -1.0e6)];
    for k in 0..400 {
        let t = f64::from(k);
        // Through the inner field, the blend (131-150 km) and the apron beyond.
        points.push((
            (t * 0.618_034).fract() * 3.2e5 - 1.6e5,
            (t * 0.754_878).fract() * 3.2e5 - 1.6e5,
        ));
        points.push((
            (t * 0.381_966).fract() * 2.6e6 - 1.3e6,
            (t * 0.569_840).fract() * 2.6e6 - 1.3e6,
        ));
    }
    for &(x, z) in &points {
        let w = blended_water(&grid, x, z);
        assert_eq!(
            w.level_m.to_bits(),
            lit_height_m(&levels, x, z).to_bits(),
            "({x}, {z})"
        );
        assert_eq!(w.thickness_m, w.level_m - blended_height_m(&grid, x, z));
        assert_eq!(w.flow[0].to_bits(), lit_height_m(&easts, x, z).to_bits());
        assert_eq!(w.flow[1].to_bits(), lit_height_m(&norths, x, z).to_bits());
        assert_eq!(
            blended_surface_m(&grid, x, z),
            blended_height_m(&grid, x, z).max(w.level_m)
        );
    }
    // The sub-texel river keeps its width between texels 293 m apart, where every texel's own
    // ribbon is negative: the ribbon is positive exactly within 11 m of the centreline.
    let texel = grid.inner.spacing_m();
    let mut inside = 0;
    for k in 0..2000 {
        let x = x0 - 40.0 + 0.04 * f64::from(k);
        let z = -50_000.0 + 7.3 * f64::from(k);
        let r = blended_water(&grid, x, z).ribbon_m;
        let exact = 11.0 - (x - x0).abs() as f32;
        assert!(
            (r - exact).abs() < 0.3,
            "({x}, {z}): ribbon {r}, exact {exact}"
        );
        inside += usize::from(r > 0.0);
    }
    assert!(inside > 500);
    let col = ((x0 + e1) / texel).floor() as usize;
    for c in [col, col + 1] {
        assert!(
            decode_river(grid.inner.river()[512 * 1025 + c])[0] < -50.0,
            "texel ribbons"
        );
    }
}

/// Two rivers 1.5 km apart, each 22 m wide, converging side by side (ruling 2 of Task 8): the
/// texels west of the divide belong to the west river, on its left bank (offset `+`), those east
/// of it to the east river, on its right bank (offset `−`). Between the last texel of one and the
/// first of the other the interpolated offset passes through 0, where `hw − |o|` alone would
/// rebuild an 11 m ribbon over dry ground. No ribbon may appear between the channels, and each
/// river keeps its true width.
#[test]
fn converging_rivers_leave_no_ribbon_between_them() {
    use crate::region::grid::encode_river;
    let mut grid = test_grid();
    let (west, east) = (1_234.5, 2_734.5);
    let divide = (west + east) / 2.0;
    let half_width = 11.0f32;
    let f = &mut grid.inner;
    let water_level_m: Vec<_> = texels_of(f, |_, _| 5_000.0);
    f.water_level_m_mut().copy_from_slice(&water_level_m);
    let offsets = texels_of(f, |x, _| {
        if x < divide {
            (x - west) as f32
        } else {
            (x - east) as f32
        }
    });
    let river: Vec<_> = offsets
        .iter()
        .map(|&o| encode_river(half_width - o.abs(), 1.0, 0.0, o))
        .collect();
    f.river_mut().copy_from_slice(&river);
    let mut between = 0;
    for k in 0..=6_000 {
        let x = west - 40.0 + f64::from(k) * (east - west + 80.0) / 6_000.0;
        let z = -20_000.0 + 3.7 * f64::from(k);
        let r = blended_water(&grid, x, z).ribbon_m;
        let d = (x - west).abs().min((x - east).abs()) as f32;
        let exact = half_width - d;
        if d > half_width + 1.0 {
            between += 1;
            assert!(
                r < 0.0,
                "({x}, {z}): a ribbon of {r} m {d} m from both rivers"
            );
        } else {
            assert!(
                (r - exact).abs() < 0.3,
                "({x}, {z}): ribbon {r}, exact {exact}"
            );
        }
    }
    assert!(between > 5_000);
    // The fixture creates the hazard: an unguarded blend of the two texels astride the divide
    // passes through a zero offset with an 11 m half-width.
    let texel = grid.inner.spacing_m();
    let col = ((divide + REGION_SIZE_M / 2.0) / texel).floor() as usize;
    let (a, b) = (offsets[512 * 1025 + col], offsets[512 * 1025 + col + 1]);
    assert!(a > 400.0 && b < -400.0, "{a}, {b}");
}

/// A lake at 100 m on a sloping shore (Task 8b): lake texels store the level, dry ones
/// `h − NO_WATER_DROP_M`. The wet/dry boundary must follow the ground's own `h = L` contour, as
/// the terrain mesh shows it, not the zero contour of a level dropping across the dry texels.
#[test]
fn a_lake_shore_follows_the_ground_contour() {
    const L: f32 = 100.0;
    let mut grid = test_grid();
    // About 3 m per texel, at an angle to the texel rows.
    let (c, s) = (0.31f64.cos(), 0.31f64.sin());
    let ground = move |x: f64, z: f64| 100.0 + 0.01 * (x * c + z * s);
    for f in [&mut grid.inner, &mut grid.apron] {
        let elevation_m: Vec<_> = texels_of(f, |x, z| ground(x, z) as f32);
        f.elevation_m_mut().copy_from_slice(&elevation_m);
        let water_level_m: Vec<_> = f
            .elevation_m()
            .iter()
            .map(|&h| if h < L { L } else { h - NO_WATER_DROP_M as f32 })
            .collect();
        f.water_level_m_mut().copy_from_slice(&water_level_m);
    }
    // The hazard: the same grid read with the level blended over every tap.
    let mut levels = grid.clone();
    for f in [&mut levels.inner, &mut levels.apron] {
        let elevation_m: Vec<_> = f.water_level_m().to_vec();
        f.elevation_m_mut().copy_from_slice(&elevation_m);
    }
    let texel = grid.inner.spacing_m();
    let (mut worst, mut worst_plain, mut lines) = (0.0f64, 0.0f64, 0);
    for k in 0..40 {
        // Lines across the shore (along the slope), through the inner field.
        let t0 = -30_000.0 + 1_517.3 * f64::from(k);
        let (ox, oz) = (-s * t0, c * t0);
        let along = |u: f64| (ox + c * u, oz + s * u);
        let crossing = |f: &dyn Fn(f64, f64) -> f32| {
            let mut last = None;
            for j in 0..=4000 {
                let u = -2.0 * texel + 4.0 * texel * f64::from(j) / 4000.0;
                let (x, z) = along(u);
                let wet = f(x, z) > 0.0;
                if last == Some(true) && !wet {
                    return u;
                }
                last = Some(wet);
            }
            panic!("no shore on line {k}");
        };
        let shore = crossing(&|x, z| blended_water(&grid, x, z).thickness_m);
        let contour = crossing(&|x, z| L - blended_height_m(&grid, x, z));
        let plain =
            crossing(&|x, z| blended_height_m(&levels, x, z) - blended_height_m(&grid, x, z));
        worst = worst.max((shore - contour).abs() / texel);
        worst_plain = worst_plain.max((plain - contour).abs() / texel);
        lines += 1;
        // The fly's floor stands at the level over the water, on the ground beyond it.
        let (x, z) = along(contour - 0.3 * texel);
        assert!(
            (blended_surface_m(&grid, x, z) - L).abs() < 1e-3,
            "line {k}"
        );
    }
    println!("{lines} lines: shore within {worst:.4} texel; a plain blend {worst_plain:.3}");
    assert!(worst <= 0.05, "the shore is {worst} texel from h = L");
    assert!(
        worst_plain > 0.2,
        "the fixture creates the hazard: {worst_plain}"
    );
}

/// Where rivers meet, a cell's own courses draw the water and shape the ground beside it; by the
/// cell's rim the texels' do, and without all four river texels they do throughout.
#[test]
fn rivers_that_meet_are_drawn_along_their_own_courses() {
    use crate::region::grid::{RIVER_NONE, encode_river};
    use crate::region::river_joins::test_joins;
    let mut grid = test_grid();
    let (n, spacing) = (grid.inner.res(), grid.inner.spacing_m());
    for (r, c) in (0..5u32).flat_map(|r| (0..6u32).map(move |c| (r, c))) {
        let i = ((518 + r) * n + 498 + c) as usize;
        let offset = (r as f32 - 2.4) * spacing as f32;
        grid.inner.elevation_m_mut()[i] = 20.0;
        grid.inner.water_level_m_mut()[i] = 22.0;
        grid.inner.river_mut()[i] = encode_river(75.0 - offset.abs(), 1.0, 0.0, offset);
    }
    let texels = grid.clone();
    grid.inner.set_river_joins(test_joins(500, 520));
    let at = |u: f64, v: f64| [500.0 + u, 520.0 + v].map(|t| t * spacing - REGION_SIZE_M / 2.0);
    // Up the brook, where the texels know the river alone.
    let [x, z] = at(0.644, 0.98);
    let (own, other) = (blended_water(&grid, x, z), blended_water(&texels, x, z));
    assert!(own.ribbon_m > 0.0 && own.thickness_m > 1.0, "{own:?}");
    assert!(other.ribbon_m < 0.0, "{other:?}");
    assert_eq!((own.level_m, own.flow), (other.level_m, other.flow));
    assert!(own.half_width_m < 15.0);
    assert!(drawn::field_wet(&grid.inner, DVec2::new(x, z)));
    assert!(!drawn::field_wet(&texels.inner, DVec2::new(x, z)));
    assert!(blended_height_m(&grid, x, z) < blended_height_m(&texels, x, z));
    // The next cell hands over to the texels by its far rim.
    let [x, z] = at(2.0, 0.6);
    assert_eq!(blended_water(&grid, x, z), blended_water(&texels, x, z));
    // A pass that takes the river off a texel ends it in the cells round that.
    grid.inner.river_mut()[(520 * n + 500) as usize] = RIVER_NONE;
    let [x, z] = at(0.644, 0.98);
    assert!(!drawn::field_wet(&grid.inner, DVec2::new(x, z)));
}

/// In a fine shore's cell the page is the ground and the sea stands at 0 m over it, whatever the
/// texels round it hold; beside the page both are the texels' own.
#[test]
fn a_fine_shore_draws_its_own_ground_and_sea() {
    use crate::region::fine_shore::test_shore;
    let mut grid = test_grid();
    let texels = grid.clone();
    grid.inner.set_shore(test_shore(500, 520));
    let spacing = grid.inner.spacing_m();
    let at = |t: f64| t * spacing - REGION_SIZE_M / 2.0;
    let (mut wet, mut dry) = (0, 0);
    for (i, j) in (0..30).flat_map(|i| (0..30).map(move |j| (i, j))) {
        let (u, v) = (f64::from(i) / 30.0 + 0.01, f64::from(j) / 30.0 + 0.01);
        let (x, z) = (at(500.0 + u), at(520.0 + v));
        let h = shore_height_m(&grid, x, z).expect("the page's cell");
        assert_eq!(blended_height_m(&grid, x, z), h);
        assert_eq!(lit_height_m(&grid, x, z), lit_height_m(&texels, x, z));
        let water = blended_water(&grid, x, z);
        assert_eq!((water.level_m, water.thickness_m), (0.0, -h));
        assert!(water.ribbon_m >= RIBBON_NONE_M as f32);
        assert_eq!(water_stands_over(&grid, x, z, 0.0), h < 0.0);
        assert_eq!(plainly_dry(&grid, x, z, 0.0), h > DRY_ROUNDING_M);
        assert!(nearby_height_bound_m(&grid, x, z, 5.0) >= h);
        wet += usize::from(h < 0.0);
        dry += usize::from(h > 0.0);
    }
    assert!(wet > 200 && dry > 200, "{wet} wet, {dry} dry");
    let (x, z) = (at(501.5), at(520.5));
    assert_eq!(shore_height_m(&grid, x, z), None);
    assert_eq!(
        blended_height_m(&grid, x, z),
        blended_height_m(&texels, x, z)
    );
    assert_eq!(blended_water(&grid, x, z), blended_water(&texels, x, z));
}

/// The swash's crest on a lake shore sloping 1 in 100: its top raises the shallows near the
/// shore by the swash's amplitude (the slope's 0.25 m), floods a strip of beach at least
/// `SWASH_REACH_M` wide, and leaves the ground above the strip and deeper water alone.
#[test]
fn the_swash_crest_floods_a_strip_of_beach() {
    use super::swash::{
        SWASH_MAX_AMPLITUDE_M, SWASH_PROBE_M, SWASH_REACH_M, swash_amplitude_m, swash_crest_m,
    };
    const L: f32 = 100.0;
    const SLOPE: f64 = 0.01;
    let mut grid = test_grid();
    // The shore (h = L) half a texel east of x = 0, so that its texels have wet neighbours.
    let shore = grid.inner.spacing_m() / 2.0;
    let ground = move |x: f64, _z: f64| 100.0 + SLOPE * (x - shore);
    for f in [&mut grid.inner, &mut grid.apron] {
        let elevation_m: Vec<_> = texels_of(f, |x, z| ground(x, z) as f32);
        f.elevation_m_mut().copy_from_slice(&elevation_m);
        let water_level_m: Vec<_> = f
            .elevation_m()
            .iter()
            .map(|&h| if h < L { L } else { h - NO_WATER_DROP_M as f32 })
            .collect();
        f.water_level_m_mut().copy_from_slice(&water_level_m);
    }
    let least = swash_amplitude_m(SLOPE as f32);
    assert!((least - 0.25).abs() < 1e-6);
    for z in [-20_000.0, -3_333.3, 0.0, 12_345.6] {
        // (resting thickness, crest) at `u` m east of the shore.
        let at = |u: f64| {
            let x = shore + u;
            (
                blended_water(&grid, x, z).thickness_m,
                swash_crest_m(&grid, x, z),
            )
        };
        let mut reach = 0.0;
        for k in -120..=120 {
            let u = f64::from(k) * 0.5;
            let (rest, crest) = at(u);
            assert!(crest >= rest, "u {u}, z {z}: rest {rest}, crest {crest}");
            assert!(
                crest - rest <= SWASH_MAX_AMPLITUDE_M + 1e-4,
                "u {u}, z {z}: rest {rest}, crest {crest}"
            );
            // Fully where the probe lands far enough up the beach: by half the cap's height.
            if u < 0.0
                && u > f64::from(0.5 * SWASH_MAX_AMPLITUDE_M) / SLOPE - f64::from(SWASH_PROBE_M)
            {
                assert!(
                    crest - rest >= least - 1e-3,
                    "u {u}, z {z}: rest {rest}, crest {crest}"
                );
            }
            if u > 0.0 && crest > 0.0 {
                reach = u;
            }
        }
        println!("z {z}: the swash floods {reach} m of beach");
        assert!(
            reach >= f64::from(SWASH_REACH_M) - 1.0
                && reach <= f64::from(SWASH_MAX_AMPLITUDE_M) / SLOPE,
            "z {z}: {reach} m"
        );
        // High above the shore, and in deep water, the crest is the resting thickness.
        for u in [100.0, -400.0] {
            let (rest, crest) = at(u);
            assert_eq!(crest, rest, "u {u}, z {z}");
        }
    }
}

/// Fields keep off the sea's edge (bug shot of the Strait of Gibraltar's shore at 500 years
/// ago, 2026-12-04: parcels painted down to the waterline, washed over by the swash): on sea
/// shores from a tidal flat to a steep beach, at an angle to the texel rows, no point the swash
/// reaches keeps any field ([`sea_margin`] is 0 wherever [`swash_crest_m`] is positive), and the
/// bare strip is no wider than the probe plus the run to the clearance's top.
#[test]
fn fields_keep_off_the_strip_the_swash_floods() {
    use super::swash::swash_crest_m;
    use crate::landuse::parcels::{FIELD_SEA_CLEARANCE_M, FIELD_SEA_PROBE_M, sea_margin};
    for slope in [0.001f64, 0.01, 0.05] {
        let mut grid = test_grid();
        let (c, s) = (0.31f64.cos(), 0.31f64.sin());
        let ground = move |x: f64, z: f64| slope * (x * c + z * s);
        for f in [&mut grid.inner, &mut grid.apron] {
            let elevation_m: Vec<_> = texels_of(f, |x, z| ground(x, z) as f32);
            f.elevation_m_mut().copy_from_slice(&elevation_m);
            let water_level_m: Vec<_> = f
                .elevation_m()
                .iter()
                .map(|&h| {
                    if h < 0.0 {
                        0.0
                    } else {
                        h - NO_WATER_DROP_M as f32
                    }
                })
                .collect();
            f.water_level_m_mut().copy_from_slice(&water_level_m);
        }
        let margin = |x: f64, z: f64| {
            sea_margin([x as f32, z as f32], |p| {
                blended_height_m(&grid, f64::from(p[0]), f64::from(p[1]))
            })
        };
        let bound = f64::from(FIELD_SEA_PROBE_M) + f64::from(FIELD_SEA_CLEARANCE_M[1]) / slope;
        let (mut washed, mut widest) = (0, 0.0f64);
        for k in 0..12 {
            let t0 = -20_000.0 + 3_517.3 * f64::from(k);
            let (ox, oz) = (-s * t0, c * t0);
            let mut last_bare = f64::NEG_INFINITY;
            for j in -200..=1_200 {
                let u = f64::from(j) * 0.5 + 0.25 * f64::from(k % 2);
                let (x, z) = (ox + c * u, oz + s * u);
                let m = margin(x, z);
                if u > 0.0 && swash_crest_m(&grid, x, z) > 0.0 {
                    washed += 1;
                    assert_eq!(m, 0.0, "slope {slope}: a field {u} m up a washed beach");
                }
                if m < 1.0 {
                    last_bare = u;
                }
            }
            // Past the bound, up to where the lines stop.
            for u in [bound + 1.0, bound + 50.0, bound + 400.0] {
                let (x, z) = (ox + c * u, oz + s * u);
                assert_eq!(
                    margin(x, z),
                    1.0,
                    "slope {slope}: no field {u} m up the shore"
                );
            }
            widest = widest.max(last_bare);
        }
        println!("slope {slope}: {washed} washed points, fields from {widest:.1} m");
        assert!(
            washed > 100,
            "slope {slope}: the swash washes the beach: {washed}"
        );
        assert!(
            widest <= bound,
            "slope {slope}: a bare strip {widest} m wide"
        );
    }
}

/// The floor's slope at a flat shore (1 in 1,000, a tidal flat) is the ground's, on the water
/// and on the land beside it, though the dry texels' level is their height less
/// `NO_WATER_DROP_M`: a difference of the thickness across the edge of an all-dry cell read
/// 0.1, so the swash rose by its cap and the foam band reached 4 m of water in texel-wide
/// blocks (bug shots of the Hudson at 2,000 years ago, 2026-12-03). The swash then floods its
/// reach of beach and no more.
#[test]
fn a_flat_shore_reads_the_grounds_slope() {
    use super::swash::{SWASH_REACH_M, floor_gradient, swash_crest_m};
    const L: f32 = 0.0;
    const SLOPE: f64 = 0.001;
    let mut grid = test_grid();
    // At an angle to the texel rows, so the shore crosses cells of every kind.
    let (c, s) = (0.31f64.cos(), 0.31f64.sin());
    let ground = move |x: f64, z: f64| SLOPE * (x * c + z * s);
    for f in [&mut grid.inner, &mut grid.apron] {
        let elevation_m: Vec<_> = texels_of(f, |x, z| ground(x, z) as f32);
        f.elevation_m_mut().copy_from_slice(&elevation_m);
        let water_level_m: Vec<_> = f
            .elevation_m()
            .iter()
            .map(|&h| if h < L { L } else { h - NO_WATER_DROP_M as f32 })
            .collect();
        f.water_level_m_mut().copy_from_slice(&water_level_m);
    }
    let texel = grid.inner.spacing_m();
    let (mut worst, mut widest, mut wet) = (0.0f32, 0.0f64, 0);
    for k in 0..40 {
        // Lines across the shore (along the slope), through the inner field.
        let t0 = -30_000.0 + 1_517.3 * f64::from(k);
        let (ox, oz) = (-s * t0, c * t0);
        let mut flooded = 0.0f64;
        for j in -400..=400 {
            // From two texels out to sea to two up the flat.
            let u = 2.0 * texel * f64::from(j) / 400.0;
            let (x, z) = (ox + c * u, oz + s * u);
            let g = floor_gradient(&grid, x, z);
            let off = (g[0] - (SLOPE * c) as f32).hypot(g[1] - (SLOPE * s) as f32);
            worst = worst.max(off);
            if blended_water(&grid, x, z).thickness_m > 0.0 {
                wet += 1;
            } else if swash_crest_m(&grid, x, z) > 0.0 {
                flooded = flooded.max(u);
            }
        }
        widest = widest.max(flooded);
    }
    println!("slope within {worst:e} of the ground's; the swash floods {widest:.1} m");
    assert!(wet > 10_000, "the lines cross the water: {wet}");
    assert!(
        f64::from(worst) < 0.05 * SLOPE,
        "the floor's slope is {worst} off the ground's {SLOPE}"
    );
    assert!(
        widest <= f64::from(SWASH_REACH_M) + 1.0,
        "the swash floods {widest} m of a flat whose reach is {SWASH_REACH_M} m"
    );
}

/// Rivers keep the plain blend (Task 8b, round 2): where a river's texels meet dry banks, the
/// level blends with the banks' `h − NO_WATER_DROP_M` as before, in `blended_water` and in the
/// fly's floor alike, before and after the river texels are freed.
#[test]
fn a_river_beside_dry_banks_blends_as_before() {
    use crate::region::grid::encode_river;
    let mut grid = test_grid();
    let x0 = 1_234.5;
    let texel = grid.inner.spacing_m();
    let f = &mut grid.inner;
    let offsets = texels_of(f, |x, _| (x - x0) as f32);
    let half = 1.5 * texel as f32;
    let channel: Vec<bool> = offsets.iter().map(|o| o.abs() < half).collect();
    let water_level_m: Vec<_> = (0..offsets.len())
        .map(|i| {
            let h = f.elevation_m()[i];
            if channel[i] {
                h + 2.0
            } else {
                h - NO_WATER_DROP_M as f32
            }
        })
        .collect();
    f.water_level_m_mut().copy_from_slice(&water_level_m);
    let river: Vec<_> = (0..offsets.len())
        .map(|i| {
            if channel[i] {
                encode_river(half - offsets[i].abs(), 1.0, 0.0, offsets[i])
            } else {
                crate::region::grid::RIVER_NONE
            }
        })
        .collect();
    f.river_mut().copy_from_slice(&river);
    let mut levels = grid.clone();
    for f in [&mut levels.inner, &mut levels.apron] {
        let elevation_m: Vec<_> = f.water_level_m().to_vec();
        f.elevation_m_mut().copy_from_slice(&elevation_m);
    }
    let points: Vec<(f64, f64)> = (0..400)
        .map(|k| {
            let t = f64::from(k);
            (
                x0 - 3.0 * texel + 6.0 * texel * (t * 0.618_034).fract(),
                -60_000.0 + 297.3 * t,
            )
        })
        .collect();
    let mut banks = 0;
    let surfaces: Vec<f32> = points
        .iter()
        .map(|&(x, z)| {
            let plain = blended_height_m(&levels, x, z);
            let w = blended_water(&grid, x, z);
            assert_eq!(w.level_m.to_bits(), plain.to_bits(), "({x}, {z})");
            let floor = blended_surface_m(&grid, x, z);
            assert_eq!(
                floor,
                blended_height_m(&grid, x, z).max(plain),
                "({x}, {z})"
            );
            // The hazard: a cell with river and dry taps, where flat standing water would stand
            // metres above the plain blend.
            banks += usize::from(plain < blended_height_m(&grid, x, z) - 1.0 && w.ribbon_m > -half);
            floor
        })
        .collect();
    assert!(banks > 20, "{banks} points on a bank cell");
    grid.inner.free_rivers();
    grid.apron.free_rivers();
    for (&(x, z), &floor) in points.iter().zip(&surfaces) {
        assert_eq!(
            blended_surface_m(&grid, x, z),
            floor,
            "({x}, {z}) after freeing"
        );
    }
}

/// A perched river (the Verde north of Phoenix, bug shot 2026-11-27 16:28:29): the river's
/// footprint, the texels within its valley half-width, holds its level 80 m above their ground
/// (the lattice level stands above the fine valley floor), and the dry texels beyond store
/// `h − NO_WATER_DROP_M` and [`RIVER_NONE`](crate::region::grid::RIVER_NONE). A
/// dry texel is outside the water: where a footprint texel meets one, no ribbon may appear, so
/// no water strip runs along the footprint's edge parallel to the river.
#[test]
fn a_perched_river_draws_no_water_at_its_footprints_edge() {
    use crate::region::grid::{RIVER_NONE, encode_river};
    let mut grid = test_grid();
    let x0 = 1_234.5;
    let texel = grid.inner.spacing_m();
    let half_width = 11.0f32;
    let reach = 5.2 * texel as f32;
    let f = &mut grid.inner;
    let offsets = texels_of(f, |x, _| (x - x0) as f32);
    let footprint: Vec<bool> = offsets.iter().map(|o| o.abs() < reach).collect();
    let water_level_m: Vec<_> = (0..offsets.len())
        .map(|i| {
            let h = f.elevation_m()[i];
            if footprint[i] {
                h + 80.0
            } else {
                h - NO_WATER_DROP_M as f32
            }
        })
        .collect();
    f.water_level_m_mut().copy_from_slice(&water_level_m);
    let river: Vec<_> = (0..offsets.len())
        .map(|i| {
            if footprint[i] {
                encode_river(half_width - offsets[i].abs(), 1.0, 0.0, offsets[i])
            } else {
                RIVER_NONE
            }
        })
        .collect();
    f.river_mut().copy_from_slice(&river);
    let (mut edge_cells, mut inside) = (0, 0);
    for k in 0..4_000 {
        let t = f64::from(k);
        let x = x0 - 7.0 * texel + 14.0 * texel * (t * 0.618_034).fract();
        let z = -60_000.0 + 29.3 * t;
        let w = blended_water(&grid, x, z);
        let d = (x - x0).abs() as f32;
        // The hazard: a cell between a footprint texel and a dry one, where the level still
        // stands over the ground.
        edge_cells += usize::from(
            d > reach - texel as f32 && d < reach + texel as f32 && w.thickness_m > 0.0,
        );
        if d > half_width + 1.0 {
            assert!(
                !(w.ribbon_m > 0.0 && w.thickness_m > 0.0),
                "({x}, {z}): water drawn {d} m from the river (ribbon {}, thickness {})",
                w.ribbon_m,
                w.thickness_m
            );
        } else if d < half_width - 1.0 {
            inside += 1;
            assert!(
                w.ribbon_m > 0.0,
                "({x}, {z}): the river itself, ribbon {}",
                w.ribbon_m
            );
        }
    }
    assert!(
        edge_cells > 50,
        "the fixture creates the hazard: {edge_cells}"
    );
    assert!(inside > 2, "points on the river: {inside}");
}

#[test]
fn flight_floor_follows_the_drawn_perched_river_before_and_after_upload() {
    use crate::region::grid::encode_river;
    let mut grid = test_grid();
    let field = &mut grid.inner;
    let water_level_m: Vec<_> = field.elevation_m().iter().map(|h| h + 80.0).collect();
    field.water_level_m_mut().copy_from_slice(&water_level_m);
    let river: Vec<_> = texels_of(field, |x, _| {
        let offset = x.clamp(-1000.0, 1000.0) as f32;
        encode_river(11.0 - offset.abs(), 1.0, 0.0, offset)
    });
    field.river_mut().copy_from_slice(&river);
    for uploaded in [false, true] {
        if uploaded {
            grid.inner.free_rivers();
        }
        for (x, rise) in [(0.0, 80.0), (50.0, 0.0)] {
            let ground = blended_height_m(&grid, x, 0.0);
            assert!((blended_surface_m(&grid, x, 0.0) - ground - rise).abs() < 0.01);
        }
    }
}

/// The crossing guard's fallback (two rivers, or a sharp bend, in one cell) interpolates the
/// taps' ribbons; a dry tap among them is outside the water, not [`RIBBON_NONE_M`] of it.
#[test]
fn the_crossing_guard_keeps_dry_taps_dry() {
    use crate::hydrology::params::RIBBON_NONE_M;
    use crate::region::grid::{RIVER_NONE, encode_river};
    let spacing = 293.0;
    let river = |o: f32| TapTexel::new(0.0, 80.0, encode_river(11.0 - o.abs(), 1.0, 0.0, o));
    let dry = TapTexel::new(0.0, -(NO_WATER_DROP_M as f32), RIVER_NONE);
    // Offsets of both signs 600 m apart: more than CROSSING_REACH_TEXELS texels.
    let taps = [river(-300.0), river(300.0), river(-300.0), dry];
    // The hazard: the dry tap's own ribbon is RIBBON_NONE_M.
    assert_eq!(dry.river[0], RIBBON_NONE_M as f32);
    for (fu, fv) in [(0.9f32, 0.9f32), (0.7, 0.8), (0.5, 0.95)] {
        let w = water_from_taps(&taps, fu, fv, spacing);
        assert!(
            !(w.ribbon_m > 0.0 && w.thickness_m > 0.0),
            "({fu}, {fv}): ribbon {} thickness {}",
            w.ribbon_m,
            w.thickness_m
        );
    }
}

/// Once a grid's river texels are on the GPU the shell frees them (`Field::free_rivers`): the
/// floor and water geometry survive, while the CPU flow vectors are released.
#[test]
fn a_grid_without_its_rivers_keeps_its_levels() {
    use crate::region::grid::encode_river;
    let mut grid = test_grid();
    for f in [&mut grid.inner, &mut grid.apron] {
        let n = f.river().len();
        let water_level_m: Vec<_> = f.elevation_m().iter().map(|h| h + 2.0).collect();
        f.water_level_m_mut().copy_from_slice(&water_level_m);
        let river: Vec<_> = (0..n)
            .map(|i| encode_river(3.0, 1.0, -0.5, (i % 7) as f32))
            .collect();
        f.river_mut().copy_from_slice(&river);
    }
    let before = grid.bytes();
    let points = [
        (0.0, 0.0),
        (12_345.0, -67_890.0),
        (140_000.0, 1.0),
        (-9.0e5, 4.0e5),
    ];
    let kept: Vec<_> = points
        .iter()
        .map(|&(x, z)| (blended_surface_m(&grid, x, z), blended_water(&grid, x, z)))
        .collect();
    let freed = grid.inner.river().len() * 8 + grid.apron.river().len() * 8;
    grid.inner.free_rivers();
    grid.apron.free_rivers();
    assert!(grid.inner.river().is_empty() && grid.apron.river().is_empty());
    // The footprint and packed lookup survive the upload.
    // All texels in this fixture are rivers: one mask and prefix per 64 texels,
    // and one packed ribbon/offset pair per texel.
    let words: usize = [&grid.inner, &grid.apron]
        .iter()
        .map(|f| f.elevation_m().len().div_ceil(64))
        .sum();
    let packed = 12 * words + freed / 2;
    assert_eq!(before - grid.bytes(), freed - packed);
    for (&(x, z), (surface, water)) in points.iter().zip(&kept) {
        assert_eq!(blended_surface_m(&grid, x, z), *surface, "({x}, {z})");
        let w = blended_water(&grid, x, z);
        assert_eq!(
            (w.level_m, w.thickness_m),
            (water.level_m, water.thickness_m)
        );
        assert_eq!(w.flow, [0.0, 0.0], "({x}, {z})");
        assert_eq!(w.ribbon_m, water.ribbon_m);
    }
}

#[test]
fn curvature_drop_is_the_sagitta() {
    assert_eq!(curvature_drop_m(0.0), 0.0);
    assert_eq!(curvature_drop_m(-0.0), 0.0);
    let d = 100_000.0;
    assert_eq!(curvature_drop_m(d), d * d / (2.0 * 6_371_000.0));
    assert!((curvature_drop_m(d) - 784.806_153_6).abs() < 1e-6);
    assert_eq!(curvature_drop_m(-d), curvature_drop_m(d));
}

fn flat_grid(f: fn(f64, f64) -> f64) -> RegionGrid {
    RegionGrid {
        spec: RegionSpec::new(RenderDir(DVec3::Y), YearsBp(0.0), 1),
        inner: field(REGION_RES, REGION_SIZE_M, f),
        apron: field(APRON_RES, APRON_SIZE_M, f),
        boulders: Vec::new(),
    }
}

fn tilt_deg(n: [f32; 3]) -> f64 {
    f64::from(n[1]).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The level street beside a canal is lit as level ground, not as the canal's bank 8 m off (a
/// blue-black band lay along every quay of Bruges, 2026-12-28).
#[test]
fn a_street_beside_a_canal_is_lit_level() {
    use crate::region::ground_feature::{GroundFeature, GroundShape};
    let mut grid = flat_grid(|_, _| 5.);
    let bed = |shoulder_m| GroundFeature {
        centre: [0., 0.],
        half_span_m: 100.,
        elevation_m: 1.,
        shape: GroundShape::Bed {
            yaw_rad: 0.,
            half_width_m: 7.,
            shoulder_m,
        },
    };
    let tilt = |grid: &RegionGrid, z| tilt_deg(surface_normal(grid, [0., z], 0., z));
    grid.inner.ground_features_mut().push(bed(0.8));
    assert_eq!(tilt(&grid, 9.0), 0.0, "past the quay");
    assert!(tilt(&grid, 7.4) > 30.0, "the wall itself");
    // A broad bank keeps its smoother light.
    grid.inner.ground_features_mut()[0] = bed(40.);
    assert!(tilt(&grid, 27.0) > 3.0);
}

#[test]
fn volcano_lake_beds_keep_the_crater_wall_lighting() {
    use crate::region::ground_feature::{GroundFeature, GroundShape};

    let mut grid = flat_grid(|x, _| 500. + 120. * (x / 500.).sin());
    // Inside the feature's square search bounds, but well beyond the circular
    // bank. Switching to 8 m normal samples here drew a square around Ambrym.
    let wall = |grid: &RegionGrid| surface_normal(grid, [0., 0.], 390., 390.);
    let before = wall(&grid);
    grid.inner.ground_features_mut().push(GroundFeature {
        centre: [0., 0.],
        half_span_m: 54.,
        elevation_m: 500.,
        shape: GroundShape::Cone {
            depth_m: 0.,
            slope: 0.,
            extent_m: 119.,
        },
    });
    assert_eq!(wall(&grid), before);
}

#[test]
fn surface_normal_tilts_with_the_curvature_drop() {
    let r = 6_371_000.0;
    let flat = flat_grid(|_, _| 500.0);
    let camera = [12_000.0, -3_000.0];
    // Under the camera the flat field faces straight up.
    let n = surface_normal(&flat, camera, camera[0], camera[1]);
    assert!(
        n[0].abs() < 1e-6 && n[2].abs() < 1e-6 && (n[1] - 1.0).abs() < 1e-6,
        "{n:?}"
    );
    // Away from the camera it tilts away from it by atan(d / R): about 9 degrees at 1,000 km.
    for (dx, dz) in [
        (1_000_000.0, 0.0),
        (0.0, -1_000_000.0),
        (100_000.0, 60_000.0),
        (-40_000.0, 0.0),
    ] {
        let n = surface_normal(&flat, camera, camera[0] + dx, camera[1] + dz);
        let d: f64 = f64::hypot(dx, dz);
        let want = (d / r).atan().to_degrees();
        assert!(
            (tilt_deg(n) - want).abs() < 1e-3,
            "({dx}, {dz}): {} vs {want}",
            tilt_deg(n)
        );
        // Outward: the horizontal part points from the camera to the point.
        let out = (f64::from(n[0]) * dx + f64::from(n[2]) * dz) / d;
        assert!(out > 0.0, "({dx}, {dz}): {n:?}");
        let len = n.iter().map(|c| c * c).sum::<f32>();
        assert!((len - 1.0).abs() < 1e-5);
    }
    let far = surface_normal(&flat, [0.0, 0.0], 1_000_000.0, 0.0);
    assert!((tilt_deg(far) - 8.93).abs() < 0.01, "{}", tilt_deg(far));

    // A plane rising east at 10 %: the slope and the drop add, along x only.
    let ramp = flat_grid(|x, _| 0.1 * x);
    let at = surface_normal(&ramp, [0.0, 0.0], 0.0, 0.0);
    assert!(
        (at[0] / at[1] + 0.1).abs() < 1e-4 && at[2].abs() < 1e-6,
        "{at:?}"
    );
    let x = 60_000.0;
    let n = surface_normal(&ramp, [0.0, 0.0], x, 0.0);
    let want = -0.1 + x / r;
    assert!(
        (f64::from(n[0] / n[1]) - want).abs() < 1e-4,
        "{n:?} vs {want}"
    );
    // In the apron the step is an apron texel; the same plane gives the same slope.
    let n = surface_normal(&ramp, [0.0, 0.0], 400_000.0, 0.0);
    let want = -0.1 + 400_000.0 / r;
    assert!(
        (f64::from(n[0] / n[1]) - want).abs() < 1e-4,
        "{n:?} vs {want}"
    );
}

#[test]
fn a_river_s_dry_banks_are_not_water_on_a_field() {
    // St. Peter's and the Colosseum lost their pads 900 m from the Tiber (2026-12-10 probe): a
    // river carries its ribbon on the dry texels either side of it, so the water draws its edge
    // between them. `field_wet` reads that edge, not the texels.
    let n = 33usize;
    let banked = |offset: f32| {
        let mut f = crate::region::grid::Field::dry(
            n as u32,
            crate::region::REGION_SIZE_M,
            vec![500.0; n * n],
            vec![[0; 4]; n * n],
        );
        // Every texel 'offset' m off the centreline of a river 40 m wide.
        f.river_mut().fill(crate::region::grid::encode_river(
            20.0 - offset,
            0.5,
            0.0,
            offset,
        ));
        f
    };
    let step = (crate::region::REGION_SIZE_M / (n - 1) as f64) as f32;
    let p = bevy_math::DVec2::new(1234.0, -567.0);
    assert!(!drawn::field_wet(&banked(2.0 * step), p));
    assert!(drawn::field_wet(&banked(5.0), p));
    // Standing water over the ground is water; dry land is not.
    let mut lake = banked(0.0);
    lake.river_mut().fill(crate::region::grid::RIVER_NONE);
    assert!(!drawn::field_wet(&lake, p));
    lake.water_level_m_mut().fill(510.0);
    assert!(drawn::field_wet(&lake, p));
}

/// `plainly_dry` never contradicts the full reading, on a lake's sloping shore with a river
/// running into it, and it settles most of the dry ground.
#[test]
fn plainly_dry_ground_reads_dry_in_full() {
    use super::swash::{SWASH_MAX_AMPLITUDE_M, swash_crest_m};
    use crate::hydrology::params::RIBBON_NONE_M;
    use crate::region::grid::encode_river;
    const L: f32 = 100.0;
    let mut grid = test_grid();
    let half = 1.5 * grid.inner.spacing_m() as f32;
    for f in [&mut grid.inner, &mut grid.apron] {
        let ground: Vec<f32> = texels_of(f, |x, z| (100.0 + 0.004 * (x + 0.3 * z)) as f32);
        let off_river: Vec<f32> = texels_of(f, |_, z| (z - 4_321.0) as f32);
        for (i, (&h, &off)) in ground.iter().zip(&off_river).enumerate() {
            let river = h > L && off.abs() < half;
            f.elevation_m_mut()[i] = h;
            f.water_level_m_mut()[i] = match (h < L, river) {
                (true, _) => L,
                (_, true) => h + 2.0,
                _ => h - NO_WATER_DROP_M as f32,
            };
            if river {
                f.river_mut()[i] = encode_river(half - off.abs(), 1.0, 0.0, off);
            }
        }
    }
    let (mut dry, mut settled) = (0, 0);
    for k in 0..20_000 {
        let t = f64::from(k);
        // Half of them round the river's mouth, half over the whole inner field.
        let span = if k % 2 == 0 { 3_000.0 } else { REGION_SIZE_M };
        let (x, z) = (
            span * ((t * 0.618_034).fract() - 0.5),
            4_321.0 * f64::from((k + 1) % 2) + span * ((t * 0.754_878).fract() - 0.5),
        );
        let w = blended_water(&grid, x, z);
        let washed = w.thickness_m > -SWASH_MAX_AMPLITUDE_M
            || f64::from(w.ribbon_m) < RIBBON_NONE_M
            || swash_crest_m(&grid, x, z) > 0.0;
        let stands = blended_surface_m(&grid, x, z) > blended_height_m(&grid, x, z) + 0.05;
        assert_eq!(water_stands_over(&grid, x, z, 0.05), stands, "({x}, {z})");
        dry += u32::from(!washed);
        if plainly_dry(&grid, x, z, SWASH_MAX_AMPLITUDE_M) {
            settled += 1;
            assert!(!washed, "({x}, {z}): {w:?}");
        }
    }
    assert!(settled * 10 > dry * 7, "{settled} of {dry}");
}

/// An open-pit mine or sheer pit cut deeper than `NO_WATER_DROP_M` into dry ground stays dry
/// instead of exposing the dry field's `h - NO_WATER_DROP_M` sentinel as phantom water.
#[test]
fn an_open_pit_cut_into_dry_ground_stays_dry() {
    use crate::region::ground_feature::{GroundFeature, GroundShape};
    for shape in [
        GroundShape::Pit {
            yaw_rad: 0.0,
            depth_m: 160.0,
            half_width_m: 1_200.0,
        },
        GroundShape::Cone {
            depth_m: 240.0,
            slope: 0.0,
            extent_m: 1_800.0,
        },
    ] {
        let mut grid = test_grid();
        for f in [&mut grid.inner, &mut grid.apron] {
            f.elevation_m_mut().fill(76.0);
            f.water_level_m_mut().fill(76.0 - NO_WATER_DROP_M as f32);
        }
        grid.inner.ground_features_mut().push(GroundFeature {
            centre: [0.0, 0.0],
            half_span_m: 1_731.0,
            elevation_m: 106.0,
            shape,
        });
        let ground = blended_height_m(&grid, 0.0, 0.0);
        let water = blended_water(&grid, 0.0, 0.0);
        assert!(
            ground < -50.0,
            "{shape:?}: expected deep pit floor, got {ground}"
        );
        assert_eq!(water.thickness_m, -(NO_WATER_DROP_M as f32), "{shape:?}");
        assert!(water.level_m <= ground, "{shape:?}: {water:?}");
        assert_eq!(blended_surface_m(&grid, 0.0, 0.0), ground, "{shape:?}");
        assert!(!water_stands_over(&grid, 0.0, 0.0, 0.0), "{shape:?}");
        assert!(!drawn::drawn_wet(&grid, 0.0, 0.0), "{shape:?}");
    }
}

/// A pit cut into the dry half of a shore cell beside a lake must not fill to the adjacent
/// lake's surface level while the field ground itself is above the lake.
#[test]
fn a_pit_on_a_dry_shore_cell_does_not_flood_from_an_adjacent_lake() {
    use crate::region::ground_feature::{GroundFeature, GroundShape};
    const L: f32 = 100.0;
    let mut grid = test_grid();
    let texel = grid.inner.spacing_m();
    for f in [&mut grid.inner, &mut grid.apron] {
        let elevation_m: Vec<f32> = texels_of(f, |x, _| (100.0 + 0.05 * x) as f32);
        f.elevation_m_mut().copy_from_slice(&elevation_m);
        let water_level_m: Vec<f32> = f
            .elevation_m()
            .iter()
            .map(|&h| if h < L { L } else { h - NO_WATER_DROP_M as f32 })
            .collect();
        f.water_level_m_mut().copy_from_slice(&water_level_m);
    }
    let pit_x = (0.4 * texel) as f32;
    grid.inner.ground_features_mut().push(GroundFeature {
        centre: [pit_x, 0.0],
        half_span_m: 30.0,
        elevation_m: 106.0,
        shape: GroundShape::Pit {
            yaw_rad: 0.0,
            depth_m: 66.0,
            half_width_m: 30.0,
        },
    });
    let pit_ground = blended_height_m(&grid, f64::from(pit_x), 0.0);
    let pit_water = blended_water(&grid, f64::from(pit_x), 0.0);
    assert!(pit_ground < 50.0, "got {pit_ground}");
    assert!(pit_water.thickness_m <= 0.0, "{pit_water:?}");
    assert!(pit_water.level_m <= pit_ground, "{pit_water:?}");
    assert_eq!(blended_surface_m(&grid, f64::from(pit_x), 0.0), pit_ground);

    let lake_x = -0.4 * texel;
    let lake_water = blended_water(&grid, lake_x, 0.0);
    assert_eq!(lake_water.level_m, L);
    assert!(lake_water.thickness_m > 0.0, "{lake_water:?}");
}

/// Wet gorge cuts keep their explicit `GorgeWater` surface, and raised island knobs stay dry
/// where they emerge above sea level.
#[test]
fn wet_gorge_cuts_and_raised_islands_keep_their_water_and_land() {
    use crate::region::ground_feature::GroundFeature;
    let mut gorge_grid = test_grid();
    for f in [&mut gorge_grid.inner, &mut gorge_grid.apron] {
        f.elevation_m_mut().fill(500.0);
        f.water_level_m_mut().fill(500.0 - NO_WATER_DROP_M as f32);
    }
    gorge_grid
        .inner
        .ground_features_mut()
        .push(GroundFeature::gorge(
            [-500.0, 0.0],
            [500.0, 0.0],
            [200.0, 200.0],
            40.0,
        ));
    gorge_grid
        .inner
        .ground_features_mut()
        .push(GroundFeature::gorge_water(
            [-500.0, 0.0],
            [500.0, 0.0],
            [210.0, 210.0],
            40.0,
        ));
    let w = blended_water(&gorge_grid, 0.0, 0.0);
    assert_eq!(w.level_m, 210.0);
    assert_eq!(w.thickness_m, 10.0);
    assert!(drawn::drawn_wet(&gorge_grid, 0.0, 0.0));

    let mut island_grid = test_grid();
    for f in [&mut island_grid.inner, &mut island_grid.apron] {
        f.elevation_m_mut().fill(-20.0);
        f.water_level_m_mut().fill(0.0);
    }
    island_grid
        .inner
        .ground_features_mut()
        .push(GroundFeature::knob([0.0, 0.0], 200.0, 50.0));
    let peak = blended_height_m(&island_grid, 0.0, 0.0);
    let peak_water = blended_water(&island_grid, 0.0, 0.0);
    assert_eq!(peak, 50.0);
    assert_eq!(peak_water.thickness_m, -50.0);
    assert!(!drawn::drawn_wet(&island_grid, 0.0, 0.0));
}

/// A wreck's `Bank` bed carved under sea level in a coastal shore cell or steep coastal cliff
/// stays under the sea (e.g. Christ of the Abyss off Portofino's cliff, where `water_level_m` is
/// `0.0` even over `+100.9 m` cliff texels), while a dry `Pit` cut on that same cliff stays dry.
#[test]
fn a_coastal_wreck_bank_in_a_shore_cell_stays_under_sea_water() {
    use crate::region::ground_feature::{GroundFeature, GroundShape};
    let mut shore_grid = test_grid();
    let texel = shore_grid.inner.spacing_m();
    for f in [&mut shore_grid.inner, &mut shore_grid.apron] {
        let elevation_m: Vec<f32> = texels_of(f, |x, _| (0.4 * x) as f32);
        f.elevation_m_mut().copy_from_slice(&elevation_m);
        let water_level_m: Vec<f32> = f
            .elevation_m()
            .iter()
            .map(|&h| {
                if h <= 0.0 {
                    0.0
                } else {
                    h - NO_WATER_DROP_M as f32
                }
            })
            .collect();
        f.water_level_m_mut().copy_from_slice(&water_level_m);
    }
    let bank_x = (0.4 * texel) as f32;
    let bank = GroundFeature {
        centre: [bank_x, 0.0],
        half_span_m: 15.0,
        elevation_m: -17.0,
        shape: GroundShape::Bank {
            yaw_rad: 0.0,
            shoulder_m: 30.0,
            half_width_m: 15.0,
        },
    };
    shore_grid.inner.ground_features_mut().push(bank);
    let bed = blended_height_m(&shore_grid, f64::from(bank_x), 0.0);
    let w = blended_water(&shore_grid, f64::from(bank_x), 0.0);
    assert_eq!(bed, -17.0);
    assert_eq!(w.level_m, 0.0);
    assert_eq!(w.thickness_m, 17.0);
    assert!(drawn::drawn_wet(&shore_grid, f64::from(bank_x), 0.0));

    let mut cliff_bank_grid = test_grid();
    for f in [&mut cliff_bank_grid.inner, &mut cliff_bank_grid.apron] {
        f.elevation_m_mut().fill(100.9);
        f.water_level_m_mut().fill(0.0);
    }
    cliff_bank_grid.inner.ground_features_mut().push(bank);
    let cliff_w = blended_water(&cliff_bank_grid, f64::from(bank_x), 0.0);
    assert_eq!(cliff_w.level_m, 0.0);
    assert_eq!(cliff_w.thickness_m, 17.0);
    assert!(drawn::drawn_wet(&cliff_bank_grid, f64::from(bank_x), 0.0));

    let mut cliff_pit_grid = test_grid();
    for f in [&mut cliff_pit_grid.inner, &mut cliff_pit_grid.apron] {
        f.elevation_m_mut().fill(100.9);
        f.water_level_m_mut().fill(0.0);
    }
    cliff_pit_grid
        .inner
        .ground_features_mut()
        .push(GroundFeature {
            centre: [0.0, 0.0],
            half_span_m: 1_731.0,
            elevation_m: 106.0,
            shape: GroundShape::Pit {
                yaw_rad: 0.0,
                depth_m: 160.0,
                half_width_m: 1_200.0,
            },
        });
    let pit_w = blended_water(&cliff_pit_grid, 0.0, 0.0);
    assert!(pit_w.thickness_m <= 0.0, "{pit_w:?}");
    assert!(!drawn::drawn_wet(&cliff_pit_grid, 0.0, 0.0));
}
