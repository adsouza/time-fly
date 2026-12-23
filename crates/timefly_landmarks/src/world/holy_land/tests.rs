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

/// The first of `path`'s points, a metre apart along its legs, that lies in something solid.
fn stopped(m: &Model, path: &[Vec3]) -> Option<Vec3> {
    path.windows(2).find_map(|w| {
        let n = (w[1] - w[0]).length().ceil() as usize;
        (0..=n)
            .map(|i| w[0].lerp(w[1], i as f32 / n as f32))
            .find(|p| blocked(m, *p))
    })
}

#[test]
fn the_ramp_ends_thirteen_metres_below_the_top() {
    let m = model("masada", "ruin");
    let ramp = |z: f32| {
        (0..100)
            .rev()
            .map(|y| y as f32)
            .find(|&y| blocked(&m, Vec3::new(90., y, z)))
            .unwrap()
    };
    let high = ramp(-134.);
    assert!((60. ..=77.).contains(&high), "{high}");
    assert!(ramp(-200.) < high - 15.);
    // The plateau's own ground.
    assert!(blocked(&m, Vec3::new(0., 89., 20.)));
    assert!(!blocked(&m, Vec3::new(0., 91., 20.)));
}

#[test]
fn heights_follow_the_surveys() {
    for (site, phase, height, within) in [
        ("hebron-ibrahimi-mosque", "walls", 16., 0.1),
        ("acre-hospitaller-fortress", "citadel", 31., 0.5),
        ("megiddo", "mound", 37., 0.2),
    ] {
        let got = top(&model(site, phase));
        assert!((got - height).abs() <= within, "{site}: {got}");
    }
}

#[test]
fn halls_and_caves_can_be_entered() {
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for (site, phase, path) in [
        // In by the Door of Humility and up the nave to the altar.
        (
            "church-of-the-nativity",
            "now",
            vec![at(-36., 1.3, 0.), at(-28., 1.3, 0.), at(14., 2., 0.)],
        ),
        (
            "church-of-the-nativity",
            "first",
            vec![at(-38., 2., 0.), at(12., 2., 0.)],
        ),
        // Through the cut into one bell and on into the next ones.
        (
            "bet-guvrin-bell-caves",
            "caves",
            vec![at(-3., 3., 33.), at(-3., 3., 6.), at(-24., 3., 9.)],
        ),
        (
            "bet-shearim",
            "tombs",
            vec![at(-15., 2.4, 14.), at(-15., 2.4, -26.)],
        ),
        (
            "acre-hospitaller-fortress",
            "dug",
            vec![at(-12.3, 3., 10.), at(-12.3, 3., 24.), at(-6.8, 3., 28.)],
        ),
        (
            "hebron-ibrahimi-mosque",
            "now",
            vec![at(4., 5.5, 0.), at(22., 5.5, 0.)],
        ),
        (
            "carmel-caves",
            "empty",
            vec![at(-32., 6., 12.), at(-32., 6., -14.)],
        ),
    ] {
        let stop = stopped(&model(site, phase), &path);
        assert_eq!(stop, None, "{site}");
    }
}

#[test]
fn tabun_opens_to_the_sky() {
    let m = model("carmel-caves", "empty");
    let shaft = [Vec3::new(27., 6., -6.), Vec3::new(27., 27., -6.)];
    assert_eq!(stopped(&m, &shaft), None);
}
