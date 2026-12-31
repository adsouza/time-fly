//! The Valongo wharf, as it is now: the stones, in the ground, with a rail to stand at. Nothing else's
//! drawn. `+z` is where the sea was.
use super::*;

const COBBLE: Colour = [138, 132, 124];
const CUT: Colour = [178, 172, 162];

pub(super) fn wharf(s: &mut Site) {
    let [l, w] = [26., 30.];
    // The street round it's higher than the stones are.
    for side in [-1., 1.] {
        s.block(PAVING, [0., (0.5 * w + 2.5) * side, l + 10., 5.], 0., 2.6);
        s.block(PAVING, [(0.5 * l + 2.5) * side, 0., 5., w], 0., 2.6);
    }
    s.block([170, 156, 132], [0., 0., l, w], 0., 0.62);
    // The rough stones of 1811, and the neat ones of 1843 on top of a part of them.
    let n = s.steps(26, 14, 7);
    for i in 0..n {
        for j in 0..s.steps(12, 7, 4) {
            let m = s.steps(12, 7, 4);
            let p = Vec2::new(
                -11.6 + 23.2 * i as f32 / (n - 1) as f32,
                -12. + 17. * j as f32 / (m - 1) as f32,
            );
            let k = (i * 5 + j * 3) % 7;
            if !(p.x > 1. && p.y < -4.) {
                s.block(
                    tone(COBBLE, 5 * k as i32 - 14),
                    [p.x, p.y, 20. / n as f32, 15. / m as f32],
                    0.5,
                    0.7 + 0.02 * k as f32,
                );
            }
        }
    }
    s.block(CUT, [7., -9., 11., 8.], 0.5, 1.3);
    if s.near() {
        for i in 0..5 {
            s.block(
                tone(CUT, -22),
                [2.4 + 2.3 * i as f32, -9., 0.08, 8.],
                1.28,
                1.32,
            );
        }
        for j in 0..4 {
            s.block(
                tone(CUT, -22),
                [7., -11.8 + 1.9 * j as f32, 11., 0.08],
                1.28,
                1.32,
            );
        }
    }
    // Steps down to where the water came to.
    for k in 0..3 {
        s.block(
            tone(CUT, -8 * k),
            [0., 8. + 1.6 * k as f32, 23., 1.5],
            0.,
            0.95 - 0.1 * k as f32,
        );
    }
    // One plain column, which they put up in 1843 and is still there.
    s.post(
        CUT,
        Vec2::new(-15.6, -17.6),
        &[(0.9, 2.6), (0.9, 3.4), (0.5, 3.6), (0.42, 9.6), (0.7, 10.)],
        10,
    );
    s.boulder(CUT, Vec2::new(-15.6, -17.6), 10., 0.6);
    let y = 2.6;
    for side in [-1., 1.] {
        s.beam(
            [90, 96, 98],
            Vec3::new(-13.4, y + 1.1, 15.4 * side),
            Vec3::new(13.4, y + 1.1, 15.4 * side),
            0.05,
        );
        s.beam(
            [90, 96, 98],
            Vec3::new(13.4 * side, y + 1.1, -15.4),
            Vec3::new(13.4 * side, y + 1.1, 15.4),
            0.05,
        );
        for i in 0..s.steps(13, 7, 4) {
            let t = i as f32 / (s.steps(13, 7, 4) - 1) as f32;
            s.beam(
                [90, 96, 98],
                Vec3::new(-13.4 + 26.8 * t, y, 15.4 * side),
                Vec3::new(-13.4 + 26.8 * t, y + 1.1, 15.4 * side),
                0.05,
            );
        }
    }
    folk(
        s,
        &[
            (-6., 17.2),
            (-5., 17.4),
            (4., -17.2),
            (10., 17.2),
            (15.4, 2.),
        ],
        y,
    );
}
