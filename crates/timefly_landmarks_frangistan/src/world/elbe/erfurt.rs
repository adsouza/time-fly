//! The Old Synagogue of Erfurt, among the oldest in Europe with its roof on. After the murders of 1349 it was
//! a store, then a dance hall, and nobody knew what it had been. `-x` is the west front.
use super::*;

const STONE: Colour = [198, 178, 142];
const PATCH: Colour = [176, 150, 118];
const TRIM: Colour = [218, 202, 168];
const FRONT: f32 = -6.;

pub(super) fn synagogue(s: &mut Site) {
    let phase = s.phase;
    let store = phase == Some("store");
    s.block(COBBLES, [-8.6, 0., 5., 22.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let top = if phase == Some("synagogue") { 9. } else { 10.4 };
        s.block(STONE, [0., 0., 12., 13.], 0., top);
        s.ridged(TILES, [0., 0., 12.2, 14.2], top, 9.4);
        gable(s, FRONT, Vec2::NEG_X, top);
        gable(s, 6., Vec2::X, top);
        front(s, store);
        if phase != Some("synagogue") {
            // The new owner built on, to the north and to the south.
            s.block(PATCH, [0.4, 8., 11., 3.4], 0., 8.);
            s.taper(TILES, [0.4, 8., 11.4, 4.], 8., 10.4, [11.4, 0.4]);
            s.block(PATCH, [0.4, -8., 11., 3.2], 0., 7.);
            s.taper(TILES, [0.4, -8., 11.4, 3.8], 7., 9.4, [11.4, 0.4]);
        }
        for side in [-1., 1.] {
            for x in bays(11., 3) {
                let wide = if phase == Some("synagogue") {
                    6.5
                } else {
                    9.65
                };
                let z = side * wide
                    - if phase != Some("synagogue") && side > 0. {
                        -0.05
                    } else {
                        0.
                    };
                let at = Vec3::new(x, 3., z);
                s.light(PANE, at, Vec2::new(0., side), [0.9, 3.], true);
            }
        }
    });
    if store {
        // A beam and a rope, to pull sacks up to the loft.
        let at = Vec3::new(FRONT - 0.2, 16., 0.);
        s.beam(OAK, at + Vec3::X * 0.8, at - Vec3::X * 1.8, 0.16);
        s.beam(
            [190, 170, 130],
            at - Vec3::X * 1.6,
            at - Vec3::new(1.6, 9., 0.),
            0.05,
        );
        s.post(
            [204, 186, 144],
            Vec2::new(FRONT - 1.8, 0.),
            &[(0., 5.8), (0.6, 6.2), (0.3, 7.2)],
            6,
        );
        for (i, z) in [-5., -3.8, 4.8].into_iter().enumerate() {
            let p = Vec2::new(FRONT - 1.2 - 0.3 * i as f32, z);
            s.post([204, 186, 144], p, &[(0.5, 0.), (0.6, 0.8), (0.2, 1.4)], 6);
        }
    }
}

fn gable(s: &mut Site, x: f32, out: Vec2, top: f32) {
    let line = [
        Vec3::new(x, top - 0.1, -6.5),
        Vec3::new(x, top - 0.1, 6.5),
        Vec3::new(x, top + 8.6, 0.),
    ];
    let lift = point(out * 0.12, 0.);
    face(s.m.part(STONE), &line.map(|p| p + lift), point(out, 0.));
}

/// Five narrow windows with a great round one over them, from about 1270.
fn front(s: &mut Site, store: bool) {
    let out = Vec2::NEG_X;
    for (i, z) in [-3.6, -1.8, 0., 1.8, 3.6].into_iter().enumerate() {
        let high = 4.2 + [0., 0.5, 1., 0.5, 0.][i];
        let at = Vec3::new(FRONT, 3.8, z);
        s.light(TRIM, at - Vec3::Y * 0.15, out, [1.2, high + 0.4], true);
        let c = if store { PATCH } else { PANE };
        s.light(c, at - Vec3::X * 0.05, out, [0.8, high], true);
    }
    let rose = Vec3::new(FRONT - 0.14, 12.2, 0.);
    s.medal(TRIM, rose, out, 1.9);
    s.medal(
        if store { PATCH } else { PANE },
        rose - Vec3::X * 0.04,
        out,
        1.55,
    );
    if s.near() && !store {
        for k in 0..6 {
            let v = Vec2::from_angle(PI * k as f32 / 3.);
            let to = rose + Vec3::new(-0.08, v.y * 1.5, v.x * 1.5);
            s.beam(TRIM, rose - Vec3::X * 0.08, to, 0.09);
        }
    }
    if store {
        // Loading doors, cut straight through the old front.
        for (y, high) in [(LOW, 3.6), (5.6, 2.6), (13.4, 2.4)] {
            s.square_pane(OAK, Vec3::new(FRONT - 0.2, y, 0.), out, [2.6, high]);
        }
        s.square_pane(OAK, Vec3::new(FRONT - 0.08, LOW, -4.6), out, [2.4, 3.]);
    } else {
        s.light(TRIM, Vec3::new(FRONT, LOW, 4.4), out, [1.8, 2.8], true);
        s.light(
            OAK,
            Vec3::new(FRONT - 0.05, LOW, 4.4),
            out,
            [1.3, 2.4],
            true,
        );
    }
}
