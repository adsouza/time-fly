//! Nesvizh, where the Radziwills lived: a palace round a yard with six sides, on a square of earth walls with
//! water all round. `+x` runs along the front, `+z` is towards the gate's back.
use super::*;

const YELLOW: Colour = [234, 206, 150];
const RUST: Colour = [176, 96, 74];
const MOAT: Colour = [78, 112, 124];

pub(super) fn castle(s: &mut Site) {
    let first = s.phase == Some("first");
    // The moat, the earth walls with a point at each corner, and the yard.
    s.block(MOAT, [4., 0., 178., 190.], 0., 0.64);
    let fort: Vec<_> = [
        (-60., -80.),
        (-26., -62.),
        (30., -62.),
        (66., -82.),
        (72., -50.),
        (56., -26.),
        (56., 30.),
        (74., 60.),
        (62., 84.),
        (30., 66.),
        (-26., 66.),
        (-58., 82.),
        (-68., 54.),
        (-52., 28.),
        (-52., -26.),
        (-70., -52.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.polygon(GRASS, &fort, 0., 3.4);
    for i in 0..fort.len() {
        let [a, b] = [fort[i], fort[(i + 1) % fort.len()]];
        s.strip(BRICK, [a, b], [0., 2.8], 0.8);
        let [a, b] = [0.94 * a, 0.94 * b];
        let along = b - a;
        s.placed(0.5 * (a + b), along.y.atan2(along.x), |s| {
            s.taper(
                GRASS,
                [0., 0., along.length(), 7.],
                3.3,
                6.,
                [along.length(), 2.4],
            );
        });
    }
    let g = 3.4;
    s.polygon(
        FLAGS,
        &[
            (-22., -34.),
            (30., -34.),
            (30., 34.),
            (-8., 34.),
            (-20., 20.),
        ]
        .map(Vec2::from),
        g - 0.1,
        g + 0.1,
    );
    let house = |s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], floors: usize| {
        let hi = g + 4.6 * floors as f32;
        s.block(c, [x, z, l, w], g - 0.2, hi);
        s.block(WHITE, [x, z, l + 0.5, w + 0.5], hi - 0.5, hi);
        s.taper(
            RUST,
            [x, z, l + 1., w + 1.],
            hi - 0.1,
            hi + 0.34 * l.min(w),
            [(l - w).max(0.4), (w - l).max(0.4)],
        );
        for v in SIDES {
            let (half, long) = if v.x != 0. {
                (0.5 * l, w)
            } else {
                (0.5 * w, l)
            };
            for t in bays(long, (long / 4.2).max(1.) as usize) {
                for f in 0..floors {
                    let p = Vec2::new(x, z) + half * v + t * v.perp();
                    let y = g + 1.4 + 4.6 * f as f32;
                    s.square_pane(WHITE, point(p, y - 0.2), v, [1.9, 2.8]);
                    s.square_pane(PANE, point(p + 0.05 * v, y), v, [1.3, 2.3]);
                }
            }
        }
        hi
    };
    // The palace, nearly square at first, with a tower on each corner.
    house(
        s,
        if first { WHITE } else { YELLOW },
        [2., -48., 28., 22.],
        3,
    );
    for (x, z) in [(-12., -58.), (16., -58.), (-12., -38.), (16., -38.)] {
        let p = Vec2::new(x, z);
        let top = g + if first { 18. } else { 16. };
        s.post(
            if first { WHITE } else { YELLOW },
            p,
            &[(3.4, g - 0.2), (3.4, top), (0., top)],
            8,
        );
        s.post(
            RUST,
            p,
            &[(3.9, top - 0.1), (2., top + 2.6), (0., top + 6.)],
            8,
        );
        for f in 0..3 {
            let v = (p - Vec2::new(2., -48.)).normalize();
            let side = Vec2::from_angle(
                (v.to_angle() / std::f32::consts::FRAC_PI_4 - 0.5).round()
                    * std::f32::consts::FRAC_PI_4
                    + std::f32::consts::FRAC_PI_8,
            );
            s.light(
                DARK,
                point(p + 3.16 * side, g + 2. + 4.6 * f as f32),
                side,
                [1., 2.2],
                false,
            );
        }
    }
    house(
        s,
        if first { WHITE } else { YELLOW },
        [-29., -4., 13., 50.],
        if first { 2 } else { 3 },
    );
    house(
        s,
        if first { WHITE } else { YELLOW },
        [36., 0., 13., 60.],
        2,
    );
    // The gate house, with a clock in its tower.
    let hi = house(
        s,
        if first { WHITE } else { YELLOW },
        [10., 40., 40., 11.],
        2,
    );
    let gate = Vec2::new(10., 41.);
    s.block(
        if first { WHITE } else { YELLOW },
        [gate.x, gate.y, 11., 12.],
        g - 0.2,
        hi + 9.,
    );
    for v in [Vec2::Y, Vec2::NEG_Y] {
        s.light(DARK, point(gate + 6. * v, g + 0.1), v, [4., 5.], false);
        s.post(WHITE, gate + 5.9 * v, &[(0.2, hi + 5.), (0.2, hi + 5.2)], 6);
        s.light(DARK, point(gate + 6. * v, hi + 1.), v, [1.6, 3.], false);
        let c = point(gate + 6.05 * v, hi + 6.6);
        let k = s.steps(12, 8, 6);
        let disc: Vec<_> = (0..k)
            .map(|i| 1.5 * Vec2::from_angle(std::f32::consts::TAU * i as f32 / k as f32))
            .collect();
        s.relief(WHITE, c, v, &disc, 0.08);
        s.beam(
            DARK,
            c + 0.12 * point(v, 0.),
            c + 0.12 * point(v, 0.) + Vec3::Y * 1.1,
            0.16,
        );
    }
    s.post(
        RUST,
        gate,
        &[(8., hi + 8.9), (5., hi + 12.), (2.2, hi + 13.4)],
        4,
    );
    s.post(
        WHITE,
        gate,
        &[(2., hi + 13.2), (2., hi + 16.4), (0., hi + 16.4)],
        8,
    );
    s.post(
        LEAD,
        gate,
        &[
            (2.4, hi + 16.3),
            (1.6, hi + 18.4),
            (0.3, hi + 20.),
            (0., hi + 23.),
        ],
        8,
    );
    if first {
        // A wooden bridge.
        for z in bays(26., 5) {
            for x in [7.4, 12.6] {
                s.post(LOG, Vec2::new(x, 80. + z), &[(0.4, 0.), (0.4, 3.2)], 6);
            }
        }
        s.block(LOG, [10., 80., 6., 29.], 3., 3.5);
        return;
    }
    // The walks that join the wings, round at the corners, and the stone bridge.
    house(s, YELLOW, [23., -46., 16., 9.], 3);
    house(s, YELLOW, [-20., -34., 8., 14.], 3);
    house(s, YELLOW, [-18., 28., 12., 10.], 2);
    for x in [-1., 1.] {
        s.block(BRICK, [10. + 3.6 * x, 80., 1., 30.], 0., 4.4);
    }
    s.block(BRICK, [10., 80., 7.4, 30.], 1.6, 3.5);
    s.block(FLAGS, [10., 80., 6.2, 30.], 3.4, 3.6);
    for (i, p) in [
        (-52., -66.),
        (60., -66.),
        (60., 66.),
        (-52., 66.),
        (48., -48.),
        (-44., 44.),
        (50., 40.),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(Vec2::from(p), 0., |s| {
            s.tree(Vec2::ZERO, 3.3, 9. + (i % 3) as f32);
        });
    }
}
