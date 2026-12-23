//! The middle of Volubilis: the forum, the basilica along its side and the Capitol behind. `+x`
//! runs north and `+z` east.
use super::*;

const STONE: Colour = [196, 176, 138];
const WORN_STONE: Colour = [172, 152, 118];
const PAVING: Colour = [174, 164, 140];
const LO: f32 = 0.62;
/// The basilica, 42.2 by 22.3 m.
const HALL: [f32; 4] = [18.4, 14.4, 42.2, 22.3];
const WALL: f32 = 8.4;
const FORUM: [f32; 4] = [22., -12.6, 38., 25.];
/// The Capitol's court and its temple, which looks north at the basilica's back.
const COURT: [f32; 4] = [-20., 15., 31., 28.];
const TEMPLE: [f32; 4] = [-28., 16., 14., 10.6];
const FLOOR: f32 = LO + 2.5;
/// The Capitol's columns, and the top of the storks' nest on one of them.
const COLUMN: [f32; 2] = [0.42, 7.];

pub(super) fn centre(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let floor = if s.phase == Some("fallen") {
            SCRUB
        } else {
            PAVING
        };
        for at in [HALL, FORUM, COURT] {
            s.block(floor, at, 0., LO);
        }
        basilica(s);
        temple(s);
        if s.phase == Some("forum") {
            // Statues of the town's great men.
            for i in 0..6 {
                let p = Vec2::new(8. + 5.6 * i as f32, -8. - 5. * (i % 2) as f32);
                s.block(STONE, [p.x, p.y, 1.1, 1.1], LO, LO + 1.4);
                s.figure(super::super::greek::BRONZE, p, LO + 1.4, 1.9);
            }
        } else {
            let n = match s.phase {
                Some("fallen") => s.steps(110, 48, 14),
                _ => s.steps(40, 18, 6),
            };
            s.strewn(WORN_STONE, [0., 0., 82., 52.], 0., n, 1.);
        }
    });
}

fn basilica(s: &mut Site) {
    let [x, z, l, w] = HALL;
    let whole = s.phase == Some("forum");
    let fallen = s.phase == Some("fallen");
    let c = if whole { STONE } else { WORN_STONE };
    let gap = l / 8.;
    if fallen {
        s.broken(c, [x, z - 0.5 * w, l, 1.2], 0., 2.2);
        s.broken(c, [x, z + 0.5 * w, l, 1.], 0., 1.4);
        for side in [-1., 1.] {
            s.broken(c, [x + side * 0.5 * l, z, 1.2, w - 2.4], 0., 1.8);
        }
        s.block(c, [x + 0.5 * l, z - 6., 1.2, 4.], 0., 5.4);
    } else {
        // Eight arches open on the forum, with half columns between them.
        for i in 0..8 {
            let p = Vec2::new(x - 0.5 * l + gap * (i as f32 + 0.5), z - 0.5 * w);
            s.bay(c, p, 0., [3.5, 6.6, WALL], [gap - 3.5, 1.2], false);
        }
        for i in 0..=8 {
            let u = (x - 0.5 * l + gap * i as f32).clamp(x - 0.5 * l + 0.4, x + 0.5 * l - 0.4);
            let p = Vec2::new(u, z - 0.5 * w - 0.6);
            s.smooth_column(c, p, 0., [0.36, WALL - 0.7]);
        }
        s.block(c, [x, z - 0.5 * w - 0.2, l + 0.6, 1.9], WALL - 0.7, WALL);
        let back = [x, z + 0.5 * w, l, 1.];
        if whole {
            s.block(c, back, 0., WALL);
        } else {
            s.broken(c, back, 0., 1.6);
        }
        for side in [-1., 1.] {
            let at = Vec2::new(x + side * (0.5 * l - 0.1), z);
            let doors = [[-7.4, 2.4, 4.4], [0., 7., 7.2], [7.4, 2.4, 4.4]];
            let top = if whole || side < 0. { WALL } else { WALL - 0.6 };
            s.gateway(c, at, [0., top], [w, 1.], &doors);
        }
    }
    // A round recess at each end, and two rows of columns down the hall.
    for side in [-1., 1.] {
        let at = Vec2::new(x + side * (0.5 * l - 5.4), z);
        let turn = if side > 0. { 0. } else { PI };
        let hi = if whole { WALL } else { 2.4 };
        let arc = [turn - 0.5 * PI, turn + 0.5 * PI];
        s.bow(c, at, [4.4, 0.8], arc, s.steps(10, 6, 3), [0., LO + hi]);
        let ends = [-14., 14.].map(|u| Vec2::new(x + u, z + side * 4.9));
        let share = match s.phase {
            Some("forum") => 1.,
            Some("fallen") => 0.08,
            Some("open") => 0.7,
            _ => 0.9,
        };
        s.row(c, ends, 9, LO, [0.36, 6.2], share);
        if whole {
            let run = [x, z + side * 4.9, 30., 0.9];
            s.block(c, run, LO + 6.2, 13.4);
            for i in 0..7 {
                // Windows over the side aisles' roofs.
                let p = Vec3::new(x - 12. + 4. * i as f32, 10.4, z + side * 5.35);
                let line = arch(1.2, 2., false, 3);
                s.relief(DARK, p, Vec2::Y * side, &line, 0.05);
            }
            s.with_finish(Finish::RoofTile, |s| {
                let aisle = [x, z + side * 8., l + 0.6, 6.8];
                s.block(CLAY_TILE, aisle, WALL, WALL + 0.4);
            });
        }
    }
    if whole {
        for side in [-1., 1.] {
            s.block(c, [x + side * 15., z, 0.9, 10.7], LO + 7.6, 13.4);
            let end = [x + side * 18.2, z, 5.8, 9.6];
            s.with_finish(Finish::RoofTile, |s| {
                s.block(CLAY_TILE, end, WALL, WALL + 0.4);
            });
        }
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [x, z, 32., 11.8], 13.4, 2.6);
        });
    }
}

/// The Capitol: thirteen steps up to a porch of four columns and one room.
fn temple(s: &mut Site) {
    let [x, z, l, w] = TEMPLE;
    let whole = s.phase == Some("forum");
    let fallen = s.phase == Some("fallen");
    let c = if whole { STONE } else { WORN_STONE };
    s.block(c, [x, z, l, w], 0., FLOOR);
    let front = x + 0.5 * l;
    let foot = Vec3::new(front + 4., LO, z);
    s.climb(c, foot, Vec3::new(front, FLOOR, z), w - 1.6, 0.);
    s.block(c, [front + 8., z, 1.6, 2.2], 0., LO + 1.3);
    let room = [x - 2.4, z, l - 4.8, w - 0.6];
    if fallen {
        let [a, b, p, q] = room;
        s.rooms_left(c, [a, b, p, q], [1, 1], 0.8, [FLOOR, 0.9]);
    } else {
        let hi = if whole { FLOOR + 8.2 } else { FLOOR + 3.4 };
        s.room(c, room, 0.8, [FLOOR, hi], [NONE, [2.6, 4.6], NONE, NONE]);
    }
    let half = 0.5 * w - 0.7;
    let mut posts = vec![(front - 0.8, -half), (front - 0.8, -half / 3.)];
    posts.extend([(front - 0.8, half / 3.), (front - 0.8, half)]);
    posts.extend([(front - 3.6, -half), (front - 3.6, half)]);
    for (i, (px, pz)) in posts.into_iter().enumerate() {
        let p = Vec2::new(px, z + pz);
        let share = if fallen { 0.1 + 0.25 * spread(i) } else { 1. };
        s.order_column(c, Order::Corinthian, p, FLOOR, COLUMN, share);
    }
    if whole {
        s.block(c, [x, z, l, w], FLOOR + 7., FLOOR + 8.2);
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [x, z, l + 0.6, w + 0.8], FLOOR + 8.2, 2.3);
        });
    }
    if matches!(s.phase, Some("now" | "open")) {
        s.block(c, [front - 0.8, z, 1., w - 0.4], FLOOR + 7., FLOOR + 7.7);
        // Storks nest on the ruins.
        let nest = FLOOR + 7.7;
        let p = [front - 0.8, z - half];
        s.roundel(TIMBER, p, &[(0.45, nest), (0.8, nest + 0.45)]);
    }
    court(s, whole, c);
}

fn court(s: &mut Site, whole: bool, c: Colour) {
    let [x, z, l, w] = COURT;
    for side in [-1., 1.] {
        let v = z + side * (0.5 * w - 3.2);
        let ends = [-0.5 * l + 1., 0.5 * l - 5.].map(|u| Vec2::new(x + u, v));
        s.row(c, ends, 8, LO, [0.28, 4.2], if whole { 1. } else { 0.12 });
        if whole {
            s.block(c, [x - 2., v, l - 3., 0.6], LO + 4.2, LO + 4.8);
            s.block(PLASTER, [x, z + side * (0.5 * w - 0.3), l, 0.6], 0., 5.6);
            s.with_finish(Finish::RoofTile, |s| {
                let at = [x - 2., z + side * (0.5 * w - 1.9), l - 3., 3.7];
                s.block(CLAY_TILE, at, LO + 4.8, LO + 5.1);
            });
        } else {
            s.broken(c, [x, z + side * (0.5 * w - 0.3), l, 0.6], 0., 1.2);
        }
    }
}
