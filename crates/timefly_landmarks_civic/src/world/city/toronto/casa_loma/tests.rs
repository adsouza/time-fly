use super::*;
use crate::interiors::probe::{blocked, hits, open_sky, top_near};

fn castle(lod: Lod) -> Model {
    let mut s = Site::new(lod, None, false);
    draw(&mut s);
    s.0.m
}

/// The ways the fly takes, each a run of straight legs.
fn ways() -> Vec<(&'static str, Vec<Vec3>)> {
    let y = 2.4;
    let hall = v(-8.9, y, 3.);
    let alley = v(-3., y, 4.95);
    let dome = v(24., y, 4.95);
    vec![
        (
            "in from the drive",
            vec![v(-8.9, 2.6, -22.), v(-8.9, y, -8.), hall],
        ),
        (
            "up to the roof",
            vec![hall, v(-12.2, 8., 6.), v(-12.2, 15.5, 5.6)],
        ),
        (
            "to the gallery",
            vec![v(-12.2, 8., 6.), v(-12.2, 7.6, -1.6)],
        ),
        ("into the bay", vec![v(-13.6, 5., 8.), v(-13.6, 5., 17.4)]),
        (
            "out to the terrace",
            vec![hall, v(-8.6, y, 13.), v(-8.6, y, 22.), v(-8.6, 6., 34.)],
        ),
        ("along the corridor", vec![hall.with_z(4.95), alley, dome]),
        (
            "to the library",
            vec![v(-0.8, y, 4.95), v(-0.8, y, 9.), v(-2.3, y, 17.)],
        ),
        ("to the study", vec![v(-0.8, y, 4.95), v(-0.8, y, 1.)]),
        (
            "through the dining room",
            vec![
                v(8.6, y, 4.95),
                v(8.6, y, 8.6),
                v(6.2, y, 10.),
                v(6.2, y, 16.),
                v(8.6, y, 17.),
                v(8.6, y, 28.),
            ],
        ),
        (
            "to the oak room",
            vec![v(-14., y, 5.7), v(-21., y, 5.7), v(-21., y, 12.)],
        ),
        (
            "round the fountain",
            vec![
                dome,
                v(31.5, 3.6, 4.95),
                v(33.2, 3.8, 3.),
                v(35.4, 3.6, 4.95),
            ],
        ),
        (
            "under the loggia",
            vec![v(-0.95, 2.6, -14.), v(-0.95, 2.6, -6.)],
        ),
        (
            "under the balcony",
            vec![v(5.1, 2.6, 30.), v(5.1, 2.6, 21.), v(-1., 2.6, 21.3)],
        ),
        (
            "under the west wing",
            vec![v(-25.4, 2.6, 30.), v(-25.4, 2.6, 18.)],
        ),
    ]
}

#[test]
fn the_fly_goes_from_room_to_room() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = castle(lod);
        for (what, way) in ways() {
            for leg in way.windows(2) {
                assert_eq!(blocked(&m, leg[0], leg[1]), None, "{lod:?} {what}: {leg:?}");
            }
        }
    }
}

#[test]
fn the_rooms_keep_the_sky_out() {
    let m = castle(Lod::Full);
    for p in [
        v(-8.9, 3., -8.),
        v(-12.2, 8., 6.),
        v(-16., 14., 5.6),
        v(-13.6, 5., 17.),
        v(-16., 7.6, -2.),
        v(6., 3., 4.95),
        v(0., 3., 9.),
        v(-2.3, 3., 17.),
        v(6., 3., 10.),
        v(-2., 3., 1.),
        v(-24., 3., 7.),
        v(24., 4., 3.),
        v(34.5, 4., 4.95),
    ] {
        assert_eq!(open_sky(&m, p), None, "{p}");
    }
}

/// The towers and ridges stand as high as they were surveyed.
#[test]
fn the_towers_have_their_own_heights() {
    let m = castle(Lod::Full);
    let [scottish, norman] = [towers::SCOTTISH, towers::NORMAN];
    for ([x, z], r, high) in [
        (scottish, 1., 40.6),
        ([norman[0] - 4.8, norman[1]], 1., 26.9),
        ([-8.85, -8.4], 4.6, 26.3),
        ([HALL_X[1], MID_Z], 0.5, RIDGE),
    ] {
        let top = top_near(&m, x, z, r);
        assert!((top - high).abs() < 0.6, "{x} {z}: {top}");
    }
}

#[test]
fn it_thins_out_with_distance_and_is_as_high() {
    let models = [Lod::Full, Lod::Mid, Lod::Far].map(castle);
    let count = models.each_ref().map(|m| m.triangles().count());
    println!(
        "{count:?}, {} lamps, {} colliders",
        models[0].lamps.len(),
        models[0].colliders.len()
    );
    assert!(count[0] < 60_000 && count[1] < count[0] / 2 && count[2] < count[1] / 2);
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    for m in &models {
        assert!((top(m) - top(&models[0])).abs() < 0.2, "{}", top(m));
        assert!(m.lamps.len() <= crate::doors::MAX_LAMPS);
    }
    assert!(
        !hits(&models[0].colliders, v(-8.9, 2.6, -14.), 0.4),
        "the porch is open"
    );
}
