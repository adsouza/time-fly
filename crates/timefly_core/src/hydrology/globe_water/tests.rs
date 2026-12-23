use super::*;
use crate::cube::CubeFace;
use crate::geo::EARTH_RADIUS_KM;
use crate::hydrology::{CubeLattice, Lake, LakeKind};
use crate::testkit::{RiverChain, lattice_walk, river_hydro};

/// The fraction along chord `a`→`b` nearest unit `p`, and the angle from `p` to that point
/// (radians, chord approximation), as the shader measures it.
fn segment_distance(p: DVec3, a: DVec3, b: DVec3) -> (f64, f64) {
    let ab = b - a;
    let len2 = ab.length_squared();
    let t = if len2 > 0.0 {
        ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let q = (a + ab * t).normalize();
    (t, (p - q).length())
}

const LAT: CubeLattice = CubeLattice { n: 128 };
const R_M: f64 = EARTH_RADIUS_KM * 1000.0;

fn node(col: u32, row: u32) -> u32 {
    LAT.node(CubeFace::PosX, col, row)
}

/// A trunk east along row 64 from column 40 into the sea at column 61, joined at column 50 by
/// a tributary flowing south down column 50 from row 54, and a creek too small to draw.
fn fixture() -> EraHydrology {
    let trunk = lattice_walk(&LAT, node(40, 64), 0, 20);
    let tributary = lattice_walk(&LAT, node(50, 54), 6, 9);
    let creek = lattice_walk(&LAT, node(70, 30), 0, 5);
    let q = |count: usize, base: f32| (0..count).map(|k| base + 50.0 * k as f32).collect();
    let chains = [
        RiverChain {
            q: q(trunk.len(), 400.0),
            bed: vec![10.0; trunk.len()],
            end: Down::Ocean(node(61, 64)),
            nodes: trunk.clone(),
        },
        RiverChain {
            q: q(tributary.len(), 250.0),
            bed: vec![20.0; tributary.len()],
            end: Down::River(node(50, 64)),
            nodes: tributary,
        },
        RiverChain {
            q: vec![50.0; creek.len()],
            bed: vec![30.0; creek.len()],
            end: Down::Ocean(node(76, 30)),
            nodes: creek,
        },
    ];
    let lake = Lake {
        level_m: 312.0,
        spill_m: 312.0,
        kind: LakeKind::Open,
        inflow_m3s: 0.0,
        evaporation_m3s: 0.0,
        outflow_m3s: 0.0,
        area_km2: 0.0,
        exit: node(90, 90),
        surplus_m3s: 0.0,
    };
    river_hydro(LAT, &chains, vec![lake]).with_lake_nodes(&[(node(90, 90), 0), (node(91, 90), 0)])
}

fn at(col: u32, row: u32) -> RenderDir {
    LAT.dir(node(col, row))
}

/// How near a drawn river runs to a lattice node: meandering moves the line off the lattice by
/// up to about a quarter of a spacing.
fn near_m() -> f64 {
    0.3 * LAT.mean_spacing_m()
}

/// The nearest river segment listed at `dir`: its distance (m) and half width there (m).
fn nearest_river(water: &GlobeWater, dir: RenderDir) -> Option<(f64, f64)> {
    let p = dir.0.normalize();
    water
        .segments_near(dir)
        .map(|(a, b)| {
            let (t, dist) = segment_distance(p, point_dir(a), point_dir(b));
            let half = f64::from(a[3].abs()) * (1.0 - t) + f64::from(b[3].abs()) * t;
            (dist * R_M, half)
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
}

fn river_near(water: &GlobeWater, dir: RenderDir) -> bool {
    nearest_river(water, dir).is_some_and(|(d, _)| d <= near_m())
}

#[test]
fn drawn_rivers_follow_their_nodes_and_leave_small_creeks_out() {
    let hydro = fixture();
    let water = GlobeWater::build(&hydro);
    for col in [41, 45, 50, 55, 60] {
        assert!(river_near(&water, at(col, 64)), "trunk at column {col}");
    }
    for row in [55, 58, 61] {
        assert!(river_near(&water, at(50, row)), "tributary row {row}");
    }
    // The trunk reaches the sea node it drains into.
    assert!(river_near(&water, at(61, 64)));
    // Below the apron's threshold, and away from every channel: nothing.
    assert!(!river_near(&water, at(72, 30)));
    assert!(!river_near(&water, at(45, 67)));
}

#[test]
fn lattice_runs_meander_but_keep_their_ends() {
    let water = GlobeWater::build(&fixture());
    // Off the anchors a straight run of nodes no longer draws a straight line: some points
    // leave the row by a good share of a spacing.
    let row = at(50, 64).0;
    let up = LAT.dir(node(50, 63)).0 - row;
    let off = water
        .points
        .iter()
        .map(|p| (point_dir(*p) - row).dot(up.normalize()).abs() * R_M)
        .fold(0.0_f64, f64::max);
    assert!(off > 0.05 * LAT.mean_spacing_m(), "{off}");
    // The trunk still ends on the sea node.
    let mouth = at(61, 64).0;
    assert!(
        water
            .points
            .iter()
            .any(|p| p[3] < 0.0 && (point_dir(*p) - mouth).length() < 1e-6)
    );
}

#[test]
fn chains_break_at_the_confluence_and_widen_downstream() {
    let hydro = fixture();
    let water = GlobeWater::build(&hydro);
    // Three chains: trunk above the confluence, trunk below it, the tributary.
    let ends = water.points.iter().filter(|p| p[3] < 0.0).count();
    assert_eq!(ends, 3);
    let (_, up) = nearest_river(&water, at(42, 64)).expect("upper trunk");
    let (_, down) = nearest_river(&water, at(58, 64)).expect("lower trunk");
    assert!(down > up, "{down} > {up}");
    let (w, _) = hydraulic_geometry(400.0);
    assert!((up - f64::from(w) * 0.5).abs() < 0.2 * up, "{up} vs {w}");
}

#[test]
fn a_lake_outflow_starts_at_the_lake_exit() {
    // A river rising beside a lake's exit node starts on the lake, through the exit.
    let outflow = lattice_walk(&LAT, node(92, 90), 0, 6);
    let chains = [RiverChain {
        q: vec![900.0; outflow.len()],
        bed: vec![5.0; outflow.len()],
        end: Down::Ocean(node(99, 90)),
        nodes: outflow,
    }];
    let lake = Lake {
        level_m: 312.0,
        spill_m: 312.0,
        kind: LakeKind::Open,
        inflow_m3s: 0.0,
        evaporation_m3s: 0.0,
        outflow_m3s: 900.0,
        area_km2: 0.0,
        exit: node(91, 90),
        surplus_m3s: 0.0,
    };
    // The exit sits on the rim, a node past the footprint.
    let hydro = river_hydro(LAT, &chains, vec![lake]).with_lake_nodes(&[(node(90, 90), 0)]);
    let water = GlobeWater::build(&hydro);
    let shore = at(90, 90).0;
    assert!(
        water
            .points
            .first()
            .is_some_and(|p| (point_dir(*p) - shore).length() < 1e-6),
        "the outflow starts on the lake"
    );
    assert!(river_near(&water, at(91, 90)), "and runs through the exit");
}

#[test]
fn every_segment_is_listed_in_the_buckets_along_it() {
    let water = GlobeWater::build(&fixture());
    assert_eq!(water.bucket_n, bucket_size(LAT.n));
    let buckets = 6 * (water.bucket_n * water.bucket_n) as usize;
    assert_eq!(water.index[buckets] as usize, water.index.len());
    for s in 0..water.points.len() - 1 {
        if water.points[s][3] < 0.0 {
            continue;
        }
        let (a, b) = (point_dir(water.points[s]), point_dir(water.points[s + 1]));
        for t in [0.0, 0.3, 0.5, 0.8, 1.0] {
            let d = RenderDir((a + (b - a) * t).normalize());
            let listed = water
                .segments_near(d)
                .any(|(p, q)| p == water.points[s] && q == water.points[s + 1]);
            assert!(listed, "segment {s} at {t}");
        }
    }
}

#[test]
fn each_run_cap_holds_its_segments_capsules() {
    let water = GlobeWater::build(&fixture());
    let radius_m = crate::geo::EARTH_RADIUS_KM * 1000.0;
    let segments = water.points.len() - 1;
    assert_eq!(water.runs.len(), segments.div_ceil(RIVER_RUN_SEGMENTS));
    let mut checked = 0;
    for (r, cap) in water.runs.iter().enumerate() {
        let centre = point_dir(*cap);
        for (a, b) in water.run_segments(r) {
            let (pa, pb) = (point_dir(a), point_dir(b));
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let q = (pa + (pb - pa) * t).normalize();
                let half = f64::from(a[3].abs()).max(f64::from(b[3].abs()));
                // The chord distance the shader measures, plus the capsule's half width.
                let reach = (q - centre).length() * radius_m + half;
                assert!(
                    reach <= f64::from(cap[3]) + 1e-3,
                    "run {r}: {reach} > {}",
                    cap[3]
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
    // The shader reads the caps after the points.
    let texels = water.point_texels();
    assert_eq!(texels.len(), water.points.len() + water.runs.len());
    assert_eq!(texels[water.run_base() as usize], water.runs[0]);
}

#[test]
fn lake_levels_fill_their_footprint_and_gather_at_the_taps() {
    let hydro = fixture();
    let water = GlobeWater::build(&hydro);
    assert_eq!(water.lake_levels.len(), 6 * 128 * 128);
    assert_eq!(water.lake_levels[node(90, 90) as usize], 312.0);
    assert_eq!(water.lake_levels[node(89, 90) as usize], NO_LAKE_M);
    // Between two footprint nodes and beside them, the gathered taps hold the lake.
    let between = RenderDir((at(90, 90).0 + at(91, 90).0).normalize());
    assert_eq!(water.lake_level_at(&hydro, between), Some(312.0));
    assert_eq!(water.lake_level_at(&hydro, at(20, 20)), None);
    // NO_LAKE_M survives f16.
    assert_eq!(f32::from(half::f16::from_f32(NO_LAKE_M)), NO_LAKE_M);
}

/// A river that forks draws both its arms: the trunk east to its sea, and the side arm south
/// from the fork to its own (2026-12-22: the globe drew only the main arm of every delta).
#[test]
fn a_fork_draws_both_arms() {
    use crate::hydrology::delta::{Arm, Deltas};
    use crate::hydrology::graph::GraphBuild;
    let trunk = lattice_walk(&LAT, node(40, 64), 0, 20);
    let head = node(50, 64);
    let arm = lattice_walk(&LAT, head, 2, 10)[1..].to_vec();
    let mut down = std::collections::BTreeMap::new();
    let sea = |v: u32, side: usize| Down::Ocean(LAT.neighbours(v)[side].unwrap());
    for (line, side) in [(&trunk, 0), (&arm, 2)] {
        for (k, &v) in line.iter().enumerate() {
            let next = line.get(k + 1).map_or(sea(v, side), |&n| Down::River(n));
            down.insert(v, next);
        }
    }
    let q = |v: u32| {
        if arm.contains(&v) {
            400.0
        } else if trunk[11..].contains(&v) {
            600.0
        } else {
            1000.0
        }
    };
    let mut deltas = Deltas::default();
    deltas.forks.insert(
        head,
        vec![Arm {
            to: arm[0],
            share: 0.4,
            flow: 400.0,
            area: 1000.0,
        }],
    );
    let mut build =
        GraphBuild::new(down.keys().copied().collect()).with_deltas(&deltas, q, Down::River);
    while !build
        .step(&LAT, &|v| down[&v], &|v| (q(v), 1000.0, 10.0), &[], 64)
        .0
    {}
    let hydro = EraHydrology::with_rivers(LAT, vec![], build.finish());
    let chains = futures_lite::future::block_on(river_chains(&hydro, &mut ()));
    let has = |chain: &[ChainPoint], v: u32| {
        let p = LAT.dir(v).0.normalize();
        chain.iter().any(|c| (c.0 - p).length() < 1e-6)
    };
    assert_eq!(chains.len(), 2);
    assert!(chains.iter().any(|c| trunk.iter().all(|&v| has(c, v))));
    assert!(
        chains
            .iter()
            .any(|c| has(c, head) && arm.iter().all(|&v| has(c, v)))
    );
}
