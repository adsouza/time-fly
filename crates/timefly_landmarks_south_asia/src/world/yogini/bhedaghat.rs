//! The Chausath Yogini temple over the marble gorge at Bhedaghat: a ring of 84 bays 39.9 m across,
//! with a goddess seated in each of 81, and the Gauri-Shankar temple in its court (rank 1196).
use super::figure::{Carved, Head, Hurt, Mount, Pose, Stand, bull};
use super::laid::{Laid, chance, hold, sweep};
use super::ranipur::amalaka;
use super::*;
use crate::geometry::Builder;

pub const ID: &str = "bhedaghat-yogini-temple";

const RED: [Colour; 3] = [[150, 108, 82], [136, 97, 75], [163, 121, 93]];
const TAN: [Colour; 3] = [[172, 136, 100], [160, 124, 91], [184, 149, 112]];
const EAVES: [Colour; 3] = [[150, 137, 122], [138, 125, 111], [161, 148, 132]];
const PAVING: [Colour; 3] = [[139, 119, 106], [127, 110, 100], [152, 131, 114]];
const EARTH: Colour = [120, 104, 84];
const BAND: Colour = [126, 122, 114];
const JOINT: Colour = [62, 48, 40];
const DARK: Colour = [38, 32, 28];
/// The seated goddesses' grey-green sandstone and the dancers' purplish one, new and worn.
const SEATED: [Colour; 2] = [[166, 150, 124], [126, 112, 95]];
const DANCING: [Colour; 2] = [[164, 124, 112], [128, 96, 89]];
const BACK: [Colour; 2] = [[148, 128, 104], [118, 99, 84]];
/// The later plaster, and the weathered roof of the bull's pavilion.
const PLASTER: Colour = [214, 203, 180];
const SOOT: Colour = [96, 89, 80];
const RAIL: Colour = [150, 128, 122];
const FLAG: Colour = [222, 98, 34];

const GROUND: f32 = super::super::super::models::GROUND_TOP_M;
/// The court lies a little higher than the ground outside, as the steps at the west door show.
pub const COURT: f32 = GROUND + 0.4;
const PLINTH: f32 = COURT + 0.3;
/// The gallery's measured height under its eaves, 5 ft 3 1/2 in.
const CEILING: f32 = PLINTH + 1.61;
const ROOF: f32 = CEILING + 0.2;
const TOP: f32 = ROOF + 0.3;
/// The top of the first wall, before the gallery had a roof.
const LOW: f32 = PLINTH + 0.95;
/// The measured widths, 116 ft 2 in and 130 ft 9 in, and the gallery's, 4 ft 9 in.
pub const INNER: f32 = 17.7;
pub const OUTER: f32 = 19.93;
pub const WALL: f32 = INNER + 1.45;
pub const BAYS: usize = 84;
/// One bay, as an angle.
const BAY: f32 = TAU / BAYS as f32;
/// The end of the last bay, which is the west door's: 297 degrees less half a bay, from the east by
/// the south.
const START: f32 = 3.688;
/// The bays left open as the ways in: one on the south-east and two on the west, whose wall has one
/// door.
pub const SOUTH_EAST: usize = 47;
pub const WEST: [usize; 2] = [82, 83];
/// Half a door's width.
const DOOR: f32 = 0.5;
/// The temple in the court: the middle of its platform, of its hall and of its tower.
const EAST: f32 = 2.3;
const HALL: f32 = 3.7;
const TOWER: f32 = 10.5;
const DAIS: f32 = COURT + 0.85;

/// How the temple stands.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// The goddesses sit under the open sky before a low wall.
    Open,
    /// The gallery has its pillars and roof, and the court its new temple.
    Roofed,
    /// The goddesses' heads and arms are struck off.
    Broken,
    /// The court's temple has its stepped tower, its parapet and its domes.
    Renewed,
    /// A monument with a paved court and a rail.
    Kept,
}

/// The figures by their bays, clockwise from the west door as Cunningham numbered them in 1873: how
/// each is posed, her head, her arms and what is carved under her. The doors' bays are never used.
#[rustfmt::skip]
const FIGURES: [(Pose, Head, usize, Mount); BAYS] = {
    use Head::*;
    use Mount as M;
    use Pose::*;
    [
        (Dance, Elephant, 4, M::Block),     // 1 Ganesha
        (Seat, Woman, 4, M::Horned),        // 2 Chhattra Samvara
        (Seat, Woman, 4, M::Beast(14)),     // 3 Ajita
        (Easy, Gaunt, 10, M::Man),          // 4 Chandika
        (Seat, Woman, 4, M::Lotus),         // 5 Mananda
        (Seat, Woman, 4, M::Man),           // 6 Kamadi
        (Seat, Three, 4, M::Bird),          // 7 Brahmani
        (Seat, Woman, 4, M::Horned),        // 8 Maheswari
        (Seat, Woman, 10, M::Beast(14)),    // 9 Tankari
        (Seat, Woman, 4, M::Beast(12)),     // 10 Jayani
        (Seat, Woman, 4, M::Lotus),         // 11 Padma-hansa
        (Seat, Woman, 4, M::Elephant),      // 12 Ranajira
        (Seat, Woman, 4, M::Snake),         // 13
        (Seat, Woman, 4, M::Bird),          // 14 Hansini
        (Straight, Three, 10, M::Block),    // 15 Shiva
        (Seat, Woman, 4, M::Horned),        // 16 Iswari
        (Seat, Woman, 4, M::Waves),         // 17 Thani
        (Seat, Woman, 4, M::Elephant),      // 18 Indrajali
        (Seat, Woman, 4, M::Horned),        // 19
        (Seat, Woman, 4, M::Lotus),         // 20
        (Seat, Woman, 4, M::Camel),         // 21 Thakini
        (Seat, Woman, 4, M::Man),           // 22 Dhanendri
        (Seat, Woman, 4, M::Lotus),         // 23
        (Seat, Woman, 4, M::Horned),        // 24 Uttala
        (Seat, Woman, 4, M::Man),           // 25 Lampata
        (Seat, Woman, 4, M::Bird),          // 26 Uha
        (Seat, Woman, 4, M::Beast(12)),     // 27 Tsamada
        (Seat, Woman, 4, M::Horse),         // 28 Gandhari
        (Seat, Woman, 4, M::Fish),          // 29 Jahnavi, the Ganges
        (Seat, Gaunt, 4, M::Man),           // 30 Dakini
        (Seat, Woman, 4, M::Man),           // 31 Bandhani
        (Seat, Lion, 4, M::Beast(14)),      // 32 Darppahari
        (Seat, Woman, 4, M::Bird),          // 33 Vaishnavi
        (Seat, Woman, 4, M::Bird),          // 34 Danggini
        (Seat, Woman, 4, M::Fish),          // 35 Rikshini, the Narmada
        (Seat, Woman, 4, M::Bird),          // 36 Sakini
        (Seat, Woman, 4, M::Drum),          // 37 Ghantali
        (Seat, Elephant, 4, M::Elephant),   // 38 Tattari
        (Dance, Woman, 4, M::Block),        // 39
        (Seat, Woman, 4, M::Horned),        // 40 Ganggini
        (Seat, Woman, 4, M::Man),           // 41 Bhishani
        (Seat, Woman, 4, M::Horned),        // 42 Satanu Sambara
        (Seat, Woman, 4, M::Horned),        // 43 Gahani
        (Dance, Gaunt, 4, M::Block),        // 44
        (Seat, Woman, 4, M::Horse),         // 45 Duduri
        (Seat, Boar, 4, M::Beast(12)),      // 46 Varahi
        (Seat, Buffalo, 4, M::Horned),      // 47 Nalini
        (Seat, Woman, 4, M::Block),         // 48 The south-east door
        (Seat, Woman, 4, M::Lotus),         // 49
        (Seat, Woman, 10, M::Beast(14)),    // 50 Nandini
        (Seat, Woman, 4, M::Elephant),      // 51 Indrani
        (Seat, Buffalo, 4, M::Horned),      // 52 Eruri
        (Seat, Woman, 4, M::Horse),         // 53 Shandimi
        (Seat, Elephant, 4, M::Man),        // 54 Ainggini
        (Seat, Boar, 4, M::Beast(12)),      // 55
        (Seat, Woman, 10, M::Horned),       // 56 Teranta
        (Seat, Woman, 10, M::Man),          // 57 Paravi
        (Seat, Woman, 4, M::Horned),        // 58 Vayuvena
        (Seat, Woman, 4, M::Bird),          // 59 Ubhera Varddhani
        (Dance, Woman, 4, M::Elephant),     // 60
        (Seat, Three, 10, M::Lotus),        // 61 Sarvvato-mukhi
        (Seat, Woman, 4, M::Man),           // 62 Mandodari
        (Seat, Woman, 4, M::Bird),          // 63 Khemukhi
        (Seat, Boar, 4, M::Beast(12)),      // 64 Jambavi
        (Seat, Woman, 4, M::Man),           // 65 Auraga
        (Seat, Woman, 4, M::Lotus),         // 66
        (Seat, Woman, 4, M::Jars),          // 67 Thira-chitta
        (Seat, Woman, 4, M::Low),           // 68 Yamuna
        (Seat, Woman, 4, M::Lotus),         // 69
        (Seat, Woman, 4, M::Man),           // 70 Vibhasa
        (Seat, Lion, 4, M::Man),            // 71 Sinha-sinha
        (Seat, Woman, 4, M::Bird),          // 72 Niladambara
        (Seat, Woman, 4, M::Waves),         // 73
        (Seat, Gaunt, 4, M::Horned),        // 74 Antakari
        (Seat, Woman, 4, M::Horned),        // 75
        (Seat, Woman, 4, M::Bird),          // 76 Pingala
        (Seat, Woman, 4, M::Man),           // 77 Ahkhala
        (Dance, Woman, 4, M::Bird),         // 78
        (Seat, Woman, 4, M::Horned),        // 79 Kshattra-dharmmini
        (Seat, Woman, 4, M::Horse),         // 80 Virendri
        (Seat, Woman, 4, M::Lotus),         // 81
        (Seat, Woman, 4, M::Beast(8)),      // 82 Ridhali Devi
        (Seat, Woman, 4, M::Block),         // 83 The west door
        (Seat, Woman, 4, M::Block),         // 84 The west door
    ]
};
/// The numbers of the six whose places were found empty, of those of whom only the legs are left,
/// and of those that keep their heads for certain.
const LOST: [usize; 6] = [20, 23, 49, 66, 69, 81];
const LEGS: [usize; 9] = [19, 53, 58, 59, 62, 63, 65, 68, 77];
const HEADS: [usize; 9] = [6, 12, 35, 46, 55, 61, 64, 70, 74];
const ERURI: usize = 52;

pub fn temple(s: &mut Site) {
    let age = match s.phase {
        Some("gallery") => Age::Roofed,
        Some("broken") => Age::Broken,
        Some("renewed") => Age::Renewed,
        Some("kept") => Age::Kept,
        _ => Age::Open,
    };
    court(s, age);
    wall(s, age);
    if age > Age::Open {
        gallery(s, age);
    }
    for i in 0..BAYS {
        bay(s, age, i);
    }
    doorways(s, age);
    platform(s, age);
    if age >= Age::Renewed {
        bull_pavilion(s);
    }
    if age == Age::Kept {
        rails(s);
    }
}

/// The middle of bay `i`, as an angle from the east by the south.
pub fn middle(i: usize) -> f32 {
    START + BAY * (i as f32 + 0.5)
}

/// Whether bay `i` is a way in.
pub fn open(i: usize) -> bool {
    i == SOUTH_EAST || WEST.contains(&i)
}

/// The wall's arcs between its two doors, as angles at `r`.
fn arcs() -> [[f32; 2]; 2] {
    let half = DOOR / WALL;
    let (east, west) = (middle(SOUTH_EAST), middle(WEST[1]));
    [[west - TAU + half, east - half], [east + half, west - half]]
}

/// A stone set square to the ring: from `r[0]` to `r[1]` out along `out`, `wide` across, without the
/// faces that other stones hide.
fn stone(
    b: &mut Builder,
    out: Vec2,
    r: [f32; 2],
    wide: [f32; 2],
    y: [f32; 2],
    [back, cap, foot]: [bool; 3],
) {
    let at = |k: usize, side: f32, r: f32| point(out * r + out.perp() * side * wide[k] / 2., y[k]);
    let ring = |k: usize| {
        let grow = (wide[k] - wide[0]) / 2.;
        [
            at(k, -1., r[0] - grow),
            at(k, 1., r[0] - grow),
            at(k, 1., r[1] + if back { grow } else { 0. }),
            at(k, -1., r[1] + if back { grow } else { 0. }),
        ]
    };
    let (low, high) = (ring(0), ring(1));
    let mid = low.iter().chain(&high).sum::<Vec3>() / 8.;
    for i in 0..4 {
        if i == 2 && !back {
            continue;
        }
        let j = (i + 1) % 4;
        let side = [low[i], low[j], high[j], high[i]];
        face(b, &side, side.iter().sum::<Vec3>() / 4. - mid);
    }
    if cap {
        face(b, &high, Vec3::Y);
    }
    if foot {
        face(b, &low, Vec3::NEG_Y);
    }
}

/// The court's floor: a disc of earth under rows of flags, some of them gone before the paving was
/// made good.
fn court(s: &mut Site, age: Age) {
    let n = s.steps(84, 42, 21);
    let bare = if age == Age::Kept { PAVING[1] } else { EARTH };
    let mut disc = |c: Colour, r: [f32; 2], y: f32| {
        for i in 0..n {
            let (p, q) = (radial(i, n), radial(i + 1, n));
            let ring = [p * r[0], q * r[0], q * r[1], p * r[1]].map(|p| point(p, y));
            let ring = if r[0] == 0. { &ring[1..] } else { &ring[..] };
            face(s.m.part(c), ring, Vec3::Y);
        }
    };
    disc(bare, [0., INNER + 0.05], COURT);
    let band = if age == Age::Kept { BAND } else { PAVING[1] };
    disc(band, [15.5, 16.1], COURT + 0.012);
    let reach = 15.5_f32;
    if s.full() {
        let deep = 0.82;
        let rows = (2. * reach / deep) as usize;
        let mut k = 0;
        for row in 0..rows {
            let z = -reach + deep * row as f32;
            let half = (reach * reach - z.abs().max((z + deep).abs()).powi(2)).max(0.);
            let half = half.sqrt();
            let mut x = -half;
            while x < half {
                k += 1;
                let long = 0.75 + 0.75 * chance(61, k);
                let end = if half - x - long < 0.5 {
                    half
                } else {
                    x + long
                };
                if age == Age::Kept || chance(62, k) > 0.3 {
                    let g = 0.014;
                    let flag = [
                        Vec2::new(x + g, z + g),
                        Vec2::new(end - g, z + g),
                        Vec2::new(end - g, z + deep - g),
                        Vec2::new(x + g, z + deep - g),
                    ];
                    let y = COURT + 0.014 + 0.012 * chance(63, k);
                    let tone = PAVING[(chance(64, k) * 2.99) as usize];
                    face(s.m.part(tone), &flag.map(|p| point(p, y)), Vec3::Y);
                }
                x = end;
            }
        }
        // The walk before the gallery is laid with the ring.
        for i in 0..2 * BAYS {
            if age != Age::Kept && chance(65, i) < 0.3 {
                continue;
            }
            let turn = |t: f32| Vec2::from_angle((i as f32 + t) * BAY / 2.);
            let (p, q) = (turn(0.01), turn(0.99));
            for (k, r) in [[16.08, 16.85], [16.87, INNER]].into_iter().enumerate() {
                let flag = [p * r[0], q * r[0], q * r[1], p * r[1]];
                let tone = PAVING[(chance(66 + k as u32, i) * 2.99) as usize];
                face(
                    s.m.part(tone),
                    &flag.map(|p| point(p, COURT + 0.016)),
                    Vec3::Y,
                );
            }
        }
    }
    // What the fly lands on, in strips.
    for i in 0..16 {
        let wide = 2. * WALL / 16.;
        let z = -WALL + wide * (i as f32 + 0.5);
        let half = (WALL * WALL - z * z).sqrt();
        s.m.collide(
            Vec3::new(0., COURT / 2., z),
            Vec3::new(2. * half, COURT, wide),
        );
    }
}

/// The ring wall, and the plinth before it that the goddesses and the pillars stand on.
fn wall(s: &mut Site, age: Age) {
    let top = if age == Age::Open { LOW } else { TOP };
    let beds: Vec<f32> = [0.2, 0.85, 1.25, 1.65, 2.05, 2.42, 2.8, 3.12]
        .into_iter()
        .filter(|y| *y < top - 0.12)
        .chain([top])
        .collect();
    let laid = Laid {
        tones: RED,
        beds: &beds,
        long: 1.05,
        rough: 0.05,
        deep: 0.3,
        through: false,
        thin: true,
        gap: 0.02,
        seed: 71,
        fallen: None,
    };
    let face_r = OUTER - 0.05;
    for arc in arcs() {
        laid.face(s, arc.map(|a| a * face_r), &[], |u, y, d| {
            point(Vec2::from_angle(u / face_r) * (face_r + d), y)
        });
        let foot = [
            [OUTER - 0.3, 0.1],
            [OUTER + 0.22, 0.1],
            [OUTER + 0.2, GROUND + 0.26],
            [OUTER - 0.3, GROUND + 0.32],
        ];
        sweep(s, RED, &foot, arc, 2.8);
        let coping = [
            [WALL - 0.02, top - 0.02],
            [OUTER - 0.02, top - 0.02],
            [OUTER - 0.1, top + 0.1],
            [WALL + 0.12, top + 0.1],
        ];
        sweep(
            s,
            if age == Age::Open { RED } else { EAVES },
            &coping,
            arc,
            1.7,
        );
        let dark = [
            [WALL + 0.16, 0.2],
            [OUTER - 0.12, 0.2],
            [OUTER - 0.12, top],
            [WALL + 0.16, top],
        ];
        sweep(s, [JOINT; 3], &dark, arc, 3.5);
        if age > Age::Open {
            // The wall's inner face where it rises behind the roof.
            let rise = [
                [WALL - 0.03, ROOF - 0.03],
                [WALL + 0.1, ROOF - 0.03],
                [WALL + 0.1, top],
                [WALL - 0.03, top],
            ];
            sweep(s, RED, &rise, arc, 1.8);
        }
        hold(s, [WALL, OUTER], arc, [0., top + 0.1]);
        // The dressed ends of the wall in the doors.
        for (end, aside) in [(arc[0], 1.), (arc[1], -1.)] {
            let out = Vec2::from_angle(end + aside * 0.13 / WALL);
            stone(
                s.m.part(TAN[1]),
                out,
                [WALL - 0.03, OUTER + 0.04],
                [0.3; 2],
                [PLINTH, top - 0.02],
                [true, false, false],
            );
        }
    }
    let kerb = [
        [INNER, COURT - 0.1],
        [WALL + 0.1, COURT - 0.1],
        [WALL + 0.1, PLINTH],
        [INNER, PLINTH],
    ];
    sweep(s, TAN, &kerb, [0., TAU], 1.9);
    hold(s, [INNER, OUTER], [0., TAU], [0., PLINTH]);
}

/// The pillars, their brackets, and the roof they carry.
fn gallery(s: &mut Site, age: Age) {
    let bare = [false, false, false];
    let ledge = [true, true, true];
    for i in 0..BAYS {
        let out = Vec2::from_angle(START + BAY * i as f32);
        let tone = TAN[(chance(72, i) * 2.99) as usize];
        let cap = CEILING - 0.29;
        if s.full() {
            let b = s.m.part(tone);
            let r = INNER + 0.05;
            let all = [true, false, false];
            stone(
                b,
                out,
                [r, r + 0.34],
                [0.34, 0.34],
                [PLINTH, PLINTH + 0.24],
                [true, true, false],
            );
            stone(
                b,
                out,
                [r + 0.04, r + 0.3],
                [0.26, 0.26],
                [PLINTH + 0.24, cap],
                all,
            );
            stone(
                b,
                out,
                [r + 0.04, r + 0.3],
                [0.26, 0.42],
                [cap, cap + 0.16],
                all,
            );
            stone(
                b,
                out,
                [r + 0.02, r + 0.32],
                [0.66; 2],
                [cap + 0.16, cap + 0.29],
                ledge,
            );
            // Its answering pilaster against the wall.
            let (p, foot) = (WALL - 0.16, PLINTH + 0.3);
            stone(
                b,
                out,
                [p - 0.05, WALL],
                [0.36; 2],
                [PLINTH, foot],
                [false, true, false],
            );
            stone(b, out, [p, WALL], [0.26; 2], [foot, cap], bare);
            stone(
                b,
                out,
                [p - 0.04, WALL],
                [0.3, 0.44],
                [cap, cap + 0.29],
                [false, false, true],
            );
        } else {
            let b = s.m.part(tone);
            stone(
                b,
                out,
                [INNER + 0.09, INNER + 0.35],
                [0.28; 2],
                [PLINTH, CEILING],
                bare,
            );
        }
        s.m.colliders.push(crate::models::Collider {
            shell: None,
            yaw: -(START + BAY * i as f32),
            centre: point(out * (INNER + 0.22), (PLINTH + CEILING) / 2.),
            half: Vec3::new(0.15, (CEILING - PLINTH) / 2., 0.15),
        });
    }
    let slab = [
        [INNER + 0.02, CEILING],
        [WALL + 0.1, CEILING],
        [WALL + 0.1, ROOF],
        [INNER + 0.02, ROOF],
    ];
    sweep(s, TAN, &slab, [0., TAU], 2.6);
    let kerb = [
        [INNER + 0.35, ROOF - 0.02],
        [INNER + 1., ROOF - 0.02],
        [INNER + 0.95, ROOF + 0.12],
        [INNER + 0.4, ROOF + 0.12],
    ];
    sweep(s, EAVES, &kerb, [0., TAU], 2.2);
    hold(s, [INNER - 0.4, OUTER], [0., TAU], [CEILING - 0.06, ROOF]);
    for i in 0..BAYS {
        if matches!(age, Age::Broken) && chance(73, i) < 0.22 {
            continue;
        }
        eave(s, i);
    }
}

/// One bay's sloping eaves slab, ribbed down its slope.
fn eave(s: &mut Site, i: usize) {
    let from = START + BAY * i as f32 + 0.0012;
    let span = BAY - 0.0024;
    let ribs = s.steps(6, 1, 1);
    let tone = EAVES[(chance(74, i) * 2.99) as usize];
    let at = |t: f32, r: f32, y: f32| point(Vec2::from_angle(from + span * t) * r, y);
    let (low, high) = ([INNER - 0.46, CEILING - 0.1], [INNER + 0.36, ROOF + 0.1]);
    let b = s.m.part(tone);
    let up = |t: f32| point(-Vec2::from_angle(from + span * t), 2.);
    for k in 0..ribs {
        let t = |x: f32| (k as f32 + x) / ribs as f32;
        for (a, c, da, dc) in [(0., 0.5, 0., 0.045), (0.5, 1., 0.045, 0.)] {
            let quad = [
                at(t(a), low[0], low[1] + da),
                at(t(c), low[0], low[1] + dc),
                at(t(c), high[0], high[1] + dc * 0.4),
                at(t(a), high[0], high[1] + da * 0.4),
            ];
            face(b, &quad, up(t(a)));
        }
        let ridge = [
            at(t(0.), low[0], low[1]),
            at(t(0.5), low[0], low[1] + 0.045),
            at(t(1.), low[0], low[1]),
        ];
        face(
            b,
            &ridge,
            -point(Vec2::from_angle(from + span * t(0.5)), 0.),
        );
    }
    let lip = [
        at(0., low[0], low[1]),
        at(1., low[0], low[1]),
        at(1., low[0] + 0.02, low[1] - 0.06),
        at(0., low[0] + 0.02, low[1] - 0.06),
    ];
    face(b, &lip, -point(Vec2::from_angle(from + span / 2.), 0.));
    let under = [
        at(0., low[0] + 0.02, low[1] - 0.06),
        at(1., low[0] + 0.02, low[1] - 0.06),
        at(1., INNER + 0.04, CEILING),
        at(0., INNER + 0.04, CEILING),
    ];
    face(b, &under, Vec3::NEG_Y);
    for t in [0., 1.] {
        let end = [
            at(t, low[0] + 0.02, low[1] - 0.06),
            at(t, low[0], low[1]),
            at(t, high[0], high[1]),
            at(t, INNER + 0.04, CEILING),
        ];
        let along = Vec2::from_angle(from + span * t).perp() * (2. * t - 1.);
        face(b, &end, point(along, 0.));
    }
}

/// A bay's back wall, its pedestal and the goddess on it.
fn bay(s: &mut Site, age: Age, i: usize) {
    let mid = middle(i);
    let out = Vec2::from_angle(mid);
    if i == SOUTH_EAST || i == WEST[1] {
        return;
    }
    let top = if age == Age::Open { LOW } else { CEILING };
    if s.near() {
        let rows = [[PLINTH, 0.42], [0.42, 0.78], [0.78, 1.16], [1.16, 1.61]];
        for (k, [lo, hi]) in rows.into_iter().enumerate() {
            let lo = if k == 0 { lo } else { PLINTH + lo };
            let hi = (PLINTH + hi).min(top);
            if lo >= hi {
                continue;
            }
            let cut = 0.3 + 0.4 * chance(75, 4 * i + k);
            let blocks: &[[f32; 2]] = if (i + k).is_multiple_of(2) {
                &[[0., cut], [cut, 1.]]
            } else {
                &[[0., 1.]]
            };
            for (j, &[a, c]) in blocks.iter().enumerate() {
                let turn = |t: f32| Vec2::from_angle(mid + BAY * (t - 0.5)) * (WALL + 0.005);
                let quad = [
                    point(turn(a), lo),
                    point(turn(c), lo),
                    point(turn(c), hi),
                    point(turn(a), hi),
                ];
                let tone = RED[(chance(76 + j as u32, 4 * i + k) * 2.99) as usize];
                face(s.m.part(tone), &quad, point(-out, 0.));
            }
        }
    }
    if open(i) {
        return;
    }
    let seat = PLINTH + 0.34;
    if s.near() {
        let close = s.full();
        let b = s.m.part(TAN[(chance(77, i) * 2.99) as usize]);
        let r = WALL - 0.56;
        stone(
            b,
            out,
            [r, WALL],
            [0.86; 2],
            [PLINTH, PLINTH + 0.1],
            [false, true, false],
        );
        stone(
            b,
            out,
            [r + 0.1, WALL],
            [0.66; 2],
            [PLINTH + 0.1, PLINTH + 0.22],
            [false; 3],
        );
        stone(
            b,
            out,
            [r + 0.04, WALL],
            [0.78, 0.86],
            [PLINTH + 0.22, seat],
            [false, true, true],
        );
        if close {
            stone(
                b,
                out,
                [r - 0.02, WALL],
                [0.17; 2],
                [PLINTH + 0.02, seat - 0.02],
                [false, true, false],
            );
        }
    }
    let worn = usize::from(age >= Age::Broken);
    let number = i + 1;
    if worn == 1 && LOST.contains(&number) {
        return;
    }
    let (pose, head, arms, mount) = FIGURES[i];
    let hurt = if worn == 0 || number == ERURI {
        Hurt::Whole
    } else if LEGS.contains(&number) {
        Hurt::Waist
    } else if HEADS.contains(&number) || chance(78, i) < 0.3 {
        Hurt::Arms
    } else {
        Hurt::Head
    };
    let tall = match pose {
        Pose::Seat => 1.3,
        _ => 1.16,
    };
    if s.full() {
        back_slab(s, BACK[worn], out, seat, hurt == Hurt::Waist);
    }
    let stand = Stand {
        feet: point(out * (WALL - 0.2), seat),
        toward: -out,
        tall,
    };
    let tone = match pose {
        Pose::Dance | Pose::Straight => DANCING[worn],
        _ => SEATED[worn],
    };
    let carved = Carved {
        pose,
        head,
        arms,
        mount,
        luck: 700 + i as u32,
        hurt,
        lean: true,
    };
    stand.set(s, tone, &carved);
}

/// The slab she is carved from, and the halo behind her head.
fn back_slab(s: &mut Site, c: Colour, out: Vec2, foot: f32, low: bool) {
    let r = WALL - 0.1;
    let tall = if low { 0.62 } else { 1.1 };
    let at = |x: f32, y: f32, r: f32| point(out * r + out.perp() * x, foot + y);
    let edge = [
        [-0.33, 0.],
        [0.33, 0.],
        [0.34, tall * 0.8],
        [0.24, tall],
        [-0.27, tall * 0.97],
        [-0.34, tall * 0.76],
    ];
    let b = s.m.part(c);
    face(b, &edge.map(|[x, y]| at(x, y, r)), point(-out, 0.));
    for k in 2..5 {
        let (p, q) = (edge[k], edge[(k + 1) % 6]);
        let side = [
            at(p[0], p[1], r),
            at(q[0], q[1], r),
            at(q[0], q[1], WALL),
            at(p[0], p[1], WALL),
        ];
        let away = out.perp() * (p[0] + q[0]);
        face(b, &side, point(away, p[1] + q[1] - 0.8 * tall));
    }
    if !low {
        let halo: Vec<Vec3> = (0..10)
            .map(|k| {
                let d = radial(k, 10) * 0.17;
                at(d.x, 0.93 + d.y, r - 0.025)
            })
            .collect();
        face(b, &halo, point(-out, 0.));
    }
}

/// The door in the west wall, with its frame, its lintel's round crest and its steps, and the plain
/// opening on the south-east.
fn doorways(s: &mut Site, age: Age) {
    // Each step's inner end and its height over the ground.
    let steps = [(WALL, 0.7), (OUTER + 0.35, 0.44), (OUTER + 0.75, 0.2)];
    for (i, wide) in [(WEST[1], 1.7), (SOUTH_EAST, 1.3)] {
        let out = Vec2::from_angle(middle(i));
        for (k, (r, up)) in steps.into_iter().enumerate() {
            let b = s.m.part(TAN[k]);
            let y = [0.2, GROUND + up];
            let far = if k == 0 { OUTER + 0.4 } else { r + 0.5 };
            stone(b, out, [r, far], [wide; 2], y, [true, true, false]);
            s.m.colliders.push(crate::models::Collider {
                shell: None,
                yaw: -middle(i),
                centre: point(out * (r + far) / 2., y[1] / 2.),
                half: Vec3::new((far - r) / 2., y[1] / 2., wide / 2.),
            });
        }
        if age == Age::Open {
            continue;
        }
        let lintel = CEILING - 0.1;
        let b = s.m.part(TAN[2]);
        stone(
            b,
            out,
            [WALL - 0.1, OUTER + 0.1],
            [1.5; 2],
            [lintel, TOP],
            [true; 3],
        );
        s.m.colliders.push(crate::models::Collider {
            shell: None,
            yaw: -middle(i),
            centre: point(out * (WALL + OUTER) / 2., (lintel + TOP) / 2.),
            half: Vec3::new((OUTER - WALL) / 2. + 0.1, (TOP - lintel) / 2., 0.75),
        });
        if i == SOUTH_EAST {
            continue;
        }
        for side in [-1., 1.] {
            let at = out * (OUTER + 0.08) + out.perp() * side * 0.66;
            let foot = GROUND + 0.6;
            stone(
                s.m.part(TAN[0]),
                at.normalize(),
                [at.length() - 0.1, at.length() + 0.12],
                [0.3; 2],
                [foot, lintel],
                [true, false, false],
            );
        }
        let crest = [
            [0.72, TOP],
            [0.72, TOP + 0.16],
            [0.5, TOP + 0.36],
            [-0.5, TOP + 0.36],
            [-0.72, TOP + 0.16],
            [-0.72, TOP],
        ];
        let b = s.m.part(TAN[1]);
        for (r, way) in [(WALL, -1.), (OUTER + 0.12, 1.)] {
            let ring = crest.map(|[x, y]| point(out * r + out.perp() * x, y));
            face(b, &ring, point(out * way, 0.));
        }
        for p in crest.windows(2) {
            let at = |[x, y]: [f32; 2], r: f32| point(out * r + out.perp() * x, y);
            let side = [
                at(p[0], WALL),
                at(p[1], WALL),
                at(p[1], OUTER + 0.12),
                at(p[0], OUTER + 0.12),
            ];
            let away = out.perp() * (p[0][0] + p[1][0]);
            face(b, &side, point(away, p[0][1] + p[1][1] - 2. * TOP));
        }
    }
}

/// A square of side `wide` with its middle parts stepped out, as a tower's plan is.
fn plan(s: &Site, z: f32, wide: f32) -> Vec<Vec2> {
    let h = wide / 2.;
    let side: &[[f32; 2]] = if s.full() {
        &[
            [0.86, -0.86],
            [0.86, -0.62],
            [0.94, -0.62],
            [0.94, -0.28],
            [1., -0.28],
            [1., 0.28],
            [0.94, 0.28],
            [0.94, 0.62],
            [0.86, 0.62],
        ]
    } else {
        &[
            [0.88, -0.88],
            [0.88, -0.5],
            [1., -0.5],
            [1., 0.5],
            [0.88, 0.5],
        ]
    };
    (0..4)
        .flat_map(|k| {
            let turn = Vec2::from_angle(PI / 2. * k as f32);
            side.iter()
                .map(move |p| Vec2::new(EAST, z) + turn.rotate(Vec2::from(*p) * h))
        })
        .collect()
}

/// One course of a tower.
fn course(s: &mut Site, c: Colour, z: f32, wide: f32, y: [f32; 2], under: bool) {
    let outline = plan(s, z, wide);
    let close = s.full();
    if under {
        prism(s.m.part(c), &outline, y[0], y[1], close);
    } else {
        // Only its sides show, under the wider course on top of it.
        let b = s.m.part(c);
        for (i, &p) in outline.iter().enumerate() {
            let q = outline[(i + 1) % outline.len()];
            let side = [
                point(p, y[0]),
                point(q, y[0]),
                point(q, y[1]),
                point(p, y[1]),
            ];
            let along = q - p;
            face(b, &side, point(Vec2::new(along.y, -along.x), 0.));
        }
    }
    s.m.collide(
        Vec3::new(EAST, (y[0] + y[1]) / 2., z),
        Vec3::new(wide * 0.97, y[1] - y[0], wide * 0.97),
    );
}

/// The platform in the court and what stands on it.
fn platform(s: &mut Site, age: Age) {
    let [north, south] = if age == Age::Open {
        [4.4, 14.6]
    } else {
        [-8.4, 14.6]
    };
    let (mid, long) = ((north + south) / 2., south - north);
    s.block(RED[0], [EAST, mid, 7.9, long], COURT - 0.1, DAIS - 0.14);
    s.block(PAVING[2], [EAST, mid, 8.05, long + 0.15], DAIS - 0.14, DAIS);
    for (x, z) in [(EAST - 4.25, 1.6), (EAST + 4.25, 1.6)] {
        s.block(TAN[1], [x, z, 0.5, 1.2], COURT - 0.1, COURT + 0.4);
    }
    if s.full() {
        // Blocks show along the platform's sides.
        for (k, x) in [EAST - 3.95, EAST + 3.95].into_iter().enumerate() {
            let way = if k == 0 { -1. } else { 1. };
            let beds = [COURT, COURT + 0.36, DAIS - 0.14];
            let laid = Laid {
                tones: TAN,
                beds: &beds,
                long: 0.7,
                rough: 0.04,
                deep: 0.1,
                through: false,
                thin: false,
                gap: 0.02,
                seed: 79 + k as u32,
                fallen: None,
            };
            laid.face(s, [north, south], &[], |u, y, d| {
                Vec3::new(x + way * d, y, u)
            });
        }
    }
    let wide = if age == Age::Open { 5.2 } else { 6.7 };
    let walls = tower_walls(s, age, wide);
    if age >= Age::Renewed {
        stepped_tower(s, wide, walls);
    } else {
        curved_tower(s, age, wide, walls);
    }
    if age > Age::Open {
        hall(s, age);
    }
    divine_couple(s, age, wide);
}

/// The tower's mouldings, which are the first temple's own, and its walls. Gives their top.
fn tower_walls(s: &mut Site, age: Age, wide: f32) -> f32 {
    let k = if age == Age::Open { 0.75 } else { 1. };
    let courses = [
        (0.22, 1.04),
        (0.5, 1.),
        (0.62, 0.93),
        (0.98, 1.),
        (1.1, 0.92),
        (1.46, 0.99),
        (1.58, 0.91),
        (2.5, 0.93),
        (2.64, 0.98),
        (3.4, 0.92),
        (3.6, 1.),
    ];
    let mut low = DAIS;
    for (i, &(up, w)) in courses.iter().enumerate() {
        let high = DAIS + up * k;
        let tone = if i == 7 || i == 9 {
            TAN[i % 3]
        } else {
            RED[i % 3]
        };
        let wider = w > 0.925;
        course(s, tone, TOWER, wide * w, [low, high], wider);
        low = high;
    }
    if s.full() {
        // Pilasters break the walls up between the mouldings.
        for side in 0..4 {
            let turn = Vec2::from_angle(PI / 2. * side as f32);
            for t in [-0.74, -0.45, -0.14, 0.14, 0.45, 0.74_f32] {
                let out = if t.abs() > 0.62 {
                    0.86
                } else if t.abs() > 0.28 {
                    0.94
                } else {
                    1.
                };
                let p = Vec2::new(EAST, TOWER) + turn.rotate(Vec2::new(out * 0.93, t) * wide / 2.);
                let size = turn.rotate(Vec2::new(0.16, 0.3 * k)).abs();
                let y = [
                    DAIS + 1.6 * k,
                    DAIS + 2.48 * k,
                    DAIS + 2.66 * k,
                    DAIS + 3.38 * k,
                ];
                for lo in [0, 2] {
                    s.m.part(TAN[(side + lo) % 3]).cuboid(
                        point(p, (y[lo] + y[lo + 1]) / 2.),
                        Vec3::new(size.x, y[lo + 1] - y[lo], size.y),
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
    low
}

/// The Kalachuris' curved tower, as their other temples have it. The breakers brought its top down.
fn curved_tower(s: &mut Site, age: Age, wide: f32, base: f32) {
    let n = s.steps(12, 8, 4);
    let crown = base + wide * 1.02;
    let stands = if age == Age::Broken { n * 6 / 10 } else { n };
    let y = |i: usize| base + (crown - base) * i as f32 / n as f32;
    for i in 0..stands {
        let t = i as f32 / n as f32;
        let w = wide * 0.95 * (1. - 0.12 * t - 0.42 * t * t * t);
        let bed = y(i) + 0.2 * (y(i + 1) - y(i));
        course(s, RED[1], TOWER, w * 0.93, [y(i), bed], false);
        course(
            s,
            if i % 2 == 0 { TAN[1] } else { RED[2] },
            TOWER,
            w,
            [bed, y(i + 1)],
            true,
        );
    }
    if age == Age::Broken {
        for i in 0..s.steps(16, 6, 0) {
            let at = |k: u32| chance(k, i);
            let size = 0.35 + 0.45 * at(83);
            let p = [
                EAST + 3.1 * (2. * at(84) - 1.) - 5.4 * f32::from(i % 2 == 0),
                8. + 5. * at(85),
            ];
            let foot = if i % 2 == 0 { COURT } else { y(stands) - 0.1 };
            let z = if i % 2 == 0 {
                p[1]
            } else {
                TOWER + (p[1] - 10.5) * 0.5
            };
            let x = if i % 2 == 0 {
                p[0]
            } else {
                EAST + (p[0] - EAST) * 0.5
            };
            s.block(
                RED[i % 3],
                [x, z, size, size * 0.8],
                foot - 0.05,
                foot + size * 0.6,
            );
        }
        return;
    }
    let at = Vec2::new(EAST, TOWER);
    let r = wide * 0.24;
    s.turn(
        RED[1],
        at.into(),
        &[(r * 0.6, crown - 0.02), (r * 0.6, crown + 0.22)],
    );
    amalaka(s, TAN[1], at, crown + 0.2, r, 0.6);
    let pot = crown + 0.8;
    s.roundel(
        TAN[2],
        at.into(),
        &[
            (r * 0.42, pot),
            (r * 0.26, pot + 0.2),
            (r * 0.4, pot + 0.45),
            (r * 0.12, pot + 0.7),
            (0., pot + 1.1),
        ],
    );
}

/// The stepped tower of the last rebuilding, with its bell and long finial.
fn stepped_tower(s: &mut Site, wide: f32, base: f32) {
    let n = s.steps(12, 8, 4);
    let crown = base + 5.7;
    let y = |i: usize| base + (crown - base) * i as f32 / n as f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let w = wide * (0.95 - 0.62 * t - 0.09 * t * t);
        let eaves = y(i + 1) - 0.11;
        course(
            s,
            [RED[0], TAN[1], RED[2]][i % 3],
            TOWER,
            w * 0.95,
            [y(i), eaves],
            false,
        );
        course(s, SOOT, TOWER, w, [eaves, y(i + 1)], true);
        if s.full() && i < 10 {
            // Small upright blocks stand along each step.
            for side in 0..4 {
                let turn = Vec2::from_angle(PI / 2. * side as f32);
                for x in [-0.72, -0.43, 0., 0.43, 0.72_f32] {
                    let out = if x.abs() > 0.6 {
                        0.86
                    } else if x.abs() > 0.2 {
                        0.94
                    } else {
                        1.
                    };
                    let p = turn.rotate(Vec2::new(out * 0.95, x) * w / 2.);
                    let size = turn.rotate(Vec2::new(0.12, 0.09 * w)).abs();
                    s.m.part(TAN[(i + side) % 3]).cuboid(
                        point(Vec2::new(EAST, TOWER) + p, (y(i) + eaves) / 2.),
                        Vec3::new(size.x, eaves - y(i), size.y),
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
    let at = [EAST, TOWER];
    s.turn(
        RED[1],
        at,
        &[
            (0.72, crown),
            (0.95, crown + 0.18),
            (0.86, crown + 0.42),
            (0.4, crown + 0.7),
            (0.3, crown + 0.95),
        ],
    );
    finial(s, TAN[1], at, crown + 0.95, 1.65);
}

/// A row of beads narrowing to a point.
fn finial(s: &mut Site, c: Colour, at: [f32; 2], y: f32, tall: f32) {
    let r = tall * 0.17;
    s.roundel(
        c,
        at,
        &[
            (r * 0.5, y),
            (r, y + tall * 0.14),
            (r * 0.4, y + tall * 0.28),
            (r * 0.7, y + tall * 0.4),
            (r * 0.3, y + tall * 0.54),
            (r * 0.42, y + tall * 0.64),
            (0., y + tall),
        ],
    );
}

/// The pillared hall before the tower, open on three sides over a low wall one can sit on.
fn hall(s: &mut Site, age: Age) {
    let half = 2.95;
    let floor = DAIS + 0.2;
    let (seat, head) = (floor + 0.95, floor + 2.75);
    s.block(RED[0], [EAST, HALL, 6.3, 6.6], DAIS, floor);
    let edge = |t: f32| half * t;
    let mut posts = Vec::new();
    for t in [-0.9, -0.32, 0.32, 0.9] {
        posts.push(Vec2::new(edge(t), edge(-0.9)));
        posts.push(Vec2::new(edge(t), edge(0.9)));
        if t.abs() < 0.5 {
            posts.push(Vec2::new(edge(-0.9), edge(t)));
            posts.push(Vec2::new(edge(0.9), edge(t)));
        }
    }
    for (i, p) in posts.into_iter().enumerate() {
        let at = p + Vec2::new(EAST, HALL);
        let [x, z] = at.into();
        s.block(TAN[1], [x, z, 0.62, 0.62], floor, floor + 0.3);
        let round: Vec<Vec2> = (0..8).map(|k| at + radial(2 * k + 1, 16) * 0.25).collect();
        prism(
            s.m.part(TAN[i % 3]),
            &round,
            floor + 0.3,
            head - 0.36,
            false,
        );
        s.m.collide(
            Vec3::new(x, (floor + head) / 2., z),
            Vec3::new(0.46, head - floor, 0.46),
        );
        s.block(TAN[2], [x, z, 0.6, 0.6], head - 0.36, head - 0.2);
        s.block(TAN[0], [x, z, 1.05, 0.36], head - 0.2, head);
        s.block(TAN[0], [x, z, 0.36, 1.05], head - 0.2, head);
    }
    // The low walls, with the way in on the north.
    let north = HALL - half;
    let walls = [
        [EAST - half, HALL, 0.42, 2. * half],
        [EAST + half, HALL, 0.42, 2. * half],
        [EAST - 1.9, north, 2.1, 0.42],
        [EAST + 1.9, north, 2.1, 0.42],
    ];
    for [x, z, l, w] in walls {
        s.block(RED[1], [x, z, l - 0.1, w - 0.1], floor, seat - 0.14);
        s.block(TAN[2], [x, z, l + 0.12, w + 0.12], seat - 0.14, seat);
        if s.full() {
            let n = (l.max(w) / 0.3) as usize;
            for i in 0..n {
                let t = ((i as f32 + 0.5) / n as f32 - 0.5) * l.max(w);
                let at = if l > w {
                    Vec2::new(x + t, z)
                } else {
                    Vec2::new(x, z + t)
                };
                let size = if l > w {
                    Vec2::new(0.16, w)
                } else {
                    Vec2::new(l, 0.16)
                };
                s.m.part(TAN[i % 3]).cuboid(
                    point(at, (floor + seat - 0.14) / 2.),
                    Vec3::new(size.x, seat - 0.14 - floor, size.y),
                    Quat::IDENTITY,
                );
            }
        }
    }
    // The beams, the sloping eaves and the flat roof.
    let beam = head + 0.3;
    for (x, z, l, w) in [
        (EAST, HALL - 2.65, 6., 0.46),
        (EAST, HALL + 2.65, 6., 0.46),
        (EAST - 2.65, HALL, 0.46, 5.),
        (EAST + 2.65, HALL, 0.46, 5.),
        (EAST - 0.94, HALL, 0.4, 5.),
        (EAST + 0.94, HALL, 0.4, 5.),
    ] {
        s.block(RED[2], [x, z, l, w], head, beam);
    }
    s.taper(
        EAVES[1],
        [EAST, HALL, 7.7, 7.5],
        beam,
        beam + 0.34,
        [6.1, 6.1],
    );
    let roof = beam + 0.5;
    s.block(RED[0], [EAST, HALL, 6.2, 6.2], beam + 0.3, roof);
    if age < Age::Renewed {
        return;
    }
    parapet(s, roof);
    // A small domed kiosk over the way in, and a larger one against the tower.
    kiosk(s, [EAST, HALL - 2.1], roof, 1.1, 1.25);
    let z = HALL + 2.7;
    s.block(PLASTER, [EAST, z, 2.3, 1.7], roof, roof + 1.15);
    s.block(DARK, [EAST, z - 0.8, 1.2, 0.16], roof + 0.1, roof + 0.95);
    s.block(SOOT, [EAST, z, 2.6, 2.], roof + 1.15, roof + 1.3);
    s.dome_on(SOOT, [EAST, z], roof + 1.3, 1.08, 1.15);
    finial(s, TAN[0], [EAST, z], roof + 2.4, 1.);
}

/// The plastered parapet: a rail with a row of round-topped merlons.
fn parapet(s: &mut Site, y: f32) {
    let half = 3.05;
    for (x, z, l, w) in [
        (EAST, HALL - half, 6.4, 0.24),
        (EAST - half, HALL, 0.24, 6.4),
        (EAST + half, HALL, 0.24, 6.4),
    ] {
        s.block(PLASTER, [x, z, l, w], y, y + 0.5);
        let n = s.steps(13, 0, 0);
        for i in 0..n {
            let t = ((i as f32 + 0.5) / n as f32 - 0.5) * 6.3;
            let (along, thick) = if l > w {
                (Vec3::X, Vec3::Z)
            } else {
                (Vec3::Z, Vec3::X)
            };
            let mid = Vec3::new(x, y + 0.5, z) + along * t;
            let top = [
                [-0.2, 0.],
                [0.2, 0.],
                [0.2, 0.18],
                [0.09, 0.36],
                [-0.09, 0.36],
                [-0.2, 0.18],
            ];
            let ring = |d: f32| top.map(|[u, v]| mid + along * u + Vec3::Y * v + thick * d);
            let (front, back) = (ring(-0.1), ring(0.1));
            let b = s.m.part(PLASTER);
            face(b, &front, -thick);
            face(b, &back, thick);
            for k in 1..6 {
                let j = (k + 1) % 6;
                let side = [front[k], front[j], back[j], back[k]];
                face(
                    b,
                    &side,
                    side.iter().sum::<Vec3>() / 4. - mid - Vec3::Y * 0.12,
                );
            }
        }
        s.m.collide(Vec3::new(x, y + 0.42, z), Vec3::new(l, 0.84, w));
    }
}

/// Four posts under a dome.
fn kiosk(s: &mut Site, [x, z]: [f32; 2], y: f32, wide: f32, tall: f32) {
    s.block(PLASTER, [x, z, wide + 0.3, wide + 0.3], y, y + 0.55);
    let foot = y + 0.55;
    for (i, j) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let at = [x + i * wide * 0.42, z + j * wide * 0.42, 0.18, 0.18];
        s.block(PLASTER, at, foot, foot + tall * 0.6);
    }
    let eaves = foot + tall * 0.6;
    s.block(
        TAN[1],
        [x, z, wide + 0.45, wide + 0.45],
        eaves,
        eaves + 0.12,
    );
    s.dome_on(SOOT, [x, z], eaves + 0.12, wide * 0.56, wide * 0.62);
    finial(s, TAN[0], [x, z], eaves + 0.1 + wide * 0.62, 0.7);
}

/// Shiva and Parvati on their bull, in the dark of the sanctum's door.
fn divine_couple(s: &mut Site, age: Age, wide: f32) {
    let front = TOWER - wide / 2. - 0.16;
    let floor = if age == Age::Open { DAIS } else { DAIS + 0.2 };
    let tall = if age == Age::Open { 1.7 } else { 2.1 };
    s.block(DARK, [EAST, front + 0.03, 1.15, 0.12], floor, floor + tall);
    for side in [-1., 1.] {
        s.block(
            TAN[2],
            [EAST + side * 0.74, front, 0.34, 0.34],
            floor,
            floor + tall,
        );
    }
    s.block(
        TAN[0],
        [EAST, front, 1.9, 0.4],
        floor + tall,
        floor + tall + 0.3,
    );
    s.block(TAN[1], [EAST, front - 0.12, 1.1, 0.42], floor, floor + 0.35);
    let y = floor + 0.35;
    if s.full() {
        let ride = bull();
        s.m.smooth_part(SEATED[1]).append_with(&ride, |p| {
            Vec3::new(EAST - p.x * 2.6, y + p.y * 2.2, front - 0.14 - p.z * 2.2)
        });
    }
    for (x, tall, arms, luck) in [(-0.13, 1.05, 4, 790), (0.17, 0.9, 2, 791)] {
        Stand {
            feet: Vec3::new(EAST + x, y + 0.17, front - 0.12),
            toward: Vec2::NEG_Y,
            tall,
        }
        .set(
            s,
            SEATED[1],
            &Carved {
                pose: Pose::Seat,
                head: Head::Woman,
                arms,
                mount: Mount::Block,
                luck,
                hurt: Hurt::Whole,
                lean: true,
            },
        );
    }
}

/// The plastered pavilion of the bull before the hall, and the two flag poles beside it.
fn bull_pavilion(s: &mut Site) {
    let (x, z) = (EAST + 0.2, -5.3);
    let base = DAIS + 1.05;
    s.block(EAVES[2], [x, z, 2.7, 2.7], DAIS, base);
    let head = base + 1.45;
    for i in 0..4 {
        for j in 0..4 {
            if (i == 0 || i == 3) || (j == 0 || j == 3) {
                let at = |k: i32| (k as f32 - 1.5) * 0.74;
                s.block(PLASTER, [x + at(i), z + at(j), 0.2, 0.2], base, head);
            }
        }
    }
    s.block(PLASTER, [x, z, 2.6, 2.6], head, head + 0.26);
    s.taper(SOOT, [x, z, 3.5, 3.5], head + 0.26, head + 0.62, [2.5, 2.5]);
    s.taper(SOOT, [x, z, 2.5, 2.5], head + 0.62, head + 1.3, [0.2, 0.9]);
    if s.full() {
        let ride = bull();
        s.m.smooth_part(SEATED[1]).append_with(&ride, |p| {
            Vec3::new(x + p.z * 4., base + p.y * 3.6, z - p.x * 4.)
        });
    }
    for (dx, dz, tall) in [(-0.6, -1.6, 7.2), (-0.1, -1.9, 6.4)] {
        let foot = Vec3::new(EAST + dx, DAIS, HALL - 3.4 + dz * 0.6);
        let tip = foot + Vec3::Y * tall;
        s.beam(SOOT, foot, tip, 0.035);
        if s.near() {
            s.m.flags.push(
                timefly_landmarks_kit::flags::Flag::new(
                    tip - Vec3::Y * 0.2,
                    0.6,
                    1.3,
                    0.04,
                    timefly_landmarks_kit::flags::Pattern::Solid(FLAG),
                )
                .with_shape(timefly_landmarks_kit::flags::Shape::Pennant),
            );
        }
    }
}

/// The painted rail that keeps visitors off the plinth, open before the doors.
fn rails(s: &mut Site) {
    let r = INNER - 0.32;
    for i in 0..BAYS {
        if open(i) {
            continue;
        }
        let at = |t: f32| Vec2::from_angle(START + BAY * (i as f32 + t)) * r;
        let (p, q) = (at(0.), at(1.));
        if s.full() {
            if i % 2 == 0 {
                stone(
                    s.m.part(RAIL),
                    p.normalize(),
                    [r - 0.04, r + 0.04],
                    [0.08; 2],
                    [COURT, COURT + 0.98],
                    [true, true, false],
                );
            }
            for up in [0.5, 0.9] {
                wire(
                    s.m.part(RAIL),
                    point(p, COURT + up),
                    point(q, COURT + up),
                    0.024,
                );
            }
        }
        for up in [0.5, 0.9] {
            s.m.colliders.push(crate::models::Collider {
                shell: None,
                yaw: -middle(i),
                centre: point((p + q) / 2., COURT + up),
                half: Vec3::new(0.03, 0.03, r * BAY / 2.),
            });
        }
    }
}
