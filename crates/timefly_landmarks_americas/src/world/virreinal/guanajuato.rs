//! The yellow church of Guanajuato. A wooden Virgin lives in it who's been here longer than the church, and
//! she sits on solid silver, because they'd got plenty.
use super::*;

const YELLOW: Colour = [230, 178, 78];
const OCHRE: Colour = [204, 148, 104];
const RED_DOME: Colour = [196, 112, 78];
const FRONT: f32 = -30.;

pub(super) fn basilica(s: &mut Site) {
    let late = s.phase == Some("clock");
    let wall = if late { YELLOW } else { [216, 196, 160] };
    s.block(PAVING, [0., 0., 66., 42.], 0., 1.);
    body(s, [wall, OCHRE], [FRONT + 4., 30.], [0., 8.], 17.);
    body(s, [wall, OCHRE], [2., 14.], [0., 18.5], 17.);
    dome(
        s,
        [wall, if late { RED_DOME } else { OCHRE }],
        Vec2::new(8., 0.),
        6.4,
        [17.6, 5., 6.6],
    );
    s.block(wall, [18., 14., 24., 12.], 0., 9.);
    cornice(s, OCHRE, [18., 14., 24., 12.], 9.);
    s.block(wall, [FRONT + 2., 0., 4., 15.], 0., 18.);
    cornice(s, OCHRE, [FRONT + 2., 0., 4., 15.], 18.);
    Front {
        x: FRONT,
        z: 0.,
        wide: 4.6,
        rows: &[8.6, 15.2],
        stone: OCHRE,
        columns: 2,
    }
    .build(s);
    // The left tower, plain, with the clock on top later.
    let p = Vec2::new(FRONT + 4., -11.);
    Tower {
        at: p,
        half: 3.7,
        foot: 17.,
        wall,
        trim: OCHRE,
        tiers: if late {
            &[Tier(3.3, 6., 2), Tier(2.7, 5., 1), Tier(2., 3.6, 1)]
        } else {
            &[Tier(3.3, 6., 2), Tier(2.7, 5., 1)]
        },
        bells: true,
        cap: (OCHRE, 2.6),
    }
    .build(s);
    let q = Vec2::new(FRONT + 4., 11.);
    if late {
        s.medal(LIME, point(p, 13.) - 3.8 * Vec3::X, Vec2::NEG_X, 1.5);
        s.medal(DARK, point(p, 13.) - 3.84 * Vec3::X, Vec2::NEG_X, 0.16);
        // The right one is thin and all carved.
        Tower {
            at: q,
            half: 3.4,
            foot: 18.,
            wall,
            trim: ROSA,
            tiers: &[Tier(2.9, 8., 1), Tier(2.4, 7., 1), Tier(1.8, 5.4, 1)],
            bells: true,
            cap: (ROSA, 2.8),
        }
        .build(s);
        if s.near() {
            for v in SIDES {
                for (y, h) in [(19., 2.9), (27.6, 2.4), (35.2, 1.8)] {
                    for t in [-0.7, 0.7] {
                        let c = q + (h + 0.2) * v + t * h * v.perp();
                        for k in 0..4 {
                            s.block(
                                ROSA,
                                [c.x, c.y, 0.7, 0.7],
                                y + 1.5 * k as f32,
                                y + 1.5 * k as f32 + 0.8,
                            );
                        }
                    }
                }
            }
        }
    } else {
        s.block(wall, [q.x, q.y, 6.8, 6.8], 0., 17.);
        cornice(s, OCHRE, [q.x, q.y, 6.8, 6.8], 17.);
    }
    // Steps down to the square, which is on a slope like everything here.
    for i in 0..5 {
        s.block(
            PAVING,
            [FRONT - 2.6 - 0.8 * i as f32, 0., 0.9, 22. + 1.6 * i as f32],
            0.,
            1.1 - 0.1 * i as f32,
        );
    }
    for z in [-19., 19.] {
        laurel(s, Vec2::new(FRONT - 4., z), 5.);
    }
    folk(s, &[(-38., 4.), (-39., 5.), (-38., -9.), (-41., -2.)], 0.4);
}
