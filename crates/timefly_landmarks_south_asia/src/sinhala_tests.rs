use serde_json::json;
use timefly_core::landmarks::table::{GroundKind, shipped};

use super::*;
use serde_json::{Map, Value};

/// [`super::rock_citadel`] from JSON params, `None` where they don't parse.
fn rock_citadel(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::rock_citadel(&t, lod)
}

fn stage(flags: Value) -> Map<String, Value> {
    let mut p = json!({"site": "sigiriya", "seed": 35});
    p.as_object_mut()
        .unwrap()
        .extend(flags.as_object().unwrap().clone());
    p.as_object().unwrap().clone()
}

fn vertices(m: &Model, colour: [u8; 3]) -> usize {
    m.meshes()
        .iter()
        .filter(|(c, _)| *c == colour)
        .map(|(_, mesh)| mesh.count_vertices())
        .sum()
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

#[test]
fn the_site_parses_and_holds_its_survey() {
    let s = Site::named("sigiriya").expect("the site");
    // The rock: rings of one length from the foot to the summit, about 180 m.
    let n = s.rock.rings[0].ring_m.len();
    assert!(s.rock.rings.iter().all(|r| r.ring_m.len() == n));
    assert_eq!(s.rock.stuff.len(), s.rock.rings.len() - 1);
    assert!((s.rock.rings.last().unwrap().y_m - 180.0).abs() < 1e-3);
    assert!(s.rock.rings.windows(2).all(|w| w[1].y_m >= w[0].y_m));
    // The lion terrace halfway up, the gallery climbing to it from the south.
    assert!((80.0..110.0).contains(&s.lion.terrace_m));
    assert_eq!(s.lion.paws_m.len(), 2);
    let g = &s.gallery_m;
    assert!(g.first().unwrap()[4] < g.last().unwrap()[4]);
    assert!((g.last().unwrap()[4] - s.lion.terrace_m).abs() < 1.0);
    assert!(s.waters.len() >= 8 && s.waters.iter().any(|w| !w.kerb));
    assert!(s.summit.rooms_m.len() > 50 && !s.summit.halls_m.is_empty());
    assert!(s.grove_m.len() > 500 && s.jungle_m.len() > 300);
}

#[test]
fn the_rock_stands_its_height_inside_the_footprint() {
    let m = rock_citadel(&stage(json!({})), Lod::Full).unwrap();
    let t = top(&m);
    assert!((180.0..200.0).contains(&t), "top {t}");
    let (hx, hz) = (445.0 + 1e-3, 480.0 + 1e-3);
    for p in m.triangles().flatten() {
        assert!(
            p.x.abs() <= hx && p.z.abs() <= hz,
            "{p:?} outside the footprint"
        );
        // Only the boulders sink into the ground, by under two thirds of their height.
        assert!(p.y >= -10.0, "{p:?} below the pad");
    }
    assert!(!m.colliders.is_empty());
}

#[test]
fn the_stage_flags_change_what_stands() {
    let built = rock_citadel(
        &stage(json!({"lion": true, "paws": true, "roofs": true})),
        Lod::Full,
    )
    .unwrap();
    let ruin = rock_citadel(&stage(json!({"overgrown": true})), Lod::Full).unwrap();
    let dug = rock_citadel(&stage(json!({"paws": true})), Lod::Full).unwrap();
    let today = rock_citadel(&stage(json!({"paws": true, "stairs": true})), Lod::Full).unwrap();
    // Roofs while built only.
    assert!(vertices(&built, TILE) > 0);
    assert_eq!(vertices(&ruin, TILE), 0);
    // The lion's plaster body climbs over the terrace while built.
    assert!(vertices(&built, PLASTER) > vertices(&dug, PLASTER));
    // The paws are brick once dug out, gone while buried.
    assert!(vertices(&dug, BRICK) > vertices(&ruin, BRICK));
    // The garden pools silt while overgrown; the moats keep their water.
    assert!(vertices(&ruin, SILT) > 0 && vertices(&ruin, WATER) > 0);
    assert_eq!(vertices(&dug, SILT), 0);
    // The jungle takes the gardens.
    assert!(vertices(&ruin, CROWN) + 1000 > vertices(&dug, CROWN));
    let crowns = |m: &Model| {
        m.meshes()
            .iter()
            .filter(|(c, _)| c[1] > c[0] && c[1] > c[2] && c[0] < 70)
            .map(|(_, mesh)| mesh.count_vertices())
            .sum::<usize>()
    };
    assert!(crowns(&ruin) > crowns(&dug) + 5_000);
    // The steel stairway today only.
    assert!(vertices(&today, STEEL) > 0);
    assert_eq!(vertices(&dug, STEEL), 0);
    // The mirror wall stands at every stage.
    for m in [&built, &ruin, &dug, &today] {
        assert!(vertices(m, MIRROR) > 0);
    }
}

#[test]
fn far_detail_is_lighter() {
    let p = stage(json!({"paws": true, "stairs": true}));
    let n = |lod| rock_citadel(&p, lod).unwrap().triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(far < 4_000, "{far}");
}

#[test]
fn the_shipped_entry_builds_every_stage() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "sigiriya")
        .expect("the entry");
    assert_eq!(e.rank, 35);
    assert_eq!(e.ground.kind, GroundKind::Pad);
    assert!(e.stages.len() >= 4);
    for s in &e.stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let built = match &s.params {
                timefly_core::landmarks::params::Params::RockCitadel(p) => {
                    super::rock_citadel(p, lod)
                }
                other => panic!("unexpected params: {other:?}"),
            };
            assert!(built.is_some(), "{} {lod:?}", s.from);
        }
    }
}
