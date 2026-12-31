//! The falls a region makes for itself from the table of listed falls
//! (`data/terrain/listed_falls.json`, `timefly_core::falls::made`).

use serde::Deserialize;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{blended_height_m, blended_water};

const LISTED: &str = include_str!("../../../../data/terrain/listed_falls.json");
/// The falls whose river the game doesn't draw at the Present: they have only their own stream.
const NO_RIVER: [&str; 2] = ["casca-danta", "churchill-falls"];
/// The falls whose river a power station has taken since.
const TAKEN: &str = "churchill-falls";
/// The level (m) of the station's reservoir, the West Forebay, 4 km from the falls and over them.
const FOREBAY_M: f32 = 444.0;

#[derive(Deserialize)]
struct Listed {
    id: String,
    leaps: Vec<Leap>,
    line: Vec<[f64; 2]>,
}

#[derive(Deserialize)]
struct Leap {
    at: [f64; 2],
    lip_m: f32,
    drop_m: f32,
}

type Region = (RegionGrid, RegionFrame);

fn listed() -> Vec<Listed> {
    serde_json::from_str(LISTED).expect("the table")
}

/// The middle of a region round a falls.
fn centre(falls: &Listed) -> [f64; 3] {
    let [lat, lon] = falls.leaps[falls.leaps.len() - 1].at;
    geo_to_render(latlon_to_geo(lat, lon)).0.to_array()
}

/// The river comes to each listed falls at its lip and leaves at its foot, without a break, and the
/// region's own river carries it on past the patch.
pub fn check(region: impl Fn([f64; 3]) -> Region) {
    for falls in &listed() {
        let region = region(centre(falls));
        check_one(falls, &region, !NO_RIVER.contains(&falls.id.as_str()));
        if falls.id == TAKEN {
            check_no_forebay(falls, &region);
        }
    }
}

/// The same of the falls a power station has since taken the river from, in a `year` before it: the
/// whole river, and no reservoir.
pub fn check_before(year: i32, region: impl Fn([f64; 3], f64) -> Region) {
    let listed = listed();
    let falls = listed.iter().find(|f| f.id == TAKEN).expect("in the table");
    let region = region(centre(falls), YearsBp::of_year(year).0);
    check_one(falls, &region, true);
    check_no_forebay(falls, &region);
    let standing = timefly_core::falls::standing(&region.0);
    let flow = |s: &timefly_core::falls::Standing| (s.falls.id == TAKEN).then_some(s.flow_m3s);
    assert!(standing.iter().find_map(flow).expect("it stands") > 500.0);
}

/// No water stands at the reservoir's level within 3 km of the falls, over the gorge below them.
fn check_no_forebay(falls: &Listed, (grid, frame): &Region) {
    let at = centre(falls);
    let (x, z) = (frame.dir_to_local(RenderDir(bevy_math::DVec3::from_array(at)))).expect("near");
    let steps = || (-30..=30).map(|k| f64::from(k) * 100.0);
    let drowned = steps()
        .flat_map(|dx| steps().map(move |dz| (x + dx, z + dz)))
        .map(|(x, z)| blended_water(grid, x, z))
        .filter(|w| w.thickness_m > 0.0 && (w.level_m - FOREBAY_M).abs() < 6.0)
        .count();
    assert_eq!(drowned, 0, "the forebay stands over the gorge");
}

fn check_one(falls: &Listed, (grid, frame): &Region, river: bool) {
    let id = &falls.id;
    let local = |[lat, lon]: [f64; 2]| {
        let (x, z) = (frame.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))).expect("near");
        [x, z]
    };
    let corners: Vec<[f64; 2]> = falls.line.iter().copied().map(local).collect();
    let line: Vec<[f64; 2]> = (corners.windows(2))
        .flat_map(|w| {
            (0..20).map(move |n| {
                let t = f64::from(n) / 20.0;
                [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * t)
            })
        })
        .collect();
    let apart = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    // The river's level round a place, by the deepest water.
    let level = |[x, z]: [f64; 2], reach: i32| {
        let near = (-reach..=reach).flat_map(|i| (-reach..=reach).map(move |j| (i, j)));
        near.map(|(i, j)| blended_water(grid, x + f64::from(i) * 10.0, z + f64::from(j) * 10.0))
            .filter(|w| w.thickness_m > 0.0)
            .max_by(|a, b| a.thickness_m.total_cmp(&b.thickness_m))
            .map(|w| w.level_m)
    };
    for leap in &falls.leaps {
        let at = local(leap.at);
        let (lip, foot) = (leap.lip_m, leap.lip_m - leap.drop_m);
        let by = |low: f64, high: f64, want: f32| {
            let hit = line
                .iter()
                .filter(|p| (low..high).contains(&apart(**p, at)));
            // At the place itself too: a trickle is as narrow as the steps to its sides, and comes
            // down steeply to its lip.
            let levels: Vec<f32> = hit
                .flat_map(|p| [level(*p, 2), level(*p, 0)])
                .flatten()
                .collect();
            assert!(
                levels.iter().any(|l| (l - want).abs() < 4.0),
                "{id}: no river at {want} m by the brink: {levels:?}"
            );
        };
        by(0.0, 150.0, lip);
        by(0.0, 150.0, foot);
        let round = (0..36).flat_map(|a| (1..8).map(move |r| (f64::from(a), f64::from(r))));
        let heights = round.map(|(a, r)| {
            let (sin, cos) = (a * 10.0).to_radians().sin_cos();
            blended_height_m(grid, at[0] + 10.0 * r * cos, at[1] + 10.0 * r * sin)
        });
        let (low, high) = heights.fold((f32::MAX, f32::MIN), |(a, b), h| (a.min(h), b.max(h)));
        assert!(
            high - low > 0.9 * leap.drop_m,
            "{id}: a cliff from {low} to {high} m"
        );
    }
    if !river {
        return;
    }
    // Past the patch's upper end the river is the region's own: it stands no lower than the lip.
    let first = level(line[0], 30).unwrap_or_else(|| panic!("{id}: no river comes to it"));
    assert!(
        first > falls.leaps[0].lip_m - 1.0,
        "{id}: the river comes to it at {first} m, under its lip"
    );
}
