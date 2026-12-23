//! Finds where each light of England and Wales is drawn beside the game's shore, and checks that
//! `data/landmarks/lighthouses/moved.json` says so. After a change to the shore or to the lights,
//! rewrite the file with
//! `TIMEFLY_WRITE_LIGHTHOUSE_MOVES=1 cargo test -p timefly_core --test lighthouse_shores`.
//!
//! The game's shore is coarser than the real one. It leaves out the tip of a headland, or runs
//! seaward of a cliff, and a light at its true position then falls on the wrong side of it.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::hydrology::coastmask::surveyed_water;
use timefly_core::landmarks::lighthouses::{
    Row, Standing, Style, offset, parse, shipped_moves, shipped_standing, shipped_text,
};

/// The year whose shore the lights are placed by: the survey's last list. They stand at one
/// place at every stop.
const SHORE_YEAR: CalendarYear = CalendarYear(1911);
/// The step (m) in which a place for a light is looked for.
const STEP_M: f64 = 40.0;
/// How near (m) another light one may be moved.
const APART_M: f64 = 60.0;

/// How far (m) a light is kept from the drawn shore, and how far it may be moved to get there. A
/// headland's tower has a yard round it, and follows its headland, which can be drawn 3 km short
/// (Portland Bill). A harbour's stands at the water's edge, by its own town.
fn shore_m(style: Style) -> (f64, f64) {
    match style {
        Style::Harbour => (40.0, 1_000.0),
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
/// clear of the shore on its own side, by `water`; on an islet too small for that, to one that is
/// just on it. Where there is none in reach (a dock or a river the game doesn't draw, a rock far
/// out), the light keeps its place. It isn't moved onto one of `others`.
fn beside_the_shore(
    anchor: [f64; 2],
    style: Style,
    at_sea: bool,
    others: &[[f64; 2]],
    water: impl Fn([f64; 2]) -> bool,
) -> [f64; 2] {
    let (clear, reach) = shore_m(style);
    let fits = |by: [f64; 2], clear: f64| {
        let at = offset(anchor, by);
        water(at) == at_sea
            && (0..8).all(|k| water(offset(at, bearing(clear, k, 8))) == at_sea)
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
        .unwrap_or([0.0; 2])
}

/// Whether the game's shore has water at `[lat, lon]`.
fn drawn_water([lat, lon]: [f64; 2]) -> bool {
    surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), SHORE_YEAR)
}

/// Whether each light really stands off the shore.
fn afloat(rows: &[Row], today: &Standing) -> Vec<bool> {
    let at_sea: HashSet<_> = today.at_sea.iter().collect();
    let off = |r: &Row| r.style == Style::Lightship || at_sea.contains(&r.id);
    rows.iter().map(off).collect()
}

/// Every light's move.
fn moves(rows: &[Row], afloat: &[bool]) -> Vec<[f64; 2]> {
    let mut places: Vec<_> = rows.iter().map(|r| r.anchor).collect();
    let mut moves = Vec::new();
    for (i, (r, &sea)) in rows.iter().zip(afloat).enumerate() {
        let others = [&places[..i], &places[i + 1..]].concat();
        let by = beside_the_shore(r.anchor, r.style, sea, &others, drawn_water);
        places[i] = offset(r.anchor, by);
        moves.push(by);
    }
    moves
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

#[test]
fn the_shipped_moves_put_the_lights_on_their_own_side_of_the_shore() {
    let (rows, _) = parse(shipped_text()).unwrap();
    let afloat = afloat(&rows, &shipped_standing());
    let moves = moves(&rows, &afloat);
    let moved: BTreeMap<_, _> = rows
        .iter()
        .zip(&moves)
        .filter(|(_, by)| **by != [0.0; 2])
        .map(|(r, &by)| (r.id.clone(), by))
        .collect();
    if std::env::var_os("TIMEFLY_WRITE_LIGHTHOUSE_MOVES").is_some() {
        let path = "../../data/landmarks/lighthouses/moved.json";
        std::fs::write(path, file(&moved)).unwrap();
    } else {
        assert!(
            shipped_moves().moved == moved,
            "moved.json is out of date with the shore: rewrite it (see this file's head)"
        );
    }

    let wrong = |id: &str| {
        let i = rows.iter().position(|r| r.id == id).unwrap();
        drawn_water(offset(rows[i].anchor, moves[i])) != afloat[i]
    };
    let named = |id: &str, sea: bool| {
        let i = rows.iter().position(|r| r.id == id).unwrap();
        assert_eq!(afloat[i], sea, "{id}");
        assert!(!wrong(id), "{id}");
    };
    for id in ["north-foreland", "south-foreland", "lizard", "dungeness"] {
        named(id, false);
    }
    for id in ["beachy-head", "eddystone", "longships", "needles"] {
        named(id, true);
    }
    // Few are left on the wrong side: docks and rivers the game doesn't draw.
    let before = rows
        .iter()
        .zip(&afloat)
        .filter(|(r, sea)| drawn_water(r.anchor) != **sea)
        .count();
    let after = rows.iter().filter(|r| wrong(&r.id)).count();
    println!("{before} on the wrong side of the shore, {after} once moved");
    assert!(after * 8 < before, "{before}, then {after}");
}

#[test]
fn a_light_moves_to_its_own_side_of_the_shore() {
    // A shore along 50 N, the sea to its south.
    let water = |[lat, _]: [f64; 2]| lat < 50.0;
    let moved = |north: f64, style, sea| {
        let at = offset([50.0, 1.0], [0.0, north]);
        north + beside_the_shore(at, style, sea, &[], water)[1]
    };
    // Off a headland the shore has lost, onto land; from under a cliff, out to sea.
    assert!((150.0..=230.0).contains(&moved(-200.0, Style::Tower, false)));
    assert!((-230.0..=-150.0).contains(&moved(150.0, Style::Tower, true)));
    // A harbour's light keeps to the water's edge.
    assert!((-80.0..=-40.0).contains(&moved(60.0, Style::Harbour, true)));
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
fn a_light_is_not_moved_onto_another() {
    let water = |[lat, _]: [f64; 2]| lat < 50.0;
    let at = [50.001, 1.0];
    let place = |others: &[[f64; 2]]| {
        let by = beside_the_shore(at, Style::Harbour, true, others, water);
        offset(at, by)
    };
    let first = place(&[]);
    assert!(distance_m(place(&[first]), first) >= APART_M);
}
