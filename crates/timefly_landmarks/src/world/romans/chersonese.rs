//! Chersonese in the Crimea: the church by the sea that was dug out in 1935, and the great church
//! of the 19th century where Prince Vladimir was said to be baptised.
use super::*;

const LONG: f32 = 28.6;
const WIDE: f32 = 18.5;

/// `+x` runs toward the round end behind the altar.
pub(super) fn basilica(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        if s.phase == Some("church") {
            Church {
                at: [-2., 0., LONG, WIDE],
                nave: 9.,
                columns: 6,
                column: [0.3, 4.2],
                eaves: [4.8, 9.6],
                door: [2., 3.2],
                apse: 3.9,
                walls: PATCH,
            }
            .lay(s);
            return;
        }
        let now = s.phase == Some("now");
        let c = if now { WORN } else { RUBBLE };
        let floor = if now { PATCH } else { EARTH };
        s.block(floor, [-2., 0., LONG - 1., WIDE - 1.], 0., FLOOR);
        let mean = if now { 1. } else { 1.8 };
        for side in [-1., 1.] {
            let z = side * 0.5 * (WIDE - 0.9);
            s.broken(c, [-2., z, LONG, 0.9], 0., mean);
            s.broken(c, [-2. - 0.5 * LONG, side * 5.4, 0.9, 7.6], 0., mean);
            s.broken(c, [-2. + 0.5 * LONG, side * 6.4, 0.9, 5.4], 0., mean);
            // The columns stand on the wall between nave and aisle.
            s.block(c, [-2., side * 4.5, LONG - 2., 0.8], 0., FLOOR + 0.3);
            for i in 0..6 {
                let p = Vec2::new(-12.8 + 4.4 * i as f32, side * 4.5);
                let up = now && (side < 0. && i < 4 || side > 0. && i < 3);
                if up {
                    s.smooth_column(MARBLE, p, FLOOR + 0.3, [0.3, 4.2]);
                } else {
                    let share = 0.06 + 0.16 * spread(i + if side < 0. { 9 } else { 20 });
                    s.stump(MARBLE, p, FLOOR + 0.3, [0.3, 4.2], share);
                }
            }
        }
        let n = s.steps(10, 6, 4);
        let end = Vec2::new(-2. + 0.5 * LONG - 0.45, 0.);
        s.bow(c, end, [3.5, 0.8], [-0.5 * PI, 0.5 * PI], n, [0., mean]);
        if !now {
            s.strewn(RUBBLE, [-2., 0., 24., 15.], FLOOR, s.steps(26, 12, 5), 1.1);
        }
    });
}

const WALL: Colour = [226, 216, 194];
const LEAD: Colour = [122, 130, 130];
const DOME: Colour = [206, 164, 74];

/// Saint Vladimir's: a cross under one broad dome, 36 m high with its cross. `+x` runs east.
pub(super) fn cathedral(s: &mut Site) {
    let ruin = s.phase == Some("ruin");
    let c = if ruin { WORN } else { WALL };
    let (low, high) = (12.5, 18.);
    s.with_finish(Finish::Stone, |s| {
        s.block(PATCH, [0., 0., 40.6, 32.4], 0., 0.9);
        // The four arms, and lower corners between them.
        for (x, l, w, over) in [(-1.9, 35.8, 13., true), (0., 13.4, 31.6, false)] {
            let hi = if ruin { high - 3. } else { high };
            s.block(c, [x, 0., l, w], 0.9, hi);
            if ruin {
                continue;
            }
            if over {
                s.gable(c, [x, 0., l, w], high, 2.6);
            } else {
                s.gable_along(c, [x, 0., l, w], high, 2.6);
            }
            let at = [x, 0., l + 0.7, w + 0.9];
            if over {
                s.gable(LEAD, at, high + 0.12, 2.7);
            } else {
                s.gable_along(LEAD, at, high + 0.12, 2.7);
            }
        }
        for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            // Those to the east are shorter, to make room for the round ends.
            let (x, l) = if u < 0. { (-11.2, 12.) } else { (9.9, 9.4) };
            let at = [x, v * 10.6, l, 8.8];
            s.block(c, at, 0.9, low);
            if !ruin {
                s.taper(LEAD, at, low, low + 1.6, [6., 3.]);
            }
        }
        // Three round ends to the east.
        for (z, r) in [(0., 4.6), (-10.4, 2.6), (10.4, 2.6)] {
            let x = if z == 0. { 15.7 } else { 14.6 };
            let hi = if z == 0. { 13. } else { 9. };
            let n = s.steps(14, 8, 6);
            castles::round(&mut s.m, c, Vec2::new(x, z), &[(r, 0.), (r, hi)], n);
            if !ruin {
                let cap = [(r + 0.2, hi), (0.7 * r, hi + 0.4 * r), (0., hi + 0.6 * r)];
                castles::round(&mut s.m, LEAD, Vec2::new(x, z), &cap, n);
            }
        }
        openings(s);
        // The drum and the dome.
        let hi = if ruin { 23.4 } else { 26. };
        let r = 6.6;
        if ruin {
            // The dome was blown in. Half of the drum stood on.
            let n = s.steps(20, 12, 8);
            s.bow(
                c,
                Vec2::ZERO,
                [r - 0.5, 1.],
                [0.4, 0.4 + 1.2 * PI],
                n,
                [15., hi],
            );
            s.strewn(RUBBLE, [-10., 0., 18., 30.], 0.6, s.steps(20, 10, 4), 1.6);
            return;
        }
        s.turn(c, [0., 0.], &[(r, high), (r, hi)]);
        s.turn(PATCH, [0., 0.], &[(r + 0.35, hi - 0.6), (r + 0.35, hi)]);
        let n = 16;
        for i in 0..n {
            let out = radial(i, n);
            let line = arch(1.3, 3.8, false, s.steps(5, 2, 1));
            s.relief(DARK, point(out * r, high + 3.), out, &line, 0.08);
        }
        s.with_finish(Finish::Matte, |s| {
            let line = [
                (r + 0.1, hi),
                (0.94 * r, hi + 2.),
                (0.74 * r, hi + 4.),
                (0.42 * r, hi + 5.5),
                (0.4, hi + 6.4),
                (0.4, hi + 7.2),
                (0., hi + 7.4),
            ];
            s.turn(DOME, [0., 0.], &line);
            let top = hi + 7.4;
            s.block(DOME, [0., 0., 0.22, 0.22], top - 0.1, 36.);
            s.block(DOME, [0., 0., 0.2, 1.7], top + 1.4, top + 1.65);
        });
    });
}

/// Doors under arches, tall windows, and a round one in each gable.
fn openings(s: &mut Site) {
    if !s.near() {
        return;
    }
    let fine = s.steps(6, 3, 1);
    for (out, reach) in [(Vec2::NEG_X, 19.8), (Vec2::Y, 15.8), (Vec2::NEG_Y, 15.8)] {
        let door = arch(3., 5.6, false, fine);
        s.relief(
            PATCH,
            point(out * reach, 0.9),
            out,
            &arch(4.4, 6.6, false, fine),
            0.1,
        );
        s.relief(DARK, point(out * (reach + 0.1), 0.9), out, &door, 0.06);
        for u in [-3.2, 0., 3.2] {
            let line = arch(1.8, 4.6, false, fine);
            let at = point(out * reach + out.perp() * u, 9.4);
            s.relief(DARK, at, out, &line, 0.06);
        }
    }
    for side in [-1., 1.] {
        for x in [-14., -9.4, 8.6, 12.6] {
            for (y, h) in [(2.6, 3.4), (7.6, 3.4)] {
                let line = arch(1.4, h, false, fine);
                let at = Vec3::new(x, y, side * 15.);
                s.relief(DARK, at, Vec2::Y * side, &line, 0.06);
            }
        }
    }
}
