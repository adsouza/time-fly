//! Jelling, where Gorm the Old and Harald Bluetooth put up two mounds, two carved stones and a ship made of
//! standing stones, 356 m long. `+x` runs along the ship, a little west of north; the zero is the North
//! Mound.
use super::*;

const SOUTH: Vec2 = Vec2::new(-159., 0.);
const CHURCH: Vec2 = Vec2::new(-76., 20.);
/// How far the church is turned from the ship.
const TURN: f32 = 2.077;

pub(super) fn mounds(s: &mut Site) {
    let new = s.phase == Some("now");
    for (p, r, h) in [(Vec2::ZERO, 32.5, 8.5), (SOUTH, 36., 11.)] {
        s.placed(p, 0., |s| {
            s.mound(
                GRASS,
                &[
                    (r, 0.),
                    (0.72 * r, 0.52 * h),
                    (0.42 * r, 0.9 * h),
                    (0.24 * r, h),
                    (0., h),
                ],
                4.,
            );
            if new {
                // Steps up it, and somebody who has gone up them.
                let n = s.steps(20, 10, 0);
                for i in 0..n {
                    let t = (i as f32 + 0.5) / n as f32;
                    let x = r * (1. - 0.76 * t);
                    let y = if t < 0.37 {
                        0.52 * h * t / 0.37
                    } else {
                        h * (0.52 + 0.48 * ((t - 0.37) / 0.63))
                    };
                    s.block(STONE, [0., x, 1.8, 0.7 * r / n as f32], y - 0.5, y + 0.3);
                }
            }
        });
        if new {
            folk(s, &[(p.x + 2., 1.), (p.x - 1., 0.)], h);
        }
    }
    ship(s, new);
    stones(s, new);
    match s.phase {
        Some("harald") => wood(s),
        _ => church(s, new),
    }
}

/// Two rows of stones that meet in a point at each end. Now flat white slabs lie where they stood.
fn ship(s: &mut Site, new: bool) {
    let n = s.steps(44, 30, 16);
    for side in [-1., 1.] {
        for i in 0..=n {
            let t = 2. * i as f32 / n as f32 - 1.;
            let p = Vec2::new(178. * t, side * 38. * (1. - t * t));
            if p.distance(Vec2::ZERO) < 31. || p.distance(SOUTH) < 34. {
                continue;
            }
            if new {
                s.block(WHITE, [p.x, p.y, 1.8, 1.8], 0., LOW);
            } else {
                let h = 1.7 + 0.6 * ((i * 7) % 5) as f32 / 5. + 0.6;
                s.post(
                    STONE,
                    p,
                    &[(0.75, 0.), (0.6, 0.7 * h), (0.2, h), (0., h)],
                    5,
                );
            }
        }
    }
}

/// Gorm's stone and Harald's, side by side by the church door, with runes and a beast.
fn stones(s: &mut Site, new: bool) {
    let p = CHURCH + 14. * Vec2::from_angle(TURN + 0.5 * PI);
    s.placed(p, TURN, |s| {
        s.block(COBBLES, [0., 0., 11., 6.], 0., LOW);
        for (x, r, h) in [(-2., 0.7, 1.4), (1.6, 1.4, 2.5)] {
            let lo = 0.6;
            let red = !new;
            s.post(
                STONE,
                Vec2::new(x, 0.),
                &[
                    (r, lo),
                    (0.95 * r, lo + 0.5 * h),
                    (0.5 * r, lo + 0.92 * h),
                    (0., lo + h),
                ],
                6,
            );
            if s.near() {
                let ink: Colour = if red { [172, 62, 48] } else { [104, 98, 92] };
                for k in 0..4 {
                    let y = lo + h * (0.2 + 0.16 * k as f32);
                    let w = 0.55 * r;
                    let z = 0.95 * r;
                    s.beam(
                        ink,
                        Vec3::new(x - w, y, z),
                        Vec3::new(x + w, y + 0.06, z),
                        0.07,
                    );
                }
            }
            if new {
                // Boxes of glass and bronze keep the frost off them.
                for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    s.block(
                        [120, 92, 62],
                        [x + a * (r + 0.3), b * (r + 0.3), 0.1, 0.1],
                        lo,
                        4.,
                    );
                }
                s.block([120, 92, 62], [x, 0., 2. * r + 0.9, 2. * r + 0.9], 4., 4.2);
            }
        }
    });
}

/// Harald's own church, of split logs, and the hall.
fn wood(s: &mut Site) {
    s.placed(CHURCH, TURN, |s| {
        log_box(s, [-3., 0., 17., 10.], [0., 5.4]);
        s.ridged(SHAKES, [-3., 0., 19., 12.4], 5.4, 7.);
        log_box(s, [9., 0., 8., 7.], [0., 4.4]);
        s.ridged(SHAKES, [9., 0., 10., 9.], 4.4, 5.2);
        for (x, half, lo, hi) in [(-11.4, 5., 5.4, 11.8), (12.8, 3.5, 4.4, 9.2)] {
            s.roof_end(LOG, x, half, [lo, hi], 0.4);
        }
        cross(s, Vec2::new(-3., 0.), 12.2, 1.4);
        s.square_pane(DARK, Vec3::new(-11.75, 0.6, 0.), Vec2::NEG_X, [1.6, 2.6]);
    });
    for (x, z, turn) in [(60., 66., 0.1), (12., 70., -0.1), (-34., 66., 0.05)] {
        s.placed(Vec2::new(x, z), turn, |s| {
            log_box(s, [0., 0., 22., 7.], [0., 2.8]);
            s.ridged(SHAKES, [0., 0., 23.4, 9.4], 2.7, 4.6);
            for e in [-1., 1.] {
                s.roof_end(LOG, e * 11., 3.5, [2.8, 6.4], 0.4);
            }
            s.square_pane(DARK, Vec3::new(2., 0.5, 3.75), Vec2::Y, [1.4, 2.]);
        });
    }
    folk(
        s,
        &[
            (-70., 34.),
            (-71., 35.6),
            (-64., 36.),
            (20., 62.),
            (-30., 60.),
            (-31., 59.),
        ],
        0.62,
    );
}

fn church(s: &mut Site, new: bool) {
    let roof = if new { LEAD } else { SHAKES };
    s.placed(CHURCH, TURN, |s| {
        s.block(WHITE, [-1., 0., 17., 9.6], 0., 7.);
        s.ridged(roof, [-1., 0., 17., 10.4], 7., 5.6);
        s.block(WHITE, [11.2, 0., 8., 7.4], 0., 5.8);
        s.ridged(roof, [11.2, 0., 8.2, 8.2], 5.8, 4.4);
        s.roof_end(WHITE, 7.2, 4.8, [7., 12.4], 0.5);
        s.roof_end(WHITE, 15., 3.7, [5.8, 10.], 0.5);
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            for x in [-6., -1., 4.] {
                s.light(DARK, Vec3::new(x, 3., side * 4.84), v, [1.1, 2.4], false);
            }
            s.light(DARK, Vec3::new(11.2, 2.4, side * 3.74), v, [1., 2.], false);
        }
        if new {
            // The tower, with a clock, came four hundred years later.
            s.block(WHITE, [-13.4, 0., 8., 7.6], 0., 13.6);
            s.placed(Vec2::new(-13.4, 0.), 0.5 * PI, |s| {
                s.ridged(LEAD, [0., 0., 7.6, 8.6], 13.6, 5.4)
            });
            for side in [-1., 1.] {
                let v = Vec2::new(0., side);
                steps_up(
                    s,
                    [WHITE, WHITE],
                    [Vec2::new(-13.4, side * 3.9), v],
                    4.,
                    [13.5, 19.6],
                    5,
                );
                s.light(
                    DARK,
                    Vec3::new(-13.4, 9.6, side * 3.84),
                    v,
                    [1.8, 2.8],
                    false,
                );
            }
        } else {
            s.roof_end(WHITE, -9.4, 4.8, [7., 12.4], 0.5);
            s.light(
                DARK,
                Vec3::new(-9.75, 0.6, 0.),
                Vec2::NEG_X,
                [1.8, 3.],
                false,
            );
        }
    });
    folk(s, &[(-68., 40.), (-66., 41.), (-90., 40.)], 0.62);
}
