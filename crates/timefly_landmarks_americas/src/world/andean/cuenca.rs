//! The new cathedral at Cuenca. Everybody in town would fit in it. The towers stop too early because a sum
//! went wrong. `-x` is the front.
use super::*;

const RED: Colour = [186, 112, 82];
const PALE: Colour = [224, 200, 170];
const SKY_BLUE: Colour = [92, 152, 196];

pub(super) fn cathedral(s: &mut Site) {
    let works = s.phase == Some("works");
    s.block(PAVING, [-56., 0., 14., 56.], 0., 0.63);
    if works {
        for (c, h) in [
            ([0., -22., 96., 3.4], 2.6),
            ([0., 22., 96., 3.4], 3.4),
            ([47., 0., 3.4, 44.], 4.),
            ([-46., 0., 4., 44.], 5.),
            ([0., -8., 88., 2.4], 1.8),
            ([0., 8., 88., 2.4], 1.8),
        ] {
            s.broken(RED, c, 0., h);
        }
        for i in 0..8 {
            s.beam(
                OAK,
                Vec3::new(-49. + 1.4 * (i % 2) as f32, 0., -21. + 6. * i as f32),
                Vec3::new(-49., 9., -21. + 6. * i as f32),
                0.15,
            );
        }
        for i in 0..6 {
            s.block(
                tone(RED, 6 * (i % 3)),
                [-30. + 11. * i as f32, 30., 4., 2.6],
                0.,
                1.8,
            );
        }
        folk(
            s,
            &[
                (-20., 0.),
                (-16., 3.),
                (4., -14.),
                (20., 14.),
                (-52., 6.),
                (-53., 7.),
                (-24., 27.),
            ],
            0.,
        );
        return;
    }
    s.block(RED, [2., 0., 94., 45.], 0., 17.);
    s.block(PALE, [2., 0., 94.8, 45.8], 16.4, 17.2);
    s.block(RED, [2., 0., 94., 19.], 17., 25.);
    s.block(PALE, [2., 0., 94.8, 19.8], 24.6, 25.4);
    s.ridged([150, 92, 74], [0., 0., 88., 19.], 25.2, 5.);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for i in 0..11 {
            let x = -38. + 7.8 * i as f32;
            s.light(PALE, Vec3::new(x, 4., 22.55 * side), v, [4., 9.6], false);
            s.light(PANE, Vec3::new(x, 4.4, 22.62 * side), v, [2.9, 8.6], false);
            s.block(RED, [x + 3.9, 23. * side, 1.4, 1.6], 0., 16.4);
            s.light(PANE, Vec3::new(x, 18.6, 9.56 * side), v, [2.4, 4.4], false);
        }
    }
    // Three big domes in a row and some small ones, blue and white, with the tiles sent from Czechoslovakia.
    for (x, r, h) in [(14., 6.6, 30.), (0., 5., 29.), (28., 5., 29.)] {
        dome(
            s,
            [PALE, SKY_BLUE],
            Vec2::new(x, 0.),
            r,
            [h - 3., 7.4, 1.16 * r],
        );
        ribs(s, Vec2::new(x, 0.), r, h + 4.8);
    }
    for (x, z) in [(38., 0.), (14., 15.), (14., -15.)] {
        dome(
            s,
            [PALE, SKY_BLUE],
            Vec2::new(x, z),
            3.6,
            [if z == 0. { 26. } else { 17. }, 4., 3.8],
        );
    }
    front(s);
    folk(
        s,
        &[
            (-54., 4.),
            (-55., 5.),
            (-58., -10.),
            (-53., 16.),
            (-57., 22.),
            (-54., -18.),
        ],
        0.63,
    );
}

/// White stripes on a dome.
fn ribs(s: &mut Site, p: Vec2, r: f32, y: f32) {
    if s.near() {
        for i in 0..8 {
            let v = Vec2::from_angle(i as f32 * PI / 4.);
            for k in 0..5 {
                let at = |t: f32| point(p + 1.01 * r * t.cos() * v, y + 1.18 * r * t.sin());
                s.rod(LIME, at(0.3 * k as f32), at(0.3 * (k + 1) as f32), 0.12);
            }
        }
    }
}

fn front(s: &mut Site) {
    let x = -46.;
    let out = Vec2::NEG_X;
    s.block(RED, [x, 0., 7., 22.], 0., 27.);
    s.block(PALE, [x, 0., 7.6, 22.6], 26.6, 27.4);
    s.taper(RED, [x, 0., 6., 22.], 27.3, 33., [5., 3.]);
    s.figure(LIME, Vec2::new(x, 0.), 33., 3.);
    let f = x - 3.55;
    // A rose window.
    s.medal(PALE, Vec3::new(f, 18.6, 0.), out, 4.8);
    s.medal(PANE, Vec3::new(f - 0.06, 18.6, 0.), out, 4.1);
    if s.near() {
        for i in 0..12 {
            let v = Vec2::from_angle(TAU * i as f32 / 12.);
            s.rod(
                PALE,
                Vec3::new(f - 0.12, 18.6, 0.),
                Vec3::new(f - 0.12, 18.6 + 4.1 * v.y, 4.1 * v.x),
                0.12,
            );
        }
    }
    for z in [-7., 0., 7.] {
        s.light(PALE, Vec3::new(f - 0.02, 0.6, z), out, [5.2, 10.4], false);
        s.light(OAK, Vec3::new(f - 0.08, 0.6, z), out, [3.6, 8.4], false);
    }
    for side in [-1., 1.] {
        let p = Vec2::new(x, 17.4 * side);
        s.block(RED, [p.x, p.y, 10., 12.], 0., 31.);
        for y in [11., 21., 31.] {
            s.block(PALE, [p.x, p.y, 10.8, 12.8], y - 0.4, y + 0.4);
        }
        for v in SIDES {
            let half = if v.x == 0. { 6. } else { 5. };
            for (y, h) in [(12.6, 6.4), (23., 6.)] {
                for t in [-2.4, 2.4] {
                    let q = p + (half + 0.04) * v + t * v.perp();
                    s.light(PALE, point(q, y), v, [2.8, h], false);
                    s.light(DARK, point(q + 0.06 * v, y + 0.3), v, [2., h - 0.8], false);
                }
            }
        }
        // And that's where it stops.
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                s.post(
                    PALE,
                    p + Vec2::new(4.6 * a, 5.6 * b),
                    &[(0.6, 31.4), (0.4, 33.), (0., 34.)],
                    6,
                );
            }
        }
        s.dome_on(RED, [p.x, p.y], 31.3, 3.4, 2.2);
    }
}
