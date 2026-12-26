//! Jvari, the Church of the Holy Cross, on the edge of a cliff over the meeting of two rivers. It
//! stands where Saint Nino is said to have raised a wooden cross.
//!
//! `+x` is the altar's end, a little south of east.
use super::*;

const YELLOW: Colour = [200, 170, 120];
const OLD: Colour = [170, 152, 122];

pub(super) fn church(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(OLD, [0., 0., 46., 50.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        small(s, stage);
        if stage == "small" {
            // The great wooden cross still stood in the open.
            let p = Vec2::new(0., 3.);
            s.post(OLD, p, &[(3.4, 0.), (3.4, 1.4), (2.4, 1.5), (2.4, 2.4)], 8);
            s.block([104, 76, 52], [p.x, p.y, 0.4, 0.5], 2.4, 11.);
            s.block([104, 76, 52], [p.x, p.y, 0.4, 5.], 7.8, 8.3);
            return;
        }
        great(s);
        if stage == "now" {
            walls(s);
        }
    });
}

/// The first church, now half fallen, on the north side.
fn small(s: &mut Site, stage: &str) {
    let ruin = stage == "now";
    let at = [2., -17., 11., 7.6];
    if ruin {
        s.room(
            OLD,
            at,
            0.9,
            [0., 4.2],
            [[1.6, 2.6], [0.; 2], [0.; 2], [1.6, 2.6]],
        );
        s.block(OLD, [5.6, -17., 3., 7.6], 4.2, 6.2);
    } else {
        s.block(YELLOW, at, 0., 6.4);
        saddle(s, SLAB, at, 6.4, 2.);
        s.panel(NIGHT, Vec2::new(-3.5, -17.), Vec2::NEG_X, [1.6, 2.6], LOW);
    }
}

/// Four round ends and four little corner rooms round one wide dome on eight sides.
fn great(s: &mut Site) {
    let look = [YELLOW, SLAB];
    let top = 11.6;
    s.block(YELLOW, [0., 0., 15., 15.6], 0., 9.4);
    s.taper(SLAB, [0., 0., 15.6, 16.2], 9.4, 11.4, [10., 10.]);
    for (i, out) in WAYS.into_iter().enumerate() {
        let long = if i % 2 == 0 { 11. } else { 9.4 };
        let p = out * (long - 2.5);
        // Three sides of an octagon close each arm.
        s.post(YELLOW, p, &[(4.6, 0.), (4.6, top)], 8);
        s.post(SLAB, p, &[(4.9, top), (0., top + 2.6)], 8);
        let wide = if i % 2 == 0 { [5., 8.6] } else { [8.6, 5.] };
        let q = out * (long - 5.);
        s.block(YELLOW, [q.x, q.y, wide[0], wide[1]], 0., top);
        s.taper(
            SLAB,
            [q.x, q.y, wide[0] + 0.4, wide[1] + 0.4],
            top,
            top + 2.4,
            [2., 2.],
        );
        let front = p + out * 4.6 * (PI / 8.).cos();
        s.panel(NIGHT, front, out, [1., 2.4], 6.);
    }
    s.post(YELLOW, Vec2::ZERO, &[(6.6, 9.), (6.3, 14.6)], 8);
    crown(s, look, Vec2::ZERO, [6.1, 14.4, 19.4, 25.], 8);
    // Doors to the south and the north, and carved stones over them.
    for z in [-1., 1.] {
        let out = Vec2::Y * z;
        let p = Vec2::new(-5.6, 7.8 * z);
        s.panel(NIGHT, p, out, [1.5, 2.9], LOW);
        s.relief(
            OLD,
            point(p, 4.),
            out,
            &pointed(2.2, 1.2, s.steps(4, 2, 1)),
            0.12,
        );
    }
}

/// What is left of the fortress wall along the edge.
fn walls(s: &mut Site) {
    let line = [
        [-21., -16.],
        [-21.6, 4.],
        [-20., 22.],
        [-4., 23.6],
        [12., 22.],
        [21., 12.],
    ];
    for (i, w) in line.windows(2).enumerate() {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        rampart(s, OLD, [a, b], [0., 1.6 + 1.8 * spread(i * 3)], 1.2, 0.);
    }
    s.taper(OLD, [19.4, 15., 5., 6.], 0., 5.4, [4., 5.]);
    s.block(RUBBLE, [17.6, -8., 5., 3.6], 0., 1.8);
}
