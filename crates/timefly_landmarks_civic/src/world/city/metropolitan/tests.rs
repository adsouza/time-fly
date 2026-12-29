use super::*;
use crate::interiors::probe::{blocked, open_sky};

const PARTS: [&str; 5] = [
    "metropolitan-museum-of-art",
    "temple-of-dendur",
    "met-arms-and-armor",
    "astor-court",
    "met-roof-garden",
];

fn part(name: &str, lod: Lod, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    build(&mut s, name);
    s.0.m
}

/// The museum with everything beside it, as the fly meets it.
fn whole(lod: Lod, phase: &'static str) -> Model {
    let mut m = part(PARTS[0], lod, phase);
    let others = if phase == "now" {
        &PARTS[1..]
    } else {
        &PARTS[2..3]
    };
    for name in others {
        let other = part(name, lod, phase);
        m.colliders.extend(other.colliders);
    }
    m
}

fn clear(m: &Model, way: &[Vec3]) {
    for leg in way.windows(2) {
        assert_eq!(blocked(m, leg[0], leg[1]), None, "{leg:?}");
    }
}

const EYE: f32 = LEVEL + 1.9;
const HIGH: f32 = UPPER + 1.9;

/// Up the steps from the avenue into the Great Hall.
fn way_in() -> Vec<Vec3> {
    vec![
        v(0., 6., 101.),
        v(0., EYE + 0.6, 86.),
        v(0., EYE, 74.),
        v(-3.6, EYE, 66.),
    ]
}

/// From the Great Hall up the staircase to the balcony.
fn upstairs() -> Vec<Vec3> {
    let mut way = way_in();
    way.extend([
        v(0., EYE, 57.),
        v(0., EYE, 49.),
        v(0., UPPER + 2.4, 23.),
        v(0., HIGH, 21.),
        v(0., UPPER + 3., 24.),
        v(0., UPPER + 3., 46.),
        v(0., HIGH, 51.),
    ]);
    way
}

#[test]
fn a_ring_of_halls_leads_back_to_the_great_hall() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = whole(lod, "now");
        let mut way = way_in();
        way.extend([
            // Under the balcony's end to the Egyptian galleries.
            v(4.2, EYE, 62.6),
            v(29.4, EYE, 62.6),
            v(29.4, EYE, 50.4),
            v(48., EYE, 50.1),
            v(133.5, EYE, 50.1),
            v(133.5, EYE, 42.),
            // Round the water to the temple's gate.
            v(117.8, EYE, 41.6),
            v(117.8, 9.6, 12.),
            v(124., 9.6, 20.),
            v(134.2, 8.2, 20.),
            v(134.2, 8.2, 11.),
            v(134.2, 8.2, 3.),
            v(134.2, 7.6, -1.6),
            v(134.2, 7.6, -5.5),
            v(134.2, 7.6, -10.),
            v(134.2, 7.6, -1.6),
            v(134.2, 8.2, 3.),
            v(124., 9.6, 5.),
            v(116.9, 7.6, -10.),
            v(116.9, EYE, -19.8),
            v(90., EYE, -20.),
            v(74.2, EYE, -20.),
            v(74.2, EYE, -10.),
            v(74.2, 8., -6.4),
            v(74.2, 8., 0.),
            v(57., EYE, 1.),
            v(4., EYE, 1.),
            v(-6.7, EYE, 6.),
            v(-6.7, EYE, 13.),
            v(-6.7, EYE, 49.),
            v(-4.2, EYE, 51.),
            v(-4.2, EYE, 58.),
            v(-3.6, EYE, 66.),
        ]);
        clear(&m, &way);
        // From the American Wing's court through the choir screen's gate.
        clear(
            &m,
            &[
                v(60., EYE, -20.7),
                v(12., EYE, -20.7),
                v(0.1, EYE, -24.),
                v(0.1, EYE, -34.),
            ],
        );
    }
}

#[test]
fn the_staircase_leads_to_the_scholars_garden() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = whole(lod, "now");
        let mut way = upstairs();
        way.extend([
            v(20., HIGH, 51.),
            v(29.4, HIGH, 62.6),
            v(39., HIGH, 62.6),
            v(39., HIGH, 52.2),
            v(106.8, HIGH, 52.2),
            v(106.8, HIGH, 62.),
            v(105., HIGH, 66.9),
            v(111., HIGH, 66.9),
            v(114., HIGH, 66.9),
            v(118., HIGH, 63.4),
            v(126., HIGH, 63.4),
            v(131.5, HIGH, 63.5),
            v(136., HIGH, 63.5),
        ]);
        clear(&m, &way);
    }
}

#[test]
fn the_older_museum_has_its_staircase_and_medieval_hall() {
    for (lod, phase) in [
        (Lod::Full, "avenue"),
        (Lod::Mid, "avenue"),
        (Lod::Full, "knights"),
        (Lod::Mid, "knights"),
    ] {
        let m = whole(lod, phase);
        clear(&m, &upstairs());
        let mut way = way_in();
        way.extend([
            v(-4.2, EYE, 58.),
            v(-4.2, EYE, 51.),
            v(-6.7, EYE, 49.),
            v(-6.7, EYE, 10.),
            v(0.1, EYE, -8.),
            v(0.1, EYE, -34.),
        ]);
        clear(&m, &way);
        // The armor moved in behind the medieval hall in 1956.
        let armor = [v(2., EYE, 1.), v(57., EYE, 1.), v(78., EYE, 3.6)];
        if phase == "knights" {
            clear(&m, &armor);
        } else {
            assert!(blocked(&m, armor[0], armor[1]).is_some());
        }
        let into_egypt = [v(29.4, EYE, 50.4), v(36., EYE, 50.4)];
        assert!(blocked(&m, into_egypt[0], into_egypt[1]).is_some());
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    for phase in ["avenue", "knights", "now"] {
        let m = part(PARTS[0], Lod::Full, phase);
        let mut from = vec![
            v(0., 8., 62.6),
            v(17., 16., 62.6),
            v(0., 16., 30.),
            v(-6.7, 8., 30.),
        ];
        if phase == "now" {
            from.extend([v(39., 15., 60.), v(70., 15., 52.), v(105., 15., 60.)]);
        }
        for from in from {
            assert_eq!(open_sky(&m, from), None, "{phase} {from}");
        }
        let m = part(PARTS[2], Lod::Full, phase);
        let mut from = vec![v(0., 8., 6.), v(0., 8., -20.)];
        if phase == "knights" {
            from.extend([v(74., 8., 0.), v(30., 8., 1.)]);
        }
        if phase == "now" {
            from.extend([
                v(74., 8., 0.),
                v(74., 8., 9.),
                v(30., 8., 1.),
                v(30., 8., -21.),
                v(105., 8., -20.),
            ]);
        }
        for from in from {
            assert_eq!(open_sky(&m, from), None, "{phase} {from}");
        }
    }
    let m = part(PARTS[1], Lod::Full, "now");
    for from in [v(80., 8., 50.), v(134.2, 8., -5.), v(134.2, 8., -10.)] {
        assert_eq!(open_sky(&m, from), None, "{from}");
    }
}

#[test]
fn the_glass_holds_the_fly_and_the_roof_garden_is_open() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = whole(lod, "now");
        for (a, b) in [
            (v(149., 8., 0.), v(156., 8., 0.)),
            (v(143., 18., 10.), v(153., 18., 10.)),
            (v(122., 20., 63.), v(122., 28., 63.)),
            (v(70., 10., -50.), v(70., 10., -60.)),
            (v(70., 18., -40.), v(70., 24., -40.)),
            (v(128., 8., -5.), v(134., 8., -5.)),
            (v(17., 20., 62.6), v(17., 28., 62.6)),
        ] {
            assert!(blocked(&m, a, b).is_some(), "{a} {b}");
        }
        clear(
            &m,
            &[
                v(-112., 34., -38.),
                v(-112., 23.4, -38.),
                v(-135., 23.4, -34.),
            ],
        );
    }
}

#[test]
fn each_part_is_as_high_from_afar_and_light_enough_to_draw() {
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    for (name, phase) in PARTS.map(|name| (name, "now")).into_iter().chain([
        (PARTS[0], "avenue"),
        (PARTS[2], "avenue"),
        (PARTS[2], "knights"),
    ]) {
        let models = [Lod::Full, Lod::Mid, Lod::Far].map(|lod| part(name, lod, phase));
        let count = models.each_ref().map(|m| m.triangles().count());
        let tops = models.each_ref().map(top);
        let lamps = models[0].lamps.len();
        println!("{name} {phase}: {count:?} {tops:?} {lamps} lamps");
        for m in &models {
            assert!((top(m) - tops[0]).abs() < 0.8, "{name} {phase} {tops:?}");
            for p in m.triangles().flatten() {
                assert!(p.x.abs() < 156. && p.z.abs() < 102., "{name} {phase} {p}");
            }
        }
        assert!(lamps <= crate::doors::MAX_LAMPS, "{name} {phase} {lamps}");
        assert!(
            count[0] <= 65_000 && count[1] <= count[0],
            "{name} {phase} {count:?}"
        );
        assert!(count[2] <= count[1], "{name} {phase} {count:?}");
    }
}
