use super::*;
use crate::deep_time::YearsBp;
use crate::landmarks::{near, standing_at};

fn entry(id: &str) -> &'static Entry {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .expect("a narrow land entry")
}

#[test]
fn the_shipped_strips_parse_as_generic_entries_on_the_water() {
    let t = shipped();
    assert!(t.entries.len() >= 3);
    assert!(t.entries.iter().all(is_narrow_land));
    // None shares an ID with a named landmark.
    let named = table::shipped();
    assert!(
        t.entries
            .iter()
            .all(|e| named.entries.iter().all(|n| n.id != e.id))
    );
}

#[test]
fn each_strip_stands_from_its_year() {
    let at = |id: &str, year: i32| standing_at(entry(id), YearsBp::of_year(year)).is_some();
    assert!(!at("houtribdijk", 1929) && at("houtribdijk", 1991));
    let afsluitdijk = table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "afsluitdijk")
        .unwrap();
    assert_eq!(afsluitdijk.rank, 72);
    assert!(standing_at(afsluitdijk, YearsBp::of_year(1929)).is_none());
    assert_eq!(
        standing_at(afsluitdijk, YearsBp::of_year(1932))
            .unwrap()
            .model(),
        "causeway"
    );
    assert!(at("roosevelt-island", 1526) && at("roosevelt-island", 2026));
    // Kai Tak's runway once the airport closed; while it ran, the airport graded its strip.
    assert!(!at("kai-tak-runway", 1991) && at("kai-tak-runway", 2026));
}

#[test]
fn the_delta_works_span_the_1958_to_1997_construction_program() {
    let works = table::shipped()
        .entries
        .iter()
        .filter(|e| e.rank == 84)
        .collect::<Vec<_>>();
    assert_eq!(works.len(), 13);
    for (year, count) in [(1929, 0), (1958, 1), (1991, 11), (2026, 13)] {
        assert_eq!(
            works
                .iter()
                .filter(|e| standing_at(e, YearsBp::of_year(year)).is_some())
                .count(),
            count
        );
    }
}

#[test]
fn a_ranked_entry_is_no_generic_one_and_narrow_land_never_captions() {
    let ranked = r#"{"version": 1, "entries": [{"id": "x", "rank": 3, "group": "x", "name": "X",
        "category": "bridge", "anchor": [0, 0], "yaw_deg": 0, "footprint": {"rect": [10, 10]},
        "ground": {"kind": "fixed", "shoulder_m": 0, "height_m": 0}, "tier": 2,
        "kind": "schematic", "stages": [{"from": 1900, "state": "built", "model": "petronas",
        "params": {}, "caption": "c", "sources": ["s"]}]}]}"#;
    assert!(table::Table::parse_generic(ranked).is_err());
    let generic = ranked.replace("\"rank\": 3", "\"rank\": 0");
    assert!(table::Table::parse_generic(&generic).is_ok());
    assert!(table::Table::parse(&generic).is_err());
    // Captions come from the named table alone.
    let [lat, lon] = entry("houtribdijk").anchor;
    let geo = crate::geo::latlon_to_geo(lat, lon);
    assert!(
        near(geo, YearsBp::of_year(1991))
            .iter()
            .all(|n| !is_narrow_land(n.entry))
    );
}

/// Tenochtitlan's causeways, and the arms that part from the southern one at its fork.
const TENOCHTITLAN: [&str; 5] = [
    "tenochtitlan-tlacopan-causeway",
    "tenochtitlan-tepeyac-causeway",
    "tenochtitlan-iztapalapa-causeway",
    "tenochtitlan-iztapalapa-causeway-east",
    "tenochtitlan-coyoacan-causeway",
];
const FORK_ARMS: [&str; 2] = [
    "tenochtitlan-iztapalapa-causeway-east",
    "tenochtitlan-coyoacan-causeway",
];

#[test]
fn tenochtitlans_causeways_stand_from_the_1430s_until_the_lake_drains() {
    let at = |id: &str, year: i32| standing_at(entry(id), YearsBp::of_year(year)).is_some();
    for id in TENOCHTITLAN {
        assert!(
            !at(id, 1350) && at(id, 1450) && at(id, 1526) && !at(id, 1776),
            "{id}"
        );
    }
    // Nezahualcóyotl's dike was finished about 1453, after the 1450 stop, and stands broken
    // at 1526: Cortés breached it in several places in 1521 to let his brigantines through.
    let dike = "nezahualcoyotl-dike";
    assert!(!at(dike, 1450) && at(dike, 1526) && !at(dike, 1776));
    let breaches = |id: &str, year: i32| {
        let stage = standing_at(entry(id), YearsBp::of_year(year)).expect("standing");
        match &stage.params {
            crate::landmarks::params::Params::Causeway(p) => (stage.state, p.breaches.len()),
            _ => panic!("{id} is a causeway"),
        }
    };
    assert_eq!(breaches(dike, 1500), (table::State::Built, 0));
    let (state, n) = breaches(dike, 1526);
    assert!(state == table::State::Ruined && n >= 3, "{state:?} {n}");
    // The causeways themselves stayed in use, whole.
    for id in TENOCHTITLAN {
        assert_eq!(breaches(id, 1526).1, 0, "{id}");
    }
}

/// The course's points `[x, z, top]` as `[lat, lon]`, on the plane tangent at the anchor
/// (the courses are a few kilometres long).
fn course_latlon(e: &Entry) -> Vec<(f64, f64)> {
    use crate::landmarks::params::Params;
    let Params::Causeway(p) = &e.stages[0].params else {
        panic!("{} is a causeway", e.id);
    };
    let [lat0, lon0] = e.anchor;
    let (sin, cos) = e.yaw_deg.to_radians().sin_cos();
    let m = 111_195.0;
    p.course_m
        .iter()
        .map(|&[x, z, _]| {
            let (x, z) = (f64::from(x), f64::from(z));
            let (east, north) = (x * sin + z * cos, x * cos - z * sin);
            (
                lat0 + north / m,
                lon0 + east / (m * lat0.to_radians().cos()),
            )
        })
        .collect()
}

/// Whether `(lat, lon)` lies on Lake Texcoco's water before the Desagüe, as the historical
/// lakes table draws it (inside its shore, outside its islands). Read from the table's file:
/// landmarks don't reach into hydrology.
fn on_lake_texcoco((lat, lon): (f64, f64)) -> bool {
    static LAKE: LazyLock<serde_json::Value> = LazyLock::new(|| {
        let all: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../data/hydrology/historical_lakes.json"
        ))
        .expect("the historical lakes table is JSON");
        all["lakes"]
            .as_array()
            .and_then(|l| l.iter().find(|l| l["id"] == "texcoco-pre-1650"))
            .expect("Lake Texcoco before 1650")
            .clone()
    });
    let inside = |ring: &serde_json::Value| {
        let ring: Vec<[f64; 2]> = serde_json::from_value(ring.clone()).expect("a ring");
        let mut inside = false;
        for (i, &[a0, b0]) in ring.iter().enumerate() {
            let [a1, b1] = ring[(i + 1) % ring.len()];
            if (a0 > lat) != (a1 > lat) && b0 + (lat - a0) * (b1 - b0) / (a1 - a0) > lon {
                inside = !inside;
            }
        }
        inside
    };
    let holes = LAKE["holes"].as_array().expect("the lake's islands");
    inside(&LAKE["ring"]) && !holes.iter().any(inside)
}

#[test]
fn tenochtitlans_causeways_reach_the_drawn_land_and_bridge_their_cuts_over_water() {
    use crate::landmarks::params::Params;
    let wet = on_lake_texcoco;
    let fork = *course_latlon(entry("tenochtitlan-iztapalapa-causeway"))
        .last()
        .unwrap();
    for id in TENOCHTITLAN.iter().chain(&["nezahualcoyotl-dike"]) {
        let e = entry(id);
        let course = course_latlon(e);
        let (first, last) = (course[0], *course.last().unwrap());
        if FORK_ARMS.contains(id) {
            // An arm starts at the fork, beside the southern causeway's end.
            let apart = (first.0 - fork.0).hypot((first.1 - fork.1) * 0.94) * 111_195.0;
            assert!(apart < 15.0, "{id}: {apart} m from the fork");
        } else {
            assert!(!wet(first), "{id} starts on land");
        }
        if *id == "tenochtitlan-iztapalapa-causeway" {
            assert!(
                wet(last),
                "the southern causeway ends at its fork, in the lake"
            );
        } else {
            assert!(!wet(last), "{id} ends on land");
        }
        let Params::Causeway(p) = &e.stages[0].params else {
            unreachable!()
        };
        assert!(!p.bridges.is_empty(), "{id} has its cuts");
        // Its bridges and, at any stage, its breaches cut the bank over water.
        let breaches = e.stages.iter().flat_map(|s| match &s.params {
            Params::Causeway(p) => p.breaches.clone(),
            _ => vec![],
        });
        for [a, b] in p.bridges.iter().copied().chain(breaches) {
            let (a, b) = (course[a as usize], course[b as usize]);
            assert!(
                wet(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)),
                "{id}: a cut on land"
            );
        }
    }
}

/// The narrow land and landmarks of a region centred on Ellis Island at `year`.
fn ellis(year: i32) -> (Placed, Vec<Placed>) {
    let [lat, lon] = entry("ellis-island").anchor;
    let centre = crate::geo::geo_to_render(crate::geo::latlon_to_geo(lat, lon));
    let spec = crate::region::grid::RegionSpec::new(centre, YearsBp::of_year(year), 0);
    let all = crate::landmarks::for_region(&spec);
    let island = all.iter().find(|l| l.entry.id == "ellis-island").unwrap();
    (island.clone(), all)
}

fn acres(island: &Placed) -> f32 {
    let Params::NarrowIsland(p) = &island.stage.params else {
        panic!("an island");
    };
    let s = &p.shore_m;
    let twice: f32 = (0..s.len())
        .map(|i| (s[i], s[(i + 1) % s.len()]))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum();
    twice.abs() / 2. / 4046.86
}

#[test]
fn ellis_island_grows_to_its_recorded_size() {
    for (year, want) in [
        (1526, 3.3),
        (1857, 3.3),
        (1900, 16.5),
        (1929, 25.6),
        (1950, 27.5),
        (2026, 27.5),
    ] {
        let got = acres(&ellis(year).0);
        assert!((got - want).abs() < 0.3, "{year}: {got} acres, not {want}");
    }
}

#[test]
fn ellis_islands_ferry_slip_is_water_and_its_station_stands_on_its_ground() {
    let (island, all) = ellis(1950);
    let ground = |x: f64, z: f64| {
        let at = island.centre + island.axis * x + island.axis.perp() * z;
        island_ground_m(&island, at)
    };
    assert_eq!(ground(0., -120.), Some(2.5));
    assert_eq!(ground(0., 120.), Some(2.5));
    assert_eq!(ground(60., 0.), None, "the ferry slip");
    assert_eq!(ground(400., 0.), None, "the harbour");
    let station = all
        .iter()
        .find(|l| l.entry.id == "newyorkcity-ellis-island-national-museum-of-immigration")
        .unwrap();
    assert!(!is_island(station) && island_ground_m(station, station.centre).is_none());
    for [x, z] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
        let corner = station.centre
            + station.axis * (x * station.half.x)
            + station.axis.perp() * (z * station.half.y);
        assert_eq!(island_ground_m(&island, corner), Some(2.5));
    }
    assert_eq!(station.ground().1, Some(2.5));
}
