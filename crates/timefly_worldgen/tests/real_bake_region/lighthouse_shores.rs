//! Finds where each light of England and Wales is drawn beside the game's shore, for
//! `data/landmarks/lighthouses/moved.json`, and checks that the file's lights stand right.
//!
//! The game's shore is coarser than the real one. It leaves out the tip of a headland, or runs
//! seaward of a cliff, and a light at its true position then falls on the wrong side of it. The
//! shore is read from the ground that regions draw. The surveyed coastline alone won't do: where
//! the height map holds high ground, as under Beachy Head, regions keep it dry against the survey.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write;

use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::landmarks::lighthouses::{
    Row, Standing, Style, offset, parse, shipped_moves, shipped_standing, shipped_text,
};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_height_m;
use timefly_core::terrain::drawn::drawn_wet;

/// The date whose ground the lights are placed on. They stand at one place at every stop.
const TODAY: YearsBp = YearsBp(0.0);
/// Ground this high (m over the sea) is land: the lights' model builds on it as such from 0.6 m.
const LAND_M: f32 = 1.0;
/// Ground this low (m) is sea bed.
const SEA_M: f32 = -0.5;
/// How far (km) from a region's centre its ground is read: well inside its inner field, with the
/// farthest move.
const REGION_KM: f64 = 100.0;
/// The step (m) in which a place for a light is looked for.
const STEP_M: f64 = 40.0;
/// How near (m) another light one may be moved.
const APART_M: f64 = 60.0;

/// How far (m) a light is kept from the drawn shore, and how far it may be moved to get there. A
/// headland's tower has a yard round it, and follows its headland, which can be drawn 2 km short
/// (Portland Bill). A harbour's stands near the water's edge, by its own town, but not so near that it
/// changes sides with the region it is seen from, whose ground is sampled every 300 m or so.
fn shore_m(style: Style) -> (f64, f64) {
    match style {
        Style::Harbour => (75.0, 1_000.0),
        Style::Tower | Style::Lightship => (150.0, 3_500.0),
    }
}

/// The metres east and north of `m` metres on the `k`th of `of` even bearings, from north.
fn bearing(m: f64, k: u32, of: u32) -> [f64; 2] {
    let (east, north) = (std::f64::consts::TAU * f64::from(k) / f64::from(of)).sin_cos();
    [east * m, north * m]
}

fn distance_m(a: [f64; 2], b: [f64; 2]) -> f64 {
    let m = 111_195.0;
    let east = (a[1] - b[1]) * a[0].to_radians().cos();
    m * (a[0] - b[0]).hypot(east)
}

/// The move (whole metres east and north) to the nearest place where a light of `style` stands
/// clear of the shore on its own side, by `side`; on an islet too small for that, to one that is
/// just on it. Where there is none in reach (a dock or a river the game doesn't draw, a rock far
/// out), the light keeps its place. It isn't moved onto one of `others`.
fn beside_the_shore(
    anchor: [f64; 2],
    style: Style,
    at_sea: bool,
    others: &[[f64; 2]],
    side: impl Fn([f64; 2]) -> Option<bool>,
) -> [f64; 2] {
    let (clear, reach) = shore_m(style);
    let fits = |by: [f64; 2], clear: f64| {
        let at = offset(anchor, by);
        side(at) == Some(at_sea)
            && (0..8).all(|k| side(offset(at, bearing(clear, k, 8))) == Some(at_sea))
            && (by == [0.0; 2] || others.iter().all(|&o| distance_m(at, o) >= APART_M))
    };
    let nearest = |clear: f64| {
        (0..=(reach / STEP_M) as u32)
            .flat_map(|ring| {
                // Places about 125 m apart round each ring.
                let of = if ring == 0 { 1 } else { 8 + 2 * ring };
                (0..of).map(move |k| bearing(f64::from(ring) * STEP_M, k, of).map(f64::round))
            })
            .find(|&by| fits(by, clear))
    };
    nearest(clear)
        .or_else(|| nearest(clear / 4.0))
        .or_else(|| nearest(0.0))
        .unwrap_or([0.0; 2])
}

/// A region's drawn ground.
pub struct Drawn {
    pub grid: RegionGrid,
    pub frame: RegionFrame,
}

impl Drawn {
    /// Whether `[lat, lon]` is drawn as sea, or neither that nor land: a beach, or a river's bank.
    fn at_sea(&self, [lat, lon]: [f64; 2]) -> Option<bool> {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        let (x, z) = self.frame.basis().dir_to_local(dir)?;
        let ground = blended_height_m(&self.grid, x, z);
        if ground <= SEA_M {
            Some(true)
        } else {
            (ground >= LAND_M && !drawn_wet(&self.grid, x, z)).then_some(false)
        }
    }
}

/// Whether each light really stands off the shore.
fn afloat(rows: &[Row], today: &Standing) -> Vec<bool> {
    let at_sea: HashSet<_> = today.at_sea.iter().collect();
    let off = |r: &Row| r.style == Style::Lightship || at_sea.contains(&r.id);
    rows.iter().map(off).collect()
}

/// The lights within reach of `centre`, by their places in `rows`.
fn near(rows: &[Row], centre: [f64; 2]) -> Vec<usize> {
    let near = |i: &usize| distance_m(rows[*i].anchor, centre) < REGION_KM * 1_000.0;
    (0..rows.len()).filter(near).collect()
}

/// Centres of regions that hold every light, and the lights each places.
fn regions(rows: &[Row]) -> Vec<([f64; 2], Vec<usize>)> {
    let mut left: BTreeSet<usize> = (0..rows.len()).collect();
    let mut regions = Vec::new();
    while let Some(&first) = left.first() {
        let centre = rows[first].anchor;
        let held: Vec<_> = near(rows, centre)
            .into_iter()
            .filter(|i| left.remove(i))
            .collect();
        regions.push((centre, held));
    }
    regions
}

/// `moved.json` with `moved` in it.
fn file(moved: &BTreeMap<String, [f64; 2]>) -> String {
    let mut out = String::from(
        "{\n  \"version\": 1,\n  \"licence\": \"ODbL 1.0 (https://opendatacommons.org/licenses/odbl/1-0/)\",\n  \"sources\": [\"© OpenStreetMap contributors (https://www.openstreetmap.org/copyright)\"],\n  \"moved\": {\n",
    );
    for (i, (id, [east, north])) in moved.iter().enumerate() {
        let comma = if i + 1 < moved.len() { "," } else { "" };
        writeln!(out, "    \"{id}\": [{east}, {north}]{comma}").unwrap();
    }
    out + "  }\n}\n"
}

/// Works out every light's move on the ground `draw` gives round each centre, and rewrites
/// `moved.json`.
pub fn rewrite(draw: impl Fn([f64; 2], YearsBp) -> Drawn) {
    let (rows, _) = parse(shipped_text()).unwrap();
    let afloat = afloat(&rows, &shipped_standing());
    let mut places: Vec<_> = rows.iter().map(|r| r.anchor).collect();
    let mut moved = BTreeMap::new();
    for (centre, held) in regions(&rows) {
        let drawn = draw(centre, TODAY);
        for i in held {
            let r = &rows[i];
            let others = [&places[..i], &places[i + 1..]].concat();
            let by = beside_the_shore(r.anchor, r.style, afloat[i], &others, |at| drawn.at_sea(at));
            places[i] = offset(r.anchor, by);
            if by != [0.0; 2] {
                moved.insert(r.id.clone(), by);
            }
            if drawn.at_sea(places[i]) != Some(afloat[i]) {
                println!("left on the wrong side of the shore: {}", r.id);
            }
        }
    }
    println!("{} of {} lights moved", moved.len(), rows.len());
    let path = "../../data/landmarks/lighthouses/moved.json";
    std::fs::write(path, file(&moved)).unwrap();
}

/// Checks that the shipped lights round `centre` stand on their own side of the shore, but for
/// the few in docks and rivers the game doesn't draw, and that `named` ones do.
pub fn check(centre: [f64; 2], named: &[&str], draw: impl Fn([f64; 2], YearsBp) -> Drawn) {
    let (rows, _) = parse(shipped_text()).unwrap();
    let afloat = afloat(&rows, &shipped_standing());
    let moved = shipped_moves().moved;
    let drawn = draw(centre, TODAY);
    let held = near(&rows, centre);
    let wrong: Vec<_> = held
        .iter()
        .filter(|&&i| {
            let by = moved.get(&rows[i].id).copied().unwrap_or_default();
            drawn.at_sea(offset(rows[i].anchor, by)) != Some(afloat[i])
        })
        .map(|&i| rows[i].id.as_str())
        .collect();
    println!(
        "{} of {} lights on the wrong side: {wrong:?}",
        wrong.len(),
        held.len()
    );
    for id in named {
        assert!(
            held.iter().any(|&i| rows[i].id == *id),
            "{id} isn't near {centre:?}"
        );
        assert!(
            !wrong.contains(id),
            "{id} is on the wrong side of the shore"
        );
    }
    assert!(
        wrong.len() * 10 < held.len(),
        "moved.json is out of date with the shore: {wrong:?}"
    );
}

#[test]
fn a_light_moves_to_its_own_side_of_the_shore() {
    // A shore along 50 N, the sea to its south.
    let side = |[lat, _]: [f64; 2]| Some(lat < 50.0);
    let moved = |north: f64, style, sea| {
        let at = offset([50.0, 1.0], [0.0, north]);
        north + beside_the_shore(at, style, sea, &[], side)[1]
    };
    // Off a headland the shore has lost, onto land; from under a cliff, out to sea.
    assert!((150.0..=230.0).contains(&moved(-200.0, Style::Tower, false)));
    assert!((-230.0..=-150.0).contains(&moved(150.0, Style::Tower, true)));
    // A harbour's light keeps to the water's edge.
    assert!((-115.0..=-75.0).contains(&moved(60.0, Style::Harbour, true)));
    // One that stands right stays, and so does one with no such place in reach.
    for (north, style, sea) in [
        (160.0, Style::Tower, false),
        (-5_000.0, Style::Tower, false),
        (1_500.0, Style::Harbour, true),
    ] {
        assert_eq!(moved(north, style, sea), north);
    }
}

#[test]
fn a_light_keeps_to_an_islet_too_small_for_its_margin() {
    // Land within 25 m of a point 80 m north of the light, and nowhere else.
    let islet = offset([50.0, 1.0], [0.0, 80.0]);
    let side = |at: [f64; 2]| Some(distance_m(at, islet) > 25.0);
    let by = beside_the_shore([50.0, 1.0], Style::Tower, false, &[], side);
    assert!(distance_m(offset([50.0, 1.0], by), islet) <= 25.0, "{by:?}");
}

#[test]
fn a_light_is_not_moved_onto_another() {
    let side = |[lat, _]: [f64; 2]| Some(lat < 50.0);
    let at = [50.001, 1.0];
    let place = |others: &[[f64; 2]]| {
        let by = beside_the_shore(at, Style::Harbour, true, others, side);
        offset(at, by)
    };
    let first = place(&[]);
    assert!(distance_m(place(&[first]), first) >= APART_M);
}
