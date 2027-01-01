//! Ġgantija on Gozo: two temples side by side in one great wall, begun about 3600 BCE, each a passage with
//! round rooms on both sides like a clover leaf. `+x` runs into the temples; the doors look the other way.
use super::*;

const CORAL: Colour = [186, 166, 130];
const HONEY: Colour = [218, 190, 134];
const EARTH: Colour = [176, 150, 108];

/// Half-round rooms of one temple: middle along the passage, which side, and radius.
struct Plan {
    /// The passage's place across the front.
    z: f32,
    rooms: &'static [(f32, f32, f32)],
    /// The room at the far end.
    back: (f32, f32),
}

const SOUTH: Plan = Plan {
    z: 9.,
    rooms: &[
        (6., -1., 4.6),
        (6., 1., 4.6),
        (16.4, -1., 5.8),
        (16.4, 1., 5.8),
    ],
    back: (22., 4.4),
};
const NORTH: Plan = Plan {
    z: -9.6,
    rooms: &[
        (5., -1., 4.6),
        (5., 1., 3.8),
        (12.6, -1., 3.6),
        (12.6, 1., 3.2),
    ],
    back: (16., 1.6),
};

pub(super) fn temples(s: &mut Site) {
    let new = s.phase == Some("built");
    s.block(DUST, [4., 0., 84., 78.], 0., 0.62);
    let base = 1.4;
    // The terrace in front, held by a wall of its own.
    s.with_finish(Finish::Stone, |s| {
        s.taper(EARTH, [-16., 0., 30., 60.], 0., base, [27., 56.]);
        s.polygon(EARTH, &around(1.02), 0., base);
    });
    outer(s, new, base);
    for plan in [&SOUTH, &NORTH] {
        rooms(s, plan, new, base);
        door(s, plan.z, new, base);
    }
    if new {
        // People, and an altar that is being used.
        for i in 0..14 {
            let a = 0.7 * i as f32;
            let p = Vec2::new(-14. + 5. * a.cos(), 2. + 13. * (0.5 * a).sin());
            let c = [[206, 190, 160], [178, 140, 104], [150, 96, 66]][i % 3];
            s.figure(c, p, base, 1.5);
        }
        for i in 0..3 {
            let p = Vec2::new(-22., -16. + 15. * i as f32);
            let ball = Vec3::new(p.x, base + 0.5, p.y);
            s.boulder(CORAL, p, base, 0.5 + 0.02 * ball.y);
        }
    } else {
        for i in 0..10 {
            let p = Vec2::new(-26. + 6.6 * i as f32, if i % 2 == 0 { 34. } else { -34. });
            s.boulder(SCRUB, p, 0.4, 1.3 + 0.4 * (i % 3) as f32);
        }
        // Planks to walk on, from the gate to both doors.
        for (a, b) in [
            ((-30., 20.), (-12., 9.)),
            ((-12., 9.), (-12., -9.6)),
            ((-12., 9.), (2., 9.)),
        ] {
            s.strip(WOOD, [a.into(), b.into()], [base, base + 0.16], 1.8);
        }
    }
}

/// The outside of the great wall: a flat front, slightly hollow, and round behind.
fn around(k: f32) -> Vec<Vec2> {
    let mid = Vec2::new(10., 0.);
    [
        (0.6, 20.),
        (-0.6, 10.),
        (-0.2, 0.6),
        (1.6, -1.),
        (0.6, -10.),
        (1.4, -18.),
        (7., -20.4),
        (14., -18.4),
        (19., -13.),
        (23., -4.),
        (28.6, 4.),
        (29., 12.),
        (25., 19.4),
        (17., 21.6),
        (8., 22.),
    ]
    .map(|(x, z)| mid + (Vec2::new(x, z) - mid) * k)
    .to_vec()
}

/// Huge stones, one set on its long edge and the next upright, with rough courses above.
fn outer(s: &mut Site, new: bool, base: f32) {
    let line = around(1.);
    let mut k = 0;
    for i in 0..line.len() {
        let [a, b] = [line[i], line[(i + 1) % line.len()]];
        let along = b - a;
        let mut at = 0.;
        while at < along.length() - 0.3 {
            let wide = if k % 2 == 0 { 3.2 } else { 1.3 };
            let wide = f32::min(wide, along.length() - at);
            let p = a + along.normalize() * (at + 0.5 * wide);
            let first = if k % 2 == 0 { 2.7 } else { 3.9 };
            let top = if new {
                7.2 + 0.3 * (k % 3) as f32
            } else {
                [4.4, 5.8, 3.4, 5.2, 6., 3.9, 2.9][k % 7]
            };
            s.placed(p, along.y.atan2(along.x), |s| {
                s.taper(
                    CORAL,
                    [0., 0., wide - 0.1, 1.5],
                    0.,
                    base + first,
                    [wide - 0.3, 1.2],
                );
                if top > first {
                    let rows = ((top - first) / 1.1).ceil() as usize;
                    for r in 0..rows {
                        let lo = base + first + (top - first) * r as f32 / rows as f32;
                        let hi = base + first + (top - first) * (r + 1) as f32 / rows as f32;
                        let c = if (r + k) % 3 == 0 { SHADE } else { CORAL };
                        s.block(
                            c,
                            [0.1 * (r % 2) as f32, 0., wide - 0.1, 1.1],
                            lo - 0.02,
                            hi,
                        );
                    }
                }
            });
            at += wide;
            k += 1;
        }
    }
}

/// The inner walls of one temple and the earth packed between them and the outer wall.
fn rooms(s: &mut Site, plan: &Plan, new: bool, base: f32) {
    let high = if new { 4.6 } else { 3. };
    let n = s.steps(9, 6, 4);
    let c = if new { [196, 92, 70] } else { HONEY };
    let pi = std::f32::consts::PI;
    let ring = |s: &mut Site, p: Vec2, r: f32, turn: [f32; 2]| {
        let pts: Vec<_> = arc(turn, n).map(|v| p + v * r).collect();
        for (i, w) in pts.windows(2).enumerate() {
            let up = if new { 0. } else { 0.5 * ((i * 5) % 4) as f32 };
            s.strip(c, [w[0], w[1]], [base, base + high - up], 0.6);
            s.strip(
                CORAL,
                [p + (w[0] - p) * 1.12, p + (w[1] - p) * 1.12],
                [base, base + high + 0.5 - up],
                0.7,
            );
        }
        s.polygon(
            DUST,
            &arc([0., 2. * pi], 12)
                .take(12)
                .map(|v| p + v * r)
                .collect::<Vec<_>>(),
            base - 0.1,
            base + 0.06,
        );
    };
    for &(x, side, r) in plan.rooms {
        let p = Vec2::new(x, plan.z + side * (1.4 + 0.45 * r));
        let gap = 0.42;
        let turn = if side > 0. {
            [-gap, pi + gap]
        } else {
            [pi - gap, 2. * pi + gap]
        };
        ring(s, p, r, turn);
    }
    let (x, r) = plan.back;
    ring(s, Vec2::new(x, plan.z), r, [-0.5 * pi, 0.5 * pi]);
    // Altars: a slab on two blocks.
    if s.near() {
        for &(x, side, r) in plan.rooms {
            let p = Vec2::new(x, plan.z + side * (0.9 * r + 1.));
            for u in [-0.8, 0.8] {
                s.block(HONEY, [p.x + u, p.y, 0.4, 0.8], base, base + 1.);
            }
            s.block(HONEY, [p.x, p.y, 2.2, 1.], base + 1., base + 1.25);
        }
    }
}

/// The way in: a threshold slab, and upright stones on both sides with a lintel once.
fn door(s: &mut Site, z: f32, new: bool, base: f32) {
    s.block(HONEY, [-2.6, z, 3.4, 5.], base, base + 0.4);
    for k in 0..3 {
        let x = -0.4 + 1.2 * k as f32;
        for side in [-1., 1.] {
            s.block(HONEY, [x, z + side * 1.5, 1., 0.8], base, base + 3.4);
        }
    }
    s.block(
        DARK,
        [0.8, z, 3.6, 2.2],
        base + 0.02,
        base + if new { 3.3 } else { 0.1 },
    );
    if new {
        s.block(HONEY, [0.7, z, 3.4, 4.2], base + 3.4, base + 4.3);
        s.block(HONEY, [-0.9, z, 1.2, 9.], base + 6., base + 7.4);
    }
}
