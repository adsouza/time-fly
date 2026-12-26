//! The slate mine of Llechwedd above Blaenau Ffestiniog, begun by John Whitehead Greaves in 1846.
//! The slate lies in a vein that dips at 30 degrees, and the men followed it down floor by floor,
//! cutting chambers side by side with a wall of rock left between each and the next. Visitors have
//! come since 1972, down the steep incline since 1979, and since 2014 to bounce on nets strung
//! across one of the caverns.
//!
//! Local `+x` points into the mountain, down the vein. The mine has sixteen floors and some 40 km of
//! tunnels: here are one incline, four chambers along it, and a lake and a great cavern at its foot,
//! about 60 m down. The chambers' places and sizes are the builder's.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::unit;
use super::mining::{FRONT_X, GAUGE_M, START_X, Yard, hang, in_water, porch, rails, shut};
use super::*;

pub(super) const ID: &str = "llechwedd-slate-mine";

const HALF_M: f32 = 2.7;
const HEIGHT_M: f32 = 4.8;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The incline: where it starts and ends, half its width, and how steep the vein is.
const TOP_X: f32 = 46.0;
const FOOT_X: f32 = 150.0;
const INCLINE_HALF_M: f32 = 3.2;
const DIP: f32 = 0.577;
const TOP_M: f32 = -3.6;
const LOWEST_M: f32 = TOP_M - DIP * (FOOT_X - TOP_X);
const WATER_M: f32 = LOWEST_M - 0.25;
/// Where the rails run, to one side of the way.
const TRACK_Z: f32 = 1.6;

/// Slate, blue-grey to purple.
const SLATE: [Colour; 4] = [[74, 78, 90], [92, 97, 111], [110, 114, 128], [104, 96, 112]];
const TRODDEN: Colour = [98, 98, 104];
const WALLING: Colour = [116, 120, 130];
const PIER: Colour = [112, 116, 127];
const PAVED: Colour = [124, 124, 128];
const HILLSIDE: Colour = [108, 116, 78];
const SPLIT: Colour = [84, 90, 106];
const SHADE: Colour = [38, 40, 46];
const TIMBER: Colour = [102, 80, 58];
const IRON: Colour = [70, 66, 64];
const YELLOW: Colour = [222, 176, 52];
const COACH: Colour = [142, 48, 44];
const PALE_PAINT: Colour = [222, 216, 200];
/// The nets, floor by floor, and what holds their edges.
const NETS: [Colour; 3] = [[236, 92, 60], [246, 206, 66], [92, 200, 120]];
const EDGING: Colour = [44, 84, 170];
const CHUTE: Colour = [232, 120, 40];

const SHINE: f32 = 2.1;
const CANDLE: Vec3 = Vec3::new(1.0, 0.68, 0.36);
const BULB: Vec3 = Vec3::new(1.0, 0.88, 0.70);
const BLUE: Vec3 = Vec3::new(0.28, 0.52, 1.0);
const GREEN: Vec3 = Vec3::new(0.26, 1.0, 0.50);
const PINK: Vec3 = Vec3::new(1.0, 0.30, 0.66);

/// How far the mine has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 1846: men at work by candles.
    Works,
    /// 1972: visitors, by train.
    Show,
    /// 2014: nets across the great cavern.
    Nets,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "works" => Self::Works,
            "show" => Self::Show,
            "nets" => Self::Nets,
            _ => return None,
        })
    }
}

fn bore() -> Hall {
    Hall {
        fall: (FLOOR_M - TOP_M) / (TOP_X - START_X),
        ..Hall::level([START_X, TOP_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

/// A hall down the vein, its floor in one plane with the incline's.
fn down([x0, x1]: [f32; 2], z: [f32; 2], height: f32) -> Hall {
    Hall {
        fall: DIP,
        ..Hall::level([x0, x1], z, TOP_M - DIP * (x0 - TOP_X), height)
    }
}

fn incline() -> Hall {
    down([TOP_X, FOOT_X], [-INCLINE_HALF_M, INCLINE_HALF_M], HEIGHT_M)
}

/// The chambers beside the incline, each with the way into it.
fn chambers() -> [[Hall; 2]; 4] {
    let inner = INCLINE_HALF_M - 1.;
    [
        [
            down([74., 80.], [-10., -inner], 4.4),
            down([66., 97.], [-31., -9.], 13.),
        ],
        [
            down([84., 90.], [inner, 10.], 4.4),
            down([72., 105.], [9., 28.], 14.),
        ],
        [
            down([115., 121.], [-10., -inner], 4.4),
            down([106., 138.], [-35., -9.], 16.),
        ],
        [
            down([124., 130.], [inner, 10.], 4.4),
            down([114., 142.], [9., 27.], 13.),
        ],
    ]
}

/// The lowest floor, and off it the lake and the great cavern.
fn level() -> Hall {
    Hall::level([FOOT_X - 1., 212.], [-HALF_M, HALF_M], LOWEST_M, HEIGHT_M)
}

fn landing() -> Hall {
    Hall::level([165., 172.], [1.7, 14.], LOWEST_M, 5.)
}

fn lake() -> Hall {
    Hall {
        roof: Roof::Mirrored,
        ..Hall::level([158., 194.], [13., 43.], WATER_M, 15.)
    }
}

fn arch_in() -> Hall {
    Hall::level([184., 192.], [-13., -1.7], LOWEST_M, 6.)
}

fn cavern() -> Hall {
    Hall::level([168., 208.], [-50., -12.], LOWEST_M, 34.)
}

fn mine() -> Mine {
    let mut halls = vec![bore(), incline()];
    halls.extend(chambers().into_iter().flatten());
    halls.extend([level(), landing(), lake(), arch_in(), cavern()]);
    Mine {
        halls,
        porch: porch(&bore()),
        sky: f32::INFINITY,
    }
}

/// Where the way in comes out of the mountain.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, bore().floor(x), 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(TOP_X)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    yard(s, age);
    if !s.full() {
        shut(s, SHADE, &bore());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(TIMBER, false, &gate, [FRONT_X + 0.4, 1.0], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine();
    let paint = Paint {
        tone,
        bed,
        ends: [-0.36, 0.1, 0.5],
        water: Some(WATER_M),
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    ways(s, age);
    rubble(s);
    if age == Age::Works {
        chains(s);
    }
    if age == Age::Nets {
        nets(s);
    }
    lamps(s, age);
    Some(())
}

/// Whether `p` lies over the lake, or in its picture.
fn over_water(p: Vec3) -> bool {
    let h = lake();
    p.x > h.lo.x - 0.9 && p.x < h.hi.x + 0.9 && p.z > h.lo.z - 0.9 && p.z < h.hi.z + 0.9
}

fn tone(p: Vec3, n: Vec3) -> Tone {
    if WATER_M - p.y > 0.01 && over_water(p) {
        return Tone::Beds(SLATE.map(in_water));
    }
    // The incline's floor slopes at 30 degrees, square to which `n.y` is 0.87.
    if n.y > 0.8 {
        Tone::Plain(TRODDEN)
    } else {
        Tone::Beds(SLATE)
    }
}

/// Which bed `p` lies in: they dip with the vein.
fn bed(mut p: Vec3) -> f32 {
    if over_water(p) {
        p.y = WATER_M + (p.y - WATER_M).abs();
    }
    let up = p.y + DIP * p.x;
    let warp = noise(p * 0.05);
    0.5 * (0.9 * up + 1.6 * warp).sin() + 0.5 * noise(Vec3::new(p.x * 0.04, up * 0.55, p.z * 0.04))
}

/// The yard before the mountain: the drum that wound wagons up, slabs, stacked slates and a tip.
fn yard(s: &mut Site, age: Age) {
    let yard = Yard {
        stone: WALLING,
        paved: PAVED,
        trodden: TRODDEN,
        bank: HILLSIDE,
        bore: bore(),
        head: 7.2,
        hill: [3.2, 0.05],
        far: 47.0,
        walls: [1.5, 0.7, 5.8],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    s.block(SPLIT, [FRONT_X - 0.2, 0., 0.5, 7.4], top + 0.1, top + 0.9);
    rails(s, [-21.5, FRONT_X + 1.], TRACK_Z, |_| FLOOR_M);
    if age == Age::Show {
        train(s, -14., TRACK_Z);
    } else {
        for i in 0..4 {
            slab_wagon(s, Vec3::new(-16. + 3.4 * i as f32, FLOOR_M, TRACK_Z), 0.);
        }
    }
    // Slates split and stood on edge, a thousand to a row.
    let f = FLOOR_M;
    for row in 0..3 {
        let z = -8.2 - 1.6 * row as f32;
        for k in 0..if s.full() { 26 } else { 1 } {
            let (x, long) = if s.full() {
                (-8. + 0.42 * k as f32, 0.3)
            } else {
                (-2.8, 10.6)
            };
            let tall = 0.5 + 0.12 * unit(row, k as u32);
            s.block(SPLIT, [x, z, long, 0.55], f - 0.05, f + tall);
        }
    }
    // The tip: waste, ten tons for each of slate.
    s.taper(SPLIT, [6., 10., 12., 5.2], f - 0.1, f + 3.4, [6., 1.]);
    s.taper(SLATE[1], [-6., 10.4, 9., 4.4], f - 0.1, f + 2.1, [4., 0.8]);
    // The drum over the head of the incline.
    let (x, z, y) = (13., -8.6, f + 2.1);
    for side in [-1.5, 1.5] {
        s.block(PIER, [x, z + side, 1.8, 0.5], f - 0.1, y + 0.3);
    }
    let at = |out: f32| Vec3::new(x, y, z + out);
    s.m.part(TIMBER).prism(at(-1.2), at(1.2), 0.9);
    s.m.part(IRON).prism(at(-2.), at(2.), 0.14);
}

/// A flat wagon with a slab of slate on it, its rails at `at`, on a way that falls `fall`.
fn slab_wagon(s: &mut Site, at: Vec3, fall: f32) {
    let turn = Quat::from_rotation_z(-fall.atan());
    let put = |s: &mut Site, c: Colour, p: Vec3, size: Vec3| {
        s.m.part(c).cuboid(at + turn * p, size, turn);
    };
    put(s, TIMBER, Vec3::Y * 0.62, Vec3::new(2.5, 0.2, 1.1));
    let jut = 0.05 * at.x.sin();
    put(
        s,
        SPLIT,
        Vec3::new(jut, 0.98, 0.),
        Vec3::new(2.1, 0.5, 0.95),
    );
    for (dx, side) in [(-0.7, -1.), (-0.7, 1.), (0.7, -1.), (0.7, 1.)] {
        let hub = |out: f32| at + turn * Vec3::new(dx, 0.32, side * (GAUGE_M + out));
        let (a, b) = (hub(-0.05), hub(0.05));
        s.m.part(IRON).prism(a, b, 0.22);
    }
    s.m.collide(at + turn * (Vec3::Y * 0.7), Vec3::new(2.4, 1.3, 1.2));
}

/// The miners' train of 1972: a battery engine and its little coaches.
fn train(s: &mut Site, x0: f32, z: f32) {
    let y = FLOOR_M + 0.14;
    let wheels = |s: &mut Site, x: f32| {
        for (dx, side) in [(-0.7, -1.), (-0.7, 1.), (0.7, -1.), (0.7, 1.)] {
            let at = |out: f32| Vec3::new(x + dx, y + 0.18, z + side * (GAUGE_M + out));
            s.m.part(IRON).prism(at(-0.05), at(0.05), 0.18);
        }
    };
    let x = x0 + 21.;
    wheels(s, x);
    s.block(YELLOW, [x, z, 3.0, 1.1], y + 0.3, y + 1.15);
    s.block(YELLOW, [x - 1.1, z, 0.8, 1.1], y + 1.15, y + 1.7);
    for i in 0..5 {
        let x = x0 + 4. * i as f32;
        for dx in [-0.9, 0.9] {
            wheels(s, x + dx);
        }
        s.block(COACH, [x, z, 3.6, 1.2], y + 0.3, y + 0.95);
        s.block(PALE_PAINT, [x, z, 3.7, 1.3], y + 1.75, y + 1.85);
        for k in 0..4 {
            let dx = -1.7 + 3.4 * k as f32 / 3.;
            for side in [-0.55, 0.55] {
                s.block(COACH, [x + dx, z + side, 0.09, 0.09], y + 0.95, y + 1.75);
            }
        }
    }
}

/// The rails down the way in, the incline and the lowest floor, and what runs on them.
fn ways(s: &mut Site, age: Age) {
    let (bore, slope) = (bore(), incline());
    rails(s, [START_X, TOP_X], TRACK_Z, |x| bore.floor(x));
    rails(s, [TOP_X, FOOT_X], TRACK_Z, |x| slope.floor(x));
    rails(s, [FOOT_X, 211.], TRACK_Z, |_| LOWEST_M);
    // Steps for the feet beside the rails.
    let part = s.m.part(SPLIT);
    let n = 130;
    let run = (FOOT_X - TOP_X) / n as f32;
    for i in 0..n {
        let x = TOP_X + run * (i as f32 + 0.5);
        super::super::parts::block(
            part,
            Vec3::new(x - 0.5 * run, slope.floor(x) - 0.6, -2.6),
            Vec3::new(x + 0.5 * run, slope.floor(x) + 0.12, -0.9),
        );
    }
    let y = |x: f32| slope.floor(x);
    if age == Age::Works {
        for x in [58., 62., 131., 135.] {
            slab_wagon(s, Vec3::new(x, y(x), TRACK_Z), DIP);
        }
        for x in [160., 164., 200., 204.] {
            slab_wagon(s, Vec3::new(x, LOWEST_M, TRACK_Z), 0.);
        }
    } else {
        // The car of 1979, whose benches rise like a stair.
        for i in 0..8 {
            let x = 134. + 1.4 * i as f32;
            let f = y(x);
            s.block(YELLOW, [x, TRACK_Z, 1.38, 1.5], f + 0.25, f + 1.1);
            s.block(COACH, [x + 0.45, TRACK_Z, 0.4, 1.4], f + 1.1, f + 1.65);
            for side in [-0.7, 0.7] {
                s.block(
                    YELLOW,
                    [x - 0.6, TRACK_Z + side, 0.08, 0.08],
                    f + 1.1,
                    f + 2.25,
                );
            }
            s.block(PALE_PAINT, [x, TRACK_Z, 1.42, 1.6], f + 2.25, f + 2.33);
            s.m.collide(Vec3::new(x, f + 1.2, TRACK_Z), Vec3::new(1.4, 2.4, 1.6));
        }
    }
    // The rope down the middle of the rails.
    let at = |x: f32| Vec3::new(x, y(x) + 0.16, TRACK_Z);
    wire(s.m.part(IRON), at(TOP_X), at(FOOT_X), 0.025);
}

/// Blocks fallen or left on the chambers' floors, in heaps against the walls.
fn rubble(s: &mut Site) {
    let mut heaps: Vec<(Hall, Vec2)> = Vec::new();
    for [_, room] in chambers() {
        for k in 0..3 {
            let t = (k as f32 + 0.7) / 3.4;
            let x = room.lo.x + (room.hi.x - room.lo.x) * t;
            let z = if room.lo.z < 0. {
                room.lo.z + 3.
            } else {
                room.hi.z - 3.
            };
            heaps.push((room, Vec2::new(x, z)));
        }
    }
    let hall = cavern();
    for (x, z) in [(172., -45.), (204., -46.), (173., -20.)] {
        heaps.push((hall, Vec2::new(x, z)));
    }
    for (i, (hall, at)) in heaps.into_iter().enumerate() {
        for k in 0..16 {
            let roll = |n: u32| unit(1846 + i as u32, 5 * k + n);
            let off = Vec2::new(roll(0) - 0.5, roll(1) - 0.5) * 5.4;
            let p = at + off;
            let size = Vec3::new(
                1.9 * roll(2) + 0.7,
                0.45 * roll(3) + 0.2,
                1.1 * roll(4) + 0.5,
            );
            let y = hall.floor(p.x) + 0.35 * (2.6 - off.length()).max(0.) * roll(3);
            let turn = Quat::from_euler(
                EulerRot::YXZ,
                6.3 * roll(4),
                0.5 * (roll(1) - 0.5),
                0.6 * (roll(2) - 0.5),
            );
            let c = SLATE[(k % 3) as usize];
            s.m.part(c).cuboid(point(p, y + 0.15), size, turn);
        }
        let y = hall.floor(at.x);
        s.m.collide(point(at, y + 0.4), Vec3::new(4., 1.6, 4.));
    }
}

/// The chains from which a rockman hung by one leg at the chamber's face, and his ladder.
fn chains(s: &mut Site) {
    for [_, room] in chambers() {
        let side = if room.lo.z < 0. {
            room.lo.z + 0.9
        } else {
            room.hi.z - 0.9
        };
        for t in [0.28, 0.72] {
            let x = room.lo.x + t * (room.hi.x - room.lo.x);
            let f = room.floor(x);
            let head = f + (room.hi.y - room.lo.y) - 0.6;
            let at = |y: f32| Vec3::new(x, y, side);
            wire(s.m.part(IRON), at(head), at(f + 5.4), 0.05);
            let foot = |z: f32, y: f32| Vec3::new(x + 2.4, y, side + z);
            for z in [-0.25, 0.25] {
                s.m.part(TIMBER)
                    .prism(foot(z, f - 1.5), foot(z, f + 6.), 0.05);
            }
            for k in 0..16 {
                let y = f - 1. + 0.44 * k as f32;
                s.m.part(TIMBER).prism(foot(-0.25, y), foot(0.25, y), 0.03);
            }
        }
    }
}

/// How high over the cavern's floor the nets hang, and the way up through them, half as wide as
/// this.
const NET_M: [f32; 3] = [8., 16., 24.];
const WELL_HALF_M: f32 = 4.6;

/// Nets from wall to wall, one over another, with a well up through the middle of them and a chute
/// from each to the one under it.
fn nets(s: &mut Site) {
    let hall = cavern();
    let c = 0.5 * (hall.lo + hall.hi).xz();
    let (lo, hi) = (hall.lo.xz(), hall.hi.xz());
    let well = [c - WELL_HALF_M, c + WELL_HALF_M];
    for (i, up) in NET_M.into_iter().enumerate() {
        let y = hall.lo.y + up;
        // It sags between its edges.
        let sag = |p: Vec2| {
            let t = ((p - lo) / (hi - lo)).clamp(Vec2::ZERO, Vec2::ONE);
            y - 1.1 * (std::f32::consts::PI * t.x).sin() * (std::f32::consts::PI * t.y).sin()
        };
        let open = |p: Vec2| p.cmpgt(well[0]).all() && p.cmplt(well[1]).all();
        let mesh = 1.15;
        for across in [false, true] {
            let (long, wide) = if across {
                (hi.y - lo.y, hi.x - lo.x)
            } else {
                (hi.x - lo.x, hi.y - lo.y)
            };
            let at = |a: f32, b: f32| {
                lo + if across {
                    Vec2::new(b, a)
                } else {
                    Vec2::new(a, b)
                }
            };
            let n = (long / 4.6) as usize;
            let part = s.m.part(NETS[i]);
            for k in 0..=(wide / mesh) as usize {
                let b = mesh * k as f32;
                for j in 0..n {
                    let cut = |j: usize| at(long * j as f32 / n as f32, b);
                    let (p, q) = (cut(j), cut(j + 1));
                    if open(0.5 * (p + q)) {
                        continue;
                    }
                    wire(part, point(p, sag(p)), point(q, sag(q)), 0.035);
                }
            }
        }
        // The well's edge, netted waist high.
        let corner = [
            well[0],
            Vec2::new(well[1].x, well[0].y),
            well[1],
            Vec2::new(well[0].x, well[1].y),
        ];
        for k in 0..4 {
            let (p, q) = (corner[k], corner[(k + 1) % 4]);
            for up in [0., 0.6, 1.2] {
                let r = if up == 0.6 { 0.05 } else { 0.12 };
                s.m.part(EDGING)
                    .prism(point(p, sag(p) + up), point(q, sag(q) + up), r);
            }
        }
        // What the fly lands on: the net round the well.
        let slab = |s: &mut Site, a: Vec2, b: Vec2| {
            let mid = 0.5 * (a + b);
            s.m.collide(point(mid, y - 0.6), Vec3::new(b.x - a.x, 1.3, b.y - a.y));
        };
        slab(s, lo, Vec2::new(well[0].x, hi.y));
        slab(s, Vec2::new(well[1].x, lo.y), hi);
        slab(
            s,
            Vec2::new(well[0].x, lo.y),
            Vec2::new(well[1].x, well[0].y),
        );
        slab(
            s,
            Vec2::new(well[0].x, well[1].y),
            Vec2::new(well[1].x, hi.y),
        );
        if i == 0 {
            continue;
        }
        // A chute to the net below, along the wall.
        let below = hall.lo.y + NET_M[i - 1];
        let z = if i % 2 == 0 { lo.y + 3. } else { hi.y - 3. };
        let run = |t: f32| Vec3::new(lo.x + 6. + 26. * t, y + 0.4 + (below - y) * t, z);
        for k in 0..10 {
            let (a, b) = (run(k as f32 / 10.), run((k + 1) as f32 / 10.));
            let part = s.m.part(CHUTE);
            for side in [-0.7, 0.7] {
                part.prism(a + Vec3::Z * side, b + Vec3::Z * side, 0.12);
            }
            let quad = [
                a - Vec3::Z * 0.7,
                b - Vec3::Z * 0.7,
                b + Vec3::Z * 0.7,
                a + Vec3::Z * 0.7,
            ];
            face(part, &quad, Vec3::Y);
            face(part, &quad, Vec3::NEG_Y);
            s.m.collide(0.5 * (a + b), (b - a).abs() + Vec3::new(0., 0.2, 1.5));
        }
    }
}

fn lamps(s: &mut Site, age: Age) {
    let tint = if age == Age::Works { CANDLE } else { BULB };
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let run = bore();
    for x in [27., 38.] {
        lamp(&run, tint, Vec3::new(x, run.floor(x) + 3.7, 0.), 7.);
    }
    let slope = incline();
    for i in 0..8 {
        let x = 52. + 13. * i as f32;
        lamp(&slope, tint, Vec3::new(x, slope.floor(x) + 3.7, -1.6), 8.);
    }
    let colours = if age == Age::Works {
        [CANDLE; 4]
    } else {
        [BULB, BLUE, PINK, GREEN].map(|c| 0.6 * c + 0.4 * BULB)
    };
    for ([neck, room], colour) in chambers().into_iter().zip(colours) {
        let x = 0.5 * (neck.lo.x + neck.hi.x);
        let z = 0.5 * (neck.lo.z + neck.hi.z);
        lamp(&neck, tint, Vec3::new(x, neck.floor(x) + 3.4, z), 5.);
        let z = 0.5 * (room.lo.z + room.hi.z);
        for t in [0.2, 0.5, 0.8] {
            let x = room.lo.x + t * (room.hi.x - room.lo.x);
            let up = if t == 0.5 { 8.5 } else { 5. };
            lamp(&room, colour, Vec3::new(x, room.floor(x) + up, z), 14.);
        }
    }
    for x in [156., 170., 188., 204.] {
        lamp(&level(), tint, Vec3::new(x, LOWEST_M + 3.7, -0.6), 8.);
    }
    let blue = if age == Age::Works { CANDLE } else { BLUE };
    lamp(&landing(), tint, Vec3::new(168.5, LOWEST_M + 3.8, 8.), 6.);
    for (x, z, up) in [
        (166., 20., 4.),
        (186., 22., 6.),
        (172., 36., 7.),
        (188., 37., 4.),
    ] {
        lamp(&lake(), blue, Vec3::new(x, WATER_M + up, z), 14.);
    }
    lamp(&arch_in(), tint, Vec3::new(188., LOWEST_M + 4.4, -7.), 6.);
    let show = [
        (175., -20., PINK),
        (201., -42., GREEN),
        (175., -42., BLUE),
        (201., -20., 0.5 * (BULB + PINK)),
    ];
    for (i, up) in [4., 12., 20., 28.].into_iter().enumerate() {
        for (k, (x, z, colour)) in show.into_iter().enumerate() {
            // Two to a floor before there were nets to light.
            if age < Age::Nets && (i + k) % 2 == 1 {
                continue;
            }
            let colour = if age == Age::Nets {
                show[(i + k) % 4].2
            } else if age == Age::Works {
                CANDLE
            } else {
                colour * 0.4 + BULB * 0.6
            };
            lamp(&cavern(), colour, Vec3::new(x, LOWEST_M + up, z), 17.);
        }
    }
}

#[cfg(test)]
#[path = "llechwedd_tests.rs"]
mod tests;
