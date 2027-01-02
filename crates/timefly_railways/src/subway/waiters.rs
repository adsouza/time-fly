//! Commuters sitting on metro and elevated station benches waiting for trains.
//!
//! Uses the same historical wardrobes and city demographics as train riders
//! ([`super::trains::riders`]), emitting one merged body mesh, separate [`Head`] values so the
//! shell turns them toward a nearby fly, and optional printed newspaper/book meshes dimmed by
//! `light` (`Light::WALL` underground, `1.0` outdoors).

use bevy_math::{Quat, Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::transport::subway::City;
use timefly_geom::taper;
use timefly_people::figure::{self, Clothes, Pose};
use timefly_people::newspaper::{Newspaper, SHEET, Words};
use timefly_people::{Gaze, Head, Headgear, Layers, Mind, Rgb, Surface, roll};
use timefly_wording::books::{self, Binding, Print};
use timefly_wording::newspapers::{self, edition, opens_from_right};
use timefly_wording::street_signs::StreetVoice;

use super::Era;
use super::boarding::{self, BenchSlot, CommuterRig, RiggedWaiter};
use super::paint::{Paint, dim, rgb};
use super::trains::riders::{Rider, SEAT_HIGH_M, hex, press};

const MAX_MOVERS: usize = 10;
const PHONES_FROM: CalendarYear = CalendarYear(2008);
const LAP_M: f32 = 0.075;
const ANKLE_M: f32 = 0.075;
const BAGS: [Rgb; 5] = [
    [68, 50, 38],
    [42, 46, 56],
    [82, 74, 58],
    [108, 54, 46],
    [54, 74, 68],
];
const PAPER: Rgb = [242, 236, 222];
const PLAIN_BOOK: Rgb = [126, 40, 38];
const PHONE_BODY: Rgb = [28, 30, 36];
const PHONE_SCREEN: Rgb = [204, 218, 232];

/// A platform bench where commuters may sit waiting for a train.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bench {
    /// Middle of the bench's top surface (m, in station-local space).
    pub at: Vec3,
    /// Unit direction along the bench's length (in XZ).
    pub along: Vec2,
    /// Half-length of the bench along `along` (m).
    pub half_len: f32,
    /// Fixed horizontal facing normal (toward the track) for a side platform,
    /// or `None` for an island bench where either side faces a track.
    pub face: Option<Vec2>,
}

/// The people seated on a station's platform benches, in station-local metres.
pub struct PlatformPeople {
    /// Merged seated bodies + plain props (phones, bags, plain paper/book parts),
    /// rendered with `lamplit()` underground and `daylit()` on elevated platforms.
    pub bodies: Mesh,
    /// Heads in station-local space, spawned via `head_on`.
    pub heads: Vec<Head>,
    /// Printed newspaper masthead/headlines mesh + print sheet key.
    pub news: Option<(Print, Mesh)>,
    /// Printed book front-cover mesh + print sheet key.
    pub covers: Option<(Print, Mesh)>,
    /// Every clear bench seat on the station's platforms (in station-local space).
    pub slots: Vec<BenchSlot>,
    /// Indices into `slots` that begin empty so alighting commuters can refill them.
    pub empty_slots: Vec<usize>,
    /// Initial seated commuters emitted as articulated rigs that can stand and board trains.
    pub movers: Vec<RiggedWaiter>,
    /// Column and pier centres (in station-local XZ) to steer clear of when walking.
    pub posts: Vec<Vec2>,
    /// City demographics used when generating alighting commuters.
    pub city: City,
    /// Era used when generating alighting commuters.
    pub era: Era,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Activity {
    Watch,
    Phone,
    Newspaper,
    Book,
}

fn bench_seed(stop: &str, bench_idx: usize, year: CalendarYear) -> u64 {
    let base = stop.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        h.wrapping_mul(0x100_0000_01b3) ^ u64::from(b)
    });
    let mut h = base
        .wrapping_add((bench_idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add((year.get() as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

fn slots_for(half_len: f32) -> &'static [f32] {
    if half_len >= 0.85 {
        &[-0.48, 0.48]
    } else {
        &[0.0]
    }
}

fn activity(seed: u64, year: CalendarYear) -> Activity {
    let r = roll(seed, 41);
    if year >= PHONES_FROM {
        if r < 0.30 {
            Activity::Watch
        } else if r < 0.60 {
            Activity::Phone
        } else if r < 0.78 {
            Activity::Newspaper
        } else {
            Activity::Book
        }
    } else if r < 0.40 {
        Activity::Watch
    } else if r < 0.75 {
        Activity::Newspaper
    } else {
        Activity::Book
    }
}

fn srgb_linear([r, g, b]: Rgb) -> [f32; 3] {
    rgb(u32::from_be_bytes([0, r, g, b]))
}

fn shaded(colour: Rgb, piece_light: f32) -> Rgb {
    let by = piece_light.powf(1.0 / 2.2);
    colour.map(|c| (f32::from(c) * by).round() as u8)
}

fn waiting_hands(hips: Vec3, seed: u64) -> [Vec3; 2] {
    let seat_y = hips.y - LAP_M;
    let r = roll(seed, 42);
    if r < 0.65 {
        [
            Vec3::new(0.24, seat_y + 0.16, -0.13),
            Vec3::new(0.24, seat_y + 0.16, 0.13),
        ]
    } else if r < 0.825 {
        [
            Vec3::new(0.02, seat_y + 0.04, -0.24),
            Vec3::new(0.24, seat_y + 0.16, 0.13),
        ]
    } else {
        [
            Vec3::new(0.24, seat_y + 0.16, -0.13),
            Vec3::new(0.02, seat_y + 0.04, 0.24),
        ]
    }
}

fn waiting_gaze(seed: u64) -> Gaze {
    let r = roll(seed, 43);
    if r < 0.35 {
        Gaze {
            right: -(0.45 + 0.27 * roll(seed, 44)),
            up: 0.02,
        }
    } else if r < 0.70 {
        Gaze {
            right: 0.45 + 0.27 * roll(seed, 44),
            up: 0.02,
        }
    } else {
        Gaze {
            right: (roll(seed, 44) - 0.5) * 0.24,
            up: 0.02,
        }
    }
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

#[expect(clippy::too_many_arguments, reason = "local geometry builder")]
fn draw_newspaper(
    bodies: &mut Layers,
    news_paint: &mut Paint,
    origin: Vec3,
    turn: Quat,
    hips: Vec3,
    voice: StreetVoice,
    year: YearCe,
    seed: u64,
    light: f32,
) {
    let tabloid = roll(seed, 45) < 0.45;
    let held = Newspaper {
        tabloid,
        spine: hips + Vec3::new(0.33, 0.40, 0.0),
        fold: 0.42,
        lean: 0.22,
        from_right: opens_from_right(voice),
        pick: (16.0 * roll(seed, 46)) as usize,
    };
    let (plain, words) = held.draw();
    for piece in &plain {
        bodies
            .on(Surface::Plain, shaded(piece.colour, piece.light))
            .add(&piece.corners, &[[0, 3, 2], [0, 2, 1]]);
    }
    let paper = edition(voice, year, tabloid, seed);
    for (which, piece) in words {
        let cell = match which {
            Words::Name => paper.name,
            Words::Front => paper.front,
            Words::Inside => paper.inside,
        };
        let colour = dim(srgb_linear(SHEET), piece.light * light);
        let uv = newspapers::corners(cell);
        let corners =
            [0, 1, 2, 3].map(|k| (origin + turn * piece.corners[k], colour, uv[k].into()));
        news_paint.face(&corners, turn * piece.out);
    }
}

#[expect(clippy::too_many_arguments, reason = "local geometry builder")]
fn draw_book(
    bodies: &mut Layers,
    covers_paint: &mut Paint,
    origin: Vec3,
    turn: Quat,
    hands: [Vec3; 2],
    voice: StreetVoice,
    year: YearCe,
    seed: u64,
    light: f32,
) -> Option<Print> {
    let binding = Binding::of(year);
    let cell = books::cover(voice, year, seed);
    let boards = cell.map_or(PLAIN_BOOK, |c| books::board(voice, c, binding));
    let mid = hands[0].midpoint(hands[1]) + Vec3::new(0.065, 0.075, 0.0);
    let tilt = Quat::from_rotation_z(-0.62);
    let spine = Vec3::new(0.006, 0.205, 0.014);
    bodies
        .of(boards)
        .cuboid(mid + tilt * Vec3::X * 0.0185, spine, tilt);
    for side in [-1.0_f32, 1.0] {
        let turn_b = tilt * Quat::from_rotation_y(-0.22 * side);
        let half = |x: f32| mid + turn_b * Vec3::new(x, 0.0, 0.0) + tilt * Vec3::Z * side * 0.066;
        let page = Vec3::new(0.012, 0.19, 0.13);
        bodies
            .on(Surface::Plain, PAPER)
            .cuboid(half(-0.008), page, turn_b);
        let cover = Vec3::new(0.006, 0.205, 0.14);
        bodies.of(boards).cuboid(half(0.002), cover, turn_b);
        let Some(c) = cell.filter(|_| (side > 0.0) == opens_from_right(voice)) else {
            continue;
        };
        let uv = books::corners(c);
        let out_local = turn_b * Vec3::X;
        let corner = |k: usize, y: f32, z: f32| {
            let p = half(0.0055) + turn_b * Vec3::new(0.0, y * cover.y * 0.5, z * cover.z * 0.5);
            (origin + turn * p, dim(rgb(0xffffff), light), uv[k].into())
        };
        let corners = [
            corner(0, 1.0, 1.0),
            corner(1, 1.0, -1.0),
            corner(2, -1.0, -1.0),
            corner(3, -1.0, 1.0),
        ];
        covers_paint.face(&corners, turn * out_local);
    }
    cell.map(|_| Print::Covers(voice, binding))
}

fn draw_bag(bodies: &mut Layers, bag_z: f32, seed: u64) {
    let colour = BAGS[(roll(seed, 52) * BAGS.len() as f32) as usize % BAGS.len()];
    let body = Vec3::new(0.24, 0.15, bag_z);
    bodies
        .of(colour)
        .cuboid(body, Vec3::new(0.26, 0.30, 0.12), Quat::IDENTITY);
    bodies.on(Surface::Plain, colour).cuboid(
        Vec3::new(0.24, 0.325, bag_z),
        Vec3::new(0.11, 0.05, 0.025),
        Quat::IDENTITY,
    );
}

fn bag_side(single: bool, s_off: f32, turn: Quat, along: Vec2, seed: u64) -> f32 {
    if single {
        return if roll(seed, 53) < 0.5 { -1.0 } else { 1.0 };
    }
    // Place on the outer side away from the other bench slot.
    let right = turn * Vec3::Z;
    let same_dir = Vec2::new(right.x, right.z).dot(along) > 0.0;
    if (s_off < 0.0) != same_dir { 1.0 } else { -1.0 }
}

struct SeatWork<'a> {
    all_bodies: Layers,
    news_paint: Paint,
    covers_paint: Paint,
    has_news: bool,
    cover_print: Option<Print>,
    heads: Vec<Head>,
    slots: Vec<BenchSlot>,
    empty_slots: Vec<usize>,
    movers: Vec<RiggedWaiter>,
    rider_n: usize,
    voice: StreetVoice,
    city: City,
    era: Era,
    year_ce: YearCe,
    light: f32,
    clear: &'a dyn Fn(Vec3, Vec2) -> bool,
}

impl SeatWork<'_> {
    #[expect(clippy::too_many_arguments, reason = "local seat builder")]
    fn seat_commuter(
        &mut self,
        slot_idx: usize,
        origin: Vec3,
        face: Vec2,
        s_off: f32,
        along: Vec2,
        single: bool,
        sseed: u64,
    ) {
        let yaw = (-face.y).atan2(face.x);
        let turn = Quat::from_rotation_y(yaw);

        let Rider {
            seed: _,
            dress,
            look,
            baby,
        } = Rider::new(self.rider_n, self.era, self.city);
        self.rider_n += 1;

        let act = activity(sseed, self.era.year);
        if !dress.skirt
            && baby.is_none()
            && matches!(act, Activity::Watch | Activity::Phone)
            && self.movers.len() < MAX_MOVERS
        {
            // `sit_stand_pose` already pitches the neck down while seated with a phone.
            let rest = if act == Activity::Phone {
                Gaze {
                    right: 0.0,
                    up: 0.0,
                }
            } else {
                waiting_gaze(sseed)
            };
            let rig = boarding::build_rig(look, dress, sseed, rest, act == Activity::Phone);
            self.movers.push(RiggedWaiter {
                slot: slot_idx,
                rig,
                rest_gaze: rest,
                seed: sseed,
            });
            return;
        }

        let hips = Vec3::new(-0.02, SEAT_HIGH_M + LAP_M, 0.0);
        let lean = 0.04 * roll(sseed, 31);
        let trunk = 0.51 * look.tall();
        let high = (trunk * trunk - lean * lean).sqrt().min(trunk);
        let neck = hips + Vec3::new(-lean, high, 0.0);
        let foot_x = 0.39 + 0.07 * roll(sseed, 32);
        let foot_z = 0.10 + 0.03 * roll(sseed, 33);
        let ankles = [
            Vec3::new(foot_x, ANKLE_M, -foot_z),
            Vec3::new(foot_x, ANKLE_M, foot_z),
        ];

        let mut local_body = Layers::default();
        let (hands, rest) = self.choose_hands(&mut local_body, origin, turn, hips, baby, sseed);

        if baby.is_none() && roll(sseed, 51) < 0.35 {
            let side = bag_side(single, s_off, turn, along, sseed);
            let bag_local = Vec3::new(0.24, 0.0, side * 0.30);
            let bag_world = origin + turn * bag_local;
            if (self.clear)(bag_world, face) {
                draw_bag(&mut local_body, side * 0.30, sseed);
            }
        }

        let cloth = hex(dress.legs);
        let clothes = Clothes {
            legs: if dress.skirt { 0.45 } else { 1.0 },
            baby,
            ..Clothes::new(hex(dress.coat), cloth, hex(dress.shoes))
        };
        let pose = Pose {
            hips,
            neck,
            hands,
            ankles,
            knees: Vec3::new(1.0, 1.0, 0.0),
            size: 1.0,
        };
        let mut body = figure::body(&look, &clothes, &pose);
        if dress.skirt {
            let lap = Vec3::new(-0.04, SEAT_HIGH_M + 0.10, 0.0);
            let knee = Vec3::new(0.38, SEAT_HIGH_M + 0.07, 0.0);
            taper(body.of(cloth), lap, knee, 0.17, 0.16);
        }
        self.all_bodies.append_with(&body, |p| origin + turn * p);
        self.all_bodies
            .append_with(&local_body, |p| origin + turn * p);
        self.heads.push(Head {
            yaw,
            mind: Mind::new(sseed, rest),
            ..Head::new(
                look,
                Headgear::new(dress.hat.0, hex(dress.hat.1)),
                origin + turn * neck,
                sseed,
            )
        });
    }

    fn choose_hands(
        &mut self,
        local_body: &mut Layers,
        origin: Vec3,
        turn: Quat,
        hips: Vec3,
        baby: Option<timefly_people::Baby>,
        sseed: u64,
    ) -> ([Vec3; 2], Gaze) {
        if let Some(b) = baby {
            let cradled = b
                .cradled()
                .map_or_else(|| waiting_hands(hips, sseed), |h| h.map(|p| hips + p));
            return (
                cradled,
                Gaze {
                    right: 0.0,
                    up: -0.12,
                },
            );
        }
        match activity(sseed, self.era.year) {
            Activity::Watch => (waiting_hands(hips, sseed), waiting_gaze(sseed)),
            Activity::Phone => {
                let h = [
                    hips + Vec3::new(0.27, 0.27, -0.055),
                    hips + Vec3::new(0.27, 0.27, 0.055),
                ];
                draw_phone(local_body, hips);
                (
                    h,
                    Gaze {
                        right: 0.0,
                        up: -0.45,
                    },
                )
            }
            Activity::Newspaper => {
                let tabloid = roll(sseed, 45) < 0.45;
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
                    local_body,
                    &mut self.news_paint,
                    origin,
                    turn,
                    hips,
                    self.voice,
                    self.year_ce,
                    sseed,
                    self.light,
                );
                self.has_news = true;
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
                    local_body,
                    &mut self.covers_paint,
                    origin,
                    turn,
                    h,
                    self.voice,
                    self.year_ce,
                    sseed,
                    self.light,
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

/// Builds an articulated commuter rig for a passenger alighting from a train to refill a bench.
pub fn alighting_rig(seed: u64, city: City, era: Era) -> CommuterRig {
    let start = (seed % 10_000) as usize;
    let rest = waiting_gaze(seed);
    for step in 0..32 {
        let Rider {
            seed: rseed,
            dress,
            look,
            baby,
        } = Rider::new(start.wrapping_add(step), era, city);
        if !dress.skirt && baby.is_none() {
            return boarding::build_rig(look, dress, rseed, rest, false);
        }
    }
    let Rider {
        seed: rseed,
        dress,
        look,
        ..
    } = Rider::new(start, era, city);
    let plain_dress = super::trains::riders::Dress {
        coat: dress.coat,
        legs: dress.legs,
        skirt: false,
        shoes: dress.shoes,
        hat: dress.hat,
    };
    boarding::build_rig(look, &plain_dress, rseed, rest, false)
}

fn taken_slots(bseed: u64, half_len: f32) -> Vec<f32> {
    let r = roll(bseed, 1);
    let slots = slots_for(half_len);
    if r < 0.25 {
        Vec::new()
    } else if r < 0.75 || slots.len() == 1 {
        let idx = (roll(bseed, 2) * slots.len() as f32) as usize % slots.len();
        vec![slots[idx]]
    } else {
        slots.to_vec()
    }
}

/// Seats waiting commuters on `benches` of station `stop` in `city` and `era`, dimmed by `light`
/// on printed surfaces. `clear(at, face)` rejects slots that overlap stairs, columns, piers,
/// or platform edges.
pub(super) fn seat(
    benches: &[Bench],
    stop: &str,
    city: City,
    era: Era,
    light: f32,
    clear: impl Fn(Vec3, Vec2) -> bool,
) -> Option<PlatformPeople> {
    if benches.is_empty() {
        return None;
    }
    let voice = press(city);
    let mut work = SeatWork {
        all_bodies: Layers::default(),
        news_paint: Paint::default(),
        covers_paint: Paint::default(),
        has_news: false,
        cover_print: None,
        heads: Vec::new(),
        slots: Vec::new(),
        empty_slots: Vec::new(),
        movers: Vec::new(),
        rider_n: stop
            .bytes()
            .fold(0usize, |a, b| a.wrapping_add(usize::from(b))),
        voice,
        city,
        era,
        year_ce: era.year.into(),
        light,
        clear: &clear,
    };

    for (bi, bench) in benches.iter().enumerate() {
        let bseed = bench_seed(stop, bi, era.year);
        let taken = taken_slots(bseed, bench.half_len);
        let along = bench.along.normalize_or(Vec2::X);
        let perp = along.perp();
        let single = taken.len() == 1;
        let island = bench.face.is_none();
        for (si, &s_off) in slots_for(bench.half_len).iter().enumerate() {
            let sseed = bseed.wrapping_add((si as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let face = bench
                .face
                .map(|f| f.normalize_or(perp))
                .unwrap_or_else(|| if roll(sseed, 3) < 0.5 { perp } else { -perp });
            let seat_xz = Vec2::new(bench.at.x, bench.at.z) + along * s_off;
            let origin = Vec3::new(seat_xz.x, bench.at.y - SEAT_HIGH_M, seat_xz.y);
            if !clear(origin, face) {
                continue;
            }
            let slot_idx = work.slots.len();
            work.slots.push(BenchSlot {
                origin,
                face,
                island,
            });
            if !taken.contains(&s_off) {
                work.empty_slots.push(slot_idx);
                continue;
            }
            work.seat_commuter(slot_idx, origin, face, s_off, along, single, sseed);
        }
    }

    if work.slots.is_empty() {
        return None;
    }
    let news = work
        .has_news
        .then(|| (Print::News(voice), work.news_paint.mesh()))
        .filter(|(_, m)| m.count_vertices() > 0);
    let covers = work
        .cover_print
        .map(|p| (p, work.covers_paint.mesh()))
        .filter(|(_, m)| m.count_vertices() > 0);
    Some(PlatformPeople {
        bodies: work.all_bodies.mesh(),
        heads: work.heads,
        news,
        covers,
        slots: work.slots,
        empty_slots: work.empty_slots,
        movers: work.movers,
        posts: Vec::new(),
        city,
        era,
    })
}
