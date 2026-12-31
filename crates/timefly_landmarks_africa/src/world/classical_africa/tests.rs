use super::*;
use crate::models::Lod;
use timefly_landmarks_kit::test_models::stopped;

fn model(site: &str, phase: &str) -> Model {
    crate::world::build(site, Some(phase), None, Lod::Full).unwrap()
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
