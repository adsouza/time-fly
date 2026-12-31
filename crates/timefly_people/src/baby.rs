//! Babies: those not born yet, and those whom a grown-up has in a carrier on the chest or in a
//! sling on the back (Tony, 2026-12-30: carriers only in the present, on men and women; slings on
//! women in the past). They are drawn with the trunk of whoever has them, and move with it.
use std::f32::consts::{PI, TAU};

use bevy_math::prelude::*;
use timefly_core::deep_time::CalendarYear;

use super::look::{Beard, Build, Folk, Glasses, Length, Look, Nose, SHUT, TONE_COUNT, roll};
use super::paint::{Layers, Rgb, Surface, mix};
use super::shape::{Limb, Torso, ball, cord};
use super::{Hat, Headgear, dressed};

/// The first year of the present, as the logos on shirts have it: from then on babies are carried
/// before the chest.
pub const CARRIERS_FROM: CalendarYear = CalendarYear(2005);
/// The share of grown-ups with a carrier, of women with a sling and of women with child.
const CARRIERS: f32 = 0.09;
const SLINGS: f32 = 0.22;
const EXPECTING: f32 = 0.08;
/// How large a baby is of the usual for a grown-up: its head, and the rest.
const HEAD: f32 = 0.56;

const ROMPERS: [Rgb; 6] = [
    [244, 226, 150],
    [176, 214, 226],
    [240, 240, 232],
    [186, 218, 172],
    [244, 190, 176],
    [214, 196, 232],
];
const CARRIER: [Rgb; 6] = [
    [62, 68, 82],
    [122, 126, 132],
    [172, 142, 104],
    [52, 88, 104],
    [150, 74, 62],
    [92, 108, 84],
];
/// Cloth dyed with plants.
const SLING: [Rgb; 6] = [
    [168, 66, 48],
    [58, 80, 124],
    [206, 160, 84],
    [122, 72, 92],
    [108, 116, 72],
    [212, 198, 168],
];

/// A baby, and where it is on whoever has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Baby {
    /// Not born yet: a round belly.
    Expected,
    /// In a carrier on the chest.
    Front(Infant),
    /// In a sling on the back.
    Back(Infant),
}

/// A baby that is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Infant {
    pub look: Look,
    worn: Headgear,
    romper: Rgb,
    cloth: Rgb,
    /// Whether one on a chest looks ahead and not at who carries it.
    outward: bool,
    /// The side its face is turned to if it is laid against them: 1 the carrier's right.
    side: f32,
}

/// Where someone has room for a baby: nothing there is in the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub belly: bool,
    pub chest: bool,
    /// Also that babies are carried so where they live.
    pub back: bool,
}

impl Room {
    /// On a seat with a back to it, and nothing before it.
    pub const SEATED: Room = Room {
        belly: true,
        chest: true,
        back: false,
    };
}

impl Baby {
    /// The baby of the person of `look` and `seed` among `folk`, which few have.
    pub fn of(look: &Look, folk: Folk, seed: u64, room: Room) -> Option<Baby> {
        let r = |salt| roll(seed, salt);
        let woman = match look.build {
            Build::Child => return None,
            build => build == Build::Woman,
        };
        let present = folk.year >= CARRIERS_FROM;
        // A long beard would hang into its face, and long hair over it.
        let shaven = look.beard < Beard::Full;
        if present && room.chest && shaven && r(101) < CARRIERS {
            return Some(Baby::front(look, seed));
        }
        let short = look.length <= Length::Bob;
        if !present && woman && room.back && short && r(102) < SLINGS {
            return Some(Baby::back(look, seed));
        }
        (woman && room.belly && r(103) < EXPECTING).then_some(Baby::Expected)
    }

    /// The one of the person of `look` and `seed` who has it in a carrier.
    pub fn front(look: &Look, seed: u64) -> Baby {
        Baby::Front(Infant::new(look, seed, &CARRIER))
    }

    /// The one of whoever has it in a sling.
    pub fn back(look: &Look, seed: u64) -> Baby {
        Baby::Back(Infant::new(look, seed, &SLING))
    }

    /// Where the hands of whoever sits or stands with it go to hold it, from the hips and for
    /// someone of the usual size; `None` if they needn't.
    pub fn held(&self) -> Option<[Vec3; 2]> {
        match self {
            Baby::Front(_) => Some([Vec3::new(0.285, 0.14, -0.045), Vec3::new(0.3, 0.25, 0.1)]),
            _ => None,
        }
    }

    /// The same for whoever has nothing else to do: those with child lay their hands on the belly.
    pub fn cradled(&self) -> Option<[Vec3; 2]> {
        match self {
            Baby::Expected => Some([Vec3::new(0.205, 0.065, -0.06), Vec3::new(0.245, 0.2, 0.05)]),
            _ => self.held(),
        }
    }
}

impl Infant {
    fn new(parent: &Look, seed: u64, cloths: &[Rgb; 6]) -> Self {
        let r = |salt| roll(seed, salt);
        let pick = |salt, from: &[Rgb; 6]| from[(r(salt) * 5.99) as usize];
        let outward = r(104) < 0.45;
        let romper = pick(105, &ROMPERS);
        // As dark as its parent, or nearly.
        let tone = parent.tone + (r(106) * 2.99) as u8;
        let look = Look {
            tone: tone.saturating_sub(1).min(TONE_COUNT - 1),
            build: Build::Child,
            beard: Beard::None,
            length: [Length::Bald, Length::Cropped, Length::Short][(r(107) * 2.99) as usize],
            nose: Nose::Button,
            nose_size: 72,
            lips: 2,
            brows: 0,
            lids: if outward { 0 } else { SHUT },
            glasses: Glasses::None,
            face: 90,
            ..*parent
        };
        Infant {
            look,
            worn: if r(108) < 0.4 {
                Headgear::new(Hat::Knit, mix(romper, [255; 3], 0.2))
            } else {
                Headgear::BARE
            },
            romper,
            cloth: pick(109, cloths),
            outward,
            side: if r(110) < 0.5 { 1.0 } else { -1.0 },
        }
    }
}

/// The axes of a trunk: ahead, up it from the hips and to its right.
struct Frame<'a> {
    torso: &'a Torso,
    turn: Quat,
}

impl<'a> Frame<'a> {
    fn of(torso: &'a Torso) -> Self {
        let up = (torso.neck - torso.hips).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, up);
        Frame { torso, turn }
    }

    /// A point that is so far (m, for someone of the usual size) from the hips.
    fn at(&self, p: Vec3) -> Vec3 {
        self.torso.hips + self.turn * p * self.torso.size
    }

    /// The same, for what is `off` the clothes on the chest (1) or the back (-1).
    fn on(&self, way: f32, off: f32, up: f32, right: f32) -> Vec3 {
        self.at(Vec3::new(way * (self.deep(way) + off), up, right))
    }

    /// How far (m, likewise) the chest or the back stands out from the line of the hips and the
    /// neck.
    fn deep(&self, way: f32) -> f32 {
        let turn = if way > 0.0 { 0.0 } else { 0.5 };
        let own = self.turn.inverse();
        let out = |share: f32| {
            let there = self.torso.on(share, turn);
            let axis = self.torso.hips.lerp(self.torso.neck, share);
            (own * (there - axis)).x.abs() / self.torso.size
        };
        out(0.45).max(out(0.62))
    }
}

/// The baby on a `torso` in clothes that are `bulk` (m) stouter than cloth.
pub(super) fn draw(l: &mut Layers, torso: &Torso, bulk: f32, baby: &Baby) {
    let frame = Frame::of(torso);
    match baby {
        Baby::Expected => {}
        Baby::Front(infant) => front(l, &frame, bulk, infant),
        Baby::Back(infant) => back(l, &frame, bulk, infant),
    }
}

/// How far (m) up from the hips the seat of a baby is, on the chest and on the back.
const SEAT_M: [f32; 2] = [0.12, 0.2];

fn front(l: &mut Layers, frame: &Frame, bulk: f32, infant: &Infant) {
    let seat = SEAT_M[0];
    let size = frame.torso.size;
    let dark = mix(infant.cloth, [0; 3], 0.3);
    // Its trunk, in the carrier's pouch.
    let pouch = Against::new(frame, 1.0, bulk);
    pouch.egg(
        l.of(infant.romper),
        [0.054, seat + 0.135, 0.0],
        [0.06, 0.12, 0.072],
    );
    pouch.egg(
        l.of(infant.cloth),
        [0.042, seat + 0.11, 0.0],
        [0.092, 0.12, 0.096],
    );
    // A band round the waist, and the straps from the pouch over the shoulders to it.
    let belt = [0.13, 0.235];
    (frame.torso).draw(l.of(dark), belt, bulk + 0.013 * size);
    for side in [-1.0_f32, 1.0] {
        let over = [
            (0.55, 0.09),
            (0.7, 0.1),
            (0.84, 0.125),
            (0.93, 0.18),
            (0.955, 0.25),
            (0.93, 0.32),
            (0.82, 0.38),
            (0.62, 0.43),
            (0.4, 0.48),
            (0.2, 0.52),
        ];
        let strap: Vec<(Vec3, f32)> = (over.into_iter())
            .map(|(share, turn)| {
                let on = frame.torso.off(share, side * turn, bulk + 0.006 * size);
                (on, 0.018 * size)
            })
            .collect();
        cord(l.of(dark), &strap, 7);
    }
    limbs(l, frame, (1.0, bulk), infant);
    // Laid against the chest, or looking ahead.
    let yaw = if infant.outward {
        0.0
    } else {
        infant.side * 1.9
    };
    let (off, up) = (0.066, seat + 0.205);
    face(
        l,
        frame,
        frame.on(1.0, off + bulk / size, up, 0.0),
        yaw,
        infant,
    );
}

/// The cloth's rows from its upper edge down: how far up the trunk each is, and how far (m) it is
/// pushed out over the baby.
const WRAP: [[f32; 2]; 8] = [
    [0.82, 0.118],
    [0.79, 0.132],
    [0.7, 0.146],
    [0.6, 0.15],
    [0.5, 0.148],
    [0.41, 0.13],
    [0.34, 0.09],
    [0.29, 0.02],
];

fn back(l: &mut Layers, frame: &Frame, bulk: f32, infant: &Infant) {
    let seat = SEAT_M[1];
    let torso = frame.torso;
    let size = torso.size;
    let pouch = Against::new(frame, -1.0, bulk);
    pouch.egg(
        l.of(infant.romper),
        [0.066, seat + 0.13, 0.0],
        [0.062, 0.13, 0.082],
    );
    // The cloth goes round both of them, under the arms and over the bust.
    const ROUND: usize = 28;
    let wrap = |u: f32, row: usize, more: f32| {
        let [share, push] = WRAP[row];
        let behind = -(TAU * u).cos();
        let out = push * smooth((behind + 0.05) / 0.75);
        // Lower before than behind.
        let share = share - 0.12 * smooth(0.5 - 0.7 * behind) * (share - 0.3) / 0.5;
        let on = torso.off(share, u, bulk + (0.012 + more) * size);
        on - frame.turn * Vec3::X * out * size
    };
    let last = WRAP.len() - 1;
    let row = |v: f32| (v * last as f32).round() as usize;
    (l.of(infant.cloth)).sheet(last, ROUND, |u, v| wrap(u, row(v), 0.0));
    // Its edges, rolled and tied before the chest.
    let edge = mix(infant.cloth, [255, 236, 200], 0.35);
    for k in [0, last] {
        let hem: Vec<(Vec3, f32)> = (0..=ROUND)
            .map(|n| (wrap(n as f32 / ROUND as f32, k, 0.0), 0.011 * size))
            .collect();
        cord(l.of(edge), &hem, 6);
    }
    let knot = wrap(0.0, 0, 0.012);
    ball(l.of(edge), knot, Vec3::splat(0.026 * size), [5, 8]);
    for side in [-1.0_f32, 1.0] {
        let end = knot + frame.turn * Vec3::new(0.016, -0.085, 0.034 * side) * size;
        cord(l.of(edge), &[(knot, 0.014 * size), (end, 0.019 * size)], 6);
    }
    limbs(l, frame, (-1.0, bulk), infant);
    let at = frame.on(-1.0, 0.08 + bulk / size, seat + 0.212, 0.0);
    face(l, frame, at, infant.side * 1.15, infant);
}

/// From 0 to 1, slow at both ends.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// What is against the chest or the back.
struct Against<'a> {
    frame: &'a Frame<'a>,
    way: f32,
    bulk: f32,
}

impl<'a> Against<'a> {
    fn new(frame: &'a Frame<'a>, way: f32, bulk: f32) -> Self {
        Against { frame, way, bulk }
    }

    /// An egg whose middle is so far off the clothes, up from the hips and to the right.
    fn egg(&self, b: &mut timefly_geom::Builder, [off, up, right]: [f32; 3], half: [f32; 3]) {
        let size = self.frame.torso.size;
        let middle = self.frame.on(self.way, off, up, right);
        let middle = middle + self.frame.turn * Vec3::X * self.way * self.bulk;
        let mut part = timefly_geom::Builder::default();
        ball(&mut part, Vec3::ZERO, Vec3::from(half) * size, [9, 14]);
        b.append_with(&part, |p| middle + self.frame.turn * p);
    }
}

/// Its arms and legs, on the chest (`way` 1) or the back (-1).
fn limbs(l: &mut Layers, frame: &Frame, (way, bulk): (f32, f32), infant: &Infant) {
    let size = frame.torso.size;
    let off = bulk / size;
    let skin = infant.look.skin();
    let ahead = way > 0.0 && infant.outward;
    let seat = SEAT_M[usize::from(way < 0.0)];
    for side in [-1.0_f32, 1.0] {
        let on = |x: f32, y: f32, z: f32| frame.on(way, off + x, seat + y, side * z);
        // Astride of them, the knees up; or with the legs hanging before.
        let (hip, knee, foot) = if ahead {
            (
                on(0.1, 0.03, 0.05),
                on(0.15, 0.015, 0.088),
                on(0.152, -0.07, 0.09),
            )
        } else {
            (
                on(0.06, 0.03, 0.06),
                on(0.03, 0.04, 0.138),
                on(0.012, -0.055, 0.145),
            )
        };
        let limb = |from: Vec3, joint: Vec3, to: Vec3, thick: f32| Limb {
            from,
            to,
            bend: joint - from.midpoint(to),
            thick: [thick, 0.86 * thick, 0.72 * thick].map(|r| r * size),
        };
        let leg = limb(hip, knee, foot, 0.034);
        leg.draw(l.of(infant.romper), [0.0, 1.0], 0.0);
        let toes =
            foot + frame.turn * Vec3::new(if ahead { 0.016 } else { 0.0 }, -0.012, 0.0) * size;
        let sock = l.of(mix(infant.romper, [255; 3], 0.45));
        ball(sock, toes, Vec3::new(0.034, 0.024, 0.026) * size, [5, 8]);
        // In the cloth on a back; round the carrier's sides on a chest.
        if way < 0.0 {
            continue;
        }
        let (shoulder, elbow, hand) = if ahead {
            (
                on(0.075, 0.2, 0.062),
                on(0.1, 0.15, 0.112),
                on(0.152, 0.135, 0.098),
            )
        } else {
            (
                on(0.06, 0.2, 0.062),
                on(0.055, 0.165, 0.112),
                on(0.012, 0.2, 0.125),
            )
        };
        let arm = limb(shoulder, elbow, hand, 0.026);
        arm.draw(l.of(infant.romper), [0.0, 0.94], 0.0);
        ball(
            l.on(Surface::Skin, skin),
            hand,
            Vec3::splat(0.021 * size),
            [5, 8],
        );
    }
}

/// Its head, the foot of whose neck is `at`, turned `yaw` (radians) from ahead to the right.
fn face(l: &mut Layers, frame: &Frame, at: Vec3, yaw: f32, infant: &Infant) {
    let size = HEAD * frame.torso.size;
    // Its crown a little back from its chin.
    let turn = frame.turn * Quat::from_rotation_y(-yaw.clamp(-PI, PI));
    let own = dressed(Layers::default(), &infant.look, infant.worn);
    l.append_with(&own, |p| at + turn * p * size);
}

#[cfg(test)]
mod tests {
    use super::super::figure::{self, Clothes, Pose};
    use super::*;
    use bevy_mesh::Mesh;

    const ANY: Room = Room {
        belly: true,
        chest: true,
        back: true,
    };

    fn crowd(year: CalendarYear) -> Vec<(Look, Option<Baby>)> {
        let folk = Folk::everyone(year);
        let one = |seed| {
            let look = Look::new(seed, folk);
            (look, Baby::of(&look, folk, seed, ANY))
        };
        (0..6000).map(one).collect()
    }

    /// The share of those of `build` with a baby that is `so`.
    fn share(crowd: &[(Look, Option<Baby>)], build: Build, so: impl Fn(&Baby) -> bool) -> f32 {
        let all = || crowd.iter().filter(|(look, _)| look.build == build);
        let with = all().filter(|(_, baby)| baby.as_ref().is_some_and(&so));
        with.count() as f32 / all().count() as f32
    }

    #[test]
    fn a_few_men_and_women_have_carriers_in_the_present_and_nobody_a_sling() {
        let now = crowd(CalendarYear::PRESENT);
        for build in [Build::Man, Build::Woman] {
            let carry = share(&now, build, |b| matches!(b, Baby::Front(_)));
            assert!((0.04..0.12).contains(&carry), "{build:?} {carry}");
        }
        let expect = |b: &Baby| *b == Baby::Expected;
        assert!((0.04..0.12).contains(&share(&now, Build::Woman, expect)));
        assert_eq!(share(&now, Build::Man, expect), 0.0);
        assert!(!now.iter().any(|(_, b)| matches!(b, Some(Baby::Back(_)))));
    }

    #[test]
    fn only_women_have_slings_and_only_in_the_past() {
        for year in [-20_000, 960, 1857, 1991] {
            let then = crowd(CalendarYear(year));
            assert!(!then.iter().any(|(_, b)| matches!(b, Some(Baby::Front(_)))));
            assert_eq!(share(&then, Build::Man, |_| true), 0.0);
            let sling = share(&then, Build::Woman, |b| matches!(b, Baby::Back(_)));
            assert!((0.04..0.14).contains(&sling), "{year} {sling}");
        }
    }

    #[test]
    fn children_and_those_with_no_room_have_none() {
        let folk = Folk::everyone(CalendarYear::PRESENT);
        let none = Room {
            belly: false,
            chest: false,
            back: false,
        };
        for seed in 0..2000 {
            let child = Look::child(seed, folk);
            assert_eq!(Baby::of(&child, folk, seed, ANY), None);
            let look = Look::new(seed, folk);
            assert_eq!(Baby::of(&look, folk, seed, none), None);
        }
    }

    const NECK_M: f32 = 1.4;

    fn trunk(look: &Look, baby: Option<Baby>) -> Vec<Vec3> {
        let mut l = Layers::default();
        let pose = Pose {
            hips: Vec3::Y * 0.89,
            neck: Vec3::Y * NECK_M,
            hands: [Vec3::ZERO; 2],
            ankles: [Vec3::ZERO; 2],
            knees: Vec3::X,
            size: 1.0,
        };
        let clothes = Clothes {
            baby,
            ..Clothes::new([90; 3], [40; 3], [20; 3])
        };
        figure::trunk(&mut l, &pose.torso(look.build), &clothes);
        let mesh = l.mesh();
        assert!(mesh.indices().unwrap().len() / 3 < 8_000);
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let at = at.as_float3().unwrap();
        at.iter().map(|p| Vec3::from(*p)).collect()
    }

    fn reach(points: &[Vec3]) -> [Vec3; 2] {
        points.iter().fold([points[0]; 2], |[lo, hi], p| {
            assert!(p.is_finite());
            [lo.min(*p), hi.max(*p)]
        })
    }

    /// It is all before the chest or behind the back, under the chin and no broader than they are.
    #[test]
    fn babies_are_where_they_are_carried() {
        for seed in 0..60 {
            let look = Look::new(seed, Folk::everyone(CalendarYear::PRESENT));
            let [low, high] = reach(&trunk(&look, None));
            let [f_low, f_high] = reach(&trunk(&look, Some(Baby::front(&look, seed))));
            assert!(f_high.x > high.x + 0.08 && f_high.x < 0.4, "{f_high}");
            assert!(f_low.x > low.x - 0.05, "{f_low} {low}");
            let [b_low, b_high] = reach(&trunk(&look, Some(Baby::back(&look, seed))));
            assert!(b_low.x < low.x - 0.08 && b_low.x > -0.42, "{b_low}");
            assert!(b_high.x < high.x + 0.06, "{b_high} {high}");
            for [lo, hi] in [[f_low, f_high], [b_low, b_high]] {
                assert!(lo.z > -0.22 && hi.z < 0.22, "{lo} {hi}");
                assert!(hi.y < NECK_M + 0.15, "{hi}");
            }
        }
    }

    #[test]
    fn a_baby_that_is_expected_makes_the_belly_round() {
        let folk = Folk::everyone(CalendarYear(1857)).women(1.0);
        let look = Look::new(3, folk);
        let front = |baby, from: f32, to: f32| {
            let all = trunk(&look, baby);
            let there = all.iter().filter(|p| (from..to).contains(&(p.y - 0.89)));
            there.map(|p| p.x).fold(0.0, f32::max)
        };
        let more = |from, to| front(Some(Baby::Expected), from, to) - front(None, from, to);
        assert!((0.12..0.18).contains(&more(0.12, 0.24)));
        // Not the shoulders.
        assert!(more(0.42, 0.6) < 0.015, "{}", more(0.42, 0.6));
    }
}
