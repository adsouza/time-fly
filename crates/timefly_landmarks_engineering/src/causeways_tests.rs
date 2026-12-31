use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

/// [`super::causeway`] from JSON params, `None` where they don't parse.
fn causeway(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, seat) = crate::models::from_json(p)?;
    super::causeway(&t, &seat, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "mont-saint-michel-causeway")
        .expect("the causeway entry")
}

fn stage(year: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from == CalendarYear(year))
        .expect("a stage from that year")
        .json()
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

#[test]
fn the_causeway_runs_from_the_mount_to_the_mainland_and_ramps_to_its_ground() {
    let [l, _] = entry().footprint.rect;
    for year in [1879, 2014] {
        let mut p = stage(year);
        let original = crate::models::from_json(&p)
            .and_then(|(t, seat)| Causeway::from_params(&t, &seat))
            .unwrap();
        p.insert("approach_end_m".into(), serde_json::json!([0.5, 7.0]));
        let c = crate::models::from_json(&p)
            .and_then(|(t, seat)| Causeway::from_params(&t, &seat))
            .unwrap();
        let (first, last) = (c.course[0], *c.course.last().unwrap());
        assert!(f64::from(first.x) <= -l / 2.0 + 20.0 && f64::from(last.x) >= l / 2.0 - 5.0);
        // Ends on the footprint's centre line, where the shell samples the drawn ground.
        assert!(last.z.abs() < 1.0, "{last}");
        assert!((last.y - 7.0).abs() < 1e-3);
        let n = original.course.len();
        assert_eq!(&c.course[..n - 1], &original.course[..n - 1]);
        let foot = c.course[n - 1];
        assert!(((last - foot).xz().length() - RAMP_M).abs() < 1e-3);
        assert!(foot.y <= original.course[n - 1].y);
        let m = causeway(&p, Lod::Mid).unwrap();
        assert!(hits(&m, last - Vec3::Y));
        assert!(m.colliders.len() < 450, "{}", m.colliders.len());
    }
}

#[test]
fn the_2014_road_crosses_on_a_bridge_of_piles_east_of_the_old_line() {
    let c = crate::models::from_json(&stage(2014))
        .and_then(|(t, seat)| Causeway::from_params(&t, &seat))
        .unwrap();
    let (a, b) = c.jetty.unwrap();
    let length: f32 = c.course[a..=b]
        .windows(2)
        .map(|w| (w[1] - w[0]).xz().length())
        .sum();
    assert!((700.0..800.0).contains(&length), "{length}");
    // It bends east (−z at a yaw of 180°) of the straight 1879 road.
    assert!(c.course.iter().any(|p| p.z < -300.0));
    // Water flows under the deck: no collider between the piles' tops and the water.
    let m = causeway(&stage(2014), Lod::Full).unwrap();
    let mid = c.course[(a + b) / 2];
    assert!(hits(&m, mid.with_y(mid.y - 0.3)));
    let j = (a + b) / 2;
    let across = (c.course[j + 1] - mid)
        .xz()
        .normalize()
        .perp()
        .extend(0.)
        .xzy();
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = causeway(&stage(2014), lod).unwrap();
        assert!(!hits(&m, mid.with_y(1.5)));
        assert!(hits(&m, mid.with_y(1.5) + across * (c.width / 2. - 0.6)));
        assert!(hits(&m, c.course[b + 2].with_y(1.5)));
    }
}

#[test]
fn bad_parameters_make_no_causeway() {
    use serde_json::json;
    let with = |f: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = stage(2014);
        f(&mut p);
        causeway(&p, Lod::Far).is_none()
    };
    assert!(with(&|p| {
        p.insert("road".into(), json!("cobbles"));
    }));
    assert!(with(&|p| {
        p.insert("jetty".into(), json!([5, 2]));
    }));
    assert!(with(&|p| {
        p.insert("course_m".into(), json!([[0.0, 0.0, 3.0]]));
    }));
    assert!(!with(&|_| {}));
}

#[test]
fn tenochtitlans_causeways_let_the_water_through_their_cuts() {
    let raw: Value = serde_json::from_str(timefly_core::landmarks::narrow_land::shipped_text())
        .expect("the narrow land table is JSON");
    let p = raw["entries"]
        .as_array()
        .and_then(|all| {
            all.iter()
                .find(|e| e["id"] == "tenochtitlan-tlacopan-causeway")
        })
        .and_then(|e| e["stages"][0]["params"].as_object())
        .expect("the Tlacopan causeway's params")
        .clone();
    let c = crate::models::from_json(&p)
        .and_then(|(t, seat)| Causeway::from_params(&t, &seat))
        .unwrap();
    assert!(c.jetty.is_none() && c.bridges.len() >= 2);
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = causeway(&p, lod).unwrap();
        for &(a, b) in &c.bridges {
            // Open water under the middle of each bridge's deck; the bank stands either side.
            let mid = c.course[a].lerp(c.course[b], 0.5);
            assert!(!hits(&m, mid.with_y(0.3)), "{lod:?}");
            assert!(hits(&m, mid.with_y(mid.y - 0.3)), "{lod:?}");
            let bank = c.course[a].lerp(c.course[a - 1], 0.5);
            assert!(hits(&m, bank.with_y(0.3)), "{lod:?}");
        }
    }
    // Their posts are timber, not the steel of Mont-Saint-Michel's jetty.
    let m = causeway(&p, Lod::Full).unwrap();
    let colours: Vec<[u8; 3]> = m.meshes().into_iter().map(|(c, _)| c).collect();
    assert!(colours.contains(&POST) && !colours.contains(&PILE));
}

#[test]
fn a_bridge_off_the_course_makes_no_causeway() {
    use serde_json::json;
    let mut p = stage(1879);
    p.insert("bridges".into(), json!([[1, 1]]));
    assert!(causeway(&p, Lod::Far).is_none());
    p.insert("bridges".into(), json!([[0, 99]]));
    assert!(causeway(&p, Lod::Far).is_none());
}

#[test]
fn a_breach_leaves_open_water_where_the_bank_stood() {
    use serde_json::json;
    let mut p = stage(1879);
    let course = json!([
        [-900.0, 0.0, 3.0],
        [-300.0, 0.0, 3.0],
        [300.0, 0.0, 3.0],
        [900.0, 0.0, 3.0]
    ]);
    p.insert("course_m".into(), course);
    p.insert("breaches".into(), json!([[1, 2]]));
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = causeway(&p, lod).unwrap();
        assert!(!hits(&m, Vec3::new(0.0, 0.3, 0.0)), "{lod:?}");
        for x in [-600.0, 600.0] {
            assert!(hits(&m, Vec3::new(x, 0.3, 0.0)), "{lod:?}");
        }
    }
    p.insert("breaches".into(), json!([[2, 1]]));
    assert!(causeway(&p, Lod::Far).is_none());
}

#[test]
fn the_road_runs_on_round_the_outside_of_a_bend() {
    use serde_json::json;
    let mut p = stage(1879);
    // A 30° turn to the left (+z) at the origin.
    let (sin, cos) = 30f32.to_radians().sin_cos();
    let end = Vec3::new(cos, 0.0, sin) * 400.0;
    p.insert(
        "course_m".into(),
        json!([[-400.0, 0.0, 3.0], [0.0, 0.0, 3.0], [end.x, end.z, 3.0]]),
    );
    let c = crate::models::from_json(&p)
        .and_then(|(t, seat)| Causeway::from_params(&t, &seat))
        .unwrap();
    let half = c.width / 2.0;
    // Just inside the road's edge on the outside of the bend, along its bisector (−z, turned
    // back by half the turn): outside both stretches' squares.
    let (bs, bc) = 15f32.to_radians().sin_cos();
    let probe = Vec3::new(bs, 0.0, -bc) * (half * 0.95);
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = causeway(&p, lod).unwrap();
        let covered = m.triangles().any(|[a, b, c]| {
            (a.y - 3.0).abs() < 1e-3 && (b.y - 3.0).abs() < 1e-3 && (c.y - 3.0).abs() < 1e-3 && {
                let w = |p: Vec3, q: Vec3| {
                    (q.x - p.x) * (probe.z - p.z) - (q.z - p.z) * (probe.x - p.x)
                };
                let (u, v, t) = (w(a, b), w(b, c), w(c, a));
                (u >= 0.0 && v >= 0.0 && t >= 0.0) || (u <= 0.0 && v <= 0.0 && t <= 0.0)
            }
        });
        assert!(covered, "{lod:?}: the bend's outside is open");
    }
}
