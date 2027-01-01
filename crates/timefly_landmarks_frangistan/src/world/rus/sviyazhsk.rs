//! The wooden Trinity church of Sviyazhsk, which came down the Volga in pieces with a whole fortress round
//! it. `+x` is where the altar looks, north-east.
use super::*;

const BOARDS: Colour = [166, 142, 112];

pub(super) fn trinity(s: &mut Site) {
    let first = s.phase == Some("first");
    s.block(GRASS, [0., 0., 62., 54.], 0., 0.62);
    let y = |hi: f32| [0.5, hi];
    if first {
        log_box(s, [0., 0., 10., 10.], y(9.));
        log_box(s, [8., 0., 5., 6.6], y(6.));
        log_box(s, [-9.6, 1., 9., 9.6], y(5.2));
    } else {
        // In the last centuries it was covered with boards.
        s.block(BOARDS, [0., 0., 10.6, 10.6], 0., 9.);
        s.block(BOARDS, [8., 0., 5.6, 7.], 0., 6.);
        s.block(BOARDS, [-9.6, 1., 9.4, 10.], 0., 5.2);
        if s.near() {
            for v in SIDES {
                for t in bays(10.6, s.steps(14, 7, 0).max(1)) {
                    let p = 5.36 * v + t * v.perp();
                    s.block(LOG, [p.x, p.y, 0.14, 0.14], 0.6, 8.9);
                }
            }
        }
    }
    s.gabled(SHAKES, [8.4, 0., 6.6, 8.], [5.9, 8.8]);
    s.gabled(SHAKES, [-10., 1., 11., 11.6], [5.1, 8.8]);
    // Eight sides on the box, and the roof.
    s.taper(SHAKES, [0., 0., 12., 12.], 8.9, 10.2, [9., 9.]);
    s.post(
        if first { LOG } else { BOARDS },
        Vec2::ZERO,
        &[(4.9, 9.6), (4.9, 13.)],
        8,
    );
    let top = if first {
        s.post(SHAKES, Vec2::ZERO, &[(5.8, 12.7), (0.7, 23.)], 8);
        23.
    } else {
        s.post(IRON, Vec2::ZERO, &[(5.6, 12.8), (0.8, 18.6)], 8);
        18.6
    };
    s.post(LOG, Vec2::ZERO, &[(0.7, top - 0.4), (0.7, top + 1.4)], 8);
    s.onion(
        if first { SHAKES } else { IRON },
        Vec2::ZERO,
        top + 1.3,
        [0.95, 2.4],
        0.42,
    );
    cross(s, Vec2::ZERO, top + 3.5, 1.5);
    for (at, v) in [
        (Vec2::new(0., 5.4), Vec2::Y),
        (Vec2::new(0., -5.4), Vec2::NEG_Y),
        (Vec2::new(-9.6, 6.1), Vec2::Y),
    ] {
        s.square_pane(DARK, point(at, 3.), v, [0.9, 1.1]);
    }
    // The porch on turned posts.
    for z in [-3., 1., 5.] {
        s.post(
            LOG,
            Vec2::new(-17.2, z),
            &[(0.3, 0.5), (0.22, 1.8), (0.32, 2.4), (0.3, 4.)],
            6,
        );
    }
    s.block(LOG, [-15.6, 1., 4., 9.6], 0., 1.3);
    s.taper(SHAKES, [-15.8, 1., 5., 10.6], 3.9, 5.2, [1.6, 8.]);
    s.square_pane(OAK, Vec3::new(-14.44, 1.3, 1.), Vec2::NEG_X, [1.5, 2.3]);
    if first {
        fortress(s);
    } else {
        for (i, p) in [
            (20., -18.),
            (22., 14.),
            (-24., -18.),
            (-22., 20.),
            (4., 22.),
        ]
        .iter()
        .enumerate()
        {
            tree(s, Vec2::from(*p), 7. + (i % 3) as f32, i);
        }
    }
}

/// A corner of the walls: two rows of logs with a walk on them, a tower, and people who put it all together.
fn fortress(s: &mut Site) {
    for (a, b, out) in [
        (Vec2::new(-28., -23.), Vec2::new(20., -23.), Vec2::NEG_Y),
        (Vec2::new(27., -17.), Vec2::new(27., 24.), Vec2::X),
    ] {
        for d in [0., -3.] {
            logs(s, [a + d * out, b + d * out], [0.5, 5.2]);
        }
        let mid = 0.5 * (a + b) - 1.5 * out;
        let long = a.distance(b) + 0.8;
        let size = if out.x != 0. {
            [4.4, long]
        } else {
            [long, 4.4]
        };
        s.block(LOG, [mid.x, mid.y, size[0], size[1]], 5.1, 5.4);
        logs(s, [a, b], [5.4, 6.6]);
        s.taper(
            SHAKES,
            [mid.x, mid.y, size[0] + 1., size[1]],
            7.6,
            9.,
            [size[0] * 0.2, size[1]],
        );
        for t in bays(long, 7) {
            let p = mid - 1.8 * out + t * out.perp();
            s.block(LOG, [p.x, p.y, 0.26, 0.26], 5.3, 7.8);
            let q = mid + 1.5 * out + t * out.perp();
            s.block(LOG, [q.x, q.y, 0.26, 0.26], 6.4, 7.8);
        }
    }
    log_box(s, [25., -21., 7.6, 7.6], [0.5, 11.]);
    log_box(s, [25., -21., 9., 9.], [10.8, 13.]);
    s.taper(SHAKES, [25., -21., 11., 11.], 12.8, 20., [0.4, 0.4]);
    // Logs still to be put in their places. They're all numbered.
    for i in 0..9 {
        let y = 0.9 + 0.55 * (i / 4) as f32;
        let z = 13. + 0.7 * (i % 4) as f32 + 0.35 * (i / 4) as f32;
        s.beam(LOG, Vec3::new(4., y, z), Vec3::new(12., y, z), 0.55);
    }
    for (i, p) in [(2., 14.), (14., 15.), (8., 18.), (16., -14.), (-6., -16.)]
        .iter()
        .enumerate()
    {
        let c = [[176, 74, 60], [198, 190, 172], [98, 112, 136]][i % 3];
        s.figure(c, Vec2::from(*p), LOW, 1.7);
    }
}
