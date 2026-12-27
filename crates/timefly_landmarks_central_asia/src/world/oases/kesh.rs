//! Ak-Saray, the White Palace that Timur built from 1380 in the town where he was born. Its gate
//! was the biggest in Asia, 22 m across; the arch came down long ago, and two broken towers of
//! blue tiles, 38 m high, still stand on each side of nothing.
//!
//! `+z` looks north, out of the gate. Of the great court only the first part is drawn.
use super::*;

const SPAN: f32 = 22.;
const GATE: f32 = 27.;
const TILE: Colour = [104, 142, 160];
const OCHRE: Colour = [186, 152, 104];

pub(super) fn gate(s: &mut Site) {
    s.block(FLAGS, [0., 0., 72., 94.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        let new = s.phase == Some("new");
        for side in [-1., 1.] {
            pylon(s, side, new);
        }
        if new {
            s.bay(
                TILE,
                Vec2::new(0., GATE + 6.),
                0.,
                [SPAN, 39., 50.],
                [3., 5.],
                true,
            );
            s.block(COBALT, [0., GATE + 8.7, SPAN + 1., 0.5], 43.5, 48.);
            s.block(BUFF, [0., GATE - 8., SPAN + 1., 1.6], 7., 34.);
            court(s);
        } else {
            rest(s);
        }
    });
    if s.phase == Some("now") {
        for i in 0..6 {
            let p = Vec2::new(
                if i % 2 == 0 { -27. } else { 27. },
                -8. - 13. * (i / 2) as f32,
            );
            s.tree(p, LOW, 7. + spread(i) * 2.);
        }
    }
}

/// One side of the gate: a tall block of rooms and stairs with a round tower at the outer corner.
fn pylon(s: &mut Site, side: f32, new: bool) {
    let n = s.steps(20, 12, 8);
    let x = side * (0.5 * SPAN + 5.2);
    let top = if new { 50. } else { 34. + side };
    let at = [x, GATE, 10.4, 22.];
    s.block(BUFF, at, 0., top - 6.);
    if new {
        s.block(BUFF, at, top - 6., top);
    } else {
        // The top broke away in steps, highest at the front.
        let long = 22. / 3.;
        for (i, h) in [1.4, 3.4, 6.].into_iter().enumerate() {
            let z = GATE + long * (i as f32 - 1.);
            s.taper(
                WORN,
                [x, z, 10.4, long],
                top - 6.,
                top - 6. + h,
                [7.4, long - 1.4],
            );
        }
    }
    let p = Vec2::new(side * (0.5 * SPAN + 9.2), GATE + 11.2);
    let h = if new { 64. } else { 38. };
    let head = if new { 4.1 } else { 5.2 };
    banded(
        s,
        [TILE, OCHRE],
        p,
        [(6., 0.), (head, h - 2.)],
        if new { 26 } else { 16 },
        n,
    );
    if new {
        s.post(TURQUOISE, p, &[(4.7, h - 2.), (4.9, h), (0., h + 1.)], n);
    } else {
        s.post(
            WORN,
            p,
            &[(head, h - 2.), (0.6 * head, h - 0.6), (0.2 * head, h)],
            n,
        );
    }
    if !s.near() {
        return;
    }
    // Tiles all over the inside of the arch and the front, laid out in panels.
    for (i, y) in [3., 11., 19., 27.].into_iter().enumerate() {
        // The top row went with the top of the wall.
        if y + 7. > top - 6. {
            break;
        }
        let c = if i % 2 == 0 { COBALT } else { TURQUOISE };
        for z in [-7., 0., 7.] {
            let face = side * 0.5 * SPAN;
            let at = Vec3::new(face, y + 3.4, GATE + z);
            lozenge(s, [c, CREAM], at, Vec2::NEG_X * side, Vec2::new(5.8, 7.));
        }
        s.block(
            c,
            [side * (0.5 * SPAN + 1.7), GATE + 11.1, 2.6, 0.3],
            y,
            y + 6.4,
        );
        let back = side * (0.5 * SPAN + 10.5);
        s.block(OCHRE, [back, GATE - 4., 0.2, 11.], y + 1., y + 5.);
    }
}

/// Two floors of arches round a court with a pool.
fn court(s: &mut Site) {
    let [l, w] = [71., 62.];
    let z = -15.5;
    s.slab_round(
        BUFF,
        [0., z, l, w],
        &[[0., z + 2., l - 16., w - 12.], [0., z - 26., 14., 6.2]],
        0.,
        13.,
    );
    for side in [-1., 1.] {
        for lo in [LOW, 7.] {
            let ends = [z - 22., z + 26.].map(|z| Vec2::new(side * 27.5, z));
            s.blind(COBALT, ends, Vec2::new(-side, 0.), 10, [lo, 3.8, 5.2]);
            let ends = ends.map(|p| p - Vec2::X * side * 0.08);
            s.blind(NIGHT, ends, Vec2::new(-side, 0.), 10, [lo, 2.8, 4.4]);
        }
    }
    s.iwan(
        BUFF,
        Iwan {
            at: Vec2::new(0., z - 22.2),
            out: Vec2::Y,
            wide: 14.,
            crown: 22.,
            top: 27.,
            pier: 7.,
            deep: 8.,
            frame: TURQUOISE,
            back: COBALT,
        },
    );
    s.block(PLASTER, [0., -10., 15., 15.], 0., LOW + 0.4);
    s.block(WATER, [0., -10., 13.4, 13.4], 0., LOW + 0.46);
}

/// Lines of walls in the ground, and heaps where the arch came down.
fn rest(s: &mut Site) {
    let fallen = s.phase == Some("broken");
    for (i, x) in [-31.5, 31.5].into_iter().enumerate() {
        let high = if fallen { [1.4, 6.] } else { [0.8, 1.4] };
        stub(s, WORN, [x, -15., 7., 56.], high, i * 5 + 1);
    }
    if !fallen {
        return;
    }
    for i in 0..s.steps(22, 12, 6) {
        let p = Vec2::new(
            18. * (spread(i * 7) - 0.5),
            GATE + 16. * (spread(i * 11) - 0.5),
        );
        let r = 1. + 1.8 * spread(i * 5);
        s.post(
            if i % 3 == 0 { TILE } else { WORN },
            p,
            &[(r, 0.), (0.4 * r, 0.7 * r + 0.6)],
            5,
        );
    }
}
