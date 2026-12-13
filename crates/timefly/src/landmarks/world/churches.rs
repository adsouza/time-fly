//! Church silhouettes, including earlier states of the same sites.
use super::*;

fn spire(s: &mut Site, p: [f32; 2], w: f32, lo: f32, bell: f32, top: f32) {
    let [x, z] = p;
    s.block(WHITE, [x, z, w, w], lo, bell);
    s.taper(TILE, [x, z, w + 0.6, w + 0.6], bell, top, [0.15, 0.15]);
    if s.near() {
        for d in [-1., 1.] {
            s.block(
                DARK,
                [x + d * w / 2., z, 0.18, w * 0.37],
                bell - w * 0.86,
                bell - 0.8,
            );
            s.block(
                DARK,
                [x, z + d * w / 2., w * 0.37, 0.18],
                bell - w * 0.86,
                bell - 0.8,
            );
        }
    }
}
pub(super) fn hallgrimskirkja(s: &mut Site) {
    s.block(WHITE, [7., 0., 59., 24.], 0., 17.);
    s.taper(METAL, [7., 0., 60., 25.], 17., 26., [60., 0.4]);
    s.turn(PALE, [34., 0.], &[(9., 0.), (9., 17.), (0., 24.)]);
    let n = s.steps(20, 10, 5);
    for sign in [-1., 1.] {
        for i in 0..n {
            let t = i as f32 / n as f32;
            let y = 7. + 45. * (1. - t).powf(3.);
            s.block(
                if i % 2 == 0 { WHITE } else { [198, 197, 186] },
                [
                    -25. + 6. * t,
                    sign * (5. + (i as f32 + 0.5) * 21. / n as f32),
                    10. - 5. * t,
                    21. / n as f32,
                ],
                0.,
                y,
            );
        }
    }
    spire(s, [-28., 0.], 11., 0., 63., 74.5);
    s.block(DARK, [-33.6, 0., 0.4, 4.], 0., 14.);
    if s.full() {
        for i in -2..=2 {
            s.block(METAL, [-33.8, i as f32 * 1.25, 0.6, 0.42], 16., 53.);
        }
        s.beam(
            WHITE,
            Vec3::new(-34., 56., 0.),
            Vec3::new(-34.4, 56., 0.),
            2.1,
        );
    }
}

pub(super) fn las_lajas(s: &mut Site) {
    // The walled cut puts the river below the two abutments. Leave the arch open.
    s.block(WATER, [0., 0., 111., 43.], 0., 0.8);
    for x in [-43., 43.] {
        s.taper(STONE, [x, 0., 26., 44.], 0., 43., [20., 43.]);
    }
    s.block(STONE, [0., 0., 90., 12.], 40., 44.);
    let n = s.steps(30, 14, 7);
    let curve = |i: usize| {
        let a = PI * i as f32 / n as f32;
        Vec3::new(34. * a.cos(), 6. + 33. * a.sin(), 0.)
    };
    for i in 0..n {
        let (a, b) = (curve(i), curve(i + 1));
        for z in [-5., 5.] {
            s.beam(PALE, a + Vec3::Z * z, b + Vec3::Z * z, 1.6);
            s.block(STONE, [a.x, z, 1.2, 1.3], a.y, 41.);
        }
    }
    s.block(TILE, [-27., 0., 43., 22.], 40., 48.);
    if s.phase.is_some() {
        return;
    }
    s.block(STONE, [-27., 0., 40., 17.], 48., 69.);
    s.taper(TILE, [-27., 0., 41., 18.], 69., 78., [41., 0.8]);
    spire(s, [-32., 0.], 7., 68., 82., 95.);
    for z in [-8., 8.] {
        spire(s, [-8., z], 5., 48., 73., 88.);
        for i in 0..6 {
            let x = -15. - 6. * i as f32;
            s.block(WHITE, [x, z, 1.2, 4.], 48., 71.);
            if s.near() {
                s.block(GLASS, [x + 3., z, 3., 1.5], 53., 66.);
            }
        }
    }
}
