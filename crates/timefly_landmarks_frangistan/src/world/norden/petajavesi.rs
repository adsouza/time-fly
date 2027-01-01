//! The old church of Petäjävesi, a cross of logs beside a lake. It's by somebody who'd heard what big
//! churches were like. The bell tower is his grandson's. `+x` is the altar's end.
use super::*;

const PINE: Colour = [142, 108, 80];
const SHINGLE: Colour = [104, 88, 78];

pub(super) fn church(s: &mut Site) {
    let tall = s.phase == Some("bells");
    for (l, w) in [(17.4, 7.4), (7.4, 17.4)] {
        s.block(STONE, [0., 0., l + 0.3, w + 0.3], 0., 0.7);
        s.block(PINE, [0., 0., l, w], 0.6, 5.2);
        s.gabled(PINE, [0., 0., l, w], [5.15, 10.6]);
        s.ridged(SHINGLE, [0., 0., l + 1., w + 1.2], 5.1, 6.2);
    }
    if s.near() {
        for v in SIDES {
            // The logs show on every end.
            for k in 0..8 {
                let y = 0.9 + 0.55 * k as f32;
                let p = 8.72 * v;
                let half = 3.9 * v.perp();
                s.beam(
                    tone(PINE, -14),
                    point(p - half, y),
                    point(p + half, y),
                    0.12,
                );
            }
            let h = if tall { 2.4 } else { 1.5 };
            if v != Vec2::NEG_X {
                s.square_pane(WHITE, point(8.76 * v, 1.9), v, [2., h + 0.3]);
                s.square_pane(PANE, point(8.8 * v, 2.05), v, [1.6, h]);
            }
            for t in [-1., 1.] {
                let q = 6.2 * v + 3.76 * t * v.perp();
                s.square_pane(PANE, point(q, 2.05), t * v.perp(), [1.3, h]);
            }
        }
    }
    // The vestry: on the north side first, on the east later.
    let c = if tall {
        [10.8, 0., 4.4, 5.]
    } else {
        [0., -10.8, 5., 4.4]
    };
    s.block(PINE, c, 0., 3.2);
    s.ridged(SHINGLE, [c[0], c[1], c[2] + 0.8, c[3] + 0.8], 3.1, 2.6);
    if tall {
        belfry(s);
    } else {
        s.square_pane(OAK, Vec3::new(-8.76, 0.7, 0.), Vec2::NEG_X, [1.6, 2.6]);
    }
    for (i, (x, z)) in [
        (-24., -18.),
        (-30., 10.),
        (20., -18.),
        (26., 8.),
        (12., 24.),
        (-10., 26.),
        (-32., -6.),
    ]
    .into_iter()
    .enumerate()
    {
        pine(s, Vec2::new(x, z), 15. + (i % 4) as f32, i);
    }
    for side in [-1., 1.] {
        s.block(LOG, [-4., 21. * side, 44., 0.8], 0., 1.2);
    }
    if s.near() {
        for i in 0..8 {
            let p = [-14. + 4. * i as f32, 14. + 2.4 * (i % 2) as f32];
            s.block(OAK, [p[0], p[1], 0.16, 0.16], 0., 1.6);
            s.block(OAK, [p[0], p[1], 0.8, 0.12], 1.1, 1.26);
        }
    }
    folk(s, &[(-20., 4.), (-21., 5.), (-19., 5.6), (-6., 13.)], 0.62);
}

/// The bell tower of 1821, joined on by a short passage.
fn belfry(s: &mut Site) {
    s.block(PINE, [-10., 0., 3., 3.4], 0., 3.);
    s.ridged(SHINGLE, [-10., 0., 3.4, 4.2], 2.9, 2.);
    let x = -14.;
    s.block(PINE, [x, 0., 6., 6.], 0., 7.);
    s.taper(SHINGLE, [x, 0., 7., 7.], 6.9, 9., [4.8, 4.8]);
    s.block(PINE, [x, 0., 4.4, 4.4], 8.6, 12.6);
    for v in SIDES {
        s.light(
            DARK,
            point(Vec2::new(x, 0.) + 2.2 * v, 9.6),
            v,
            [1.4, 2.4],
            false,
        );
    }
    s.post(
        SHINGLE,
        Vec2::new(x, 0.),
        &[(3.4, 12.5), (2.6, 14.4), (1., 15.6), (0.8, 17.), (0., 19.6)],
        8,
    );
    s.square_pane(OAK, Vec3::new(x - 3.04, 0.6, 0.), Vec2::NEG_X, [1.5, 2.5]);
}
