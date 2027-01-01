//! Trelleborg, one of Harald Bluetooth's round forts: a perfect ring of earth and logs with four gates, and
//! sixteen houses in it all the same length. It was used for about ten years. `+x` goes out by the east gate.
use super::*;

const R: f32 = 68.5;
const THICK: f32 = 17.;
const HALF: f32 = 14.7;

pub(super) fn fort(s: &mut Site) {
    let phase = s.phase;
    let new = phase == Some("now");
    let whole = phase == Some("fort");
    ring(s, whole);
    // Two streets of planks that cross in the middle.
    let way = if new { TOP } else { LOG };
    let long = 2. * (R + THICK + 2.);
    s.block(way, [0., 0., long, 4.], 0., 0.63);
    s.block(way, [0., 0., 4., long], 0., 0.64);
    for (qx, qz) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        // Four houses round a yard, in each quarter.
        let c = Vec2::new(26. * qx, 26. * qz);
        for i in 0..4 {
            let v = Vec2::from_angle(0.5 * PI * i as f32);
            s.placed(c + 15.4 * v, v.to_angle() + 0.5 * PI, |s| match phase {
                Some("fort") => hall(s),
                Some("ruin") => fallen(s, i),
                _ => marks(s),
            });
        }
    }
    if whole {
        folk(
            s,
            &[
                (3., 6.),
                (4., 7.4),
                (26., 26.),
                (27., 24.),
                (-26., -25.),
                (-3., -30.),
                (92., 1.),
                (94., -1.),
            ],
            0.64,
        );
        for (i, x) in [96., 99., 102.].into_iter().enumerate() {
            tent(s, Vec2::new(x, 9. + 5. * i as f32));
        }
    }
    if new {
        folk(s, &[(10., 1.), (11., 0.), (-20., 2.), (74., 14.)], 0.64);
        for (i, p) in [(-96., 40.), (-98., -30.), (30., -100.), (102., 46.)]
            .into_iter()
            .enumerate()
        {
            tree(s, p.into(), 9. + (i % 3) as f32, i);
        }
    }
}

const TOP: Colour = [128, 154, 88];

/// How wide the wall is at every height, and where its gates are.
fn ring(s: &mut Site, whole: bool) {
    let n = s.steps(18, 12, 6);
    let gap = 2.6 / R;
    let line = if whole {
        [(R, 0.), (R, 5.), (R + THICK, 5.), (R + THICK, 0.)]
    } else {
        [
            (R + 1., 0.),
            (R + 5., 4.4),
            (R + 11., 4.4),
            (R + THICK + 1., 0.),
        ]
    };
    for q in 0..4 {
        let from = 0.5 * PI * q as f32 + gap;
        let wide = 0.5 * PI - 2. * gap;
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| Vec2::from_angle(from + wide * i as f32 / n as f32));
            for (k, w) in line.windows(2).enumerate() {
                let [(r0, y0), (r1, y1)] = [w[0], w[1]];
                let quad = [
                    point(a * r0, y0),
                    point(b * r0, y0),
                    point(b * r1, y1),
                    point(a * r1, y1),
                ];
                let mid = a + b;
                let out = [point(-mid, 0.4), Vec3::Y, point(mid, 0.4)][k];
                let c = if k == 1 {
                    TOP
                } else if whole {
                    LOG
                } else {
                    GRASS
                };
                face(s.m.part(c), &quad, out);
            }
            let mid = (0.5 * (a + b)).normalize() * (R + 0.5 * THICK);
            let step = mid.length() * wide / n as f32;
            s.m.collide(point(mid, 2.4), Vec3::new(step.max(7.), 4.8, step.max(7.)));
            if whole && s.near() {
                // A fence of planks along the outer edge.
                let [p, q] = [a, b].map(|v| v * (R + THICK - 0.6));
                s.strip(LOG, [p, q], [4.9, 6.9], 0.3);
            }
        }
        // The ends of the bank, at the gate.
        for (angle, side) in [(from, -1.), (from + wide, 1.)] {
            let v = Vec2::from_angle(angle);
            let end: Vec<_> = line.iter().map(|&(r, y)| point(v * r, y)).collect();
            face(
                s.m.part(if whole { LOG } else { GRASS }),
                &end,
                point(side * v.perp(), 0.),
            );
        }
        if whole {
            let v = Vec2::from_angle(0.5 * PI * q as f32);
            s.placed(v * (R + 0.5 * THICK), v.to_angle(), |s| {
                // Planks over the gate, so that it was a dark tunnel.
                s.block(LOG, [0., 0., THICK - 1., 6.4], 4.9, 5.4);
                s.block(LOG, [0.5 * THICK - 2., 0., 4., 7.], 5.3, 8.4);
                s.block(SHAKES, [0.5 * THICK - 2., 0., 5., 8.], 8.4, 8.8);
            });
        }
    }
}

/// How wide a house is at `x`: its long walls bend out like the sides of a ship.
fn half(x: f32) -> f32 {
    4. - 1.4 * (x / HALF).powi(2)
}

fn hall(s: &mut Site) {
    let n = s.steps(10, 6, 4);
    let x = |i: usize| -HALF + 2. * HALF * i as f32 / n as f32;
    for i in 0..n {
        let [a, b] = [x(i), x(i + 1)];
        for side in [-1., 1.] {
            let p = [Vec2::new(a, side * half(a)), Vec2::new(b, side * half(b))];
            s.strip(LOG, p, [0., 2.4], 0.4);
            let top = |x: f32| 7. - 1.1 * (x / HALF).powi(2);
            let roof = [
                Vec3::new(a, 2.2, side * (half(a) + 0.7)),
                Vec3::new(b, 2.2, side * (half(b) + 0.7)),
                Vec3::new(b, top(b), 0.),
                Vec3::new(a, top(a), 0.),
            ];
            face(s.m.part(SHAKES), &roof, Vec3::new(0., 1., side));
            if s.full() {
                // Slanting props along the walls.
                let out = Vec3::new(a + 0.9, 0., side * (half(a) + 1.5));
                s.beam(LOG, out, Vec3::new(a + 0.9, 2.2, side * half(a)), 0.2);
            }
        }
        let m = 0.5 * (a + b);
        s.m.collide(Vec3::new(m, 2.6, 0.), Vec3::new(b - a, 5.2, 1.5 * half(m)));
    }
    for e in [-1., 1.] {
        s.roof_end(LOG, e * (HALF - 0.2), half(HALF), [0., 5.8], 0.3);
        s.square_pane(
            DARK,
            Vec3::new(e * (HALF + 0.1), 0.6, 0.),
            Vec2::new(e, 0.),
            [1.2, 1.9],
        );
    }
}

/// Ten winters later: posts, half a roof, nettles.
fn fallen(s: &mut Site, i: usize) {
    s.block(EARTH, [0., 0., 27., 5.4], 0., LOW);
    let n = s.steps(12, 8, 5);
    for k in 0..=n {
        let x = HALF * (2. * k as f32 / n as f32 - 1.);
        for side in [-1., 1.] {
            let h = 0.9 + 0.35 * ((k * 5 + i * 3) % 6) as f32;
            s.block(LOG, [x, side * half(x), 0.45, 0.45], 0., h);
        }
    }
    if i.is_multiple_of(2) {
        s.placed(Vec2::new(-5., 0.4), 0.06, |s| {
            s.taper(SHAKES, [0., 0., 12., 7.], 0.5, 3.2, [11., 0.3]);
        });
    } else {
        for x in [-6., 1., 7.] {
            s.beam(
                LOG,
                Vec3::new(x, 0.7, -3.),
                Vec3::new(x + 2.4, 1.6, 2.6),
                0.4,
            );
        }
    }
}

/// Where each post stood, filled with white cement so that you can see it.
fn marks(s: &mut Site) {
    let n = s.steps(14, 10, 6);
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| HALF * (2. * k as f32 / n as f32 - 1.));
        for side in [-1., 1.] {
            let p = [Vec2::new(a, side * half(a)), Vec2::new(b, side * half(b))];
            s.strip(WHITE, [p[0], p[0].lerp(p[1], 0.7)], [0., LOW], 0.6);
        }
    }
    for x in [-HALF, -5., 5., HALF] {
        s.block(WHITE, [x, 0., 0.5, 2. * half(x) - 1.6], 0., LOW);
    }
}

fn tent(s: &mut Site, p: Vec2) {
    s.placed(p, 0.3, |s| {
        s.ridged([206, 192, 156], [0., 0., 3.6, 3.2], 0.6, 2.4);
        for e in [-1., 1.] {
            s.roof_end([186, 172, 138], e * 1.7, 1.5, [0.6, 2.9], 0.1);
        }
    });
}
