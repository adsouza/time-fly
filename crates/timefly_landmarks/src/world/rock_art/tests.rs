//! Checks on the rock art: figures that fill cleanly, walls the fly can reach, and colours that
//! age.
use super::figures::{Figure, rounded};
use super::*;
use crate::models::Collider;
use crate::parts::triangulate;

const SITES: &[(&str, &[&str])] = &[
    ("dabous-giraffes", &["fresh", "worn"]),
    ("cueva-de-las-manos", &["hunts", "hands", "signs"]),
    ("fariseu-aurochs", &["fresh", "worn"]),
    ("qurta-aurochs", &["fresh", "worn"]),
    ("jebel-misma-camels", &["fresh", "worn"]),
    ("sefar-great-god", &["fresh", "worn"]),
    ("laas-geel", &["fresh", "worn"]),
    ("fate-bell-shelter", &["fresh", "worn"]),
    ("vitlycke-carvings", &["fresh", "worn", "painted"]),
];

fn site(id: &str, phase: &str, lod: Lod) -> Model {
    crate::world::build(id, Some(phase), None, lod).unwrap()
}

fn solid(boxes: &[Collider], p: Vec3) -> bool {
    boxes
        .iter()
        .any(|b| (p - b.centre).abs().cmple(b.half).all())
}

/// An outline that crosses itself runs out of ears and leaves a hole.
#[test]
fn every_outline_fills_completely() {
    let figures: Vec<&Figure> = [beasts::ALL, engraved::ALL, painted::ALL, pinturas::ALL].concat();
    assert_eq!(figures.len(), 20);
    for (f, figure) in figures.iter().enumerate() {
        for outline in figure.fills {
            let points: Vec<Vec2> = outline.iter().map(|p| Vec2::from(*p)).collect();
            let edge = rounded(&points, true, 3);
            assert_eq!(
                triangulate(&edge).len(),
                edge.len() - 2,
                "figure {f}: {outline:?}"
            );
        }
    }
}

/// The figures show only close to, and each stage looks different from the last.
#[test]
fn figures_are_drawn_close_up_and_age_with_their_stage() {
    for (id, phases) in SITES {
        let mut seen = Vec::new();
        for phase in *phases {
            let looks = |lod| -> Vec<_> {
                let model = site(id, phase, lod);
                model.looks().into_iter().map(|(l, _)| l.colour).collect()
            };
            let (full, mid) = (looks(Lod::Full), looks(Lod::Mid));
            let ink: Vec<Colour> = full.into_iter().filter(|c| !mid.contains(c)).collect();
            assert!(!ink.is_empty(), "{id} {phase}: no figures");
            assert!(
                !seen.contains(&ink),
                "{id} {phase}: same as an earlier stage"
            );
            seen.push(ink);
        }
    }
}

/// The fly can hang in front of each painted wall, and the wall behind it is solid.
#[test]
fn shelters_are_open_to_the_fly_and_backed_by_rock() {
    // Each site's point on its wall (x, y, z).
    for (id, phase, at) in [
        ("cueva-de-las-manos", "hands", [0.0, 2.5, -3.0]),
        ("cueva-de-las-manos", "hands", [-20.0, 2.5, 8.4]),
        ("sefar-great-god", "fresh", [0.0, 2.0, -6.0]),
        ("laas-geel", "fresh", [1.0, 2.0, 4.0]),
        ("fate-bell-shelter", "fresh", [0.0, 2.5, 1.0]),
        ("jebel-misma-camels", "fresh", [0.0, 38.0, 9.0]),
        ("qurta-aurochs", "fresh", [0.0, 4.0, 7.0]),
    ] {
        let boxes = site(id, phase, Lod::Full).colliders;
        let wall = Vec3::from(at);
        for out in [0.15, 0.6, 1.5] {
            assert!(
                !solid(&boxes, wall + Vec3::Z * out),
                "{id}: blocked {out} m out"
            );
        }
        assert!(solid(&boxes, wall - Vec3::Z * 0.3), "{id}: hollow wall");
    }
}
