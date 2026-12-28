use super::super::tests::at_lod;
use super::*;

const ID: &str = "newyorkcity-river-run";

#[test]
fn the_playground_keeps_inside_its_plot() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = at_lod(ID, 2026, lod);
        let [lo, hi] = m
            .triangles()
            .flatten()
            .fold([Vec3::MAX, Vec3::MIN], |[lo, hi], p| [lo.min(p), hi.max(p)]);
        let half = Vec2::new(34., 24.5);
        let far = lo.xz().abs().max(hi.xz().abs());
        assert!(far.cmple(half).all(), "{lod:?}: {lo} to {hi}");
        assert!((hi.y - 10.6).abs() < 0.7, "{lod:?}: {}", hi.y);
    }
    let m = at_lod(ID, 2026, Lod::Full);
    let n = m.triangles().count();
    assert!(n < 65_000, "{n} triangles");
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
}

/// The river runs unbroken from the basin to the harbour, as long as the plan has it.
#[test]
fn the_river_joins_the_fountain_to_the_harbor() {
    let line = course(6);
    let long: f32 = line.windows(2).map(|p| p[0].0.distance(p[1].0)).sum();
    assert!((long - 36.5).abs() < 1.5, "{long}");
    let (mouth, head) = (line[0].0, line[line.len() - 1].0);
    assert!((mouth.distance(HARBOR) - HARBOR_M).abs() < 0.4);
    assert!((head.distance(SPRING) - BASIN_M).abs() < 0.4);
    let turns = line.windows(2).filter(|p| p[0].1.y * p[1].1.y < 0.).count();
    assert!(turns >= 6, "{turns}: it winds");
}

#[test]
fn the_fountain_throws_a_fan_and_the_swings_hang_clear() {
    let m = at_lod(ID, 2026, Lod::Full);
    assert_eq!(m.jets.len(), 80);
    assert!(m.jets.iter().all(|j| j.nozzle == Nozzle::Fan));
    assert_eq!(m.swings.len(), 12);
    assert_eq!(
        m.swings.iter().filter(|w| w.seat == Seat::Bucket).count(),
        4
    );
    for pair in m.swings.windows(2) {
        assert!(pair[0].pivot.distance(pair[1].pivot) > 1.3);
    }
}

/// Dragon, fish, turtle and river god all stand out of the ground where they should.
#[test]
fn the_sand_pit_has_its_figures() {
    for (name, at) in [
        ("the dragon's back", Vec3::new(1.95, 0.6, -0.6)),
        ("its head", Vec3::new(-1.55, 1.0, -4.45)),
        ("the fish", Vec3::new(1.75, 0.3, 2.9)),
        ("the turtle", Vec3::new(1.5, 0.3, 4.5)),
        ("the river god", Vec3::new(-2.5, 1.1, 0.25)),
    ] {
        assert!(sandpit::solid(at) < 0., "{name} is missing");
    }
    let sand = Vec3::new(-0.4, 0.3, 0.);
    assert!(sandpit::solid(sand) > 0.5, "the sand is covered");
}
