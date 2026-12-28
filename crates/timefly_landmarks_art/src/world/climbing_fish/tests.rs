use super::super::tests::at_lod;
use super::*;
use crate::interiors::probe::{blocked, hits};

const STURGEONS: &str = "newyorkcity-pier-26-sturgeons";
const PIPEFISH: &str = "newyorkcity-chelsea-pipefish";

fn bounds(m: &Model) -> [Vec3; 2] {
    m.triangles()
        .flatten()
        .fold([Vec3::MAX, Vec3::MIN], |[lo, hi], p| [lo.min(p), hi.max(p)])
}

#[test]
fn both_playgrounds_keep_inside_their_plots() {
    for (id, half, top) in [
        (STURGEONS, Vec2::new(16.5, 12.5), 9.3),
        (PIPEFISH, Vec2::new(12.5, 13.0), 7.6),
    ] {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = at_lod(id, 2026, lod);
            let [lo, hi] = bounds(&m);
            assert!(
                lo.xz().abs().max(hi.xz().abs()).cmple(half).all(),
                "{id}: {lo} to {hi}"
            );
            assert!((hi.y - top).abs() < 0.35, "{id} {lod:?}: {}", hi.y);
        }
        let m = at_lod(id, 2026, Lod::Full);
        assert!(m.triangles().count() < 30_000);
        assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
    }
}

#[test]
fn the_fish_are_as_long_as_their_makers_say() {
    let [atlantic, shortnose, pipefish] = hulls();
    assert!(
        (atlantic.length() - 24.).abs() < 2.5,
        "{}",
        atlantic.length()
    );
    assert!(
        (shortnose.length() - 14.8).abs() < 2.,
        "{}",
        shortnose.length()
    );
    assert!(
        (18. ..36.).contains(&pipefish.length()),
        "{}",
        pipefish.length()
    );
}

fn hulls() -> [Hull; 3] {
    [
        sturgeons::atlantic(),
        sturgeons::shortnose(),
        pipefish::fish(),
    ]
}

#[test]
fn the_fly_can_go_along_the_inside_of_each_fish() {
    let [atlantic, shortnose, pipefish] = hulls();
    for (id, fish, [from, to]) in [
        (STURGEONS, &atlantic, [0.2, 0.75]),
        (STURGEONS, &shortnose, [0.3, 0.7]),
        (PIPEFISH, &pipefish, [0.3, 0.75]),
    ] {
        let m = at_lod(id, 2026, Lod::Full);
        let at = |k: usize| fish.frame(from + (to - from) * k as f32 / 20.).at;
        for k in 0..20 {
            assert_eq!(blocked(&m, at(k), at(k + 1)), None, "{id} at {k}");
        }
        let skin = fish.skin(0.45, 0.02, 0.);
        assert!(hits(&m.colliders, skin, 0.1), "{id}'s back is open");
    }
}

#[test]
fn a_door_leads_into_the_atlantic_sturgeon() {
    let m = at_lod(STURGEONS, 2026, Lod::Full);
    let fish = sturgeons::atlantic();
    let inside = fish.frame(0.345).at;
    let outside = fish.skin(0.345, 0.3, 1.2);
    assert_eq!(blocked(&m, inside, outside), None);
}

#[test]
fn a_place_outside_an_outline_moves_to_its_edge() {
    let square = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
    assert_eq!(kept_in(Vec2::new(0.4, 0.6), &square), Vec2::new(0.4, 0.6));
    assert_eq!(kept_in(Vec2::new(3., 0.5), &square), Vec2::new(1., 0.5));
}
