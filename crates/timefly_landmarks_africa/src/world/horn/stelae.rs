//! Two fields of standing stones over graves in Ethiopia's south: Tiya, whose stones carry swords,
//! and Tuto Fela, a mound crowded with stones that have faces.
//!
//! `+x` is east, `+z` south.
use super::*;

const STONE: Colour = [152, 128, 112];
const DULL: Colour = [130, 114, 104];
const CUT: Colour = [98, 80, 72];
const MOUND: Colour = [140, 122, 92];
const FENCE: Colour = [116, 96, 74];

pub(super) fn tiya(s: &mut Site) {
    let now = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        // 33 in a bent line, and the others in two knots beside it.
        for i in 0..46 {
            let t = i as f32 / 33.;
            let p = if i < 33 {
                Vec2::new(
                    -22. + 44. * t,
                    4. * (3.4 * t).sin() + 1.2 * (spread(i * 3) - 0.5),
                )
            } else {
                let mid = if i < 40 {
                    Vec2::new(-14., -10.)
                } else {
                    Vec2::new(15., 12.)
                };
                mid + radial(i, 7) * (2.2 + 1.6 * spread(i))
            };
            let h = if i == 20 {
                5.
            } else {
                1.1 + 1.7 * spread(i * 7 + 1)
            };
            let down = !now && s.phase == Some("fallen") && i % 3 != 0;
            s.placed(p, 0.24 * (spread(i * 5) - 0.5), |s| {
                sword_stone(s, h, i, down)
            });
        }
        if now {
            railing(s, [27., 18.]);
            for (x, z) in [(-9., -14.), (22., -6.)] {
                s.block(MOUND, [x, z, 3., 2.], 0., LOW);
            }
        } else if s.phase == Some("built") {
            for i in 0..7 {
                let p = Vec2::new(-20. + 7. * i as f32, 7. + 3. * spread(i));
                s.post(
                    MOUND,
                    p,
                    &[(1.6, 0.), (1.1, 0.6), (0., 0.95)],
                    s.steps(9, 6, 5),
                );
            }
        }
    });
    trees(s, [24., 16.]);
}

/// A flat stone with swords and round signs on its face, which looks south.
fn sword_stone(s: &mut Site, h: f32, i: usize, down: bool) {
    let c = if i.is_multiple_of(3) { DULL } else { STONE };
    let w = 0.45 + 0.16 * h.min(3.4);
    if down {
        s.block(c, [0., 0., w, h], 0., LOW + 0.05);
        return;
    }
    s.taper(c, [0., 0., w, 0.36], 0., 0.8 * h, [0.94 * w, 0.32]);
    s.taper(c, [0., 0., 0.94 * w, 0.32], 0.8 * h, h, [0.4 * w, 0.24]);
    if !s.near() || i % 10 > 6 {
        return;
    }
    // Swords, one over another, all pointing down.
    let n = 1 + i % 3;
    for k in 0..n {
        let y = 0.72 * h - 0.17 * h * k as f32;
        let long = 0.26 * h;
        let u = w * (0.2 * k as f32 - 0.1 * (n - 1) as f32);
        s.block(CUT, [u, 0.19, 0.08, 0.05], y - long, y);
        s.block(CUT, [u, 0.19, 0.24, 0.05], y - 0.05, y);
    }
    if s.full() {
        for k in 0..2 {
            let at = Vec3::new(w * (0.44 * k as f32 - 0.22), 0.2 * h, 0.18);
            let line: Vec<Vec2> = (0..7).map(|j| radial(j, 7) * 0.09).collect();
            s.relief(CUT, at, Vec2::Y, &line, 0.05);
        }
    }
}

pub(super) fn tuto_fela(s: &mut Site) {
    let now = s.phase == Some("now");
    let height = |p: Vec2| {
        let t = 1. - (p / Vec2::new(21., 13.5)).length_squared();
        1.9 * t.clamp(0., 1.).sqrt()
    };
    s.with_finish(Finish::Stone, |s| {
        let n = s.steps(28, 18, 10);
        let ring = |k: f32| -> Vec<Vec2> {
            (0..n)
                .map(|i| radial(i, n) * Vec2::new(21., 13.5) * k)
                .collect()
        };
        for (k, lo, hi) in [
            (1., 0., 0.7),
            (0.88, 0.7, 1.1),
            (0.7, 1.1, 1.5),
            (0.45, 1.5, 1.8),
        ] {
            s.polygon(MOUND, &ring(k), lo, hi);
        }
        for i in 0..230 {
            let t = ((i as f32 + 0.5) / 230.).sqrt();
            let p = Vec2::from_angle(2.4 * i as f32) * t * Vec2::new(19., 12.);
            let (lo, h) = (height(p) - 0.5, 0.7 + 1.8 * spread(i * 7 + 3));
            let c = if i % 3 == 0 { DULL } else { STONE };
            if !now && s.phase == Some("fallen") && i % 5 < 2 {
                s.placed(p, 6. * spread(i), |s| {
                    s.block(c, [0., 0., h, 0.4], lo + 0.4, lo + 0.85)
                });
                continue;
            }
            s.placed(p, 0.7 * (spread(i * 3) - 0.5), |s| {
                face_stone(s, c, [lo, h + 0.5], i)
            });
        }
        if now {
            railing(s, [26., 19.]);
        }
    });
    enset(s);
    trees(s, [25., 18.]);
}

/// A round stone with a head and a face, or with a rounded cap: the older kind, used again.
fn face_stone(s: &mut Site, c: Colour, [lo, h]: [f32; 2], i: usize) {
    let r = 0.2 + 0.04 * h;
    let n = s.steps(7, 5, 4);
    if i % 4 == 1 {
        let line = [
            (r, lo),
            (0.95 * r, lo + 0.8 * h),
            (1.1 * r, lo + 0.84 * h),
            (0.8 * r, lo + 0.96 * h),
            (0., lo + h),
        ];
        s.post(c, Vec2::ZERO, &line, n);
        return;
    }
    s.post(
        c,
        Vec2::ZERO,
        &[(r, lo), (0.9 * r, lo + 0.93 * h), (0., lo + h)],
        n,
    );
    if s.full() && i.is_multiple_of(2) {
        let y = lo + 0.8 * h;
        s.block(CUT, [0., 0.9 * r, 0.05, 0.08], y - 0.13, y + 0.05);
        s.block(CUT, [0., 0.86 * r, 1.1 * r, 0.08], y + 0.05, y + 0.09);
        s.block(CUT, [0., 0.88 * r, 1.2 * r, 0.08], y - 0.44, y - 0.38);
    }
}

/// Enset, the plant like a banana that feeds the hills, among coffee.
fn enset(s: &mut Site) {
    for i in 0..s.steps(46, 32, 14) {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * (Vec2::new(29., 22.) + 7. * spread(i * 3));
        let h = 2.6 + 2. * spread(i * 7);
        s.post([112, 122, 82], p, &[(0.3, 0.), (0.2, 0.45 * h)], 5);
        for k in 0..s.steps(6, 4, 3) {
            let way = Vec2::from_angle(a + 1.05 * k as f32);
            let side = point(way.perp() * 0.32, 0.);
            let (from, tip) = (point(p, 0.4 * h), point(p + way * 0.42 * h, h));
            let mid = from.lerp(tip, 0.6);
            for up in [Vec3::Y, Vec3::NEG_Y] {
                face(
                    s.m.part([92, 138, 62]),
                    &[from, mid - side, tip, mid + side],
                    up,
                );
            }
        }
    }
}

fn railing(s: &mut Site, [x, z]: [f32; 2]) {
    let n = s.steps(44, 28, 12);
    for i in 0..n {
        let on = |i: usize| radial(i % n, n) * Vec2::new(x, z);
        s.rod(FENCE, point(on(i), 0.), point(on(i), 1.3), 0.06);
        for y in [0.7, 1.2] {
            s.rod(FENCE, point(on(i), y), point(on(i + 1), y), 0.03);
        }
    }
}

fn trees(s: &mut Site, [x, z]: [f32; 2]) {
    for i in 0..6 {
        let p = Vec2::from_angle(0.5 + 1.05 * i as f32) * (Vec2::new(x, z) + 9.);
        s.tree(p, 0., 6. + 5. * spread(i));
    }
}
