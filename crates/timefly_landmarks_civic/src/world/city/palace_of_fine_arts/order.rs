//! Maybeck's order: the fluted Corinthian column, the urn, and the figures that stand on them.
use super::*;
use crate::parts::{lathe_sides, wire};

/// A column from the foot of its base to the top of its capital.
pub(super) fn column(s: &mut Site, [shaft, trim]: [Colour; 2], at: Vec2, r: f32, y: [f32; 2]) {
    let [foot, top] = y;
    let head = top - 2.3 * r;
    let start = foot + 0.9 * r;
    let mid = foot + (head - foot) * 0.35;
    let rings = [(r, start), (0.98 * r, mid), (0.85 * r, head)];
    if s.full() {
        flutes(s.m.part(shaft), at, &rings, 20);
    } else {
        let n = s.steps(10, 8, 5);
        lathe_sides(s.m.round_part(shaft), at, &[rings[0], rings[2]], n, 0.);
    }
    let n = s.steps(12, 8, 4);
    let base = [
        (1.32 * r, foot + 0.3 * r),
        (1.36 * r, foot + 0.45 * r),
        (1.12 * r, foot + 0.6 * r),
        (1.18 * r, foot + 0.78 * r),
        (r, start),
    ];
    let bell = [
        (0.86 * r, head),
        (0.9 * r, head + 1.1 * r),
        (1.25 * r, head + 1.95 * r),
    ];
    let b = s.m.part(trim);
    let square = |half: f32, lo: f32, hi: f32| {
        let k = v(half, 0., half);
        (point(at, lo) - k, point(at, hi) + k)
    };
    let (lo, hi) = square(1.4 * r, foot, foot + 0.3 * r);
    crate::parts::block(b, lo, hi);
    let (lo, hi) = square(1.32 * r, top - 0.35 * r, top);
    crate::parts::block(b, lo, hi);
    if s.near() {
        lathe_sides(s.m.part(trim), at, &base, n, 0.);
    }
    lathe_sides(s.m.part(trim), at, &bell, n, 0.);
    if s.full() {
        acanthus(s.m.part(trim), at, r, head);
    }
    let size = v(1.8 * r, top - foot, 1.8 * r);
    s.m.collide(point(at, (foot + top) / 2.), size);
}

/// A shaft of `n` flutes through `rings` of radius and height.
fn flutes(b: &mut crate::geometry::Builder, at: Vec2, rings: &[(f32, f32)], n: usize) {
    let on = |k: usize, r: f32, y: f32| {
        let deep = if k.is_multiple_of(2) { 1. } else { 0.89 };
        point(at + radial(k, 2 * n) * r * deep, y)
    };
    for w in rings.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        for k in 0..2 * n {
            let quad = [
                on(k, r0, y0),
                on(k + 1, r0, y0),
                on(k + 1, r1, y1),
                on(k, r1, y1),
            ];
            let out = radial(2 * k + 1, 4 * n);
            face(b, &quad, point(out, 0.));
        }
    }
}

/// Two rows of leaves round a capital's bell, and the scrolls at the corners over them.
fn acanthus(b: &mut crate::geometry::Builder, at: Vec2, r: f32, head: f32) {
    for (row, (foot, rise)) in [(0., 0.85), (0.55, 0.95)].into_iter().enumerate() {
        for k in 0..8 {
            let out = radial(2 * k + row, 16);
            let side = out.perp() * 0.28 * r;
            let on = |far: f32, y: f32, wide: f32| {
                let p = at + out * far * r;
                let y = head + (foot + y * rise) * r;
                [point(p - side * wide, y), point(p + side * wide, y)]
            };
            let [a, c, d] = [on(0.92, 0., 1.), on(1.1, 0.75, 1.1), on(1.4, 1., 0.5)];
            for (p, q) in [(a, c), (c, d)] {
                let quad = [p[0], p[1], q[1], q[0]];
                face(b, &quad, point(out, 0.3));
                face(b, &quad, point(-out, -0.3));
            }
        }
    }
    for k in 0..4 {
        let out = Vec2::from_angle(PI / 4. + k as f32 * PI / 2.);
        let on = |far: f32, y: f32| point(at + out * far * r, head + y * r);
        wire(b, on(1.0, 1.2), on(1.62, 1.92), 0.17 * r);
    }
}

/// An urn `h` tall and `r` in half-width at its shoulder.
pub(super) fn urn(s: &mut Site, c: Colour, at: Vec2, r: f32, y: f32, h: f32) {
    let line = [
        (0.55, 0.),
        (0.55, 0.07),
        (0.26, 0.12),
        (0.32, 0.2),
        (0.8, 0.4),
        (1., 0.6),
        (0.92, 0.72),
        (0.6, 0.8),
        (0.6, 0.88),
        (0.86, 0.95),
        (0.86, 1.),
    ];
    let line = line.map(|(q, k)| (q * r, y + k * h));
    if s.near() {
        s.roundel(c, at.into(), &line);
    } else {
        s.roundel(c, at.into(), &[line[0], line[5], line[10]]);
    }
}

/// How a figure stands.
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Pose {
    /// Bowed over the edge before her with her face in her arms.
    Weeping,
    /// Upright, holding a wreath.
    Upright,
    /// Upright with wings.
    Winged,
}

/// A woman in a long robe at `at`, `high` tall, facing `yaw` (from `+x` toward `+z`).
pub(super) fn woman(s: &mut Site, c: Colour, at: Vec3, yaw: f32, high: f32, pose: Pose) {
    let st = Stand::new(at, yaw, high);
    let bow = if pose == Pose::Weeping { 1. } else { 0.15 };
    let (n, arm, far) = (s.steps(8, 5, 4), s.steps(5, 4, 4), s.lod == Lod::Far);
    let b = s.m.part(c);
    let robe = [
        (v(-0.02, 0., 0.), 0.19, 0.17),
        (v(-0.01, 0.18, 0.), 0.14, 0.13),
        (v(-0.02, 0.45, 0.), 0.145, 0.13),
        (v(0., 0.59, 0.), 0.095, 0.085),
        (v(0.04 * bow, 0.73, 0.), 0.13, 0.09),
        (v(0.08 * bow, 0.82, 0.), 0.135, 0.065),
        (v(0.11 * bow, 0.85, 0.), 0.045, 0.042),
    ];
    if far {
        tube(b, &st, &[robe[0], robe[2], robe[5]], 4);
        return;
    }
    tube(b, &st, &robe, n);
    let neck = v(0.12 * bow, 0.86, 0.);
    let head = [
        (neck, 0.036, 0.036),
        (neck + v(0.035 * bow, 0.05, 0.), 0.062, 0.066),
        (neck + v(0.06 * bow, 0.1, 0.), 0.064, 0.07),
        (neck + v(0.065 * bow, 0.138, 0.), 0.02, 0.022),
    ];
    tube(b, &st, &head, n);
    for z in [-1., 1.] {
        let joints = match pose {
            Pose::Weeping => [
                v(0.08, 0.81, 0.11 * z),
                v(0.21, 0.85, 0.15 * z),
                v(0.25, 0.91, 0.02 * z),
            ],
            _ => [
                v(0.01, 0.8, 0.11 * z),
                v(0.03, 0.63, 0.15 * z),
                v(0.13, 0.62, 0.05 * z),
            ],
        };
        limb(b, &st, &joints, &[0.05, 0.044, 0.03], arm);
        if pose == Pose::Winged {
            let wing = [
                v(-0.05, 0.84, 0.05 * z),
                v(-0.1, 1.04, 0.2 * z),
                v(-0.12, 0.98, 0.36 * z),
                v(-0.12, 0.62, 0.34 * z),
                v(-0.09, 0.34, 0.2 * z),
            ]
            .map(|p| st.put(p));
            let ahead = st.put(Vec3::X) - st.at;
            face(b, &wing, ahead);
            face(b, &wing, -ahead);
        }
    }
    let half = high / 2.;
    s.m.collide(at + Vec3::Y * half, v(0.2 * high, high, 0.2 * high));
}
