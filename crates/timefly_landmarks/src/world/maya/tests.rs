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
fn a_plan_keeps_its_bearings() {
    let plan = Plan {
        mid: Vec2::new(10., 20.),
        yaw: 90.,
    };
    // East is `+x` and north `-z`.
    let p = plan.at(13., 24.);
    assert!(p.distance(Vec2::new(3., -4.)) < 1e-4);
    // At a bearing of 101 degrees, a point that way lies along `+x`.
    let plan = Plan {
        mid: Vec2::ZERO,
        yaw: 101.,
    };
    let a = 101_f32.to_radians();
    let p = plan.at(50. * a.sin(), 50. * a.cos());
    assert!(p.distance(Vec2::new(50., 0.)) < 1e-3);
}

#[test]
fn a_fly_gets_under_the_arch_and_into_the_churches() {
    let m = model("antigua-santa-catalina", "clock");
    let (a, b) = (Vec3::new(0., 2., -9.), Vec3::new(0., 2., 9.));
    assert_eq!(stopped(&m, a, b), None, "the street under the arch");
    for (site, phase, from, to) in [
        ("antigua-la-merced", "church", -36., 26.),
        ("antigua-cathedral", "whole", -49., 38.),
        ("antigua-cathedral", "parish", -49., -26.),
        ("leon-cathedral", "white", -57., 18.),
    ] {
        let m = model(site, phase);
        let (a, b) = (Vec3::new(from, 2.5, 0.), Vec3::new(to, 2.5, 0.));
        assert_eq!(stopped(&m, a, b), None, "{site} {phase}");
    }
}

#[test]
fn a_fly_gets_into_rosalila_and_the_bath_of_steam() {
    // Rosalila's door looks west over its stair.
    let m = model("copan", "rosalila");
    let [x, z, ..] = [43., 119.];
    let (a, b) = (Vec3::new(x - 16., 14.4, z), Vec3::new(x, 14.4, z));
    assert_eq!(stopped(&m, a, b), None);
}
