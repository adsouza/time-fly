//! Dioron Boumak, in the mangroves of the Saloum: a hill made of nothing but shells, thrown down by
//! people who ate what was in them, for hundreds of years. Later they buried their dead on it, under
//! more than a hundred small mounds, and baobabs grew.
//!
//! `+x` is east, `+z` south. The real heap is some 400 m long; this is its high southern part.
use super::*;

const SHELL: Colour = [204, 194, 174];
const GREY: Colour = [164, 154, 136];
const GREEN: Colour = [74, 104, 60];

const HALF: Vec2 = Vec2::new(62., 76.);

/// The heap's height at `p`, `full` of it built.
fn heap(p: Vec2, full: f32) -> f32 {
    let q = p / (HALF * 0.96);
    let turn = q.y.atan2(q.x);
    let edge = 1. - 0.09 * (3. * turn + 0.7).sin() - 0.06 * (5. * turn).cos();
    let t = 1. - q.length() / edge.min(1.02);
    if t <= 0. {
        return -0.4;
    }
    let steep = (t / 0.42).min(1.);
    let top = 8.4 + 1.3 * (0.07 * p.x + 0.4).sin() + 0.9 * (0.09 * p.y).cos();
    full * top * steep * steep * (3. - 2. * steep) + 0.02
}

pub(super) fn mound(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let full = if stage == "shells" { 0.55 } else { 1. };
    let height = |p: Vec2| heap(p, full);
    s.with_finish(Finish::Stone, |s| {
        hillside(s, [SHELL, GREY], HALF, 5., &height);
        if stage != "shells" {
            graves(s, &height);
        }
    });
    if stage == "shells" {
        // A few shelters, and fresh heaps before them.
        for i in 0..6 {
            let p = radial(i, 6) * Vec2::new(24., 30.);
            let lo = height(p) - 0.2;
            hut(s, [WOOD, STRAW], p, lo, [2., 1.6, 2.2]);
            let q = p * 1.28;
            s.post(
                [226, 218, 200],
                q,
                &[
                    (2., height(q) - 0.4),
                    (1.1, height(q) + 0.6),
                    (0., height(q) + 1.),
                ],
                7,
            );
        }
    }
    for i in 0..if stage == "now" { 17 } else { 0 } {
        let p = radial(i * 5, 17) * Vec2::new(16. + 30. * spread(i * 3), 20. + 38. * spread(i * 3));
        baobab(
            s,
            point(p, height(p) - 0.5),
            9. + 6. * spread(i),
            0.9 + 0.8 * spread(i * 7),
            i % 4 != 0,
        );
    }
    mangroves(s);
}

/// The graves: small round mounds of shells, side by side all over the top.
fn graves(s: &mut Site, height: &dyn Fn(Vec2) -> f32) {
    let n = s.steps(12, 8, 6);
    for i in 0..125 {
        let t = (i as f32 + 0.5) / 125.;
        let p = Vec2::from_angle(2.4 * i as f32) * t.sqrt() * Vec2::new(40., 52.);
        let r = 1.7 + 1.5 * spread(i * 3);
        let lo = height(p) - 0.5;
        let c = if i % 3 == 0 { GREY } else { SHELL };
        s.post(
            c,
            p,
            &[
                (r, lo),
                (0.66 * r, lo + 0.5 + 0.32 * r),
                (0., lo + 0.6 + 0.45 * r),
            ],
            n,
        );
    }
}

/// Bushes on stilts along the water's edge.
fn mangroves(s: &mut Site) {
    for i in 0..s.steps(44, 30, 16) {
        let a = 1.9 + 4.6 * (i as f32 + spread(i)) / s.steps(44, 30, 16) as f32;
        let p = Vec2::from_angle(a) * (HALF + 3. + 5. * spread(i * 3));
        let h = 2.6 + 1.8 * spread(i * 5);
        if s.full() {
            for k in 0..3 {
                let way = radial(k, 3);
                s.rod(WOOD, point(p + way * 1.1, 0.), point(p, 1.3), 0.07);
            }
        }
        let crown = [
            (0.7, 0.9),
            (1.6, 0.55 * h + 0.5),
            (1.1, 0.85 * h + 0.4),
            (0., h + 0.4),
        ];
        s.post(GREEN, p, &crown, s.steps(7, 6, 4));
    }
}
