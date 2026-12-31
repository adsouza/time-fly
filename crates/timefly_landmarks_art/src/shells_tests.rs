use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

/// [`super::shell_house`] from JSON params, `None` where they don't parse.
fn shell_house(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::shell_house(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "sydney-opera-house")
        .expect("the Sydney Opera House entry")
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
    shell_house(&stage(year), lod).expect("the shipped parameters make a building")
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
fn closer_tiers_carry_more_detail() {
    let n = |lod| model(1973, lod).triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 60_000, "{full} triangles at full detail");
}

#[test]
fn the_shells_rise_from_the_podium_to_67_m_within_the_footprint() {
    let h = crate::models::from_json(&stage(1973))
        .and_then(|(t, _)| ShellHouse::from_params(&t))
        .unwrap();
    assert_eq!(h.halves.len(), 20);
    let m = model(1973, Lod::Full);
    let (lo, hi) = bounds(&m);
    assert!((hi.y - 67.0).abs() < 0.5, "top {}", hi.y);
    let [l, w] = entry().footprint.rect;
    assert!(
        f64::from(lo.x.abs().max(hi.x.abs())) <= l / 2.0 + 0.5,
        "{lo} {hi}"
    );
    assert!(
        f64::from(lo.z.abs().max(hi.z.abs())) <= w / 2.0 + 0.5,
        "{lo} {hi}"
    );
    for half in &h.halves {
        // Every corner stands over the podium, the pedestal on it.
        for c in half.corners {
            assert!(inside(&h.podium, Vec2::new(c.x, c.z)), "{c}");
        }
        assert!((half.corners[0].y - h.podium_h).abs() < 1e-3);
        // The shell bulges up and out: its middle stands above the plane of its corners.
        let mid = half.at([1.0 / 3.0; 3], (half.corners[0] - half.centre).length());
        let flat = (half.corners[0] + half.corners[1] + half.corners[2]) / 3.0;
        assert!(mid.y > flat.y, "{mid} {flat}");
    }
    // The tallest shell's tip stops the fly; the air over the podium's middle under the
    // roof's height but between the halls doesn't.
    let tip = h
        .halves
        .iter()
        .map(|x| x.corners[x.tip])
        .fold(Vec3::ZERO, |a, b| if b.y > a.y { b } else { a });
    assert!(hits(&m, tip - Vec3::Y));
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
}

#[test]
fn the_stages_show_the_fort_the_depot_and_the_building_going_up() {
    let top = |year| bounds(&model(year, Lod::Mid)).1.y;
    // The fort's keep and the depot's turrets are low; the half-built podium lower still.
    assert!(top(1821) < 20.0 && top(1902) < 20.0);
    assert!(top(1959) < 10.0);
    // The shells rise to under half the roof in 1963, and are finished by 1967.
    assert!(top(1963) > 15.0 && top(1963) < 40.0, "{}", top(1963));
    assert!((top(1967) - 67.0).abs() < 0.5);
    // The glass walls go in for the opening.
    let n = |year| model(year, Lod::Mid).triangles().count();
    assert!(n(1973) > n(1967));
    // The fort's keep stops the fly where it stood.
    let p = stage(1821);
    let at: [f32; 2] = serde_json::from_value(p["old_at_m"].clone()).unwrap();
    assert!(hits(&model(1821, Lod::Mid), Vec3::new(at[0], 10.0, at[1])));
}

#[test]
fn the_point_stands_out_of_the_harbour_at_every_stage() {
    // The terrain's grid is too coarse for Bennelong Point, so every stage carries the
    // surveyed point: its ground stops the fly just under its top, from the tip by the
    // house to the neck at the footprint's west end, and stays within the footprint.
    let [l, w] = entry().footprint.rect;
    for year in [1821, 1902, 1959, 1963, 1967, 1973] {
        let m = model(year, Lod::Mid);
        for x in [95.0, 0.0, -150.0, -290.0] {
            assert!(hits(&m, Vec3::new(x, POINT_M - 0.5, -5.0)), "{year} at {x}");
        }
        // Harbour beside the point is left to the water.
        assert!(!hits(&m, Vec3::new(-150.0, POINT_M - 0.5, 120.0)), "{year}");
        let (lo, hi) = bounds(&m);
        assert!(f64::from(lo.x.abs().max(hi.x.abs())) <= l / 2.0 + 0.5);
        assert!(f64::from(lo.z.abs().max(hi.z.abs())) <= w / 2.0 + 0.5);
    }
}

#[test]
fn bad_parameters_make_no_building() {
    use serde_json::json;
    let with = |f: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = stage(1973);
        f(&mut p);
        shell_house(&p, Lod::Far).is_none()
    };
    // No sphere that small through the corners; a shell on a missing hall; a ridge running
    // backwards; an unknown site.
    assert!(with(&|p| {
        p.insert("sphere_radius_m".into(), json!(5.0));
    }));
    assert!(with(&|p| {
        p["shells"][0]["hall"] = json!(7);
    }));
    assert!(with(&|p| {
        p["shells"][0]["ridge_m"] = json!([34.4, 0.0]);
    }));
    assert!(with(&|p| {
        p.insert("site".into(), json!("castle"));
    }));
    assert!(with(&|p| {
        p.insert("point_m".into(), json!([[0.0, 0.0], [10.0, 0.0]]));
    }));
    assert!(!with(&|_| {}));
}
