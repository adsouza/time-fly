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
fn heights_follow_the_surveys() {
    for (site, phase, height, within) in [
        ("pasargadae-cyrus-tomb", "bare", 11., 0.01),
        ("chogha-zanbil", "tower", 53., 0.1),
        ("chogha-zanbil", "dug", 24.75, 0.01),
        ("firuzabad-ardashir-palace", "palace", 22.5, 0.1),
        ("bisotun-relief", "carved", 125., 2.),
    ] {
        let got = top(&model(site, phase));
        assert!((got - height).abs() <= within, "{site}: {got}");
    }
}

#[test]
fn a_fly_can_go_into_the_cave() {
    let m = model("kaldar-cave", "empty");
    for z in [16., 10., 4., -2., -5.] {
        assert!(!blocked(&m, Vec3::new(0., 3., z)), "shut at {z}");
    }
    assert!(blocked(&m, Vec3::new(0., 11., 0.)), "no roof");
    assert!(blocked(&m, Vec3::new(0., 3., -12.)), "no back wall");
}

#[test]
fn the_weir_loses_its_middle_and_keeps_its_ends() {
    let [whole, broken] = ["bridge", "broken"].map(|p| model("shushtar-band-e-kaisar", p));
    // Bays are 11.1 m, counted from the northern bank.
    let road = |m: &Model, bay: f32| {
        let x = (bay - 21.5) * 11.1;
        let z = 7. * (x * 0.017).sin() + 2.6 * (x * 0.049 + 1.).sin();
        blocked(m, Vec3::new(x, 9.5, z))
    };
    for bay in [1., 20., 40.] {
        assert!(road(&whole, bay), "bay {bay}");
    }
    assert!(road(&broken, 1.) && road(&broken, 40.) && !road(&broken, 20.));
    // The arches are open.
    assert!(!blocked(&whole, Vec3::new(-238.65, 5., -8.)));
}

#[test]
fn the_palaces_can_be_flown_through() {
    let m = model("persepolis", "city");
    // In at the Gate of All Nations and out toward the audience hall's yard.
    for z in [125., 115., 100., 87., 75., 62.] {
        assert!(!blocked(&m, Vec3::new(-142.5, 16., z)), "gate shut at {z}");
    }
    // Between the Apadana's columns, from porch to hall.
    let x = -13.;
    for z in [140., 120., 100., 85.] {
        assert!(!blocked(&m, Vec3::new(x, 20., z)), "hall shut at {z}");
    }
}

#[test]
fn a_doorway_leaves_its_opening() {
    let mut s = Site {
        m: Model::default(),
        lod: Lod::Full,
        phase: None,
        founded: false,
    };
    let none = [0., 0.];
    s.room(
        MUD,
        [0., 0., 10., 8.],
        1.,
        [0., 5.],
        [none, none, none, [2., 3.]],
    );
    let at = |x: f32, y: f32, z: f32| blocked(&s.m, Vec3::new(x, y, z));
    assert!(!at(0., 1.5, 3.5) && at(0., 4., 3.5) && at(2., 1.5, 3.5));
    assert!(at(0., 1.5, -3.5) && !at(0., 1.5, 0.));
}
