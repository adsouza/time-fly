//! Inside the Great Temple of Abu Simbel, 60 m into the hill along one line: the hall whose
//! eight pillars are Ramesses as Osiris, 10 m tall, under a ceiling of vultures and stars; the
//! smaller hall of offerings; the vestibule; and the sanctuary, where the king sits among three
//! gods. Twice a year the sun rises along the whole of it on to them.
//!
//! In the façade's frame: `x` across from the door's middle, `+z` out of the hill, `y` up from
//! the pad. The walls keep their paint, as they did when the temple was new.

use crate::prelude::*;

use super::carved::Cutting;
use super::doors::Door;
use super::models::{Lod, Model};
use super::ornament::Panel;
use super::parts::block;
use super::ramesses::Statue;

/// The floor, and the terrace before the door.
pub(super) const FLOOR_M: f32 = 1.2;
/// The doorway: its width and height.
pub(super) const DOOR_M: [f32; 2] = [4.0, 8.0];
/// The rock the rooms are cut in, `x`, `y` and `z` from the façade's back: the hill leaves it out.
pub(super) const ROCK: [Vec3; 2] = [Vec3::new(-11.0, 0.0, -48.0), Vec3::new(11.0, 13.0, -2.0)];

/// The paint: washed limestone walls, red ochre, blue frit, yellow, white and black.
const WALL: [u8; 3] = [222, 196, 152];
const STONE: [u8; 3] = [196, 162, 118];
const RED: [u8; 3] = [158, 70, 42];
const BLUE: [u8; 3] = [44, 84, 138];
const YELLOW: [u8; 3] = [222, 168, 62];
const WHITE: [u8; 3] = [238, 228, 204];
const BLACK: [u8; 3] = [52, 42, 40];
const GREEN: [u8; 3] = [72, 124, 92];
const CEDAR: [u8; 3] = [126, 78, 46];

/// The great hall: half its width, half the nave between the pillars and the pillars' outer
/// faces, its ends along the temple, its ceiling, and the pillars' fronts and backs.
const HALL_X: f32 = 8.35;
const NAVE_X: f32 = 3.3;
const PILLAR_X: f32 = 5.4;
const HALL_Z: [f32; 2] = [-23.0, -4.5];
const HALL_Y: f32 = 11.2;
const PILLARS: [[f32; 2]; 4] = [[-8.8, -6.7], [-12.9, -10.8], [-17.0, -14.9], [-21.1, -19.0]];
/// The second hall, the vestibule and the sanctuary: half width, ends and ceiling.
const SECOND: ([f32; 2], [f32; 2]) = ([5.5, 8.2], [-32.6, -25.0]);
const VESTIBULE: ([f32; 2], [f32; 2]) = ([5.0, 6.6], [-37.2, -34.0]);
const SANCTUARY: ([f32; 2], [f32; 2]) = ([2.1, 6.0], [-46.0, -38.6]);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A room between `x`, up to `top` and along `z`.
fn room([x0, x1]: [f32; 2], top: f32, [z0, z1]: [f32; 2]) -> [Vec3; 2] {
    [v(x0, FLOOR_M, z0), v(x1, top, z1)]
}

/// Everything cut out of the rock.
fn rooms() -> Vec<[Vec3; 2]> {
    let across = |([half, top], z): ([f32; 2], [f32; 2])| room([-half, half], top, z);
    let door = 0.5 * DOOR_M[0];
    let mut out = vec![
        room([-door, door], FLOOR_M + DOOR_M[1], [HALL_Z[1] - 0.5, 0.0]),
        // The nave and the aisles of the great hall, then the ways across between its pillars.
        room([-NAVE_X, NAVE_X], HALL_Y, HALL_Z),
        room([-HALL_X, -PILLAR_X], HALL_Y, HALL_Z),
        room([PILLAR_X, HALL_X], HALL_Y, HALL_Z),
        room([-1.6, 1.6], 6.4, [-25.5, -22.5]),
        across(VESTIBULE),
        across(SANCTUARY),
        room([-1.4, 1.4], 5.4, [-34.5, -32.0]),
        room([-1.1, 1.1], 5.0, [-39.0, -36.8]),
    ];
    let mut from = HALL_Z[1];
    for [back, front] in PILLARS {
        out.push(room([-HALL_X, HALL_X], HALL_Y, [front, from]));
        from = back;
    }
    out.push(room([-HALL_X, HALL_X], HALL_Y, [HALL_Z[0], from]));
    // The second hall round its four pillars.
    let ([half, top], [z0, z1]) = SECOND;
    for x in [[-half, -3.2], [-1.8, 1.8], [3.2, half]] {
        out.push(room(x, top, [z0, z1]));
    }
    for z in [[z0, -31.0], [-29.6, -28.0], [-26.6, z1]] {
        out.push(room([-half, half], top, z));
    }
    out
}

/// The paint of the walls, courses up from the floor, and of the ceilings.
fn paint(at: Vec3, out: Vec3) -> [u8; 3] {
    let ceiling = if at.z > HALL_Z[0] - 0.1 {
        HALL_Y
    } else if at.z > SECOND.1[0] - 0.1 {
        SECOND.0[1]
    } else {
        VESTIBULE.0[1]
    };
    if out.y > 0.5 {
        return STONE;
    }
    if out.y < -0.5 {
        let hall = at.z > HALL_Z[0] && at.z < HALL_Z[1] && at.y > HALL_Y - 0.1;
        return if hall || at.y > 5.9 { BLUE } else { WALL };
    }
    match at.y {
        y if y < 1.8 => BLACK,
        y if y < 2.0 => YELLOW,
        y if y < 2.2 => RED,
        y if y > ceiling - 0.45 => YELLOW,
        y if y > ceiling - 0.7 => RED,
        _ => WALL,
    }
}

/// A figure on a wall.
#[derive(Clone, Copy)]
enum Who {
    /// The king making an offering in the blue crown.
    King,
    /// A god with a staff and the sun's disc over the head.
    God,
    /// A captive or a soldier marching.
    Soldier,
}

/// A walking figure in the Egyptian manner, 1 high at the brow, looking along the panel's
/// `right`, or the other way when `turned`: head and legs from the side, shoulders from the front.
fn figure(m: &mut Model, p: &Panel, turned: bool, who: Who) {
    let way = if turned { -1.0 } else { 1.0 };
    let mut put = |colour: [u8; 3], lift: f32, ring: &[[f32; 2]]| {
        let ring: Vec<Vec2> = ring.iter().map(|q| Vec2::new(way * q[0], q[1])).collect();
        p.paint(m, colour, lift, &ring);
    };
    let skin = if matches!(who, Who::God) { GREEN } else { RED };
    put(
        skin,
        0.03,
        &[
            [-0.14, 0.0],
            [-0.02, 0.0],
            [-0.04, 0.04],
            [0.02, 0.42],
            [-0.07, 0.42],
        ],
    );
    put(
        skin,
        0.03,
        &[
            [0.09, 0.0],
            [0.23, 0.0],
            [0.16, 0.05],
            [0.1, 0.42],
            [-0.01, 0.42],
        ],
    );
    let kilt = if matches!(who, Who::Soldier) {
        YELLOW
    } else {
        WHITE
    };
    put(
        kilt,
        0.05,
        &[[-0.1, 0.36], [0.15, 0.31], [0.06, 0.58], [-0.06, 0.58]],
    );
    put(
        skin,
        0.04,
        &[[-0.055, 0.57], [0.055, 0.57], [0.13, 0.82], [-0.13, 0.82]],
    );
    put(BLUE, 0.05, &[[-0.09, 0.82], [0.0, 0.75], [0.09, 0.82]]);
    put(
        skin,
        0.06,
        &[
            [0.1, 0.82],
            [0.12, 0.76],
            [0.26, 0.64],
            [0.37, 0.72],
            [0.35, 0.75],
            [0.26, 0.69],
        ],
    );
    put(
        skin,
        0.03,
        &[[-0.13, 0.82], [-0.14, 0.47], [-0.11, 0.47], [-0.085, 0.78]],
    );
    put(
        skin,
        0.04,
        &[
            [-0.03, 0.8],
            [0.03, 0.8],
            [0.065, 0.88],
            [0.045, 0.97],
            [-0.03, 0.97],
        ],
    );
    let hair = if matches!(who, Who::King) {
        BLUE
    } else {
        BLACK
    };
    put(
        hair,
        0.05,
        &[
            [-0.08, 0.82],
            [-0.025, 0.82],
            [0.0, 0.94],
            [0.045, 0.94],
            [0.03, 1.0],
            [-0.05, 1.0],
        ],
    );
    match who {
        Who::King => put(
            BLUE,
            0.05,
            &[
                [-0.03, 0.99],
                [0.045, 0.95],
                [0.05, 1.06],
                [-0.02, 1.13],
                [-0.1, 1.06],
            ],
        ),
        Who::God => {
            put(
                YELLOW,
                0.06,
                &[[0.35, 0.0], [0.365, 0.0], [0.365, 1.0], [0.35, 1.0]],
            );
            p.star(m, RED, 0.05, Vec2::new(0.0, 1.1), [0.09, 0.09], 6);
        }
        Who::Soldier => put(
            YELLOW,
            0.06,
            &[[0.3, 0.45], [0.315, 0.45], [0.42, 1.1], [0.4, 1.1]],
        ),
    }
}

/// A row of figures `tall` metres high along `span` of a wall panel, walking along it (or back
/// along it when `turned`), every `one_in` of them the king.
fn procession(m: &mut Model, wall: &Panel, span: [f32; 2], tall: f32, turned: bool, who: &[Who]) {
    let n = ((span[1] - span[0]) / (0.62 * tall)).floor().max(1.0) as usize;
    let step = (span[1] - span[0]) / n as f32;
    for i in 0..n {
        let p = wall.placed(Vec2::new(span[0] + step * (i as f32 + 0.5), 0.0), tall);
        figure(m, &p, turned, who[i % who.len()]);
    }
}

/// The great hall's walls: the king's battle at Kadesh on one side and his offerings on the
/// other, in two registers over the painted dado.
fn painted_walls(m: &mut Model) {
    let line = |m: &mut Model, w: &Panel, half: f32, y: f32| {
        w.fill(m, RED, 0.02, Vec2::new(-half, y), Vec2::new(half, y + 0.12));
    };
    let mid = 0.5 * (HALL_Z[0] + HALL_Z[1]);
    let half = 0.5 * (HALL_Z[1] - HALL_Z[0]);
    for side in [-1.0, 1.0] {
        let wall = Panel::wall(v(side * HALL_X, 0.0, mid), v(-side, 0.0, 0.0));
        let low = wall.placed(Vec2::new(0.0, 2.35), 1.0);
        let high = wall.placed(Vec2::new(0.0, 6.6), 1.0);
        let span = [-half + 0.4, half - 0.4];
        let inward = side > 0.0;
        procession(m, &low, span, 3.4, inward, &[Who::King, Who::God, Who::God]);
        line(m, &wall, half, 6.35);
        let above: &[Who] = if side > 0.0 {
            &[Who::Soldier]
        } else {
            &[Who::God, Who::King]
        };
        procession(m, &high, span, 3.2, inward, above);
    }
    // The end walls, either side of the doors, where the king faces the gods.
    for (z, out, inner) in [(HALL_Z[1], -1.0, 2.6), (HALL_Z[0], 1.0, 2.0)] {
        let wall = Panel::wall(v(0.0, 2.35, z), v(0.0, 0.0, out));
        for s in [-1.0, 1.0] {
            let span = if s > 0.0 {
                [inner, HALL_X - 0.3]
            } else {
                [-HALL_X + 0.3, -inner]
            };
            procession(m, &wall, span, 5.6, s > 0.0, &[Who::King, Who::God]);
        }
    }
    // The second hall and the vestibule.
    for (([half, _], [z0, z1]), tall) in [(SECOND, 3.6), (VESTIBULE, 2.6)] {
        for side in [-1.0, 1.0] {
            let at = v(side * half, 2.35, 0.5 * (z0 + z1));
            let wall = Panel::wall(at, v(-side, 0.0, 0.0));
            let half = 0.5 * (z1 - z0) - 0.2;
            procession(
                m,
                &wall,
                [-half, half],
                tall,
                side > 0.0,
                &[Who::King, Who::God],
            );
        }
    }
}

/// Vultures spread over the nave, and stars over the aisles and the rooms beyond.
fn ceilings(m: &mut Model) {
    let overhead = |x: f32, y: f32, z: f32| Panel::ceiling(v(x, y, z), Vec3::Z);
    let n = 5;
    for i in 0..n {
        let z = HALL_Z[1] - 1.9 - 3.65 * i as f32;
        vulture(m, &overhead(0.0, HALL_Y, z).placed(Vec2::ZERO, 5.8));
    }
    let mut stars = |x: [f32; 2], y: f32, z: [f32; 2]| {
        let (nx, nz) = (
            ((x[1] - x[0]) / 0.95).round().max(1.0) as usize,
            ((z[1] - z[0]) / 0.95).round().max(1.0) as usize,
        );
        for i in 0..nx * nz {
            let at = |k: usize, n: usize, s: [f32; 2]| {
                s[0] + (s[1] - s[0]) * (k as f32 + 0.5) / n as f32
            };
            let p = overhead(at(i % nx, nx, x), y, at(i / nx, nz, z));
            p.star(m, YELLOW, 0.02, Vec2::ZERO, [0.11, 0.3], 5);
        }
    };
    stars([-HALL_X, -PILLAR_X], HALL_Y, HALL_Z);
    stars([PILLAR_X, HALL_X], HALL_Y, HALL_Z);
    stars([-1.8, 1.8], SECOND.0[1], SECOND.1);
    let ([half, top], z) = VESTIBULE;
    stars([-half, half], top, z);
}

/// A vulture with its wings spread, 1 from tip to tip, in bands of feathers.
fn vulture(m: &mut Model, p: &Panel) {
    let mut both = |colour: [u8; 3], lift: f32, ring: &[[f32; 2]]| {
        for s in [-1.0, 1.0] {
            let ring: Vec<Vec2> = ring.iter().map(|q| Vec2::new(s * q[0], q[1])).collect();
            p.paint(m, colour, lift, &ring);
        }
    };
    both(
        WHITE,
        0.02,
        &[
            [0.0, 0.1],
            [0.12, 0.13],
            [0.42, 0.22],
            [0.49, 0.16],
            [0.47, 0.0],
            [0.16, -0.08],
            [0.0, -0.08],
        ],
    );
    both(
        RED,
        0.03,
        &[
            [0.02, 0.04],
            [0.14, 0.05],
            [0.45, 0.1],
            [0.46, 0.05],
            [0.15, -0.02],
            [0.02, -0.03],
        ],
    );
    both(
        YELLOW,
        0.03,
        &[
            [0.0, 0.1],
            [0.12, 0.13],
            [0.42, 0.22],
            [0.45, 0.18],
            [0.13, 0.09],
            [0.0, 0.06],
        ],
    );
    both(
        GREEN,
        0.04,
        &[[0.0, 0.14], [0.05, 0.08], [0.04, -0.1], [0.0, -0.14]],
    );
    both(
        WHITE,
        0.03,
        &[[0.0, -0.1], [0.04, -0.1], [0.08, -0.25], [0.0, -0.27]],
    );
    both(
        RED,
        0.05,
        &[[0.0, 0.22], [0.022, 0.19], [0.02, 0.12], [0.0, 0.12]],
    );
}

/// The king and three gods, seated side by side against the sanctuary's end, and the altar
/// before them.
fn sanctuary(m: &mut Model) {
    let (_, [end, _]) = SANCTUARY;
    let bench = [v(-2.0, FLOOR_M, end), v(2.0, FLOOR_M + 0.5, end + 1.3)];
    block(m.part(STONE), bench[0], bench[1]);
    let row = [bench[0], bench[1] + Vec3::Y * 1.5];
    m.collide(0.5 * (row[0] + row[1]), row[1] - row[0]);
    // The colossi's carving again, at a tenth.
    for (i, colour) in [STONE, YELLOW, RED, STONE].into_iter().enumerate() {
        let at = v(-1.47 + 0.98 * i as f32, FLOOR_M + 0.5, end + 0.02);
        Statue::Enthroned.place(m, colour, at, [Vec3::Y, Vec3::Z], 0.125, Lod::Mid);
    }
    let altar = [
        v(-0.45, FLOOR_M, end + 3.4),
        v(0.45, FLOOR_M + 0.9, end + 4.2),
    ];
    block(m.part(STONE), altar[0], altar[1]);
    m.collide(0.5 * (altar[0] + altar[1]), altar[1] - altar[0]);
}

/// The temple's rooms, its door and its lamps.
pub(super) fn rooms_within(lod: Lod) -> Model {
    let mut m = Model::default();
    Cutting {
        lo: ROCK[0],
        hi: ROCK[1],
        rooms: &rooms(),
        courses: &[1.8, 2.0, 2.2, 5.9, 6.15, 7.5, 7.75, 10.5, 10.75],
        skin: None,
    }
    .carve(&mut m, &paint);
    for z in PILLARS {
        for side in [-1.0, 1.0] {
            // On the south side the white crown, on the north the double one.
            let statue = if side < 0.0 {
                Statue::White
            } else {
                Statue::Double
            };
            let mid = 0.5 * (z[0] + z[1]);
            let foot = v(side * NAVE_X, FLOOR_M, mid);
            let up = [Vec3::Y, v(-side, 0.0, 0.0)];
            statue.place(&mut m, WALL, foot, up, 1.0, lod);
            m.collide(v(side * (NAVE_X - 0.5), 5.8, mid), v(1.0, 9.2, 2.0));
        }
    }
    if lod == Lod::Full {
        painted_walls(&mut m);
        ceilings(&mut m);
    }
    sanctuary(&mut m);
    let door = Door {
        at: Vec2::new(0.0, -1.0),
        inward: Vec2::NEG_Y,
        half_m: 0.5 * DOOR_M[0],
        y: [FLOOR_M, FLOOR_M + DOOR_M[1]],
        colour: CEDAR,
    };
    m.hang_door(door);
    m.light_doorway(&door);
    lamps(&mut m);
    m
}

fn lamps(m: &mut Model) {
    let hall = [
        v(-HALL_X - 0.1, 1.0, HALL_Z[0] - 0.1),
        v(HALL_X + 0.1, HALL_Y + 0.1, HALL_Z[1] + 0.1),
    ];
    for z in [-7.8, -13.9, -20.0] {
        m.light(v(0.0, 6.2, z), 7.0, hall);
    }
    for (([half, top], [z0, z1]), y) in [(SECOND, 5.4), (VESTIBULE, 4.6), (SANCTUARY, 4.6)] {
        let at = v(0.0, y, 0.5 * (z0 + z1) + 0.6);
        let lo = v(-half - 0.1, 1.0, z0 - 0.1);
        m.light(at, 5.0, [lo, v(half + 0.1, top + 0.1, z1 + 1.3)]);
    }
}
