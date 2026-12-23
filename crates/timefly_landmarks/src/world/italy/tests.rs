use super::*;
use crate::models::{Lod, build};

fn model(site: &str, phase: &str) -> Model {
    let json =
        format!(r#"{{"model":"world_site","params":{{"site":"{site}","phase":"{phase}"}}}}"#);
    let params = serde_json::from_str(&json).unwrap();
    build(&params, &Default::default(), Lod::Full).unwrap()
}

/// Whether `p` is inside something solid.
fn blocked(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|c| {
        let d = p - c.centre;
        let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
        flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
    })
}

/// The first point, a third of a metre apart from `a` to `b`, that lies in something solid.
fn stopped(m: &Model, a: Vec3, b: Vec3) -> Option<Vec3> {
    let n = (3. * (b - a).length()).ceil() as usize;
    (0..=n)
        .map(|i| a.lerp(b, i as f32 / n as f32))
        .find(|p| blocked(m, *p))
}

#[test]
fn a_fly_gets_in_at_santa_sofias_door() {
    // Through the west door and between the posts, to the middle of the ring of columns.
    for phase in ["first", "baroque"] {
        let m = model("benevento-santa-sofia", phase);
        let (a, b) = (Vec3::new(-20., 2.2, 0.), Vec3::new(0., 2.2, 0.));
        assert_eq!(stopped(&m, a, b), None, "{phase}");
    }
}
