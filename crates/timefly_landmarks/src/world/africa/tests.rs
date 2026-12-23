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
fn heights_follow_the_sources() {
    for (site, phase, height) in [
        // The arch, 12 m, on the street's paving.
        ("timgad-trajan-arch", "arch", 12.6),
        ("mauretanian-mausoleum", "worn", 32.4),
        ("gebel-barkal", "rock", 104.),
    ] {
        let m = model(site, phase);
        let got = m.triangles().flatten().map(|p| p.y).fold(0., f32::max);
        assert!((got - height).abs() <= 0.3, "{site}: {got}");
    }
}

#[test]
fn a_fly_gets_through_trajans_arch() {
    // Along Timgad's street and through the middle arch.
    let m = model("timgad-trajan-arch", "restored");
    let (a, b) = (Vec3::new(-20., 2.5, 0.), Vec3::new(20., 2.5, 0.));
    assert_eq!(stopped(&m, a, b), None);
}

#[test]
fn ruins_lose_what_stood_on_them() {
    // Each site's fallen stage stands well under its whole one.
    let top = |site, phase| {
        model(site, phase)
            .triangles()
            .flatten()
            .map(|p| p.y)
            .fold(0., f32::max)
    };
    for (site, whole, ruin) in [
        ("sabratha-theatre", "theatre", "ruin"),
        ("cyrene-zeus-temple", "temple", "ruin"),
        ("volubilis-basilica", "forum", "fallen"),
        ("kerkuane", "town", "now"),
        ("abu-mena", "basilica", "now"),
    ] {
        assert!(top(site, ruin) < 0.5 * top(site, whole), "{site}");
    }
}
