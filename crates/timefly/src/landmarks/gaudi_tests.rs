use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::sagrada_familia`] from JSON params, `None` where they don't parse.
fn sagrada_familia(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::sagrada_familia(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "sagrada-familia")
        .expect("the Sagrada Família entry")
}

fn params(from: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from == from)
        .expect("that stage")
        .json()
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

#[test]
fn every_stage_builds_to_its_listed_top() {
    for s in &entry().stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = sagrada_familia(&s.json(), lod).unwrap_or_else(|| panic!("{}", s.from));
            let t = top(&m);
            let listed = s.top_m.unwrap() as f32;
            assert!(
                (t - listed).abs() < 0.05,
                "{} {lod:?}: {t} vs {listed}",
                s.from
            );
        }
    }
}

#[test]
fn the_cross_crowns_the_church_at_its_full_height_from_2026() {
    let m = sagrada_familia(&params(2026), Lod::Full).unwrap();
    assert!((top(&m) - 172.5).abs() < 0.01);
    // Solid to the fly up the Tower of Jesus Christ, open over the nave's roof beside it.
    assert!(hits(&m, Vec3::new(0.0, 160.0, 0.0)));
    assert!(!hits(&m, Vec3::new(35.0, 90.0, 0.0)));
    // Before 2021 nothing stands over the apostles' towers.
    assert!(top(&sagrada_familia(&params(2010), Lod::Full).unwrap()) < 113.0);
}

#[test]
fn the_stops_see_the_church_rise() {
    // 1929 (the 1925 stage): the apse and the Nativity façade, its towers still rising but one;
    // 1991 (1986): both façades' towers and the nave's walls; Present (2026): every tower.
    let n = |from: i32| {
        let m = sagrada_familia(&params(from), Lod::Mid).unwrap();
        (m.triangles().count(), top(&m) as i32)
    };
    let counts = [
        1882, 1894, 1925, 1930, 1976, 1986, 2000, 2010, 2021, 2023, 2026,
    ]
    .map(n);
    for w in counts.windows(2) {
        assert_ne!(w[0], w[1], "{counts:?}");
    }
    let passion = Vec3::new(0.0, 20.0, 40.0);
    assert!(!hits(
        &sagrada_familia(&params(1925), Lod::Mid).unwrap(),
        passion
    ));
    assert!(hits(
        &sagrada_familia(&params(1986), Lod::Mid).unwrap(),
        passion
    ));
}

#[test]
fn everything_stands_within_the_footprint() {
    let [l, w] = entry().footprint.rect;
    for s in &entry().stages {
        let m = sagrada_familia(&s.json(), Lod::Full).unwrap();
        for p in m.triangles().flatten() {
            assert!(
                p.x.abs() <= l as f32 / 2.0 && p.z.abs() <= w as f32 / 2.0,
                "{} {p}",
                s.from
            );
        }
    }
}

#[test]
fn a_tower_still_rising_has_no_pinnacle() {
    let mut p = params(1930);
    let built = sagrada_familia(&p, Lod::Full).unwrap();
    let towers = p.get_mut("towers").and_then(Value::as_array_mut).unwrap();
    towers[0]["built_m"] = Value::from(60.0);
    let rising = sagrada_familia(&p, Lod::Full).unwrap();
    assert!(rising.triangles().count() < built.triangles().count());
    // An unknown key is refused, as every stage's are.
    let mut bad = params(1930);
    bad.insert("spires".into(), Value::from(1));
    assert!(sagrada_familia(&bad, Lod::Full).is_none());
}
