//! The minaret in the park at Lednice, 62 m high, finished in 1804 for a prince who liked a view. Nobody
//! was ever called to prayer from it. It stood taller than any other in lands where there were no mosques.
use super::*;

const WALL: Colour = [226, 208, 176];
const BAND: Colour = [190, 122, 92];
const TRIM: Colour = [246, 236, 212];

pub(super) fn minaret(s: &mut Site) {
    let o = Vec2::ZERO;
    let n = s.steps(20, 16, 10);
    s.block(FLAGS, [0., 0., 26., 26.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        hall(s);
        // Three shafts on one another, each with a gallery round its top.
        s.block(WALL, [0., 0., 8.6, 8.6], 12., 24.);
        s.block(TRIM, [0., 0., 9.4, 9.4], 23.2, 24.);
        s.post(WALL, o, &[(3.9, 24.), (3.6, 38.)], 8);
        s.post(WALL, o, &[(2.7, 38.), (2.5, 50.)], n);
        for (r, y) in [(4.4, 24.), (3.6, 38.), (2.5, 50.)] {
            balcony(s, r, y, n);
        }
        s.post(WALL, o, &[(1.6, 50.), (1.5, 55.4)], n);
        for (r, lo, k) in [(3.7, 26., 5), (2.6, 40., 4)] {
            for i in 0..k {
                let y = lo + 2.6 * i as f32;
                s.post(
                    BAND,
                    o,
                    &[(r + 0.06, y), (r + 0.04, y + 0.7)],
                    if k == 5 { 8 } else { n },
                );
            }
        }
    });
    s.post(
        COPPER,
        o,
        &[(2.1, 55.2), (2.2, 56.2), (1.4, 58.), (0.2, 59.6)],
        n,
    );
    s.post(GOLD, o, &[(0.08, 59.4), (0.34, 60.), (0.08, 60.6)], 6);
    // A half moon on top.
    for i in 0..6 {
        let a = |k: usize| -2.6 + 5.2 * k as f32 / 6. - FRAC_PI_2;
        let at = |k: usize| Vec3::new(0., 61.3 + 0.6 * a(k).sin(), 0.6 * a(k).cos());
        s.rod(GOLD, at(i), at(i + 1), 0.09);
    }
    windows(s);
    for (x, z) in [(-24., 6.), (-20., -20.), (22., -22.), (26., 10.), (4., 27.)] {
        tree(s, Vec2::new(x, z), 11., 1);
    }
}

/// Eight rooms and an open walk under pointed arches, with a small dome at every corner.
fn hall(s: &mut Site) {
    s.block(WALL, [0., 0., 13., 13.], 0., 12.);
    s.block(WALL, [0., 0., 18., 18.], 5.6, 7.);
    s.block(TRIM, [0., 0., 18.8, 18.8], 6.6, 7.2);
    s.merlons_round(18.6, 7.2);
    for i in 0..4 {
        s.placed(Vec2::ZERO, FRAC_PI_2 * i as f32, |s| {
            for z in [-8.6, -5.2, -1.8, 1.8, 5.2, 8.6] {
                s.block(TRIM, [8.6, z, 0.7, 0.7], 0., 5.7);
            }
            for z in bays(17.2, 5) {
                // Horseshoe arches between the posts.
                for side in [-1., 1.] {
                    let a = Vec3::new(8.6, 4., z + side * 1.5);
                    s.beam(WALL, a, Vec3::new(8.6, 5.7, z + side * 0.4), 0.3);
                }
            }
            for z in [-3.6, 0., 3.6] {
                let door = z == 0.;
                let at = Vec3::new(6.54, if door { LOW } else { 1.6 }, z);
                s.light(BAND, at, Vec2::X, [2.2, 4.], true);
                s.light(
                    if door { OAK } else { PANE },
                    at + Vec3::X * 0.06,
                    Vec2::X,
                    [1.5, 3.2],
                    true,
                );
                s.light(BAND, Vec3::new(6.54, 8., z), Vec2::X, [1.8, 3.], true);
                s.light(PANE, Vec3::new(6.6, 8.2, z), Vec2::X, [1.2, 2.4], true);
            }
            let p = Vec2::new(8.2, 8.2);
            s.post(WALL, p, &[(0.8, 7.), (0.8, 9.6)], 8);
            s.post(
                COPPER,
                p,
                &[(1.1, 9.6), (1.2, 10.4), (0.7, 11.4), (0.05, 12.8)],
                8,
            );
            let q = Vec2::new(5.8, 5.8);
            s.post(WALL, q, &[(0.7, 12.), (0.6, 16.)], 8);
            s.post(COPPER, q, &[(0.9, 16.), (0.9, 16.7), (0.05, 18.6)], 8);
        });
    }
}

impl Site<'_> {
    /// Pointed teeth along the edges of a flat square roof.
    fn merlons_round(&mut self, wide: f32, y: f32) {
        if !self.near() {
            return;
        }
        for i in 0..4 {
            self.placed(Vec2::ZERO, FRAC_PI_2 * i as f32, |s| {
                for z in bays(wide - 2.6, 10) {
                    s.taper(TRIM, [0.5 * wide - 0.3, z, 0.4, 1.], y, y + 1.2, [0.3, 0.1]);
                }
            });
        }
    }
}

fn balcony(s: &mut Site, r: f32, y: f32, n: usize) {
    let o = Vec2::ZERO;
    s.post(
        TRIM,
        o,
        &[(r, y - 1.4), (r + 1.2, y - 0.1), (r + 1.2, y + 0.2)],
        n,
    );
    let k = s.steps(16, 12, 8);
    for i in 0..k {
        let [a, b] = [i, i + 1].map(|j| Vec2::from_angle(TAU * j as f32 / k as f32) * (r + 1.05));
        s.rod(TRIM, point(a, y + 1.2), point(b, y + 1.2), 0.08);
        s.rod(TRIM, point(a, y + 0.1), point(a, y + 1.2), 0.06);
    }
}

fn windows(s: &mut Site) {
    for i in 0..4 {
        let v = Vec2::from_angle(FRAC_PI_2 * i as f32);
        for (r, y, h) in [
            (4.34, 14., 3.2),
            (4.34, 18.6, 3.),
            (2.56, 44., 2.2),
            (1.6, 51., 2.4),
        ] {
            s.light(BAND, point(v * r, y), v, [1.3, h + 0.4], true);
            s.light(DARK, point(v * (r + 0.07), y + 0.1), v, [0.8, h], true);
        }
    }
}
