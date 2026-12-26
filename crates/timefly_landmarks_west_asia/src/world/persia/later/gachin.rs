//! Deyr-e Gachin on the edge of the salt desert, called the mother of caravanserais: a square fort
//! of the Sasanians that has given travellers a wall to sleep behind for eighteen centuries.
use super::*;

/// Half the outer wall, half the court, and the walls' height.
const HALF: f32 = 48.;
const OPEN: f32 = 34.5;
const HIGH: f32 = 7.6;

pub(super) fn inn(s: &mut Site) {
    let fort = s.phase == Some("fort");
    let worn = s.phase == Some("worn");
    s.block(EARTH, [0., 0., 118., 118.], 0., LOW);
    let brick = if fort { MUD } else { BUFF };
    let top = if worn { HIGH - 1.4 } else { HIGH };
    let finish = if fort { Finish::Plaster } else { Finish::Brick };
    s.with_finish(finish, |s| {
        let at = [0., 0., 2. * HALF, 2. * HALF];
        s.slab_round(
            brick,
            [0., -0.5 * (HALF + OPEN), 2. * HALF, HALF - OPEN],
            &[],
            0.,
            top,
        );
        for side in [-1., 1.] {
            let mid = 0.5 * (HALF + OPEN);
            s.block(brick, [side * mid, 0., HALF - OPEN, 2. * OPEN], 0., top);
            // The south side, but for the way in.
            let l = HALF - 2.4;
            s.block(
                brick,
                [side * (2.4 + 0.5 * l), mid, l, HALF - OPEN],
                0.,
                top,
            );
        }
        s.block(brick, [0., 0.5 * (HALF + OPEN), 4.8, HALF - OPEN], 5., top);
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let r = 6.4;
                let p = Vec2::new(x, z) * (HALF + 1.4);
                s.post(
                    brick,
                    p,
                    &[(r + 0.4, 0.), (r, top + 0.7)],
                    s.steps(20, 12, 8),
                );
            }
        }
        // Half towers in the middle of the walls, and two at the gate.
        for (x, z) in [
            (HALF, 0.),
            (-HALF, 0.),
            (0., -HALF),
            (-6.4, HALF),
            (6.4, HALF),
        ] {
            s.post(
                brick,
                Vec2::new(x, z),
                &[(3.6, 0.), (3.4, top)],
                s.steps(14, 8, 6),
            );
        }
        if fort {
            s.teeth(MUD, at, HIGH, 2.6);
        } else {
            rooms(s, top, worn);
        }
        gate(s, brick, top);
    });
    s.block(
        MUD,
        [0., 0., 2. * OPEN - 1., 2. * OPEN - 1.],
        0.,
        LOW + 0.08,
    );
    if fort {
        for i in 0..6 {
            let p = radial(i, 6) * 17.;
            s.block(MUD, [p.x, p.y, 8., 5.], 0., 3.2);
        }
    } else {
        s.block(FLAGS, [0., 0., 9., 9.], 0., LOW + 1.3);
        s.block(WATER, [0., 0., 5., 5.], 0., LOW + 1.36);
    }
}

fn gate(s: &mut Site, brick: Colour, top: f32) {
    let porch = Iwan {
        at: Vec2::new(0., HALF + 2.6),
        out: Vec2::Y,
        wide: 4.8,
        crown: 6.2,
        top: top + 2.2,
        pier: 4.4,
        deep: 2.8,
        frame: brick,
        back: TIMBER,
    };
    // Its doors stand open: only the arch.
    let mid = Vec2::new(0., porch.at.y - 1.4);
    if s.near() {
        s.bay(brick, mid, 0., [4.8, 6.2, porch.top], [4.4, 2.8], true);
    } else {
        s.iwan(brick, porch);
    }
}

/// Four porches round the court, a platform with arched rooms between them, and vents in the roof
/// of the stables behind.
fn rooms(s: &mut Site, top: f32, worn: bool) {
    for (i, out) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        // The one that looks north is the way in, and has no wall at its back.
        let mid = out * (OPEN + 3.6) * -1.;
        let lift = if worn && i % 2 == 0 { 0.6 } else { 2.4 };
        if out == Vec2::NEG_Y {
            if s.near() {
                s.placed(-out * (OPEN + 0.6), facing(out), |s| {
                    s.bay(BUFF, Vec2::ZERO, 0., [4.8, 5., top + lift], [4., 1.6], true);
                });
            }
        } else {
            s.iwan(
                BUFF,
                Iwan {
                    at: -out * (OPEN - 0.6),
                    out,
                    wide: 7.6,
                    crown: 6.6,
                    top: top + lift,
                    pier: 3.6,
                    deep: 1.,
                    frame: FIRED,
                    back: NIGHT,
                },
            );
        }
        let _ = mid;
        for side in [-1., 1.] {
            let along = out.perp() * side;
            let face = -out * OPEN;
            let ends = [face + along * 7., face + along * (OPEN - 1.)];
            s.blind(NIGHT, ends, out, 6, [LOW + 0.9, 3., 3.8]);
            let c = 0.5 * (ends[0] + ends[1]) + out * 1.;
            let long = (ends[1] - ends[0]).abs() + out.abs() * 2.;
            s.block(FLAGS, [c.x, c.y, long.x, long.y], 0., LOW + 0.9);
        }
    }
    let court = |p: Vec2| p.abs().max_element() < OPEN + 2. || (p.x.abs() < 5. && p.y > 0.);
    s.cupolas(
        WORN,
        [0., 0., 2. * HALF - 3., 2. * HALF - 3.],
        top - 0.1,
        5.4,
        court,
    );
}
