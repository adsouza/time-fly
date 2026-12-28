//! The Icelandic horse: small and stocky, deep in the body and short in the leg, with a thick
//! mane that hangs down both sides of the neck, a long forelock and a tail to the fetlocks. One
//! shape in many coats ([`COATS`]), modelled at a grown mare's size, about 1.37 m at the withers,
//! facing +X. The herds that walk about are [`crate::roam`]'s.

use super::*;
use coat::{Coat, Pattern, Skin};
use limbs::{Bone, Limb};
use timefly_core::fauna::modern::Animal;

/// The model in the first of the [`COATS`], among the living animals.
pub const HORSE: usize = modern::BASE + Animal::IcelandicHorse as usize;
/// The models in the other coats, in the order of [`COATS`], after every other model.
pub const OTHER_COATS: usize = boughs::DRAPED + 1;

/// The colours of one horse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colours {
    pub hide: [u8; 3],
    /// Its mane, forelock and tail.
    pub hair: [u8; 3],
    /// Its legs from the knees and hocks down.
    pub points: [u8; 3],
    pub muzzle: [u8; 3],
    /// White patches over it all.
    pub pied: bool,
    /// How many of thirty-two horses wear it.
    share: u32,
}

const fn coat(
    hide: [u8; 3],
    hair: [u8; 3],
    points: [u8; 3],
    muzzle: [u8; 3],
    share: u32,
) -> Colours {
    Colours {
        hide,
        hair,
        points,
        muzzle,
        pied: false,
        share,
    }
}

const fn pied(colours: Colours) -> Colours {
    Colours {
        pied: true,
        ..colours
    }
}

const INK: [u8; 3] = [38, 31, 28];
const SMOKE: [u8; 3] = [70, 60, 56];
const CHESTNUT: [u8; 3] = [146, 78, 40];

/// The coats, with their Icelandic names.
pub const COATS: [Colours; 11] = [
    // Chestnut (rauður), the commonest.
    coat(CHESTNUT, [128, 66, 34], CHESTNUT, [96, 60, 46], 6),
    // Bay (jarpur).
    coat([118, 68, 38], INK, [44, 34, 30], [52, 40, 36], 5),
    // Black (brúnn).
    coat([50, 41, 37], INK, [40, 33, 30], SMOKE, 5),
    // Flaxen chestnut (glófextur).
    coat(
        [156, 88, 46],
        [222, 192, 142],
        [150, 88, 50],
        [110, 70, 54],
        3,
    ),
    // Dun (bleikálóttur).
    coat([192, 150, 96], [62, 46, 36], [84, 62, 46], SMOKE, 3),
    // Mouse dun (móálóttur).
    coat([134, 122, 110], [48, 42, 40], [62, 54, 50], [58, 50, 48], 2),
    // Grey, all but white (grár).
    coat(
        [214, 209, 199],
        [196, 190, 180],
        [186, 180, 172],
        [98, 90, 88],
        2,
    ),
    // Palomino (leirljós).
    coat(
        [208, 166, 100],
        [236, 220, 184],
        [206, 172, 118],
        [140, 104, 84],
        1,
    ),
    // Silver dapple (vindóttur): dark, with a pale mane.
    coat([86, 64, 52], [212, 202, 182], [96, 78, 66], SMOKE, 2),
    // Black and white (brúnskjóttur).
    pied(coat([50, 41, 37], INK, [226, 218, 204], SMOKE, 2)),
    // Chestnut and white (rauðskjóttur).
    pied(coat(
        CHESTNUT,
        [150, 88, 52],
        [230, 220, 204],
        [168, 124, 108],
        1,
    )),
];

/// The coat a horse of `seed` wears, by its place in [`COATS`].
pub fn coat_of(seed: u32) -> usize {
    let mut left = herds::mix(seed ^ 0x1c3_1a4d) % 32;
    COATS
        .iter()
        .position(|c| {
            let here = left < c.share;
            left = left.saturating_sub(c.share);
            here
        })
        .unwrap_or(0)
}

/// The model in the `coat`th of the [`COATS`].
pub fn kind_of(coat: usize) -> usize {
    if coat == 0 {
        HORSE
    } else {
        OTHER_COATS + coat - 1
    }
}

/// Whether `kind` is a horse, in any coat.
pub fn is_horse(kind: usize) -> bool {
    kind == HORSE || (OTHER_COATS..OTHER_COATS + COATS.len() - 1).contains(&kind)
}

/// The joints its neck and head turn about to graze, and how far each turns down (radians) with
/// its mouth on the ground, the head from where the neck takes it.
pub const NECK: roam::Neck = roam::Neck {
    root: Vec3::new(0.44, 1.1, 0.),
    poll: Vec3::new(0.97, 1.5, 0.),
    down: [1.66, -1.2],
};

/// How far the head slopes down from the poll to the nose.
const FACE: f32 = 0.74;
/// How far (m) either side of the middle the legs stand.
pub(crate) const ASTRIDE: f32 = 0.135;

/// A point of the head: `along` it from the poll, `up` off its axis, `side`ways.
pub(crate) fn face(along: f32, up: f32, side: f32) -> Vec3 {
    NECK.poll + Quat::from_rotation_z(-FACE) * Vec3::new(along, up, side)
}

/// Where its lips are, its head up.
pub(crate) fn nose() -> Vec3 {
    face(0.555, -0.06, 0.)
}

fn swept(b: &mut Builder, sections: &[[f32; 4]]) {
    let mut level = Builder::default();
    profile(&mut level, sections, 0.);
    b.append_with(&level, |p| face(p.x, p.y, p.z));
}

/// The barrel, from the buttocks to the chest, and the root of the neck.
pub(crate) fn trunk() -> Builder {
    let mut b = Builder::default();
    profile(
        &mut b,
        &[
            [-0.83, 1.07, 0.07, 0.06],
            [-0.78, 1.07, 0.18, 0.155],
            [-0.66, 1.06, 0.262, 0.235],
            [-0.48, 1.035, 0.293, 0.275],
            [-0.26, 0.985, 0.308, 0.3],
            [0., 0.962, 0.322, 0.312],
            [0.2, 0.975, 0.333, 0.292],
            [0.38, 1.013, 0.335, 0.25],
            [0.54, 1.01, 0.28, 0.2],
            [0.64, 1.0, 0.2, 0.15],
            [0.7, 1.0, 0.1, 0.08],
        ],
        0.,
    );
    oval(&mut b, NECK.root, Vec3::new(0.24, 0.245, 0.155));
    b
}

/// The neck's girth along its length: ahead, up, and half its depth and breadth.
const CREST: [[f32; 4]; 7] = [
    [0.3, 1.09, 0.21, 0.14],
    [0.44, 1.11, 0.262, 0.163],
    [0.58, 1.2, 0.243, 0.14],
    [0.72, 1.305, 0.212, 0.12],
    [0.86, 1.41, 0.174, 0.102],
    [0.96, 1.48, 0.13, 0.09],
    [1.01, 1.505, 0.07, 0.05],
];

pub(crate) fn neck() -> Builder {
    let mut b = Builder::default();
    profile(&mut b, &CREST, 0.);
    b
}

/// The top of the neck `t` of the way (0 to 1) from the withers to the poll, and half the neck's
/// breadth there.
pub(crate) fn ridge(t: f32) -> Vec3 {
    let i = (t * 5.).min(4.99);
    let (a, b) = (CREST[1 + i as usize], CREST[2 + i as usize]);
    let mix = |k: usize| a[k] + (b[k] - a[k]) * i.fract();
    Vec3::new(mix(0) - 0.02, mix(1) + 0.94 * mix(2), mix(3))
}

/// The head but for its [`muzzle`].
pub(crate) fn skull() -> Builder {
    let mut b = Builder::default();
    swept(
        &mut b,
        &[
            [-0.07, -0.03, 0.05, 0.04],
            [-0.01, -0.035, 0.1, 0.075],
            [0.09, -0.055, 0.138, 0.09],
            [0.19, -0.062, 0.13, 0.086],
            [0.29, -0.05, 0.1, 0.068],
            [0.39, -0.042, 0.078, 0.056],
            [0.46, -0.044, 0.07, 0.055],
            [0.48, -0.044, 0.05, 0.04],
        ],
    );
    b
}

pub(crate) fn muzzle() -> Builder {
    let mut b = Builder::default();
    swept(
        &mut b,
        &[
            [0.42, -0.044, 0.05, 0.04],
            [0.45, -0.044, 0.073, 0.057],
            [0.5, -0.048, 0.071, 0.06],
            [0.54, -0.054, 0.055, 0.052],
            [0.558, -0.058, 0.025, 0.026],
        ],
    );
    b
}

/// The fore and the hind leg on one `side`: where they turn, high under the shoulder blade and at
/// the hip, their knee or hock, their fetlock and their hoof.
fn joints(side: f32) -> [Limb; 2] {
    let at = |x, y| Vec3::new(x, y, side * ASTRIDE);
    [
        Limb {
            hip: at(0.35, 1.16),
            knee: at(0.4, 0.46),
            ankle: at(0.35, 0.155),
            ball: at(0.405, 0.),
        },
        Limb {
            hip: at(-0.58, 1.1),
            knee: at(-0.7, 0.51),
            ankle: at(-0.62, 0.165),
            ball: at(-0.56, 0.),
        },
    ]
}

/// The legs on one side, each its joints and its pieces: the flesh, the shin (`feathered` or
/// smooth), the pastern and the hoof.
pub(crate) fn legs(side: f32, feathered: bool) -> [(Limb, [Builder; 4]); 2] {
    let [fore, hind] = joints(side);
    let at = |x, y, out: f32| Vec3::new(x, y, side * (ASTRIDE + out));
    let shoulder = || {
        let mut b = Builder::default();
        // The blade's muscle, the upper arm and the forearm.
        oval(
            &mut b,
            at(0.41, 0.98, -0.005),
            Vec3::new(0.155, 0.26, 0.115),
        );
        oval(&mut b, at(0.365, 0.82, 0.), Vec3::new(0.1, 0.17, 0.088));
        taper(&mut b, at(0.37, 0.8, 0.), fore.knee, 0.084, 0.05);
        oval(&mut b, fore.knee, Vec3::new(0.056, 0.066, 0.05));
        b
    };
    let haunch = || {
        let mut b = Builder::default();
        oval(
            &mut b,
            at(-0.52, 1.0, -0.015),
            Vec3::new(0.225, 0.29, 0.135),
        );
        oval(&mut b, at(-0.52, 0.84, 0.), Vec3::new(0.155, 0.22, 0.105));
        taper(&mut b, at(-0.56, 0.78, 0.), hind.knee, 0.1, 0.05);
        // The point of the hock.
        oval(
            &mut b,
            hind.knee + Vec3::new(-0.014, 0.018, 0.),
            Vec3::new(0.062, 0.07, 0.046),
        );
        b
    };
    let shin = |l: &Limb| {
        let mut b = Builder::default();
        taper(&mut b, l.knee, l.ankle, 0.048, 0.039);
        oval(&mut b, l.ankle, Vec3::new(0.045, 0.046, 0.042));
        if feathered {
            // The long hair behind the fetlock.
            taper(
                &mut b,
                l.ankle + Vec3::new(-0.012, 0.07, 0.),
                l.ankle + Vec3::new(-0.045, -0.035, 0.),
                0.03,
                0.014,
            );
        }
        b
    };
    let foot = |l: &Limb| {
        let mut b = Builder::default();
        taper(
            &mut b,
            l.ankle,
            l.ball + Vec3::new(-0.012, 0.068, 0.),
            0.04,
            0.047,
        );
        b
    };
    let hoof = |l: &Limb| {
        let mut b = Builder::default();
        let top = l.ball + Vec3::new(-0.012, 0.074, 0.);
        taper(&mut b, l.ball, top, 0.066, 0.049);
        b
    };
    [
        (fore, [shoulder(), shin(&fore), foot(&fore), hoof(&fore)]),
        (hind, [haunch(), shin(&hind), foot(&hind), hoof(&hind)]),
    ]
}

/// The horse in the `coat`th of the [`COATS`]. Every coat's model has the same parts in the same
/// order.
pub fn model(coat: usize) -> Model {
    let c = COATS[coat];
    let [mut mane, mut forelock] = std::array::from_fn(|_| Builder::default());
    let [mut ears, mut eyes, mut nostrils, mut tail] = std::array::from_fn(|_| Builder::default());
    // The mane: a thick roach along the crest, and locks down either side, longer on the right.
    const LOCKS: usize = 27;
    for i in 0..LOCKS {
        let t = i as f32 / (LOCKS - 1) as f32 * 0.95;
        let r = ridge(t);
        let top = Vec3::new(r.x, r.y - 0.012, 0.);
        oval(&mut mane, top, Vec3::new(0.05, 0.05, 0.042));
        // Each lock hangs by its own length, a little forward or back of the next.
        let own = 0.8 + 0.34 * ((i * 5) % 7) as f32 / 6.;
        let sway = 0.03 * (((i * 3) % 5) as f32 / 4. - 0.5);
        for (side, long) in [(1., 0.36), (-1., 0.27)] {
            let long = long * own * (1. - 0.35 * t);
            let shoulder = top + Vec3::new(0., 0.01, side * 0.022);
            let mid = top + Vec3::new(sway, -0.45 * long, side * (r.z + 0.004));
            let tip = top + Vec3::new(2. * sway - 0.02, -long, side * (r.z + 0.024));
            taper(&mut mane, shoulder, mid, 0.034, 0.037);
            oval(&mut mane, mid, Vec3::new(0.038, 0.05, 0.032));
            taper(&mut mane, mid, tip, 0.036, 0.006);
        }
    }
    for i in 0..5 {
        // The forelock, over the brow and between the eyes.
        let aside = (i as f32 - 2.) * 0.02;
        let at = |along: f32, up: f32, out: f32| face(along, up - 0.9 * aside.abs(), out * aside);
        let tip = 0.24 - 0.03 * (i % 2) as f32;
        taper(
            &mut forelock,
            at(-0.04, 0.06, 0.6),
            at(0.09, 0.092, 1.2),
            0.028,
            0.026,
        );
        oval(&mut forelock, at(0.09, 0.092, 1.2), Vec3::splat(0.026));
        taper(
            &mut forelock,
            at(0.09, 0.092, 1.2),
            at(tip, 0.072, 1.8),
            0.026,
            0.006,
        );
    }
    let mut model_legs = Vec::new();
    for side in [-1., 1.] {
        taper(
            &mut ears,
            face(0., 0.045, side * 0.048),
            NECK.poll + Vec3::new(0.035, 0.175, side * 0.066),
            0.033,
            0.006,
        );
        oval(
            &mut eyes,
            face(0.13, 0.018, side * 0.078),
            Vec3::splat(0.02),
        );
        oval(
            &mut nostrils,
            face(0.525, -0.022, side * 0.045),
            Vec3::new(0.016, 0.012, 0.012),
        );
        model_legs.extend(legs(side, true));
    }
    let dock = Vec3::new(-0.8, 1.2, 0.);
    // The tail: one full fall of hair, thickest halfway down, in strands of their own lengths.
    for (i, aside) in [-0.034, -0.012, 0.012, 0.034].into_iter().enumerate() {
        let long = [0.27, 0.2, 0.22, 0.3][i];
        let fall = [
            ([-0.79, 1.21], 0.04),
            ([-0.86, 1.13], 0.05),
            ([-0.905, 0.98], 0.056),
            ([-0.925, 0.78], 0.06),
            ([-0.925, 0.56], 0.053),
            ([-0.91, 0.38], 0.034),
            ([-0.895, long], 0.006),
        ];
        let at = |[x, y]: [f32; 2]| Vec3::new(x, y, aside * (1. + 0.5 * (1.2 - y)));
        for pair in fall.windows(2) {
            let ((a, thick), (b, thin)) = (pair[0], pair[1]);
            taper(&mut tail, at(a), at(b), thick, thin);
            oval(&mut tail, at(a), Vec3::splat(thick));
        }
    }
    let blink = face(0.13, 0.018, 0.).y;
    let head = Motion::Head(NECK.root, Style::Grazer);
    let fur = |b: Builder| {
        let Painted(mesh, colour, _) = painted(b, c.hide);
        let marks = if c.pied {
            Pattern::Pied
        } else {
            Pattern::Plain
        };
        Painted(mesh, colour, Coat::new(marks, 0.62).with_skin(Skin::Fur))
    };
    let hair = |b: Builder| {
        let Painted(mesh, colour, coat) = painted(b, c.hair);
        Painted(mesh, colour, coat.with_skin(Skin::Shag))
    };
    let mut model = vec![
        (fur(trunk()), Motion::Still),
        (fur(neck()), Motion::Neck),
        (hair(mane), Motion::Neck),
        (fur(skull()), head),
        (hair(forelock), head),
        (painted(muzzle(), c.muzzle), head),
        (painted(nostrils, INK), head),
        (painted(eyes, INK), Motion::Blink(blink)),
        (fur(ears), Motion::Ear(face(0., 0.045, 0.))),
        (hair(tail), Motion::Swish(dock, false)),
    ];
    for (limb, [flesh, shin, pastern, hoof]) in model_legs {
        let part = |bone| Motion::Leg(limb, bone);
        let point = |b: Builder| {
            let Painted(mesh, colour, coat) = painted(b, c.points);
            Painted(mesh, colour, coat.with_skin(Skin::Fur))
        };
        model.push((fur(flesh), part(Bone::Thigh)));
        model.push((point(shin), part(Bone::Shin)));
        model.push((point(pastern), part(Bone::Foot)));
        model.push((painted(hoof, [70, 60, 52]), part(Bone::Foot)));
    }
    model
}
