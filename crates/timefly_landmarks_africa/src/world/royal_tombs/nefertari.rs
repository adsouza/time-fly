//! The tomb of Nefertari, the Great Royal Wife of Ramesses II, in the Valley of the Queens (QV 66):
//! an upper chamber with a side room, a second flight of steps, and the hall where she lay among
//! four pillars, every wall of it painted. It was robbed in antiquity and found by Ernesto
//! Schiaparelli in 1904; salt had burst the plaster in many places, which the restoration of
//! 1986-1992 fixed as it stood.
//!
//! The rooms have the sizes published by the Getty Conservation Institute (*House of Eternity*,
//! 1996). The pictures were drawn for the game after its description of each wall.
use super::*;

pub(super) const ID: &str = "nefertari-tomb";

/// The floors of the upper chamber and of the burial hall.
const UPPER_M: f32 = FLOOR_M - 4.4;
const LOWER_M: f32 = UPPER_M - 2.9;
/// How high the rooms are; the doors and the small rooms.
const UPPER_HIGH_M: f32 = 2.9;
const HALL_HIGH_M: f32 = 3.0;
const DOOR_M: f32 = 2.0;
const SMALL_M: f32 = 2.2;
/// How deep the middle of the burial hall lies under its floor.
const SUNK_M: f32 = 0.4;

const DOOR_WOOD: Colour = [122, 82, 48];
const GRANITE: Colour = [176, 116, 98];
const GOLD: Colour = [214, 170, 74];
const BOARDS: Colour = [150, 116, 78];
const ROOF: Colour = [172, 138, 96];
const LINEN: Colour = [232, 222, 198];
const CLAY: Colour = [176, 104, 68];

pub(super) fn landing() -> Hall {
    Hall::level([START_X, 11.3], [-0.825, 0.825], FLOOR_M, 2.3)
}

pub(super) fn steps() -> Hall {
    Hall {
        fall: 0.55,
        ..Hall::level([11.3, 19.3], [-0.825, 0.825], FLOOR_M, 2.3)
    }
}

/// The way down from the upper chamber to the burial hall.
fn descent() -> Hall {
    Hall {
        fall: 2.9 / 7.5,
        ..Hall::level([26.3, 33.8], [0.4, 2.2], UPPER_M, HALL_HIGH_M)
    }
}

fn upper(x: [f32; 2], z: [f32; 2], high: f32) -> Hall {
    Hall::level(x, z, UPPER_M, high)
}

fn lower(x: [f32; 2], z: [f32; 2], high: f32) -> Hall {
    Hall::level(x, z, LOWER_M, high)
}

fn first_door() -> Hall {
    upper([19.3, 20.3], [-0.65, 0.65], DOOR_M)
}

fn antechamber() -> Hall {
    upper([20.3, 25.3], [-3., 2.2], UPPER_HIGH_M)
}

/// The way from the antechamber to the side room: between two goddesses, a recess, and a door.
fn recess() -> [Hall; 3] {
    [
        upper([22.1, 24.0], [2.2, 3.2], 2.4),
        upper([21.8, 24.3], [3.2, 5.1], UPPER_HIGH_M),
        upper([22.45, 23.65], [5.1, 6.1], DOOR_M),
    ]
}

fn side_room() -> Hall {
    upper([20.3, 25.3], [6.1, 9.1], UPPER_HIGH_M)
}

fn second_door() -> Hall {
    upper([25.3, 26.3], [0.7, 1.95], DOOR_M)
}

fn hall_door() -> Hall {
    lower([33.8, 34.8], [0.6, 1.9], DOOR_M)
}

fn hall() -> Hall {
    lower([34.8, 45.2], [-2.85, 5.35], HALL_HIGH_M)
}

/// Each small room off the burial hall, and the door to it: west, east and north.
fn annexes() -> [[Hall; 2]; 3] {
    let (door, room) = ([35.9, 37.1], [35.35, 37.65]);
    [
        [
            lower(door, [-3.85, -2.85], DOOR_M),
            lower(room, [-6.15, -3.85], SMALL_M),
        ],
        [
            lower(door, [5.35, 6.35], DOOR_M),
            lower(room, [6.35, 8.65], SMALL_M),
        ],
        [
            lower([45.2, 46.2], [0.65, 1.85], DOOR_M),
            lower([46.2, 48.3], [-0.55, 3.05], SMALL_M),
        ],
    ]
}

/// The four pillars' south-west and north-east corners on the plan.
fn pillars() -> impl Iterator<Item = [Vec2; 2]> {
    [37.7, 41.3]
        .into_iter()
        .flat_map(|x| [-0.85, 2.35].map(|z| [Vec2::new(x, z), Vec2::new(x + 1., z + 1.)]))
}

/// The niche for the jars, in the west wall.
const NICHE: [Vec3; 2] = [
    Vec3::new(42.5, LOWER_M + 0.8, -3.55),
    Vec3::new(43.5, LOWER_M + 1.5, -2.85),
];

fn mine() -> Mine {
    let mut halls = vec![landing(), steps(), first_door(), antechamber()];
    halls.extend(recess());
    halls.extend([side_room(), second_door(), descent(), hall_door(), hall()]);
    halls.extend(annexes().into_iter().flatten());
    Mine {
        halls,
        porch: porch(&landing()),
        sky: f32::INFINITY,
    }
}

/// How the tomb stands in its time.
#[derive(Clone, Copy, PartialEq)]
enum Age {
    /// As the queen was laid in it.
    New,
    /// As Schiaparelli found it.
    Found,
    /// As it is shown today.
    Shown,
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = match s.phase? {
        "new" => Age::New,
        "found" => Age::Found,
        "shown" => Age::Shown,
        _ => return None,
    };
    court(s, &landing(), RUBBLE_WALL);
    outside(s, age);
    if !s.full() {
        return Some(());
    }
    let gate = [[-0.825, 0.825, landing().hi.y]];
    s.0.m
        .hang_doors(DOOR_WOOD, false, &gate, [FRONT_X + 0.4, 1.], FLOOR_M);
    s.0.m.dusk = Some(Dusk {
        mouth: Vec3::X * (START_X + 0.6),
        inward: Vec3::X,
        fade_m: 2.4,
    });
    s.0.m.tomb = true;
    rooms(s);
    mine().collide(&mut s.0.m);
    for [lo, hi] in pillars() {
        let (lo, hi) = (
            point(lo, LOWER_M - SUNK_M),
            point(hi, LOWER_M + HALL_HIGH_M),
        );
        s.0.m.collide(0.5 * (lo + hi), hi - lo);
    }
    bench(s);
    murals(s, age);
    furnish(s, age);
    lamps(s, age);
    Some(())
}

/// The rock's faces: the two levels, and the ways down to them.
fn rooms(s: &mut Site) {
    way_down(s, &landing(), 0, &[]);
    way_down(s, &steps(), 18, &[(19.3, first_door())]);
    way_down(
        s,
        &descent(),
        18,
        &[(26.3, second_door()), (33.8, hall_door())],
    );
    let mut up = vec![first_door(), antechamber(), side_room(), second_door()];
    up.extend(recess());
    let up: Vec<_> = up.iter().map(cut_out).collect();
    // Each block ends where a way down meets it, and goes on past its rooms on the other sides.
    let block = [
        Vec3::new(19.3, UPPER_M - 0.5, -3.5),
        Vec3::new(26.3, UPPER_M + UPPER_HIGH_M + 0.5, 9.6),
    ];
    hew(s, block, &up);
    // The burial hall is the ways between its pillars, along it and across it.
    let h = hall();
    let mut low: Vec<Hall> = [[h.lo.z, -0.85], [0.15, 2.35], [3.35, h.hi.z]]
        .map(|z| lower([h.lo.x, h.hi.x], z, HALL_HIGH_M))
        .into();
    low.extend(
        [[h.lo.x, 37.7], [38.7, 41.3], [42.3, h.hi.x]]
            .map(|x| lower(x, [h.lo.z, h.hi.z], HALL_HIGH_M)),
    );
    low.push(hall_door());
    low.extend(annexes().into_iter().flatten());
    let mut low: Vec<_> = low.iter().map(cut_out).collect();
    low.push([
        Vec3::new(37.4, LOWER_M - SUNK_M, 0.15),
        Vec3::new(42.6, LOWER_M + 0.1, 2.35),
    ]);
    low.push(NICHE);
    let block = [
        Vec3::new(33.8, LOWER_M - 1., -6.65),
        Vec3::new(48.8, LOWER_M + HALL_HIGH_M + 0.5, 9.15),
    ];
    hew(s, block, &low);
    // Two low steps down to where the coffin stood, at each end.
    for (x, step) in [(37.4, 0.3), (42.3, 0.3)] {
        s.block(
            STEP,
            [x + 0.5 * step, 1.25, step, 1.2],
            LOWER_M - SUNK_M,
            LOWER_M - 0.5 * SUNK_M,
        );
    }
}

/// The bench for offerings along two walls of the antechamber.
const BENCH: [f32; 2] = [0.5, 0.95];

fn bench(s: &mut Site) {
    let [deep, high] = BENCH;
    let a = antechamber();
    let y = [UPPER_M, UPPER_M + high];
    let west = [
        Vec3::new(a.lo.x, y[0], a.lo.z),
        Vec3::new(a.hi.x, y[1], a.lo.z + deep),
    ];
    let north = [
        Vec3::new(a.hi.x - deep, y[0], a.lo.z + deep),
        Vec3::new(a.hi.x, y[1], 0.55),
    ];
    for [lo, hi] in [west, north] {
        super::super::super::interiors::solid_box(&mut s.0.m, PLASTER, lo, hi);
    }
}

/// Which side of each room every picture is on.
fn murals(s: &mut Site, age: Age) {
    let mut put = |picture: &'static str, side: Side, holes: &[[f32; 4]], share: f32| {
        s.0.m.hang(side.painted(picture, [0., 1.], holes));
        // By the salt: least in the side room, most in the burial hall.
        if age != Age::New && share > 0. {
            let seed = picture
                .bytes()
                .fold(7, |h: u32, b| h.wrapping_mul(31) + u32::from(b));
            side.worn(s, seed, share, holes);
        }
    };
    upper_murals(&mut put);
    lower_murals(&mut put);
    let twice = |picture, sides: [Side; 2]| {
        let [a, b] = sides.map(|side| side.painted(picture, [0., 1.], &[]));
        a.with(b)
    };
    let (n, e) = (Vec3::X, Vec3::Z);
    let up = |x: f32, high: f32, z: f32| [x, UPPER_M + high, z];
    let low = |x: f32, high: f32, z: f32| [x, LOWER_M + high, z];
    s.0.m.hang(twice(
        "nefertari-maat",
        [
            Side::new(up(23.65, 0., 5.1), e, [1., DOOR_M]),
            Side::new(up(22.45, 0., 6.1), -e, [1., DOOR_M]),
        ],
    ));
    s.0.m.hang(twice(
        "nefertari-bench",
        [
            Side::new(up(20.3, 0., -2.5), n, [4.5, BENCH[1]]),
            Side::new(up(24.8, 0., -2.5), e, [3.05, BENCH[1]]),
        ],
    ));
    // The cobras on the jambs of the doors.
    let mut jambs = Vec::new();
    for h in [first_door(), second_door(), hall_door()] {
        jambs.push(Side::new([h.lo.x, h.lo.y, h.lo.z], n, [1., DOOR_M]));
        jambs.push(Side::new([h.hi.x, h.lo.y, h.hi.z], -n, [1., DOOR_M]));
    }
    for [door, _] in &annexes()[..2] {
        jambs.push(Side::new(
            [door.lo.x, door.lo.y, door.hi.z],
            -e,
            [1., DOOR_M],
        ));
        jambs.push(Side::new(
            [door.hi.x, door.lo.y, door.lo.z],
            e,
            [1., DOOR_M],
        ));
    }
    let all = |picture, sides: Vec<Side>| {
        let sheets = sides
            .into_iter()
            .map(|side| side.painted(picture, [0., 1.], &[]));
        sheets.reduce(Painting::with).expect("a side")
    };
    s.0.m.hang(all("nefertari-cobra", jambs));
    // The vultures over the doors, each as wide as its door.
    let over = |foot: [f32; 3], right: Vec3, wide: f32| Side::new(foot, right, [wide, 0.5 * wide]);
    s.0.m.hang(all(
        "nefertari-vulture",
        vec![
            over(up(20.3, DOOR_M + 0.1, 0.65), -e, 1.3),
            over(up(25.3, DOOR_M + 0.1, 0.7), e, 1.25),
            over(up(23.65, DOOR_M + 0.1, 5.1), -n, 1.2),
            over(low(34.8, DOOR_M + 0.1, 1.9), -e, 1.3),
            over(low(45.2, DOOR_M + 0.1, 0.65), e, 1.2),
        ],
    ));
    s.0.m.hang(pillar_faces());
    let mut starry = vec![antechamber(), side_room(), descent(), hall()];
    starry.push(recess()[1]);
    starry.extend(annexes().map(|[_, room]| room));
    if let Some(sky) = starred("nefertari-stars", 1.2, &starry) {
        s.0.m.hang(sky);
    }
}

/// Hangs a picture on a side but for its holes, with a share of it worn away since.
type Put<'a> = &'a mut dyn FnMut(&'static str, Side, &[[f32; 4]], f32);

fn upper_murals(put: Put) {
    let (n, e) = (Vec3::X, Vec3::Z);
    let up = |x: f32, high: f32, z: f32| [x, UPPER_M + high, z];
    let h = UPPER_HIGH_M;
    let ledge = BENCH[1];
    let above = h - ledge;
    // The antechamber: south, west, north and east.
    put(
        "nefertari-senet",
        Side::new(up(20.3, 0., -0.65), -e, [2.35, h]),
        &[],
        0.3,
    );
    put(
        "nefertari-osiris-kiosk",
        Side::new(up(20.3, 0., 2.2), -e, [1.55, h]),
        &[],
        0.4,
    );
    put(
        "nefertari-mummy",
        Side::new(up(20.3, ledge, -3.), n, [5., above]),
        &[],
        0.5,
    );
    put(
        "nefertari-cow",
        Side::new(up(25.3, ledge, -3.), e, [3.7, above]),
        &[],
        0.45,
    );
    put(
        "nefertari-osiris",
        Side::new(up(25.3, 0., 2.2), -n, [1.3, h]),
        &[],
        0.3,
    );
    put(
        "nefertari-anubis",
        Side::new(up(22.1, 0., 2.2), -n, [1.8, h]),
        &[],
        0.3,
    );
    // The recess and its goddesses.
    put(
        "nefertari-serket",
        Side::new(up(24.0, 0., 2.2), e, [1., 2.4]),
        &[],
        0.2,
    );
    put(
        "nefertari-neith",
        Side::new(up(22.1, 0., 3.2), -e, [1., 2.4]),
        &[],
        0.2,
    );
    put(
        "nefertari-khepri",
        Side::new(up(24.3, 0., 3.2), e, [1.9, h]),
        &[],
        0.2,
    );
    put(
        "nefertari-horakhty",
        Side::new(up(21.8, 0., 5.1), -e, [1.9, h]),
        &[],
        0.2,
    );
    // The side room.
    put(
        "nefertari-ptah",
        Side::new(up(20.3, 0., 6.1), n, [2.15, h]),
        &[],
        0.15,
    );
    put(
        "nefertari-ram",
        Side::new(up(23.65, 0., 6.1), n, [1.65, h]),
        &[],
        0.2,
    );
    put(
        "nefertari-thoth",
        Side::new(up(25.3, 0., 6.1), e, [3., h]),
        &[],
        0.2,
    );
    put(
        "nefertari-atum",
        Side::new(up(25.3, 0., 9.1), -n, [5., h]),
        &[],
        0.2,
    );
    put(
        "nefertari-cows",
        Side::new(up(20.3, 0., 9.1), -e, [3., h]),
        &[],
        0.25,
    );
    // The way down.
    let way = descent();
    let size = [7.5, HALL_HIGH_M];
    let west = Side::new(up(way.lo.x, 0., way.lo.z), n, size).falling(way.fall);
    let east = Side::new([way.hi.x, way.floor(way.hi.x), way.hi.z], -n, size).falling(-way.fall);
    put("nefertari-stair-left", west, &[], 0.25);
    put("nefertari-stair-right", east, &[], 0.25);
}

fn lower_murals(put: Put) {
    let (n, e) = (Vec3::X, Vec3::Z);
    let low = |x: f32, high: f32, z: f32| [x, LOWER_M + high, z];
    let h = HALL_HIGH_M;
    let b = hall();
    let (x0, x1, z0, z1) = (b.lo.x, b.hi.x, b.lo.z, b.hi.z);
    let [west, east, north] = annexes().map(|[door, _]| door);
    let niche = [NICHE[0].x - x0, NICHE[1].x - x0, 0.8, 1.5];
    let doorway = [west.lo.x - x0, west.hi.x - x0, 0., DOOR_M];
    put(
        "nefertari-gates",
        Side::new(low(x0, 0., z0), n, [10.4, h]),
        &[doorway, niche],
        0.75,
    );
    let doorway = [x1 - east.hi.x, x1 - east.lo.x, 0., DOOR_M];
    put(
        "nefertari-portals",
        Side::new(low(x1, 0., z1), -n, [10.4, h]),
        &[doorway],
        0.75,
    );
    put(
        "nefertari-first-portal",
        Side::new(low(x0, 0., z1), -e, [3.45, h]),
        &[],
        0.5,
    );
    put(
        "nefertari-gate-five",
        Side::new(low(x0, 0., 0.6), -e, [3.45, h]),
        &[],
        0.5,
    );
    put(
        "nefertari-hathor",
        Side::new(low(x1, 0., z0), e, [3.5, h]),
        &[],
        0.6,
    );
    put(
        "nefertari-throne",
        Side::new(low(x1, 0., north.hi.z), e, [3.5, h]),
        &[],
        0.6,
    );
    let jars = Side::new([NICHE[0].x, NICHE[0].y, NICHE[0].z], n, [1., 0.7]);
    put("nefertari-jars", jars, &[], 0.);
    // The small rooms.
    let [[_, w], [_, o], _] = annexes();
    let wide = [2.3, SMALL_M];
    put(
        "nefertari-abydos",
        Side::new(low(w.lo.x, 0., w.lo.z), n, wide),
        &[],
        0.4,
    );
    put(
        "nefertari-sons",
        Side::new(low(w.hi.x, 0., w.lo.z), e, wide),
        &[],
        0.5,
    );
    put(
        "nefertari-wings",
        Side::new(low(o.hi.x, 0., o.hi.z), -n, wide),
        &[],
        0.4,
    );
    put(
        "nefertari-praise",
        Side::new(low(o.hi.x, 0., o.lo.z), e, wide),
        &[],
        0.5,
    );
}

/// The sixteen faces of the pillars, from the eight that are drawn: the two priests look to the way
/// in, Osiris stands between the pillars, his backbone looks on the coffin, and the queen meets the
/// gods on the sides toward the walls.
fn pillar_faces() -> Painting {
    let mut faces = Vec::new();
    for (i, [lo, hi]) in pillars().enumerate() {
        let (first, west) = (i < 2, i % 2 == 0);
        let foot = |x: f32, z: f32| [x, LOWER_M, z];
        let size = [1., HALL_HIGH_M];
        let south = Side::new(foot(lo.x, lo.y), Vec3::Z, size);
        let north = Side::new(foot(hi.x, hi.y), Vec3::NEG_Z, size);
        let left = Side::new(foot(hi.x, lo.y), Vec3::NEG_X, size);
        let right = Side::new(foot(lo.x, hi.y), Vec3::X, size);
        let priest = if west { 2 } else { 3 };
        let (coffin, wall) = if west { (right, left) } else { (left, right) };
        let shown = [
            (south, if first { priest } else { 0 }),
            (north, if first { 0 } else { 5 }),
            (coffin, 1),
            (wall, [4, 6, 7, 4][i]),
        ];
        for (side, k) in shown {
            let across = [k as f32 / 8., (k + 1) as f32 / 8.];
            faces.push(side.painted("nefertari-pillars", across, &[]));
        }
    }
    faces
        .into_iter()
        .reduce(Painting::with)
        .expect("four pillars")
}

/// What stands before the door: spoil and masons' baskets while the tomb is new, Schiaparelli's
/// heaps, and today's roof over the way in.
fn outside(s: &mut Site, age: Age) {
    let heap = |s: &mut Site, x: f32, z: f32, r: f32| {
        // Baskets of chips, each tipped a little beside the last.
        s.with_finish(Finish::Plaster, |s| {
            for (dx, dz, share) in [(0., 0., 1.), (0.62, 0.3, 0.62), (-0.35, 0.66, 0.5)] {
                let size = share * r;
                s.roundel(
                    CHIPS,
                    [x + dx * r, z + dz * r],
                    &[
                        (size, 0.),
                        (0.45 * size, FLOOR_M + 0.36 * size),
                        (0., FLOOR_M + 0.55 * size),
                    ],
                );
            }
        });
    };
    match age {
        Age::New => {
            heap(s, -5.4, 3.4, 1.4);
            heap(s, -3.2, 4.1, 1.0);
        }
        Age::Found => {
            heap(s, -5.6, -3.2, 1.7);
            heap(s, -2.6, -4.0, 1.2);
            heap(s, -5.8, 3.6, 1.5);
        }
        Age::Shown => {
            s.with_finish(Finish::Timber, |s| {
                for z in [-2., 2.] {
                    s.block(ROOF, [4.6, z, 0.16, 0.16], FLOOR_M - 0.1, 3.35);
                }
                s.block(ROOF, [6.2, 0., 3.8, 4.6], 3.35, 3.5);
            });
        }
    }
}

/// The coffin and the queen's goods; the coffin's broken lid; and the boards that visitors walk on.
fn furnish(s: &mut Site, age: Age) {
    let bed = LOWER_M - SUNK_M;
    let mid = Vec2::new(40., 1.25);
    match age {
        Age::New => {
            s.block(GRANITE, [mid.x, mid.y, 2.7, 1.5], bed, bed + 1.25);
            s.block(GOLD, [mid.x, mid.y, 2.74, 1.54], bed + 0.85, bed + 0.95);
            s.taper(
                GRANITE,
                [mid.x, mid.y, 2.8, 1.6],
                bed + 1.25,
                bed + 1.7,
                [2.5, 0.9],
            );
            goods(s);
        }
        Age::Found => {
            // Of the coffin, pieces of the lid were left.
            for (x, z, l, w, h) in [
                (39.2, 0.8, 1.1, 0.7, 0.3),
                (40.4, 1.5, 0.8, 0.9, 0.26),
                (41.3, 0.9, 0.5, 0.5, 0.2),
            ] {
                s.block(GRANITE, [x, z, l, w], bed, bed + h);
            }
            for (x, z) in [(35.6, -2.1), (44.4, 4.7), (47.7, 2.5)] {
                s.block(LOST, [x, z, 0.7, 0.5], LOWER_M, LOWER_M + 0.12);
            }
        }
        Age::Shown => {
            let walk = |s: &mut Site, x: [f32; 2], z: [f32; 2], floor: f32| {
                let plan = [
                    0.5 * (x[0] + x[1]),
                    0.5 * (z[0] + z[1]),
                    x[1] - x[0],
                    z[1] - z[0],
                ];
                s.block(BOARDS, plan, floor, floor + 0.08);
            };
            walk(s, [20.3, 24.7], [-1.9, 1.95], UPPER_M);
            walk(s, [22.2, 23.9], [1.95, 6.1], UPPER_M);
            walk(s, [21.2, 24.4], [6.1, 8.2], UPPER_M);
            walk(s, [34.8, 37.2], [-1.6, 4.1], LOWER_M);
        }
    }
}

/// Chests, jars and boxes along the walls, as such burials had them.
fn goods(s: &mut Site) {
    for (x, z, l, w, h, colour) in [
        (44.6, -2.2, 0.7, 1.0, 0.6, LINEN),
        (44.6, 4.6, 0.7, 1.1, 0.7, GOLD),
        (36.1, 8.3, 1.0, 0.5, 0.5, LINEN),
        (47.9, 0.1, 0.6, 1.0, 0.6, GOLD),
        (47.9, 1.5, 0.6, 0.9, 0.4, LINEN),
    ] {
        s.block(colour, [x, z, l, w], LOWER_M, LOWER_M + h);
        s.block(
            DOOR_WOOD,
            [x, z, l + 0.06, w + 0.06],
            LOWER_M + h,
            LOWER_M + h + 0.06,
        );
    }
    for (x, z) in [
        (35.6, -5.9),
        (36.0, -5.8),
        (36.5, -5.9),
        (47.8, 2.5),
        (47.5, 2.8),
    ] {
        s.roundel(
            CLAY,
            [x, z],
            &[
                (0.06, LOWER_M),
                (0.17, LOWER_M + 0.3),
                (0.15, LOWER_M + 0.46),
                (0.07, LOWER_M + 0.56),
                (0.1, LOWER_M + 0.64),
                (0., LOWER_M + 0.64),
            ],
        );
    }
}

/// Where the lamps stand: bowls of oil on papyrus columns, and today electric light.
fn lamps(s: &mut Site, age: Age) {
    let [_, recess, _] = recess();
    let [[_, west], [_, east], [_, north]] = annexes();
    let (light, much) = match age {
        Age::New => (OIL, 1.5),
        Age::Found => (OIL, 1.1),
        Age::Shown => (ELECTRIC, 1.5),
    };
    let places = [
        (steps(), [13.2, 1.7, 0.], 3.2),
        (steps(), [17.4, 1.7, 0.], 3.2),
        (antechamber(), [21.6, 1.75, 1.2], 3.4),
        (antechamber(), [23.4, 1.75, -1.2], 3.4),
        (recess, [23.05, 1.8, 4.3], 2.4),
        (side_room(), [22.8, 1.75, 7.7], 3.6),
        (descent(), [28.2, 1.9, 1.3], 3.2),
        (descent(), [31.8, 1.9, 1.3], 3.2),
        (hall(), [36.2, 1.9, -1.8], 3.6),
        (hall(), [36.2, 1.9, 4.3], 3.6),
        (hall(), [43.8, 1.9, -1.8], 3.6),
        (hall(), [43.8, 1.9, 4.3], 3.6),
        (hall(), [40., 2.2, 1.25], 3.2),
        (west, [36.5, 1.5, -5.], 2.2),
        (east, [36.5, 1.5, 7.5], 2.2),
        (north, [47.2, 1.5, 1.25], 2.4),
    ];
    for (hall, at, reach) in places {
        lamp(s, &hall, light * much, at, reach);
    }
}

#[cfg(test)]
#[path = "nefertari_tests.rs"]
mod tests;
