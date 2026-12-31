use super::super::tests::at_lod;
use super::*;

fn stage(phase: &'static str, lod: Lod) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    build(&mut s, roof_park::PARK).unwrap();
    s.0.m
}

/// No child drew the same beast as another: every one has its own shape, colours and bits.
#[test]
fn the_carousels_thirty_six_beasts_all_differ() {
    let all = &critters::ALL;
    assert_eq!(all.len(), 3 * carousel::ROWS);
    for (i, a) in all.iter().enumerate() {
        for b in &all[..i] {
            assert!((a.0, a.1, a.2) != (b.0, b.1, b.2), "beast {i} is a twin");
        }
    }
    let spiders = |c: &&critters::Critter| c.2.contains(&critters::Bit::Spiders);
    assert_eq!(all.iter().filter(spiders).count(), 1);
}

/// None stands inside another as they go round.
#[test]
fn the_beasts_have_room() {
    let places: Vec<Vec2> = (0..critters::ALL.len())
        .map(|i| carousel::place(i).0)
        .collect();
    for (i, a) in places.iter().enumerate() {
        for b in &places[..i] {
            assert!(a.distance(*b) > 1.25, "beast {i} at {a} by {b}");
        }
    }
}

#[test]
fn only_the_park_of_1997_and_after_has_the_carousel() {
    let id = roof_park::PARK;
    let [before, after] = [1994, 2025].map(|year| at_lod(id, year, Lod::Full).triangles().count());
    assert!(after > before + 5_000, "{before} to {after}");
}

/// Trees grow on the roof or in the grove, clear of the halls.
#[test]
fn trees_stand_on_the_roof() {
    let trees = gardens::trees();
    let roof = [
        SOUTH.map(Vec2::from).to_vec(),
        NORTH.map(Vec2::from).to_vec(),
    ];
    assert!(trees.len() > 120, "{}", trees.len());
    for t in trees {
        let p = Vec2::new(t.x, t.z);
        let [x0, x1, z0, z1] = plant::GROVE;
        let grove = (x0..x1).contains(&p.x) && (z0..z1).contains(&p.y);
        assert!(grove || roof.iter().any(|r| within(r, p)), "a tree at {p}");
    }
}

/// The fly can come in at the end of either bridge.
#[test]
fn the_bridges_ends_are_open() {
    let m = stage("carousel", Lod::Full);
    for (x, y) in [(-266., COURTS_M), (261., LAWN_M)] {
        for z in (70..100).map(|z| z as f32) {
            let p = Vec3::new(x, y + 1.6, z);
            assert!(!m.colliders.iter().any(|c| c.hits(p, 0.3)), "shut at {p}");
        }
    }
}
