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
    ("lascaux", &["painted", "choked", "shown", "closed"]),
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
    let figures: Vec<&Figure> = [
        beasts::ALL,
        engraved::ALL,
        lascaux::ALL,
        painted::ALL,
        pinturas::ALL,
    ]
    .concat();
    assert_eq!(figures.len(), 24);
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

/// The fly goes in at Lascaux's mouth and on to the gallery's end at every stage, between solid
/// walls and under a solid roof.
#[test]
fn lascaux_opens_to_the_fly_from_its_mouth_to_the_gallery_s_end() {
    use crate::interiors::probe;
    for phase in ["painted", "choked", "shown", "closed"] {
        let model = site("lascaux", phase, Lod::Full);
        let way = [
            [0.0, 2.75, 34.0],
            [0.0, 2.75, 24.0],
            [0.0, 4.0, 12.0],
            [0.0, 4.0, -2.0],
            [0.0, 2.8, -8.0],
            [0.0, 2.6, -22.0],
        ]
        .map(Vec3::from);
        for leg in way.windows(2) {
            let hit = probe::blocked(&model, leg[0], leg[1]);
            assert_eq!(hit, None, "{phase}");
        }
        // Close to the bulls, and no farther; the roof and the hill's back hold too.
        let hall = Vec3::new(0.0, 3.5, 5.0);
        for side in [-1.0, 1.0] {
            let near = Vec3::new(2.8 * side, 3.5, 5.0);
            assert_eq!(probe::blocked(&model, hall, near), None, "{phase}");
            let into = Vec3::new(3.6 * side, 3.5, 5.0);
            assert!(probe::blocked(&model, hall, into).is_some(), "{phase}");
        }
        for out in [[0.0, 12.0, 5.0], [0.0, 3.5, -40.0]] {
            let hit = probe::blocked(&model, hall, Vec3::from(out));
            assert!(hit.is_some(), "{phase}: through the rock to {out:?}");
        }
    }
}

/// Every collider of the cave lies inside the hill that covers it.
#[test]
fn nothing_solid_sticks_out_of_lascaux_s_hill() {
    let model = site("lascaux", "painted", Lod::Full);
    let top = |z: f32| rock_top(&model, z);
    for b in &model.colliders {
        let z = b.centre.z.clamp(-29.0, 26.0);
        let over = b.centre.y + b.half.y - top(z);
        assert!(over < 1.3, "{:?} stands {over} m over the hill", b.centre);
    }
}

/// The highest drawn point of a model within a metre and a half of `z`, near its middle.
fn rock_top(model: &Model, z: f32) -> f32 {
    let mut top = 0f32;
    for (_, mesh) in model.looks() {
        let Some(bevy_mesh::VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(bevy_mesh::Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        for p in points {
            if (p[2] - z).abs() < 1.5 && p[0].abs() < 7.0 {
                top = top.max(p[1]);
            }
        }
    }
    top
}
