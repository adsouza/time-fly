//! Strawberry Fields: the mosaic that says "Imagine", in the walk where John Lennon's admirers meet.
//! It came from Naples, and the garden round it from Yoko Ono, in 1985.
//!
//! `+z` is up on the mosaic for whoever comes in from Central Park West.
use super::mall::lamp;
use super::*;

const WALK: Colour = [128, 124, 118];
const BLACK: Colour = [48, 48, 50];
const GREY: Colour = [104, 106, 110];
const WHITE: Colour = [222, 216, 202];
const SLATS: Colour = [58, 82, 62];
const IRON: Colour = [44, 50, 46];
/// How far out the mosaic goes, and the plain disc in its middle.
const MOSAIC_M: f32 = 1.95;
const DISC_M: f32 = 0.62;

pub(super) fn imagine(s: &mut Site) {
    let y = GROUND;
    s.with_finish(Finish::Asphalt, |s| {
        s.ring(WALK, Vec2::ZERO, [0., 8.4], 0., y + 0.05)
    });
    s.ring(GREY, Vec2::ZERO, [0., 2.3], 0., y + 0.07);
    s.ring(WHITE, Vec2::ZERO, [0., MOSAIC_M], 0., y + 0.08);
    if s.near() {
        rays(s, y + 0.085);
        word(s, y + 0.1);
    }
    benches(s);
    for a in [0.6, 2.2, 3.8, 5.4] {
        lamp(s, Vec2::from_angle(a) * 8.9);
    }
    // The flowers people leave.
    if s.full() {
        for (k, c) in [
            [196, 58, 66],
            [232, 190, 70],
            [226, 226, 230],
            [206, 92, 140],
        ]
        .iter()
        .enumerate()
        {
            let at = Vec2::from_angle(4.2 + 0.35 * k as f32) * 1.5;
            s.roundel(
                *c,
                at.into(),
                &[(0.05, y + 0.09), (0.1, y + 0.16), (0., y + 0.2)],
            );
            s.rod(
                [70, 104, 54],
                point(at, y + 0.11),
                point(at * 1.16, y + 0.11),
                0.012,
            );
        }
    }
}

/// Black rays that swell and shrink, between white ones, out to a chequered hem.
fn rays(s: &mut Site, y: f32) {
    let n = 32;
    let up = |r: f32, a: f32| point(Vec2::from_angle(a) * r, y);
    let hem = MOSAIC_M - 0.16;
    for k in 0..n {
        let mid = TAU * k as f32 / n as f32;
        let part = s.m.part(BLACK);
        // Where the ray is widest alternates, so its neighbours fit into one another.
        let wide = if k % 2 == 0 { 0.95 } else { 1.4 };
        let line = [
            (DISC_M + 0.1, 0.028),
            (wide, 0.075),
            (wide + 0.12, 0.03),
            (hem, 0.05),
        ];
        for w in line.windows(2) {
            let ((r0, h0), (r1, h1)) = (w[0], w[1]);
            let quad = [
                up(r0, mid - h0),
                up(r1, mid - h1),
                up(r1, mid + h1),
                up(r0, mid + h0),
            ];
            face(part, &quad, Vec3::Y);
        }
        for (r, turn) in [(hem + 0.02, 0.), (hem + 0.09, 0.5)] {
            for half in 0..2 {
                let a = mid + TAU / n as f32 * 0.5 * (half as f32 + turn);
                let b = a + TAU / n as f32 * 0.25;
                face(
                    part,
                    &[up(r, a), up(r + 0.07, a), up(r + 0.07, b), up(r, b)],
                    Vec3::Y,
                );
            }
        }
    }
    let n = 24;
    for k in 0..n {
        let (a, b) = (TAU * k as f32 / n as f32, TAU * (k + 1) as f32 / n as f32);
        let r = if k % 2 == 0 { DISC_M - 0.05 } else { DISC_M };
        let quad = [up(r, a), up(DISC_M + 0.1, a), up(DISC_M + 0.1, b), up(r, b)];
        face(s.m.part(BLACK), &quad, Vec3::Y);
    }
}

/// IMAGINE, in strokes on a grid two wide and four high.
fn word(s: &mut Site, y: f32) {
    const LETTERS: [&[[f32; 4]]; 7] = [
        &[[1., 0., 1., 4.]],
        &[
            [0., 0., 0., 4.],
            [0., 4., 1., 1.5],
            [1., 1.5, 2., 4.],
            [2., 4., 2., 0.],
        ],
        &[[0., 0., 1., 4.], [1., 4., 2., 0.], [0.4, 1.4, 1.6, 1.4]],
        &[
            [2., 3.5, 1.2, 4.],
            [1.2, 4., 0.1, 3.],
            [0.1, 3., 0.1, 1.],
            [0.1, 1., 1.2, 0.],
            [1.2, 0., 2., 0.6],
            [2., 0.6, 2., 1.8],
            [2., 1.8, 1.2, 1.8],
        ],
        &[[1., 0., 1., 4.]],
        &[[0., 0., 0., 4.], [0., 4., 2., 0.], [2., 0., 2., 4.]],
        &[
            [2., 0., 0., 0.],
            [0., 0., 0., 4.],
            [0., 4., 2., 4.],
            [0., 2.1, 1.6, 2.1],
        ],
    ];
    let widths = [1., 2.7, 2.6, 2.7, 1., 2.7, 2.4];
    let unit = 0.98 / widths.iter().sum::<f32>();
    let mut at = 0.49;
    for (strokes, wide) in LETTERS.iter().zip(widths) {
        for &[a, b, c, d] in *strokes {
            // Read from the west, the word runs downtown.
            let inset = if wide < 1.5 { -0.5 } else { 0.3 };
            let place = |u: f32, v: f32| Vec2::new(at - (u + inset) * unit, (v - 2.) * 0.06);
            s.strip(BLACK, [place(a, b), place(c, d)], [y - 0.03, y], 0.02);
        }
        at -= wide * unit;
    }
}

/// Benches round the walk, with gaps where the paths come in.
fn benches(s: &mut Site) {
    let y = GROUND;
    for (from, to) in [(0.35_f32, 1.35), (1.8, 2.8), (3.5, 4.4), (4.95, 5.9)] {
        let n = ((to - from) * 7.2 / 1.8) as usize;
        for i in 0..n {
            let a = from + (to - from) * (i as f32 + 0.5) / n as f32;
            let out = Vec2::from_angle(a);
            let along = out.perp() * 0.86;
            for (r, lo, hi, t) in [(7.5, 0.4, 0.47, 0.46), (7.76, 0.5, 0.95, 0.07)] {
                let line = [out * r - along, out * r + along];
                s.strip(SLATS, line, [y + lo, y + hi], t);
            }
            if s.near() {
                for side in [-1., 1.] {
                    let foot = out * 7.5 + side * along * 0.96;
                    s.strip(
                        IRON,
                        [foot - 0.24 * out, foot + 0.24 * out],
                        [y, y + 0.66],
                        0.06,
                    );
                }
            }
        }
    }
}
