use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

/// [`super::lattice_tower`] from JSON params, `None` where they don't parse.
fn lattice_tower(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::lattice_tower(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "eiffel-tower")
        .expect("the Eiffel Tower entry")
}

fn stage(year: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from == CalendarYear(year))
        .expect("a stage from that year")
        .json()
}

fn model(year: i32, lod: Lod) -> Model {
    lattice_tower(&stage(year), lod).expect("the shipped parameters make a tower")
}

fn bounds(m: &Model) -> (Vec3, Vec3) {
    m.triangles().flatten().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    )
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

#[test]
fn the_tower_stands_300_m_on_its_125_m_square_with_the_flagpole_to_312() {
    let m = model(1889, Lod::Full);
    let (lo, hi) = bounds(&m);
    assert!((hi.y - 312.3).abs() < 0.1, "top {}", hi.y);
    assert!(lo.y > -2.0, "{lo}");
    let [l, w] = entry().footprint.rect;
    assert!(f64::from(hi.x.max(-lo.x)) <= l / 2.0, "{lo} {hi}");
    assert!(f64::from(hi.z.max(-lo.z)) <= w / 2.0, "{lo} {hi}");
    // The base's corners reach out to the 125 m square.
    assert!(hi.x > 62.0 && hi.z > 62.0);
    // The antennas raise it to 320.75 m in 1957, 324 m in 2000 and 330 m in 2022.
    for (year, tip) in [(1957, 320.75), (2000, 324.0), (2022, 330.0)] {
        let top = bounds(&model(year, Lod::Mid)).1.y;
        assert!((top - tip).abs() < 0.1, "{year}: {top}");
    }
}

#[test]
fn the_fly_passes_under_the_arches_and_between_the_legs_but_not_through_a_leg() {
    let m = model(1889, Lod::Mid);
    // Under the middle of the tower, and through the window between two legs above the first
    // floor, is open air.
    assert!(!hits(&m, Vec3::new(0.0, 20.0, 0.0)));
    assert!(!hits(&m, Vec3::new(0.0, 20.0, 60.0)));
    assert!(!hits(&m, Vec3::new(0.0, 85.0, 25.0)));
    // Each leg's foot, each floor, and the shaft stop it.
    for (sx, sz) in QUADRANTS {
        assert!(hits(&m, Vec3::new(sx * 50.0, 5.0, sz * 50.0)), "{sx} {sz}");
    }
    assert!(hits(&m, Vec3::new(30.0, 55.0, 0.0)));
    assert!(hits(&m, Vec3::new(0.0, 115.0, 18.0)));
    assert!(hits(&m, Vec3::new(0.0, 200.0, 0.0)));
    assert!(hits(&m, Vec3::new(0.0, 305.0, 0.0)));
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
}

#[test]
fn closer_tiers_carry_more_bars_within_budget() {
    let n = |lod| model(2022, lod).triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 60_000, "{full} triangles at full detail");
    assert!(far < 2_000, "{far} triangles far off");
}

#[test]
fn it_rises_on_timber_staging_then_to_the_second_floor_before_it_opens() {
    let top = |year| bounds(&model(year, Lod::Mid)).1.y;
    assert!(top(1887) < 31.0, "{}", top(1887));
    assert!((115.0..118.5).contains(&top(1888)), "{}", top(1888));
    // The staging is drawn only while the legs lean on it.
    let timber = |year| {
        model(year, Lod::Mid)
            .meshes()
            .iter()
            .any(|(c, _)| *c == TIMBER)
    };
    assert!(timber(1887) && !timber(1888) && !timber(1889));
}

#[test]
fn the_paint_follows_the_campaigns_and_grades_where_it_was_graded() {
    let colours = |year| -> Vec<[u8; 3]> {
        model(year, Lod::Mid)
            .meshes()
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    };
    let paint_of = |name: &str| paint(serde_json::from_value(Value::from(name)).unwrap());
    // Uniform paints: one tower colour.
    assert!(colours(1889).contains(&paint_of("venetian_red").0));
    assert!(colours(1907).contains(&paint_of("yellow_brown").0));
    // The 1899 yellows step paler up the tower; 1968's brown darkens to the base.
    let t = crate::models::from_json(&stage(1899))
        .and_then(|(t, _)| Tower::from_params(&t))
        .unwrap();
    let (low, high) = (t.colour(10.0), t.colour(290.0));
    assert!(
        high.iter().map(|&c| u32::from(c)).sum::<u32>()
            > low.iter().map(|&c| u32::from(c)).sum::<u32>()
    );
    let t = crate::models::from_json(&stage(1968))
        .and_then(|(t, _)| Tower::from_params(&t))
        .unwrap();
    assert_ne!(t.colour(10.0), t.colour(150.0));
    assert_ne!(t.colour(150.0), t.colour(290.0));
}

#[test]
fn bad_parameters_make_no_tower() {
    use serde_json::json;
    let with = |f: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = stage(1889);
        f(&mut p);
        lattice_tower(&p, Lod::Far).is_none()
    };
    // A leg wider than the tower; an outline widening upwards; the profile stopping short of
    // the top; an unknown paint; a mast upside down.
    assert!(with(&|p| {
        p["leg_m"][0] = json!([0.0, 70.0]);
    }));
    assert!(with(&|p| {
        p["outer_m"][1] = json!([30.0, 70.0]);
    }));
    assert!(with(&|p| {
        p.insert("top_m".into(), json!(400.0));
    }));
    assert!(with(&|p| {
        p.insert("paint".into(), json!("tartan"));
    }));
    assert!(with(&|p| {
        p.insert("masts_m".into(), json!([[312.0, 300.0, 0.3]]));
    }));
    assert!(!with(&|_| {}));
}
