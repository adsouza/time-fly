//! The vessel table, routes, the drawn path and motion (M5 plan Task 13, Step 2).

use bevy_math::{DVec2, DVec3};
use proptest::prelude::*;

use super::drawn::{DrawnWater, drawn_water_at, trace};
use super::motion::{phase_m, slot_seed, sway, travel};
use super::routes::{ChainNode, Route, RouteError, river_route, validate_chain};
use super::*;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::hydrology::params::{DEPTH_COEFF, DEPTH_EXP, HYDRO_RECENT_N, WIDTH_COEFF, WIDTH_EXP};
use crate::hydrology::{CubeLattice, Down, HydroGraph, RiverGraph};
use crate::region::grid::encode_river;
use crate::region::grid::{Field, RegionGrid, RegionSpec};
use crate::region::{APRON_SIZE_M, REGION_SIZE_M};

fn indus_boat() -> &'static Vessel {
    shipped_vessels()
        .iter()
        .find(|v| v.id == "harappan-river-boat")
        .expect("the Harappan river boat")
}

const HULL: Hull = Hull {
    length_m: 12.0,
    beam_m: 3.0,
    draft_m: 0.5,
};

/// The discharge (m³/s) whose channel is `w` wide.
fn q_for_width(w: f64) -> f32 {
    (w / WIDTH_COEFF).powf(1.0 / WIDTH_EXP) as f32
}

/// The discharge (m³/s) whose channel is `d` deep.
fn q_for_depth(d: f64) -> f32 {
    (d / DEPTH_COEFF).powf(1.0 / DEPTH_EXP) as f32
}

#[test]
fn the_shipped_table_holds_the_cited_indus_boat() {
    let v = indus_boat();
    assert_eq!(v.culture, "Harappan");
    assert_eq!(v.hull, HULL);
    assert!(v.citations.len() >= 2, "{:?}", v.citations);
    assert!(v.citations.iter().any(|c| c.contains("Mohenjo-daro")));
    assert!(v.citations.iter().any(|c| c.contains("Lothal")));
    let Water::River { river, to, .. } = &v.water else {
        panic!("the Indus boat sails a river");
    };
    assert_eq!(river, "Indus");
    assert_eq!(*to, None, "the reach runs to the mouth");
    // 2600 to 1900 BCE, both ends included: the 2260 BCE slice stop has boats, 2610 BCE (before
    // the Mature Harappan) and 1340 BCE (after the collapse) have none.
    assert!(v.in_era(bce_age(2600.0)) && v.in_era(bce_age(1900.0)));
    assert!(v.in_era(bce_age(2260.0)));
    assert!(!v.in_era(bce_age(2610.0)));
    assert!(!v.in_era(bce_age(1340.0)));
}

#[test]
fn a_vessel_table_refuses_bad_entries() {
    let entry = |patch: &dyn Fn(&mut serde_json::Value)| {
        let mut v: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/culture/maritime.json")).unwrap();
        patch(&mut v["vessels"][0]);
        vessels_from_json(&v.to_string())
    };
    let ty = |patch: &dyn Fn(&mut serde_json::Value)| {
        let mut v: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/culture/maritime.json")).unwrap();
        patch(&mut v["types"][0]);
        vessels_from_json(&v.to_string())
    };
    assert!(entry(&|_| {}).is_ok());
    let refused = |patch: &dyn Fn(&mut serde_json::Value), why: &str| {
        assert_eq!(
            entry(patch),
            Err(VesselsError::Vessel(
                "harappan-river-boat".into(),
                match why {
                    "no citation" => "no citation",
                    "era" => "an era ending before it starts",
                    "range" => "coordinates out of range",
                    "kind" => "water kind",
                    _ => unreachable!(),
                }
            ))
        );
    };
    refused(&|v| v["citations"] = serde_json::json!([]), "no citation");
    refused(
        &|v| v["citations"] = serde_json::json!(["  "]),
        "no citation",
    );
    refused(
        &|v| v["era"] = serde_json::json!(["1900 BCE", "2600 BCE"]),
        "era",
    );
    assert_eq!(
        ty(&|t| t["hull"]["beam_m"] = serde_json::json!(0.0)),
        Err(VesselsError::Type(
            "harappan-river-boat".into(),
            "hull beam"
        ))
    );
    refused(
        &|v| v["water"]["from"] = serde_json::json!([95.0, 68.0]),
        "range",
    );
    refused(&|v| v["water"]["kind"] = serde_json::json!("ocean"), "kind");
    assert!(matches!(
        vessels_from_json("{}"),
        Err(VesselsError::Malformed(_))
    ));
}

#[test]
fn traffic_scales_with_the_route_and_is_never_zero() {
    let v = indus_boat();
    assert_eq!(v.count_on(0.0), 1);
    assert_eq!(v.count_on(100_000.0), v.traffic_per_100km.round() as u32);
    assert_eq!(
        v.count_on(300_000.0),
        (3.0 * v.traffic_per_100km).round() as u32
    );
}

/// A wide, deep channel's node.
fn wide(node: u32) -> ChainNode {
    ChainNode {
        node,
        discharge_m3s: 2_000.0,
        ice: false,
    }
}

/// Nodes `0, 1, 2, …` on a line are neighbours when consecutive.
fn line(a: u32, b: u32) -> bool {
    a.abs_diff(b) == 1
}

#[test]
fn routes_follow_connected_water() {
    let chain: Vec<ChainNode> = (0..6).map(wide).collect();
    assert_eq!(validate_chain(&chain, line, &HULL), Ok(()));
    // A gap: node 3 skipped.
    let gap: Vec<ChainNode> = [0, 1, 2, 4, 5].into_iter().map(wide).collect();
    assert_eq!(
        validate_chain(&gap, line, &HULL),
        Err(RouteError::Gap { from: 2, to: 4 })
    );
    // An ice node.
    let mut ice = chain.clone();
    ice[4].ice = true;
    assert_eq!(
        validate_chain(&ice, line, &HULL),
        Err(RouteError::Ice { node: 4 })
    );
    // Too short to sail.
    assert_eq!(
        validate_chain(&chain[..1], line, &HULL),
        Err(RouteError::Empty)
    );
}

#[test]
fn narrow_or_shallow_reaches_are_rejected() {
    // Width: three beams. A shallow-draft hull, so only the width decides.
    let raft = Hull {
        draft_m: 0.05,
        ..HULL
    };
    let q_w = q_for_width(3.0 * raft.beam_m);
    let with = |q: f32, at: usize| {
        let mut chain: Vec<ChainNode> = (0..5).map(wide).collect();
        chain[at].discharge_m3s = q;
        chain
    };
    assert_eq!(validate_chain(&with(q_w * 1.01, 2), line, &raft), Ok(()));
    assert!(matches!(
        validate_chain(&with(q_w * 0.99, 2), line, &raft),
        Err(RouteError::Narrow { node: 2, width_m }) if width_m < 9.0
    ));
    // Depth: the draft plus 0.3 m. A narrow hull, so only the depth decides.
    let canoe = Hull {
        beam_m: 0.5,
        ..HULL
    };
    let q_d = q_for_depth(canoe.draft_m + 0.3);
    assert_eq!(validate_chain(&with(q_d * 1.01, 3), line, &canoe), Ok(()));
    assert!(matches!(
        validate_chain(&with(q_d * 0.99, 3), line, &canoe),
        Err(RouteError::Shallow { node: 3, depth_m }) if depth_m < 0.8
    ));
    // The first fault downstream is the one reported.
    let mut both = with(q_w * 0.5, 1);
    both[3].ice = true;
    assert!(matches!(
        validate_chain(&both, line, &HULL),
        Err(RouteError::Narrow { node: 1, .. })
    ));
}

/// The production lattice.
fn lattice() -> CubeLattice {
    CubeLattice { n: HYDRO_RECENT_N }
}

/// A river of `len` lattice nodes running south from the node at `(lat, lon)`, each step a
/// lattice neighbour, carrying `q` (m³/s) and ending as `end` says at the node past its last.
/// Returns the graph and the chain's lattice nodes (its end node last).
fn river(lat: f64, lon: f64, len: usize, q: f32, end: fn(u32) -> Down) -> (RiverGraph, Vec<u32>) {
    let l = lattice();
    let mut chain = vec![l.nearest(geo_to_render(latlon_to_geo(lat, lon)))];
    for _ in 0..len {
        let here = *chain.last().unwrap();
        // The neighbour farthest south.
        let next = l
            .neighbours(here)
            .into_iter()
            .flatten()
            .min_by(|a, b| {
                let lat = |n: u32| crate::testkit::latlon(l.dir(n)).0;
                lat(*a).total_cmp(&lat(*b))
            })
            .unwrap();
        chain.push(next);
    }
    let rivers: Vec<u32> = {
        let mut r = chain[..len].to_vec();
        r.sort_unstable();
        r
    };
    let c = chain.clone();
    let graph = RiverGraph::build(
        &l,
        rivers,
        move |v| {
            let k = c.iter().position(|&n| n == v).unwrap();
            if k + 1 < len {
                Down::River(c[k + 1])
            } else {
                end(c[k + 1])
            }
        },
        |_| (q, 1e5, 10.0),
        &[],
    );
    (graph, chain)
}

/// A reach from `(lat, lon)` to the mouth.
fn to_mouth(lat: f64, lon: f64) -> Water {
    Water::River {
        river: "Test".into(),
        from: latlon_to_geo(lat, lon),
        to: None,
    }
}

#[test]
fn indus_delta_arms_reach_the_sea() {
    // The Indus's delta stays one arm (ruling R5: no source gives the creeks' shares), so a
    // route down it is the main channel to the ocean node it enters.
    let (graph, chain) = river(27.7, 68.87, 40, 1_500.0, Down::Ocean);
    let route = river_route(&lattice(), &graph, &to_mouth(27.7, 68.87), &HULL).unwrap();
    assert!(route.ends_at_sea);
    assert_eq!(route.points().len(), chain.len());
    let l = lattice();
    assert!(
        route
            .points()
            .last()
            .unwrap()
            .distance(l.dir(*chain.last().unwrap()).0.normalize())
            < 1e-12
    );
    // 40 lattice steps of 10 to 16 km (some diagonal).
    assert!(
        (300_000.0..800_000.0).contains(&route.length_m()),
        "{}",
        route.length_m()
    );
    // A river that ends in a closed basin or on the ice never reaches the sea.
    let (sink, _) = river(27.7, 68.87, 40, 1_500.0, Down::Sink);
    assert_eq!(
        river_route(&l, &sink, &to_mouth(27.7, 68.87), &HULL),
        Err(RouteError::NotToSea)
    );
    let (ice, chain) = river(27.7, 68.87, 40, 1_500.0, Down::Ice);
    assert_eq!(
        river_route(&l, &ice, &to_mouth(27.7, 68.87), &HULL),
        Err(RouteError::Ice {
            node: *chain.last().unwrap()
        })
    );
}

#[test]
fn a_reach_with_a_downstream_end_stops_there() {
    let (graph, chain) = river(27.7, 68.87, 40, 1_500.0, Down::Ocean);
    let l = latlon_of(chain[20]);
    let reach = Water::River {
        river: "Test".into(),
        from: latlon_to_geo(27.7, 68.87),
        to: Some(latlon_to_geo(l.0, l.1 + 0.05)),
    };
    let route = river_route(&lattice(), &graph, &reach, &HULL).unwrap();
    assert!(!route.ends_at_sea);
    assert_eq!(route.points().len(), 21);
    // An end the river never comes near.
    let far = Water::River {
        river: "Test".into(),
        from: latlon_to_geo(27.7, 68.87),
        to: Some(latlon_to_geo(26.0, 72.0)),
    };
    assert!(matches!(
        river_route(&lattice(), &graph, &far, &HULL),
        Err(RouteError::MissedEnd { .. })
    ));
}

fn latlon_of(node: u32) -> (f64, f64) {
    crate::testkit::latlon(lattice().dir(node))
}

#[test]
fn no_boats_outside_the_era_range_or_on_a_dry_reach() {
    let v = indus_boat();
    // Outside the era range.
    for bce in [3000.0, 2601.0, 1899.0, 1340.0, 0.0] {
        assert!(!v.in_era(bce_age(bce)), "{bce} BCE");
    }
    // A dry reach: no river near the upstream end.
    let (graph, _) = river(27.7, 68.87, 40, 1_500.0, Down::Ocean);
    assert_eq!(
        river_route(&lattice(), &graph, &to_mouth(20.0, 60.0), &v.hull),
        Err(RouteError::NoRiver)
    );
    // A reach too small for the hull.
    let (trickle, _) = river(27.7, 68.87, 40, 2.0, Down::Ocean);
    assert!(matches!(
        river_route(&lattice(), &trickle, &to_mouth(27.7, 68.87), &v.hull),
        Err(RouteError::Narrow { .. })
    ));
    // The route starts at the largest river near the upstream end, not a tributary.
    let (main, chain) = river(27.7, 68.87, 40, 1_500.0, Down::Ocean);
    let route = river_route(&lattice(), &main, &to_mouth(27.75, 68.9), &v.hull).unwrap();
    assert!(
        route.points()[0].distance(lattice().dir(chain[0]).0.normalize()) < 1e-12
            || route.points().len() < chain.len()
    );
}

#[test]
fn pose_is_a_function_of_route_and_clock() {
    let length = 250_000.0;
    let v = 1.5;
    let phase = phase_m("harappan-river-boat", 3, length);
    assert!((0.0..2.0 * length).contains(&phase));
    // The same route, slot and clock give the same place, however the clock got there: a
    // vessel left at t = 100 s and found again at t = 3,700 s is where the clock says.
    let at = |t: f64| travel(length, phase, t, v);
    let left = at(100.0);
    let back = at(3_700.0);
    assert_eq!(back, travel(length, phase, 3_700.0, v));
    let moved = (back.along_m - left.along_m).abs();
    assert!(moved <= 3_600.0 * v + 1e-6, "{moved}");
    // Down the river for half the cycle, then back up.
    let start = travel(length, 0.0, 0.0, v);
    assert_eq!(start.along_m, 0.0);
    assert!(start.downstream);
    let down = travel(length, 0.0, length / v * 0.5, v);
    assert!((down.along_m - length * 0.5).abs() < 1e-6 && down.downstream);
    let up = travel(length, 0.0, length / v * 1.5, v);
    assert!((up.along_m - length * 0.5).abs() < 1e-6 && !up.downstream);
    // A full cycle returns.
    let cycle = travel(length, phase, 2.0 * length / v + 100.0, v);
    let same = travel(length, phase, 100.0, v);
    assert!((cycle.along_m - same.along_m).abs() < 1e-6);
    // Slots differ.
    assert_ne!(
        slot_seed("harappan-river-boat", 0),
        slot_seed("harappan-river-boat", 1)
    );
    assert_ne!(phase_m("a", 0, length), phase_m("a", 1, length));
    // The hull's motion depends on the clock and the slot alone, and stays small.
    let s = sway(12.5, slot_seed("harappan-river-boat", 2));
    assert_eq!(s, sway(12.5, slot_seed("harappan-river-boat", 2)));
    assert!(s.heave_m.abs() <= motion::HEAVE_M && s.roll.abs() <= motion::ROLL_RAD);
}

#[test]
fn a_route_measures_along_its_points() {
    let a = geo_to_render(latlon_to_geo(27.0, 68.0)).0;
    let b = geo_to_render(latlon_to_geo(26.0, 68.0)).0;
    let route = Route::new(vec![a, b], true);
    // One degree of latitude.
    assert!(
        (route.length_m() - 111_195.0).abs() < 200.0,
        "{}",
        route.length_m()
    );
    assert!(route.point_at(-5.0).distance(a.normalize()) < 1e-12);
    assert!(route.point_at(1e9).distance(b.normalize()) < 1e-12);
    let mid = crate::testkit::latlon(crate::geo::RenderDir(
        route.point_at(route.length_m() / 2.0),
    ));
    assert!((mid.0 - 26.5).abs() < 1e-3, "{mid:?}");
}

/// The test channel's centreline: `z = A sin(2πx / λ)` (region-local m).
const MEANDER_A_M: f64 = 3_000.0;
const MEANDER_L_M: f64 = 25_000.0;

fn centreline_z(x: f64) -> f64 {
    MEANDER_A_M * (std::f64::consts::TAU * x / MEANDER_L_M).sin()
}

fn centreline_slope(x: f64) -> f64 {
    MEANDER_A_M * std::f64::consts::TAU / MEANDER_L_M
        * (std::f64::consts::TAU * x / MEANDER_L_M).cos()
}

/// A region at Mohenjo-daro whose plain stands 20 m up, crossed west to east by a meandering
/// river `2 × half_width_m` wide whose water stands at 10 m, running from x = −100 km to the sea
/// (standing water at 0 m) east of x = 100 km. River texels carry the channel's ribbon and
/// signed offset as the generator writes them (the offset positive on the left bank looking
/// downstream, here north, −z), out to two texels past the banks.
fn meander_grid(half_width_m: f64) -> RegionGrid {
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(27.33, 68.14)),
        bce_age(2260.0),
        1,
    );
    let mut inner = Field::dry(
        spec.inner_res,
        REGION_SIZE_M,
        vec![20.0; (spec.inner_res * spec.inner_res) as usize],
        vec![[0; 4]; (spec.inner_res * spec.inner_res) as usize],
    );
    let band = half_width_m + 2.0 * inner.spacing_m();
    let res = inner.res();
    for row in 0..res {
        for col in 0..res {
            let (x, z) = inner.local_of(row, col);
            let i = (row * res + col) as usize;
            if x > 100_000.0 {
                inner.elevation_m_mut()[i] = -5.0;
                inner.water_level_m_mut()[i] = 0.0;
                continue;
            }
            if x < -100_000.0 {
                continue;
            }
            let cos = 1.0 / (1.0 + centreline_slope(x).powi(2)).sqrt();
            let offset = (centreline_z(x) - z) * cos;
            if offset.abs() <= band {
                inner.elevation_m_mut()[i] = 7.0;
                inner.water_level_m_mut()[i] = 10.0;
                inner.river_mut()[i] = encode_river(
                    (half_width_m - offset.abs()) as f32,
                    0.0,
                    0.0,
                    offset as f32,
                );
            }
        }
    }
    let apron_n = (spec.apron_res * spec.apron_res) as usize;
    let apron = Field::dry(
        spec.apron_res,
        APRON_SIZE_M,
        vec![20.0; apron_n],
        vec![[0; 4]; apron_n],
    );
    let mut grid = RegionGrid {
        spec,
        inner,
        apron,
        boulders: Vec::new(),
    };
    // As the shown grid: flow freed, geometry kept.
    grid.inner.free_rivers();
    grid.apron.free_rivers();
    grid
}

/// The continental route's chords across the test region: lattice-like steps of 10 km along
/// z = 0 from x = −100 km to the sea.
fn chords() -> Vec<DVec2> {
    (0..=22)
        .map(|k| DVec2::new(-100_000.0 + 10_000.0 * f64::from(k), 0.0))
        .collect()
}

fn inside(p: DVec2) -> bool {
    p.x.abs().max(p.y.abs()) < REGION_SIZE_M / 2.0 - 2_000.0
}

#[test]
fn boats_stay_on_drawn_water() {
    let grid = meander_grid(60.0);
    let hull = indus_boat().hull;
    let path =
        trace(|p| drawn_water_at(&grid, p), &chords(), inside, hull.beam_m).expect("a drawn path");
    // It follows the river from its start to the sea: 200 km of chord, longer for the meanders.
    let (first, last) = (path.points()[0], *path.points().last().unwrap());
    assert!(first.x < -99_000.0, "{first:?}");
    assert!(last.x > 99_000.0, "{last:?}");
    assert!(path.length_m() > 200_000.0, "{}", path.length_m());
    // Every hull position along it, either way: all four corners over the drawn river and at
    // least half a beam inside its banks.
    let mut s = 0.0;
    while s <= path.length_m() {
        let (p, ahead) = path.at(s);
        let across = ahead.perp();
        for (u, w) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let corner = p + ahead * (u * hull.length_m / 2.0) + across * (w * hull.beam_m / 2.0);
            match drawn_water_at(&grid, corner) {
                DrawnWater::River { ribbon_m } => assert!(
                    f64::from(ribbon_m) >= hull.beam_m / 2.0,
                    "at {s} m, a corner {ribbon_m} m inside the bank"
                ),
                // The last hull lengths may reach the sea.
                DrawnWater::Standing if s > path.length_m() - hull.length_m => {}
                other => panic!("at {s} m, a corner over {other:?}"),
            }
        }
        // On the centreline (up to the mouth).
        let off = (p.y - centreline_z(p.x)).abs();
        assert!(
            p.x > 99_000.0 || off < 15.0,
            "at {s} m ({p:?}), {off} m off the centreline"
        );
        s += 25.0;
    }
}

#[test]
fn a_channel_narrower_than_the_hull_needs_draws_no_path() {
    // Half-width 2 m: a 3 m beam needs 3 m either side of the path.
    let grid = meander_grid(2.0);
    assert_eq!(
        trace(|p| drawn_water_at(&grid, p), &chords(), inside, 3.0),
        None
    );
    // No river near the route.
    let dry = meander_grid(60.0);
    let far: Vec<DVec2> = chords()
        .iter()
        .map(|p| *p + DVec2::new(0.0, 60_000.0))
        .collect();
    assert_eq!(trace(|p| drawn_water_at(&dry, p), &far, inside, 3.0), None);
}

/// Traffic grows with the people along a route: the table's at the reference density, more
/// where the shores are crowded, fewer where they are empty, never none.
#[test]
fn traffic_grows_with_the_people_along_the_route() {
    let v = indus_boat();
    assert_eq!(traffic_factor(None), 1.0);
    assert_eq!(traffic_factor(Some(REFERENCE_DENSITY_PER_KM2 as f32)), 1.0);
    assert_eq!(traffic_factor(Some(160.0)), 4.0);
    assert_eq!(traffic_factor(Some(10_000.0)), TRAFFIC_FACTOR_RANGE.1);
    assert_eq!(traffic_factor(Some(0.0)), TRAFFIC_FACTOR_RANGE.0);
    assert_eq!(traffic_factor(Some(-3.0)), TRAFFIC_FACTOR_RANGE.0);
    let length = 400_000.0;
    let table = v.count_on(length);
    assert_eq!(v.count_among(length, Some(10.0)), table);
    assert_eq!(v.count_among(length, None), table);
    assert!(v.count_among(length, Some(90.0)) >= 3 * table - 1);
    assert!(v.count_among(length, Some(0.5)) < table);
    assert!(v.count_among(1_000.0, Some(0.0)) >= 1);
    let mut last = 0;
    for d in [0.0, 1.0, 5.0, 10.0, 40.0, 100.0, 1_000.0] {
        let n = v.count_among(length, Some(d));
        assert!(n >= last, "{d}");
        last = n;
    }
}

/// The people along a path: the mean of what is known within its reach, nothing where nothing is.
#[test]
fn people_along_a_path_are_the_mean_of_its_shores() {
    use super::drawn::{DrawnPath, people_along};
    let path = DrawnPath::new(
        vec![DVec2::new(0.0, 0.0), DVec2::new(20_000.0, 0.0)],
        vec![50.0; 2],
    );
    // Water along the path itself, 40 people per km² on its north bank, 0 on its south.
    let banks = |p: DVec2| match p.y {
        y if y.abs() < 100.0 => None,
        y if y < 0.0 => Some(40.0),
        _ => Some(0.0),
    };
    let mean = people_along(&path, banks).unwrap();
    assert!((mean - 20.0).abs() < 1e-3, "{mean}");
    // A town past the reach doesn't count.
    let far_town = |p: DVec2| Some(if p.y < -6_000.0 { 1_000.0 } else { 10.0 });
    assert_eq!(people_along(&path, far_town), Some(10.0));
    assert_eq!(people_along(&path, |_| None), None);
}

/// A river drawn only from 40 km along its route on: a trace from the route's first point finds
/// nothing, the longest of several starts finds the river.
#[test]
fn the_longest_trace_finds_the_river_past_a_bare_entry() {
    use super::drawn::trace_longest;
    let sample = |p: DVec2| {
        if p.x > -60_000.0 && p.y.abs() < 150.0 {
            DrawnWater::River {
                ribbon_m: (150.0 - p.y.abs()) as f32,
            }
        } else {
            DrawnWater::Dry
        }
    };
    let route: Vec<DVec2> = (0..=20)
        .map(|k| DVec2::new(-100_000.0 + 10_000.0 * f64::from(k), 0.0))
        .collect();
    assert_eq!(trace(sample, &route, |_| true, 3.0), None);
    let path = trace_longest(sample, &route, |_| true, 3.0).expect("a path");
    assert!(path.length_m() > 140_000.0, "{}", path.length_m());
}

/// A river whose drawn channel narrows under the hull at 40 km and again at 100 km: the longest
/// trace keeps one stretch, `trace_all` every stretch, each once (the region sweep of
/// 2026-12-05: the Thames drawn along 6.5 of its 47 km by London).
#[test]
fn every_stretch_of_a_broken_river_is_traced_once() {
    use super::drawn::{DrawnPath, trace_all, trace_longest};
    let sample = |p: DVec2| {
        let narrow = (p.x - -60_000.0).abs() < 500.0 || p.x.abs() < 500.0;
        let half = if narrow { 2.0 } else { 150.0 };
        if p.y.abs() < half {
            DrawnWater::River {
                ribbon_m: (half - p.y.abs()) as f32,
            }
        } else {
            DrawnWater::Dry
        }
    };
    let route: Vec<DVec2> = (0..=20)
        .map(|k| DVec2::new(-100_000.0 + 10_000.0 * f64::from(k), 0.0))
        .collect();
    let longest = trace_longest(sample, &route, |_| true, 3.0).expect("a path");
    assert!(longest.length_m() < 110_000.0, "{}", longest.length_m());
    let all = trace_all(sample, &route, |_| true, 3.0);
    assert_eq!(
        all.len(),
        3,
        "{:?}",
        all.iter().map(DrawnPath::length_m).collect::<Vec<_>>()
    );
    let total: f64 = all.iter().map(DrawnPath::length_m).sum();
    // Each stretch once: about the 200 km of route, not twice it.
    assert!(total > 185_000.0 && total < 215_000.0, "{total}");
}

/// A lane keeps to the drawn sea, deep enough for its draft.
#[test]
fn a_lane_keeps_to_the_drawn_sea() {
    use super::lanes::{lane_path, standing_depth_at};
    // The sea, 5 m deep, beyond x = 100 km.
    let grid = meander_grid(60.0);
    let depth = |p| standing_depth_at(&grid, p);
    let at_sea = depth(DVec2::new(120_000.0, 0.0)).expect("the sea");
    assert!((at_sea - 5.0).abs() < 0.01, "{at_sea}");
    assert_eq!(depth(DVec2::new(0.0, 50_000.0)), None);
    let route = [
        DVec2::new(110_000.0, -100_000.0),
        DVec2::new(110_000.0, 100_000.0),
    ];
    let path = lane_path(depth, &route, inside, 3.0).expect("a lane");
    assert!(path.length_m() > 190_000.0, "{}", path.length_m());
    assert!(path.points().iter().all(|p| p.x > 100_000.0));
    // Deeper than the sea: no lane.
    assert!(lane_path(depth, &route, inside, 6.0).is_none());
}

/// A course is beside a river of any width, wherever it runs within reach; over the sea it is not.
#[test]
fn a_course_is_beside_a_river_too_narrow_to_sail_but_not_beside_the_sea() {
    use super::drawn::beside_river;
    let grid = meander_grid(2.0);
    let line = |x0: f64, x1: f64, z: f64| [DVec2::new(x0, z), DVec2::new(x1, z)];
    let near = line(-20_000.0, 20_000.0, 0.0);
    assert!(beside_river(&grid, &near, 4_000.0));
    assert!(!beside_river(
        &grid,
        &line(-20_000.0, 20_000.0, 60_000.0),
        4_000.0
    ));
    assert!(!beside_river(
        &grid,
        &line(110_000.0, 140_000.0, 0.0),
        4_000.0
    ));
}

/// The tide reaches a port near water at the sea's level, not one by a lake above it nor one far
/// inland.
#[test]
fn the_tide_reaches_a_port_by_the_sea_but_not_by_a_lake() {
    use super::lanes::{is_tidal, tide_reaches};
    // The sea at 0 m beyond x = 100 km.
    let mut grid = meander_grid(60.0);
    let (port, inland) = (DVec2::new(95_000.0, 50_000.0), DVec2::new(0.0, 50_000.0));
    assert!(is_tidal(&grid, DVec2::new(120_000.0, 0.0)));
    assert!(!is_tidal(&grid, port));
    assert!(tide_reaches(&grid, port));
    assert!(!tide_reaches(&grid, inland));
    // A lake at 10 m about the inland port.
    let res = grid.inner.res();
    for row in 0..res {
        for col in 0..res {
            let (x, z) = grid.inner.local_of(row, col);
            if DVec2::new(x, z).distance(inland) < 5_000.0 {
                let i = (row * res + col) as usize;
                grid.inner.elevation_m_mut()[i] = 5.0;
                grid.inner.water_level_m_mut()[i] = 10.0;
            }
        }
    }
    assert_eq!(drawn_water_at(&grid, inland), DrawnWater::Standing);
    assert!(!tide_reaches(&grid, inland));
}

/// Where a river meets standing water the blend reads a "river" just under half of
/// RIBBON_NONE_M wide in a strip along the join; the trace must seed on the river itself, not
/// there (the boat renders of 2026-12-04 sat on a side channel 15 km off the Nile).
#[test]
fn the_trace_seeds_on_the_river_not_beside_a_lake() {
    // A river 300 m wide along z = 0; beyond z = 2,000 m a lake, or wet ground that reads as dry;
    // between them the blend's strip, its half-width climbing from 0 to 499 m over 100 m.
    for beyond in [DrawnWater::Standing, DrawnWater::Dry] {
        let sample = |p: DVec2| {
            if p.y >= 2_000.0 {
                beyond
            } else if p.y > 1_900.0 {
                DrawnWater::River {
                    ribbon_m: ((p.y - 1_900.0) * 4.99) as f32,
                }
            } else if p.y.abs() < 150.0 {
                DrawnWater::River {
                    ribbon_m: (150.0 - p.y.abs()) as f32,
                }
            } else {
                DrawnWater::Dry
            }
        };
        let route = [
            DVec2::new(-10_000.0, 1_000.0),
            DVec2::new(10_000.0, 1_000.0),
        ];
        let path = trace(sample, &route, |_| true, 3.0).expect("a path");
        assert!(
            path.points().iter().all(|p| p.y.abs() < 10.0),
            "{beyond:?}: {:?}",
            path.points()[0]
        );
        assert!(path.length_m() > 15_000.0, "{}", path.length_m());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(256)))]

    /// The distance along stays in [0, length] and moves no faster than the vessel does.
    #[test]
    fn travel_stays_on_the_route_and_is_continuous(
        length in 1.0f64..1e6,
        phase_share in 0.0f64..1.0,
        t in 0.0f64..1e7,
        dt in 0.0f64..100.0,
        v in 0.1f64..5.0,
    ) {
        let phase = phase_share * 2.0 * length;
        let a = travel(length, phase, t, v);
        let b = travel(length, phase, t + dt, v);
        prop_assert!((0.0..=length).contains(&a.along_m));
        prop_assert!((0.0..=length).contains(&b.along_m));
        // f64 rounding of `phase + t·v` at 1e7 s.
        let slack = 1e-6 * (phase + (t + dt) * v).max(1.0);
        prop_assert!((b.along_m - a.along_m).abs() <= dt * v + slack);
    }

    /// The hull's motion is continuous in time and within its bounds.
    #[test]
    fn sway_is_bounded_and_continuous(seed in any::<u64>(), t in 0.0f64..1e6) {
        let a = sway(t, seed);
        let b = sway(t + 0.01, seed);
        prop_assert!(a.heave_m.abs() <= motion::HEAVE_M + 1e-12);
        prop_assert!(a.roll.abs() <= motion::ROLL_RAD + 1e-12);
        prop_assert!(a.pitch.abs() <= motion::PITCH_RAD + 1e-12);
        prop_assert!(a.sail.abs() <= motion::SAIL_SWAY_RAD + 1e-12);
        prop_assert!((a.heave_m - b.heave_m).abs() < 0.01);
        prop_assert!((a.roll - b.roll).abs() < 0.01);
    }

    /// A route's point at any distance lies between its ends' points on the chord.
    #[test]
    fn route_points_stay_on_the_route(s in -1e5f64..1e6) {
        let pts = [(27.0, 68.0), (26.5, 68.2), (26.0, 68.1)]
            .map(|(a, b)| geo_to_render(latlon_to_geo(a, b)).0)
            .to_vec();
        let route = Route::new(pts.clone(), false);
        let p = route.point_at(s);
        prop_assert!((p.length() - 1.0).abs() < 1e-12);
        let near = pts.windows(2).any(|w| {
            let (a, b) = (w[0].normalize(), w[1].normalize());
            routes::arc_m(a, p) + routes::arc_m(p, b) <= routes::arc_m(a, b) + 1e-3
        });
        prop_assert!(near);
        let _ = DVec3::ZERO;
    }
}

/// A port is served when a vessel in its era sails within this far (m) of it (the harbours'
/// [`MOOR_REACH_M`](crate::maritime::harbours) in the shell).
const PORT_REACH_M: f64 = 25_000.0;

#[test]
fn every_major_port_has_craft_at_every_stop_of_its_era() {
    use super::lanes::lane_route;
    use super::routes::arc_m;
    use crate::deep_time::StopCatalog;
    let ports: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/culture/ports.json")).unwrap();
    let vessels = shipped_vessels();
    // Each lane's great circles, a point every few km (the sea is not consulted here; the hydro
    // check holds the lanes to the era's sea).
    let lanes: Vec<(&Vessel, Vec<DVec3>)> = vessels
        .iter()
        .filter_map(|v| {
            lane_route(&v.water, |_| true)
                .ok()
                .map(|r| (v, r.points().iter().map(|p| p.normalize()).collect()))
        })
        .collect();
    let stops: Vec<YearsBp> = StopCatalog::shipped()
        .stops()
        .iter()
        .map(|s| s.age)
        .filter(|a| a.0 <= 5_000.0)
        .collect();
    let mut gaps = Vec::new();
    for p in ports["ports"].as_array().unwrap() {
        let name = p["name"].as_str().unwrap();
        let at = geo_to_render(latlon_to_geo(
            p["at"][0].as_f64().unwrap(),
            p["at"][1].as_f64().unwrap(),
        ))
        .0
        .normalize();
        let from = parse_year(p["era"][0].as_str().unwrap()).unwrap();
        let to = parse_year(p["era"][1].as_str().unwrap()).unwrap();
        let river = p["river"].as_str();
        for &age in stops.iter().filter(|a| a.0 <= from.0 && a.0 >= to.0) {
            let by_sea = lanes
                .iter()
                .any(|(v, pts)| v.in_era(age) && pts.iter().any(|q| arc_m(*q, at) <= PORT_REACH_M));
            let by_river = river.is_some_and(|r| {
                vessels.iter().any(|v| {
                    v.in_era(age) && matches!(&v.water, Water::River { river, .. } if river == r)
                })
            });
            if !by_sea && !by_river {
                gaps.push(format!("{name} at {:.0} BP", age.0));
            }
        }
    }
    assert!(gaps.is_empty(), "{} gaps: {}", gaps.len(), gaps.join(", "));
}

#[test]
fn ferry_traffic_stays_sparse_through_both_turns() {
    let ferry = shipped_vessels()
        .iter()
        .find(|v| v.id == "helsinki-tallinn-ferry")
        .unwrap();
    for length in [1_000., 24_000., 60_000., 160_000., 300_000.] {
        let count = ferry.count_among(length, Some(160.));
        if length == 60_000. {
            assert_eq!(count, 7);
        }
        let phases: Vec<_> = (0..count)
            .map(|k| ferry.starting_phase_m(k, count, length))
            .collect();
        for tick in 0..=512 {
            let t = 2.0 * length * f64::from(tick) / 512.0;
            let mut positions: Vec<_> = phases
                .iter()
                .map(|&p| travel(length, p, t, 1.0).along_m)
                .collect();
            positions.sort_by(f64::total_cmp);
            assert!(
                positions.windows(3).all(|w| w[2] - w[0] > 2.0 * SIGHT_M),
                "{length} {t} {positions:?}"
            );
        }
    }
}
