use super::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::transport::elevated::near_by;

const STREET_M: f64 = 10.0;
/// The size of the fly.
const FLY_M: f64 = 0.1;

fn all(year: i32) -> Vec<(&'static Station, Raised)> {
    let center = geo_to_render(latlon_to_geo(40.74, -73.95));
    let basis = RegionFrame { center }.basis();
    let year = CalendarYear(year);
    let ground = |_: DVec2| STREET_M;
    let decks = Decks::new(&basis, year, ground).expect("the lines");
    let found = near_by(&basis, year, DVec2::ZERO, 60_000.0);
    let raised = found.map(|(i, s, site)| (s, Raised::new(s, i, &site, &decks, ground)));
    raised.collect()
}

fn era(year: i32) -> Era {
    Era {
        year: CalendarYear(year),
    }
}

#[test]
fn every_station_stands_over_its_street() {
    let all = all(2026);
    assert!(all.len() > 145, "{}", all.len());
    for (station, raised) in &all {
        let name = &station.name;
        let street = STREET_M - raised.origin.y;
        // One stands on a bank, so low that people walk in; and without its hill, one lies low by
        // the way down into the tunnel.
        if raised.houses.is_empty() {
            assert!(["E 180 St", "4 Av-9 St"].contains(&name.as_str()), "{name}");
            continue;
        }
        assert_eq!(raised.houses.len(), station.rooms.len());
        assert_eq!(raised.climbs.len(), station.stairs.len());
        for house in &raised.houses {
            let over = f64::from(house.floor) - street;
            assert!(over > 0.05, "{name}: its house {over:.1} m over the street");
            for door in &house.doors {
                assert!(door.half < 1.3);
            }
        }
        let platforms: usize = raised.levels.iter().map(|l| l.platforms.len()).sum();
        assert!(platforms > 0 && raised.flights.len() >= raised.levels[0].platforms.len());
        for flight in &raised.flights {
            let slope = flight.rise / flight.run;
            assert!((0.3..0.72).contains(&slope), "{name}: {slope}");
        }
        for climb in &raised.climbs {
            let long = climb.landing.distance(climb.door);
            assert!(long < 60.0, "{name}: a bridge of {long:.0} m");
            let last = climb.flights[climb.flights.len() - 1];
            assert!((last.head().y - climb.floor).abs() < 0.01);
        }
    }
}

/// What is in the way of a fly from each point to the next.
fn blocked(solid: &[Obstacle], raised: &Raised, path: &[Vec3]) -> Option<(usize, Obstacle)> {
    let at = path.iter().map(|p| raised.origin + p.as_dvec3());
    let at: Vec<DVec3> = at.collect();
    at.array_windows().enumerate().find_map(|(i, &[a, b])| {
        let hit = solid.iter().find(|o| {
            o.ground_distance_within(a.truncate_xz(), a.distance(b) + 1.0)
                .is_some()
                && o.sweep(a, b, FLY_M).is_some()
        });
        hit.map(|o| (i, *o))
    })
}

trait Plan {
    fn truncate_xz(self) -> DVec2;
}

impl Plan for DVec3 {
    fn truncate_xz(self) -> DVec2 {
        DVec2::new(self.x, self.z)
    }
}

const EYES_M: f32 = 1.4;

#[test]
fn a_fly_gets_from_the_street_to_every_platform() {
    let mut failed = Vec::new();
    for (station, raised) in all(1950) {
        let (_, solid) = raised.build(station, era(1950), true, Vec3::Y);
        for (n, climb) in raised.climbs.iter().enumerate() {
            let mut path = Vec::new();
            for f in &climb.flights {
                path.extend([f.at(-1.0, 0.0, EYES_M), f.at(0.0, 0.0, EYES_M)]);
                path.push(f.at(f.run, 0.0, EYES_M));
            }
            path.push(up(climb.landing, climb.floor + EYES_M));
            let on = climb.door + (climb.door - climb.landing).normalize_or_zero() * 0.4;
            path.push(up(on, climb.floor + EYES_M));
            if let Some((leg, what)) = blocked(&solid, &raised, &path) {
                failed.push(format!("{} stair {n} leg {leg}: {what:?}", station.name));
            }
        }
        for (n, f) in raised.flights.iter().enumerate() {
            let path = [
                f.at(-1.2, 0.0, EYES_M),
                f.at(0.0, 0.0, EYES_M),
                f.at(f.run, 0.0, EYES_M),
                f.at(f.run + 1.2, 0.0, EYES_M),
            ];
            if let Some((leg, what)) = blocked(&solid, &raised, &path) {
                failed.push(format!("{} flight {n} leg {leg}: {what:?}", station.name));
            }
        }
    }
    let first = failed.iter().take(12).cloned().collect::<Vec<_>>();
    assert!(failed.is_empty(), "{}:\n{}", failed.len(), first.join("\n"));
}

#[test]
fn trains_run_clear_of_everything() {
    let mut failed = Vec::new();
    for (station, raised) in all(2026) {
        let (_, solid) = raised.build(station, era(2026), true, Vec3::Y);
        for level in &raised.levels {
            for &track in &level.tracks {
                let stops = level.axis.stops(0.5, level.axis.length() - 0.5, 20.0);
                for &[a, b] in stops.array_windows() {
                    let [a, b] = [a, b].map(|s| {
                        raised.origin + up(level.axis.at(s, track), level.rails + 2.4).as_dvec3()
                    });
                    let hit = solid.iter().find(|o| o.sweep(a, b, 1.3).is_some());
                    if let Some(what) = hit {
                        failed.push(format!("{} track {track}: {what:?}", station.name));
                    }
                }
            }
        }
    }
    let first = failed.iter().take(12).cloned().collect::<Vec<_>>();
    assert!(failed.is_empty(), "{}:\n{}", failed.len(), first.join("\n"));
}

#[test]
fn from_far_off_it_is_plain() {
    let (station, raised) = all(2026).swap_remove(20);
    let count = |near| {
        let (model, _) = raised.build(station, era(2026), near, Vec3::Y);
        let glow = model.glow.map_or(0, |m| m.count_vertices());
        (model.body.count_vertices(), glow)
    };
    let (near, far) = (count(true), count(false));
    assert!(near.0 > 3 * far.0 && far.0 < 20_000, "{near:?} {far:?}");
    assert!(near.0 < 150_000 && far.1 > 0);
}

#[test]
fn clocks_hang_clear_over_the_elevated_platforms() {
    let mut without = Vec::new();
    for (station, raised) in all(2026) {
        assert!(raised.clocks(era(1991)).is_empty());
        let clocks = raised.clocks(era(2026));
        let platforms: usize = raised.levels.iter().map(|l| l.platforms.len()).sum();
        if clocks.len() < platforms {
            without.push(station.name.as_str());
        }
        for platform in &clocks {
            let [level, _] = platform.platform;
            let floor = raised.levels[level].rails + TOP_M;
            assert!(platform.lowest() > floor + 2.1, "{}", station.name);
        }
    }
    assert!(without.len() < 8, "{without:?}");
}

#[test]
fn elevated_platforms_have_benches_and_waiters_when_near() {
    for year in [1950, 2026] {
        let mut with_people = 0usize;
        let mut total_heads = 0usize;
        for (station, raised) in all(year) {
            let (far, _) = raised.build(station, era(year), false, Vec3::Y);
            assert!(far.people.is_none(), "{}", station.name);
            let (near, _) = raised.build(station, era(year), true, Vec3::Y);
            let Some(people) = near.people else {
                continue;
            };
            with_people += 1;
            total_heads += people.heads.len() + people.movers.len();
            if !people.heads.is_empty() {
                assert!(people.bodies.count_vertices() > 0);
            }
            assert!(!people.slots.is_empty());
            for slot in &people.slots {
                let a = Vec2::new(slot.origin.x, slot.origin.z) + slot.face * 0.36;
                let b = a + slot.face * 0.5;
                assert!(
                    raised.clear_walk(a, b, slot.origin.y),
                    "{}: blocked in front of bench slot",
                    station.name
                );
            }
        }
        assert!(
            with_people > 100 && total_heads > 200,
            "{year}: {with_people} stations, {total_heads} heads"
        );
    }
}
