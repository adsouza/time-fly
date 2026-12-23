//! Chorsu, the great market of Tashkent, where four roads have met for centuries, under a dome of
//! concrete 86 m across from the last years of the Soviet Union, tiled in blue like the tombs of
//! Samarkand. A fly can go in, and should.
use super::super::super::super::super::parts::hollow_dome;
use super::*;

const R: f32 = 43.;
const FOOT: f32 = 7.;
const RISE: f32 = 23.;
const BAYS: usize = 32;
const CONCRETE: Colour = [206, 200, 186];

pub(super) fn market(s: &mut Site) {
    let tiled = s.phase != Some("new");
    let skin = if tiled { [70, 150, 172] } else { CONCRETE };
    s.block(FLAGS, [0., 0., 118., 118.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let turn = |i: usize| radial(2 * i + 1, 2 * BAYS);
        for i in 0..BAYS {
            let out = turn(i);
            s.placed(out * (R + 0.4), facing(out), |s| {
                let gap = TAU * R / BAYS as f32;
                if s.near() {
                    let deep = [gap - 5.6, 2.2];
                    s.bay(CONCRETE, Vec2::ZERO, 0., [5.6, 5.4, FOOT + 0.6], deep, true);
                } else {
                    s.block(CONCRETE, [0., 0., gap - 4., 2.2], 0., FOOT + 0.6);
                    s.block(NIGHT, [0., -1.4, gap, 0.4], 0., FOOT);
                }
            });
        }
        s.ring(
            CONCRETE,
            Vec2::ZERO,
            [R - 1.6, R + 2.4],
            FOOT - 0.4,
            FOOT + 1.2,
        );
    });
    let (n, rings) = (s.steps(64, 32, 16), s.steps(12, 7, 4));
    hollow_dome(
        &mut s.m,
        Vec2::ZERO,
        0.,
        TAU,
        R - 1.,
        R + 0.6,
        FOOT,
        RISE,
        n,
        rings,
        skin,
        CREAM,
        CONCRETE,
        24,
    );
    ribs(s, tiled);
    // A small dome on top of the big one.
    let top = FOOT + RISE;
    s.post(
        CONCRETE,
        Vec2::ZERO,
        &[(5., top - 1.), (4.8, top + 1.6)],
        s.steps(24, 12, 8),
    );
    s.onion(skin, Vec2::ZERO, top + 1.6, [5., 3.4], 0.);
    for i in 0..7 {
        small_dome(s, radial(2 * i + 1, 14) * 51., i, skin);
    }
    if s.near() {
        stalls(s);
    }
}

/// Lines of darker and lighter tiles from the foot to the top.
fn ribs(s: &mut Site, tiled: bool) {
    let n = s.steps(32, 16, 0);
    let rows = s.steps(7, 4, 1);
    let at = |t: f32, out: Vec2| {
        let a = 0.5 * PI * t;
        point(out * ((R + 0.7) * a.cos()), FOOT + (RISE + 0.1) * a.sin())
    };
    for i in 0..n {
        let c = match (tiled, i % 2) {
            (true, 0) => COBALT,
            (true, _) => CREAM,
            _ => CONCRETE,
        };
        let out = radial(i, n);
        for k in 0..rows {
            let step = 0.88 / rows as f32;
            let a = at(0.04 + step * k as f32, out);
            let b = at(0.04 + step * (k + 1) as f32, out);
            s.rod(c, a, b, 0.3);
        }
    }
}

fn small_dome(s: &mut Site, p: Vec2, i: usize, skin: Colour) {
    let r = 5. + 0.4 * (i % 3) as f32;
    let posts = s.steps(8, 8, 4);
    for k in 0..posts {
        let q = p + radial(k, posts) * (r - 0.5);
        s.block(CONCRETE, [q.x, q.y, 0.7, 0.7], 0., 4.4);
    }
    s.ring(CONCRETE, p, [r - 1.2, r], 4.2, 5.);
    s.onion(skin, p, 5., [r, 0.8 * r], 0.);
}

/// Rings of counters heaped with fruit, bread and spice, and a gallery over the outer ones.
fn stalls(s: &mut Site) {
    const GOODS: [Colour; 6] = [
        [198, 62, 44],
        [228, 160, 52],
        [122, 150, 62],
        [214, 186, 126],
        [150, 66, 96],
        [232, 214, 176],
    ];
    for (row, (r, n)) in [(12., 14), (20., 22), (28., 32)].into_iter().enumerate() {
        for i in 0..n {
            if i % (n / 2) == 0 {
                continue;
            }
            let out = radial(i, n);
            s.placed(out * r, facing(out), |s| {
                s.block(CREAM, [0., 0., 3.6, 1.7], 0., 1.5);
                if s.full() {
                    for (k, x) in [-1.1, 0., 1.1].into_iter().enumerate() {
                        let c = GOODS[(i * 5 + k + row) % 6];
                        s.taper(c, [x, 0., 1., 1.4], 1.5, 2.1, [0.4, 0.7]);
                    }
                }
            });
        }
    }
    s.ring(CONCRETE, Vec2::ZERO, [32., 41.6], 5.2, 5.8);
    for i in 0..16 {
        let p = radial(2 * i + 1, 32) * 32.6;
        s.block(CONCRETE, [p.x, p.y, 0.7, 0.7], 0., 5.2);
    }
    s.ring(CREAM, Vec2::ZERO, [32., 32.2], 5.8, 6.8);
}
