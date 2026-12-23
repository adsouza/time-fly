use super::*;
use crate::models::{Lod, build};

fn model(site: &str, phase: &str) -> Model {
    let json =
        format!(r#"{{"model":"world_site","params":{{"site":"{site}","phase":"{phase}"}}}}"#);
    let params = serde_json::from_str(&json).unwrap();
    build(&params, &Default::default(), Lod::Full).unwrap()
}

fn top(m: &Model) -> f32 {
    m.triangles().flatten().map(|p| p.y).fold(0., f32::max)
}

/// Whether `p` is inside something solid.
fn blocked(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|c| {
        let d = p - c.centre;
        let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
        flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
    })
}

#[test]
fn an_outline_is_reached_on_every_side() {
    let square = [[-3., -2.], [5., -2.], [5., 4.], [-3., 4.]].map(Vec2::from);
    for (way, far) in [
        (Vec2::X, 5.),
        (Vec2::NEG_X, 3.),
        (Vec2::Y, 4.),
        (Vec2::NEG_Y, 2.),
    ] {
        assert!((reach(&square, way) - far).abs() < 1e-4, "{way}");
    }
}

#[test]
fn heights_follow_the_surveys() {
    for (site, phase, height, within) in [
        ("aleppo-great-mosque", "minaret", 45., 1.),
        ("ashur-ziggurat", "dug", 26., 0.1),
        ("cedars-of-god", "grown", 35., 1.5),
    ] {
        let got = top(&model(site, phase));
        assert!((got - height).abs() <= within, "{site}: {got}");
    }
}

#[test]
fn the_arch_falls() {
    assert!(top(&model("palmyra-arch", "cleared")) > 17.);
    let arch = model("palmyra-arch", "fallen");
    assert!(!blocked(&arch, Vec3::new(-49., 15., 0.)));
}

#[test]
fn the_domes_and_halls_can_be_entered() {
    let fair = model("tripoli-fair", "shells");
    let (dome, door) = (Vec2::new(26., 91.), Vec2::new(-58., -121.).normalize());
    for out in [40., 34., 28., 20., 5.] {
        let p = dome + door * out;
        assert!(!blocked(&fair, Vec3::new(p.x, 2.2, p.y)), "shut at {out}");
    }
    let church = model("saint-simeon", "ruin");
    // From the south porch to the pillar's yard, up the middle.
    for z in [30., 20., 14., 6.] {
        assert!(!blocked(&church, Vec3::new(2.2, 3., z)), "shut at {z}");
    }
}
