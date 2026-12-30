use super::super::tests::{at, occupied};
use super::ground::{Land, WATER_M};
use super::*;

fn land(site: &str, phase: &str) -> Land {
    let tract = &SURVEY.sites[site];
    Land::new(&tract.ground[phase], tract.size)
}

/// The spots are metres from each site's centre, east and south.
#[test]
fn the_bathing_moves_from_the_plant_to_the_spa() {
    let (old, now) = (land("svartsengi", "1987"), land("svartsengi", "today"));
    // Where people first bathed, a power hall stands today.
    let first = Vec2::new(0., -70.);
    assert!(old.wet(first) && !now.wet(first));
    assert!(!occupied(&at("svartsengi", 1991), 0., 12., -70.));
    assert!(occupied(&at("svartsengi", 2026), 0., 12., -70.));
    // The lagoon before the spa, and the hotel in lava that was bare in 1991.
    assert!(land("blue-lagoon", "today").wet(Vec2::new(-90., 110.)));
    assert!(occupied(&at("blue-lagoon", 2026), 227., 5., 0.));
    assert!(!occupied(&at("blue-lagoon", 1991), 227., 5., 0.));
}

#[test]
fn every_character_of_the_survey_has_its_place() {
    for (id, tract) in &SURVEY.sites {
        for (phase, grid) in &tract.ground {
            let land = Land::new(grid, tract.size);
            let [l, w] = tract.size.map(|v| v / 2.);
            // The land sinks into the plain at the outer edge; the neighbours carry on the rest.
            for corner in [Vec2::new(-l, -w), Vec2::new(l, w), Vec2::new(-l, w)] {
                let y = land.height(corner);
                assert!((0. ..14.).contains(&y), "{id} {phase} {corner} {y}");
            }
        }
    }
}

/// The ground runs on over the line between two sites, or a cliff would stand along it.
#[test]
fn neighbouring_sites_meet_on_one_ground() {
    // Two sites, and the vector from the first one's centre to the second's.
    let pairs = [
        ("blue-lagoon", "svartsengi", [610., 190.]),
        ("blue-lagoon", "blue-lagoon-north-barrier", [-190., -410.]),
        ("blue-lagoon", "blue-lagoon-west-barrier", [-460., 50.]),
        (
            "blue-lagoon-north-barrier",
            "blue-lagoon-west-barrier",
            [-270., 460.],
        ),
    ];
    for (a, b, off) in pairs {
        let (first, second, off) = (land(a, TODAY), land(b, TODAY), Vec2::from(off));
        let [p, q] = [a, b].map(|id| Vec2::from(SURVEY.sites[id].size) / 2.);
        let (lo, hi) = ((off - q).max(-p), (off + q).min(p));
        assert!(
            (hi - lo).min_element().abs() < 1e-3,
            "{a} and {b} share a line"
        );
        for k in 0..=20 {
            let at = lo.lerp(hi, k as f32 / 20.);
            let (y, z) = (first.height(at), second.height(at - off));
            assert!((y - z).abs() < 0.05, "{a} {b} {at}: {y} and {z}");
        }
    }
}

#[test]
fn the_barrier_stands_over_the_lagoon_and_the_new_lava_behind_it() {
    let west = land("blue-lagoon-west-barrier", TODAY);
    // The crest 40 m south of the site's middle, west of the Retreat.
    let crest = (0..18)
        .map(|k| west.height(Vec2::new(k as f32 * 5., 40.)))
        .fold(0., f32::max);
    assert!(crest > WATER_M + 8., "{crest}");
    let flow = west.height(Vec2::new(20., -100.));
    assert!((WATER_M + 2.5..crest).contains(&flow), "{flow}");
}

/// They bathe in the lagoon that was open in each age, and nowhere else.
#[test]
fn bathers_come_to_the_lagoon_of_their_day() {
    for (id, year, phase, some) in [
        ("svartsengi", 1991, "1987", true),
        ("svartsengi", 2026, "today", false),
        ("blue-lagoon", 1991, "1987", false),
        ("blue-lagoon", 2026, "today", true),
    ] {
        let (all, land) = (at(id, year).bathers, land(id, phase));
        let count = if some { 20..130 } else { 0..1 };
        assert!(count.contains(&all.len()), "{id} {year}: {}", all.len());
        for one in all {
            assert!(land.wet(one.at.xz()), "{id} {year}: {one:?} is ashore");
        }
    }
}
