use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::dam`] from JSON params, `None` where they don't parse.
fn dam(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::dam(&t, lod)
}

fn entry(id: &str) -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .expect("the dam's entry")
}

fn stage(id: &str, year: i32) -> Map<String, Value> {
    entry(id)
        .stages
        .iter()
        .find(|s| s.from == year)
        .expect("a stage from that year")
        .json()
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

fn bounds(m: &Model) -> (Vec3, Vec3) {
    m.triangles().flatten().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(lo, hi), p| (lo.min(p), hi.max(p)),
    )
}

#[test]
fn the_high_dam_stands_196_m_over_the_sea_inside_its_footprint() {
    let e = entry("aswan-high-dam");
    let base = e.ground.height_m.expect("a fixed height");
    let d = crate::landmarks::models::from_json(&stage("aswan-high-dam", 1970))
        .and_then(|(t, _)| Dam::from_params(&t))
        .unwrap();
    assert!((base + f64::from(d.height) - 196.0).abs() < 0.5);
    // Its crest bows upstream (+z) of the line between its ends.
    let ends = (d.crest[0].y + d.crest.last().unwrap().y) / 2.0;
    assert!(d.crest.iter().any(|p| p.y > ends + 250.0));
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = dam(&stage("aswan-high-dam", 1970), lod).unwrap();
        let (lo, hi) = bounds(&m);
        let [l, w] = e.footprint.rect.map(|v| v as f32);
        assert!(lo.x >= -l / 2.0 && hi.x <= l / 2.0, "{lo} {hi}");
        assert!(lo.z >= -w / 2.0 && hi.z <= w / 2.0, "{lo} {hi}");
        assert!(lo.y >= -0.01 && hi.y <= d.height + PARAPET_M[0] + 0.01);
        assert!(m.colliders.len() < 450, "{}", m.colliders.len());
    }
    // The fly meets the crest and the faces, not the air beside the crest road's parapets.
    let m = dam(&stage("aswan-high-dam", 1970), Lod::Mid).unwrap();
    let mid = d.crest[d.crest.len() / 2];
    assert!(hits(&m, Vec3::new(mid.x, d.height - 1.0, mid.y)));
    assert!(hits(&m, Vec3::new(mid.x, 5.0, mid.y - 300.0)));
    assert!(!hits(&m, Vec3::new(mid.x, d.height + 30.0, mid.y)));
}

#[test]
fn the_low_dam_rises_with_its_raisings_and_shows_its_sluices_close_up() {
    let heights: Vec<f32> = [1902, 1912, 1933]
        .iter()
        .map(|&y| {
            crate::landmarks::models::from_json(&stage("aswan-low-dam", y))
                .and_then(|(t, _)| Dam::from_params(&t))
                .unwrap()
                .height
        })
        .collect();
    assert_eq!(heights, [22.0, 27.0, 36.0]);
    // On a pad at the drawn ground, its faces carried 30 m down to close the drawn river.
    let ground = &entry("aswan-low-dam").ground;
    assert_eq!(ground.kind, timefly_core::landmarks::table::GroundKind::Pad);
    let p = stage("aswan-low-dam", 1933);
    let (lo, _) = bounds(&dam(&p, Lod::Far).unwrap());
    assert!((lo.y + 30.0).abs() < 0.01, "{lo}");
    let full = dam(&p, Lod::Full).unwrap();
    let mid = dam(&p, Lod::Mid).unwrap();
    let tris = |m: &Model| m.triangles().count();
    // 180 gates of two triangles each.
    assert!(
        tris(&full) >= tris(&mid) + 360,
        "{} vs {}",
        tris(&full),
        tris(&mid)
    );
    // The upstream face is plumb: nothing reaches past half the crest's width toward +z.
    let (lo, hi) = bounds(&full);
    let d = crate::landmarks::models::from_json(&p)
        .and_then(|(t, _)| Dam::from_params(&t))
        .unwrap();
    let crest_z = d.crest[0].y;
    assert!(hi.z <= crest_z + d.width / 2.0 + 0.01, "{hi}");
    assert!(lo.z < crest_z - 20.0, "{lo}");
}

#[test]
fn every_face_points_out_of_the_body() {
    // Each triangle's normal points up or away from the crest line: none faces into the dam.
    // Far detail: no parapets, whose inner faces face the road.
    for (id, year) in [("aswan-high-dam", 1970), ("aswan-low-dam", 1933)] {
        let p = stage(id, year);
        let d = crate::landmarks::models::from_json(&p)
            .and_then(|(t, _)| Dam::from_params(&t))
            .unwrap();
        let m = dam(&p, Lod::Far).unwrap();
        for [a, b, c] in m.triangles() {
            let n = (b - a).cross(c - a);
            if n.length() < 1e-6 {
                continue;
            }
            let centre = (a + b + c) / 3.0;
            // The nearest crest point, in plan.
            let q = d
                .crest
                .iter()
                .copied()
                .min_by(|p, q| p.distance(centre.xz()).total_cmp(&q.distance(centre.xz())))
                .unwrap();
            // The end caps face along the crest.
            if q == d.crest[0] || q == *d.crest.last().unwrap() {
                continue;
            }
            let away = centre.xz() - q;
            let away = Vec3::new(away.x, 0.0, away.y);
            assert!(
                n.y > 0.0 || n.dot(away) > 0.0 || away.length() < 1.0,
                "{id}: a face at {centre} turned in ({n})"
            );
        }
    }
}

#[test]
fn bad_parameters_make_no_dam() {
    use serde_json::json;
    let with = |f: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = stage("aswan-low-dam", 1933);
        f(&mut p);
        dam(&p, Lod::Far).is_none()
    };
    assert!(!with(&|_| {}));
    assert!(with(&|p| {
        p.insert("style".into(), json!("arch"));
    }));
    assert!(with(&|p| {
        p.insert("base_width_m".into(), json!(2.0));
    }));
    assert!(with(&|p| {
        p.insert("sluices".into(), json!([180, 2.0, 30.0, 10.0]));
    }));
    assert!(with(&|p| {
        p.insert("crest_m".into(), json!([[0.0, 0.0]]));
    }));
    assert!(with(&|p| {
        p.insert("footing_m".into(), json!(-1.0));
    }));
}

#[test]
fn the_hoover_dam_is_a_concrete_arch_with_its_towers_upstream_and_its_powerhouse_below() {
    let e = entry("hoover-dam");
    let base = e.ground.height_m.expect("a fixed height");
    let p = stage("hoover-dam", 1935);
    let d = crate::landmarks::models::from_json(&p)
        .and_then(|(t, _)| Dam::from_params(&t))
        .unwrap();
    // The crest at 1,232 ft (375.5 m), 379 m long, bowed upstream (+z) of its ends' chord.
    assert!((base + f64::from(d.height) - 375.5).abs() < 0.1);
    assert!((d.length() - 379.0).abs() < 3.0, "{}", d.length());
    let ends = (d.crest[0].y + d.crest.last().unwrap().y) / 2.0;
    assert!(d.crest.iter().any(|q| q.y > ends + 100.0));
    assert_eq!(d.stone, CONCRETE);
    // Four intake towers upstream of the crest's ends, standing over it; two halls below.
    assert_eq!(d.towers.len(), 4);
    assert!(d.towers.iter().all(|t| t[1] > ends && t[4] > d.height));
    assert_eq!(d.halls.len(), 2);
    assert!(d.halls.iter().all(|(o, _)| o.iter().all(|q| q.y < ends)));
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = dam(&p, lod).unwrap();
        let (lo, hi) = bounds(&m);
        let [l, w] = e.footprint.rect.map(|v| v as f32);
        assert!(lo.x >= -l / 2.0 && hi.x <= l / 2.0, "{lo} {hi}");
        assert!(lo.z >= -w / 2.0 && hi.z <= w / 2.0, "{lo} {hi}");
        assert!(lo.y >= -d.footing - 0.01, "{lo}");
    }
    // The fly meets a tower and a hall.
    let m = dam(&p, Lod::Mid).unwrap();
    let t = d.towers[0];
    assert!(hits(&m, Vec3::new(t[0], t[4] - 5.0, t[1])));
    let (o, top) = &d.halls[0];
    let c = o.iter().fold(Vec2::ZERO, |s, q| s + *q) / o.len() as f32;
    assert!(hits(&m, Vec3::new(c.x, top - 2.0, c.y)));
}

#[test]
fn an_unknown_finish_or_a_bad_tower_is_refused() {
    let mut p = stage("hoover-dam", 1935);
    p.insert("finish".into(), Value::from("marble"));
    assert!(
        crate::landmarks::models::from_json(&p)
            .and_then(|(t, _)| Dam::from_params(&t))
            .is_none()
    );
    let mut p = stage("hoover-dam", 1935);
    p.insert(
        "towers_m".into(),
        serde_json::json!([[0.0, 50.0, 7.0, 100.0, 90.0]]),
    );
    assert!(
        crate::landmarks::models::from_json(&p)
            .and_then(|(t, _)| Dam::from_params(&t))
            .is_none()
    );
}
