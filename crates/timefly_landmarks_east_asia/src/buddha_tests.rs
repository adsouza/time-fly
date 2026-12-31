use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::table::shipped;

use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::cliff_buddha`] from JSON params, `None` where they don't parse.
fn cliff_buddha(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::cliff_buddha(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == "leshan-giant-buddha")
        .expect("the entry")
}

fn stage(from: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from == CalendarYear(from))
        .expect("that stage")
        .json()
}

fn colours(m: &Model) -> Vec<[u8; 3]> {
    m.meshes().iter().map(|(c, _)| *c).collect()
}

/// The figure's points: those inside the niche's span, in front of its back wall, above the
/// terrace.
fn figure_points(m: &Model, s: &Site) -> Vec<Vec3> {
    let [w, d] = s.niche_m;
    m.triangles()
        .flatten()
        .filter(|p| p.x.abs() < w / 2.0 - 0.5 && p.z > -d + 0.5 && p.y > s.foot_m + 0.01)
        .collect()
}

#[test]
fn every_stage_builds_inside_its_footprint() {
    let [l, w] = entry().footprint.rect;
    for s in &entry().stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = cliff_buddha(&s.json(), lod).unwrap_or_else(|| panic!("{}", s.from));
            assert!(
                m.triangles()
                    .flatten()
                    .all(|p| f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= w / 2.0),
                "{} leaves its footprint",
                s.from
            );
            assert!(m.triangles().count() < 30_000, "{}", s.from);
            assert!(!m.colliders.is_empty());
        }
    }
}

#[test]
fn the_maitreya_sits_seventy_one_metres_high_in_his_niche_under_the_crest() {
    let s = Site::named("lingyun").unwrap();
    let m = cliff_buddha(&stage(2002), Lod::Full).unwrap();
    let pts = figure_points(&m, &s);
    let top = pts.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    assert!((top - (s.foot_m + 71.0)).abs() < 0.01, "{top}");
    // His knees and feet come out past the face onto the terrace; his body stays in the niche.
    let front = pts.iter().map(|p| p.z).fold(f32::MIN, f32::max);
    assert!((5.0..15.0).contains(&front), "{front}");
    // The hill round the niche stands above his head.
    let [w, _] = s.niche_m;
    let i = s
        .xs_m
        .iter()
        .position(|&x| (x + w / 2.0).abs() < 1e-3)
        .unwrap();
    assert!(s.back_m[0][i] > top, "{}", s.back_m[0][i]);
}

#[test]
fn the_monks_carved_from_the_head_down() {
    let s = Site::named("lingyun").unwrap();
    let m = cliff_buddha(&stage(713), Lod::Mid).unwrap();
    let cut = s.foot_m + 71.0 * (1.0 - 0.35);
    let pts = figure_points(&m, &s);
    assert!(!pts.is_empty());
    // Nothing of the figure stands below the rock still uncut; the head is there.
    let low = pts.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    assert!(low >= cut - 0.6, "{low} vs {cut}");
    let top = pts.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    assert!((top - (s.foot_m + 71.0)).abs() < 0.01);
}

#[test]
fn the_pavilion_stands_until_the_yuan_falls_and_the_stone_is_cleaned_in_2002() {
    assert!(colours(&cliff_buddha(&stage(803), Lod::Mid).unwrap()).contains(&TIMBER));
    let worn = colours(&cliff_buddha(&stage(1368), Lod::Mid).unwrap());
    assert!(!worn.contains(&TIMBER) && worn.contains(&WEATHERED) && !worn.contains(&SANDSTONE));
    let clean = colours(&cliff_buddha(&stage(2002), Lod::Mid).unwrap());
    assert!(clean.contains(&SANDSTONE) && !clean.contains(&WEATHERED));
}

#[test]
fn the_hill_is_forest_on_top_and_rock_on_its_faces_and_sinks_at_its_rim() {
    let s = Site::named("lingyun").unwrap();
    let m = cliff_buddha(&stage(2002), Lod::Mid).unwrap();
    let cs = colours(&m);
    assert!(cs.contains(&FOREST) && cs.contains(&CLIFF) && cs.contains(&BANK));
    // The rim and the river in front sit under the river's level; the skirt goes lower still.
    let last = s.back_m.last().unwrap();
    assert!(last.iter().all(|&h| h <= 351.0), "{last:?}");
    assert!(s.front_m.last().unwrap().iter().all(|&h| h < 354.0));
    let low = m
        .triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MAX, f32::min);
    assert!(low < 320.0, "{low}");
}

#[test]
fn bad_parameters_make_no_model() {
    let mut p = stage(2002);
    p.insert("site".into(), "wuyou".into());
    assert!(cliff_buddha(&p, Lod::Full).is_none());
    for carved in [0.1, 1.2] {
        let mut p = stage(2002);
        p.insert("carved".into(), carved.into());
        assert!(cliff_buddha(&p, Lod::Full).is_none());
    }
    let mut p = stage(2002);
    p.insert("pavilion".into(), "yes".into());
    assert!(cliff_buddha(&p, Lod::Full).is_none());
}
