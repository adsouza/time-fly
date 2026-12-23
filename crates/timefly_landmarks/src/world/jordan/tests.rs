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
        ("um-er-rasas", "ruin", 14.),
        ("shrine-of-the-bab", "dome", 40.),
        ("wadi-rum", "bridge", 15.),
    ] {
        let m = model(site, phase);
        let got = m.triangles().flatten().map(|p| p.y).fold(0., f32::max);
        assert!((got - height).abs() <= 0.3, "{site}: {got}");
    }
}

#[test]
fn doors_and_arches_let_a_fly_through() {
    let v = Vec3::new;
    for (site, phase, a, b) in [
        // In by the north door, under the vaults and on to the throne's alcove.
        ("quseir-amra", "now", v(-7.6, 1.8, -10.), v(-7.6, 1.8, 4.)),
        // Under the bridge.
        ("wadi-rum", "bridge", v(0.5, 5., 22.), v(0.5, 5., -22.)),
        // Through the gate into the court.
        ("umm-al-jimal", "barracks", v(-32., 1.6, 0.), v(4., 1.6, 0.)),
        // Between the piers over the water.
        (
            "bethany-beyond-the-jordan",
            "chapel",
            v(24., 2.4, -8.),
            v(24., 2.4, 8.),
        ),
        // Under the raised plaza.
        (
            "dizengoff-square",
            "deck",
            v(-24., 2.5, 4.),
            v(24., 2.5, 4.),
        ),
    ] {
        assert_eq!(stopped(&model(site, phase), a, b), None, "{site}");
    }
    // The church's nave lies askew to the walls round it.
    let nave = |x: f32| point(Vec2::new(9.5, -17.) + Vec2::from_angle(-0.49) * x, 2.);
    let m = model("saint-catherines-monastery", "belfry");
    assert_eq!(stopped(&m, nave(-19.), nave(8.)), None);
}

#[test]
fn the_shrine_has_the_counts_its_builders_gave() {
    // Eighteen windows in the drum, all at one height and set in its wall.
    let m = model("shrine-of-the-bab", "dome");
    let mut ways: Vec<i32> = m
        .triangles()
        .filter(|t| {
            t.iter()
                .all(|p| (18.5..25.3).contains(&p.y) && p.xz().length() < 6.6)
        })
        .filter(|t| t.iter().any(|p| (p.y - 25.2).abs() < 0.01))
        .map(|t| {
            let mid = (t[0] + t[1] + t[2]) / 3.;
            (mid.xz().to_angle() / TAU * 18.).round() as i32
        })
        .map(|k| k.rem_euclid(18))
        .collect();
    ways.sort();
    ways.dedup();
    assert_eq!(ways.len(), 18);
}
