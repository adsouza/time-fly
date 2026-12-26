//! Moroni's old Friday mosque, white and two floors high, with arches all round it, at the edge of the
//! harbour where the dhows lie. Its date stone says 1427. The minaret is of 1921.
//!
//! `+z` is the front, to the harbour in the north.
use super::*;

const WHITE: Colour = [238, 234, 222];
const SHADOW: Colour = [206, 202, 192];
const GREEN: Colour = [72, 118, 96];
const LAVA: Colour = [72, 68, 68];

const L: f32 = 24.;
const W: f32 = 9.6;
const FLOOR: f32 = 1.1;

pub(super) fn mosque(s: &mut Site) {
    let old = s.phase == Some("built");
    s.with_finish(Finish::Stone, |s| {
        s.block(LAVA, [0., 0., L + 5., W + 5.6], 0., FLOOR - 0.25);
        s.block(LAVA, [0., 0., L + 1., W + 1.], FLOOR - 0.25, FLOOR);
        s.climb(
            LAVA,
            Vec3::new(3., 0., 10.4),
            Vec3::new(3., FLOOR - 0.25, 7.8),
            6.,
            0.,
        );
    });
    s.with_finish(
        Finish::Whitewash,
        |s| if old { first(s) } else { arcaded(s) },
    );
    for i in 0..4 {
        palm(
            s,
            Vec2::new([-15., 14.6, 15., -14.6][i], [-6.6, -7., 5., 3.][i]),
            8. + 2. * spread(i),
        );
    }
}

/// Square and low, with one floor and a flat roof.
fn first(s: &mut Site) {
    s.block(WHITE, [4., 0., 12., W], FLOOR, 5.);
    s.block(SHADOW, [4., 0., 12.4, W + 0.4], 5., 5.5);
    for x in [0.4, 4., 7.6] {
        s.panel(DUSK, Vec2::new(x, 0.5 * W), Vec2::Y, [1.4, 2.6], FLOOR);
    }
    s.block(WHITE, [10.8, 0., 1.8, 2.6], FLOOR, 4.);
}

/// Arches on both floors along the harbour and round the ends, with the minaret at one corner.
fn arcaded(s: &mut Site) {
    let inner = [0.4, -0.7, L - 3.6, W - 3.4];
    for (k, lo) in [FLOOR, FLOOR + 4.3].into_iter().enumerate() {
        s.block(WHITE, inner, lo, lo + 4.);
        s.block(SHADOW, [0., 0., L + 0.4, W + 0.4], lo + 4., lo + 4.3);
        let n = 9;
        let wide = L / n as f32;
        for i in 0..n {
            let x = wide * (i as f32 - 4.);
            for side in [-1., 1.] {
                s.bay(
                    WHITE,
                    Vec2::new(x, side * (0.5 * W - 0.25)),
                    lo,
                    [wide - 0.75, lo + 3.2, lo + 4.],
                    [0.75, 0.5],
                    true,
                );
            }
            if s.near() && i % 2 == 1 {
                s.panel(
                    if k == 0 { GREEN } else { DUSK },
                    Vec2::new(x, -0.7 + 0.5 * (W - 3.4)),
                    Vec2::Y,
                    [1.2, 2.4],
                    lo,
                );
            }
        }
        for side in [-1., 1.] {
            s.placed(Vec2::new(side * (0.5 * L - 0.25), 0.), 0.5 * PI, |s| {
                for i in 0..3 {
                    s.bay(
                        WHITE,
                        Vec2::new(3. * (i as f32 - 1.), 0.),
                        lo,
                        [2.2, lo + 3.2, lo + 4.],
                        [0.8, 0.5],
                        true,
                    );
                }
            });
        }
        // A rail between the arches upstairs.
        if k == 1 {
            s.block(WHITE, [0., 0.5 * W - 0.25, L, 0.2], lo, lo + 0.9);
            s.block(WHITE, [0., 0.25 - 0.5 * W, L, 0.2], lo, lo + 0.9);
        }
    }
    let top = FLOOR + 8.6;
    for z in [-0.5 * W, 0.5 * W] {
        s.block(WHITE, [0., z, L + 0.4, 0.25], top, top + 0.8);
    }
    for x in [-0.5 * L, 0.5 * L] {
        s.block(WHITE, [x, 0., 0.25, W], top, top + 0.8);
    }
    minaret(s, Vec2::new(-5.4, 1.4), top);
}

fn minaret(s: &mut Site, p: Vec2, lo: f32) {
    let n = s.steps(12, 8, 6);
    s.block(WHITE, [p.x, p.y, 3., 3.], lo, lo + 3.2);
    s.block(SHADOW, [p.x, p.y, 3.4, 3.4], lo + 3.2, lo + 3.5);
    s.block(WHITE, [p.x, p.y, 2.4, 2.4], lo + 3.5, lo + 6.6);
    s.block(SHADOW, [p.x, p.y, 3., 3.], lo + 6.6, lo + 6.9);
    s.post(WHITE, p, &[(1., lo + 6.9), (1., lo + 8.4)], n);
    s.cupola(GREEN, p, lo + 8.4, 1.15, 1.5);
    s.rod(
        [196, 170, 96],
        point(p, lo + 9.8),
        point(p, lo + 10.7),
        0.06,
    );
    for side in [-1., 1.] {
        for (y, w) in [(3.9, 1.2), (0.6, 1.4)] {
            s.panel(
                DUSK,
                p + Vec2::Y * side * if y > 1. { 1.22 } else { 1.52 },
                Vec2::Y * side,
                [w, 1.9],
                lo + y,
            );
        }
    }
}
