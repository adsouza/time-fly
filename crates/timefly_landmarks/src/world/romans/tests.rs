use super::*;
use crate::models::{Lod, build};

fn model(site: &str, phase: &str) -> Model {
    let json =
        format!(r#"{{"model":"world_site","params":{{"site":"{site}","phase":"{phase}"}}}}"#);
    let params = serde_json::from_str(&json).unwrap();
    build(&params, &Default::default(), Lod::Full).unwrap()
}

/// The first point, a third of a metre apart from `a` to `b`, that lies in something solid.
fn stopped(m: &Model, a: Vec3, b: Vec3) -> Option<Vec3> {
    let n = (3. * (b - a).length()).ceil() as usize;
    (0..=n).map(|i| a.lerp(b, i as f32 / n as f32)).find(|p| {
        m.colliders.iter().any(|c| {
            let d = *p - c.centre;
            let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
            flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
        })
    })
}

#[test]
fn a_fly_gets_in_at_each_tombs_door() {
    // From outside the mound along the passage to the middle of the king's room.
    for (site, phase, from, y) in [
        ("kazanlak-tomb", "tomb", 22., 1.7),
        ("sveshtari-tomb", "tomb", 36., 1.6),
        ("sveshtari-tomb", "now", 36., 1.6),
    ] {
        let m = model(site, phase);
        let (a, b) = (Vec3::new(from, y, 0.), Vec3::new(0., y, 0.));
        assert_eq!(stopped(&m, a, b), None, "{site} {phase}");
    }
}

#[test]
fn a_fly_gets_through_the_theatre_walls_and_into_the_temple() {
    // The great wall's royal door at Orange, above its steps, and the room at Nimes.
    let m = model("orange-theatre", "restored");
    let (a, b) = (Vec3::new(37., 4., 0.), Vec3::new(20., 4., 0.));
    assert_eq!(stopped(&m, a, b), None);
    let m = model("maison-carree", "temple");
    let (a, b) = (Vec3::new(16., 5., 0.), Vec3::new(-6., 5., 0.));
    assert_eq!(stopped(&m, a, b), None);
}
