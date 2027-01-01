//! The Ascension at Kolomenskoye: a tent of brick sixty metres high for a boy who was going to be Ivan the
//! Terrible, on a walk with three stairs. `+x` looks at the river.
use super::*;

const TENT: Colour = [232, 226, 212];

pub(super) fn ascension(s: &mut Site) {
    let roofed = s.phase != Some("first");
    s.block(FLAGS, [-2., 1., 56., 54.], 0., 0.62);
    // The walk round it on arches, and the stairs with their corners.
    s.block(WHITE, [-1., 0., 27., 27.], 0., 5.);
    for v in SIDES {
        for t in bays(26., 6) {
            let p = Vec2::new(-1., 0.) + 13.5 * v + t * v.perp();
            s.light(DARK, point(p, LOW), v, [2.6, 3.7], false);
        }
        let rail = Vec2::new(-1., 0.) + 13.2 * v;
        let size = if v.x != 0. { [0.6, 27.] } else { [27., 0.6] };
        s.block(WHITE, [rail.x, rail.y, size[0], size[1]], 4.9, 6.1);
    }
    let steps = [
        (Vec2::new(-1., 27.), Vec2::new(-1., 14.), Vec2::new(5., 20.)),
        (
            Vec2::new(-26., -5.),
            Vec2::new(-14.5, -5.),
            Vec2::new(-20., 0.),
        ),
        (
            Vec2::new(-14., -20.),
            Vec2::new(-3., -20.),
            Vec2::new(2., -17.),
        ),
    ];
    for (a, b, land) in steps {
        s.climb(WHITE, point(a, 0.6), point(b, 5.), 3.4, 0.);
        s.block(WHITE, [land.x, land.y, 6.4, 6.4], 0., 5.);
        if roofed {
            s.taper(IRON, [land.x, land.y, 7.2, 7.2], 9., 11.4, [0.6, 0.6]);
            for v in SIDES {
                let p = land + 2.9 * (v + v.perp());
                s.block(WHITE, [p.x, p.y, 0.8, 0.8], 5., 9.1);
            }
        }
    }
    if roofed {
        for v in SIDES {
            let p = Vec2::new(-1., 0.) + 11.7 * v;
            let size = if v.x != 0. { [4., 27.6] } else { [27.6, 4.] };
            s.block(IRON, [p.x, p.y, size[0], size[1]], 8.6, 8.9);
            for t in bays(26., 5) {
                let q = Vec2::new(-1., 0.) + 13.2 * v + t * v.perp();
                s.block(WHITE, [q.x, q.y, 0.7, 0.7], 6., 8.7);
            }
        }
    }
    // The church: a cross with twelve corners, three rows of round gables, eight sides, the tent.
    let c = Vec2::new(-1., 0.);
    for [l, w] in [[17., 10.6], [10.6, 17.]] {
        s.block(WHITE, [c.x, c.y, l, w], 0., 19.);
    }
    for v in SIDES {
        let front = c + 8.5 * v;
        let side = 5.3 * v.perp();
        strips(s, WHITE, [front - side, front + side], v, [5., 18.8], 1);
        // Arrows of stone that point at the sky.
        for (k, y) in [(0., 15.4), (1.2, 17.), (2.4, 18.6)] {
            for t in [-1., 1.] {
                let a = front + 0.2 * v + t * (3.4 - k) * v.perp();
                let b = front + 0.2 * v;
                s.beam(CREAM, point(a, y - 3.4), point(b, y + 0.6), 0.35);
            }
        }
        for (row, y) in [19., 21., 23.].into_iter().enumerate() {
            let inn = 0.9 * row as f32;
            let p = c + (8.5 - inn) * v;
            let half = (5.3 - 0.5 * inn) * v.perp();
            scallops(
                s,
                [WHITE, CREAM],
                [p - half, p + half],
                v,
                y,
                3 - row.min(1),
                4.,
            );
        }
    }
    s.block(WHITE, [c.x, c.y, 13., 13.], 18.9, 23.4);
    s.post(
        WHITE,
        c,
        &[(6.6, 23.2), (6.6, 31.), (7., 31.2), (7., 31.8), (6.5, 31.9)],
        8,
    );
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        s.light(DARK, point(c + 6.13 * v, 25.), v, [1., 4.4], false);
    }
    let [lo, hi] = [31.8, 56.];
    s.post(TENT, c, &[(6.5, lo), (1.3, hi), (1.3, hi + 1.6)], 8);
    if s.near() {
        // Ribs that cross each other like string round a parcel.
        for i in 0..8 {
            let [v, w] =
                [0., 1.].map(|k| Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + k)));
            let n = s.steps(7, 4, 0);
            for k in 0..n {
                let [t, u] = [k as f32 / n as f32, (k as f32 + 1.) / n as f32];
                let at = |v: Vec2, t: f32| point(c + (6.55 - 5.25 * t) * v, lo + (hi - lo) * t);
                let [a, b] = [at(v, t).lerp(at(w, t), 0.5), at(v, u).lerp(at(w, u), 0.5)];
                s.beam(CREAM, a, at(v, 0.5 * (t + u)), 0.22);
                s.beam(CREAM, at(v, 0.5 * (t + u)), b, 0.22);
                s.beam(CREAM, a, at(w, 0.5 * (t + u)), 0.22);
                s.beam(CREAM, at(w, 0.5 * (t + u)), b, 0.22);
            }
        }
    }
    let cap = if roofed { LEAD } else { STONE };
    s.post(
        cap,
        c,
        &[(1.9, hi + 1.5), (1.7, hi + 2.4), (0., hi + 3.2)],
        8,
    );
    cross(s, c, hi + 3., 3.);
}
