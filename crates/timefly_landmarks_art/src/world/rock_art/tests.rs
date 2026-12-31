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
    ("huashan", &["begun", "fresh", "worn"]),
    ("cerro-pintado", &["fresh", "worn"]),
    ("cueva-pintada", &["begun", "fresh", "worn"]),
    ("bangudae", &["begun", "fresh", "worn"]),
    ("cerro-azul-lindosa", &["begun", "fresh", "worn"]),
    ("game-pass-shelter", &["begun", "fresh", "worn"]),
    ("bhimbetka", &["begun", "fresh", "worn"]),
    ("boqueirao-da-pedra-furada", &["fresh", "worn"]),
    ("twyfelfontein", &["fresh", "worn"]),
    ("naquane", &["begun", "fresh", "worn"]),
    ("gobustan-petroglyphs", &["begun", "fresh", "worn"]),
    ("tamgaly", &["begun", "fresh", "worn"]),
    ("tsagaan-salaa", &["begun", "fresh", "worn"]),
    ("manda-gueli", &["begun", "fresh", "worn"]),
    ("uan-muhuggiag", &["begun", "herds", "fresh", "worn"]),
    ("jubbah-petroglyphs", &["herds", "caravans", "worn"]),
    ("hima-petroglyphs", &["herds", "caravans", "worn"]),
    ("chentcherere-shelter", &["begun", "fresh", "worn"]),
    ("nswatugi-cave", &["fresh", "worn"]),
    ("tsodilo-hills", &["fresh", "worn"]),
    ("lascaux", &["painted", "choked", "shown", "closed"]),
    ("cosquer", &["painted", "sealed", "flooded"]),
    ("chauvet-cave", &["painted", "sealed", "found"]),
    ("hohle-fels", &["cave", "dig"]),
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
        acacus::ALL,
        arabian::ALL,
        baja::ALL,
        bangudae::ALL,
        beasts::ALL,
        camonica::ALL,
        capivara::ALL,
        chauvet::ALL,
        cosquer::ALL,
        engraved::ALL,
        ennedi::ALL,
        game_pass::ALL,
        gobustan::ALL,
        huashan::ALL,
        lascaux::ALL,
        lindosa::ALL,
        painted::ALL,
        pintado::ALL,
        pinturas::ALL,
        southern::ALL,
        tamgaly::ALL,
        twyfel::ALL,
    ]
    .concat();
    assert_eq!(figures.len(), 86);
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
        ("jubbah-petroglyphs", "worn", [0.0, 4.0, 7.0]),
        ("hima-petroglyphs", "worn", [0.0, 4.0, 7.0]),
        ("huashan", "fresh", [0.0, 32.0, 23.25]),
        ("cueva-pintada", "fresh", [0.0, 12.0, -1.0]),
        ("cueva-pintada", "fresh", [70.0, 12.0, 0.5]),
        ("bangudae", "fresh", [0.0, 5.0, 5.8]),
        ("game-pass-shelter", "fresh", [0.0, 5.0, 7.0]),
        ("gobustan-petroglyphs", "fresh", [0.0, 5.0, 4.14]),
        ("tamgaly", "fresh", [0.0, 5.0, 5.2]),
        ("manda-gueli", "fresh", [0.0, 19.0, 8.5]),
        ("uan-muhuggiag", "fresh", [0.0, 3.0, 6.6]),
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

/// Slabs and leaning walls slope, so their boxes step: the fly still
/// comes within two metres of the figures and not through them.
#[test]
fn sloping_walls_let_the_fly_near_and_stop_it() {
    for (id, at, out) in [
        (
            "cerro-pintado",
            [0.0, 78.0, 90.5],
            Vec3::new(0.0, 0.56, 0.83),
        ),
        ("cerro-azul-lindosa", [0.0, 8.1, 22.0], Vec3::Z),
        ("bhimbetka", [0.0, 4.35, 3.65], Vec3::Z),
        ("boqueirao-da-pedra-furada", [0.0, 5.0, 15.0], Vec3::Z),
        (
            "twyfelfontein",
            [0.0, 2.85, 2.3],
            Vec3::new(0.0, 0.48, 0.88),
        ),
        ("tsagaan-salaa", [0.0, 3.0, 3.1], Vec3::new(0.0, 0.53, 0.85)),
        ("naquane", [0.0, 2.75, 1.4], Vec3::new(0.0, 0.9, 0.44)),
    ] {
        let boxes = site(id, "fresh", Lod::Full).colliders;
        let wall = Vec3::from(at);
        assert!(!solid(&boxes, wall + out * 2.0), "{id}: blocked");
        assert!(solid(&boxes, wall - out * 2.0), "{id}: hollow");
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

/// The fly goes in at Cosquer's mouth and down the chamber at every stage, over the water once
/// the sea is in it, between solid walls and under a solid roof.
#[test]
fn cosquer_opens_to_the_fly_from_its_mouth_to_the_chamber_s_end() {
    use crate::interiors::probe;
    for (phase, floor) in [("painted", 0.65), ("sealed", 0.65), ("flooded", 2.25)] {
        let model = site("cosquer", phase, Lod::Full);
        let way = [
            [0.0, 3.4, 38.0],
            [0.0, 3.4, 26.0],
            [0.0, 4.0, 13.0],
            [0.0, 4.0, -12.0],
        ]
        .map(Vec3::from);
        for leg in way.windows(2) {
            assert_eq!(probe::blocked(&model, leg[0], leg[1]), None, "{phase}");
        }
        let hall = Vec3::new(0.0, 4.0, 2.0);
        for side in [-1.0, 1.0] {
            let near = Vec3::new(6.3 * side, 4.0, 2.0);
            assert_eq!(probe::blocked(&model, hall, near), None, "{phase}");
            let into = Vec3::new(7.4 * side, 4.0, 2.0);
            assert!(probe::blocked(&model, hall, into).is_some(), "{phase}");
        }
        for out in [[0.0, 14.0, 2.0], [0.0, 4.0, -36.0], [0.0, floor - 0.2, 2.0]] {
            let hit = probe::blocked(&model, hall, Vec3::from(out));
            assert!(hit.is_some(), "{phase}: through the rock to {out:?}");
        }
        let low = Vec3::new(0.0, floor + 0.3, 2.0);
        assert_eq!(probe::blocked(&model, hall, low), None, "{phase}");
    }
}

/// The fly goes in at Chauvet's mouth and down the hall at every stage, over the fallen rocks once
/// they lie there.
#[test]
fn chauvet_opens_to_the_fly_from_its_mouth_to_the_hall_s_end() {
    use crate::interiors::probe;
    for phase in ["painted", "sealed", "found"] {
        let model = site("chauvet-cave", phase, Lod::Full);
        let way = [
            [0.0, 3.4, 40.0],
            [0.0, 3.4, 26.0],
            [0.0, 3.8, 13.0],
            [0.0, 3.8, -12.0],
        ]
        .map(Vec3::from);
        for leg in way.windows(2) {
            assert_eq!(probe::blocked(&model, leg[0], leg[1]), None, "{phase}");
        }
        let hall = Vec3::new(0.0, 3.8, 2.0);
        for out in [
            [-7.6, 3.8, 2.0],
            [7.6, 3.8, 2.0],
            [0.0, 12.0, 2.0],
            [0.0, 3.8, -36.0],
        ] {
            let hit = probe::blocked(&model, hall, Vec3::from(out));
            assert!(hit.is_some(), "{phase}: through the rock to {out:?}");
        }
    }
}

/// Every collider of a cave lies inside the hill that covers it.
#[test]
fn nothing_solid_sticks_out_of_the_caves_hills() {
    for (id, back, front) in [
        ("lascaux", -29.0, 26.0),
        ("cosquer", -29.0, 30.0),
        ("chauvet-cave", -30.0, 29.0),
    ] {
        let model = site(id, "painted", Lod::Full);
        for b in &model.colliders {
            let z = b.centre.z.clamp(back, front);
            let over = b.centre.y + b.half.y - rock_top(&model, z);
            assert!(over < 1.3, "{id}: {:?} stands {over} m over it", b.centre);
        }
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
