//! The Red Clouds Golden Summit on Fanjingshan. It's a rock like a thumb, split down the middle, and there's a
//! temple on each half and a bridge so that they can visit. The split runs along `z`.
use super::*;

const SLATE: Colour = [150, 134, 116];
const HIGH: f32 = 94.;
const GAP: f32 = 3.4;

pub(super) fn summit(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.crag(
        &[LEAF, tone(LEAF, 8), tone(LEAF, -8)],
        &[
            (ring([124., 104.], 1., 2), -8.),
            (ring([84., 68.], 1., 7), 12.),
            (ring([40., 34.], 1., 12), 24.),
        ],
        10.,
        0.04,
    );
    for side in [-1., 1.] {
        half(s, side);
    }
    for i in 0..s.steps(50, 28, 10) {
        let v = Vec2::from_angle(TAU * odd(i + 300));
        let k = 0.44 + 0.5 * odd(i + 400);
        let p = v * Vec2::new(110., 92.) * k;
        s.boulder(
            tone(
                if i.is_multiple_of(5) {
                    [196, 104, 122]
                } else {
                    LEAF
                },
                9 * (i as i32 % 3) - 9,
            ),
            p,
            28. * (1. - k) + 1.,
            2.6 + 2.4 * odd(i + 500),
        );
    }
    if phase == "quiet" {
        return;
    }
    let y = HIGH + 0.4;
    let look = Look {
        post: if phase == "now" { RED } else { BARK },
        wall: SLATE,
        tile: if phase == "now" {
            [92, 82, 78]
        } else {
            GREY_TILE
        },
    };
    for side in [-1., 1.] {
        let x = side * (0.5 * GAP + 4.6);
        s.block(tone(SLATE, 12), [x, 0., 8., 10.], HIGH - 3., y);
        s.placed(Vec2::new(x, -0.8), 0., |s| {
            s.hall(look, [0., 0., 5.4, 5.55], y, 3, [2.7, 2.3])
        });
    }
    // It's a very short bridge. It's only the down that's long.
    s.block(GRANITE, [0., 3.1, GAP + 3.4, 1.5], y - 0.5, y);
    for z in [2.4, 3.8] {
        s.rod(
            GREY_BRICK,
            Vec3::new(-0.5 * GAP - 1., y + 0.9, z),
            Vec3::new(0.5 * GAP + 1., y + 0.9, z),
            0.06,
        );
    }
    stairs(s, y);
    if phase == "now" {
        folk(
            s,
            &[(0., 3.1), (-5., 3.8), (-3.6, 4.2), (5.4, 4.), (7., 3.4)],
            y,
        );
        for i in 0..9 {
            s.boulder(
                [222, 66, 52],
                Vec2::new(-9. + 0.7 * i as f32, 4.8),
                y + 0.9,
                0.16,
            );
        }
    } else {
        folk(s, &[(-4.4, 3.8), (5., 3.6)], y);
    }
}

/// Half a thumb. Flat books of rock, piled up, with nothing holding them but the other books.
fn half(s: &mut Site, side: f32) {
    let n = s.steps(26, 17, 9);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let [lo, hi] = [i, i + 1].map(|k| 16. + (HIGH - 16.) * k as f32 / n as f32);
        // Thinner at the bottom third than at the top, which is what's worrying.
        let r = 17. - 9. * (t / 0.42).min(1.) + 4. * ((t - 0.42) / 0.4).clamp(0., 1.);
        let w = r * (0.92 + 0.16 * odd(i + if side > 0. { 40 } else { 0 }));
        let gap = 0.5 * GAP * ((t - 0.3) / 0.3).clamp(0.02, 1.);
        let d = 0.86 * w;
        let ring = [
            (gap, -d),
            (0.62 * w, -0.92 * d),
            (w, -0.4 * d),
            (0.96 * w, 0.42 * d),
            (0.58 * w, 0.95 * d),
            (gap, d),
        ]
        .map(|(x, z)| Vec2::new(side * x, z));
        s.polygon(tone(SLATE, 11 * (i as i32 % 3) - 12), &ring, lo - 0.05, hi);
    }
}

/// Up the front, back and forth. There's a chain to hold. You hold it.
fn stairs(s: &mut Site, y: f32) {
    let n = 8;
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        let wide = if i.is_multiple_of(2) { -1. } else { 1. };
        let r = 17. - 9. * (t / 0.42).min(1.) + 4. * ((t - 0.42) / 0.4).clamp(0., 1.);
        let z = if i == n { 5.4 } else { 0.9 * r + 1.6 };
        Vec3::new(-6.2 + 2.2 * wide, 24. + (y - 24.) * t, z)
    };
    for i in 0..n {
        let [a, b] = [at(i), at(i + 1)];
        s.beam(tone(SLATE, 24), a - Vec3::Y * 0.4, b - Vec3::Y * 0.4, 0.8);
        let out = Vec3::new(0., 1.1, 0.7);
        s.rod(SHADE, a + out, b + out, 0.07);
    }
}
