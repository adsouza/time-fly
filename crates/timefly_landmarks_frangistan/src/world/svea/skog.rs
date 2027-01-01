//! Skogskyrkogården, the cemetery in the wood: a hall with no walls, a big cross of granite, a pond and
//! pine trees that nobody cut down. `+z` looks down over the lawn, a little south of west.
use super::*;

const CREAMY: Colour = [226, 216, 194];
const GRANITE: Colour = [92, 90, 94];
const LAWN: Colour = [118, 148, 84];

pub(super) fn cemetery(s: &mut Site) {
    let hall = s.phase == Some("hall");
    if hall {
        monument(s);
        chapels(s);
        pond(s);
        // The cross that's a cross for everybody, or just a cross.
        let p = [-52., -20.];
        s.block(GRANITE, [p[0], p[1], 1.1, 0.8], 0., 13.);
        s.block(GRANITE, [p[0], p[1], 6.4, 0.8], 8.6, 9.7);
        s.block(FLAGS, [-52., -30., 3.6, 90.], 0., 0.63);
        folk(
            s,
            &[
                (-51., -44.),
                (-52.4, -46.),
                (-8., -44.),
                (6., -30.),
                (7., -31.),
            ],
            0.63,
        );
    } else {
        for i in 0..5 {
            for j in 0..9 {
                let p = Vec2::new(-52. + 12. * j as f32, -58. + 24. * i as f32);
                s.block(STONE, [p.x, p.y, 0.8, 0.25], 0., 1.3);
                if (i + j) % 3 == 0 {
                    s.block([206, 96, 110], [p.x, p.y + 0.6, 0.6, 0.5], 0., 0.8);
                }
            }
        }
        s.block([196, 176, 140], [0., -46., 120., 3.4], 0., 0.63);
        folk(s, &[(-20., -45.), (-18.6, -46.), (30., -46.5)], 0.63);
    }
    hill(s, hall);
    wood(s, hall);
}

/// The Monument Hall: a roof on square pillars with a hole in the middle for the rain.
fn monument(s: &mut Site) {
    let (x, z) = (0., -48.);
    s.block(FLAGS, [x, z, 43., 30.], 0., 0.64);
    for (c, lo, hi) in [(CREAMY, 6.9, 8.), (COPPER, 7.95, 8.25)] {
        // Four strips round the hole.
        s.block(c, [x, z + 9.5, 42., 9.], lo, hi);
        s.block(c, [x, z - 9.5, 42., 9.], lo, hi);
        s.block(c, [x - 13., z, 16., 10.], lo, hi);
        s.block(c, [x + 13., z, 16., 10.], lo, hi);
    }
    for i in 0..7 {
        for j in 0..5 {
            let p = [x - 19.5 + 6.5 * i as f32, z - 13. + 6.5 * j as f32];
            if (2..5).contains(&i) && j == 2 {
                continue;
            }
            s.block(CREAMY, [p[0], p[1], 0.85, 0.85], 0.6, 7.);
        }
    }
    // The people going up to the light, in bronze.
    for (i, t) in [2.6, 2.2, 3., 2.4].into_iter().enumerate() {
        s.figure(
            [98, 104, 84],
            Vec2::new(x - 1.2 + 0.8 * i as f32, z),
            0.64,
            t,
        );
    }
}

/// The three chapels behind it, one big and two small, for Holy Cross, Hope and Faith.
fn chapels(s: &mut Site) {
    for (x, z, l, w, h) in [
        (2., -80., 27., 32., 11.),
        (-29., -86., 16., 26., 7.),
        (-52., -88., 16., 26., 7.),
    ] {
        s.block(CREAMY, [x, z, l, w], 0., h);
        s.block(COPPER, [x, z, l + 0.5, w + 0.5], h - 0.05, h + 0.4);
        s.square_pane(
            OAK,
            Vec3::new(x, 0.62, z + 0.5 * w + 0.04),
            Vec2::Y,
            [0.4 * l, 0.62 * h],
        );
    }
    // A long wall with niches in it, beside the path up from the gate.
    s.block(CREAMY, [-48., -70., 1.2, 8.], 0., 3.);
    s.block(CREAMY, [30., -76., 24., 8.], 0., 5.);
    glaze(s, None, [30., -76., 24., 8.], &[1.4], [1.2, 2., 4.]);
}

fn pond(s: &mut Site) {
    let ring = |k: f32| -> Vec<Vec2> {
        let n = 24;
        (0..n)
            .map(|i| {
                let v = Vec2::from_angle(i as f32 * 2. * PI / n as f32);
                Vec2::new(-12., -12.) + k * Vec2::new(20. * v.x, 10.5 * v.y)
            })
            .collect()
    };
    s.polygon([134, 138, 118], &ring(1.05), 0., 0.63);
    s.polygon([72, 98, 112], &ring(1.), 0., 0.68);
    if s.near() {
        for i in 0..16 {
            let v = Vec2::from_angle(2.4 * i as f32) * (0.24 * (i as f32).sqrt());
            let p = Vec2::new(-12. + 20. * v.x, -12. + 10. * v.y);
            s.post([104, 142, 88], p, &[(0.6, 0.6), (0.6, 0.72), (0., 0.73)], 6);
        }
    }
}

/// The hill for thinking on, with twelve elms in a square on top.
fn hill(s: &mut Site, elms: bool) {
    s.placed(Vec2::new(14., 34.), 0., |s| {
        s.mound(
            LAWN,
            &[(34., 0.), (28., 1.6), (18., 5.), (10., 6.6), (0., 6.8)],
            4.,
        );
        if elms {
            s.block(STONE, [0., 0., 13., 13.], 6., 7.2);
            for i in 0..4 {
                let v = Vec2::from_angle(0.5 * PI * i as f32);
                for t in [-6., -2., 2.] {
                    let p = 6. * v + t * v.perp();
                    s.post(OAK, p, &[(0.3, 6.), (0.2, 11.)], 5);
                    s.post(
                        [104, 134, 76],
                        p,
                        &[(0.8, 9.6), (2.4, 12.), (1.6, 15.), (0., 16.6)],
                        s.steps(8, 6, 4),
                    );
                }
            }
        }
    });
}

fn wood(s: &mut Site, hall: bool) {
    for i in 0..46 {
        let v = Vec2::from_angle(2.4 * i as f32) * (11.5 * (i as f32 + 1.).sqrt());
        let p = Vec2::new(1.05 * v.x, -20. + v.y);
        let open =
            p.distance(Vec2::new(14., 34.)) < 36. || (hall && p.x > -66. && p.x < 46. && p.y < 14.);
        if !open {
            pine(s, p, 17. + (i * 5 % 7) as f32, i);
        }
    }
    for i in 0..9 {
        pine(
            s,
            Vec2::new(50. + 5. * (i % 3) as f32, -96. + 12. * i as f32),
            19.,
            i,
        );
        pine(
            s,
            Vec2::new(-68. - 5. * (i % 2) as f32, -96. + 13. * i as f32),
            21.,
            i + 1,
        );
    }
}
