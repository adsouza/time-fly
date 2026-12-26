//! Saint Joseph's in Le Havre, the lighthouse in the middle of a city that had been bombed flat: one
//! room of concrete under a tower that is empty all the way up, with 12,768 panes of coloured glass.
use super::*;

const CONCRETE: Colour = [186, 176, 158];
const PALE: Colour = [204, 196, 178];
/// Half the width of the great room, and where the eight-sided tower starts and ends.
const HALF: f32 = 20.;
const FOOT: f32 = 24.;
const HEAD: f32 = 84.;
const GLASS: [Colour; 7] = [
    [226, 132, 52],
    [236, 190, 78],
    [180, 62, 62],
    [92, 142, 96],
    [84, 118, 170],
    [146, 96, 150],
    [236, 226, 196],
];

pub(super) fn church(s: &mut Site) {
    s.block([190, 184, 172], [0., 0., 72., 48.], 0., LOW);
    walls(s);
    tower(s);
    s.post(
        CONCRETE,
        Vec2::ZERO,
        &[(3.4, 98.), (2.2, 100.), (1.6, 104.)],
        8,
    );
    s.rod([96, 98, 100], Vec3::Y * 103.6, Vec3::Y * 107., 0.24);
    s.beam(
        [96, 98, 100],
        Vec3::new(-0.9, 105.6, 0.),
        Vec3::new(0.9, 105.6, 0.),
        0.16,
    );
}

/// Four walls of glass blocks in a frame, with a door in the west one, and a lower hall at each end.
fn walls(s: &mut Site) {
    for (k, out) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let door = k == 2;
        s.placed(out * (HALF - 0.4), facing(out), |s| {
            for side in [-1., 1.] {
                s.block(CONCRETE, [side * (HALF - 1.), 0., 2., 1.2], 0., 17.);
                if door {
                    s.block(CONCRETE, [side * 11., 0., 16., 0.8], 0., 6.);
                }
            }
            if !door {
                s.block(CONCRETE, [0., 0., 36., 0.8], 0., 6.);
            }
            s.block(CONCRETE, [0., 0., 38., 0.8], 6., 17.);
            grid(s, [18., 6.8, 16.4], 0.42);
            grid(s, [18., 6.8, 16.4], -0.42);
        });
    }
    for side in [-1., 1.] {
        // The low halls.
        s.block(
            CONCRETE,
            [side * 31.4, 0., 0.8, 28.],
            if side < 0. { 5.4 } else { 0. },
            11.,
        );
        for z in [-13.6, 13.6] {
            s.block(CONCRETE, [side * 26., z, 11., 0.8], 0., 11.);
            for (i, pane) in GLASS.into_iter().take(4).enumerate() {
                let at = Vec3::new(
                    side * 26. + (i as f32 - 1.5) * 2.4,
                    3.,
                    z + 0.42 * z.signum(),
                );
                s.light(pane, at, Vec2::new(0., z.signum()), [1.2, 6.4], false);
            }
        }
        s.block(PALE, [side * 26., 0., 12.4, 28.6], 11., 11.8);
        if side < 0. {
            for z in [-8.6, 8.6] {
                s.block(CONCRETE, [-31.4, z, 0.8, 11.], 0., 5.4);
            }
        }
    }
    // The roof round the tower's foot rises to it in one step.
    for (x, z, l, w) in [
        (0., 16.4, 41., 8.4),
        (0., -16.4, 41., 8.4),
        (16.4, 0., 8.4, 25.),
        (-16.4, 0., 8.4, 25.),
    ] {
        s.block(PALE, [x, z, l, w], 17., 18.);
    }
    // Sixteen square posts in fours carry the tower.
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            for (u, v) in [(0., 0.), (3., 0.), (0., 3.), (3., 3.)] {
                let p = Vec2::new(a * (10. + u), b * (10. + v));
                s.block(CONCRETE, [p.x, p.y, 1.1, 1.1], 0., 17.4);
            }
            s.block(CONCRETE, [a * 11.5, b * 11.5, 5., 5.], 17., 18.4);
            // Leaning struts from the posts to the eight sides.
            s.beam(
                CONCRETE,
                Vec3::new(a * 12.6, 17., b * 12.6),
                Vec3::new(a * 9.2, FOOT + 1., b * 9.2),
                0.6,
            );
        }
    }
    s.block(PALE, [15., 0., 8., 14.], LOW, LOW + 0.7);
    s.block([232, 226, 212], [15.6, 0., 1.6, 4.4], LOW + 0.7, LOW + 1.7);
    let seat = [120, 84, 58];
    for i in 0..if s.near() { 9 } else { 0 } {
        for z in [-5.4, 5.4] {
            s.block(seat, [-15. + 2.4 * i as f32, z, 0.6, 8.], LOW, LOW + 0.9);
        }
    }
}

/// Little panes in a wall that looks along `z`, out to `half` and from `lo` to `hi`.
fn grid(s: &mut Site, [half, lo, hi]: [f32; 3], z: f32) {
    if !s.near() {
        return;
    }
    let (n, m) = (s.steps(18, 9, 1), s.steps(5, 3, 1));
    let out = Vec2::new(0., z.signum());
    for i in 0..n {
        for k in 0..m {
            let x = -half + 2. * half * (i as f32 + 0.5) / n as f32;
            let y = lo + (hi - lo) * k as f32 / m as f32 + 0.2;
            let size = [2. * half / n as f32 - 0.5, (hi - lo) / m as f32 - 0.5];
            s.light(
                GLASS[(i * 3 + k * 5) % 7],
                Vec3::new(x, y, z),
                out,
                size,
                false,
            );
        }
    }
}

/// The tower: eight sides of concrete ribs and glass, leaning in a little, open inside.
fn tower(s: &mut Site) {
    let levels = s.steps(16, 8, 4);
    let edge = |y: f32| 12.4 - 2.8 * ((y - 17.) / 67.).clamp(0., 1.);
    let at = |k: usize, y: f32| {
        point(
            Vec2::from_angle(PI * (0.125 + 0.25 * k as f32)) * edge(y),
            y,
        )
    };
    for k in 0..8 {
        let out = Vec2::from_angle(PI * 0.25 * (k + 1) as f32);
        for j in 0..levels {
            let y = [j, j + 1].map(|j| 17.6 + (HEAD - 17.6) * j as f32 / levels as f32);
            let corner = [at(k, y[0]), at(k + 1, y[0]), at(k + 1, y[1]), at(k, y[1])];
            for side in [-1., 1.] {
                let d = point(out * 0.22 * side, 0.);
                face(
                    s.m.part(CONCRETE),
                    &corner.map(|p| p + d),
                    point(out * side, 0.),
                );
                panes(s, corner.map(|p| p + d * 1.2), out * side, k + 3 * j);
            }
            for t in [1. / 6., 0.5, 5. / 6.] {
                let mid = 0.25 * (corner[0].lerp(corner[1], t) + corner[3].lerp(corner[2], t)) * 2.;
                let span = (corner[1] - corner[0]).abs() / 3.;
                s.m.collide(mid, Vec3::new(span.x + 0.5, y[1] - y[0], span.z + 0.5));
            }
        }
        s.beam(PALE, at(k, 17.6), at(k, HEAD), 0.5);
    }
    // The smaller stage and the cap.
    s.post(
        PALE,
        Vec2::ZERO,
        &[(10.4, HEAD), (10.4, HEAD + 1.4), (7.4, HEAD + 1.5)],
        8,
    );
    s.placed(Vec2::ZERO, PI / 8., |s| {
        s.post(
            CONCRETE,
            Vec2::ZERO,
            &[
                (6.6, HEAD + 1.4),
                (6.2, HEAD + 9.),
                (4.6, HEAD + 9.2),
                (4.2, HEAD + 14.2),
            ],
            8,
        )
    });
    for k in 0..8 {
        let out = radial(k, 8);
        s.light(
            GLASS[k % 7],
            point(out * 6.1, HEAD + 2.4),
            out,
            [2.6, 5.4],
            false,
        );
    }
}

/// Rows of coloured panes over one side of one storey of the tower.
fn panes(s: &mut Site, [a, b, c, d]: [Vec3; 4], out: Vec2, seed: usize) {
    let (n, m) = (s.steps(5, 4, 2), s.steps(3, 2, 1));
    for i in 0..n {
        for k in 0..m {
            let at = |u: f32, v: f32| {
                let (u, v) = ((i as f32 + u) / n as f32, (k as f32 + v) / m as f32);
                a.lerp(b, u).lerp(d.lerp(c, u), v)
            };
            let quad = [
                at(0.18, 0.14),
                at(0.82, 0.14),
                at(0.82, 0.86),
                at(0.18, 0.86),
            ];
            face(
                s.m.part(GLASS[(i * 2 + k * 3 + seed * 5) % 7]),
                &quad,
                point(out, 0.),
            );
        }
    }
}
