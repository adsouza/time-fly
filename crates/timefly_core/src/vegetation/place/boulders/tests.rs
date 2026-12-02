use bevy_math::DVec3;

use super::*;
use crate::deep_time::YearsBp;
use crate::geo::RenderDir;
use crate::terrain::select_patches;
use crate::vegetation::continent::Continent;
use crate::vegetation::kinds::SizeClass;
use crate::vegetation::lattice::{TileRect, lattice_cells};
use crate::vegetation::place::tests::{field_of, grid_with, in_drawn_water, tile};
use crate::vegetation::place::{Plant, PlantField, place_tile};
use crate::worldgen::biome::BiomeClass;
use crate::worldgen::frame::RegionFrame;
use crate::worldgen::generate::RegionGrid;
use crate::worldgen::generate::ecology::ecology_pass;
use crate::worldgen::generate::water::{Boulder, encode_river};
use crate::worldgen::testkit::dir;

const B: SizeClass = SizeClass::Boulder;

/// The boulders of the `n × n` boulder tiles from local `(x0, z0)`.
fn boulders_in(field: &PlantField, x0: f64, z0: f64, n: usize) -> Vec<Plant> {
    let s = super::super::class_tile_m(B);
    let mut out = Vec::new();
    for i in 0..n {
        for j in 0..n {
            out.extend(place_tile(
                field,
                B,
                tile(x0 + s * i as f64, z0 + s * j as f64, B),
            ));
        }
    }
    out
}

/// An Alpine region whose ground is flat 2,000 m for `x < 0` (a meadow) and climbs at 0.7 from
/// `x = 0` to 6 km (scree), its ecology bytes from the real ecology pass (Task 3: roughness from
/// the biome's rock exposure and the texel slope).
fn alpine_slope_grid(biome: BiomeClass) -> RegionGrid {
    let h = |x: f64, _z: f64| (2_000.0 + 0.7 * x.clamp(0.0, 6_000.0)) as f32;
    let mut g = grid_with(
        dir(46.5, 8.0),
        YearsBp(0.0),
        biome,
        Continent::Eurasia,
        0,
        h,
    );
    for f in [&mut g.inner, &mut g.apron] {
        ecology_pass(f);
    }
    g
}

/// Boulders per hectare over `n × n` tiles.
fn per_ha(field: &PlantField, x0: f64, z0: f64, n: usize) -> f64 {
    let s = super::super::class_tile_m(B);
    boulders_in(field, x0, z0, n).len() as f64 / ((n as f64 * s).powi(2) / 1e4)
}

/// The brief's rule, `40 × roughness²`: a scree slope (Alpine, slope 0.7, roughness about 0.61)
/// holds about 15 boulders per hectare; a flat Alpine meadow (roughness 0.21, its biome's rock
/// alone) a few, and a flat temperate meadow (no exposed rock) none.
#[test]
fn scree_slopes_get_boulders_and_meadows_do_not() {
    let alpine = alpine_slope_grid(BiomeClass::Alpine);
    let f = field_of(&alpine);
    let scree = per_ha(&f, 2_000.0, -512.0, 6);
    let meadow = per_ha(&f, -4_000.0, -512.0, 6);
    let temperate = alpine_slope_grid(BiomeClass::TemperateBroadleaf);
    let tf = field_of(&temperate);
    let lowland = per_ha(&tf, -4_000.0, -512.0, 6);
    let temperate_scree = per_ha(&tf, 2_000.0, -512.0, 6);
    println!(
        "boulders per ha: alpine scree {scree:.1}, alpine meadow {meadow:.1}, temperate meadow \
         {lowland:.1}, temperate scree {temperate_scree:.1}"
    );
    assert!((11.0..19.0).contains(&scree), "{scree}");
    assert!(meadow < 0.15 * scree, "{meadow} vs {scree}");
    assert_eq!(lowland, 0.0);
    // A steep forest slope sheds boulders too (roughness 0.4 from the slope alone: 6.4/ha).
    assert!((4.0..9.0).contains(&temperate_scree), "{temperate_scree}");
}

/// Mean nearest-neighbour distance (m) of points in the plane.
fn mean_nearest_m(points: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for (i, a) in points.iter().enumerate() {
        let nearest = points
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
            .fold(f64::INFINITY, f64::min);
        sum += nearest;
    }
    sum / points.len() as f64
}

/// The mid-size boulders come in clusters: the large boulders' (0.8 m and over) mean
/// nearest-neighbour distance is well below a uniform scatter's of the same density over the
/// same square.
#[test]
fn boulders_cluster() {
    let g = grid_with(
        dir(32.0, -112.5),
        YearsBp(0.0),
        BiomeClass::HotDesert,
        Continent::Americas,
        255,
        |_, _| 700.0,
    );
    let f = field_of(&g);
    let (x0, z0, n) = (1_024.0, -2_048.0, 8);
    let side = n as f64 * super::super::class_tile_m(B);
    let all = boulders_in(&f, x0, z0, n);
    let large: Vec<[f64; 2]> = all
        .iter()
        .filter(|p| p.height_m >= 0.8)
        .map(|p| [p.local_m.x, p.local_m.z])
        .collect();
    // A uniform scatter of as many points over the square, from a hash.
    // SplitMix64's finaliser.
    let unit = |k: u64| {
        let mut z = k.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    };
    let uniform: Vec<[f64; 2]> = (0..large.len() as u64)
        .map(|k| [x0 + side * unit(2 * k), z0 + side * unit(2 * k + 1)])
        .collect();
    let (clustered, scattered) = (mean_nearest_m(&large), mean_nearest_m(&uniform));
    println!(
        "{} boulders, {} of 0.8 m and over: mean nearest {clustered:.1} m, uniform \
         {scattered:.1} m",
        all.len(),
        large.len()
    );
    assert!(large.len() > 500, "{}", large.len());
    assert!(clustered < 0.6 * scattered, "{clustered} vs {scattered}");
    // The mid-size boulders alone, against a uniform scatter of their own density.
    let mid: Vec<[f64; 2]> = all
        .iter()
        .filter(|p| BoulderSize::of(p.height_m) == BoulderSize::Mid)
        .map(|p| [p.local_m.x, p.local_m.z])
        .collect();
    let uniform_mid: Vec<[f64; 2]> = (0..mid.len() as u64)
        .map(|k| [x0 + side * unit(2 * k + 7), z0 + side * unit(2 * k + 8)])
        .collect();
    let (m, u) = (mean_nearest_m(&mid), mean_nearest_m(&uniform_mid));
    println!(
        "{} mid-size: mean nearest {m:.1} m, uniform {u:.1} m",
        mid.len()
    );
    assert!(m < 0.4 * u, "{m} vs {u}");
}

/// The size classes split the boulders 70 / 25 / 5, and the count follows `40 × roughness²`
/// (here roughness 1: 40 per hectare, give or take the face's cells crowding and the Poisson
/// spread).
#[test]
fn boulder_sizes_split_by_class() {
    let g = grid_with(
        dir(32.0, -112.5),
        YearsBp(0.0),
        BiomeClass::HotDesert,
        Continent::Americas,
        255,
        |_, _| 700.0,
    );
    let f = field_of(&g);
    let n = 8;
    let all = boulders_in(&f, -3_072.0, 4_096.0, n);
    let area_ha = (n as f64 * super::super::class_tile_m(B)).powi(2) / 1e4;
    let share = |size: BoulderSize| {
        all.iter()
            .filter(|p| BoulderSize::of(p.height_m) == size)
            .count() as f64
            / all.len() as f64
    };
    let (small, mid, large) = (
        share(BoulderSize::Small),
        share(BoulderSize::Mid),
        share(BoulderSize::Large),
    );
    let density = all.len() as f64 / area_ha;
    println!("{density:.1}/ha: small {small:.3}, mid {mid:.3}, large {large:.3}");
    assert!((density - 40.0).abs() < 3.0, "{density}");
    assert!((small - 0.70).abs() < 0.04, "{small}");
    assert!((mid - 0.25).abs() < 0.04, "{mid}");
    assert!((large - 0.05).abs() < 0.015, "{large}");
    for p in &all {
        assert!((0.3..=2.5).contains(&p.height_m), "{p:?}");
        assert_eq!(p.kind, crate::vegetation::kinds::PlantKind::Boulder);
    }
}

/// A cluster is a function of lattice cells, never of tiles: sixteen tiles and the one tile
/// covering them place the same boulders, and some clusters have members on both sides of the
/// tiles' shared edges. Stepped a few cells at a time, a tile places the same boulders too.
#[test]
fn a_cluster_across_a_tile_edge_is_the_same_from_either_tile() {
    let g = grid_with(
        dir(32.0, -112.5),
        YearsBp(0.0),
        BiomeClass::HotDesert,
        Continent::Americas,
        255,
        |_, _| 700.0,
    );
    let f = field_of(&g);
    let s = super::super::class_tile_m(B);
    let (x0, z0) = (-512.0, 256.0);
    let key = |p: &Plant| (p.seed, p.local_m.x.to_bits(), p.local_m.z.to_bits());
    let mut quarters: Vec<Plant> = Vec::new();
    let mut tile_of = std::collections::HashMap::new();
    for q in 0..16 {
        let t = tile(x0 + s * f64::from(q % 4), z0 + s * f64::from(q / 4), B);
        let placed = place_tile(&f, B, t);
        // Stepped, the same.
        let mut placer = super::super::TilePlacer::new(&f, B, t);
        while !placer.step(&f, 5) {}
        assert_eq!(placer.finish(), placed);
        for p in &placed {
            tile_of.insert(p.seed, q);
        }
        quarters.extend(placed);
    }
    let whole = place_tile(
        &f,
        B,
        TileRect {
            min_m: [x0, z0],
            size_m: 4.0 * s,
        },
    );
    let mut a: Vec<_> = quarters.iter().map(key).collect();
    let mut b: Vec<_> = whole.iter().map(key).collect();
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
    assert_eq!(quarters.len(), whole.len());
    // Mid-size boulders in two tiles that are neighbours on the lattice: one cluster across an
    // edge.
    let mids: Vec<&Plant> = quarters
        .iter()
        .filter(|p| BoulderSize::of(p.height_m) == BoulderSize::Mid)
        .collect();
    let across = mids
        .iter()
        .filter(|p| {
            mids.iter().any(|q| {
                tile_of[&p.seed] != tile_of[&q.seed]
                    && (p.local_m.x - q.local_m.x).hypot(p.local_m.z - q.local_m.z) < 7.5
            })
        })
        .count();
    println!(
        "{} boulders, {} mid-size, {across} beside a cluster mate in another tile",
        whole.len(),
        mids.len()
    );
    assert!(across >= 4, "{across}: no cluster across a tile edge");
}

/// The LOD ceilings and reaches: LOD 2 for every boulder (0.13 m of drop at most), LOD 4 from
/// 0.38 m (0.38 m), LOD 6 from 0.98 m (0.98 m); the reach is the ceiling's morph start less the
/// radius. The tolerances step only at odd LODs, so the ceiling is even.
#[test]
fn boulder_lod_ceilings_follow_the_seat_tolerance() {
    let s = LodSettings::region();
    let tol: Vec<f32> = (0..=7).map(seat_tolerance_m).collect();
    println!("seat tolerance by LOD: {tol:?}");
    assert_eq!(tol[0], 0.0);
    for (a, b) in [(1, 2), (3, 4), (5, 6)] {
        assert!((tol[a] - tol[b]).abs() < 1e-6, "{tol:?}");
    }
    assert!(
        (tol[2] - 0.13).abs() < 1e-5 && (tol[4] - 0.38).abs() < 1e-5,
        "{tol:?}"
    );
    assert!((tol[6] - 0.98).abs() < 1e-5, "{tol:?}");
    assert_eq!(boulder_lod_ceiling(0.3), 2);
    assert_eq!(boulder_lod_ceiling(0.37), 2);
    assert_eq!(boulder_lod_ceiling(0.39), 4);
    assert_eq!(boulder_lod_ceiling(0.97), 4);
    assert_eq!(boulder_lod_ceiling(0.99), 6);
    assert_eq!(boulder_lod_ceiling(2.5), 6);
    assert_eq!(boulder_lod_radius_m(4), tol[4] / BOULDER_SEAT_SHARE);
    for r in [0.3f32, 0.8, 1.6, 2.5] {
        let reach = boulder_reach_m(&s, r);
        println!(
            "radius {r} m: LOD {}, reach {reach:.1} m",
            boulder_lod_ceiling(r)
        );
        assert_eq!(reach, s.morph_range_m(boulder_lod_ceiling(r))[0] - r);
    }
}

/// Every boulder is set into the ground at every LOD it may be drawn on (up to its ceiling): its
/// bottom at least its embedding (a fifth of its height) under each one's drawn ground at its
/// centre, on rough hills; and at LOD 0 it sits at most a radius deeper than seated on LOD 0
/// alone.
#[test]
fn boulders_seat_under_every_lod_that_draws_them() {
    let hills = |x: f64, z: f64| {
        (900.0 + 250.0 * (x / 2_000.0).sin() * (z / 2_600.0).cos() + 0.02 * x) as f32
    };
    let g = grid_with(
        dir(46.5, 8.0),
        YearsBp(0.0),
        BiomeClass::Alpine,
        Continent::Eurasia,
        255,
        hills,
    );
    let f = field_of(&g);
    let s = f.settings;
    let all = boulders_in(&f, 1_000.0, -3_000.0, 4);
    let mut deeper = [0.0f32; 3];
    let mut n = 0;
    for p in &all {
        let (x, z, r) = (p.local_m.x, p.local_m.z, p.height_m);
        let bottom = p.local_m.y as f32 - r;
        let embed = BOULDER_FIELD_EMBED * 2.0 * r;
        let ceiling = boulder_lod_ceiling(r);
        for lod in 0..=ceiling {
            let ground = drawn_ground_m(&g, &s, x, z, lod);
            assert!(
                bottom <= ground - embed + 1e-3,
                "LOD {lod}: {p:?} bottom {bottom} vs ground {ground}"
            );
        }
        // Against seating on LOD 0's footprint alone (the rapids rocks' rule).
        let lod0 = footprint_points(x, z, f64::from(r))
            .iter()
            .map(|&(px, pz)| drawn_ground_m(&g, &s, px, pz, 0))
            .fold(f32::INFINITY, f32::min)
            - embed;
        let extra = lod0 - bottom;
        assert!(
            extra >= -1e-4 && extra <= BOULDER_SEAT_SHARE * r + 1e-4,
            "{p:?}: {extra}"
        );
        let k = (ceiling / 2 - 1) as usize;
        deeper[k] = deeper[k].max(extra);
        n += 1;
    }
    println!("{n} boulders; deepest extra seating by ceiling LOD 2/4/6: {deeper:?}");
    assert!(n > 300, "{n}");
    // Not vacuous: the coarser LODs do pull boulders down.
    assert!(deeper[0] > 0.03 && deeper[1] > 0.1, "{deeper:?}");
}

fn footprint_points(x: f64, z: f64, r: f64) -> Vec<(f64, f64)> {
    let mut v = vec![(x, z)];
    for k in 0..8 {
        let a = std::f64::consts::TAU * f64::from(k) / 8.0;
        v.push((x + r * a.cos(), z + r * a.sin()));
    }
    v
}

/// The reach agrees with the terrain's real patch selection: for cameras at 2, 20, 150 and 400 m
/// above the ground, every boulder nearer (in the terrain's distance metric) than its reach lies
/// in a patch no coarser than its ceiling LOD, and not yet morphing there.
#[test]
fn boulders_within_reach_lie_on_their_lods() {
    let s = LodSettings::region();
    let ground = 900.0;
    let mut checked = [0usize; 3];
    for (k, agl) in [2.0, 20.0, 150.0, 400.0].into_iter().enumerate() {
        let camera = DVec3::new(37.3 + 11.0 * k as f64, ground + agl, -18.1);
        let patches = select_patches(camera, ground, &s);
        for i in 0..4_000u32 {
            let a = f64::from(i) * 2.399_963;
            let d = 1.5 * f64::from(i).sqrt() * (1.0 + k as f64);
            let (x, z) = (camera.x + d * a.cos(), camera.z + d * a.sin());
            // Radii over the whole range, the small ones (few of them reach LOD 2 only) dense.
            let r = 0.3 + 2.2 * (f64::from(i % 97) / 96.0).powi(3) as f32;
            let metric = (x - camera.x).hypot(z - camera.z).hypot(agl);
            if metric >= f64::from(boulder_reach_m(&s, r)) {
                continue;
            }
            let p = patches
                .iter()
                .find(|p| {
                    x >= p.origin_m[0]
                        && x < p.origin_m[0] + p.size_m
                        && z >= p.origin_m[1]
                        && z < p.origin_m[1] + p.size_m
                })
                .expect("a patch holds the point");
            let ceiling = boulder_lod_ceiling(r);
            assert!(
                p.lod <= ceiling,
                "radius {r} at {metric:.1} m: LOD {} > {ceiling}",
                p.lod
            );
            if p.lod == ceiling {
                assert!(metric + f64::from(r) <= f64::from(p.morph_range_m[0]) + 1e-3);
            }
            checked[(ceiling / 2 - 1) as usize] += 1;
        }
    }
    println!("points checked by ceiling LOD 2/4/6: {checked:?}");
    assert!(checked.iter().all(|&c| c > 300), "{checked:?}");
}

/// The rapids rule is engaged in `field_boulders_never_overlap_rapids_boulders`' fixture: some
/// cells by the river would grow a dry boulder over a rapids rock and are turned away.
#[test]
fn the_rapids_rule_bites_by_the_river() {
    let g = rapids_grid();
    let f = field_of(&g);
    let s = super::super::class_tile_m(B);
    let (mut turned, mut wet) = (0, 0);
    for k in 0..10 {
        for dx in [-1.0, 0.0] {
            let t = TileRect {
                min_m: [-10_000.0 + dx * s, f64::from(k) * s],
                size_m: s,
            };
            let rapids = rapids_near(&f, t);
            assert!(!rapids.is_empty());
            for cell in lattice_cells(&f.basis, t, B.cell_m()) {
                let d = decide_boulder(&f, &cell, &rapids, false);
                turned += usize::from(d.near_rapids);
                wet += usize::from(d.in_water);
                // Without the rocks, the same cell would grow.
                if d.near_rapids {
                    assert!(decide_boulder(&f, &cell, &[], false).plant.is_some());
                }
            }
        }
    }
    println!("{turned} boulders turned away by rapids rocks, {wet} by drawn water");
    assert!(turned > 10 && wet > 10, "{turned}, {wet}");
    // A tile far from the river lists no rocks.
    assert!(rapids_near(&f, tile(5_000.0, 0.0, B)).is_empty());
}

/// Two regions 100 km apart over uniform rough desert: their shared square holds the same
/// boulders (seed, radius, yaw, and place through their direction), clusters included.
#[test]
fn overlapping_regions_place_the_same_boulders() {
    let a = dir(32.0, -112.5);
    let frame = RegionFrame { center: a };
    let b = frame.local_to_dir(100_000.0, 0.0);
    let grid = |centre| {
        grid_with(
            centre,
            YearsBp(0.0),
            BiomeClass::HotDesert,
            Continent::Americas,
            200,
            |_, _| 700.0,
        )
    };
    let (ga, gb) = (grid(a), grid(b));
    let (fa, fb) = (field_of(&ga), field_of(&gb));
    let t = TileRect {
        min_m: [48_000.0, -1_000.0],
        size_m: 256.0,
    };
    let in_a = place_tile(&fa, B, t);
    // Region B over a square covering A's.
    let corners = [(0.0, 0.0), (256.0, 0.0), (0.0, 256.0), (256.0, 256.0)].map(|(dx, dz)| {
        let d = fa.basis.local_to_dir(t.min_m[0] + dx, t.min_m[1] + dz);
        fb.basis.dir_to_local(d).unwrap()
    });
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for c in corners {
        lo = [lo[0].min(c.0), lo[1].min(c.1)];
        hi = [hi[0].max(c.0), hi[1].max(c.1)];
    }
    let in_b: std::collections::HashMap<u32, Plant> = place_tile(
        &fb,
        B,
        TileRect {
            min_m: [lo[0] - 10.0, lo[1] - 10.0],
            size_m: (hi[0] - lo[0]).max(hi[1] - lo[1]) + 20.0,
        },
    )
    .into_iter()
    .map(|p| (p.seed, p))
    .collect();
    let mids = in_a
        .iter()
        .filter(|p| BoulderSize::of(p.height_m) == BoulderSize::Mid)
        .count();
    for pa in &in_a {
        let pb = in_b
            .get(&pa.seed)
            .unwrap_or_else(|| panic!("{pa:?} not in B"));
        assert_eq!(
            (pa.height_m, pa.yaw, pa.kind),
            (pb.height_m, pb.yaw, pb.kind)
        );
        let d = fa.basis.local_to_dir(pa.local_m.x, pa.local_m.z);
        let (x, z) = fb.basis.dir_to_local(d).unwrap();
        assert!(
            (x - pb.local_m.x).hypot(z - pb.local_m.z) < 1e-6,
            "{pa:?} vs {pb:?}"
        );
    }
    println!("{} boulders alike, {mids} mid-size", in_a.len());
    assert!(in_a.len() > 50 && mids > 10, "{} / {mids}", in_a.len());
}

/// A rough hot desert with a 40 m river along `x = −10 km` (a sub-texel ribbon, as in
/// `water_grid`), and big rapids rocks standing in it a metre in from either bank every 12 m
/// for 1.2 km.
fn rapids_grid() -> RegionGrid {
    let river_x = -10_000.0;
    let hw = 20.0;
    let mut g = grid_with(
        dir(32.0, -112.5),
        YearsBp(0.0),
        BiomeClass::HotDesert,
        Continent::Americas,
        255,
        |x, z| (700.0 + 0.002 * x + 0.001 * z) as f32,
    );
    for f in [&mut g.inner, &mut g.apron] {
        for row in 0..f.res() {
            for col in 0..f.res() {
                let i = (row * f.res() + col) as usize;
                let (x, _) = f.local_of(row, col);
                let offset = x - river_x;
                if offset.abs() <= hw + 2.0 * f.spacing_m() {
                    f.river_mut()[i] =
                        encode_river((hw - offset.abs()) as f32, 0.0, 0.4, offset as f32);
                    f.water_level_m_mut()[i] = f.elevation_m()[i] + 0.5;
                }
            }
        }
    }
    let basis = g.spec.frame().basis();
    for k in 0..100u32 {
        for side in [-1.0, 1.0] {
            let (x, z) = (river_x + side * (hw - 1.0), 12.0 * f64::from(k));
            g.boulders.push(Boulder {
                dir: basis.local_to_dir(x, z).0,
                base_m: 699.0,
                radius_m: 4.0 + (k % 3) as f32,
                seed: k * 2 + u32::from(side > 0.0),
                wet: 0.3,
                level_m: 700.0,
                flow_mps: [0.0, 0.4],
                collar: true,
                wake_radii: 2.0,
            });
        }
    }
    g
}

/// No field boulder overlaps a rapids boulder (their footprints, centre distance against the
/// radii summed), and no field boulder stands in drawn water; the rule is engaged: the rapids
/// turn some boulders away that the water rule alone would keep.
#[test]
fn field_boulders_never_overlap_rapids_boulders() {
    let g = rapids_grid();
    let f = field_of(&g);
    let basis = g.spec.frame().basis();
    let rapids: Vec<(f64, f64, f64)> = g
        .boulders
        .iter()
        .map(|b| {
            let (x, z) = basis.dir_to_local(RenderDir(b.dir)).unwrap();
            (x, z, f64::from(b.radius_m))
        })
        .collect();
    let s = super::super::class_tile_m(B);
    let mut field = Vec::new();
    for k in 0..10 {
        for dx in [-1.0, 0.0] {
            field.extend(place_tile(
                &f,
                B,
                TileRect {
                    min_m: [-10_000.0 + dx * s, f64::from(k) * s],
                    size_m: s,
                },
            ));
        }
    }
    let mut overlaps = 0;
    for p in &field {
        let r = f64::from(p.height_m);
        for k in 0..16 {
            let a = std::f64::consts::TAU * f64::from(k) / 16.0;
            let (px, pz) = (p.local_m.x + r * a.cos(), p.local_m.z + r * a.sin());
            assert!(!in_drawn_water(&g, px, pz), "{p:?} reaches drawn water");
        }
        for &(x, z, rr) in &rapids {
            if (p.local_m.x - x).hypot(p.local_m.z - z) < r + rr {
                overlaps += 1;
            }
        }
    }
    println!(
        "{} field boulders by the river, {overlaps} overlapping rapids rocks",
        field.len()
    );
    assert!(field.len() > 200, "{}", field.len());
    assert_eq!(overlaps, 0);
}

/// The density rule: `40 × roughness²`, clamped to the byte's range, none for NaN; the class's
/// mix gives its ceiling.
#[test]
fn boulder_density_is_forty_times_roughness_squared() {
    use crate::vegetation::mix::{boulder_per_ha, plant_mix};
    use crate::worldgen::biome::VegetationEra;
    assert_eq!(boulder_per_ha(1.0), 40.0);
    assert_eq!(boulder_per_ha(0.5), 10.0);
    assert_eq!(boulder_per_ha(0.0), 0.0);
    assert_eq!(boulder_per_ha(1.5), 40.0);
    assert_eq!(boulder_per_ha(-0.2), 0.0);
    assert_eq!(boulder_per_ha(f32::NAN), 0.0);
    let mix = plant_mix(
        VegetationEra::Modern,
        BiomeClass::TemperateRainforest,
        Continent::Eurasia,
        YearsBp(0.0),
        B,
    );
    assert_eq!(mix.per_ha, boulder_per_ha(1.0));
}

#[test]
fn interior_cluster_members_span_three_through_seven() {
    let mut counts = std::collections::BTreeSet::new();
    for seed in 0..512 {
        let count = (-1..=1)
            .flat_map(|x| (-1..=1).map(move |z| [x, z]))
            .filter(|offset| takes(seed, *offset))
            .count();
        counts.insert(count);
    }
    assert_eq!(counts, (3..=7).collect());
}
