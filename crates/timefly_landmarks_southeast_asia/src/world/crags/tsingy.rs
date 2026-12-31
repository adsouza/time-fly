//! The Grand Tsingy. It's a forest, only it's made of knives. The word means on tiptoe.
use super::*;

const BLADE: Colour = [134, 132, 130];
/// How high the bridge hangs, and half the gap it hangs over.
const DECK: f32 = 62.;
const GAP: f32 = 11.;

pub(super) fn needles(s: &mut Site) {
    let phase = s.phase.unwrap_or("bridge");
    s.block([128, 122, 104], [0., 0., 196., 160.], 0., LOW);
    let [nx, nz] = if s.near() {
        [18, 14]
    } else {
        [s.steps(18, 12, 7), s.steps(14, 9, 6)]
    };
    let [dx, dz] = [190. / nx as f32, 154. / nz as f32];
    for i in 0..nx {
        for k in 0..nz {
            let q = i * 41 + k;
            let p = Vec2::new(
                -95. + dx * (i as f32 + 0.2 + 0.6 * odd(q)),
                -77. + dz * (k as f32 + 0.2 + 0.6 * odd(q + 900)),
            );
            let crack = p.x - 9. * (0.05 * p.y).sin();
            if crack.abs() < GAP + 0.3 * dx || (p.y - 0.3 * p.x - 34.).abs() < 4. {
                continue;
            }
            let side = (p.x.abs() / 95.).max(p.y.abs() / 77.);
            blade(
                s,
                p,
                [dx, dz],
                (74. - 34. * side * side) * (0.78 + 0.34 * odd(q + 1800)),
                q,
            );
        }
    }
    // Trees at the bottom of the crack, with their hands up.
    for i in 0..s.steps(16, 10, 5) {
        let z = -70. + 140. * odd(i + 60);
        let p = Vec2::new(9. * (0.05 * z).sin() + 8. * (odd(i + 90) - 0.5), z);
        s.tree(p, 0.3, 15. + 13. * odd(i + 120));
    }
    for (x, z) in [(-GAP - 6., -9.), (GAP + 7., 12.)] {
        sifaka(s, Vec3::new(x, 70., z));
    }
    if phase == "bridge" {
        bridge(s);
    }
}

/// One needle: grooves down it, and a point you could write with.
fn blade(s: &mut Site, p: Vec2, [dx, dz]: [f32; 2], h: f32, q: usize) {
    let c = tone(BLADE, 9 * (q as i32 % 4) - 14);
    let [a, b] = [
        0.62 * dx * (0.8 + 0.5 * odd(q + 5)),
        0.62 * dz * (0.8 + 0.5 * odd(q + 6)),
    ];
    s.taper(
        c,
        [p.x, p.y, 1.5 * a, 1.5 * b],
        0.,
        0.72 * h,
        [0.9 * a, 0.9 * b],
    );
    let top = |u: f32, v: f32, k: f32, s: &mut Site| {
        s.taper(
            c,
            [p.x + u * a, p.y + v * b, 0.44 * a, 0.44 * b],
            0.7 * h,
            k * h,
            [0.05, 0.05],
        );
    };
    top(-0.2, -0.2, 1., s);
    if s.full() {
        top(0.22, -0.16, 0.92, s);
        top(-0.16, 0.22, 0.88, s);
        top(0.22, 0.22, 0.96, s);
    } else {
        top(0.2, 0.2, 0.94, s);
    }
}

/// A lemur in a white coat, who does it in one jump.
fn sifaka(s: &mut Site, at: Vec3) {
    if !s.near() {
        return;
    }
    let p = Vec2::new(at.x, at.z);
    s.taper(BLADE, [p.x, p.y, 3., 3.], 0., at.y, [1., 1.]);
    s.post(
        [238, 232, 218],
        p,
        &[(0.2, at.y - 0.1), (0.24, at.y + 0.4), (0.12, at.y + 0.7)],
        7,
    );
    s.boulder([52, 46, 46], p, at.y + 0.78, 0.16);
    s.rod(
        [238, 232, 218],
        at + Vec3::Y * 0.1,
        at - Vec3::new(0.3, 0.7, 0.),
        0.05,
    );
}

/// It holds one at a time, so there's one person on it, and two who say they don't mind waiting.
fn bridge(s: &mut Site) {
    for side in [-1., 1.] {
        s.taper(BLADE, [side * (GAP + 6.), 0., 13., 11.], 0., DECK, [9., 8.]);
        s.block(
            [150, 122, 90],
            [side * (GAP + 4.), 0., 6., 4.],
            DECK - 0.1,
            DECK + 0.3,
        );
        for z in [-1., 1.] {
            s.rod(
                [116, 112, 108],
                Vec3::new(side * (GAP + 2.), DECK, z),
                Vec3::new(side * (GAP + 2.), DECK + 1.6, z),
                0.1,
            );
        }
    }
    let n = 14;
    let half = GAP + 2.;
    let on = |i: usize| {
        let t = 2. * i as f32 / n as f32 - 1.;
        Vec3::new(half * t, DECK + 0.3 - 1.7 * (1. - t * t), 0.)
    };
    for i in 0..n {
        let [a, b] = [on(i), on(i + 1)];
        let mid = 0.5 * (a + b);
        s.block(
            [164, 132, 96],
            [mid.x, 0., 0.8 * (b.x - a.x), 1.2],
            mid.y - 0.12,
            mid.y,
        );
        for z in [-0.7, 0.7] {
            let up = Vec3::new(0., 1.2, z);
            s.rod([92, 88, 84], a + up, b + up, 0.05);
            s.rod([92, 88, 84], a + Vec3::Z * z, a + up, 0.03);
        }
    }
    folk(s, &[(0.8, 0.)], on(n / 2).y);
    folk(
        s,
        &[(GAP + 4., 0.6), (GAP + 5.4, -0.6), (-GAP - 5., 0.)],
        DECK + 0.3,
    );
}
