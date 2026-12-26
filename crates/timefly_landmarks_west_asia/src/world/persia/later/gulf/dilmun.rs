//! A royal mound of Dilmun at A'ali in Bahrain. When new it was a round tower of two steps behind a
//! ring wall; its stones fell in and the sand covered them, and for 3,500 years it has been a hill
//! among the potters' houses.
use super::*;

const LIMESTONE: Colour = [212, 200, 170];
const EARTH: Colour = [184, 160, 122];

pub(super) fn mounds(s: &mut Site) {
    let n = s.steps(40, 24, 12);
    if s.phase == Some("tower") {
        s.block(GRAVEL, [0., 0., 62., 62.], 0., LOW);
        let mid = Vec2::ZERO;
        ring_wall(s, 25., 2.4);
        s.post(LIMESTONE, mid, &[(17., 0.), (16.6, 7.)], n);
        s.post(LIMESTONE, mid, &[(10., 7.), (9.6, 12.), (0., 12.6)], n);
        if s.near() {
            for (r, y) in [(16.9, 6.6), (9.9, 11.6)] {
                s.post(PALE, mid, &[(r, y), (r, y + 0.5)], n);
            }
            // The way in to the king's room, on the west, and a ramp to it.
            s.panel(NIGHT, Vec2::NEG_X * 16.8, Vec2::NEG_X, [1.7, 2.4], LOW);
        }
        // Lesser graves by the wall.
        for i in 0..5 {
            let p = Vec2::new(-24. + 12. * i as f32, 28.2);
            s.post(
                LIMESTONE,
                p,
                &[(2.2, 0.), (2.1, 1.7), (0., 2.)],
                s.steps(12, 8, 5),
            );
        }
        return;
    }
    let dug = s.phase == Some("now");
    let rough = |t: f32, k: f32| 1. + 0.05 * (5. * t + k).sin() + 0.03 * (11. * t).sin();
    let profile = [
        (27., 0.),
        (22., 2.6),
        (15.5, 7.4),
        (9., 10.2),
        (4., 11.2),
        (0., 11.4),
    ];
    let height = |p: Vec2| {
        let t = p.to_angle();
        let r = p.length() / rough(t, 0.);
        let mut y = 0.;
        for w in profile.windows(2) {
            let ((a, lo), (b, hi)) = (w[0], w[1]);
            if r <= a && r >= b {
                y = lo + (hi - lo) * (a - r) / (a - b);
            }
        }
        // The trench that diggers cut from the west in the 1880s.
        if dug && p.x < 2. && p.y.abs() < 2.4 {
            y = y.min(1.2 + 0.4 * p.y.abs());
        }
        y.max(0.3)
    };
    earth(s, height);
    s.heap(Vec2::splat(28.), 3.5, height);
    if dug {
        // Stones of the room at the end of the trench.
        for side in [-1., 1.] {
            s.block(LIMESTONE, [0., side * 2., 5., 0.7], 0.6, 3.6);
        }
        s.block(NIGHT, [2.2, 0., 0.4, 3.4], 0.6, 3.2);
        s.block(LIMESTONE, [2., 0., 1., 4.8], 3.2, 3.9);
    }
}

/// The hill's skin, a net of rings and spokes.
fn earth(s: &mut Site, height: impl Fn(Vec2) -> f32) {
    let (n, m) = (s.steps(64, 32, 16), s.steps(20, 11, 6));
    let at = |i: usize, k: usize| {
        let p = radial(i % n, n) * 29. * k as f32 / m as f32;
        point(p, if k == m { 0.2 } else { height(p) })
    };
    let part = s.m.part(EARTH);
    for i in 0..n {
        for k in 0..m {
            let q = [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)];
            face(part, &[q[0], q[1], q[2]], Vec3::Y);
            if k > 0 {
                face(part, &[q[0], q[2], q[3]], Vec3::Y);
            }
        }
    }
}

fn ring_wall(s: &mut Site, r: f32, h: f32) {
    let n = s.steps(36, 20, 12);
    for i in 0..n {
        let way = radial(i, n);
        s.placed(way * r, facing(way), |s| {
            let l = TAU * r / n as f32 + 0.1;
            s.block(LIMESTONE, [0., 0., l, 0.9], 0., h);
        });
    }
}
