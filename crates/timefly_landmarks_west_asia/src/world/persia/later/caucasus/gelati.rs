//! Gelati, the monastery King David built and was buried in, under a gate where everybody would
//! step on him. Its academy was a famous school.
//!
//! `+x` is a little south of east, `+z` a little west of south.
use super::*;

const PALE: Colour = [208, 196, 168];
const WARM: Colour = [190, 172, 138];
const TURQ: Colour = [104, 140, 128];
const TIN_ROOF: Colour = [126, 134, 130];

pub(super) fn monastery(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 124., 84.], 0., LOW);
    s.block(FLAGS, [-8., 0., 74., 6.], 0., LOW + 0.05);
    s.with_finish(Finish::Stone, |s| {
        s.placed(Vec2::new(12., 0.), 0., |s| virgin(s, stage != "david"));
        academy(s, stage);
        if stage != "david" {
            s.placed(Vec2::new(50.6, 1.), 0., |s| {
                small(s, [19., 12.6, 7.4, 11.]);
                crown(
                    s,
                    [PALE, TURQ],
                    Vec2::new(1.4, 0.),
                    [2.9, 13., 19., 24.],
                    12,
                );
            });
            s.placed(Vec2::new(-23., -9.), 0., nicholas);
            s.placed(Vec2::new(-13., -27.), 0., |s| {
                s.block(WARM, [0., 0., 6., 6.], 0., 6.);
                belfry(s, [WARM, TURQ], Vec2::ZERO, [2.9, 6., 11., 14.], 8);
                s.panel(NIGHT, Vec2::new(0., 3.), Vec2::Y, [2., 3.4], LOW);
            });
        }
        let line = [
            [-60., -36.],
            [-14., -39.],
            [58., -34.],
            [60., 34.],
            [-20., 39.],
            [-60., 38.],
        ]
        .map(Vec2::from);
        each_side(&line, |a, b, _| {
            rampart(s, WARM, [a, b], [0., 3.4], 1.2, 0.)
        });
    });
    for i in 0..s.steps(18, 12, 6) {
        let p = Vec2::new(
            -52. + 104. * spread(i * 3),
            if i % 2 == 0 { 30. } else { -32. } + 4. * spread(i),
        );
        s.cypress(p, LOW, 7. + 5. * spread(i * 5));
    }
}

/// The church of the Virgin, with the chapels and porches later kings leaned on it.
fn virgin(s: &mut Site, chapels: bool) {
    let look = [PALE, TURQ];
    small(s, [30., 19.6, 9.6, 17.]);
    for z in [-5.4, 0., 5.4] {
        let r = if z == 0. { 3.2 } else { 2. };
        let top = if z == 0. { 15. } else { 11. };
        s.post(
            PALE,
            Vec2::new(15., z),
            &[(r, 0.), (r, top)],
            s.steps(16, 10, 5),
        );
        s.post(
            TURQ,
            Vec2::new(15., z),
            &[(1.1 * r, top), (0., top + 0.8 * r)],
            s.steps(16, 10, 5),
        );
    }
    s.block(PALE, [2., 0., 9.6, 9.6], 16., 22.);
    crown(s, look, Vec2::new(2., 0.), [4.7, 21.8, 29., 36.], 16);
    if chapels {
        for z in [-1., 1.] {
            s.block(WARM, [-1., 12.8 * z, 30., 6.], 0., 5.6);
            s.taper(TURQ, [-1., 12.8 * z, 30.6, 6.8], 5.6, 7.6, [30.6, 0.6]);
            for i in 0..s.steps(5, 5, 0) {
                let x = -12. + 5.6 * i as f32;
                s.panel(
                    NIGHT,
                    Vec2::new(x, 15.8 * z),
                    Vec2::Y * z,
                    [1.2, 2.8],
                    LOW + 0.6,
                );
            }
        }
        s.block(WARM, [-17.6, 0., 6., 20.], 0., 6.4);
        s.taper(TURQ, [-17.6, 0., 6.8, 20.6], 6.4, 8.6, [0.6, 20.6]);
        s.panel(NIGHT, Vec2::new(-20.6, 0.), Vec2::NEG_X, [2.6, 4.2], LOW);
    }
}

/// A church on a cross plan: length, width, the arms' width, and their eaves.
fn small(s: &mut Site, [l, w, arm, high]: [f32; 4]) {
    let c = Cross4 {
        size: [l, w],
        arms: [arm, arm],
        at: 0.06 * l,
        low: 0.62 * high,
        high,
        rise: 0.36 * arm,
    };
    cruciform(s, [PALE, TURQ], c);
}

/// Saint Nicholas, a tiny church standing on an open floor of arches.
fn nicholas(s: &mut Site) {
    for out in WAYS {
        s.placed(out * 4.2, facing(out), |s| {
            s.bay(PALE, Vec2::ZERO, 0., [4.6, 4., 5.2], [4.6, 1.2], false);
        });
    }
    s.block(WARM, [0., 0., 10.4, 10.4], 5.2, 5.7);
    s.climb(
        WARM,
        Vec3::new(-10., 0., 4.),
        Vec3::new(-5., 5.6, 4.),
        1.6,
        0.,
    );
    s.block(PALE, [0., 0., 8.4, 4.6], 5.7, 9.8);
    saddle(s, TURQ, [0., 0., 8.4, 4.6], 9.8, 1.5);
    s.block(PALE, [0., 0., 4.6, 8.4], 5.7, 9.8);
    s.placed(Vec2::ZERO, 0.5 * PI, |s| {
        saddle(s, TURQ, [0., 0., 8.4, 4.6], 9.8, 1.5)
    });
    crown(s, [PALE, TURQ], Vec2::ZERO, [1.9, 10.6, 13.8, 16.6], 12);
}

/// The academy: one long hall with stone seats, and tall windows. For centuries it had no roof.
fn academy(s: &mut Site, stage: &str) {
    let at = [-46., 1., 13., 28.];
    let doors = [[0.; 2], [2.6, 4.], [0.; 2], [0.; 2]];
    if stage == "ruin" {
        s.room(WARM, at, 1.1, [0., 6.4], doors);
    } else {
        let c = if stage == "now" { TIN_ROOF } else { TURQ };
        s.room(WARM, at, 1.1, [0., 8.], doors);
        s.placed(Vec2::new(at[0], at[1]), 0.5 * PI, |s| {
            saddle(s, c, [0., 0., 28., 13.], 8., 3.4)
        });
    }
    for x in [-1., 1.] {
        for i in 0..s.steps(6, 6, 0) {
            let z = -10.6 + 4.6 * i as f32;
            if x > 0. && i == 2 {
                continue;
            }
            s.panel(
                NIGHT,
                Vec2::new(at[0] + 6.5 * x, at[1] + z),
                Vec2::X * x,
                [1.3, 3.2],
                2.2,
            );
        }
    }
    s.bay(
        PALE,
        Vec2::new(-37.2, 0.4),
        0.,
        [3., 4.4, 6.4],
        [2.2, 4.4],
        false,
    );
}
