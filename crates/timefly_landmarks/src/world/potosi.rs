//! A silver mine in the Cerro Rico over Potosí, 4,300 m up. Silver was found in the mountain in
//! 1545, and from 1574 the mita drafted Andean men by the thousand to dig it; most of the silver of
//! its age came from here, and nobody knows how many died. Tin followed the silver, then zinc, and
//! since the state mines shut in the 1980s the miners have worked it in cooperatives of their own.
//!
//! Local `+x` points into the mountain, along the veins: thin upright sheets of ore, dug out from
//! wall to wall into deep slots held open by timbers. No plan of one mine was found: this one's
//! drives and slots, wider than life so that the fly can turn, are the builder's, and stand for the
//! hundreds of mouths on the mountain's sides.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::{lathe, unit};
use super::mining::{FRONT_X, GAUGE_M, START_X, Yard, arch, flight, hang, porch, rails, shut};
use super::*;

pub(super) const ID: &str = "cerro-rico-mine";

const HALF_M: f32 = 2.5;
const HEIGHT_M: f32 = 4.6;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The floors of the drive the mouth leads to, and of the one under it.
const LEVEL_M: f32 = -1.4;
const LOW_M: f32 = -22.0;
/// Where the way in reaches the drive, where the way down leaves it, and that way's foot.
const DOWN_X: f32 = 80.0;
const WINZE_X: f32 = 166.0;
const FOOT_X: f32 = 207.0;
const END_X: f32 = 252.0;
/// How narrow (half, m) the slots are at the top.
const NARROW_M: f32 = 1.5;

/// The mountain's rock, red and yellow where the air has got at the ore, and grey below.
const RUSTED: [Colour; 4] = [
    [122, 72, 50],
    [156, 98, 62],
    [186, 134, 80],
    [204, 164, 110],
];
const UNRUSTED: [Colour; 4] = [
    [84, 82, 84],
    [108, 102, 98],
    [132, 122, 110],
    [152, 146, 134],
];
const TRODDEN: Colour = [140, 98, 70];
const STONES: Colour = [150, 122, 100];
const GRAVEL: Colour = [156, 116, 88];
const HILLSIDE: Colour = [166, 112, 82];
const ADOBE: Colour = [176, 132, 98];
const THATCH: Colour = [168, 146, 96];
const TIN_ROOF: Colour = [164, 160, 154];
const TIMBER: Colour = [116, 88, 60];
const HIDE: Colour = [128, 88, 56];
const SHADE: Colour = [40, 34, 32];
const IRON: Colour = [96, 72, 58];
const ORE: Colour = [96, 98, 108];
const GALENA: Colour = [170, 176, 188];
const CLAY: Colour = [160, 58, 42];
const LIMBS: Colour = [156, 56, 41];
const ALTAR: Colour = [140, 114, 94];
const HORN: Colour = [232, 220, 192];
const COCA: Colour = [96, 138, 62];
/// Paper streamers hung on the Tío.
const STREAMERS: [Colour; 4] = [[226, 62, 74], [246, 206, 62], [74, 168, 92], [72, 118, 206]];

const SHINE: f32 = 2.0;
const CANDLE: Vec3 = Vec3::new(1.0, 0.68, 0.36);
const CARBIDE: Vec3 = Vec3::new(1.0, 0.86, 0.60);
const WHITE: Vec3 = Vec3::new(0.94, 0.97, 1.0);

/// How far the mine has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 1545: silver, carried up in hides.
    Silver,
    /// About 1900: tin, on rails.
    Tin,
    /// The 1980s: the miners' cooperatives.
    Cooperatives,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "silver" => Self::Silver,
            "tin" => Self::Tin,
            "cooperatives" => Self::Cooperatives,
            _ => return None,
        })
    }
}

fn bore() -> Hall {
    Hall {
        fall: (FLOOR_M - LEVEL_M) / (DOWN_X - START_X),
        ..Hall::level([START_X, DOWN_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn drive() -> Hall {
    Hall::level(
        [DOWN_X - 1., WINZE_X + 1.],
        [-HALF_M, HALF_M],
        LEVEL_M,
        HEIGHT_M,
    )
}

fn winze() -> Hall {
    Hall {
        fall: (LEVEL_M - LOW_M) / (FOOT_X - WINZE_X),
        ..Hall::level([WINZE_X, FOOT_X], [-HALF_M, HALF_M], LEVEL_M, HEIGHT_M)
    }
}

fn low_drive() -> Hall {
    Hall::level([FOOT_X - 1., END_X], [-HALF_M, HALF_M], LOW_M, HEIGHT_M)
}

/// A vein dug out from wall to wall.
fn slot(x: [f32; 2], z: [f32; 2], floor: f32, height: f32) -> Hall {
    Hall {
        roof: Roof::Leaning(NARROW_M),
        ..Hall::level(x, z, floor, height)
    }
}

/// The slots, each with the two ways into it from the drive beside it.
fn slots() -> [[Hall; 3]; 3] {
    let way = |x: f32, z: [f32; 2], floor: f32| Hall::level([x - 2., x + 2.], z, floor, 4.2);
    let (near, far) = ([-13.5, 1. - HALF_M], [HALF_M - 1., 13.5]);
    [
        [
            slot([90., 138.], [-20., -12.], LEVEL_M, 25.),
            way(97., near, LEVEL_M),
            way(130., near, LEVEL_M),
        ],
        [
            slot([106., 160.], [12., 20.], LEVEL_M, 29.),
            way(115., far, LEVEL_M),
            way(150., far, LEVEL_M),
        ],
        [
            slot([206., 254.], [12., 21.], LOW_M, 28.),
            way(216., far, LOW_M),
            way(245., far, LOW_M),
        ],
    ]
}

/// The niche where the Tío sits, who owns the ore.
fn shrine() -> Hall {
    Hall::level([143., 152.], [-11.5, 1. - HALF_M], LEVEL_M, 4.4)
}

fn mine(age: Age) -> Mine {
    let mut halls = vec![bore(), drive()];
    let [first, second, low] = slots();
    halls.extend(first);
    halls.extend(second);
    halls.extend([winze(), low_drive()]);
    halls.extend(low);
    if age >= Age::Tin {
        halls.push(shrine());
    }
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
        ends: [at(START_X), at(44.0)],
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
    let mine = mine(age);
    let paint = Paint {
        tone,
        bed,
        ends: [-0.36, 0.06, 0.44],
        water: None,
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    timbers(s, age);
    flight(s, &winze(), 52);
    ore(s, age);
    if age >= Age::Tin {
        tio(s);
    }
    lamps(s, age);
    Some(())
}

fn tone(p: Vec3, n: Vec3) -> Tone {
    if n.y > 0.8 {
        Tone::Plain(TRODDEN)
    } else if p.y > LEVEL_M - 6. {
        Tone::Beds(RUSTED)
    } else {
        Tone::Beds(UNRUSTED)
    }
}

/// Which band `p` lies in: upright sheets along the veins, stained in patches.
fn bed(p: Vec3) -> f32 {
    let warp = noise(p * Vec3::new(0.05, 0.05, 0.09));
    0.45 * (1.7 * p.z + 0.3 * p.y + 3.0 * warp).sin() + 0.6 * noise(p * Vec3::new(0.1, 0.16, 0.3))
}

/// The yard on the mountainside: heaps of ore, and a hut.
fn yard(s: &mut Site, age: Age) {
    let yard = Yard {
        stone: STONES,
        paved: GRAVEL,
        trodden: TRODDEN,
        bank: HILLSIDE,
        bore: bore(),
        head: 8.0,
        hill: [8.0, 0.45],
        far: 46.0,
        walls: [1.8, 1.1, 7.6],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    let f = FLOOR_M;
    s.block(TIMBER, [FRONT_X - 0.2, 0., 0.6, 6.8], top + 0.1, top + 0.6);
    // The cross over the mouth.
    s.block(TIMBER, [18.4, 0., 0.3, 0.3], 8.0, 10.6);
    s.block(TIMBER, [18.4, 0., 0.3, 1.5], 9.6, 9.9);
    for (x, z, r, c) in [
        (5., -10., 2.7, ORE),
        (10.4, -10.4, 2.1, ORE),
        (8., 10.4, 2.4, GRAVEL),
    ] {
        s.roundel(
            c,
            [x, z],
            &[(r, f - 0.1), (0.4 * r, f + 0.5 * r), (0., f + 0.64 * r)],
        );
    }
    // The hut, thatched, later under corrugated iron.
    let (x, z) = (-10., 9.6);
    s.block(ADOBE, [x, z, 7., 4.6], f - 0.1, f + 2.5);
    let roof = if age == Age::Silver { THATCH } else { TIN_ROOF };
    let rise = if age == Age::Silver { 2.1 } else { 0.9 };
    s.taper(roof, [x, z, 7.8, 5.6], f + 2.5, f + 2.5 + rise, [7.0, 0.3]);
    s.block(SHADE, [x + 0.6, z - 2.32, 1.0, 0.1], f, f + 1.9);
    if age == Age::Silver {
        // Hides of ore, waiting for the llamas.
        for i in 0..5 {
            let x = -14. + 1.5 * i as f32;
            s.roundel(
                HIDE,
                [x, -9.6],
                &[(0.45, f - 0.05), (0.5, f + 0.5), (0.2, f + 0.95)],
            );
        }
        return;
    }
    rails(s, [-21.5, FRONT_X + 1.], 1.1, |_| FLOOR_M);
    for i in 0..3 {
        tub(s, Vec3::new(-15. + 2.6 * i as f32, FLOOR_M, 1.1));
    }
    if age == Age::Cooperatives {
        // The compressor's tank, and the hose it feeds.
        s.block(TIN_ROOF, [12., 8., 2.6, 1.6], f + 0.4, f + 1.8);
        s.block(IRON, [12., 8., 2.2, 1.2], f - 0.05, f + 0.4);
        s.m.collide(Vec3::new(12., f + 0.9, 8.), Vec3::new(2.6, 1.9, 1.6));
    }
}

/// A tub of ore on the rails, its wheels on the floor at `at`.
fn tub(s: &mut Site, at: Vec3) {
    let y = at.y + 0.14;
    for (dx, side) in [(-0.5, -1.), (-0.5, 1.), (0.5, -1.), (0.5, 1.)] {
        let hub = |out: f32| Vec3::new(at.x + dx, y + 0.18, at.z + side * (GAUGE_M + out));
        s.m.part(SHADE).prism(hub(-0.05), hub(0.05), 0.18);
    }
    s.taper(IRON, [at.x, at.z, 1.4, 0.75], y + 0.3, y + 1.1, [1.7, 1.05]);
    s.taper(ORE, [at.x, at.z, 1.5, 0.9], y + 1.05, y + 1.4, [0.8, 0.4]);
}

/// The timbers: sets down the drives, and stulls wedged across the slots with ladders between them.
fn timbers(s: &mut Site, age: Age) {
    let bore = bore();
    let part = s.m.part(TIMBER);
    for i in 0..10 {
        let x = START_X + 3. + 6. * i as f32;
        arch(
            part,
            [x, bore.floor(x)],
            [HALF_M, HEIGHT_M],
            0.16,
            &[-1., 1.],
        );
    }
    for (x, foot) in [
        (90., LEVEL_M),
        (104., LEVEL_M),
        (123., LEVEL_M),
        (138., LEVEL_M),
        (160., LEVEL_M),
        (224., LOW_M),
        (236., LOW_M),
    ] {
        arch(part, [x, foot], [HALF_M, HEIGHT_M], 0.16, &[-1., 1.]);
    }
    for (i, [slot, ..]) in slots().into_iter().enumerate() {
        let c = 0.5 * (slot.lo.z + slot.hi.z);
        let (half, tall) = (0.5 * (slot.hi.z - slot.lo.z), slot.hi.y - slot.lo.y);
        let wide = |up: f32| half + (NARROW_M - half) * up / tall;
        for row in 0..3 {
            let up = 8.5 + 6. * row as f32;
            let n = 7;
            for k in 0..n {
                let roll = unit(1545 + i as u32, (10 * row + k) as u32);
                let x = slot.lo.x
                    + 3.
                    + (slot.hi.x - slot.lo.x - 6.) * (k as f32 + 0.6 * roll) / n as f32;
                let y = slot.lo.y + up + 1.4 * (roll - 0.5);
                let z = wide(up) + 0.35;
                let at = |z: f32| Vec3::new(x, y, c + z);
                s.m.part(TIMBER).prism(at(-z), at(z), 0.2);
                s.m.collide(at(0.), Vec3::new(0.4, 0.4, 2. * z));
                // Planks over some, where men stood to reach the ore.
                if roll > 0.62 {
                    s.block(
                        TIMBER,
                        [x + 1.4, c, 2.8, 1.6 * wide(up)],
                        y + 0.18,
                        y + 0.28,
                    );
                }
            }
        }
        // A ladder at each end: a notched trunk, or rungs.
        for x in [slot.lo.x + 1.4, slot.hi.x - 1.4] {
            let f = slot.lo.y;
            let z = c + 1.4;
            let part = s.m.part(TIMBER);
            if age == Age::Silver {
                part.prism(
                    Vec3::new(x, f - 0.2, z),
                    Vec3::new(x, f + 9., z - 0.5),
                    0.16,
                );
                for k in 0..20 {
                    let y = f + 0.4 + 0.42 * k as f32;
                    let z = z - 0.055 * (y - f);
                    let at = |out: f32| Vec3::new(x + out, y, z);
                    part.prism(at(-0.26), at(0.26), 0.05);
                }
            } else {
                for dz in [-0.24, 0.24] {
                    let at = |y: f32| Vec3::new(x, y, z + dz);
                    part.prism(at(f - 0.2), at(f + 9.), 0.05);
                }
                for k in 0..22 {
                    let y = f + 0.3 + 0.4 * k as f32;
                    let at = |dz: f32| Vec3::new(x, y, z + dz);
                    part.prism(at(-0.24), at(0.24), 0.03);
                }
            }
        }
    }
}

/// What lies on the floors: ore in heaps and in hides, tubs on the rails, and air for the drills.
fn ore(s: &mut Site, age: Age) {
    for (i, [slot, ..]) in slots().into_iter().enumerate() {
        let c = 0.5 * (slot.lo.z + slot.hi.z);
        for k in 0..4 {
            let roll = unit(77 + i as u32, k);
            let x = slot.lo.x + 5. + (slot.hi.x - slot.lo.x - 10.) * k as f32 / 3.;
            let out = if slot.lo.z < 0. { -1. } else { 1. };
            let (z, r) = (c + 2.2 * out, 0.9 + 0.7 * roll);
            let f = slot.lo.y;
            s.roundel(
                ORE,
                [x, z],
                &[(r, f - 0.2), (0.45 * r, f + 0.5 * r), (0., f + 0.62 * r)],
            );
            let part = s.m.part(GALENA);
            for j in 0..5 {
                let a = 1.26 * j as f32 + roll;
                let at = Vec3::new(x + 0.6 * r * a.cos(), f + 0.36 * r, z + 0.6 * r * a.sin());
                super::mining::crystal(part, at, 0.2);
            }
        }
    }
    let bore = bore();
    if age == Age::Silver {
        for (x, z, f) in [
            (100., -1.7, LEVEL_M),
            (101.1, -1.8, LEVEL_M),
            (126., 1.8, LEVEL_M),
            (222., -1.7, LOW_M),
            (239., 1.7, LOW_M),
        ] {
            s.roundel(
                HIDE,
                [x, z],
                &[(0.42, f - 0.05), (0.46, f + 0.5), (0.18, f + 0.9)],
            );
        }
        return;
    }
    let z = 1.1;
    rails(s, [START_X, DOWN_X], z, |x| bore.floor(x));
    rails(s, [DOWN_X, WINZE_X - 1.], z, |_| LEVEL_M);
    rails(s, [FOOT_X + 1., END_X - 1.], z, |_| LOW_M);
    for (x, f) in [
        (106., LEVEL_M),
        (108.6, LEVEL_M),
        (228., LOW_M),
        (230.6, LOW_M),
    ] {
        tub(s, Vec3::new(x, f, z));
    }
    if age == Age::Cooperatives {
        // Air for the drills.
        let at = |x: f32, f: f32| Vec3::new(x, f + 3.4, -HALF_M + 0.25);
        let low = winze();
        let part = s.m.part(TIN_ROOF);
        part.prism(at(START_X, FLOOR_M), at(DOWN_X, LEVEL_M), 0.09);
        part.prism(at(DOWN_X, LEVEL_M), at(WINZE_X, LEVEL_M), 0.09);
        part.prism(at(WINZE_X, LEVEL_M), at(FOOT_X, low.floor(FOOT_X)), 0.09);
        part.prism(at(FOOT_X, LOW_M), at(END_X - 2., LOW_M), 0.09);
    }
}

/// The Tío: a horned man of clay, whom the miners bring coca, drink and tobacco.
fn tio(s: &mut Site) {
    let room = shrine();
    let (x, z, f) = (0.5 * (room.lo.x + room.hi.x), room.lo.z + 1.5, LEVEL_M);
    s.block(ALTAR, [x, z, 3.4, 2.0], f - 0.1, f + 0.55);
    let y = f + 0.55;
    // Seated, facing the drive.
    lathe(
        s.m.round_part(CLAY),
        Vec2::new(x, z),
        &[
            (0.62, y),
            (0.56, y + 0.4),
            (0.4, y + 0.95),
            (0.52, y + 1.35),
            (0.2, y + 1.56),
            (0.18, y + 1.66),
            (0.32, y + 1.86),
            (0.3, y + 2.15),
            (0., y + 2.34),
        ],
        14,
        0.,
    );
    let at = |dx: f32, dy: f32, dz: f32| Vec3::new(x + dx, y + dy, z + dz);
    for side in [-1., 1.] {
        let part = s.m.part(LIMBS);
        part.prism(at(0.3 * side, 0.24, 0.2), at(0.42 * side, 0.34, 1.0), 0.2);
        part.prism(
            at(0.42 * side, 0.4, 0.95),
            at(0.42 * side, -0.45, 1.05),
            0.17,
        );
        part.prism(at(0.48 * side, 1.25, 0.), at(0.62 * side, 0.7, 0.4), 0.13);
        part.prism(at(0.62 * side, 0.7, 0.4), at(0.42 * side, 0.5, 0.9), 0.11);
        let part = s.m.part(HORN);
        part.prism(at(0.16 * side, 2.2, 0.), at(0.34 * side, 2.5, 0.05), 0.07);
        part.prism(
            at(0.34 * side, 2.48, 0.05),
            at(0.36 * side, 2.8, 0.1),
            0.045,
        );
        s.m.part(SHADE).prism(
            at(0.12 * side, 2.02, 0.26),
            at(0.12 * side, 2.02, 0.34),
            0.055,
        );
    }
    s.m.part(HORN)
        .prism(at(0., 1.86, 0.3), at(0.03, 1.84, 0.52), 0.025);
    // Streamers round his neck and over the niche.
    for k in 0..16 {
        let a = TAU * k as f32 / 16.;
        let p = at(0.5 * a.cos(), 1.4, 0.46 * a.sin());
        let q = p + Vec3::new(0.14 * a.cos(), -0.5 - 0.3 * unit(9, k), 0.2 * a.sin());
        wire(s.m.part(STREAMERS[k as usize % 4]), p, q, 0.035);
    }
    for k in 0..22 {
        let x = room.lo.x + 0.8 + (room.hi.x - room.lo.x - 1.6) * k as f32 / 21.;
        let head = Vec3::new(x, f + 4.1, room.lo.z + 2.6);
        let long = 0.6 + 0.7 * unit(10, k);
        wire(
            s.m.part(STREAMERS[k as usize % 4]),
            head,
            head - Vec3::Y * long,
            0.05,
        );
    }
    // Leaves and bottles before him.
    s.roundel(
        COCA,
        [x, z + 1.6],
        &[(0.7, f - 0.05), (0.4, f + 0.12), (0., f + 0.18)],
    );
    for (dx, c) in [(-1.1, COCA), (1.05, HORN), (1.35, CLAY)] {
        s.roundel(
            c,
            [x + dx, z + 1.4],
            &[
                (0.08, f - 0.02),
                (0.08, f + 0.22),
                (0.03, f + 0.3),
                (0.03, f + 0.4),
            ],
        );
    }
    s.m.collide(Vec3::new(x, f + 1.5, z), Vec3::new(3.4, 3.4, 2.2));
}

fn lamps(s: &mut Site, age: Age) {
    let tint = match age {
        Age::Silver => CANDLE,
        Age::Tin => CARBIDE,
        Age::Cooperatives => 0.5 * (CARBIDE + WHITE),
    };
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let run = bore();
    for x in [30., 46., 62., 76.] {
        lamp(&run, tint, Vec3::new(x, run.floor(x) + 3.6, 0.), 7.);
    }
    for x in [92., 108., 124., 140., 156.] {
        lamp(&drive(), tint, Vec3::new(x, LEVEL_M + 3.6, 0.), 7.5);
    }
    let way = winze();
    for x in [174., 187., 200.] {
        lamp(&way, tint, Vec3::new(x, way.floor(x) + 3.6, 0.), 7.5);
    }
    for x in [212., 228., 244.] {
        lamp(&low_drive(), tint, Vec3::new(x, LOW_M + 3.6, 0.), 7.5);
    }
    for [slot, a, b] in slots() {
        let c = 0.5 * (slot.lo.z + slot.hi.z);
        for (k, up) in [3.4, 11., 4., 12.5, 3.4].into_iter().enumerate() {
            let x = slot.lo.x + (slot.hi.x - slot.lo.x) * (k as f32 + 0.5) / 5.;
            lamp(&slot, tint, Vec3::new(x, slot.lo.y + up, c), 11.);
        }
        for way in [a, b] {
            let at = 0.5 * (way.lo + way.hi);
            lamp(&way, tint, at.with_y(way.lo.y + 3.4), 5.);
        }
    }
    if age >= Age::Tin {
        let room = shrine();
        let x = 0.5 * (room.lo.x + room.hi.x);
        let warm = Vec3::new(1.0, 0.56, 0.32);
        lamp(
            &room,
            warm,
            Vec3::new(x, LEVEL_M + 3.5, room.lo.z + 4.6),
            7.,
        );
    }
}

#[cfg(test)]
#[path = "potosi_tests.rs"]
mod tests;
