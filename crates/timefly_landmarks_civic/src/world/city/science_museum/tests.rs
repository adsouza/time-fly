use super::*;
use crate::interiors::probe::{blocked, hits, open_sky};

fn building(lod: Lod, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    museum(&mut s);
    s.0.m
}

#[test]
fn the_way_leads_from_the_road_to_the_engine() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = building(lod, "now");
        let up = FLOORS[2] + 1.9;
        let along = (PASSAGE[0] + PASSAGE[1]) / 2.;
        let way = [
            v(155., 2.8, MID),
            v(128., 2.8, MID),
            v(120., up, MID),
            v(88., up, MID),
            v(88., up, along),
            v(77., up, along),
            v(77., up - 0.3, 24.),
            winton::ENGINE.at + v(1., 0.8, -1.4),
        ];
        for leg in way.windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{lod:?} {leg:?}");
        }
        for z in DOORS {
            let leg = [v(150., 2.6, z), v(135., 2.6, z)];
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{lod:?} {leg:?}");
        }
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    for phase in ["east", "now"] {
        let m = building(Lod::Full, phase);
        let mut from = vec![
            v(116., 3., MID),
            v(90., 4., -12.),
            v(137., 9., 6.),
            v(110., 15.5, -9.),
            v(88., 21.5, 8.),
            v(125., 22., MID),
        ];
        if phase == "now" {
            from.extend([v(78., 15., 8.), v(55., 15., 27.), v(60., 15., 9.)]);
        }
        for from in from {
            assert_eq!(open_sky(&m, from), None, "{phase} {from}");
        }
    }
    let m = building(Lod::Full, "now");
    let engine = winton::ENGINE.at;
    for p in [
        engine + Vec3::Y * 0.3,
        v(90., FLOORS[1] - 0.2, MID),
        v(112.5, FLOORS[2] - 0.1, MID),
        v(112., VAULT_CROWN, MID),
        v(100., 24., 0.) - Vec3::X * 17.,
    ] {
        assert!(hits(&m.colliders, p, 0.2), "{p}");
    }
}

const VAULT_CROWN: f32 = hall::VAULT;

#[test]
fn the_engine_is_shown_only_since_the_gallery_opened() {
    for (phase, engines) in [("east", 0), ("centre", 0), ("now", 1)] {
        let m = building(Lod::Full, phase);
        assert_eq!(m.engines.len(), engines, "{phase}");
        assert!(
            m.lamps.len() <= crate::doors::MAX_LAMPS,
            "{}",
            m.lamps.len()
        );
        assert_eq!(m.doors.len(), 3);
    }
    let m = building(Lod::Full, "now");
    let at = winton::ENGINE.at;
    let near = m.lamps.iter().filter(|l| l.at.distance(at) < 4.);
    assert!(near.count() >= 2);
}

#[test]
fn it_is_as_high_from_afar_and_light_enough_to_draw() {
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    for phase in ["east", "centre", "now"] {
        let count = [Lod::Full, Lod::Mid, Lod::Far].map(|lod| {
            let m = building(lod, phase);
            assert!((top(&m) - hall::VAULT).abs() < 0.2, "{lod:?} {}", top(&m));
            for p in m.triangles().flatten() {
                assert!(p.x.abs() < 146. && p.z.abs() < 38., "{lod:?} {p}");
            }
            m.triangles().count()
        });
        println!("{phase}: {count:?}");
        assert!(
            count[0] <= 65_000 && count[1] <= count[0] && count[2] <= count[1],
            "{count:?}"
        );
    }
}
