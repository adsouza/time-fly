//! People sitting on bus shelter benches waiting for a bus.
//!
//! Each shelter with a bench seats 0–3 commuters deterministically from its position and year.
//! Seated bodies and plain props are merged into one mesh (`bodies`) drawn with `daylit()`, while
//! each head is returned separately so the shell can turn it toward the fly via `head_on`.
//! Printed newspaper words and book covers are emitted as separate UV-mapped meshes keyed by
//! [`Print`] so `prints::lay` can attach the regional sheets.

use bevy_math::{Quat, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_geom::taper;
use timefly_people::figure::{self, Pose};
use timefly_people::newspaper::{Newspaper, Piece, Words};
use timefly_people::{
    Baby, Gaze, Hat, Head, Headgear, Layers, Look, Mind, Rgb, Room, Surface, roll,
};
use timefly_wording::books::{self, Binding, Print};
use timefly_wording::newspapers::{self, edition, opens_from_right};
use timefly_wording::street_signs::StreetVoice;

use super::{BENCH_TOP_Y_M, BENCH_X_M};
use crate::buses::Locals;
use crate::sitters::{self, Dress, pick};

/// How far off (m) people seated at a bus shelter are drawn.
pub const WAITERS_M: f32 = 165.0;

/// Seat slot offsets along the shelter's bench (`z`, m).
const SLOTS: [f32; 3] = [-0.82, 0.0, 0.82];
/// Height of the hips above the bench top (m).
const LAP_M: f32 = 0.075;
/// Height of the ankles above the sidewalk (m), placing soles on `y = 0`.
const ANKLE_M: f32 = 0.075;
/// First year commuters hold phones at stops.
const PHONES_FROM: CalendarYear = CalendarYear(2008);

const HATS_MODERN: [Rgb; 6] = [
    [40, 44, 54],
    [138, 48, 44],
    [54, 78, 62],
    [118, 108, 92],
    [60, 82, 120],
    [164, 152, 134],
];
const BAGS: [Rgb; 5] = [
    [68, 50, 38],
    [42, 46, 56],
    [82, 74, 58],
    [108, 54, 46],
    [54, 74, 68],
];
const PAPER: Rgb = [242, 236, 222];
const PLAIN_BOOK: Rgb = [126, 40, 38];
const WHITE: Rgb = [255; 3];
const PHONE_BODY: Rgb = [28, 30, 36];
const PHONE_SCREEN: Rgb = [204, 218, 232];

/// People waiting on a bus shelter's bench, in shelter-local space (`+x` faces the street,
/// `y = 0` is the sidewalk, `z` runs along the bench).
pub struct ShelterWaiters {
    /// Merged seated bodies and plain props (phones, bags, plain newspaper/book parts),
    /// drawn with `daylit()`.
    pub bodies: Mesh,
    /// Heads in shelter-local space (`yaw = 0.0`), spawned via `head_on`.
    pub heads: Vec<Head>,
    /// Printed newspaper masthead/headlines mesh, if anyone is reading a paper.
    pub news: Option<(Print, Mesh)>,
    /// Printed book front-cover mesh, if anyone is reading a book.
    pub covers: Option<(Print, Mesh)>,
}

/// What a waiting commuter is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Activity {
    Watch,
    Phone,
    Newspaper,
    Book,
}

fn spatial_seed(stop_at: Vec3, year: CalendarYear) -> u64 {
    let x = (stop_at.x * 2.0).round() as i64 as u64;
    let z = (stop_at.z * 2.0).round() as i64 as u64;
    let y = year.get() as i64 as u64;
    let mut h = x
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(z.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(y.wrapping_mul(0x94D0_49BB_1331_11EB))
        ^ 0xB057_05E7;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

fn chosen_slots(seed: u64) -> Vec<f32> {
    let r = roll(seed, 1);
    if r < 0.20 {
        Vec::new()
    } else if r < 0.62 {
        let i = (roll(seed, 2) * 3.0) as usize % 3;
        vec![SLOTS[i]]
    } else if r < 0.90 {
        if roll(seed, 3) < 0.75 {
            vec![SLOTS[0], SLOTS[2]]
        } else if roll(seed, 4) < 0.5 {
            vec![-0.78, -0.04]
        } else {
            vec![0.04, 0.78]
        }
    } else {
        SLOTS.to_vec()
    }
}

fn street_dress(look: &Look, year: CalendarYear, seed: u64) -> Dress {
    let mut dress = sitters::casual(look, year.into(), seed);
    if year >= CalendarYear(1950) {
        // Commuters often wear long sleeves (jackets/sweaters) as well as short-sleeved shirts.
        if roll(seed, 51) < 0.60 {
            dress.clothes.sleeves = 0.90;
        }
        let hat = roll(seed, 52);
        if hat < 0.14 {
            dress.worn = Headgear::new(Hat::Peak, pick(seed, 53, &HATS_MODERN));
        } else if hat < 0.24 {
            dress.worn = Headgear::new(Hat::Knit, pick(seed, 53, &HATS_MODERN));
        }
    }
    dress
}

fn activity(seed: u64, year: CalendarYear, has_voice: bool) -> Activity {
    let r = roll(seed, 61);
    if year >= PHONES_FROM {
        if r < 0.35 {
            Activity::Watch
        } else if r < 0.65 {
            Activity::Phone
        } else if r < 0.83 && has_voice {
            Activity::Newspaper
        } else {
            Activity::Book
        }
    } else if r < 0.45 {
        Activity::Watch
    } else if r < 0.75 && has_voice {
        Activity::Newspaper
    } else {
        Activity::Book
    }
}

fn shaded(piece: &Piece) -> Rgb {
    let by = piece.light.powf(1.0 / 2.2);
    piece.colour.map(|c| (f32::from(c) * by).round() as u8)
}

fn draw_phone(l: &mut Layers, hips: Vec3) {
    let tilt = Quat::from_rotation_z(-0.55);
    let mid = hips + Vec3::new(0.295, 0.285, 0.0);
    l.on(Surface::Plain, PHONE_BODY)
        .cuboid(mid, Vec3::new(0.009, 0.145, 0.072), tilt);
    l.on(Surface::Plain, PHONE_SCREEN).cuboid(
        mid - tilt * Vec3::X * 0.004,
        Vec3::new(0.004, 0.13, 0.062),
        tilt,
    );
}

fn draw_newspaper(
    bodies: &mut Layers,
    news_layers: &mut Layers,
    hips: Vec3,
    voice: StreetVoice,
    year: YearCe,
    seed: u64,
) {
    let tabloid = roll(seed, 65) < 0.45;
    let held = Newspaper {
        tabloid,
        spine: hips + Vec3::new(0.33, 0.40, 0.0),
        fold: 0.42,
        lean: 0.22,
        from_right: opens_from_right(voice),
        pick: (16.0 * roll(seed, 66)) as usize,
    };
    let (plain, words) = held.draw();
    for piece in &plain {
        bodies
            .on(Surface::Plain, shaded(piece))
            .add(&piece.corners, &[[0, 3, 2], [0, 2, 1]]);
    }
    let paper = edition(voice, year, tabloid, seed);
    for (which, piece) in &words {
        let uv = newspapers::corners(match which {
            Words::Name => paper.name,
            Words::Front => paper.front,
            Words::Inside => paper.inside,
        });
        let paint = (Surface::Plain, shaded(piece));
        news_layers.combed(paint, [1, 1], |across, row| {
            let k = [[1, 0], [2, 3]][row][usize::from(across > 0.5)];
            (piece.corners[k], uv[k].into())
        });
    }
}

fn draw_book(
    bodies: &mut Layers,
    cover_layers: &mut Layers,
    hands: [Vec3; 2],
    voice: Option<StreetVoice>,
    year: YearCe,
    seed: u64,
) -> Option<Print> {
    let binding = Binding::of(year);
    let book = voice.and_then(|shelf| Some((shelf, books::cover(shelf, year, seed)?)));
    let boards = book.map_or(PLAIN_BOOK, |(shelf, cell)| {
        board_colour(shelf, cell, binding)
    });
    let mid = hands[0].midpoint(hands[1]) + Vec3::new(0.065, 0.075, 0.0);
    let tilt = Quat::from_rotation_z(-0.62);
    let spine = Vec3::new(0.006, 0.205, 0.014);
    bodies
        .of(boards)
        .cuboid(mid + tilt * Vec3::X * 0.0185, spine, tilt);
    for side in [-1.0_f32, 1.0] {
        let turn = tilt * Quat::from_rotation_y(-0.22 * side);
        let half = |x: f32| mid + turn * Vec3::new(x, 0.0, 0.0) + tilt * Vec3::Z * side * 0.066;
        let page = Vec3::new(0.012, 0.19, 0.13);
        bodies
            .on(Surface::Plain, PAPER)
            .cuboid(half(-0.008), page, turn);
        let cover = Vec3::new(0.006, 0.205, 0.14);
        bodies.of(boards).cuboid(half(0.002), cover, turn);
        let Some((_, cell)) = book.filter(|(s, _)| (side > 0.0) == opens_from_right(*s)) else {
            continue;
        };
        let uv = books::corners(cell);
        cover_layers.combed((Surface::Plain, WHITE), [1, 1], |across, row| {
            let k = [[1, 0], [2, 3]][row][usize::from(across > 0.5)];
            let y = [0.5, -0.5][row] * cover.y;
            let at = Vec3::new(0.0, y, (across - 0.5) * cover.z);
            (half(0.0055) + turn * at, uv[k].into())
        });
    }
    book.map(|(shelf, _)| Print::Covers(shelf, binding))
}

fn board_colour(shelf: StreetVoice, cell: u8, binding: Binding) -> Rgb {
    books::board(shelf, cell, binding)
}

fn draw_bag(bodies: &mut Layers, bag_x: f32, bag_z: f32, seed: u64) {
    let colour = pick(seed, 75, &BAGS);
    let body = Vec3::new(bag_x, 0.15, bag_z);
    bodies
        .of(colour)
        .cuboid(body, Vec3::new(0.26, 0.30, 0.12), Quat::IDENTITY);
    bodies.on(Surface::Plain, colour).cuboid(
        Vec3::new(bag_x, 0.325, bag_z),
        Vec3::new(0.11, 0.05, 0.025),
        Quat::IDENTITY,
    );
}

fn waiting_hands(seat: Vec3, seed: u64) -> [Vec3; 2] {
    let variant = roll(seed, 62);
    if variant < 0.65 {
        [
            seat + Vec3::new(0.26, 0.16, -0.13),
            seat + Vec3::new(0.26, 0.16, 0.13),
        ]
    } else if variant < 0.825 {
        [
            seat + Vec3::new(0.04, 0.04, -0.24),
            seat + Vec3::new(0.26, 0.16, 0.13),
        ]
    } else {
        [
            seat + Vec3::new(0.26, 0.16, -0.13),
            seat + Vec3::new(0.04, 0.04, 0.24),
        ]
    }
}

fn waiting_gaze(seed: u64) -> Gaze {
    let r = roll(seed, 63);
    if r < 0.35 {
        Gaze {
            right: -(0.35 + 0.30 * roll(seed, 64)),
            up: 0.0,
        }
    } else if r < 0.70 {
        Gaze {
            right: 0.35 + 0.30 * roll(seed, 64),
            up: 0.0,
        }
    } else {
        Gaze {
            right: (roll(seed, 64) - 0.5) * 0.24,
            up: 0.0,
        }
    }
}

struct ShelterWork<'a> {
    all_bodies: Layers,
    news_layers: Layers,
    cover_layers: Layers,
    news_print: Option<Print>,
    cover_print: Option<Print>,
    heads: Vec<Head>,
    locals: &'a Locals,
    voice: Option<StreetVoice>,
    year_ce: YearCe,
}

impl ShelterWork<'_> {
    fn seat_commuter(&mut self, i: usize, z: f32, zs: &[f32], seed: u64) {
        let folk = self.locals.folk();
        let person_seed = seed.wrapping_add((i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let look = Look::new(person_seed, folk);
        let baby = Baby::of(&look, folk, person_seed, Room::SEATED);
        let mut dress = street_dress(&look, self.locals.year, person_seed);
        dress.clothes.baby = baby;

        let seat = Vec3::new(BENCH_X_M, BENCH_TOP_Y_M, z);
        let hips = seat + Vec3::new(0.0, LAP_M, 0.0);
        let lean = 0.01 + 0.04 * roll(person_seed, 55);
        let trunk = 0.51 * look.tall();
        let high = (trunk * trunk - lean * lean).sqrt().min(trunk);
        let neck = hips + Vec3::new(-lean, high, 0.0);
        let foot_x = seat.x + 0.39 + 0.08 * roll(person_seed, 56);
        let foot_z = 0.10 + 0.03 * roll(person_seed, 57);
        let ankles = [
            Vec3::new(foot_x, ANKLE_M, z - foot_z),
            Vec3::new(foot_x, ANKLE_M, z + foot_z),
        ];

        let (hands, rest) = self.choose_hands(seat, hips, baby, person_seed);
        if baby.is_none() && roll(person_seed, 74) < 0.35 {
            place_bag(&mut self.all_bodies, seat.x + 0.26, i, z, zs, person_seed);
        }

        let pose = Pose {
            hips,
            neck,
            hands,
            ankles,
            knees: Vec3::new(1.0, 1.0, 0.0),
            size: 1.0,
        };
        let mut l = figure::body(&look, &dress.clothes, &pose);
        if dress.robe {
            let skirt = l.of(dress.clothes.shirt);
            taper(
                skirt,
                seat + Vec3::new(0.0, 0.08, 0.0),
                seat + Vec3::new(0.43, 0.07, 0.0),
                0.16,
                0.14,
            );
            taper(
                skirt,
                seat + Vec3::new(0.43, 0.10, 0.0),
                seat + Vec3::new(0.45, -0.27, 0.0),
                0.15,
                0.17,
            );
        }
        self.all_bodies.append_with(&l, |p| p);
        self.heads.push(Head {
            yaw: 0.0,
            mind: Mind::new(person_seed, rest),
            ..Head::new(look, dress.worn, neck, person_seed)
        });
    }

    fn choose_hands(
        &mut self,
        seat: Vec3,
        hips: Vec3,
        baby: Option<Baby>,
        person_seed: u64,
    ) -> ([Vec3; 2], Gaze) {
        if let Some(b) = baby {
            let cradled = b
                .cradled()
                .map_or_else(|| waiting_hands(seat, person_seed), |h| h.map(|p| hips + p));
            return (
                cradled,
                Gaze {
                    right: 0.0,
                    up: -0.12,
                },
            );
        }
        match activity(person_seed, self.locals.year, self.voice.is_some()) {
            Activity::Watch => (waiting_hands(seat, person_seed), waiting_gaze(person_seed)),
            Activity::Phone => {
                let h = [
                    hips + Vec3::new(0.27, 0.27, -0.055),
                    hips + Vec3::new(0.27, 0.27, 0.055),
                ];
                draw_phone(&mut self.all_bodies, hips);
                (
                    h,
                    Gaze {
                        right: 0.0,
                        up: -0.45,
                    },
                )
            }
            Activity::Newspaper => {
                let v = self.voice.expect("checked has_voice");
                let tabloid = roll(person_seed, 65) < 0.45;
                let (x, y, half_z) = if tabloid {
                    (0.24, 0.39, 0.23)
                } else {
                    (0.23, 0.40, 0.31)
                };
                let h = [
                    hips + Vec3::new(x, y, -half_z),
                    hips + Vec3::new(x, y, half_z),
                ];
                draw_newspaper(
                    &mut self.all_bodies,
                    &mut self.news_layers,
                    hips,
                    v,
                    self.year_ce,
                    person_seed,
                );
                self.news_print = Some(Print::News(v));
                (
                    h,
                    Gaze {
                        right: 0.0,
                        up: -0.38,
                    },
                )
            }
            Activity::Book => {
                let h = [
                    hips + Vec3::new(0.27, 0.26, -0.12),
                    hips + Vec3::new(0.27, 0.26, 0.12),
                ];
                if let Some(p) = draw_book(
                    &mut self.all_bodies,
                    &mut self.cover_layers,
                    h,
                    self.voice,
                    self.year_ce,
                    person_seed,
                ) {
                    self.cover_print = Some(p);
                }
                (
                    h,
                    Gaze {
                        right: 0.0,
                        up: -0.38,
                    },
                )
            }
        }
    }
}

fn place_bag(bodies: &mut Layers, bag_x: f32, i: usize, z: f32, zs: &[f32], person_seed: u64) {
    let side = if roll(person_seed, 76) < 0.5 {
        -1.0_f32
    } else {
        1.0
    };
    for s in [side, -side] {
        let bag_z = z + s * 0.30;
        let clear_end = bag_z.abs() < 1.62;
        let clear_others = zs
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .all(|(_, &oz)| (oz - bag_z).abs() >= 0.40);
        if clear_end && clear_others {
            draw_bag(bodies, bag_x, bag_z, person_seed);
            break;
        }
    }
}

/// Builds the people waiting on the bench of a bus shelter at `stop_at`, or `None` when empty.
pub fn shelter(
    stop_at: Vec3,
    locals: &Locals,
    voice: Option<StreetVoice>,
) -> Option<ShelterWaiters> {
    let seed = spatial_seed(stop_at, locals.year);
    let slots = chosen_slots(seed);
    if slots.is_empty() {
        return None;
    }
    let zs: Vec<f32> = slots
        .iter()
        .enumerate()
        .map(|(i, &slot)| slot + (roll(seed, 10 + i as u64) - 0.5) * 0.06)
        .collect();
    let mut work = ShelterWork {
        all_bodies: Layers::default(),
        news_layers: Layers::default(),
        cover_layers: Layers::default(),
        news_print: None,
        cover_print: None,
        heads: Vec::with_capacity(slots.len()),
        locals,
        voice,
        year_ce: locals.year.into(),
    };
    for (i, &z) in zs.iter().enumerate() {
        work.seat_commuter(i, z, &zs, seed);
    }

    let news = work
        .news_print
        .map(|p| (p, work.news_layers.mesh()))
        .filter(|(_, m)| m.count_vertices() > 0);
    let covers = work
        .cover_print
        .map(|p| (p, work.cover_layers.mesh()))
        .filter(|(_, m)| m.count_vertices() > 0);
    Some(ShelterWaiters {
        bodies: work.all_bodies.mesh(),
        heads: work.heads,
        news,
        covers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;
    use timefly_core::transport::buses::carts::Garb;
    use timefly_people::{HEAD_M, Skins};

    fn locals(year: i32) -> Locals {
        Locals {
            garb: Garb::Cap,
            year: CalendarYear(year),
            skins: Skins::EVERYONE,
        }
    }

    fn positions(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return Vec::new();
        };
        v.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn occupancy_and_spacing_across_stops() {
        let l = locals(2026);
        let mut empty = 0;
        let mut counts = [0usize; 4];
        for k in 0..100 {
            let at = Vec3::new(k as f32 * 23.0, 0.0, (k * 7) as f32 * 11.0);
            let slots = chosen_slots(spatial_seed(at, l.year));
            counts[slots.len()] += 1;
            for (i, a) in slots.iter().enumerate() {
                for b in &slots[..i] {
                    assert!((a - b).abs() >= 0.65, "stop {k}: {a} vs {b}");
                }
            }
            let built = shelter(at, &l, Some(StreetVoice::AmericanEnglish));
            assert_eq!(built.is_none(), slots.is_empty());
            if built.is_none() {
                empty += 1;
            }
        }
        assert!(empty > 5 && empty < 40, "empty={empty} counts={counts:?}");
        assert!(counts[1] + counts[2] + counts[3] > 60, "{counts:?}");
    }

    #[test]
    fn sitters_fit_inside_shelter_and_under_roof() {
        let l = locals(2026);
        let mut tested = 0;
        for k in 0..60 {
            let at = Vec3::new(k as f32 * 17.0, 0.0, k as f32 * 31.0);
            let Some(w) = shelter(at, &l, Some(StreetVoice::AmericanEnglish)) else {
                continue;
            };
            tested += 1;
            for head in &w.heads {
                assert!(head.neck.y + HEAD_M < 2.35, "{}", head.neck);
                assert!(head.neck.x > -0.68 && head.neck.x < 0.70, "{}", head.neck);
                assert!(head.neck.z.abs() < 1.75, "{}", head.neck);
            }
            for p in positions(&w.bodies) {
                assert!(p.x >= -0.68 && p.x <= 0.70, "x out of bounds: {p}");
                assert!(p.z.abs() < 1.75, "z out of bounds: {p}");
                assert!((-0.02..=2.30).contains(&p.y), "y out of bounds: {p}");
            }
        }
        assert!(tested > 20, "{tested}");
    }

    #[test]
    fn every_hand_reaches_its_shoulder() {
        for year in [1929, 1991, 2026] {
            let y = CalendarYear(year);
            let folk = locals(year).folk();
            for seed in 0..80u64 {
                let look = Look::new(seed, folk);
                let seat = Vec3::new(BENCH_X_M, BENCH_TOP_Y_M, 0.0);
                let hips = seat + Vec3::new(0.0, LAP_M, 0.0);
                let lean = 0.05;
                let trunk = 0.51 * look.tall();
                let high = (trunk * trunk - lean * lean).sqrt().min(trunk);
                let neck = hips + Vec3::new(-lean, high, 0.0);
                let pose = Pose {
                    hips,
                    neck,
                    hands: [Vec3::ZERO; 2],
                    ankles: [Vec3::ZERO; 2],
                    knees: Vec3::new(1.0, 1.0, 0.0),
                    size: 1.0,
                };
                let torso = pose.torso(look.build);
                let candidates = [
                    waiting_hands(seat, seed),
                    [
                        hips + Vec3::new(0.27, 0.27, -0.055),
                        hips + Vec3::new(0.27, 0.27, 0.055),
                    ],
                    [
                        hips + Vec3::new(0.23, 0.40, -0.31),
                        hips + Vec3::new(0.23, 0.40, 0.31),
                    ],
                    [
                        hips + Vec3::new(0.27, 0.26, -0.12),
                        hips + Vec3::new(0.27, 0.26, 0.12),
                    ],
                ];
                for hands in candidates {
                    for (side, hand) in [-1.0, 1.0].into_iter().zip(hands) {
                        assert!(
                            torso.shoulder(side).distance(hand) < figure::ARM_M,
                            "year={year} seed={seed} side={side}"
                        );
                    }
                }
                if y < PHONES_FROM {
                    assert_ne!(activity(seed, y, true), Activity::Phone);
                }
            }
        }
    }

    #[test]
    fn phones_appear_only_in_modern_years_and_prints_have_valid_uvs() {
        let phones_in = |year| {
            (0..200u64)
                .filter(|&s| activity(s, CalendarYear(year), true) == Activity::Phone)
                .count()
        };
        assert_eq!(phones_in(1991), 0);
        assert!(phones_in(2026) > 30);

        let mut saw_news = false;
        let mut saw_covers = false;
        let l = locals(2026);
        for k in 0..80 {
            let at = Vec3::new(k as f32 * 13.0, 0.0, k as f32 * 29.0);
            let Some(w) = shelter(at, &l, Some(StreetVoice::AmericanEnglish)) else {
                continue;
            };
            for (_, mesh) in w.news.iter().chain(w.covers.iter()) {
                assert!(mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some());
                assert!(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
                if let Some(VertexAttributeValues::Float32x3(normals)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                {
                    for n in normals {
                        let len = Vec3::from(*n).length();
                        assert!((len - 1.0).abs() < 0.02, "bad normal {n:?}");
                    }
                }
            }
            saw_news |= w.news.is_some();
            saw_covers |= w.covers.is_some();
        }
        assert!(saw_news, "expected some newspaper readers");
        assert!(saw_covers, "expected some book readers");
    }
}
