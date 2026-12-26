//! The Khewra Salt Mine in the Salt Range of Punjab: the level tunnel that H. Warth had driven in
//! 1872, 5 m high and 7 m wide, with its narrow rails, and the chambers behind it, each as wide as
//! the pillars of salt left standing between them.
//!
//! The tunnel comes to Chandni Chowk, a crossing with a mosque of salt bricks on one side and, on
//! the other, Sheesh Mahal, a chamber of pale pink salt with a pond. Past them a bridge of salt
//! with no pillars (Pul-Saraat) crosses a brine pond, and a gallery comes out high up in the wall
//! of the Assembly Hall, 75 m from floor to roof.
//!
//! Local `+x` points into the hill. The tunnel falls here, as the hill climbs less over it than
//! the true ridge does, and the way between the chambers is straightened.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::block;
use super::mining::{FRONT_X, GAUGE_M, START_X, Yard, crystal, hang, in_water, porch, rails, shut};
use super::*;

pub(super) const ID: &str = "khewra-salt-mine";

/// Where the tunnel ends in Chandni Chowk.
const END_X: f32 = 170.0;
/// The tunnel's half width and height, and the floor at its mouth and in the mine.
const HALF_M: f32 = 3.5;
const HEIGHT_M: f32 = 5.0;
const FLOOR_M: f32 = kit::FLOOR_Y;
const LEVEL_M: f32 = -12.0;
/// The brine of both ponds.
const WATER_M: f32 = LEVEL_M - 2.0;
/// The rooms along the tunnel: their middles, half their width and their depth and height. The
/// pillars between them are as wide as they are.
const ROOMS: [f32; 3] = [98.0, 126.0, 154.0];
const ROOM_HALF_M: f32 = 7.0;
const ROOM_END_M: f32 = 21.0;
const ROOM_HEIGHT_M: f32 = 7.5;
/// The bridge's ends, half its width, and how thick it is at its middle and its ends.
const BRIDGE_X: [f32; 2] = [218.5, 263.5];
const BRIDGE_HALF_M: f32 = 1.5;
const BRIDGE_M: [f32; 2] = [0.6, 2.4];
/// The Assembly Hall's floor and height.
const DEEP_M: f32 = -66.0;
const ASSEMBLY_M: f32 = 75.0;
/// How far the balcony stands out into it, and half its width.
const BALCONY_M: f32 = 7.0;
const BALCONY_HALF_M: f32 = 6.0;

/// The rock: red marl through pink salt to near white.
const SALT: [Colour; 4] = [
    [126, 62, 52],
    [168, 92, 76],
    [198, 128, 108],
    [224, 176, 158],
];
/// The clear pink salt of Sheesh Mahal.
const ROSE: [Colour; 4] = [
    [206, 134, 124],
    [222, 158, 146],
    [234, 182, 170],
    [242, 208, 198],
];
const TRODDEN: Colour = [134, 98, 84];
/// The bricks of salt, from red to white.
const BRICKS: [Colour; 4] = [
    [178, 84, 62],
    [214, 132, 100],
    [230, 172, 148],
    [240, 216, 202],
];
const CLEAR: Colour = [246, 220, 212];
const SANDSTONE: Colour = [176, 128, 98];
const LIMED: Colour = [222, 212, 196];
const YARD: Colour = [158, 138, 114];
/// The scree banked over the tunnel until the hill closes on it.
const SCREE: Colour = [136, 104, 78];
const PLANK: Colour = [96, 70, 48];
const ENGINE: Colour = [186, 60, 44];
const COACH: Colour = [52, 104, 138];
const TUB: Colour = [92, 80, 70];
const WHEEL: Colour = [54, 52, 52];

/// How much brighter the mine's lamps burn than a building's.
const SHINE: f32 = 2.2;
const LAMPLIGHT: Vec3 = Vec3::new(1.0, 0.80, 0.55);
const PALE: Vec3 = Vec3::new(1.0, 0.90, 0.82);
const AMBER: Vec3 = Vec3::new(1.0, 0.56, 0.20);
const PINK: Vec3 = Vec3::new(1.0, 0.42, 0.50);
const GREEN: Vec3 = Vec3::new(0.24, 0.90, 0.42);
const BLUE: Vec3 = Vec3::new(0.24, 0.46, 1.0);

/// How far the mine has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 1872: Warth's tunnel, and the chambers dug from it.
    Works,
    /// About 1970: the miners' mosque.
    Mosque,
    /// 2004: Sheesh Mahal and coloured lights, for visitors.
    Show,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "works" => Self::Works,
            "mosque" => Self::Mosque,
            "show" => Self::Show,
            _ => return None,
        })
    }
}

fn tunnel() -> Hall {
    Hall {
        fall: (FLOOR_M - LEVEL_M) / (END_X - START_X),
        ..Hall::level([START_X, END_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

/// The rooms on both sides of the tunnel, whose floors fall with it.
fn rooms() -> impl Iterator<Item = Hall> {
    let bore = tunnel();
    ROOMS.into_iter().flat_map(move |x| {
        [[-ROOM_END_M, 1.0 - HALF_M], [HALF_M - 1.0, ROOM_END_M]].map(|z| {
            let x = [x - ROOM_HALF_M, x + ROOM_HALF_M];
            Hall {
                fall: bore.fall,
                ..Hall::level(x, z, bore.floor(x[0]), ROOM_HEIGHT_M)
            }
        })
    })
}

/// The crossing under the tunnel's end.
fn chowk() -> Hall {
    Hall::level([168.0, 194.0], [-13.0, 13.0], LEVEL_M, 12.0)
}

fn mosque_hall() -> Hall {
    Hall::level([168.0, 194.0], [-44.0, -12.0], LEVEL_M, 11.0)
}

fn sheesh_mahal() -> Hall {
    Hall::level([171.0, 191.0], [12.0, 30.0], LEVEL_M, 9.0)
}

/// Sheesh Mahal's pond, so still that it shows the roof.
fn pond() -> Hall {
    Hall {
        roof: Roof::Mirrored,
        ..Hall::level([171.0, 191.0], [29.0, 45.0], WATER_M, 9.0)
    }
}

fn link() -> Hall {
    Hall::level([193.0, 221.0], [-3.0, 3.0], LEVEL_M, HEIGHT_M)
}

/// The brine that the bridge crosses.
fn saraat() -> Hall {
    Hall {
        roof: Roof::Mirrored,
        ..Hall::level([220.0, 262.0], [-17.0, 17.0], WATER_M, 13.0)
    }
}

fn gallery() -> Hall {
    Hall::level([261.0, 301.0], [-3.0, 3.0], LEVEL_M, HEIGHT_M)
}

fn assembly() -> Hall {
    Hall::level([300.0, 340.0], [-20.0, 20.0], DEEP_M, ASSEMBLY_M)
}

fn mine(age: Age) -> Mine {
    let mut halls = vec![tunnel()];
    halls.extend(rooms());
    halls.extend([chowk(), link(), saraat(), gallery(), assembly()]);
    if age >= Age::Mosque {
        halls.push(mosque_hall());
    }
    if age >= Age::Show {
        halls.extend([sheesh_mahal(), pond()]);
    }
    Mine {
        halls,
        porch: porch(&tunnel()),
        sky: f32::INFINITY,
    }
}

/// Where the tunnel comes out of the hill.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, tunnel().floor(x), 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(70.0)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    portal(s, age);
    if !s.full() {
        shut(s, WHEEL, &tunnel());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(PLANK, false, &gate, [FRONT_X + 0.4, 1.0], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine(age);
    let paint = Paint {
        tone,
        bed,
        ends: [-0.34, 0.12, 0.48],
        water: Some(WATER_M),
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    way(s);
    diggings(s, age);
    bridge(s);
    balcony(s);
    if age >= Age::Mosque {
        mosque(s);
    }
    if age >= Age::Show {
        minaret_of_salt(s);
        crystals(s);
    }
    lamps(s, age);
    Some(())
}

/// The pond over whose bed, or whose picture, `p` lies.
fn over_water(p: Vec3) -> bool {
    [pond(), saraat()].iter().any(|h| {
        let (lo, hi) = (h.lo - 0.9, h.hi + 0.9);
        p.x > lo.x && p.x < hi.x && p.z > lo.z && p.z < hi.z
    })
}

/// The rock's look at `p`, facing `n`, or its picture's in a pond.
fn tone(p: Vec3, n: Vec3) -> Tone {
    let depth = WATER_M - p.y;
    if depth > 0.01 && over_water(p) {
        return match rock(p.with_y(WATER_M + depth), n) {
            Tone::Plain(colour) => Tone::Plain(in_water(colour)),
            Tone::Beds(colours) => Tone::Beds(colours.map(in_water)),
        };
    }
    rock(p, n)
}

fn rock(p: Vec3, n: Vec3) -> Tone {
    let hall = sheesh_mahal();
    let clear = p.z > hall.lo.z + 1.0 && p.x > hall.lo.x - 1.0 && p.x < hall.hi.x + 1.0;
    if n.y > 0.8 {
        Tone::Plain(TRODDEN)
    } else if clear {
        Tone::Beds(ROSE)
    } else {
        Tone::Beds(SALT)
    }
}

/// Which bed of the salt `p` lies in: they dip into the hill.
fn bed(mut p: Vec3) -> f32 {
    if over_water(p) {
        p.y = WATER_M + (p.y - WATER_M).abs();
    }
    let bend = 1.4 * noise(p * Vec3::new(0.06, 0.1, 0.06));
    noise(Vec3::new(
        p.x * 0.03,
        p.y * 0.42 + p.x * 0.09 + bend,
        p.z * 0.05,
    ))
}

/// The yard cut into the foot of the hill, the stone portal, and the train.
fn portal(s: &mut Site, age: Age) {
    let yard = Yard {
        stone: SANDSTONE,
        paved: YARD,
        trodden: TRODDEN,
        bank: SCREE,
        bore: tunnel(),
        head: 8.4,
        hill: [5.0, 0.07],
        far: 48.0,
        walls: [1.6, 0.85, 6.6],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    // A limewashed band and coping over the gate, and battlements like a fort's.
    let x = FRONT_X - 0.15;
    s.block(LIMED, [x, 0., 0.4, 11.], top + 0.5, top + 1.7);
    s.block(LIMED, [19.4, 0., 3.4, 18.6], 8.4, 8.7);
    for i in 0..7 {
        let z = -8.1 + 2.7 * i as f32;
        s.block(LIMED, [18.6, z, 0.9, 1.3], 8.7, 9.6);
    }
    for side in [-1., 1.] {
        s.block(LIMED, [x, side * 4.1, 0.4, 0.7], FLOOR_M - 0.6, top + 0.5);
    }
    let siding = 6.5;
    rails(s, [-21.5, 17.], siding, |_| FLOOR_M);
    train(s, siding, age);
}

/// The little train in the yard: tubs of salt, or the electric train that takes visitors in.
fn train(s: &mut Site, z: f32, age: Age) {
    let y = FLOOR_M + 0.14;
    let wheels = |s: &mut Site, x: f32| {
        for (dx, side) in [(-0.7, -1.), (-0.7, 1.), (0.7, -1.), (0.7, 1.)] {
            let at = |out: f32| Vec3::new(x + dx, y + 0.18, z + side * (GAUGE_M + out));
            s.m.part(WHEEL).prism(at(-0.05), at(0.05), 0.18);
        }
    };
    if age < Age::Show {
        for i in 0..5 {
            let x = -14. + 2.6 * i as f32;
            wheels(s, x);
            s.taper(TUB, [x, z, 1.5, 0.8], y + 0.3, y + 1.15, [2.0, 1.15]);
            s.taper(SALT[3], [x, z, 1.8, 1.0], y + 1.1, y + 1.5, [0.9, 0.4]);
        }
        return;
    }
    let x = 5.;
    wheels(s, x);
    s.block(ENGINE, [x, z, 3.2, 1.2], y + 0.3, y + 1.1);
    s.block(ENGINE, [x - 0.7, z, 1.5, 1.2], y + 1.1, y + 1.35);
    s.block(LIMED, [x - 0.7, z, 1.8, 1.35], y + 1.95, y + 2.05);
    for (dx, side) in [(-1.35, -1.), (-1.35, 1.), (-0.05, -1.), (-0.05, 1.)] {
        s.block(
            ENGINE,
            [x + dx, z + side * 0.52, 0.12, 0.12],
            y + 1.3,
            y + 2.,
        );
    }
    for i in 0..4 {
        let x = 0.6 - 4.2 * i as f32;
        for dx in [-1., 1.] {
            wheels(s, x + dx);
        }
        s.block(COACH, [x, z, 3.8, 1.25], y + 0.3, y + 0.85);
        s.block(LIMED, [x, z, 3.9, 1.4], y + 1.95, y + 2.05);
        for k in 0..4 {
            let dx = -1.8 + 1.2 * k as f32;
            s.block(PLANK, [x + dx, z, 0.12, 1.1], y + 0.85, y + 1.35);
            for side in [-1., 1.] {
                s.block(
                    COACH,
                    [x + dx, z + side * 0.58, 0.09, 0.09],
                    y + 0.85,
                    y + 1.95,
                );
            }
        }
    }
}

/// The rails down the tunnel, and timber frames near its mouth.
fn way(s: &mut Site) {
    let bore = tunnel();
    let floor = |x: f32| {
        if x < START_X {
            FLOOR_M
        } else {
            bore.floor(x.min(END_X))
        }
    };
    rails(s, [-21.5, START_X], 0., floor);
    rails(s, [START_X, END_X], 0., floor);
    rails(s, [END_X, 217.], 0., floor);
    let (z, part) = (HALF_M - 0.05, s.m.part(PLANK));
    for i in 0..9 {
        let x = START_X + 2. + 4. * i as f32;
        let (foot, head) = (bore.floor(x), bore.floor(x) + HEIGHT_M - 0.2);
        for side in [-1., 1.] {
            let at = |y: f32| Vec3::new(x, y, side * z);
            part.prism(at(foot - 0.3), at(head), 0.17);
        }
        let at = |z: f32| Vec3::new(x, head, z);
        part.prism(at(-z - 0.2), at(z + 0.2), 0.19);
    }
}

/// Blocks of salt cut and stacked in the rooms, with a tub for them where men still work.
fn diggings(s: &mut Site, age: Age) {
    let bore = tunnel();
    for (i, room) in rooms().enumerate() {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let x0 = room.lo.x + 2.2;
        let part = s.m.part(BRICKS[1 + i % 3]);
        for k in 0..9 {
            let (col, row) = ((k % 5) as f32, (k / 5) as f32);
            let at = Vec3::new(
                x0 + 1.25 * col + 0.6 * row,
                bore.floor(x0 + 1.25 * col) + 0.45 + 0.9 * row,
                side * (17.6 + 0.3 * noise(Vec3::new(k as f32 * 3.7, i as f32 * 5.1, 0.5))),
            );
            let half = Vec3::new(0.58, 0.45, 0.8);
            block(part, at - half - Vec3::Y * 0.12, at + half);
        }
        s.m.collide(
            Vec3::new(x0 + 2.7, bore.floor(x0 + 2.7) + 0.9, side * 17.6),
            Vec3::new(7.2, 2.4, 2.2),
        );
        if age < Age::Show {
            let (x, z) = (room.lo.x + 10.5, side * 9.);
            let y = bore.floor(x);
            s.taper(TUB, [x, z, 1.5, 0.8], y + 0.2, y + 1.15, [2.0, 1.15]);
            s.taper(SALT[3], [x, z, 1.8, 1.0], y + 1.1, y + 1.5, [0.9, 0.4]);
        }
    }
}

/// Bricks of salt that fill the box from `lo` to `hi`, laid along its longer side, each of its own
/// red, pink or white.
fn bricks(s: &mut Site, lo: Vec3, hi: Vec3) {
    const LONG_M: f32 = 0.95;
    const COURSE_M: f32 = 0.42;
    let along_x = hi.x - lo.x > hi.z - lo.z;
    let span = if along_x { hi.x - lo.x } else { hi.z - lo.z };
    let rows = ((hi.y - lo.y) / COURSE_M).round().max(1.) as usize;
    let n = (span / LONG_M).round().max(1.) as usize;
    let mut laid: [Vec<[Vec3; 2]>; 4] = Default::default();
    for row in 0..rows {
        let y = [row, row + 1].map(|k| lo.y + (hi.y - lo.y) * k as f32 / rows as f32);
        // Every other course starts with half a brick.
        let shift = 0.5 * (row % 2) as f32;
        for k in 0..=n {
            let end = |k: f32| (k - shift).clamp(0., n as f32) * span / n as f32;
            let (a, b) = (end(k as f32), end(k as f32 + 1.));
            if b - a < 0.05 {
                continue;
            }
            let at = Vec3::new(lo.x + a * 1.7, y[0] * 2.3, lo.z + a * 1.3);
            let pick = ((noise(at) * 0.75 + 0.5) * 4.).clamp(0., 3.9) as usize;
            let (mut p, mut q) = (lo.with_y(y[0]), hi.with_y(y[1]));
            if along_x {
                (p.x, q.x) = (lo.x + a, lo.x + b);
            } else {
                (p.z, q.z) = (lo.z + a, lo.z + b);
            }
            laid[pick].push([p, q]);
        }
    }
    for (colour, all) in BRICKS.into_iter().zip(laid) {
        let part = s.m.part(colour);
        for [p, q] in all {
            block(part, p, q);
        }
    }
    s.m.collide(0.5 * (lo + hi), hi - lo);
}

/// The plan of the mosque's prayer hall `[x0, x1, z0, z1]`, its height, and the front of its court.
const PRAYER: [f32; 4] = [174.5, 187.5, -39.5, -31.0];
const PRAYER_M: f32 = 4.6;
const COURT_Z: f32 = -20.0;

/// The mosque of salt bricks: a court behind a low wall, a hall with three arches and three domes,
/// and a minaret at each corner.
fn mosque(s: &mut Site) {
    let f = LEVEL_M;
    let [x0, x1, z0, z1] = PRAYER;
    let mid = 0.5 * (x0 + x1);
    let (wall, top) = (0.5, f + PRAYER_M);
    let mut at = |x: [f32; 2], y: [f32; 2], z: [f32; 2]| {
        bricks(
            s,
            Vec3::new(x[0], f + y[0], z[0]),
            Vec3::new(x[1], f + y[1], z[1]),
        );
    };
    at([x0, x1], [-0.1, PRAYER_M], [z0, z0 + wall]);
    at([x0, x0 + wall], [-0.1, PRAYER_M], [z0 + wall, z1 - wall]);
    at([x1 - wall, x1], [-0.1, PRAYER_M], [z0 + wall, z1 - wall]);
    // The front: piers, the heads of the side doors, and a taller frame round the middle one.
    let front = [z1 - wall, z1];
    for side in [-1., 1.] {
        let mut pier = |a: f32, b: f32, y: [f32; 2]| {
            let (a, b) = (mid + side * a, mid + side * b);
            at([a.min(b), a.max(b)], y, front);
        };
        pier(1.7, 2.6, [-0.1, 5.6]);
        pier(2.6, 4.9, [2.9, PRAYER_M]);
        pier(4.9, 0.5 * (x1 - x0), [-0.1, PRAYER_M]);
    }
    at([mid - 1.7, mid + 1.7], [3.7, 5.6], front);
    // The low wall of the court, open before the door.
    for side in [-1., 1.] {
        let mut low = |a: f32, b: f32, z: [f32; 2]| {
            let (a, b) = (mid + side * a, mid + side * b);
            at([a.min(b), a.max(b)], [-0.1, 0.95], z);
        };
        low(2.2, 9.5, [COURT_Z - 0.4, COURT_Z]);
        low(9.1, 9.5, [z1, COURT_Z - 0.4]);
    }
    s.block(
        CLEAR,
        [mid, 0.5 * (z0 + z1), x1 - x0 + 0.3, z1 - z0 - 0.1],
        top,
        top + 0.25,
    );
    // The niche that shows the way to pray, and a carpet of paler bricks.
    s.block(CLEAR, [mid, z0 + wall + 0.1, 1.8, 0.3], f, f + 2.8);
    s.block(SALT[1], [mid, z0 + wall + 0.28, 1.1, 0.12], f, f + 2.3);
    s.block(
        BRICKS[2],
        [mid, 0.5 * (z0 + z1), 11.6, 7.2],
        f - 0.1,
        f + 0.08,
    );
    for (dx, r) in [(-4.2, 1.35), (0., 1.8), (4.2, 1.35)] {
        let y = top + 0.2;
        let dome = [
            (r, y),
            (1.06 * r, y + 0.4 * r),
            (0.92 * r, y + 0.85 * r),
            (0.5 * r, y + 1.25 * r),
            (0.08 * r, y + 1.5 * r),
            (0., y + 1.9 * r),
        ];
        s.turn(BRICKS[3], [mid + dx, 0.5 * (z0 + z1)], &dome);
    }
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        minaret(s, [x, z], f, 7.8);
    }
}

/// A round minaret of salt with two balconies.
fn minaret(s: &mut Site, at: [f32; 2], foot: f32, tall: f32) {
    let r = 0.075 * tall;
    let y = |t: f32| foot + t * tall;
    s.turn(BRICKS[1], at, &[(r, foot - 0.2), (0.85 * r, y(0.42))]);
    s.turn(BRICKS[3], at, &[(1.3 * r, y(0.42)), (1.3 * r, y(0.46))]);
    s.turn(BRICKS[2], at, &[(0.75 * r, y(0.46)), (0.62 * r, y(0.76))]);
    s.turn(BRICKS[3], at, &[(1.1 * r, y(0.76)), (1.1 * r, y(0.79))]);
    let cap = [
        (0.55 * r, y(0.79)),
        (0.65 * r, y(0.87)),
        (0.35 * r, y(0.94)),
        (0., y(1.)),
    ];
    s.turn(BRICKS[0], at, &cap);
}

/// The Minar-e-Pakistan in salt, in the crossing: petals round the foot of a fluted tower.
fn minaret_of_salt(s: &mut Site) {
    let (at, f) = ([188.5, -8.5], LEVEL_M);
    for (r, y, colour) in [
        (2.4, 0.3, BRICKS[0]),
        (1.9, 0.6, BRICKS[1]),
        (1.4, 0.9, BRICKS[3]),
    ] {
        s.turn(colour, at, &[(r, f - 0.2), (r, f + y)]);
    }
    let c = Vec2::from(at);
    for i in 0..8 {
        let d = radial(i, 8);
        let foot = point(c + 0.75 * d, f + 0.8);
        s.rod(BRICKS[2], foot, point(c + 1.25 * d, f + 2.1), 0.14);
    }
    let tower = [
        (0.62, f + 0.8),
        (0.42, f + 2.2),
        (0.36, f + 5.2),
        (0.5, f + 5.3),
        (0.5, f + 5.5),
        (0.3, f + 5.6),
        (0., f + 6.4),
    ];
    s.turn(BRICKS[3], at, &tower);
}

/// Clusters of clear crystals on the walls of Sheesh Mahal and round its pond.
fn crystals(s: &mut Site) {
    let hall = sheesh_mahal();
    let water = pond();
    let part = s.m.part(CLEAR);
    for i in 0..44 {
        let t = i as f32;
        let side = if i % 2 == 0 { -1. } else { 1. };
        let z = hall.lo.z + 1.5 + 30. * (t / 44.);
        let up = 0.8 + 6.4 * (0.5 + 0.5 * noise(Vec3::new(t * 1.9, 3.3, 7.1)));
        let wall = 0.5 * (hall.lo.x + hall.hi.x) + side * (0.5 * (hall.hi.x - hall.lo.x) - 0.1);
        for k in 0..4 {
            let off = Vec3::new(0., 0.34 * (k % 2) as f32, 0.3 * k as f32 - 0.45);
            let tall = 0.32 + 0.13 * ((i + k) % 3) as f32;
            crystal(part, Vec3::new(wall, LEVEL_M + up, z) + off, tall);
        }
    }
    // The kerb of the pond, with a rail of crystals.
    let kerb = [181., water.lo.z + 0.8, 20.6, 0.4];
    s.block(BRICKS[3], kerb, WATER_M, LEVEL_M + 0.3);
    let part = s.m.part(CLEAR);
    for i in 0..19 {
        let at = Vec3::new(172. + i as f32, LEVEL_M + 0.62, kerb[1]);
        crystal(part, at, 0.36);
    }
}

/// The height (m) of the underside of the bridge at `x`.
fn soffit(x: f32) -> f32 {
    let [a, b] = BRIDGE_X;
    let t = (2. * (x - a) / (b - a) - 1.).abs();
    LEVEL_M - (BRIDGE_M[0] + (BRIDGE_M[1] - BRIDGE_M[0]) * t * t)
}

/// Pul-Saraat, the bridge of salt with no pillars, and its picture in the brine.
fn bridge(s: &mut Site) {
    let [a, b] = BRIDGE_X;
    let n = 30;
    let run = (b - a) / n as f32;
    let parapet = LEVEL_M + 0.85;
    for i in 0..n {
        let x = a + run * (i as f32 + 0.5);
        let under = soffit(x).max(WATER_M);
        let colour = BRICKS[1 + i % 2];
        s.block(colour, [x, 0., run, 2. * BRIDGE_HALF_M], under, LEVEL_M);
        for side in [-1., 1.] {
            let z = side * (BRIDGE_HALF_M - 0.15);
            s.block(BRICKS[(i + 2) % 4], [x, z, run, 0.3], LEVEL_M, parapet);
        }
        // What the brine shows: the bridge upside down.
        let mirror = |y: f32| 2. * WATER_M - y;
        block(
            s.m.part(in_water(colour)),
            Vec3::new(x - 0.5 * run, mirror(parapet), -BRIDGE_HALF_M),
            Vec3::new(x + 0.5 * run, mirror(under), BRIDGE_HALF_M),
        );
    }
}

/// The corners of the stairs that lead round the walls of the Assembly Hall, from the balcony
/// down to its floor, and how far each lies along them.
fn descent() -> Vec<(Vec2, f32)> {
    let hall = assembly();
    let (x0, x1) = (hall.lo.x + 1.2, hall.hi.x - 1.2);
    let z = hall.hi.z - 1.2;
    let corners = [
        Vec2::new(x0, BALCONY_HALF_M),
        Vec2::new(x0, z),
        Vec2::new(x1, z),
        Vec2::new(x1, -z),
        Vec2::new(x0, -z),
        Vec2::new(x0, -BALCONY_HALF_M),
    ];
    let mut along = 0.;
    let mut last = corners[0];
    corners
        .into_iter()
        .map(|c| {
            along += c.distance(last);
            last = c;
            (c, along)
        })
        .collect()
}

/// The balcony where the gallery comes out into the Assembly Hall, and the long stairs from it.
fn balcony(s: &mut Site) {
    let hall = assembly();
    let x0 = hall.lo.x - 0.4;
    let x1 = hall.lo.x + BALCONY_M;
    let mid = 0.5 * (x0 + x1);
    let half = BALCONY_HALF_M;
    s.block(
        BRICKS[2],
        [mid, 0., x1 - x0, 2. * half],
        LEVEL_M - 0.7,
        LEVEL_M,
    );
    s.block(
        BRICKS[3],
        [x1 - 0.2, 0., 0.4, 2. * half],
        LEVEL_M,
        LEVEL_M + 0.95,
    );
    for side in [-1., 1.] {
        let from = hall.lo.x + 2.6;
        let rail = [0.5 * (from + x1), side * (half - 0.2), x1 - from, 0.4];
        s.block(BRICKS[3], rail, LEVEL_M, LEVEL_M + 0.95);
        // The struts under it.
        let foot = Vec3::new(hall.lo.x - 0.3, LEVEL_M - 6.5, side * 3.5);
        s.rod(
            PLANK,
            foot,
            Vec3::new(x1 - 1., LEVEL_M - 0.6, side * 3.5),
            0.25,
        );
    }
    let way = descent();
    let length = way.last().expect("corners").1;
    let fall = LEVEL_M - DEEP_M;
    let steps = 118;
    for i in 0..steps {
        let t = [i, i + 1].map(|i| length * i as f32 / steps as f32);
        let on = |t: f32| {
            let k = way
                .windows(2)
                .position(|w| t <= w[1].1)
                .unwrap_or(way.len() - 2);
            let (a, b) = (way[k], way[k + 1]);
            a.0.lerp(b.0, ((t - a.1) / (b.1 - a.1)).clamp(0., 1.))
        };
        let (a, b) = (on(t[0]), on(t[1]));
        let head = LEVEL_M - fall * (i as f32 + 0.6) / steps as f32;
        // A step reaches across the stairs, and round the corner it turns.
        let turns = (b - a).abs().min_element() > 1e-3;
        let across = if (b - a).x.abs() > (b - a).y.abs() {
            Vec2::Y
        } else {
            Vec2::X
        };
        let half = 1.3 * if turns { Vec2::ONE } else { across };
        let (lo, hi) = (a.min(b) - half, a.max(b) + half);
        let size = hi - lo;
        let c = 0.5 * (lo + hi);
        s.block(BRICKS[i % 3], [c.x, c.y, size.x, size.y], head - 1., head);
    }
    // Salt that was left lying at the bottom.
    for (x, z, r) in [(322., -4., 5.), (329., 5., 3.4), (314., 7., 2.6)] {
        let heap = [
            (r, DEEP_M - 0.2),
            (0.62 * r, DEEP_M + 0.35 * r),
            (0., DEEP_M + 0.6 * r),
        ];
        s.turn(SALT[3], [x, z], &heap);
    }
}

/// The lamps: a few pale ones where men work, and coloured lights for visitors.
fn lamps(s: &mut Site, age: Age) {
    let show = age >= Age::Show;
    let tint = |coloured: Vec3| if show { coloured } else { LAMPLIGHT };
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let bore = tunnel();
    for (i, x) in [31., 56., 81., 112., 140., 163.].into_iter().enumerate() {
        let (x0, x1) = (f32::max(x - 26., START_X - 6.), f32::min(x + 26., END_X));
        let mut length = bore;
        length.lo = Vec3::new(x0, bore.floor(x0), -HALF_M);
        length.hi = Vec3::new(x1, length.lo.y + HEIGHT_M, HALF_M);
        let at = Vec3::new(x, bore.floor(x) + HEIGHT_M - 1., 0.);
        lamp(&length, tint([PALE, AMBER][i % 2]), at, 7.);
    }
    for (i, room) in rooms().enumerate() {
        let x = 0.5 * (room.lo.x + room.hi.x);
        let z = 0.5 * (room.lo.z + room.hi.z) + 2. * (0.5 * (room.lo.z + room.hi.z)).signum();
        let at = Vec3::new(x, room.floor(x) + 5.6, z);
        lamp(
            &room,
            tint([PINK, AMBER, GREEN, PINK, AMBER, BLUE][i]),
            at,
            8.,
        );
    }
    let f = LEVEL_M;
    for (x, z) in [(175., 5.), (187., -4.)] {
        lamp(&chowk(), tint(PALE), Vec3::new(x, f + 9., z), 10.);
    }
    if age >= Age::Mosque {
        let hall = mosque_hall();
        let [x0, x1, z0, z1] = PRAYER;
        let inside = Hall::level([x0, x1], [z0, z1], f, PRAYER_M);
        for x in [177.8, 184.2] {
            let at = Vec3::new(x, f + 3.2, 0.5 * (z0 + z1));
            lamp(&inside, AMBER, at, 5.);
        }
        for x in [172., 190.] {
            lamp(&hall, tint(PALE), Vec3::new(x, f + 6.5, -24.), 8.);
        }
        lamp(&hall, AMBER, Vec3::new(181., f + 2.4, -25.5), 6.);
        lamp(&hall, tint(PINK), Vec3::new(181., f + 9.6, -35.5), 6.);
    }
    if show {
        let hall = sheesh_mahal();
        for (x, z) in [(175., 17.), (187., 24.)] {
            lamp(&hall, PALE, Vec3::new(x, f + 6.5, z), 8.);
        }
        lamp(&hall, PINK, Vec3::new(181., f + 1.5, 20.), 7.);
        for (x, tint) in [(175., PINK), (187., BLUE)] {
            for up in [4.5, -4.5] {
                lamp(&pond(), tint, Vec3::new(x, WATER_M + up, 38.), 7.);
            }
        }
    }
    lamp(&link(), tint(AMBER), Vec3::new(207., f + 4., 0.), 7.);
    for (x, z, coloured) in [(230., 10., GREEN), (252., -10., AMBER)] {
        for up in [7., -7.] {
            let at = Vec3::new(x, WATER_M + up, z);
            lamp(&saraat(), tint(coloured), at, 11.);
        }
    }
    for x in [270., 290.] {
        lamp(&gallery(), tint(PALE), Vec3::new(x, f + 4., 0.), 7.);
    }
    let hall = assembly();
    for (i, y) in [4., -12., -28., -44., -58.].into_iter().enumerate() {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let coloured = [PALE, PINK, AMBER, GREEN, PALE][i];
        for (x, z) in [(313., 9. * side), (328., -9. * side)] {
            lamp(&hall, tint(coloured), Vec3::new(x, y, z), 13.);
        }
    }
}

#[cfg(test)]
#[path = "khewra_tests.rs"]
mod tests;
