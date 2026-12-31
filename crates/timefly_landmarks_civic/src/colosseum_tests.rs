use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

/// [`super::colosseum`] from JSON params, `None` where they don't parse.
fn colosseum(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::colosseum(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "colosseum")
        .expect("the Colosseum entry")
}

fn params(from: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from == CalendarYear(from))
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
fn the_oval_is_measured_by_length() {
    let o = Oval::new(Vec2::new(94.5, 78.0));
    // Equal shares round the oval are equal steps along it, whatever the curvature.
    let step = |f: f32| o.at(f, 0.0).distance(o.at(f + 1.0 / 80.0, 0.0));
    let (a, b) = (step(0.0), step(0.25 - 0.5 / 80.0));
    assert!((a - b).abs() < 0.05, "{a} {b}");
    // A ring inset by d lies d inside the face.
    let p = o.at(0.25, 51.0);
    assert!((p.y - 27.0).abs() < 0.01 && p.x.abs() < 0.01, "{p}");
}

#[test]
fn the_standing_amphitheatre_rises_to_its_attic_round_an_open_arena() {
    let m = colosseum(&params(80), Lod::Full).unwrap();
    // The masts stand over the attic.
    let t = top(&m);
    assert!((t - (48.5 + 7.0)).abs() < 0.5, "{t}");
    let o = Oval::new(Vec2::new(94.5, 78.0));
    for f in [0.0, 0.1, 0.3, 0.6, 0.9] {
        let p = o.at(f, 1.0);
        assert!(hits(&m, Vec3::new(p.x, 40.0, p.y)), "outer wall at {f}");
    }
    // The fly can drop into the arena.
    assert!(!hits(&m, Vec3::new(0.0, 2.0, 0.0)));
    assert!(!hits(&m, Vec3::new(30.0, 2.0, 0.0)));
    // Within the footprint.
    let [l, w] = entry().footprint.rect;
    for p in m.triangles().flatten() {
        assert!(
            p.x.abs() <= l as f32 / 2.0 && p.z.abs() <= w as f32 / 2.0,
            "{p}"
        );
    }
}

#[test]
fn the_ruin_keeps_the_outer_wall_only_on_the_north() {
    let m = colosseum(&params(1349), Lod::Mid).unwrap();
    let o = Oval::new(Vec2::new(94.5, 78.0));
    // North is -z: the share 0.75 of the way round.
    let north = o.at(0.75, 1.0);
    let south = o.at(0.25, 1.0);
    assert!(north.y < 0.0 && south.y > 0.0);
    assert!(hits(&m, Vec3::new(north.x, 45.0, north.y)));
    assert!(!hits(&m, Vec3::new(south.x, 10.0, south.y)));
    // The inner ring stands in front on the south, lower than the attic.
    let inner = o.at(0.25, 14.6);
    assert!(hits(&m, Vec3::new(inner.x, 15.0, inner.y)));
    assert!(!hits(&m, Vec3::new(inner.x, 40.0, inner.y)));
}

#[test]
fn each_stage_changes_what_it_says() {
    let tris = |from: i32| {
        colosseum(&params(from), Lod::Full)
            .unwrap()
            .triangles()
            .count()
    };
    // Stations added, buttresses added, the arena dug out, part of the floor rebuilt.
    let counts: Vec<usize> = [1349, 1750, 1807, 1827, 1874, 2000].map(tris).to_vec();
    for w in counts.windows(2) {
        assert_ne!(w[0], w[1], "{counts:?}");
    }
    // The 1874 arena shows the hypogeum's walls above the floor; 1750's earth hides them.
    let pit = colosseum(&params(1874), Lod::Mid).unwrap();
    let low_walls = pit
        .triangles()
        .flatten()
        .filter(|p| p.z.abs() < 10.0 && (p.y - PIT_WALL_M).abs() < 0.01)
        .count();
    assert!(low_walls > 20, "{low_walls}");
}

#[test]
fn closer_tiers_carry_more_detail_within_budget() {
    for from in [80, 1827, 2000] {
        let n = |lod| colosseum(&params(from), lod).unwrap().triangles().count();
        let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
        assert!(full > mid && mid > far, "{from}: {full} {mid} {far}");
        assert!(full < 120_000 && far < 10_000, "{from}: {full} {far}");
        let m = colosseum(&params(from), Lod::Full).unwrap();
        assert!(m.colliders.len() < 450, "{}", m.colliders.len());
    }
}

#[test]
fn bad_parameters_make_no_amphitheatre() {
    let mut p = params(80);
    p.insert("bays".into(), 3.into());
    assert!(colosseum(&p, Lod::Full).is_none());
    let mut p = params(80);
    p.insert(
        "cavea_m".into(),
        serde_json::json!([[2.0, 4.0], [40.0, 30.0]]),
    );
    assert!(colosseum(&p, Lod::Full).is_none());
    let mut p = params(80);
    p.insert("unknown".into(), 1.into());
    assert!(colosseum(&p, Lod::Full).is_none());
}
