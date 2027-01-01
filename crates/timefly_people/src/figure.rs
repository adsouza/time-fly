//! Bodies: put together from where someone's hips, hands and feet are.
use bevy_math::prelude::*;

use super::baby::{self, Baby};
use super::look::{Build, Look};
use super::paint::{Layers, Logo, Rgb, Surface, mix};
use super::pelt;
use super::shape::{Limb, Print, Sleeve, Torso, arm, arm_between, ball, hand as palm};
use timefly_core::culture::hominins::Hominin;

/// What someone wears below the neck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clothes {
    pub shirt: Rgb,
    /// The bands across it, if it has any.
    pub stripes: Option<Rgb>,
    /// What is printed on its chest, if it has no bands.
    pub logo: Option<Logo>,
    /// What is printed on its back, likewise.
    pub back: Option<Logo>,
    pub trousers: Rgb,
    /// The left leg's colour, if it is another.
    pub hose: Option<Rgb>,
    pub belt: Rgb,
    pub shoes: Rgb,
    /// How much of an arm and of a leg is covered.
    pub sleeves: f32,
    pub legs: f32,
    /// What the shirt is made of: hide with the hair on, say, or bare skin.
    pub top: Surface,
    /// The fur round its cuffs and its hem, and round the tops of the boots.
    pub fur: Option<Rgb>,
    /// A pelt hung round the shoulders.
    pub mantle: Option<Rgb>,
    /// How much of a leg the boots cover.
    pub boots: f32,
    /// How much (m) stouter than cloth all of it makes them.
    pub bulk: f32,
    /// The baby they have, on them or in them.
    pub baby: Option<Baby>,
}

/// The pile of a pelt.
pub const FUR: Surface = Surface::Strands;

impl Clothes {
    pub fn new(shirt: Rgb, trousers: Rgb, shoes: Rgb) -> Self {
        Clothes {
            shirt,
            stripes: None,
            logo: None,
            back: None,
            trousers,
            hose: None,
            belt: mix(trousers, [20, 16, 14], 0.4),
            shoes,
            sleeves: 0.9,
            legs: 1.0,
            top: Surface::Weave,
            fur: None,
            mantle: None,
            boots: 0.0,
            bulk: 0.0,
            baby: None,
        }
    }

    /// True when the figure is covered in natural body hair rather than garments.
    pub fn is_bare_fur(&self) -> bool {
        self.top == FUR
            && self.belt == self.shirt
            && self.trousers == self.shirt
            && self.fur.is_none()
    }

    fn sleeve(&self) -> Sleeve {
        Sleeve {
            cloth: (self.top, self.shirt),
            share: self.sleeves,
            fur: self.fur,
            bulk: self.bulk,
            pelt: self.mantle,
        }
    }
}

/// How someone holds themselves, facing `x`. Pairs are the left's, then the right's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub hips: Vec3,
    /// The foot of the neck.
    pub neck: Vec3,
    pub hands: [Vec3; 2],
    pub ankles: [Vec3; 2],
    /// The way their knees bend.
    pub knees: Vec3,
    /// How large they are, of the usual.
    pub size: f32,
}

/// How long (m) an arm is to the hand, and a leg to the ankle.
pub const ARM_M: f32 = 0.6;
pub const LEG_M: f32 = 0.82;
/// How thick (m) an arm is at the shoulder, the elbow and the wrist.
const ARM_THICK_M: [f32; 3] = [0.057, 0.05, 0.036];
/// How thick (m) a leg is at the hip, the knee and the ankle.
const LEG_THICK_M: [f32; 3] = [0.09, 0.072, 0.054];

/// Arm length (m) at `size == 1.0` for `kind`.
pub fn arm_m(kind: Hominin) -> f32 {
    match kind {
        Hominin::Neanderthal => 0.58,
        Hominin::Floresiensis => 0.64,
        Hominin::Australopithecus => 0.72,
        Hominin::Sapiens | Hominin::Denisovan | Hominin::Erectus => ARM_M,
    }
}

/// Leg length (m) at `size == 1.0` for `kind`.
pub fn leg_m(kind: Hominin) -> f32 {
    match kind {
        Hominin::Neanderthal => 0.76,
        Hominin::Denisovan => 0.80,
        Hominin::Floresiensis => 0.78,
        Hominin::Australopithecus => 0.68,
        Hominin::Sapiens | Hominin::Erectus => LEG_M,
    }
}

/// Limb thickness multiplier for `kind`.
pub fn limb_bulk(kind: Hominin) -> f32 {
    match kind {
        Hominin::Neanderthal => 1.18,
        Hominin::Denisovan => 1.14,
        Hominin::Erectus | Hominin::Floresiensis => 1.05,
        Hominin::Australopithecus => 0.96,
        Hominin::Sapiens => 1.0,
    }
}

/// How far off the straight line between two ends the joint of a limb this long is, toward `way`.
pub fn bend(from: Vec3, to: Vec3, long: f32, way: Vec3) -> Vec3 {
    let line = to - from;
    let out = way.reject_from(line.normalize_or(Vec3::Y));
    let half = (long * long - line.length_squared()).max(0.0).sqrt() / 2.0;
    out.normalize_or_zero() * half
}

impl Pose {
    pub fn torso(&self, build: Build) -> Torso {
        Torso::new(self.hips, self.neck, self.size, build)
    }

    pub fn torso_of(&self, build: Build, kind: Hominin) -> Torso {
        Torso::of(self.hips, self.neck, self.size, build, kind)
    }
}

/// The part of the trunk's height that a shirt covers.
pub const SHIRT: [f32; 2] = [0.14, 1.0];

/// The trunk, from the hips to the neck.
pub fn trunk(l: &mut Layers, torso: &Torso, clothes: &Clothes) {
    let Some(baby) = &clothes.baby else {
        return clad(l, torso, clothes);
    };
    let torso = if *baby == Baby::Expected {
        torso.expecting()
    } else {
        *torso
    };
    let clear = Clothes {
        logo: clothes.logo.filter(|_| !matches!(baby, Baby::Front(_))),
        back: clothes.back.filter(|_| !matches!(baby, Baby::Back(_))),
        ..*clothes
    };
    clad(l, &torso, &clear);
    baby::draw(l, &torso, clothes.bulk, baby);
}

/// The trunk in its clothes.
fn clad(l: &mut Layers, torso: &Torso, clothes: &Clothes) {
    if clothes.is_bare_fur() {
        torso.draw(l.on(FUR, clothes.shirt), [0.0, 1.0], clothes.bulk);
        return;
    }
    let bulk = clothes.bulk;
    if let Some(fur) = clothes.fur {
        // A coat over the hips, with a hem of fur.
        torso.draw(l.on(clothes.top, clothes.shirt), [0.02, 0.2], bulk + 0.004);
        torso.draw(l.on(FUR, fur), [-0.06, 0.05], bulk + 0.018);
    } else {
        torso.draw(l.of(clothes.trousers), [0.0, 0.12], bulk + 0.003);
        torso.draw(l.of(clothes.belt), [0.1, 0.16], bulk + 0.006);
    }
    if let Some(pelt) = clothes.mantle {
        // Arms are as large, of the usual, as the trunk is.
        let thick = ARM_THICK_M[0] * torso.size + bulk;
        pelt::drape(l, torso, pelt, bulk, thick);
    }
    let Some(second) = clothes.stripes else {
        torso.draw(l.on(clothes.top, clothes.shirt), SHIRT, bulk);
        for (logo, back) in [(clothes.logo, false), (clothes.back, true)] {
            if let Some(logo) = logo {
                let print = (Surface::Logo(logo), clothes.shirt);
                torso.print(l, print, SHIRT, Print { back, over: bulk });
            }
        }
        return;
    };
    const BANDS: usize = 7;
    for k in 0..BANDS {
        let at = |k: usize| 0.14 + 0.86 * k as f32 / BANDS as f32;
        let colour = [clothes.shirt, second][k % 2];
        torso.draw(l.of(colour), [at(k), at(k + 1)], 0.0);
    }
}

/// A leg from the hip on `side` to the ankle, with its shoe.
pub fn leg(l: &mut Layers, hip: Vec3, ankle: Vec3, way: Vec3, size: f32, dress: (&Clothes, Rgb)) {
    let (clothes, skin) = dress;
    let cloth = clothes.hose.filter(|_| hip.z < 0.0);
    let cloth = cloth.unwrap_or(clothes.trousers);
    let limb = Limb {
        from: hip,
        to: ankle,
        bend: bend(hip, ankle, LEG_M * size, way),
        thick: LEG_THICK_M.map(|r| r * size),
    };
    let leg_surface = if clothes.is_bare_fur() {
        FUR
    } else {
        Surface::Weave
    };
    let cover = (leg_surface, cloth, clothes.legs, clothes.bulk);
    leg_between(l, &limb, cover, skin, [0.0, 1.0]);
    if clothes.boots > 0.0 {
        let top = 1.0 - clothes.boots;
        let boot = l.of(clothes.shoes);
        limb.draw(boot, [top, 1.0], clothes.bulk + 0.008);
        if let Some(fur) = clothes.fur {
            let cuff = [top - 0.02, top + 0.05];
            limb.draw(l.on(FUR, fur), cuff, clothes.bulk + 0.018);
        }
    }
    shoe(l, ankle, limb.at(0.8), size, clothes.shoes);
}

/// A leg between two shares of it, in a `surface` and `cloth` that covers a share and is so thick (m).
fn leg_between(
    l: &mut Layers,
    limb: &Limb,
    (surface, cloth, share, bulk): (Surface, Rgb, f32, f32),
    skin: Rgb,
    [from, to]: [f32; 2],
) {
    if share > from {
        limb.draw(l.on(surface, cloth), [from, share.min(to)], bulk);
    }
    if share < to {
        let bare = l.on(Surface::Skin, skin);
        limb.draw(bare, [(share - 0.02).max(from), to], -0.008);
    }
}

/// A round-toed shoe at `ankle`, whose shin comes from `shin`.
pub fn shoe(l: &mut Layers, ankle: Vec3, shin: Vec3, size: f32, colour: Rgb) {
    let down = (ankle - shin).normalize_or(Vec3::NEG_Y);
    // Its sole square to the shin, but never more than half turned up, and flat where the shin
    // lies across, as with crossed legs.
    let lean = down.x.atan2(down.z.abs() - down.y).clamp(-0.7, 0.7);
    let turn = Quat::from_rotation_z(lean);
    let (mut upper, mut sole) = (
        timefly_geom::Builder::default(),
        timefly_geom::Builder::default(),
    );
    ball(
        &mut upper,
        Vec3::new(0.045, -0.02, 0.0),
        Vec3::new(0.125, 0.062, 0.062),
        [6, 10],
    );
    sole.cuboid(
        Vec3::new(0.045, -0.058, 0.0),
        Vec3::new(0.2, 0.026, 0.096),
        Quat::IDENTITY,
    );
    let put = |p: Vec3| ankle + turn * p * size;
    l.of(colour).append_with(&upper, put);
    l.of(mix(colour, [0, 0, 0], 0.4)).append_with(&sole, put);
}

/// A bare foot on level ground, about the ankle, its toes along `+x`.
pub fn bare_foot(l: &mut Layers, size: f32, skin: Rgb) {
    let ring = Vec3::Y * 0.075 * size;
    timefly_geom::taper(
        l.on(Surface::Skin, skin),
        ring,
        Vec3::ZERO,
        0.048 * size,
        0.044 * size,
    );
    let foot = l.on(Surface::Skin, skin);
    ball(
        foot,
        Vec3::new(0.05 * size, -0.032 * size, 0.0),
        Vec3::new(0.115 * size, 0.04 * size, 0.054 * size),
        [5, 9],
    );
}

/// The arm on `side` of a trunk, from its shoulder to a `hand`.
pub fn reach(
    l: &mut Layers,
    (torso, side): (&Torso, f32),
    hand: Vec3,
    size: f32,
    (clothes, skin): (&Clothes, Rgb),
) {
    let shoulder = torso.shoulder(side);
    let limb = Limb {
        from: shoulder,
        to: hand,
        bend: bend(shoulder, hand, ARM_M * size, elbow_way(side)),
        thick: ARM_THICK_M.map(|r| r * size),
    };
    arm(l, &limb, clothes.sleeve(), skin);
}

/// The way that the elbow on `side` bends.
fn elbow_way(side: f32) -> Vec3 {
    Vec3::new(-0.35, -1.0, 0.55 * side)
}

/// Half an arm or a leg that moves by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bone {
    /// From the shoulder to the elbow, or from the hip to the knee.
    Upper,
    /// From the elbow to the hand, with both; or from the knee to the ankle, with the knee.
    Fore,
}

pub const BONES: [Bone; 2] = [Bone::Upper, Bone::Fore];

/// Half an arm, along `+x` from the joint it turns about: [`Elbow::place`] puts it on someone.
pub fn bone(l: &mut Layers, which: Bone, size: f32, (clothes, skin): (&Clothes, Rgb)) {
    bone_of(l, which, size, (clothes, skin), Hominin::Sapiens);
}

/// Half an arm sized for `kind`.
pub fn bone_of(
    l: &mut Layers,
    which: Bone,
    size: f32,
    (clothes, skin): (&Clothes, Rgb),
    kind: Hominin,
) {
    let bulk = limb_bulk(kind);
    let limb = Limb {
        from: Vec3::ZERO,
        to: Vec3::X * arm_m(kind) * size,
        bend: Vec3::ZERO,
        thick: ARM_THICK_M.map(|r| r * size * bulk),
    };
    let sleeve = clothes.sleeve();
    let mut half = Layers::default();
    let from = match which {
        Bone::Upper => {
            arm_between(&mut half, &limb, sleeve, skin, [0.0, 0.5]);
            0.0
        }
        Bone::Fore => {
            arm_between(&mut half, &limb, sleeve, skin, [0.5, 1.0]);
            palm(&mut half, limb.to, Vec3::X, skin);
            let (joint, thick) = (limb.to / 2.0, ARM_THICK_M[1] * size * bulk);
            if sleeve.share > 0.5 {
                let (surface, colour) = sleeve.cloth;
                let round = Vec3::splat(thick + sleeve.bulk);
                ball(half.on(surface, colour), joint, round, [4, 8]);
            } else {
                let bare = half.on(Surface::Skin, skin);
                ball(bare, joint, Vec3::splat(thick - 0.006), [4, 8]);
            }
            joint.x
        }
    };
    l.append_with(&half, |p| p - Vec3::X * from);
}

/// Half a leg, along `+x` from the joint it turns about: [`Elbow::place`] puts it on someone. The
/// foot is apart: it lies on the ground however the shin is turned ([`flat_shoe`]). It has no boots.
pub fn leg_bone(l: &mut Layers, which: Bone, size: f32, (clothes, skin): (&Clothes, Rgb)) {
    leg_bone_of(l, which, size, (clothes, skin), Hominin::Sapiens);
}

/// Half a leg sized for `kind`, using fur strands when `clothes.is_bare_fur()`.
pub fn leg_bone_of(
    l: &mut Layers,
    which: Bone,
    size: f32,
    (clothes, skin): (&Clothes, Rgb),
    kind: Hominin,
) {
    let bulk = limb_bulk(kind);
    let limb = Limb {
        from: Vec3::ZERO,
        to: Vec3::X * leg_m(kind) * size,
        bend: Vec3::ZERO,
        thick: LEG_THICK_M.map(|r| r * size * bulk),
    };
    let surface = if clothes.is_bare_fur() {
        FUR
    } else {
        Surface::Weave
    };
    let dress = (surface, clothes.trousers, clothes.legs, clothes.bulk);
    let mut half = Layers::default();
    let from = match which {
        Bone::Upper => {
            leg_between(&mut half, &limb, dress, skin, [0.0, 0.5]);
            0.0
        }
        Bone::Fore => {
            leg_between(&mut half, &limb, dress, skin, [0.5, 1.0]);
            let (joint, thick) = (limb.to / 2.0, LEG_THICK_M[1] * size * bulk);
            if clothes.legs > 0.5 {
                let round = Vec3::splat(thick + clothes.bulk);
                ball(half.on(surface, clothes.trousers), joint, round, [5, 9]);
            } else {
                let bare = half.on(Surface::Skin, skin);
                ball(bare, joint, Vec3::splat(thick - 0.008), [5, 9]);
            }
            joint.x
        }
    };
    l.append_with(&half, |p| p - Vec3::X * from);
}

/// A shoe on level ground, about the ankle, its toe along `+x`, and the sock in it.
pub fn flat_shoe(l: &mut Layers, size: f32, shoe_colour: Rgb, sock: Rgb) {
    let ring = Vec3::Y * 0.09 * size;
    timefly_geom::taper(l.of(sock), ring, Vec3::ZERO, 0.052 * size, 0.05 * size);
    shoe(l, Vec3::ZERO, Vec3::Y, size, shoe_colour);
}

/// An arm or a leg that moves: where its ends are, and which way its elbow or its knee points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elbow {
    pub shoulder: Vec3,
    pub hand: Vec3,
    pub way: Vec3,
    /// How long (m) it is, straight.
    pub long: f32,
}

impl Elbow {
    /// The arm on `side` of a `body` whose shoulder is there, holding on at `hand`.
    pub fn on(body: Isometry3d, shoulder: Vec3, side: f32, hand: Vec3, size: f32) -> Self {
        Elbow {
            shoulder: body * shoulder,
            hand,
            way: body.rotation * elbow_way(side),
            long: ARM_M * size,
        }
    }

    /// The leg of someone of this `size` from a `hip` to an `ankle`, its knee bent toward `way`.
    pub fn knee(hip: Vec3, ankle: Vec3, way: Vec3, size: f32) -> Self {
        Elbow {
            shoulder: hip,
            hand: ankle,
            way,
            long: LEG_M * size,
        }
    }

    pub fn joint(&self) -> Vec3 {
        let bent = bend(self.shoulder, self.hand, self.long, self.way);
        self.shoulder.midpoint(self.hand) + bent
    }

    /// Where a [`bone`] or a [`leg_bone`] of it goes, and how many times its length it is drawn: 1
    /// but for one that is too short, which stretches to its hand.
    pub fn place(&self, which: Bone) -> (Isometry3d, f32) {
        let joint = self.joint();
        let (from, to) = match which {
            Bone::Upper => (self.shoulder, joint),
            Bone::Fore => (joint, self.hand),
        };
        let long = (to - from).length() / (0.5 * self.long);
        let turn = Quat::from_rotation_arc(Vec3::X, (to - from).normalize_or(Vec3::X));
        (Isometry3d::new(from, turn), long)
    }
}

/// Someone's whole body, but for the head.
pub fn body(look: &Look, clothes: &Clothes, pose: &Pose) -> Layers {
    let mut l = armless(look, clothes, pose);
    let torso = pose.torso(look.build);
    for (side, hand) in [-1.0, 1.0].into_iter().zip(pose.hands) {
        reach(
            &mut l,
            (&torso, side),
            hand,
            pose.size,
            (clothes, look.skin()),
        );
    }
    l
}

/// The body of someone whose arms move by themselves, but for those and the head.
pub fn armless(look: &Look, clothes: &Clothes, pose: &Pose) -> Layers {
    let mut l = Layers::default();
    let (skin, size) = (look.skin(), pose.size);
    trunk(&mut l, &pose.torso(look.build), clothes);
    for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
        let hip = pose.hips + Vec3::Z * side * 0.088 * size;
        let ankle = pose.ankles[k];
        leg(&mut l, hip, ankle, pose.knees, size, (clothes, skin));
    }
    l
}
