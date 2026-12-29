use super::*;
use crate::interiors::probe::{blocked, open_sky};

fn building(lod: Lod, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    museum(&mut s);
    s.0.m
}

/// The museum with the Roosevelt Memorial beside it, as the fly meets them.
fn both(lod: Lod, phase: &'static str) -> Model {
    let mut m = building(lod, phase);
    if phase != "south" {
        m.colliders.extend(theodore(lod, "").colliders);
    }
    m
}

fn theodore(lod: Lod, _: &'static str) -> Model {
    let mut s = Site::new(lod, None, false);
    memorial(&mut s);
    s.0.m
}

fn planetarium(lod: Lod, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    stars(&mut s);
    s.0.m
}

fn clear(m: &Model, way: &[Vec3]) {
    for leg in way.windows(2) {
        assert_eq!(blocked(m, leg[0], leg[1]), None, "{leg:?}");
    }
}

const EYE: f32 = LEVEL + 1.9;

/// From 77th Street through the foyer into the Northwest Coast Hall.
fn way_in() -> Vec<Vec3> {
    vec![
        v(-0.7, 9., 108.),
        v(-0.7, EYE, 88.),
        v(-0.7, EYE, 63.),
        v(-0.7, EYE, 50.),
        v(2.6, EYE, 47.),
    ]
}

#[test]
fn the_fly_can_go_from_77th_street_to_central_park_west() {
    for lod in [Lod::Full, Lod::Mid] {
        for phase in ["memorial", "now"] {
            let m = both(lod, phase);
            let mut way = way_in();
            way.extend([
                v(2.6, EYE, 26.5),
                v(24., EYE, 26.5),
                // Under the whale and back over the balcony.
                v(29.5, EYE, 26.5),
                v(29.5, 3., 26.5),
                v(52., 3., 26.5),
                v(29.5, 3., 26.5),
                v(29.5, EYE, 26.5),
                v(24., EYE, 26.5),
                v(2.6, EYE, 26.5),
                v(2.6, EYE, 4.),
                v(-1.5, EYE, 3.),
                v(-1.5, EYE, -3.5),
                v(18.8, EYE, -3.5),
                v(18.8, EYE, -20.),
                v(27.5, EYE, -20.),
                v(29., 9., -20.),
                v(57., 9., -20.),
                v(59., EYE, -20.),
                v(80.5, EYE, -20.),
                v(82.6, EYE, -20.),
                v(82.6, EYE, -30.),
                v(94.4, EYE, -30.),
                v(94.4, EYE, -20.),
                v(115., 9., -20.),
            ]);
            clear(&m, &way);
        }
    }
}

#[test]
fn a_shaft_climbs_to_the_dinosaurs() {
    for phase in ["south", "memorial", "now"] {
        let m = building(Lod::Full, phase);
        let mut way = way_in();
        way.truncate(3);
        way.extend([
            v(5., EYE, 68.),
            v(20.6, EYE, 68.),
            v(20.6, UPPER + 2., 68.),
            v(28.6, UPPER + 2., 68.),
            v(30.4, UPPER + 2., 66.4),
            v(44., UPPER + 2., 71.2),
            v(45.4, UPPER + 2., 66.),
        ]);
        clear(&m, &way);
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    for phase in ["south", "memorial", "now"] {
        let m = building(Lod::Full, phase);
        let mut from = vec![
            v(6., 8., 72.),
            v(20.6, 14., 68.),
            v(30., 18., 68.),
            v(2.6, 9., 30.),
            v(2.6, 7., 53.),
        ];
        if phase != "south" {
            from.extend([
                v(16., 7., 26.5),
                v(30., 15., 40.),
                v(30., 3., 12.),
                v(18.8, 7., -10.),
                v(28., 8., -20.),
                v(42., 13.5, -20.),
            ]);
        }
        for from in from {
            assert_eq!(open_sky(&m, from), None, "{phase} {from}");
        }
    }
    let m = theodore(Lod::Full, "");
    for from in [v(82.5, 8., -8.), v(ROTUNDA_X, 30., -10.)] {
        assert_eq!(open_sky(&m, from), None, "{from}");
    }
}

#[test]
fn the_glass_cube_is_open_at_its_doors_alone() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = planetarium(lod, "rose");
        let y = 2.4;
        clear(&m, &[v(48.1, y, -98.), v(48.1, y, -88.), v(40., y, -86.)]);
        for (a, b) in [
            (v(28., 12., -80.), v(35., 12., -80.)),
            (v(40., 12., -95.), v(40., 12., -88.)),
            (v(72., 5., -66.), v(66., 5., -66.)),
            (v(40., 34., -86.), v(40., 27., -86.)),
        ] {
            assert!(blocked(&m, a, b).is_some(), "{a} {b}");
        }
        assert!(blocked(&m, rose::SPHERE - Vec3::X * 15., rose::SPHERE).is_some());
    }
}

#[test]
fn each_part_is_as_high_from_afar_and_light_enough_to_draw() {
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    let gilded = |lod: Lod, _: &'static str| {
        let mut s = Site::new(lod, None, false);
        gilder::draw(&mut s);
        s.0.m
    };
    type Build<'a> = &'a dyn Fn(Lod, &'static str) -> Model;
    let builds: [(Build, &str); 7] = [
        (&building, "south"),
        (&building, "memorial"),
        (&building, "now"),
        (&theodore, "memorial"),
        (&planetarium, "hayden"),
        (&planetarium, "rose"),
        (&gilded, ""),
    ];
    for (build, phase) in builds {
        let models = [Lod::Full, Lod::Mid, Lod::Far].map(|lod| build(lod, phase));
        let count = models.each_ref().map(|m| m.triangles().count());
        let tops = models.each_ref().map(top);
        let lamps = models[0].lamps.len();
        println!("{phase}: {count:?} {tops:?} {lamps} lamps");
        for m in &models {
            assert!((top(m) - tops[0]).abs() < 0.5, "{phase} {tops:?}");
            for p in m.triangles().flatten() {
                assert!(p.x.abs() < 113. && p.z.abs() < 104., "{phase} {p}");
            }
        }
        assert!(lamps <= crate::doors::MAX_LAMPS, "{phase} {lamps}");
        assert!(
            count[0] <= 65_000 && count[1] <= count[0],
            "{phase} {count:?}"
        );
        assert!(count[2] <= count[1], "{phase} {count:?}");
    }
}
