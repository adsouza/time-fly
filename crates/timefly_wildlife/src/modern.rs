//! Animals of recent snapshots. Their native ranges, which subdivide the
//! game's broad biomes, are in `data/ecology/animals.json`.
use super::coat::{Coat, Pattern, Skin};
use super::*;
use Animal::*;
use bevy_math::Affine3A;
use legs::{Make, Stand};
use limbs::{Bone, Limb, Swing};
use timefly_core::ease::smoothstep_f32;
use timefly_core::fauna::colonies::shore_ground;
pub use timefly_core::fauna::modern::{ALL, Animal, coastal};
pub const BASE: usize = cenozoic::BASE + cenozoic::ALL.len();
pub fn shore(v: &Land<'_>, centre: DVec2, seed: u32) -> Option<(usize, DVec3, f32)> {
    use timefly_core::geo::{geo_to_latlon, render_to_geo};
    let (x, z) = (centre.x, centre.y);
    let (lat, lon) = geo_to_latlon(render_to_geo(v.grid.spec.frame().local_to_dir(x, z)));
    let s = coastal(v.grid.spec.snapshot, lat, lon, seed)?;
    let h = shore_ground(v.grid, v.settings, x, z, shore_top_m(s))?;
    Some((
        BASE + s as usize,
        DVec3::new(x, h as f64, z),
        (seed % 628) as f32 * 0.01,
    ))
}

/// How high above the sea a shore animal may stand (m). Most of Antarctica's coast is the
/// flat top of an ice shelf or ice cliff 20 to 50 m above the water, where penguins gather at
/// the edge; walruses and polar bears keep to low shores and beaches.
pub fn shore_top_m(s: Animal) -> f32 {
    if s == Penguin { 60. } else { 12. }
}

pub fn footprint(s: Animal) -> (f32, f32, f32, f64) {
    match s {
        GiantAnteater => (-1.38, 1.08, 0.26, 0.065),
        Armadillo => (-0.58, 0.55, 0.21, 0.04),
        Python | Boa => (-0.65, 0.65, 0.65, 0.04),
        Dodo => (-0.52, 0.68, 0.29, 0.06),
        GilaMonster => (-0.27, 0.24, 0.1, 0.03),
        SunBear => (-0.62, 1., 0.3, 0.07),
        Perentie => lizards::footprint(lizards::Lizard::Perentie),
        Tegu => lizards::footprint(lizards::Lizard::Tegu),
        Llama => (-0.79, 0.98, 0.34, 0.082),
        SnowLeopard => (-1.18, 0.92, 0.45, 0.1),
        Ostrich => (-0.83, 0.94, 0.49, 0.09),
        Emu => (-0.70, 0.74, 0.38, 0.08),
        IcelandicHorse | Zebra => (-0.93, 1.4, 0.3, 0.09),
        Elephant => (-2.5, 3.5, 1.3, 0.16),
        Giraffe => (-1.8, 2.5, 0.7, 0.13),
        Dragon | Peacock | Roo => (-2., 1., 0.45, 0.075),
        Rhino | Moose => (-1.85, 2.4, 0.85, 0.12),
        _ => (-1.6, 1.6, 0.65, 0.1),
    }
}

type Model = Vec<(Painted, Motion)>;
const BLACK: [u8; 3] = [32, 26, 24];
const WHITE: [u8; 3] = [238, 229, 205];
const GOLD: [u8; 3] = [231, 157, 44];
use Vec3 as V;
fn blob(b: &mut Builder, p: [f32; 3], r: [f32; 3]) {
    oval(b, p.into(), r.into());
}
fn line(b: &mut Builder, a: [f32; 3], z: [f32; 3], r: f32, t: f32) {
    taper(b, a.into(), z.into(), r, t);
}
fn model_parts(layers: impl IntoIterator<Item = (Builder, [u8; 3])>) -> Model {
    layers
        .into_iter()
        .filter(|(b, _)| !b.is_empty())
        .map(|(b, c)| (painted(b, c), Motion::Breathe))
        .collect()
}
pub fn model(s: Animal) -> Model {
    if s == GiantAnteater {
        // Carry the shag across the grey back, pale forelegs and dark plume.
        skinned_all(bare_model(s), skin(s))
    } else {
        skinned(bare_model(s), skin(s))
    }
}

/// The skin under a species' coat colour.
pub fn skin(s: Animal) -> coat::Skin {
    use coat::Skin::*;
    match s {
        // Feathers.
        Peacock | Penguin | Ostrich | Emu | Dodo => Smooth,
        // The plates of their shells; the scales on their legs and heads are `fauna::turtle`'s.
        Tortoise | Turtle => Smooth,
        Grizzly | Polar | Gorilla | Orangutan | Llama | Panda | GiantAnteater | SnowLeopard => Shag,
        Giraffe | Zebra | Moose | Tiger | Lion | Leopard | IcelandicHorse | Roo | SunBear => Fur,
        Elephant | Rhino | Tapir | Walrus | Armadillo => Hide,
        Dragon | LandIguana | MarineIguana | Python | Boa => Scales,
        Perentie | Tegu => FineScales,
        GilaMonster => Beads,
    }
}

fn bare_model(s: Animal) -> Model {
    match s {
        Roo => kangaroo::model(),
        Penguin | Peacock => bird(s),
        Walrus => walrus(),
        Gorilla | Orangutan => ape(s),
        Tortoise | Turtle => fauna::turtle(s == Tortoise),
        LandIguana | MarineIguana => fauna::iguana(s == MarineIguana),
        GiantAnteater => fauna::giant_anteater(),
        Armadillo => fauna::armadillo(),
        Ostrich => fauna::ostrich(),
        Emu => fauna::emu(),
        Llama => llama::model(),
        Dodo => fauna::dodo(),
        Python | Boa => snakes::model(s == Boa),
        Panda => bamboo::panda(),
        IcelandicHorse => horses::model(0),
        Zebra => zebras::model(),
        GilaMonster => gila::model(),
        Perentie => lizards::model(lizards::Lizard::Perentie),
        Tegu => lizards::model(lizards::Lizard::Tegu),
        _ => quadruped(s, true),
    }
}
fn bird(s: Animal) -> Model {
    let (mut plumage, mut bib, mut accent, mut dark) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let peng = s == Penguin;
    let x = if peng { 0.06 } else { 0.32 };
    blob(
        &mut plumage,
        [0., 0.5, 0.],
        if peng {
            [0.235, 0.505, 0.23]
        } else {
            [0.36, 0.22, 0.21]
        },
    );
    line(&mut plumage, [0.06, 0.54, 0.], [x, 1., 0.], 0.16, 0.088);
    let (mut skull, mut beak, mut eyes) =
        (Builder::default(), Builder::default(), Builder::default());
    blob(&mut skull, [x, 1.04, 0.], [0.148, 0.15, 0.135]);
    line(
        &mut beak,
        [x + 0.1, 1.04, 0.],
        [x + 0.32, 1., 0.],
        0.047,
        0.004,
    );
    for d in [-1., 1.] {
        blob(&mut eyes, [x + 0.088, 1.075, 0.103 * d], [0.019; 3]);
        line(
            &mut dark,
            [0., 0.45, 0.09 * d],
            [0., 0.035, 0.09 * d],
            0.027,
            0.018,
        );
        blob(&mut dark, [0.06, 0.027, 0.09 * d], [0.12, 0.032, 0.055]);
        if peng {
            line(
                &mut plumage,
                [0.01, 0.78, 0.18 * d],
                [-0.12, 0.24, 0.3 * d],
                0.078,
                0.018,
            );
            blob(&mut beak, [0.055, 0.968, 0.119 * d], [0.063, 0.087, 0.025]);
        } else {
            line(
                &mut skull,
                [x, 1.13, 0.],
                [x - 0.07, 1.31, 0.06 * d],
                0.01,
                0.018,
            );
        }
    }
    if peng {
        blob(&mut bib, [0.106, 0.48, 0.], [0.182, 0.422, 0.208]);
        blob(&mut accent, [0.148, 0.843, 0.], [0.079, 0.094, 0.114]);
    } else {
        for i in -12..=12 {
            let a = i as f32 * 0.108;
            let end = V::new(-0.69, 0.44 + 1.35 * a.cos(), 1.35 * a.sin());
            taper(&mut bib, V::new(-0.18, 0.44, 0.), end, 0.027, 0.093);
            oval(&mut accent, end + V::X * 0.049, V::new(0.065, 0.078, 0.074));
            oval(
                &mut plumage,
                end + V::X * 0.098,
                V::new(0.031, 0.052, 0.045),
            );
        }
    }
    let mut parts = model_parts([
        (plumage, if peng { [24, 31, 40] } else { [23, 83, 192] }),
        (bib, if peng { WHITE } else { [24, 126, 86] }),
        (accent, GOLD),
        (dark, BLACK),
    ]);
    parts.extend(head_parts(
        [
            (skull, if peng { [24, 31, 40] } else { [23, 83, 192] }),
            (beak, GOLD),
            (eyes, BLACK),
        ],
        V::new(x, 1., 0.),
        Style::Bird,
    ));
    parts
}
fn walrus() -> Model {
    let (mut hide, mut teeth, mut face, mut eyes) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    blob(&mut hide, [-0.23, 0.49, 0.], [1.36, 0.54, 0.65]);
    blob(&mut hide, [0.78, 0.82, 0.], [0.62, 0.68, 0.59]);
    let mut skull = Builder::default();
    blob(&mut skull, [1.09, 1.16, 0.], [0.4, 0.37, 0.43]);
    for d in [-1., 1.] {
        blob(&mut hide, [-1.48, 0.095, d * 0.29], [0.39, 0.095, 0.23]);
        blob(&mut hide, [0.68, 0.11, d * 0.59], [0.49, 0.12, 0.32]);
        blob(&mut face, [1.41, 1.07, d * 0.164], [0.197, 0.197, 0.204]);
        blob(&mut eyes, [1.36, 1.3, d * 0.266], [0.044; 3]);
        line(
            &mut teeth,
            [1.43, 1., d * 0.237],
            [1.57, 0.25, d * 0.31],
            0.078,
            0.014,
        );
        for i in 0..6 {
            let z = d * (0.058 + i as f32 * 0.052);
            line(
                &mut teeth,
                [1.56, 1.12, z],
                [1.67, 0.93, z * 1.2],
                0.009,
                0.002,
            );
        }
    }
    let mut parts = model_parts([(hide, [121, 79, 61])]);
    parts.extend(head_parts(
        [
            (skull, [121, 79, 61]),
            (face, [188, 149, 112]),
            (teeth, WHITE),
            (eyes, BLACK),
        ],
        V::new(0.96, 1.1, 0.),
        Style::Giant,
    ));
    parts
}
/// A piece of an ape's feeding arm: the upper arm turns at the shoulder, the forearm, with the
/// hand and the leaves in it, follows at the elbow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arm {
    Upper,
    Fore,
    Palm,
    /// The leaves, let go as it walks off.
    Leaves,
}
impl Arm {
    /// The piece of a leg it is while the ape walks on its knuckles.
    pub fn bone(self) -> Bone {
        match self {
            Arm::Upper => Bone::Thigh,
            Arm::Fore => Bone::Shin,
            Arm::Palm | Arm::Leaves => Bone::Foot,
        }
    }
}
/// The feeding (right) arm's joints at rest, the knuckles on the ground, and where the hand
/// brings the leaves: just in front of the mouth.
const SHOULDER: V = V::new(0.16, 1.1, 0.36);
const ELBOW: V = V::new(0.08, 0.6, 0.55);
const WRIST: V = V::new(0.36, 0.17, 0.43);
const HAND: V = V::new(0.41, 0.075, 0.43);
/// How a piece of an arm that rests on the ground as `foot` has it lies with the hand `reach` of
/// the way to the mouth: it leaves the ground at once.
pub fn fed(arm: Arm, reach: f32, foot: Swing) -> Swing {
    let (turn, shift) = feed_pose(arm, reach);
    let off = smoothstep_f32(0., 0.25, reach);
    Swing {
        turn: foot.turn.slerp(turn, off),
        shift: foot.shift.lerp(shift, off),
    }
}
/// An ape's leg on the +z side: short, the knee turned out, the whole sole on the ground.
const SHORT_LEG: Limb = Limb {
    hip: V::new(-0.32, 0.73, 0.22),
    knee: V::new(-0.12, 0.44, 0.34),
    ankle: V::new(-0.35, 0.13, 0.29),
    ball: V::new(-0.2, 0., 0.3),
};
/// `limb` on the side of `d`, 1 or -1.
fn mirrored(limb: Limb, d: f32) -> Limb {
    let across = |p: V| p * V::new(1., 1., d);
    Limb {
        hip: across(limb.hip),
        knee: across(limb.knee),
        ankle: across(limb.ankle),
        ball: across(limb.ball),
    }
}
const MOUTH: V = V::new(0.7, 1.17, 0.1);
/// One feeding round: lift a handful of leaves, hold it at the mouth, lower the arm, chew.
const FEED_PERIOD_S: f32 = 7.;

/// Where an ape is in its feeding round, 0 to 1.
pub fn feed_cycle(clock: f32, phase: f32) -> f32 {
    ((clock + phase * 2.3) / FEED_PERIOD_S).fract()
}
/// How far the arm has lifted toward the mouth, 0 (on the ground) to 1 (at the mouth).
pub fn feed_reach(cycle: f32) -> f32 {
    smoothstep_f32(0., 0.14, cycle) * (1. - smoothstep_f32(0.26, 0.4, cycle))
}
/// How hard the jaw chews: from just before the hand leaves the mouth until late in the round.
pub fn feed_chew(cycle: f32) -> f32 {
    smoothstep_f32(0.18, 0.24, cycle) * (1. - smoothstep_f32(0.8, 0.9, cycle))
}

/// The arm at the mouth: the shoulder's and the elbow's turns (absolute, in model space) that
/// put the hand at [`MOUTH`], the elbow swung down and out (two-bone IK).
fn arm_at_mouth() -> (Quat, Quat) {
    let (upper, fore) = (ELBOW - SHOULDER, HAND - ELBOW);
    let (a, b) = (upper.length(), fore.length());
    let to = MOUTH - SHOULDER;
    let d = to.length().clamp((a - b).abs() + 1e-3, a + b - 1e-3);
    let n = to.normalize();
    let along = (a * a - b * b + d * d) / (2. * d);
    let pole = V::new(0., -0.6, 1.);
    let side = (pole - n * pole.dot(n)).normalize();
    let elbow = SHOULDER + n * along + side * (a * a - along * along).max(0.).sqrt();
    (
        Quat::from_rotation_arc(upper.normalize(), (elbow - SHOULDER).normalize()),
        Quat::from_rotation_arc(fore.normalize(), (MOUTH - elbow).normalize()),
    )
}

/// The part's turn and the model-space shift that goes with it (p -> turn * p + shift) with
/// the arm `reach` of the way to the mouth.
pub fn feed_pose(arm: Arm, reach: f32) -> (Quat, V) {
    let (shoulder, elbow) = arm_at_mouth();
    let upper = Quat::IDENTITY.slerp(shoulder, reach);
    match arm {
        Arm::Upper => (upper, SHOULDER - upper * SHOULDER),
        Arm::Fore | Arm::Palm | Arm::Leaves => {
            let fore = Quat::IDENTITY.slerp(elbow, reach);
            let at = SHOULDER + upper * (ELBOW - SHOULDER);
            (fore, at - fore * ELBOW)
        }
    }
}

/// How long, deep and broad the skull of `s` is, half of each, for a head of size `q`.
fn skull(s: Animal, q: f32) -> [f32; 3] {
    match s {
        Lion | Tiger | Leopard | SnowLeopard => [q * 0.95, q * 0.92, q],
        Giraffe => [q * 1.02, q * 0.78, q * 0.76],
        _ => [q * 1.08, q, q],
    }
}

/// How far ahead of and below the middle of a head of size `q` the muzzle of `s` is, over `q`, and
/// its half-sizes: a cat's short and broad with the eyes to the front, a bear's long and narrow,
/// a sun bear's between the two, a grazer's long face sloping down to the nose.
fn muzzle(s: Animal, q: f32) -> (f32, f32, [f32; 3]) {
    let (ahead, drop, half) = match s {
        Giraffe | Moose | Rhino => (1.41, 0.34, [0.78, 0.56, 0.66]),
        Lion | Tiger | Leopard | SnowLeopard => (0.6, 0.34, [0.46, 0.42, 0.58]),
        SunBear => (0.98, 0.26, [0.62, 0.46, 0.56]),
        Grizzly | Polar => (1.22, 0.3, [0.72, 0.48, 0.5]),
        _ => (1.09, 0.34, [0.78, 0.56, 0.66]),
    };
    (ahead, drop, half.map(|v| v * q))
}

/// How far ahead of the middle of its head, and to either side, `s` has its eyes, over the size of
/// the head.
fn eye(s: Animal) -> [f32; 2] {
    match s {
        Lion | Tiger | Leopard | SnowLeopard => [0.76, 0.5],
        Giraffe => [0.42, 0.68],
        _ => [0.705, 0.694],
    }
}

/// A giraffe's neck, deep where it leaves the chest and slender below the head, and the short
/// stiff mane down its back.
fn giraffe_neck(neck: &mut Builder, mane: &mut Builder) {
    let crest = [
        (V::new(0.5, 2.62, 0.), 0.56),
        (V::new(0.82, 2.86, 0.), 0.44),
        (V::new(1.04, 3.2, 0.), 0.315),
        (V::new(1.2, 3.62, 0.), 0.24),
        (V::new(1.35, 4.08, 0.), 0.195),
        (V::new(1.49, 4.5, 0.), 0.165),
        (V::new(1.6, 4.8, 0.), 0.15),
    ];
    tube(neck, &crest, 0.74);
    let back = V::new(-0.94, 0.34, 0.);
    let hair: Vec<_> = (crest[1..].iter())
        .map(|&(at, r)| (at + back * (r + 0.005), 0.05))
        .collect();
    tube(mane, &hair, 0.5);
}

/// A leg of an ape and its thigh, its shin and its foot.
fn ape_leg(limb: Limb) -> (Limb, [Builder; 3]) {
    let [mut thigh, mut shin, mut sole] = [(); 3].map(|()| Builder::default());
    oval(&mut thigh, limb.hip, V::new(0.21, 0.24, 0.17));
    taper(&mut thigh, limb.hip, limb.knee, 0.19, 0.125);
    oval(&mut thigh, limb.knee, V::splat(0.13));
    taper(&mut shin, limb.knee, limb.ankle, 0.125, 0.09);
    oval(&mut shin, limb.ankle, V::splat(0.092));
    let toes = limb.ball + V::Y * 0.055;
    oval(
        &mut sole,
        V::new(limb.ankle.x + 0.02, 0.06, limb.ankle.z),
        V::new(0.1, 0.06, 0.075),
    );
    taper(&mut sole, limb.ankle, toes, 0.08, 0.055);
    oval(&mut sole, toes, V::new(0.13, 0.055, 0.092));
    (limb, [thigh, shin, sole])
}

/// The arm of an ape on the side of `d`, as a leg to walk on, and its upper arm, its forearm and
/// its hand, folded so that the knuckles bear on the ground.
fn ape_arm(d: f32) -> (Limb, [Builder; 3]) {
    let limb = Limb {
        hip: SHOULDER,
        knee: ELBOW,
        ankle: WRIST,
        ball: V::new(HAND.x, 0., HAND.z),
    };
    let limb = mirrored(limb, d);
    let [mut upper, mut fore, mut palm] = [(); 3].map(|()| Builder::default());
    oval(&mut upper, limb.hip, V::new(0.2, 0.22, 0.19));
    taper(&mut upper, limb.hip, limb.knee, 0.19, 0.14);
    oval(&mut upper, limb.knee, V::splat(0.145));
    taper(&mut fore, limb.knee, limb.ankle, 0.145, 0.085);
    oval(&mut fore, limb.ankle, V::splat(0.088));
    let hand = V::new(HAND.x, HAND.y, d * HAND.z);
    taper(&mut palm, limb.ankle, hand, 0.075, 0.075);
    oval(&mut palm, hand, V::new(0.115, 0.075, 0.1));
    (limb, [upper, fore, palm])
}

fn ape(s: Animal) -> Model {
    let (mut fur, mut trim) = (Builder::default(), Builder::default());
    let mut leaves = Builder::default();
    let mut limbs = Vec::new();
    let gor = s == Gorilla;
    let coat = if gor { [47, 45, 43] } else { [170, 70, 24] };
    // A gorilla's skin is black. An orangutan is born with a pink face that darkens to a deep
    // brown, here still paler round the eyes and on the muzzle.
    let (skin, muzzle, palms) = if gor {
        ([39, 31, 30], [39, 31, 30], [39, 31, 30])
    } else {
        ([92, 68, 56], [136, 103, 85], [62, 47, 41])
    };
    let mut pale = Builder::default();
    blob(&mut fur, [-0.1, 0.79, 0.], [0.46, 0.46, 0.385]);
    blob(&mut fur, [0.12, 1.06, 0.], [0.37, 0.39, 0.55]);
    let (mut skull, mut face, mut eyes) =
        (Builder::default(), Builder::default(), Builder::default());
    blob(&mut skull, [0.32, 1.32, 0.], [0.29, 0.32, 0.28]);
    blob(&mut face, [0.52, 1.32, 0.], [0.146, 0.213, 0.215]);
    blob(&mut pale, [0.58, 1.22, 0.], [0.161, 0.115, 0.163]);
    if gor {
        blob(&mut trim, [-0.29, 0.913, 0.], [0.285, 0.357, 0.392]);
    }
    for d in [-1., 1.] {
        if !gor {
            blob(&mut face, [0.49, 1.33, 0.203 * d], [0.1, 0.19, 0.134]);
            blob(&mut pale, [0.62, 1.38, 0.084 * d], [0.038, 0.042, 0.05]);
            // Its beard hangs from the cheeks.
            blob(&mut skull, [0.47, 1.12, 0.11 * d], [0.09, 0.11, 0.075]);
        }
        let ahead = if gor { 0.645 } else { 0.656 };
        blob(&mut eyes, [ahead, 1.382, 0.089 * d], [0.019; 3]);
        limbs.push((d, ape_leg(mirrored(SHORT_LEG, d)), ape_arm(d)));
    }
    // A handful of leaves held in the feeding hand.
    for (dx, dy, dz, r) in [
        (0.06, 0.1, 0.02, 0.09),
        (0.12, 0.16, -0.05, 0.065),
        (0.0, 0.18, 0.07, 0.06),
    ] {
        blob(
            &mut leaves,
            [HAND.x + dx, HAND.y + dy, HAND.z + dz],
            [r, r * 0.55, r * 0.9],
        );
    }
    let mut parts = model_parts([(fur, coat), (trim, [149, 141, 124])]);
    for (_, motion) in &mut parts {
        *motion = Motion::Heave(0.79);
    }
    for (d, (short, [thigh, shin, sole]), (long, [upper, fore, palm])) in limbs {
        for (b, c, bone) in [
            (thigh, coat, Bone::Thigh),
            (shin, coat, Bone::Shin),
            (sole, palms, Bone::Foot),
        ] {
            parts.push((painted(b, c), Motion::Leg(short, bone)));
        }
        for (b, c, arm) in [
            (upper, coat, Arm::Upper),
            (fore, coat, Arm::Fore),
            (palm, palms, Arm::Palm),
        ] {
            // The right arm (+z) feeds; the left stays on its knuckles.
            let motion = if d > 0. {
                Motion::Feed(arm, long)
            } else {
                Motion::Leg(long, arm.bone())
            };
            parts.push((painted(b, c), motion));
        }
        if d > 0. {
            let held = Motion::Feed(Arm::Leaves, long);
            parts.push((painted(std::mem::take(&mut leaves), [74, 116, 46]), held));
        }
    }
    parts.extend(head_parts(
        [
            (skull, coat),
            (face, skin),
            (pale, muzzle),
            (eyes, if gor { [170, 157, 128] } else { [38, 24, 18] }),
        ],
        V::new(0.26, 1.29, 0.),
        Style::Ape,
    ));
    jaws(
        &mut parts,
        V::new(0.497, 1.14, 0.),
        if gor { 0.211 } else { 0.18 },
        muzzle,
        0.79,
    );
    // The jaw chews what the hand brought, and still gapes at an intruder.
    for (_, motion) in &mut parts {
        if let Motion::Jaw(hinge, angle) = *motion {
            *motion = Motion::Munch(hinge, angle);
        }
    }
    parts
}

// Half length, barrel height, depth, width, head centre and skull radius in metres.
fn head_parts(
    layers: impl IntoIterator<Item = (Builder, [u8; 3])>,
    pivot: V,
    style: Style,
) -> Model {
    let mut parts = model_parts(layers);
    for (_, motion) in &mut parts {
        *motion = Motion::Head(pivot, style);
    }
    parts
}

fn jaws(parts: &mut Model, hinge: V, size: f32, coat: [u8; 3], angle: f32) {
    let (mut chin, mut inside, mut teeth) =
        (Builder::default(), Builder::default(), Builder::default());
    let at = |x, y, z| hinge + size * V::new(x, y, z);
    oval(
        &mut chin,
        at(0.51, -0.09, 0.),
        size * V::new(0.59, 0.24, 0.55),
    );
    oval(
        &mut inside,
        at(0.54, 0.078, 0.),
        size * V::new(0.52, 0.14, 0.48),
    );
    for d in [-1., 1.] {
        taper(
            &mut teeth,
            at(0.82, 0.1, d * 0.34),
            at(0.76, 0.37, d * 0.34),
            0.092 * size,
            0.012 * size,
        );
    }
    for (b, c) in [(chin, coat), (inside, [115, 43, 47]), (teeth, WHITE)] {
        parts.push((painted(b, c), Motion::Jaw(hinge, angle)));
    }
}

pub fn lioness() -> Model {
    quadruped(Lion, false)
}

/// How a species is drawn while the player comes by: big cats and polar bears rest lying down,
/// grizzlies rear up on their hind legs (clawing at a tree's bark where there is one,
/// [`bears`]), the rest stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    Standing,
    /// On its feet, to walk about: a kind that rests otherwise.
    OnFoot,
    Lying,
    Rearing {
        clawing: bool,
    },
    /// Lying along a tree's bough, legs and tail hanging (a leopard, [`boughs`]).
    Draped,
}

fn stance(s: Animal) -> Stance {
    match s {
        // A polar bear has no tree out on the ice and snow: it lies down like the cats.
        Lion | Tiger | Leopard | SnowLeopard | Polar => Stance::Lying,
        Grizzly | SunBear => Stance::Rearing { clawing: false },
        _ => Stance::Standing,
    }
}

/// A leopard draped along a bough, the bough with it ([`boughs`]).
pub fn draped_leopard() -> Model {
    quadruped_in(Leopard, true, Stance::Draped)
}

/// A bear reared up against a tree, clawing at its bark ([`bears`]).
pub fn clawing_bear(s: Animal) -> Model {
    quadruped_in(s, true, Stance::Rearing { clawing: true })
}

/// A cat or a bear, which rests lying down or reared, on its feet; a lion `mane`d or not.
pub fn on_foot(s: Animal, mane: bool) -> Model {
    skinned(quadruped_in(s, mane, Stance::OnFoot), skin(s))
}

/// Where the legs of `s` stand, its body `l` long, `r` deep and `w` broad about `h`, and its
/// `leg` as thick as it is drawn; `None` for those whose legs don't move.
fn stand(s: Animal, stance: Stance, [l, h, r, w, leg]: [f32; 5]) -> Option<Stand> {
    if !matches!(stance, Stance::Standing | Stance::OnFoot) {
        return None;
    }
    let (make, shoulder, hip) = match s {
        Lion | Tiger | Leopard | SnowLeopard => (
            Make::Toes,
            [0.62 * l, h + 0.1 * r],
            [-0.62 * l, h + 0.12 * r],
        ),
        Grizzly | Polar | SunBear => (
            Make::Soles,
            [0.6 * l, h + 0.1 * r],
            [-0.58 * l, h + 0.05 * r],
        ),
        Elephant | Rhino => (Make::Pillars, [0.62 * l, h], [-0.62 * l, h - 0.05 * r]),
        Giraffe => (
            Make::Hooves,
            [0.6 * l, h + 0.1 * r],
            [-0.6 * l, h - 0.12 * r],
        ),
        Moose | Tapir => (Make::Hooves, [0.6 * l, h], [-0.6 * l, h]),
        _ => return None,
    };
    // Cats set their feet near the middle line.
    let astride = if make == Make::Toes { 0.4 } else { 0.55 } * w;
    Some(Stand {
        make,
        shoulder,
        hip,
        wide: if make == Make::Pillars { 0.46 } else { 0.52 } * w,
        astride,
        thick: 0.95 * leg,
    })
}

/// A cat's whisker pads either side of its `nose`, and a tiger's or a snow leopard's pale cheek
/// ruffs, on a head of size `q` at `x`, `y`.
fn whiskers(pale: &mut Builder, s: Animal, nose: [f32; 3], [x, y, q]: [f32; 3]) {
    let ruffs = matches!(s, Tiger | SnowLeopard);
    for d in [-1., 1.] {
        blob(
            pale,
            [nose[0] + q * 0.12, nose[1] - q * 0.08, q * 0.2 * d],
            [q * 0.3, q * 0.26, q * 0.26],
        );
        if ruffs {
            blob(
                pale,
                [x + q * 0.42, y - q * 0.42, q * 0.6 * d],
                [q * 0.3, q * 0.3, q * 0.2],
            );
        }
    }
}

/// A sun bear's golden crescent, open to the throat, on the chest of a body `l` long to either
/// side, `r` deep and `w` broad about `h`, with its head of size `q` at `x`, `y`.
fn chest_mark(mark: &mut Builder, [l, h, r, w]: [f32; 4], [x, y, q]: [f32; 3]) {
    let skin = |ahead: f32, round: f32| {
        let (s, c) = round.sin_cos();
        let slim = (1. - (ahead / l).powi(2)).max(0.).sqrt();
        let body = V::new(ahead, h - r * slim * c, w * slim * s);
        // The neck, as [`quadruped_in`] draws it.
        let t = (ahead - 0.576 * l) / (x - 0.576 * l);
        if t < 0. {
            return body;
        }
        let thick = 0.83 * r + t * (0.82 * q - 0.83 * r);
        let neck = V::new(ahead, h + t * (y - h) - thick * c, thick * s);
        let out = |p: V| V::new(0., p.y - h, p.z).length();
        if out(neck) > out(body) { neck } else { body }
    };
    let crescent: Vec<_> = (-6..=6)
        .map(|i| {
            let t = i as f32 / 6.;
            let thin = 1. - 0.65 * t.abs();
            (skin((0.5 + 0.3 * t * t) * l, 0.85 * t), 0.13 * r * thin)
        })
        .collect();
    tube(mark, &crescent, 1.);
}

/// The tail of an elephant `l` long to either side and `r` deep about `h` (m), tufted.
fn elephant_tail([l, h, r]: [f32; 3], coat: [u8; 3]) -> (Painted, Motion) {
    let mut tail = Builder::default();
    let root = V::new(-0.95 * l, h + 0.2 * r, 0.);
    let end = V::new(-1.2 * l, 0.45 * h, 0.);
    let bend = V::new(-1.14 * l, 0.8 * h, 0.);
    cenozoic::curve(&mut tail, &[root, bend, end], 0.07, 0.035);
    oval(&mut tail, end, V::new(0.05, 0.13, 0.05));
    (painted(tail, coat), Motion::Swish(root, false))
}

/// The tail of a cat on its feet, carried behind it from `base`, low, the end turned up; and a
/// lion's tuft.
fn carried_tail(s: Animal, base: V, [l, h]: [f32; 2]) -> [Builder; 2] {
    let (mut tail, mut tuft) = (Builder::default(), Builder::default());
    let (thick, long) = if s == SnowLeopard {
        (0.075, 1.2)
    } else {
        (0.05, 1.)
    };
    let at = |x: f32, y: f32| V::new((-0.82 - x * long) * l, y * h, 0.);
    let tip = at(1.12, 0.52);
    let path = [base, at(0.2, 0.86), at(0.45, 0.56), at(0.78, 0.4), tip];
    cenozoic::curve(&mut tail, &path, thick, 0.45 * thick);
    oval(&mut tail, tip, V::splat(0.46 * thick));
    if s == Lion {
        oval(&mut tuft, tip, V::new(0.093, 0.06, 0.06));
    }
    [tail, tuft]
}

fn quadruped(s: Animal, mane: bool) -> Model {
    quadruped_in(s, mane, stance(s))
}

type QuadSpec = (f32, f32, f32, f32, f32, f32, f32, [u8; 3], [u8; 3]);

fn quadruped_spec(s: Animal) -> QuadSpec {
    match s {
        Elephant => (
            1.78,
            1.97,
            1.12,
            0.98,
            1.54,
            2.34,
            0.78,
            [132, 126, 118],
            WHITE,
        ),
        Rhino => (
            1.35,
            1.12,
            0.73,
            0.66,
            1.49,
            0.92,
            0.43,
            [123, 118, 109],
            WHITE,
        ),
        Giraffe => (
            1.14,
            2.54,
            0.77,
            0.54,
            1.68,
            4.85,
            0.3,
            [234, 193, 118],
            [137, 74, 32],
        ),
        Moose => (
            1.13,
            1.43,
            0.55,
            0.46,
            1.34,
            1.78,
            0.32,
            [92, 61, 42],
            [201, 168, 117],
        ),
        Tapir => (
            0.89,
            0.71,
            0.447,
            0.35,
            0.89,
            0.8,
            0.23,
            [91, 66, 56],
            WHITE,
        ),
        Dragon => (
            0.56,
            0.204,
            0.166,
            0.195,
            0.848,
            0.294,
            0.127,
            [112, 111, 74],
            [185, 155, 97],
        ),
        Polar => (
            1.12,
            0.934,
            0.55,
            0.504,
            1.31,
            1.04,
            0.296,
            WHITE,
            [190, 180, 157],
        ),
        Grizzly => (
            0.99,
            0.907,
            0.575,
            0.516,
            1.046,
            1.026,
            0.324,
            [103, 70, 44],
            [166, 123, 81],
        ),
        SunBear => (
            0.55,
            0.47,
            0.235,
            0.215,
            0.66,
            0.565,
            0.175,
            [46, 40, 37],
            [208, 160, 98],
        ),
        Lion => (
            0.91,
            0.704,
            0.372,
            0.323,
            0.92,
            0.94,
            0.288,
            [205, 151, 80],
            [106, 58, 29],
        ),
        Tiger => (
            0.96,
            0.72,
            0.367,
            0.31,
            0.983,
            0.91,
            0.259,
            [223, 121, 39],
            BLACK,
        ),
        Leopard => (
            0.712,
            0.54,
            0.26,
            0.23,
            0.716,
            0.73,
            0.195,
            [210, 157, 72],
            BLACK,
        ),
        // The coat also colours the aerial dash. Keep it warmer and darker than snow.
        SnowLeopard => (
            0.65,
            0.5,
            0.27,
            0.24,
            0.66,
            0.68,
            0.194,
            [204, 193, 175],
            BLACK,
        ),
        _ => unreachable!(),
    }
}

fn quadruped_style(s: Animal) -> Style {
    match s {
        Giraffe => Style::Giraffe,
        Elephant => Style::Elephant,
        Rhino => Style::Giant,
        Grizzly | Polar | SunBear => Style::Bear,
        Lion | Leopard | SnowLeopard | Tiger | Dragon => Style::Hunter,
        _ => Style::Grazer,
    }
}

#[expect(clippy::too_many_arguments, reason = "extracted internal builder step")]
fn quadruped_head_details(
    s: Animal,
    x: f32,
    y: f32,
    q: f32,
    cat: bool,
    bear: bool,
    neck: bool,
    blink: bool,
    body: &mut Builder,
    ink: &mut Builder,
    trim: &mut Builder,
    ears: &mut Builder,
    eyes: &mut Builder,
) {
    let eye_y = y + q * if cat { 0.2 } else { 0.149 };
    for d in [-1., 1.] {
        let [ahead, aside] = eye(s);
        let eye_pos = [x + q * ahead, eye_y, q * aside * d];
        blob(if blink { eyes } else { ink }, eye_pos, [q * 0.126; 3]);
        if s == Elephant || s == Dragon {
            continue;
        }
        let ear = if s == Moose {
            &mut *ears
        } else if matches!(s, Tapir | Polar) {
            &mut *trim
        } else {
            &mut *body
        };
        let (at, size) = if cat {
            // Small, upright and set wide on top of the skull.
            (
                [x - q * 0.12, y + q * 0.8, q * 0.6 * d],
                [q * 0.2, q * 0.27, q * 0.19],
            )
        } else if bear {
            // Small and round.
            (
                [x - q * 0.3, y + q * 0.8, q * 0.6 * d],
                [q * 0.22, q * 0.24, q * 0.2],
            )
        } else {
            (
                [x - q * 0.28, y + q * 0.768, q * 0.642 * d],
                [q * 0.257, q * if neck { 0.657 } else { 0.334 }, q * 0.246],
            )
        };
        blob(ear, at, size);
    }
}

fn quadruped_horns(s: Animal, x: f32, y: f32, body: &mut Builder, trim: &mut Builder) {
    for d in [-1., 1.] {
        match s {
            Moose => {
                line(
                    trim,
                    [x, 2., d * 0.107],
                    [x - 0.2, 2.34, d * 0.82],
                    0.072,
                    0.123,
                );
                blob(trim, [x - 0.22, 2.35, d * 0.724], [0.302, 0.088, 0.23]);
                for i in 0..5 {
                    let a = x - 0.467 + i as f32 * 0.122;
                    line(
                        trim,
                        [a, 2.36, d * 0.719],
                        [a + 0.024, 2.62, d * 0.904],
                        0.046,
                        0.006,
                    );
                }
            }
            Giraffe => {
                line(
                    body,
                    [x, y + 0.18, d * 0.129],
                    [x - 0.09, y + 0.505, d * 0.176],
                    0.063,
                    0.046,
                );
                blob(trim, [x - 0.09, y + 0.505, d * 0.176], [0.061; 3]);
            }
            _ => {}
        }
    }
    if s == Rhino {
        line(trim, [2.204, 1.019, 0.], [2.297, 1.574, 0.], 0.115, 0.008);
        line(trim, [1.883, 1.17, 0.], [1.976, 1.43, 0.], 0.115, 0.008);
    }
}

#[expect(clippy::too_many_arguments, reason = "extracted internal builder step")]
fn quadruped_head(
    s: Animal,
    mane: bool,
    x: f32,
    y: f32,
    q: f32,
    coat: [u8; 3],
    mark: [u8; 3],
    cat: bool,
    bear: bool,
    neck: bool,
    pivot: V,
) -> Model {
    let (mut body, mut ink, mut trim) =
        (Builder::default(), Builder::default(), Builder::default());
    let mut ears = Builder::default();
    let style = quadruped_style(s);
    blob(&mut body, [x, y, 0.], skull(s, q));
    let (snout, drop, muzzle_size) = muzzle(s, q);
    let nose = [x + snout * q, y - q * drop, 0.];
    let mut pale = Builder::default();
    if s != Elephant {
        // A grizzly's muzzle is paler than its coat, and a sun bear's up to its eyes.
        blob(
            if matches!(s, Grizzly | SunBear) {
                &mut trim
            } else {
                &mut body
            },
            nose,
            muzzle_size,
        );
        if neck {
            // The long face between the skull and the muzzle.
            line(&mut body, [x, y, 0.], nose, q * 0.8, q * 0.56);
        }
        blob(
            &mut ink,
            [nose[0] + muzzle_size[0] * 0.86, nose[1] + 0.033, 0.],
            [q * 0.164, q * 0.16, muzzle_size[2] * 0.44],
        );
    }
    if s == SunBear {
        blob(
            &mut trim,
            [x + 0.6 * q, y + 0.08 * q, 0.],
            [q * 0.5, q * 0.42, q * 0.68],
        );
    }
    if cat {
        whiskers(&mut pale, s, nose, [x, y, q]);
    }
    let eye_y = y + q * if cat { 0.2 } else { 0.149 };
    let mut eyes = Builder::default();
    let blink = matches!(s, Elephant | Rhino | Giraffe | Moose | Tapir);
    quadruped_head_details(
        s, x, y, q, cat, bear, neck, blink, &mut body, &mut ink, &mut trim, &mut ears, &mut eyes,
    );
    if s == Lion && mane {
        blob(&mut trim, [x - 0.159, y - 0.015, 0.], [0.362, 0.458, 0.426]);
    }
    if s == Tapir {
        line(
            &mut body,
            [1.217, 0.729, 0.],
            [1.29, 0.474, 0.],
            0.093,
            0.05,
        );
    }
    quadruped_horns(s, x, y, &mut body, &mut trim);
    if s == Elephant {
        elephant_details(&mut body, &mut trim);
    }
    let mut face = head_parts(
        [
            (body, coat),
            (ink, BLACK),
            (trim, mark),
            (pale, [236, 226, 206]),
        ],
        pivot,
        style,
    );
    if blink {
        face.push((painted(eyes, BLACK), Motion::Blink(eye_y)));
    }
    if s == Moose {
        face.push((
            painted(ears, coat),
            Motion::Ear(V::new(x - q * 0.28, y + q * 0.48, 0.)),
        ));
    }
    if cat {
        jaws(
            &mut face,
            V::new(nose[0] - q * 0.35, y - q * 0.7, 0.),
            q * 0.82,
            coat,
            0.87,
        );
    } else if bear {
        jaws(
            &mut face,
            V::new(nose[0] - q * 0.41, y - q * 0.7, 0.),
            q,
            if s == SunBear { mark } else { coat },
            1.02,
        );
    }
    face
}

#[expect(clippy::too_many_arguments, reason = "extracted internal builder step")]
fn quadruped_tail(
    s: Animal,
    l: f32,
    h: f32,
    r: f32,
    w: f32,
    cat: bool,
    neck: bool,
    lying: bool,
    draped: bool,
    base: V,
    body: &mut Builder,
    ink: &mut Builder,
    trim: &mut Builder,
) -> [Builder; 2] {
    let mut tail = Builder::default();
    let mut tuft = Builder::default();
    if draped {
        // Out sideways over the bough, then hanging down beside it, the tip curling up.
        let side = DRAPED_TAIL_Z;
        let tip = V::new(-1.02 * l, -0.78, side + 0.04);
        cenozoic::curve(
            body,
            &[
                base,
                V::new(-l, 0.06, side * 0.75),
                V::new(-1.12 * l, -0.08, side),
                V::new(-1.16 * l, -0.5, side),
                tip,
            ],
            0.048,
            0.022,
        );
    } else if cat && !lying {
        [tail, tuft] = carried_tail(s, base, [l, h]);
    } else if s == SnowLeopard {
        // The heavy, ringed tail curls back alongside the hind paws.
        let mut from = base;
        for (i, to) in [
            V::new(-0.72, 0.18, 0.04),
            V::new(-0.86, 0.11, 0.08),
            V::new(-0.98, 0.09, 0.13),
            V::new(-1.05, 0.085, 0.2),
            V::new(-1.07, 0.085, 0.28),
            V::new(-1.03, 0.085, 0.35),
            V::new(-0.95, 0.08, 0.38),
            V::new(-0.86, 0.08, 0.38),
            V::new(-0.77, 0.08, 0.36),
        ]
        .into_iter()
        .enumerate()
        {
            let layer = if i >= 3 && i % 2 == 1 {
                &mut *ink
            } else {
                &mut *body
            };
            taper(layer, from, to, 0.08, 0.08);
            oval(layer, to, V::splat(0.08));
            from = to;
        }
    } else if lying && cat {
        // Laid along the ground, curling round toward the hind paws.
        let tip = V::new(-1.42 * l, 0.05, 0.75 * w);
        cenozoic::curve(
            body,
            &[
                base,
                V::new(-1.1 * l, 0.12, 0.15 * w),
                V::new(-1.35 * l, 0.06, 0.45 * w),
                tip,
            ],
            0.048,
            0.022,
        );
        if s == Lion {
            oval(trim, tip, V::new(0.093, 0.06, 0.065));
        }
    } else if s == Moose {
        let tip = V::new(-1.02 * l, h - 0.3 * r, 0.);
        taper(&mut tail, base, tip, 0.07, 0.035);
        oval(&mut tail, tip, V::splat(0.036));
    } else if s == Dragon || neck {
        let end = if s == Dragon { -1.87 } else { -1.56 * l };
        let tip = V::new(end, 0.108, 0.);
        cenozoic::curve(
            if neck { &mut tail } else { body },
            &[base, V::new(-1.13 * l, h * 0.68, 0.), tip],
            if s == Dragon { 0.138 } else { 0.048 },
            0.018,
        );
    }
    [tail, tuft]
}

fn quadruped_in(s: Animal, mane: bool, stance: Stance) -> Model {
    let (l, h, r, w, x, y, q, coat, mark) = quadruped_spec(s);
    // A lying animal is the standing one lowered onto its belly, its legs folded under it.
    let lying = matches!(stance, Stance::Lying | Stance::Draped);
    let draped = stance == Stance::Draped;
    // On a bough the belly sinks a little into the bark rather than float over it.
    let ground = if draped {
        h - 0.72 * r
    } else if lying {
        h - 0.95 * r
    } else {
        0.
    };
    // On its feet a cat is leaner and longer in the leg than its lying body makes out.
    let cat = matches!(s, Lion | Tiger | Leopard | SnowLeopard);
    let (ground, r) = match stance {
        Stance::OnFoot if cat => (-0.13 * h, 0.9 * r),
        _ => (ground, r),
    };
    let (h, y) = (h - ground, y - ground);
    let neck = matches!(s, Giraffe | Moose);
    let bear = matches!(s, Grizzly | Polar | SunBear);
    let leg = if neck {
        w * 0.234
    } else if cat {
        w * 0.262
    } else {
        w * 0.365
    };
    let mut torso = Builder::default();
    blob(&mut torso, [0., h, 0.], [l, r, w]);
    let mut mane_hair = Builder::default();
    if s == Giraffe {
        giraffe_neck(&mut torso, &mut mane_hair);
    } else {
        line(
            &mut torso,
            [l * 0.576, h, 0.],
            [x, y, 0.],
            r * 0.83,
            q * 0.82,
        );
    }
    let pivot = V::new(x - q * 0.36, y, 0.);
    let face = quadruped_head(s, mane, x, y, q, coat, mark, cat, bear, neck, pivot);
    let mut body = torso;
    let mut ink = Builder::default();
    let mut trim = mane_hair;
    if s == Grizzly {
        blob(&mut trim, [0.46, 1.214, 0.], [0.462, 0.371, 0.421]);
    }
    if s == SunBear {
        chest_mark(&mut trim, [l, h, r, w], [x, y, q]);
    }
    if s == Elephant {
        return quadruped_elephant(
            s,
            [body, ink, trim],
            [coat, BLACK, mark],
            [l, h, r, w, x, y, q, leg],
            face,
            stance,
        );
    }
    let base = V::new(-0.82 * l, h + 0.13 * r, 0.);
    let [tail, tuft] = quadruped_tail(
        s, l, h, r, w, cat, neck, lying, draped, base, &mut body, &mut ink, &mut trim,
    );
    let mut parts = finish(
        s,
        [body, ink, trim],
        [coat, BLACK, mark],
        [l, h, r, w, x, y, q, leg],
        stance,
    );
    if !tail.is_empty() {
        let swing = if cat {
            Motion::Sway(base)
        } else {
            Motion::Swish(base, false)
        };
        parts.push((painted(tail, coat), swing));
        if !tuft.is_empty() {
            parts.push((painted(tuft, mark), swing));
        }
    }
    parts.extend(face);
    quadruped_finalize(
        parts,
        s,
        coat,
        mark,
        [l, h, r, w, x, y, q, leg],
        pivot,
        stance,
        lying,
        draped,
    )
}

fn quadruped_elephant(
    s: Animal,
    builders: [Builder; 3],
    colours: [[u8; 3]; 3],
    dims: [f32; 8],
    face: Model,
    stance: Stance,
) -> Model {
    let mut trunk = Builder::default();
    cenozoic::curve(
        &mut trunk,
        &[
            V::new(2.068, 2.36, 0.),
            V::new(2.42, 1.49, 0.),
            V::new(2.52, 0.41, 0.),
            V::new(2.87, 0.28, 0.),
            V::new(3., 0.49, 0.),
        ],
        0.288,
        0.097,
    );
    let mut parts = model_parts([(trunk, colours[0])]);
    parts[0].1 = Motion::Swing(V::new(2.068, 2.36, 0.));
    parts.extend(face);
    // The trunk swings independently of the planted legs.
    parts.extend(finish(s, builders, colours, dims, stance));
    parts.push(elephant_tail([dims[0], dims[1], dims[2]], colours[0]));
    parts
}

#[expect(clippy::too_many_arguments, reason = "extracted internal builder step")]
fn quadruped_finalize(
    mut parts: Model,
    s: Animal,
    coat: [u8; 3],
    mark: [u8; 3],
    dims: [f32; 8],
    pivot: V,
    stance: Stance,
    lying: bool,
    draped: bool,
) -> Model {
    let [_, h, r, _, _, _, _, leg] = dims;
    if let Some((reach, height)) = bite(s) {
        let mut jaw = Builder::default();
        blob(
            &mut jaw,
            [reach - 0.186, height - 0.105, 0.],
            [0.224, 0.079, 0.143],
        );
        parts.push((
            painted(jaw, coat),
            Motion::Chew(V::new(reach - 0.37, height - 0.09, 0.)),
        ));
        // Keep the muzzle at the leaf instead of stretching the neck with breathing.
        for (_, motion) in &mut parts {
            if matches!(motion, Motion::Breathe | Motion::Heave(_)) {
                *motion = Motion::Still;
            }
        }
    }
    // Where a lying cat's folded legs, flat on the ground or hanging from a bough, take their
    // rings and spots.
    let legs_from = if draped {
        0.02
    } else if lying {
        2.2 * leg
    } else {
        h - r
    };
    paint_coat(&mut parts, s, coat, legs_from);
    // Where the trim is hair or skin rather than horn, antler or tusk: the lion's mane (long
    // and shaggy), the grizzly's muzzle, the polar bear's and tapir's ears.
    let trim_skin = match s {
        Lion => Some(Skin::Shag),
        Grizzly | Polar | SunBear | Tapir => Some(skin(s)),
        _ => None,
    };
    if let Some(trim_skin) = trim_skin {
        let [r, g, b] = mark;
        for (Painted(_, colour, coat), _) in &mut parts {
            if *colour == Color::srgb_u8(r, g, b) {
                *coat = coat.with_skin(trim_skin);
            }
        }
    }
    if draped {
        parts.push((painted(bough(), BARK), Motion::Still));
    }
    if let Stance::Rearing { clawing } = stance {
        return rear(parts, s, coat, dims, pivot, clawing);
    }
    parts
}

/// How far down its stroke a clawing paw is (0 to 1) at `clock` (s) for the bear with
/// `phase`, `offset` setting one paw's strokes against the other's: each stroke pulls down the
/// bark over most of its time and lifts back quickly, in bouts of a few seconds with pauses.
pub fn rake(clock: f32, phase: f32, offset: f32) -> f32 {
    let bout = rake_bout(clock, phase);
    let stroke = rake_strokes(clock, phase, offset).rem_euclid(1.);
    let down = if stroke < 0.7 {
        stroke / 0.7
    } else {
        (1. - stroke) / 0.3
    };
    bout * down
}

/// How strongly a clawing bear is raking at `clock` (0 between bouts, 1 mid-bout).
fn rake_bout(clock: f32, phase: f32) -> f32 {
    ((clock * 0.45 + phase).sin() * 2. + 0.6).clamp(0., 1.)
}

/// Strokes since the clock started: each whole number is a paw coming down onto the bark.
fn rake_strokes(clock: f32, phase: f32, offset: f32) -> f32 {
    (clock * 1.6 + phase * 3. + offset) / std::f32::consts::TAU
}

/// Whether a paw's stroke began between `before` and `clock` (s) during a bout, so the bark
/// sounds as the claws bite.
pub fn rake_began(before: f32, clock: f32, phase: f32, offset: f32) -> bool {
    rake_bout(clock, phase) > 0.5
        && rake_strokes(before, phase, offset).floor() < rake_strokes(clock, phase, offset).floor()
}

/// How far a reared bear leans back from lying flat (radians): its back stands 20° short of
/// upright, leaning in toward the tree.
const REAR_RAD: f32 = 1.22;

/// Where a reared bear's shoulders, elbows and fore paws are (model metres), the paws reaching
/// forward to a trunk if `clawing`, else hanging in front of the chest.
fn bear_arms(l: f32, h: f32, r: f32, w: f32, clawing: bool) -> [[V; 3]; 2] {
    let hip = V::new(-0.55 * l, h, 0.);
    let k = l / 0.99;
    [-1., 1.].map(|d| {
        let shoulder = hip
            + Quat::from_rotation_z(REAR_RAD) * (V::new(0.6 * l, h - 0.2 * r, d * 0.5 * w) - hip);
        let (elbow, paw) = if clawing {
            (
                V::new(0.35, -0.22, d * 0.1) * k,
                V::new(0.67, 0.0, d * -0.22 * w / k) * k,
            )
        } else {
            (V::new(0.2, -0.32, d * 0.04) * k, V::new(0.3, -0.62, 0.) * k)
        };
        [shoulder, shoulder + elbow, shoulder + paw]
    })
}

/// How far in front of a clawing bear's origin (model metres, along +X) its paws meet the
/// bark: the trunk's surface stands there.
pub fn claw_reach(s: Animal) -> f32 {
    let Some([l, h, r, w, leg]) = bear_shape(s) else {
        return 0.;
    };
    bear_arms(l, h, r, w, true)[0][2].x + 0.7 * leg
}

/// A bear's length, height, girth, width and leg radius, as [`quadruped_in`] builds it.
fn bear_shape(s: Animal) -> Option<[f32; 5]> {
    let [l, h, r, w] = match s {
        Polar => [1.12, 0.934, 0.55, 0.504],
        Grizzly => [0.99, 0.907, 0.575, 0.516],
        SunBear => [0.55, 0.47, 0.235, 0.215],
        _ => return None,
    };
    Some([l, h, r, w, w * 0.365])
}

/// The motion a part keeps when its model is moved by `a` (a turn about +Z and a shift, so
/// its hinges, all about +Z, keep their axis). Breathing would stretch an upright body, so it
/// stops.
fn moved(motion: Motion, a: Affine3A) -> Motion {
    let p = |v: V| a.transform_point3(v);
    match motion {
        Motion::Head(v, style) => Motion::Head(p(v), style),
        Motion::Jaw(v, angle) => Motion::Jaw(p(v), angle),
        Motion::Munch(v, angle) => Motion::Munch(p(v), angle),
        Motion::Chew(v) => Motion::Chew(p(v)),
        Motion::Ear(v) => Motion::Ear(p(v)),
        Motion::Blink(height) => Motion::Blink(p(V::Y * height).y),
        Motion::Breathe => Motion::Still,
        other => other,
    }
}

/// `mesh` moved by `a`, its model-space position (the coat's painting space) taken afresh.
fn moved_mesh(mesh: &Mesh, a: Affine3A) -> Mesh {
    let mut mesh = mesh
        .clone()
        .transformed_by(Transform::from_matrix(Mat4::from(a)));
    if let Some(p) = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|p| p.as_float3())
        .map(<[[f32; 3]]>::to_vec)
    {
        let uv: Vec<[f32; 2]> = p.iter().map(|q| [q[0], q[1]]).collect();
        let uv_b: Vec<[f32; 2]> = p.iter().map(|q| [q[2], 0.0]).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uv_b);
    }
    mesh
}

/// A bear built standing without legs, reared up about its hips onto new hind legs, its head
/// tipped back level (looking up a little, more when sniffing the air), and its fore legs
/// reaching to the bark and raking it (`clawing`) or hanging in front of its chest.
fn rear(
    parts: Model,
    s: Animal,
    coat: [u8; 3],
    [l, h, r, w, _, _, _, leg]: [f32; 8],
    pivot: V,
    clawing: bool,
) -> Model {
    let hip = V::new(-0.55 * l, h, 0.);
    let about = |at: V, angle: f32| {
        Affine3A::from_translation(at)
            * Affine3A::from_rotation_z(angle)
            * Affine3A::from_translation(-at)
    };
    let up = about(hip, REAR_RAD);
    let look = if clawing { 0.3 } else { 0.5 };
    let head = about(up.transform_point3(pivot), look - REAR_RAD) * up;
    let mut out: Model = parts
        .into_iter()
        .map(|(Painted(mesh, colour, paint), motion)| {
            let a = if matches!(motion, Motion::Head(..) | Motion::Jaw(..)) {
                head
            } else {
                up
            };
            (
                Painted(moved_mesh(&mesh, a), colour, paint),
                moved(motion, a),
            )
        })
        .collect();
    let (mut legs, mut claws) = (Builder::default(), Builder::default());
    let k = l / 0.99;
    for d in [-1., 1.] {
        let z = d * 0.55 * w;
        let knee = V::new(hip.x + 0.14 * k, 0.45 * h, z);
        let ankle = V::new(hip.x - 0.02, leg * 0.5, z);
        oval(
            &mut legs,
            V::new(hip.x - 0.04 * k, h - 0.12 * k, d * 0.5 * w),
            V::new(0.3, 0.42, 0.24) * k,
        );
        taper(
            &mut legs,
            V::new(hip.x, h - 0.1 * k, z),
            knee,
            leg * 1.5,
            leg,
        );
        taper(&mut legs, knee, ankle, leg, leg * 0.8);
        // The broad sole flat on the ground.
        oval(
            &mut legs,
            V::new(hip.x + 0.1 * k, leg * 0.42, z),
            V::new(leg * 1.6, leg * 0.42, leg * 0.95),
        );
    }
    out.push((painted(legs, coat), Motion::Still));
    for (i, [shoulder, elbow, paw]) in bear_arms(l, h, r, w, clawing).into_iter().enumerate() {
        let mut arm = Builder::default();
        taper(&mut arm, shoulder, elbow, leg * 1.35, leg * 0.95);
        taper(&mut arm, elbow, paw, leg * 0.95, leg * 0.8);
        let flat = if clawing {
            V::new(0.7, 1.05, 0.9)
        } else {
            V::new(0.95, 0.8, 0.9)
        };
        oval(&mut arm, paw, flat * leg);
        // Claws hooked into the bark, or curled down from a hanging paw.
        let tip = if clawing {
            V::new(0.14, -0.07, 0.)
        } else {
            V::new(0.08, -0.08, 0.)
        };
        let mut own = Builder::default();
        for z in [-0.5, -0.17, 0.17, 0.5] {
            let root = paw + V::new(flat.x * leg * 0.6, 0., z * leg);
            taper(
                if clawing { &mut own } else { &mut claws },
                root,
                root + tip,
                0.018,
                0.003,
            );
        }
        if clawing {
            // The paws rake down the bark in turn, their claws with them.
            let rake = Motion::Claw(shoulder, i as f32 * std::f32::consts::PI);
            out.push((painted(arm, coat), rake));
            out.push((painted(own, BLACK), rake));
        } else {
            out.push((painted(arm, coat), Motion::Still));
        }
    }
    if !claws.is_empty() {
        out.push((painted(claws, BLACK), Motion::Still));
    }
    paint_coat(&mut out, s, coat, 0.);
    out
}

/// The markings painted over a species' coat.
fn pattern(s: Animal) -> Pattern {
    match s {
        Tiger => Pattern::Tiger,
        Leopard | SnowLeopard => Pattern::Leopard,
        Giraffe => Pattern::Giraffe,
        _ => Pattern::Plain,
    }
}

/// Paints `s`'s markings on every part in its coat colour, legs starting at `belly_m`.
fn paint_coat(parts: &mut Model, s: Animal, [r, g, b]: [u8; 3], belly_m: f32) {
    let fur = Color::srgb_u8(r, g, b);
    for (Painted(_, colour, coat), _) in parts {
        if *colour == fur {
            *coat = Coat::new(pattern(s), belly_m).with_skin(skin(s));
        }
    }
}
fn elephant_details(body: &mut Builder, trim: &mut Builder) {
    for d in [-1., 1.] {
        blob(body, [1.28, 2.38, d * 0.92], [0.349, 0.853, 0.558]);
        cenozoic::curve(
            trim,
            &[
                V::new(1.968, 2., 0.407 * d),
                V::new(2.47, 1.57, 0.561 * d),
                V::new(3.122, 1.59, 0.666 * d),
                V::new(3.357, 1.849, 0.68 * d),
            ],
            0.112,
            0.009,
        );
    }
}
fn finish(
    s: Animal,
    [mut body, mut ink, mut trim]: [Builder; 3],
    colors: [[u8; 3]; 3],
    [l, h, r, w, _, _, _, leg]: [f32; 8],
    stance: Stance,
) -> Model {
    match stance {
        Stance::Rearing { .. } => {
            // The reared bear's legs are drawn after it rears ([`rear`]).
            return model_parts([body, ink, trim].into_iter().zip(colors));
        }
        Stance::Draped => {
            draped_legs(&mut body, [l, h, r, w, leg]);
            return model_parts([body, ink, trim].into_iter().zip(colors));
        }
        Stance::Lying if s == Polar => {
            sprawled_legs(&mut body, &mut ink, [l, h, r, w, leg]);
            return model_parts([body, ink, trim].into_iter().zip(colors));
        }
        Stance::Lying => {
            lying_legs(&mut body, [l, h, r, w, leg]);
            return model_parts([body, ink, trim].into_iter().zip(colors));
        }
        Stance::Standing | Stance::OnFoot => {}
    }
    if let Some(stand) = stand(s, stance, [l, h, r, w, leg]) {
        // Its body heaves over legs that stay as they are.
        let mut model = model_parts([body, ink, trim].into_iter().zip(colors));
        for (_, motion) in &mut model {
            *motion = Motion::Heave(h);
        }
        let nail = match stand.make {
            Make::Pillars => [172, 160, 138],
            _ => [58, 48, 42],
        };
        for leg in legs::four(&stand) {
            leg.onto(&mut model, colors[0], nail);
        }
        return model;
    }
    for d in [-1., 1.] {
        for sign in [-1., 1.] {
            let a = sign * l * 0.628;
            let knee = [
                a - sign * 0.091 * l,
                h * 0.452,
                w * d * if s == Dragon { 1.61 } else { 0.694 },
            ];
            let foot = [a + sign * l * 0.041, leg * 0.467, knee[2]];
            let fur = &mut body;
            line(fur, [a, h, d * w * 0.454], knee, leg * 1.69, leg);
            line(fur, knee, foot, leg, leg * 0.782);
            blob(fur, foot, [leg * 1.24, leg * 0.597, leg]);
        }
        if s == Dragon {
            for i in 0..8 {
                blob(
                    &mut trim,
                    [-0.35 + i as f32 * 0.1, 0.297, d * 0.143],
                    [0.029; 3],
                );
            }
        }
    }
    model_parts([body, ink, trim].into_iter().zip(colors))
}

/// A cat lying on its belly: the fore legs stretched out in front along the ground, the hind
/// legs folded at the haunches with their paws tucked forward beside the body.
fn lying_legs(body: &mut Builder, [l, h, r, w, leg]: [f32; 5]) {
    for d in [-1., 1.] {
        let z = d * 0.62 * w;
        // Fore: shoulder, the elbow on the ground, the forearm out to the paw.
        let shoulder = V::new(0.55 * l, h - 0.35 * r, d * 0.5 * w);
        let elbow = V::new(0.5 * l, leg, z);
        let paw = V::new(1.08 * l, leg * 0.62, d * 0.5 * w);
        taper(body, shoulder, elbow, leg * 1.6, leg);
        taper(body, elbow, paw, leg, leg * 0.8);
        oval(body, paw, V::new(leg * 1.3, leg * 0.62, leg));
        // Hind: the haunch bulging at the flank, the shin along the ground, the paw forward.
        oval(
            body,
            V::new(-0.55 * l, 0.62 * r, d * 0.72 * w),
            V::new(0.42 * l, 0.62 * r, 0.36 * w),
        );
        let hock = V::new(-0.92 * l, leg, d * 0.85 * w);
        let foot = V::new(-0.42 * l, leg * 0.62, d * 0.95 * w);
        taper(body, hock, foot, leg * 0.95, leg * 0.8);
        oval(body, foot, V::new(leg * 1.3, leg * 0.62, leg));
    }
}

/// A polar bear sprawled flat on the ice: fore legs out in front as a cat's, the hind legs
/// stretched straight out behind it along the ground, its black soles turned up.
fn sprawled_legs(body: &mut Builder, soles: &mut Builder, [l, h, r, w, leg]: [f32; 5]) {
    for d in [-1., 1.] {
        let shoulder = V::new(0.55 * l, h - 0.35 * r, d * 0.5 * w);
        let elbow = V::new(0.5 * l, leg, d * 0.62 * w);
        let paw = V::new(1.08 * l, leg * 0.62, d * 0.5 * w);
        taper(body, shoulder, elbow, leg * 1.6, leg);
        taper(body, elbow, paw, leg, leg * 0.8);
        oval(body, paw, V::new(leg * 1.3, leg * 0.62, leg));
        // Hind: a slimmer haunch, the thigh and shin laid back past the rump, the foot's sole
        // turned up to the sky.
        oval(
            body,
            V::new(-0.6 * l, 0.5 * r, d * 0.6 * w),
            V::new(0.34 * l, 0.5 * r, 0.3 * w),
        );
        let hip = V::new(-0.7 * l, 0.55 * r, d * 0.58 * w);
        let knee = V::new(-l, leg * 0.95, d * 0.6 * w);
        let foot = V::new(-1.28 * l, leg * 0.7, d * 0.55 * w);
        taper(body, hip, knee, leg * 1.5, leg * 1.05);
        taper(body, knee, foot, leg * 1.05, leg * 0.85);
        oval(body, foot, V::new(leg * 1.4, leg * 0.55, leg * 1.05));
        oval(
            soles,
            foot + V::new(-0.15 * leg, 0.42 * leg, 0.),
            V::new(leg * 1.05, leg * 0.2, leg * 0.8),
        );
    }
}

/// A cat lying along a bough (its top at y = 0 under the belly, running along X): the haunches
/// at its flanks, all four legs hanging down either side.
fn draped_legs(body: &mut Builder, [l, h, r, w, leg]: [f32; 5]) {
    for d in [-1., 1.] {
        let shoulder = V::new(0.55 * l, h - 0.35 * r, d * 0.5 * w);
        let elbow = V::new(0.6 * l, 0.02, d * 0.78 * w);
        let paw = V::new(0.64 * l, -0.4, d * 0.72 * w);
        taper(body, shoulder, elbow, leg * 1.6, leg);
        taper(body, elbow, paw, leg, leg * 0.8);
        oval(body, paw, V::new(leg * 1.1, leg * 1.2, leg));
        oval(
            body,
            V::new(-0.55 * l, 0.62 * r, d * 0.72 * w),
            V::new(0.42 * l, 0.62 * r, 0.36 * w),
        );
        let hock = V::new(-0.72 * l, 0.04, d * 0.86 * w);
        let foot = V::new(-0.64 * l, -0.38, d * 0.78 * w);
        taper(body, hock, foot, leg * 0.95, leg * 0.8);
        oval(body, foot, V::new(leg * 1.1, leg * 1.2, leg));
    }
}

/// How far to the side of a draped leopard's bough its tail hangs (m): clear of the bough's
/// radius and its own.
pub const DRAPED_TAIL_Z: f32 = 0.19;

/// Bark brown, near the plants' bark (`PLANT_BARK_LINEAR` in sRGB).
const BARK: [u8; 3] = [93, 79, 66];

/// Where a draped leopard's bough enters its trunk: the trunk's axis stands this far behind
/// the leopard's origin (m, along −X), and the bough reaches a little past it.
pub const BOUGH_TRUNK_M: f32 = 1.45;

/// The bough a draped leopard lies along: from inside the trunk out past its head, thinning
/// and rising a little, with a twig off its far end. Its top passes just under the origin.
fn bough() -> Builder {
    let mut b = Builder::default();
    let root = V::new(-BOUGH_TRUNK_M - 0.15, -0.15, 0.);
    let mid = V::new(0., -0.1, 0.);
    let tip = V::new(1.05, -0.04, 0.12);
    taper(&mut b, root, mid, 0.13, 0.08);
    taper(&mut b, mid, tip, 0.08, 0.04);
    taper(&mut b, tip, tip + V::new(0.45, 0.12, 0.25), 0.04, 0.012);
    taper(
        &mut b,
        V::new(0.55, -0.07, 0.06),
        V::new(0.9, 0.2, -0.35),
        0.035,
        0.01,
    );
    b
}

pub fn drinking_trunk(pivot: V) -> Painted {
    let mut trunk = Builder::default();
    cenozoic::curve(
        &mut trunk,
        &[
            pivot,
            V::new(2.54, 1.54, 0.),
            V::new(2.93, 0.89, 0.),
            V::new(3.31, 0.43, 0.),
            V::new(3.45, 0., 0.),
        ],
        0.288,
        0.089,
    );
    painted(trunk, [132, 126, 118])
}

fn bite(s: Animal) -> Option<(f32, f32)> {
    match s {
        Giraffe => Some((2.30, 4.74)),
        Moose => Some((2., 1.67)),
        _ => None,
    }
}

/// Face into a real leaf card from the outside of its crown. The mouth
/// stays at its anatomical height even on a slope.
pub fn approaches(
    leaves: Leaves,
    tree: &timefly_core::vegetation::place::Plant,
    s: Animal,
) -> impl Iterator<Item = (DVec3, f32)> {
    use timefly_core::vegetation::kinds::plant_variant;
    let (reach, height) = bite(s).unwrap();
    let rotation = Quat::from_rotation_y(tree.yaw);
    leaves(tree.kind, plant_variant(tree.seed))
        .iter()
        .filter_map(move |leaf| {
            let offset = rotation * *leaf * tree.height_m;
            if (offset.y - height).abs() > 0.85 || offset.xz().length() < 0.65 {
                return None;
            }
            let outward = offset.xz().normalize();
            let yaw = outward.y.atan2(-outward.x);
            let at = tree.local_m + offset.as_dvec3()
                - (Quat::from_rotation_y(yaw) * V::new(reach, height, 0.)).as_dvec3();
            Some((at, yaw))
        })
}

pub fn browse(
    s: Animal,
    view: &Land<'_>,
    forest: &[timefly_core::vegetation::place::Plant],
    centre: DVec2,
    trees: &[(DVec2, f64)],
    cleared: impl Fn(f64, f64) -> bool,
) -> Option<(DVec3, f32)> {
    use timefly_core::vegetation::kinds::PlantKind;
    let half = class_tile_m(SizeClass::Shrub) * 0.5;
    let ground = |p: DVec2| f64::from(drawn_ground_m(view.grid, view.settings, p.x, p.y, 0));
    for tree in forest.iter().filter(|t| {
        matches!(
            t.kind,
            PlantKind::BroadleafTree | PlantKind::Acacia | PlantKind::VineTree
        ) && (t.local_m.xz() - centre).abs().max_element() < half
    }) {
        for (mut at, yaw) in approaches(view.leaves, tree, s) {
            let pos = at.xz();
            if (pos - centre).abs().max_element() > half - 8. {
                continue;
            }
            let h = ground(pos);
            if (h - at.y).abs() > 0.18 {
                continue;
            }
            let axis = (Quat::from_rotation_y(yaw) * V::X).as_dvec3().xz();
            if clearance(pos, axis, BASE + s as usize, trees) < 1.6
                || cleared(pos.x, pos.y)
                || near_drawn_water(view.grid, pos.x, pos.y)
            {
                continue;
            }
            if [-0.78, 0.78].into_iter().all(|x| {
                [-0.39, 0.39]
                    .into_iter()
                    .all(|z| (ground(pos + axis * x + axis.perp() * z) - h).abs() < 0.085)
            }) {
                at.y = h;
                return Some((at, yaw));
            }
        }
    }
    None
}

/// The range rules take a [`YearsBp`](timefly_core::deep_time::YearsBp); the shell's tests
/// give ages in years.
#[cfg(test)]
pub mod years {
    use super::Animal;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::{region::biome::BiomeClass, vegetation::continent::Continent};
    pub fn choose(
        age: f64,
        c: Continent,
        lat: f64,
        lon: f64,
        b: BiomeClass,
        elevation: f64,
        seed: u32,
    ) -> Option<Animal> {
        timefly_core::fauna::modern::choose(YearsBp(age), c, lat, lon, b, elevation, seed)
    }
    pub fn coastal(age: f64, lat: f64, lon: f64, seed: u32) -> Option<Animal> {
        super::coastal(YearsBp(age), lat, lon, seed)
    }
}

#[cfg(test)]
mod tests {
    use super::years::{choose, coastal};
    use super::*;

    #[test]
    fn bark_sounds_once_per_stroke_as_the_claws_bite() {
        let (phase, offset) = (0.37, 1.1);
        let mut begun = 0;
        for frame in 1..1800 {
            let (before, clock) = ((frame - 1) as f32 / 60., frame as f32 / 60.);
            if rake_began(before, clock, phase, offset) {
                begun += 1;
                assert!(rake(clock, phase, offset) < 0.1, "frame {frame}");
            }
        }
        // 30 s at 1.6 rad/s is about 7.6 strokes, some of them in pauses between bouts.
        assert!((3..=8).contains(&begun), "{begun}");
    }
    #[test]
    fn feeding_hand_reaches_the_mouth_and_rests_on_the_ground() {
        let hand = |reach: f32| {
            let (turn, shift) = feed_pose(Arm::Fore, reach);
            turn * HAND + shift
        };
        assert!(
            hand(0.).distance(HAND) < 1e-5,
            "rest moves the hand: {}",
            hand(0.)
        );
        assert!(
            hand(1.).distance(MOUTH) < 1e-3,
            "hand misses the mouth: {}",
            hand(1.)
        );
        // The forearm stays joined to the upper arm all the way up.
        for reach in [0., 0.3, 0.7, 1.] {
            let (u, us) = feed_pose(Arm::Upper, reach);
            let (f, fs) = feed_pose(Arm::Fore, reach);
            let gap = (u * ELBOW + us).distance(f * ELBOW + fs);
            assert!(gap < 1e-4, "elbow splits by {gap} m at reach {reach}");
        }
    }
    #[test]
    fn feeding_round_lifts_then_chews() {
        assert_eq!(feed_reach(0.), 0.);
        assert_eq!(feed_reach(0.2), 1.);
        assert_eq!(feed_reach(0.5), 0.);
        assert_eq!(feed_chew(0.1), 0.);
        assert_eq!(feed_chew(0.5), 1.);
        assert_eq!(feed_chew(0.95), 0.);
    }
    use timefly_core::region::biome::BiomeClass::*;
    use timefly_core::vegetation::continent::Continent::*;
    #[test]
    fn modern_ranges_and_models() {
        let mut seen = [false; ALL.len()];
        // These are selected directly from shoreline/terrain samples, including bare tiles.
        for s in fauna::sampled_animals() {
            seen[s as usize] = true;
        }
        for (c, lat, lon, b) in [
            (Australia, -8.56, 119.5, MonsoonSavanna),
            (Eurasia, 31., 104., TemperateBroadleaf),
            (Africa, -19., 25., MonsoonSavanna),
            (Eurasia, 62., 27., Boreal),
            (Australia, -27., 142., Steppe),
            (Americas, -5., -63., TropicalRainforest),
            (Americas, 32.2, -110.9, HotDesert),
            (Americas, -31., -63., Steppe),
            (Americas, -16., -69., Alpine),
            (Eurasia, 28., 86.9, Alpine),
            (Eurasia, 18., 77., MonsoonSavanna),
            (Americas, 58., -126., Boreal),
            (Africa, 0., 14., TropicalRainforest),
            (Eurasia, 1., 114., TropicalRainforest),
            (Eurasia, 65.6, -19.4, Tundra),
        ] {
            let elevation = if b == Alpine { 3800. } else { 300. };
            for seed in 0..100 {
                if let Some(s) = choose(0., c, lat, lon, b, elevation, seed) {
                    seen[s as usize] = true;
                }
                assert_eq!(choose(50000., c, lat, lon, b, elevation, seed), None);
                assert_eq!(choose(0., c, lat, lon, IceCap, elevation, seed), None);
            }
        }
        for (lat, lon, seed, s) in [
            (-72., 45., 0, Penguin),
            (78., 15., 20, Walrus),
            (69., -110., 0, Polar),
        ] {
            assert_eq!(coastal(0., lat, lon, seed), Some(s));
            seen[s as usize] = true;
        }
        assert_eq!(coastal(0., 66., 14., 0), None);
        // Penguins on the northern Antarctic Peninsula and the sub-Antarctic islands too (Port
        // Lockroy, South Georgia, the Falklands, Kerguelen, Macquarie), but not on the
        // continents' coasts to the north, nor before the last glacial maximum's end.
        for (lat, lon) in [
            (-64.8, -63.5),
            (-54.3, -36.5),
            (-51.7, -59.),
            (-49.3, 69.5),
            (-54.6, 158.9),
        ] {
            assert_eq!(coastal(0., lat, lon, 0), Some(Penguin), "{lat}, {lon}");
            assert_eq!(coastal(30000., lat, lon, 0), None, "{lat}, {lon}");
        }
        for (lat, lon) in [(-54.8, -68.3), (-34.2, 18.4), (-43.5, 172.7)] {
            assert_eq!(coastal(0., lat, lon, 0), None, "{lat}, {lon}");
        }
        // They may stand on an ice shelf's top at the edge; the others keep to low shores.
        assert!(shore_top_m(Penguin) > 40.);
        assert_eq!(shore_top_m(Walrus), 12.);
        assert_eq!(choose(0., Americas, 37., -112., Steppe, 1200., 0), None);
        assert_eq!(
            choose(1000., Americas, 37., -112., Steppe, 1200., 0),
            Some(Grizzly)
        );
        for (i, &s) in ALL.iter().enumerate() {
            assert_eq!(i, s as usize);
            assert!(seen[i], "{s:?}");
            for (Painted(mesh, ..), _) in model(s) {
                let v = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                assert!(
                    !v.is_empty() && v.iter().flatten().all(|v| v.is_finite()),
                    "{s:?}"
                );
            }
        }
    }
}
