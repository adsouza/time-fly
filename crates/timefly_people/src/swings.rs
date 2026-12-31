//! Playground swings that move, and the children on them. A [`Swing`] hangs from its beam at its
//! own pace: [`Swing::pose`] turns the seat, its chains and the child on it about the beam. On the way
//! forward the child leans back on straight arms, its legs out; on the way back it sits up between
//! the chains, its elbows bent and its legs tucked ([`Swing::knees`], [`Swing::lean`]). An
//! [`Art`] is one design of seat and child ([`Swing::design`]); there are few, so all the swings
//! in sight share them.
//!
//! A swing's own frame: the beam at the origin along `x`, the seat below it, the child facing
//! `+z`.

use crate::figure::{self, BONES, Bone, Clothes, Elbow};
use crate::shape::{Torso, ball};
use crate::{Folk, Gaze, Hat, Head, Headgear, Layers, Look, Mind, Skins, Surface};
use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use std::f32::consts::FRAC_PI_2;
use timefly_core::deep_time::CalendarYear;
use timefly_geom::{Builder, taper};

type Colour = [u8; 3];

/// Where a seven-year-old's hips are over the seat (m), facing `x`.
const HIPS_M: Vec3 = Vec3::new(-0.04, 0.07, 0.0);
/// Half the way (m) between a seat's two chains.
pub const CHAIN_X_M: f32 = 0.22;
/// How high (m) over the seat a child holds the chains.
const GRIP_M: f32 = 0.6;
/// How tall a seven-year-old is of a grown-up, and how large their head of a grown-up's.
const CHILD: f32 = 0.78;
const CHILD_HEAD: f32 = 0.8;
/// Where the knees are from the seat's middle, up and forward (m).
const KNEE_M: Vec2 = Vec2::new(0.07, 0.25);
const SHIN_M: f32 = 0.27;
const GRAVITY: f32 = 9.81;
/// The share of the swings with a child on them.
const TAKEN: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seat {
    /// A board on ropes.
    Plank,
    /// A strip of rubber on chains.
    Belt,
    /// A bucket on chains that a toddler can't fall out of.
    Bucket,
}

/// What the children wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wardrobe {
    /// Caps, frocks and short trousers, to about 1960.
    Old,
    /// Bright shirts, jeans and trainers.
    New,
}

/// One seat on a beam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    /// The middle of the seat's place on the beam, in the space of what it is hung in.
    pub pivot: Vec3,
    /// The turn about `y` from its own frame to that space.
    pub yaw: f32,
    /// From the beam down to the seat (m).
    pub drop_m: f32,
    pub seat: Seat,
    pub wardrobe: Wardrobe,
    /// How light and dark the children about are.
    pub skins: Skins,
    /// Sets who is on it, how high they go and when.
    pub seed: u64,
}

/// What an [`Art`] is drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Design {
    seat: Seat,
    /// The child's number, if one is on it: each of a wardrobe's outfits is worn by several.
    child: Option<usize>,
    wardrobe: Wardrobe,
    skins: Skins,
    drop_cm: u32,
}

/// How many children wear each outfit.
const EACH: usize = 3;

/// A swing's meshes, in the paint of [this crate](crate).
pub struct Art {
    /// The chains, the seat and the child's lap.
    pub hung: Mesh,
    pub rider: Option<Rider>,
}

/// What moves of a child on a swing. Places are in the swing's frame.
#[derive(Clone)]
pub struct Rider<M = Mesh> {
    /// The trunk, about the hips, and where they are.
    pub trunk: M,
    pub hips: Vec3,
    /// The head, and its neck over the hips when the child sits upright.
    pub head: Head,
    /// Both lower legs about the knees, and where those are.
    pub shins: M,
    pub knee: Vec3,
    /// Half an arm each, like [`figure::bone`]'s.
    pub bones: [M; 2],
    /// Each arm's shoulder, from the hips of a child that faces `x`, and the hand's hold on its
    /// chain.
    pub arms: [[Vec3; 2]; 2],
    /// How large the arms are, of the usual.
    pub size: f32,
}

impl<M> Rider<M> {
    /// The same child with its meshes put through `each`.
    pub fn map<N>(self, mut each: impl FnMut(M) -> N) -> Rider<N> {
        Rider {
            trunk: each(self.trunk),
            hips: self.hips,
            head: self.head,
            shins: each(self.shins),
            knee: self.knee,
            bones: self.bones.map(&mut each),
            arms: self.arms,
            size: self.size,
        }
    }
}

impl Swing {
    /// A number from 0 to 1 of its own.
    fn chance(&self, stream: u64) -> f32 {
        let mut h = self.seed ^ stream.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for _ in 0..2 {
            h = (h ^ (h >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        }
        ((h ^ (h >> 29)) & 0xffff) as f32 / 65_536.0
    }

    /// Whether a child is on it.
    pub fn taken(&self) -> bool {
        self.chance(1) < TAKEN
    }

    pub fn design(&self) -> Design {
        let children = EACH * self.wardrobe.children().len();
        Design {
            seat: self.seat,
            child: self
                .taken()
                .then(|| (self.chance(2) * children as f32) as usize),
            wardrobe: self.wardrobe,
            skins: self.skins,
            drop_cm: (self.drop_m * 100.0).round() as u32,
        }
    }

    /// How far (radians) it swings either way: big children high, toddlers gently, and an empty
    /// one stirs in the wind.
    pub fn reach(&self) -> f32 {
        let [least, most] = match (self.taken(), self.seat) {
            (false, _) => [0.005, 0.03],
            (true, Seat::Bucket) => [0.17, 0.30],
            (true, _) => [0.36, 0.64],
        };
        least + (most - least) * self.chance(3)
    }

    /// Where in its swing it is at `t` (s), in radians: a pendulum of its length.
    fn phase(&self, t: f32) -> f32 {
        let own = 0.97 + 0.06 * self.chance(4);
        t * own * (GRAVITY / self.drop_m).sqrt() + std::f32::consts::TAU * self.chance(5)
    }

    /// How far forward (radians) it has swung at `t` (s).
    pub fn angle(&self, t: f32) -> f32 {
        // A child tires a little and works itself up again.
        let effort = 0.88 + 0.12 * (0.21 * t + 6.0 * self.chance(6)).sin();
        self.reach() * effort * self.phase(t).sin()
    }

    /// The turn at `t` (s) of what hangs from the beam, in its own frame.
    pub fn sway(&self, t: f32) -> Quat {
        Quat::from_rotation_x(-self.angle(t))
    }

    /// Where the seat, its chains and its child are at `t` (s), in the space it is hung in.
    pub fn pose(&self, t: f32) -> (Vec3, Quat) {
        (self.pivot, Quat::from_rotation_y(self.yaw) * self.sway(t))
    }

    /// The turn of the lower legs about the knees at `t` (s), from hanging along the chains.
    pub fn knees(&self, t: f32) -> Quat {
        let forward = self.effort(t);
        let [tucked, out] = match self.seat {
            Seat::Bucket => [-0.1, 0.45],
            _ => [-0.75, 1.15],
        };
        Quat::from_rotation_x(-(tucked + (out - tucked) * forward))
    }

    /// How hard the child works the swing forward: 0 all the way back to 1.
    fn effort(&self, t: f32) -> f32 {
        let forward = 0.5 + 0.5 * (self.phase(t) + 0.35).cos();
        forward * forward * (3.0 - 2.0 * forward)
    }

    /// How the child's back is turned about its hips.
    pub fn lean(&self, t: f32) -> Quat {
        let [up, back] = match self.seat {
            Seat::Bucket => [-0.04, 0.1],
            _ => [-0.1, 0.78],
        };
        Quat::from_rotation_x(-(up + (back - up) * self.effort(t)))
    }

    /// How its head is turned on its neck: it keeps its eyes ahead rather than on the sky.
    pub fn nod(&self, t: f32) -> Quat {
        Quat::IDENTITY.slerp(self.lean(t).inverse(), 0.6)
    }

    /// Where a bone of the arm of `rider` on `side` is.
    pub fn arm<M>(&self, t: f32, rider: &Rider<M>, side: usize, bone: Bone) -> (Isometry3d, f32) {
        // It is modelled facing `x`, like everyone.
        let about = Quat::from_rotation_y(-FRAC_PI_2);
        let body = Isometry3d::new(rider.hips, self.lean(t) * about);
        let [shoulder, hand] = rider.arms[side];
        let out = [-1.0, 1.0][side];
        Elbow::on(body, shoulder, out, hand, rider.size).place(bone)
    }
}

struct Child {
    /// Whether the hair is long.
    long: bool,
    top: Colour,
    legs: Colour,
    /// A frock or a skirt over the thighs, its colour that of the top.
    skirt: bool,
    /// Bare below the knee: short trousers.
    bare: bool,
    shoes: Colour,
    /// A cap with a peak.
    cap: Option<Colour>,
}

const fn child(
    long: bool,
    top: Colour,
    legs: Colour,
    skirt: bool,
    bare: bool,
    shoes: Colour,
    cap: Option<Colour>,
) -> Child {
    Child {
        long,
        top,
        legs,
        skirt,
        bare,
        shoes,
        cap,
    }
}

const LEATHER: Colour = [66, 44, 32];
const TRAINER: Colour = [232, 230, 226];
const DENIM: Colour = [58, 84, 132];

#[rustfmt::skip]
const OLD: [Child; 6] = [
    child(false, [214, 206, 188], [92, 82, 70], false, true, LEATHER, Some([104, 96, 84])),
    child(true, [178, 62, 58], [226, 222, 212], true, true, LEATHER, None),
    child(true, [222, 204, 140], [226, 222, 212], true, true, LEATHER, None),
    child(false, [86, 104, 128], [70, 66, 62], false, true, LEATHER, None),
    child(true, [96, 132, 164], [226, 222, 212], true, true, LEATHER, None),
    child(false, [198, 190, 168], [84, 70, 56], false, true, LEATHER, Some([72, 70, 74])),
];

#[rustfmt::skip]
const NEW: [Child; 8] = [
    child(false, [220, 60, 48], DENIM, false, false, TRAINER, None),
    child(false, [250, 196, 40], [60, 56, 92], false, false, TRAINER, None),
    child(true, [236, 96, 150], [92, 70, 140], false, false, [240, 120, 160], None),
    child(true, [60, 170, 180], [236, 232, 226], true, true, TRAINER, None),
    child(false, [60, 160, 84], [44, 46, 54], false, true, TRAINER, Some([36, 60, 120])),
    child(false, [44, 104, 196], [196, 178, 140], false, true, [70, 76, 90], None),
    child(true, [244, 146, 44], DENIM, false, false, [200, 60, 60], None),
    child(true, [178, 92, 200], [232, 208, 90], true, true, TRAINER, None),
];

impl Wardrobe {
    fn folk(self) -> Folk {
        Folk::everyone(match self {
            Wardrobe::Old => CalendarYear(1950),
            Wardrobe::New => CalendarYear::PRESENT,
        })
    }

    fn children(self) -> &'static [Child] {
        match self {
            Wardrobe::Old => &OLD,
            Wardrobe::New => &NEW,
        }
    }
}

const ROPE: Colour = [186, 166, 124];
const CHAIN: Colour = [126, 130, 134];
const PLANK: Colour = [150, 114, 76];
const RUBBER: Colour = [40, 41, 44];
const BUCKET: Colour = [44, 92, 160];

impl Design {
    /// Draws it.
    pub fn art(&self) -> Art {
        let drop = self.drop_cm as f32 / 100.0;
        let mut p = Layers::default();
        let (hang, thick) = match self.seat {
            Seat::Plank => (ROPE, 0.014),
            _ => (CHAIN, 0.011),
        };
        for x in [-CHAIN_X_M, CHAIN_X_M] {
            let foot = Vec3::new(x, 0.01 - drop, 0.0);
            p.on(Surface::Plain, hang).prism(Vec3::X * x, foot, thick);
        }
        let seat = Vec3::Y * -drop;
        let mut slab = |colour, at: Vec3, size: Vec3| {
            p.on(Surface::Plain, colour)
                .cuboid(seat + at, size, Quat::IDENTITY);
        };
        match self.seat {
            Seat::Plank => slab(PLANK, Vec3::ZERO, Vec3::new(0.52, 0.035, 0.2)),
            Seat::Belt => slab(RUBBER, Vec3::ZERO, Vec3::new(0.46, 0.022, 0.15)),
            Seat::Bucket => {
                slab(BUCKET, Vec3::ZERO, Vec3::new(0.42, 0.03, 0.28));
                slab(
                    BUCKET,
                    Vec3::new(0.0, 0.14, -0.15),
                    Vec3::new(0.42, 0.3, 0.03),
                );
                slab(
                    BUCKET,
                    Vec3::new(0.0, 0.2, 0.15),
                    Vec3::new(0.42, 0.1, 0.03),
                );
                slab(
                    BUCKET,
                    Vec3::new(0.0, 0.08, 0.15),
                    Vec3::new(0.06, 0.16, 0.03),
                );
                for x in [-0.21, 0.21] {
                    slab(BUCKET, Vec3::new(x, 0.17, 0.0), Vec3::new(0.03, 0.16, 0.3));
                }
            }
        }
        let Some(k) = self.child else {
            return Art {
                hung: p.mesh(),
                rider: None,
            };
        };
        let children = self.wardrobe.children();
        let child = &children[k % children.len()];
        let seed = 0x0c41_1d00 + k as u64;
        let folk = Folk {
            skin: self.skins,
            ..self.wardrobe.folk()
        };
        let look = Look::child(seed, folk);
        let look = if child.long { look.long_haired() } else { look };
        let size = if self.seat == Seat::Bucket { 0.78 } else { 1.0 };
        child.lap(&mut p, &look, seat, size);
        let mut legs = Layers::default();
        child.shins(&mut legs, &look, size);
        let knee = seat + Vec3::new(0.0, KNEE_M.x, KNEE_M.y * size);
        let cap = child.cap.map(|colour| match self.wardrobe {
            Wardrobe::Old => Headgear::new(Hat::Cap, colour),
            Wardrobe::New => Headgear::new(Hat::Peak, colour),
        });
        let clothes = child.clothes();
        let mut body = Layers::default();
        let up = Vec3::new(-0.01, 0.51 * CHILD, 0.0) * size;
        let torso = Torso::new(Vec3::ZERO, up, CHILD * size, look.build);
        figure::trunk(&mut body, &torso, &clothes);
        let mut trunk = Layers::default();
        trunk.append_with(&body, faced);
        let bones = BONES.map(|which| {
            let mut half = Layers::default();
            figure::bone(&mut half, which, CHILD * size, (&clothes, look.skin()));
            half.mesh()
        });
        let arms = [-1.0, 1.0].map(|side| {
            let hold = Vec3::new(0.012, GRIP_M * size, side * CHAIN_X_M);
            [torso.shoulder(side), seat + faced(hold)]
        });
        let rider = Rider {
            trunk: trunk.mesh(),
            hips: seat + faced(HIPS_M * size),
            head: Head {
                yaw: -FRAC_PI_2,
                size: CHILD_HEAD * size.max(0.88),
                mind: Mind::new(seed, Gaze::default()),
                ..Head::new(look, cap.unwrap_or(Headgear::BARE), faced(up), seed)
            },
            shins: legs.mesh(),
            knee,
            bones,
            arms,
            size: CHILD * size,
        };
        Art {
            hung: p.mesh(),
            rider: Some(rider),
        }
    }
}

/// People are modelled facing `x`: where a point of one goes for them to face `z`.
fn faced(p: Vec3) -> Vec3 {
    Vec3::new(-p.z, p.y, p.x)
}

impl Child {
    fn clothes(&self) -> Clothes {
        Clothes {
            sleeves: 0.45,
            belt: if self.skirt { self.top } else { self.legs },
            ..Clothes::new(self.top, self.legs, self.shoes)
        }
    }

    /// The thighs of the child, `size` times a seven-year-old, on the seat at `seat`, and its
    /// skirt.
    fn lap(&self, p: &mut Layers, look: &Look, seat: Vec3, size: f32) {
        let skin = look.skin();
        let mut body = Layers::default();
        for s in [-1.0, 1.0] {
            let hip = Vec3::new(-0.03, 0.08, 0.07 * s) * size;
            let knee = Vec3::new(KNEE_M.y * size, KNEE_M.x, 0.085 * s * size);
            let cloth = body.of(self.legs);
            taper(cloth, hip, knee, 0.072 * size, 0.056 * size);
            let cap = self.shin(&mut body, skin);
            ball(cap, knee, Vec3::splat(0.054 * size), [6, 9]);
        }
        if self.skirt {
            let mut cloth = Builder::default();
            let (back, front) = (Vec3::new(-0.07, 0.09, 0.0), Vec3::new(0.2, 0.08, 0.0));
            taper(
                &mut cloth,
                back * size,
                front * size,
                0.1 * size,
                0.095 * size,
            );
            let mid = 0.085 * size;
            let flat = |v: Vec3| Vec3::new(v.x, mid + (v.y - mid) * 0.85, v.z * 1.55);
            body.of(self.top).append_with(&cloth, flat);
        }
        p.append_with(&body, |v| seat + faced(v));
    }

    /// What is over the shin, to add to.
    fn shin<'a>(&self, p: &'a mut Layers, skin: Colour) -> &'a mut Builder {
        if self.bare {
            p.on(Surface::Skin, skin)
        } else {
            p.of(self.legs)
        }
    }

    /// Both lower legs, hanging from the knees at the origin.
    fn shins(&self, p: &mut Layers, look: &Look, size: f32) {
        let mut legs = Layers::default();
        for s in [-1.0, 1.0] {
            let knee = Vec3::Z * (0.085 * s * size);
            let ankle = knee - Vec3::Y * (SHIN_M * size);
            let shin = self.shin(&mut legs, look.skin());
            taper(shin, knee, ankle, 0.05 * size, 0.037 * size);
            if self.bare {
                let sock = legs.of([238, 236, 230]);
                let top = ankle + Vec3::Y * 0.07 * size;
                taper(sock, top, ankle, 0.045 * size, 0.04 * size);
            }
            figure::shoe(&mut legs, ankle, knee, 0.72 * size, self.shoes);
        }
        p.append_with(&legs, faced);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;

    fn swing(seat: Seat, seed: u64) -> Swing {
        Swing {
            pivot: Vec3::Y * 2.5,
            yaw: 0.0,
            drop_m: 2.0,
            seat,
            wardrobe: Wardrobe::New,
            skins: Skins::EVERYONE,
            seed,
        }
    }

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.iter().map(|&p| Vec3::from(p)).collect(),
            _ => panic!("a mesh has positions"),
        }
    }

    /// Through a minute of swinging nothing touches the ground, the next seat or the frame.
    #[test]
    fn children_swing_clear_of_the_ground_and_each_other() {
        for (seat, seed) in [Seat::Plank, Seat::Belt, Seat::Bucket]
            .into_iter()
            .flat_map(|seat| (0..12).map(move |seed| (seat, seed)))
        {
            let one = swing(seat, seed);
            let art = one.design().art();
            let hung = points(&art.hung);
            let rider = art.rider.map(|r| {
                let face = points(&r.head.far_mesh());
                (face, r.map(|m| points(&m)))
            });
            for k in 0..240 {
                let t = k as f32 * 0.25;
                let (at, turn) = one.pose(t);
                let mut all = hung.clone();
                if let Some((face, r)) = &rider {
                    let (lean, nod, knees) = (one.lean(t), one.nod(t), one.knees(t));
                    let neck = r.hips + lean * r.head.neck;
                    let turn = Quat::from_rotation_y(r.head.yaw);
                    all.extend(
                        face.iter()
                            .map(|v| neck + lean * nod * (turn * *v * r.head.size)),
                    );
                    all.extend(r.trunk.iter().map(|v| r.hips + lean * *v));
                    all.extend(r.shins.iter().map(|v| r.knee + knees * *v));
                    for side in [0, 1] {
                        for (bone, half) in BONES.into_iter().zip(&r.bones) {
                            let (at, _) = one.arm(t, r, side, bone);
                            all.extend(half.iter().map(|v| at * *v));
                        }
                    }
                }
                for v in all {
                    let v = at + turn * v;
                    assert!(v.y > 0.03, "{seat:?} {seed}: {v} at {t} s");
                    assert!(v.x.abs() < 0.4, "{seat:?} {seed}: {v} at {t} s");
                    assert!(v.z.abs() < 2.4, "{seat:?} {seed}: {v} at {t} s");
                }
            }
        }
    }

    /// Most swings have a child, some none, and no two keep step.
    #[test]
    fn swings_go_their_own_ways() {
        let all: Vec<Swing> = (0..400).map(|seed| swing(Seat::Belt, seed)).collect();
        let taken = all.iter().filter(|s| s.taken()).count();
        assert!((240..320).contains(&taken), "{taken} of 400");
        let designs: std::collections::HashSet<_> = all.iter().map(Swing::design).collect();
        assert_eq!(designs.len(), EACH * NEW.len() + 1);
        let busy: Vec<_> = all.iter().filter(|s| s.taken()).take(8).collect();
        for (i, a) in busy.iter().enumerate() {
            for b in &busy[i + 1..] {
                let apart = (0..40)
                    .map(|k| (a.angle(k as f32 * 0.2) - b.angle(k as f32 * 0.2)).abs())
                    .fold(0.0, f32::max);
                assert!(apart > 0.05, "{} and {} keep step", a.seed, b.seed);
            }
        }
    }

    /// The legs reach out while the swing goes forward and tuck in while it comes back.
    #[test]
    fn the_legs_work_the_swing() {
        let one = (0..)
            .map(|k| swing(Seat::Belt, k))
            .find(Swing::taken)
            .unwrap();
        let foot = |t: f32| (one.knees(t) * Vec3::NEG_Y).z;
        let (mut out, mut tucked) = (0, 0);
        for k in 0..400 {
            let t = k as f32 * 0.05;
            let speed = (one.angle(t + 0.01) - one.angle(t - 0.01)) / 0.02;
            if speed > 0.8 * one.reach() * 2.2 {
                out += 1;
                assert!(foot(t) > 0.5, "tucked going forward at {t} s");
            } else if speed < -0.8 * one.reach() * 2.2 {
                tucked += 1;
                assert!(foot(t) < 0.0, "out coming back at {t} s");
            }
        }
        assert!(out > 20 && tucked > 20, "{out} {tucked}");
    }

    /// The arms are all but straight as a child leans back and well bent as it sits up, and never
    /// let go of the chains or stretch.
    #[test]
    fn the_arms_bend_at_the_elbow_and_hold_on() {
        for (seat, seed) in [Seat::Plank, Seat::Belt, Seat::Bucket]
            .into_iter()
            .flat_map(|seat| (0..12).map(move |seed| (seat, seed)))
        {
            let one = swing(seat, seed);
            let Some(rider) = one.design().art().rider else {
                continue;
            };
            let long = 0.5 * figure::ARM_M * rider.size;
            for side in [0, 1] {
                let (mut least, mut most) = (1.0_f32, 0.0_f32);
                for k in 0..200 {
                    let t = k as f32 * 0.05;
                    let [upper, fore] = BONES.map(|b| one.arm(t, &rider, side, b));
                    assert!(upper.1.max(fore.1) < 1.01, "{seat:?} {seed}");
                    let end = |at: Isometry3d| at * (Vec3::X * long);
                    assert!(end(upper.0).distance(fore.0.translation.into()) < 1e-3);
                    let hand = end(fore.0);
                    assert!((hand.x.abs() - CHAIN_X_M).abs() < 0.01 && hand.z.abs() < 0.02);
                    let reach = hand.distance(upper.0.translation.into()) / (2.0 * long);
                    (least, most) = (least.min(reach), most.max(reach));
                }
                if seat == Seat::Bucket {
                    assert!(most - least > 0.03, "{seed}: {least} to {most}");
                } else {
                    assert!(least < 0.65 && most > 0.88, "{seed}: {least} to {most}");
                }
            }
        }
    }
}
