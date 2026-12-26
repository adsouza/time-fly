//! Mangalem in Berat, a slope of white houses that look at the river through all their windows at
//! once, each over the roof of the one below.
//!
//! `+z` looks down the slope and over the Osum.
use super::*;

const SLOPE: Colour = [150, 142, 98];
const LEDGES: Colour = [160, 150, 130];
const HALF: Vec2 = Vec2::new(66., 46.);
const ROWS: usize = 7;

/// The slope's height at `p`, in steps for the streets.
fn slope(p: Vec2) -> f32 {
    let side = (1. - (p.x / HALF.x).powi(6)).max(0.);
    let t = ((34. - p.y) / 72.).clamp(0., 1.);
    let back = ((p.y + HALF.y) / 8.).clamp(0., 1.);
    34. * t * side * back
}

pub(super) fn quarter(s: &mut Site) {
    let old = s.phase == Some("town");
    hillside(s, [SLOPE, LEDGES], HALF, 5., &slope);
    s.block(FLAGS, [0., 40., 2. * HALF.x, 12.], 0., LOW);
    let look = Look {
        foot: if old {
            [170, 152, 122]
        } else {
            [226, 220, 204]
        },
        wall: LIME,
        wood: BEAM,
    };
    let mut seed = 0;
    for row in 0..ROWS {
        let z = 30. - 9.6 * row as f32;
        let n = 9 - row / 2;
        for k in 0..n {
            seed += 1;
            if spread(seed * 13) < if old { 0.24 } else { 0.05 } {
                continue;
            }
            let u = (k as f32 + 0.5) / n as f32 - 0.5;
            let x = (112. - 7. * row as f32) * u + 2. * spread(seed * 3) - 1.;
            let wide = 9. + 2.4 * spread(seed * 5);
            let lo = slope(Vec2::new(x, z)) - 0.4;
            let turn = 0.1 * (spread(seed * 7) - 0.5) + 0.12 * u;
            let top = 6.6 + 1.6 * spread(seed * 11);
            konak(s, look, [x, z, wide, 7.2], turn, [lo.max(0.), 3., top]);
        }
    }
    mosque(s);
    for i in 0..s.steps(10, 7, 4) {
        let x = -58. + 13. * i as f32;
        s.cypress(
            Vec2::new(x, 37. + 3. * spread(i)),
            LOW,
            8. + 4. * spread(i * 3),
        );
    }
}

/// The Bachelors' Mosque by the river road, painted inside and out.
fn mosque(s: &mut Site) {
    let p = Vec2::new(-60., 28.);
    s.placed(p, 0., |s| {
        s.block(LIME, [0., 0., 10., 10.], 0., 8.);
        hip(s, CLAY, [0., 0., 10., 10.], 8., 2.6);
        windows(s, [96, 120, 132], [10., 10.], 4.4, 2.);
        pencil(s, LIME, Vec2::new(6.2, -3.), [1., 20.], true);
    });
}
