//! The tomb of Bibi Maryam at Qalhat, a harbour of the kings of Hormuz: a square hall of coral and
//! plaster, once under a blue dome, all that stood when the Portuguese had burned the town.
//!
//! `+x` runs a little north of east, over the sea, where the great door looks.
use super::*;

const PLASTER: Colour = [214, 196, 162];
const WORN_CORAL: Colour = [178, 154, 122];
const HALF: f32 = 4.5;
const TOP: f32 = 5.8;

pub(super) fn tomb(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let whole = stage == "blue";
    let c = if whole { PLASTER } else { WORN_CORAL };
    s.block(GRAVEL, [0., 0., 26., 24.], 0., LOW);
    walls(s, c, whole);
    drum_and_dome(s, c, whole);
    if whole {
        // The court and the lesser graves round it.
        s.room(
            c,
            [0., 0., 22., 21.],
            0.7,
            [0., 2.2],
            [[0., 0.], [4., 2.2], [0., 0.], [0., 0.]],
        );
    } else {
        for (i, [a, b]) in [
            [[-11., -10.], [11., -10.]],
            [[-11., 10.], [6., 10.]],
            [[-11., -10.], [-11., 10.]],
        ]
        .into_iter()
        .enumerate()
        {
            worn_wall(s, c, [a.into(), b.into()], 0.8, [0.8, 1.7], i);
        }
    }
    for (x, z) in [(8., 7.6), (8.6, 4.6), (-7.8, 7.), (-8., -7.)] {
        s.block(c, [x, z, 2.2, 1.1], 0., 1.15);
    }
    if stage == "now" {
        // Poles hold the south wall while the masons work.
        for x in [-3., 0., 3.] {
            s.beam(
                [128, 126, 122],
                Vec3::new(x, 0.4, 7.4),
                Vec3::new(x, 4.4, 4.6),
                0.07,
            );
        }
    }
}

/// Four walls with a tall arch in each but the west, which holds the prayer niche.
fn walls(s: &mut Site, c: Colour, whole: bool) {
    s.with_finish(Finish::Plaster, |s| {
        for (out, wide) in [(Vec2::X, 3.4), (Vec2::Y, 1.8), (Vec2::NEG_Y, 1.8)] {
            s.placed(out * (HALF - 0.55), facing(out), |s| {
                let long = if out == Vec2::X {
                    2. * HALF
                } else {
                    2. * HALF - 2.2
                };
                s.bay(
                    c,
                    Vec2::ZERO,
                    0.,
                    [wide, 4.2, TOP],
                    [long - wide, 1.1],
                    true,
                );
            });
        }
        s.block(c, [0.55 - HALF, 0., 1.1, 2. * HALF], 0., TOP);
        // Bands of little arches in the plaster on every side.
        if s.near() {
            for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let across = out.perp();
                let shade = if whole { CREAM } else { [150, 126, 98] };
                for side in [-1., 1.] {
                    let p = out * (HALF + 0.01) + across * side * 3.1;
                    s.panel(shade, p, out, [1.5, 3.], 1.2);
                }
                let ends = [out * HALF - across * HALF, out * HALF + across * HALF];
                s.blind(shade, ends, out, 9, [4.6, 0.6, 0.8]);
            }
        }
    });
    s.block(FLAGS, [0., 0., 6.8, 6.8], 0., LOW + 0.2);
}

fn drum_and_dome(s: &mut Site, c: Colour, whole: bool) {
    // The corners are bridged, and a ring with sixteen sides carries the dome.
    for (x, z) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
        let p = Vec2::new(x, z);
        s.placed(p * (HALF - 1.4), 0.25 * PI, |s| {
            s.block(c, [0., 0., 2.2, 2.2], TOP - 1., TOP + 0.2);
        });
    }
    let n = 16;
    if whole {
        s.block(
            c,
            [0., 0., 2. * HALF - 0.6, 2. * HALF - 0.6],
            TOP - 0.2,
            TOP + 0.3,
        );
        s.post(c, Vec2::ZERO, &[(3.7, TOP), (3.6, TOP + 1.5)], n);
        s.onion(TURQUOISE, Vec2::ZERO, TOP + 1.5, [3.4, 3.8], 0.04);
        return;
    }
    // Pieces of the ring, and the root of the dome on one side.
    for i in 0..n {
        let h = 0.6 + 1.7 * spread(i * 5);
        let up = if matches!(i, 5..=9) { 1.6 } else { 0. };
        let p = radial(i, n) * 3.5;
        s.placed(p, facing(radial(i, n)), |s| {
            s.block(c, [0., 0., 1.42, 0.7], TOP, TOP + h);
            if up > 0. {
                s.taper(c, [0., -0.2, 1.42, 0.5], TOP + h, TOP + h + up, [1.2, 0.3]);
            }
        });
    }
}
