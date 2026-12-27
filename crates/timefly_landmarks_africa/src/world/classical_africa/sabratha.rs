//! Sabratha's Roman theatre beside the sea, and its stage wall of three storeys. `+x` points from
//! the seats to the stage, a little east of north.
use super::*;

const STONE: Colour = [204, 166, 112];
const WORN_STONE: Colour = [178, 142, 96];
const RED_WALL: Colour = [192, 140, 96];
const PINK: Colour = [214, 196, 190];
const GRANITE: Colour = [148, 140, 134];
/// The middle of the orchestra.
const MID: f32 = 11.;
/// Half of the seats' 92.6 m.
const OUT: f32 = 46.3;
/// The stage floor and the front it runs along: 42.7 m wide and 8.55 m deep.
const STAGE: f32 = 2.;
const FRONT: f32 = MID + 7.;
const WALL: f32 = FRONT + 8.55;
const TOP: f32 = 22.75;
/// Each storey's columns: radius and height.
const STOREYS: [[f32; 2]; 3] = [[0.34, 5.54], [0.3, 4.9], [0.23, 3.65]];
const BEAM: f32 = 1.1;

const fn tier(rows: usize, sweep: f32, wedges: usize) -> Tier {
    Tier {
        rows,
        row: [0.76, 0.46],
        wedges,
        sweep,
    }
}

pub(super) fn theatre(s: &mut Site) {
    let whole = s.phase == Some("theatre");
    let all = [tier(12, 180., 6), tier(7, 180., 7), tier(12, 180., 7)];
    let seats = Theatre {
        centre_x: MID,
        front: 11.2,
        // Nothing is left of the uppermost seats.
        tiers: if whole { &all } else { &all[..2] },
        walk: [1.6, 1.3],
        bank: match s.phase {
            Some("theatre") => 0.8,
            // Sand had blown up against the back.
            Some("ruin") => 12.,
            _ => 3.,
        },
        earth: if whole { STONE } else { WORN_STONE },
    };
    let look = if whole { Seats::Whole } else { Seats::Worn };
    seats.seats(s, look);
    seats.orchestra(s, 7.5, if whole { MARBLE } else { PATCH }, STONE);
    s.with_finish(Finish::Stone, |s| {
        arcades(s);
        stage(s);
        if s.phase == Some("ruin") {
            let n = s.steps(90, 40, 12);
            s.strewn(WORN_STONE, [MID + 10., 0., 22., 56.], 0., n, 1.8);
        }
    });
}

/// Three rings of arches carried the upper seats; pieces of the lower two stand.
fn arcades(s: &mut Site) {
    let n = 24;
    let storey = 6.4;
    let r = OUT - 0.8;
    let bay = PI * r / n as f32;
    for i in 0..n {
        let a = 0.5 * PI + PI * (i as f32 + 0.5) / n as f32;
        let storeys = match s.phase {
            Some("theatre") => 3,
            Some("ruin") => usize::from(spread(i * 5) > 0.5),
            _ if (9..14).contains(&i) => 2,
            _ => usize::from(i % 7 != 3),
        };
        let at = Vec2::new(MID, 0.) + Vec2::from_angle(a) * r;
        s.placed(at, a + 0.5 * PI, |s| {
            for k in 0..storeys {
                let lo = storey * k as f32;
                let size = [0.62 * bay, lo + 4.9, lo + storey];
                s.bay(STONE, Vec2::ZERO, lo, size, [0.38 * bay, 1.6], false);
                if s.near() {
                    for side in [-1., 1.] {
                        // A flat pilaster on each pier, and the cornice.
                        let u = side * 0.5 * bay * 0.96;
                        s.block(WORN_STONE, [u, 0., 0.5, 2.], lo, lo + storey - 0.5);
                    }
                    s.block(
                        WORN_STONE,
                        [0., 0., bay, 2.1],
                        lo + storey - 0.5,
                        lo + storey,
                    );
                }
            }
        });
        // The walls under the upper seats run in from the piers.
        if storeys > 0 && s.near() {
            let edge = 0.5 * PI + PI * i as f32 / n as f32;
            let way = Vec2::from_angle(edge);
            let inner = if s.phase == Some("theatre") { 41. } else { 38. };
            let [p, q] = [inner, OUT - 1.6].map(|d| Vec2::new(MID, 0.) + way * d);
            let hi = if s.phase == Some("theatre") { 15. } else { 3.4 };
            segment(&mut s.m, STONE, p, q, 0., hi, 1.);
        }
    }
    if s.phase == Some("theatre") {
        // The floor behind the top row.
        let n = s.steps(36, 18, 9);
        let mid = Vec2::new(MID, 0.);
        s.bow(STONE, mid, [43., 6.], [0.5 * PI, 1.5 * PI], n, [15., 16.6]);
    }
}

/// Where each door stands along the wall, how wide its recess is and the door's width.
const DOORS: [[f32; 3]; 3] = [[-12.4, 3.4, 1.37], [0., 4.4, 1.95], [12.4, 3.4, 1.37]];

fn stage(s: &mut Site) {
    let whole = s.phase == Some("theatre");
    let ruin = s.phase == Some("ruin");
    let c = if whole { STONE } else { RED_WALL };
    s.block(
        c,
        [0.5 * (FRONT + WALL) + 2., 0., 8.55 + 4., 42.7],
        0.,
        STAGE,
    );
    // The front of the stage has a row of niches, round and square by turns, full of carvings.
    if s.near() {
        for i in 0..13 {
            let z = 3.1 * (i as f32 - 6.);
            let at = Vec3::new(FRONT, 0.75, z);
            let square = [[-0.95, 0.], [0.95, 0.], [0.95, 1.5], [-0.95, 1.5]].map(Vec2::from);
            let line = if i % 2 == 0 {
                arch(1.9, 1.1, false, 4)
            } else {
                square.to_vec()
            };
            s.relief(DARK, at, Vec2::NEG_X, &line, 0.04);
            s.block(MARBLE, [FRONT - 0.1, z + 1.55, 0.5, 0.5], 0., STAGE + 0.02);
        }
    }
    // Rooms at both ends, and the wall behind.
    let side_top = if whole { 15. } else { 5. };
    for side in [-1., 1.] {
        let hall = [WALL - 2.6, side * 28., 14., 13.];
        if whole {
            s.block(c, hall, 0., side_top);
        } else {
            s.rooms_left(c, hall, [2, 1], 1., [0., 3.4]);
        }
    }
    if ruin {
        s.broken(c, [WALL + 5.5, 0., 1.6, 42.7], STAGE, 2.2);
        s.block(c, [WALL + 5.5, 9., 1.6, 5.], STAGE, 6.);
        for i in 0..32 {
            let p = plan(i);
            s.block(MARBLE, [p.x, p.y, 0.95, 0.95], STAGE, STAGE + 0.5);
            if i % 3 == 0 {
                s.stump(PINK, p, STAGE + 0.5, STOREYS[0], 0.25 * spread(i));
            }
        }
        return;
    }
    wall(s, c);
    let mut lo = STAGE;
    for (k, [r, h]) in STOREYS.into_iter().enumerate() {
        for i in 0..32 {
            let tone = match (k, i % 5) {
                (0, _) => PINK,
                (1, _) => MARBLE,
                (_, 0 | 3) => GRANITE,
                _ => PINK,
            };
            s.smooth_column(tone, plan(i), lo + 0.4, [r, h]);
        }
        beams(s, lo, lo + 0.4);
        beams(s, lo + 0.4 + h, lo + 0.4 + h + BEAM);
        lo += 0.4 + h + BEAM;
    }
}

/// Where each of a storey's thirty-two columns stands: six round each recess, and the others in
/// pairs on the four blocks between.
fn plan(i: usize) -> Vec2 {
    if i < 18 {
        let [z, r, _] = DOORS[i / 6];
        let a = -0.5 * PI + PI * ((i % 6) as f32 + 0.5) / 6.;
        return Vec2::new(WALL, z) + Vec2::from_angle(a) * (r - 0.75);
    }
    let k = i - 18;
    let pair = |z: f32, half: f32, k: usize| {
        let u = if k.is_multiple_of(2) { -half } else { half };
        Vec2::new(WALL - 0.4 - 1.5 * (k / 2) as f32, z + u)
    };
    match k {
        0..=3 => pair(-6.7, 1.7, k),
        4..=7 => pair(6.7, 1.7, k - 4),
        8..=10 => Vec2::new(WALL - 0.6, -16.6 - 1.8 * (k - 8) as f32),
        _ => Vec2::new(WALL - 0.6, 16.6 + 1.8 * (k - 11) as f32),
    }
}

/// The slabs that tie one storey's columns together and to the wall.
fn beams(s: &mut Site, lo: f32, hi: f32) {
    for z in [-6.7, 6.7] {
        s.block(MARBLE, [WALL - 0.6, z, 3.8, 4.3], lo, hi);
    }
    for z in [-18.4, 18.4] {
        s.block(MARBLE, [WALL + 0.2, z, 2.6, 4.6], lo, hi);
    }
    for [z, r, _] in DOORS {
        // The lowest course leaves the doorway free.
        let n = s.steps(8, 6, 4);
        let at = Vec2::new(WALL, z);
        let gap = if lo <= STAGE { 0.2 * PI } else { 0. };
        for side in [-1., 1.] {
            let arc = [side * 0.5 * PI, side * gap];
            s.bow(MARBLE, at, [r - 0.7, 1.1], arc, n / 2, [lo, hi]);
        }
    }
}

fn wall(s: &mut Site, c: Colour) {
    let door = STAGE + 4.2;
    let top = TOP;
    for [z, r, wide] in DOORS {
        let n = s.steps(12, 8, 4);
        let at = Vec2::new(WALL, z);
        let gap = 0.5 * wide / r;
        for side in [-1., 1.] {
            let arc = [side * 0.5 * PI, side * gap];
            s.bow(c, at, [r + 0.35, 1.], arc, n / 2, [STAGE, top]);
        }
        s.block(c, [WALL + r + 0.35, z, 1., wide + 0.6], door, top);
    }
    for (z, w) in [(-6.4, 3.8), (6.4, 3.8), (-18.6, 5.4), (18.6, 5.4)] {
        s.block(c, [WALL + 1.8, z, 1.4, w], STAGE, top);
    }
    // The plain back of the wall, with its own doors.
    let doors = DOORS.map(|[z, _, w]| [z, w + 0.4, 4.2]);
    let back = Vec2::new(WALL + 5.9, 0.);
    s.gateway(c, back, [STAGE, top], [42.7, 1.2], &doors);
}
