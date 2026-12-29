//! The armoured dinosaurs and the thumb-spiked browsers of the Cretaceous stops, in metres and
//! facing +X: a tail-clubbed ankylosaur, its spiny clubless relative the nodosaur, an iguanodont,
//! and its later relative *Edmontosaurus*, a duckbill.

use super::*;
use limbs::{Girth, Leg, Limb};
use std::ops::Range;
use timefly_core::fauna::ancient::Ancient;

pub const ANKYLOSAUR: usize = Ancient::Ankylosaur as usize;
pub const NODOSAUR: usize = Ancient::Nodosaur as usize;
pub const IGUANODONT: usize = Ancient::Iguanodont as usize;
pub const EDMONTOSAUR: usize = Ancient::Edmontosaur as usize;
pub const ALL: [usize; 4] = [ANKYLOSAUR, NODOSAUR, IGUANODONT, EDMONTOSAUR];

/// `kind`'s model, its legs, head and tail in pieces of their own.
pub fn model(kind: usize) -> Model {
    let bare = match kind {
        ANKYLOSAUR => armoured(&CLUBBED),
        NODOSAUR => armoured(&SPINY),
        EDMONTOSAUR => edmontosaur(),
        _ => iguanodont(),
    };
    skinned_all(bare, coat::Skin::Scales)
}

/// Tail, nose, half-width (model m) and the difference in ground height it stands on (m).
pub fn footprint(kind: usize) -> (f32, f32, f32, f64) {
    match kind {
        ANKYLOSAUR => (-4.12, 3.13, 1.32, 0.12),
        NODOSAUR => (-3.31, 2.43, 1.12, 0.1),
        EDMONTOSAUR => (-5.21, 4.31, 0.86, 0.16),
        _ => (-3.91, 3.37, 0.7, 0.13),
    }
}

/// How tall (m) the plants it feeds at are.
pub fn browse(kind: usize) -> Range<f32> {
    match kind {
        IGUANODONT => 0.5..2.6,
        EDMONTOSAUR => 0.4..3.2,
        _ => 0.2..1.2,
    }
}

/// How fast (m/s) it walks and how fast it turns (radians/s).
pub fn pace(kind: usize) -> Option<(f64, f64)> {
    Some(match kind {
        ANKYLOSAUR => (0.8, 0.45),
        NODOSAUR => (0.75, 0.55),
        IGUANODONT => (1.15, 0.6),
        EDMONTOSAUR => (1.15, 0.5),
        _ => return None,
    })
}

/// A leg of a four-legged kind on the +z side: its joints and what it stands on.
struct Prop {
    joints: [Vec3; 4],
    girth: Girth,
    /// How long, high and broad its foot is.
    foot: Vec3,
    /// The muscle over its top.
    muscle: Vec3,
}

impl Prop {
    fn on(&self, side: f32, body: &mut Builder) -> (Leg, Limb) {
        let [hip, knee, ankle, ball] = self.joints.map(|p| p * Vec3::new(1., 1., side));
        let limb = Limb {
            hip,
            knee,
            ankle,
            ball,
        };
        oval(body, hip, self.muscle);
        (Leg::new(limb, self.girth), limb)
    }

    /// A stumpy leg on a round pad with blunt nails.
    fn stump(&self, side: f32, body: &mut Builder) -> Leg {
        let (mut leg, limb) = self.on(side, body);
        let foot = self.foot;
        let pad = limb.ball + Vec3::Y * foot.y;
        // Nearly upright, so that its broad end stays off the ground.
        let top = limb.ankle + Vec3::Y * 0.06;
        let end = Vec3::new(0.5 * (top.x + pad.x), 0.9 * foot.y, pad.z);
        taper(&mut leg.foot, top, end, self.girth.ankle, 0.85 * foot.z);
        oval(&mut leg.foot, pad, foot);
        for out in [-0.6, 0., 0.6] {
            let nail = pad + foot * Vec3::new(0.92 - 0.3 * f32::abs(out), -0.42, out);
            oval(&mut leg.claws, nail, foot * Vec3::new(0.34, 0.5, 0.26));
        }
        leg
    }
}

/// How an armoured kind is built.
struct Armour {
    /// The rings from the tail's tip to the beak, and those the tail and the head turn about.
    rings: &'static [[f32; 4]],
    turns: [usize; 2],
    fore: Prop,
    hind: Prop,
    /// Where the rows of plates start and end on the body, and how far apart they lie.
    rows: [f32; 3],
    /// Where the half rings round the neck lie.
    collars: [f32; 2],
    /// How far the plates down its flanks stand out over the ones on its back.
    flank: f32,
    club: bool,
    /// The skull's back and how high and wide it is there.
    skull: [f32; 4],
    hide: [u8; 3],
    belly: [u8; 3],
    plates: [u8; 3],
}

/// *Ankylosaurus* and its like.
const CLUBBED: Armour = Armour {
    rings: &[
        [-3.72, 0.74, 0.08, 0.09],
        [-3.1, 0.76, 0.12, 0.13],
        [-2.45, 0.84, 0.19, 0.24],
        [-1.85, 0.97, 0.33, 0.46],
        [-1.3, 1.1, 0.5, 0.78],
        [-0.7, 1.18, 0.61, 1.02],
        [0., 1.18, 0.64, 1.1],
        [0.65, 1.11, 0.58, 0.98],
        [1.2, 1.04, 0.47, 0.72],
        [1.62, 1., 0.36, 0.49],
        [1.92, 0.98, 0.32, 0.41],
        [2.2, 0.98, 0.35, 0.48],
        [2.55, 0.93, 0.32, 0.45],
        [2.85, 0.83, 0.23, 0.35],
        [3.06, 0.74, 0.13, 0.27],
    ],
    turns: [3, 10],
    fore: Prop {
        joints: [
            Vec3::new(0.86, 0.98, 0.62),
            Vec3::new(0.66, 0.56, 0.84),
            Vec3::new(0.86, 0.19, 0.74),
            Vec3::new(0.92, 0., 0.74),
        ],
        girth: Girth {
            hip: 0.31,
            knee: 0.235,
            ankle: 0.19,
        },
        foot: Vec3::new(0.27, 0.11, 0.24),
        muscle: Vec3::new(0.4, 0.42, 0.34),
    },
    hind: Prop {
        joints: [
            Vec3::new(-0.86, 1.16, 0.6),
            Vec3::new(-0.68, 0.66, 0.76),
            Vec3::new(-0.92, 0.23, 0.68),
            Vec3::new(-0.82, 0., 0.68),
        ],
        girth: Girth {
            hip: 0.4,
            knee: 0.28,
            ankle: 0.215,
        },
        foot: Vec3::new(0.31, 0.12, 0.26),
        muscle: Vec3::new(0.46, 0.46, 0.36),
    },
    rows: [-1.72, 1.02, 0.34],
    collars: [1.24, 1.62],
    flank: 1.9,
    club: true,
    skull: [2.2, 0.98, 0.35, 0.48],
    hide: [128, 104, 76],
    belly: [176, 156, 118],
    plates: [140, 116, 82],
};

/// *Sauropelta* and its like: a narrower skull, a long limber tail and spines on its neck and
/// shoulders.
const SPINY: Armour = Armour {
    rings: &[
        [-3.3, 0.5, 0.02, 0.02],
        [-2.65, 0.57, 0.08, 0.09],
        [-2., 0.68, 0.15, 0.18],
        [-1.4, 0.84, 0.28, 0.38],
        [-0.92, 0.96, 0.42, 0.63],
        [-0.42, 1.02, 0.51, 0.81],
        [0.1, 1., 0.52, 0.83],
        [0.58, 0.94, 0.46, 0.71],
        [0.98, 0.88, 0.36, 0.5],
        [1.3, 0.85, 0.27, 0.34],
        [1.54, 0.84, 0.23, 0.27],
        [1.76, 0.84, 0.24, 0.28],
        [2.02, 0.79, 0.21, 0.25],
        [2.24, 0.71, 0.14, 0.19],
        [2.37, 0.65, 0.08, 0.14],
    ],
    turns: [3, 10],
    fore: Prop {
        joints: [
            Vec3::new(0.7, 0.86, 0.46),
            Vec3::new(0.53, 0.5, 0.63),
            Vec3::new(0.7, 0.17, 0.56),
            Vec3::new(0.75, 0., 0.56),
        ],
        girth: Girth {
            hip: 0.25,
            knee: 0.18,
            ankle: 0.14,
        },
        foot: Vec3::new(0.21, 0.09, 0.18),
        muscle: Vec3::new(0.32, 0.35, 0.25),
    },
    hind: Prop {
        joints: [
            Vec3::new(-0.62, 1.02, 0.46),
            Vec3::new(-0.47, 0.58, 0.59),
            Vec3::new(-0.68, 0.21, 0.52),
            Vec3::new(-0.6, 0., 0.52),
        ],
        girth: Girth {
            hip: 0.32,
            knee: 0.215,
            ankle: 0.165,
        },
        foot: Vec3::new(0.24, 0.1, 0.2),
        muscle: Vec3::new(0.38, 0.4, 0.28),
    },
    rows: [-1.28, 0.74, 0.27],
    collars: [1.02, 1.32],
    flank: 1.5,
    club: false,
    skull: [1.76, 0.84, 0.24, 0.28],
    hide: [104, 70, 52],
    belly: [184, 142, 108],
    plates: [150, 112, 82],
};

/// The body between two of its `rings` at `x`.
fn ring_at(rings: &[[f32; 4]], x: f32) -> [f32; 4] {
    let i = rings
        .partition_point(|r| r[0] < x)
        .clamp(1, rings.len() - 1);
    let [a, b] = [rings[i - 1], rings[i]];
    let t = ((x - a[0]) / (b[0] - a[0])).clamp(0., 1.);
    std::array::from_fn(|k| a[k] + t * (b[k] - a[k]))
}

/// The skin at `x`, `round` (radians) from the ridge of the back, and the way out of it.
fn skin_at(rings: &[[f32; 4]], x: f32, round: f32) -> (Vec3, Vec3) {
    let on = |x: f32| {
        let [_, y, h, w] = ring_at(rings, x);
        let (s, c) = round.sin_cos();
        Vec3::new(x, y + h * c, w * s)
    };
    let [_, _, h, w] = ring_at(rings, x);
    let (s, c) = round.sin_cos();
    let along = on(x + 0.08) - on(x - 0.08);
    let across = Vec3::new(0., -h * s, w * c);
    (on(x), across.cross(along).normalize())
}

/// A bony plate on the skin: an oval, `long` and `broad` to either side of its middle, that rises
/// `high` to a keel along it, highest near its back.
fn osteoderm(b: &mut Builder, (at, out): (Vec3, Vec3), [long, broad, high]: [f32; 3]) {
    const AROUND: usize = 10;
    let ahead = (Vec3::X - out * out.x).normalize();
    let aside = out.cross(ahead);
    let mut points: Vec<Vec3> = (0..AROUND)
        .map(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / AROUND as f32).sin_cos();
            at + ahead * (c * long) + aside * (s * broad) - out * (0.18 * broad + 0.01)
        })
        .collect();
    points.push(at + ahead * (0.42 * long) + out * (0.6 * high));
    points.push(at - ahead * (0.5 * long) + out * high);
    let (front, back) = (AROUND, AROUND + 1);
    // Each stretch of the rim goes up to the nearer end of the keel, the keel itself to the two
    // sides.
    let near = |i: usize| match i % AROUND {
        3..=7 => back,
        _ => front,
    };
    let mut faces = Vec::new();
    for i in 0..AROUND {
        let next = (i + 1) % AROUND;
        faces.push([i, next, near(i)]);
        if near(i) != near(next) {
            faces.push([next, near(next), near(i)]);
        }
    }
    b.add(&points, &faces);
}

/// The plates over its back and tail, in rows that lie staggered: those on the tail apart.
fn plating(look: &Armour, root: f32, trunk: &mut Builder, tail: &mut Builder) {
    let [from, to, gap] = look.rows;
    let rows = ((to - from) / gap).round() as i32;
    for row in -4..=rows {
        let x = from + gap * row as f32;
        let [_, _, h, w] = ring_at(look.rings, x);
        if w < 0.16 {
            continue;
        }
        // As many columns as there is room for, and one down each flank.
        let columns = (0.92 * std::f32::consts::PI * 0.5 * (h + w) / (0.98 * gap))
            .round()
            .clamp(2., 8.) as i32;
        let on = if x < root { &mut *tail } else { &mut *trunk };
        for column in 0..columns {
            let aside = (column as f32 + 0.5) / columns as f32 * 2. - 1.;
            let shift = if row % 2 == 0 { 0.09 } else { -0.09 } * gap;
            let last = column == 0 || column + 1 == columns;
            let k = (0.45 + 0.55 * (w / 0.8)).min(1.);
            let high = if last { look.flank } else { 0.62 };
            osteoderm(
                on,
                skin_at(look.rings, x + shift, aside * 1.62),
                [0.45 * gap * k, 0.33 * gap * k, 0.33 * gap * k * high],
            );
        }
    }
}

/// The half rings of plates over its neck; a spiny kind's stand up as spines that grow toward the
/// shoulders.
fn collars(look: &Armour, hide: &mut Builder, plates: &mut Builder) {
    for (i, x) in look.collars.into_iter().enumerate() {
        let arc: Vec<(Vec3, f32)> = (-6..=6)
            .map(|k| (skin_at(look.rings, x, k as f32 * 0.27).0, 0.075))
            .collect();
        tube(hide, &arc, 1.3);
        for k in [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5] {
            let (at, out) = skin_at(look.rings, x, k * 0.6);
            let at = at + out * 0.055;
            if look.club || f32::abs(k) < 1. {
                let k = if look.club { 1. } else { 0.6 };
                osteoderm(plates, (at, out), [0.17 * k, 0.12 * k, 0.12 * k]);
                continue;
            }
            // The outer ones sweep out and back.
            let long = [0.66, 0.44][i] * if f32::abs(k) < 2. { 1. } else { 0.86 };
            let way = (out + Vec3::new(-0.55, 0.28, 0.)).normalize();
            taper(plates, at - out * 0.04, at + way * long, 0.115, 0.006);
        }
    }
}

/// The skull's horns, eyes, nostrils and the plates over its brow.
fn face(look: &Armour, head: &mut Builder, horn: &mut Builder, dark: &mut Builder) {
    let [x, y, h, w] = look.skull;
    let at = |ahead: f32, up: f32, out: f32| Vec3::new(x + ahead * h, y + up * h, out * w);
    for side in [-1., 1.] {
        if look.club {
            // One horn at each corner of the skull: over the neck and at the cheek.
            for (up, tip_up, wide) in [(0.62, 1.18, 1.28), (-0.5, -1.02, 1.3)] {
                taper(
                    horn,
                    at(0.12, up, 0.74 * side),
                    at(-0.62, tip_up, wide * side),
                    0.36 * h,
                    0.02,
                );
            }
        }
        oval(
            head,
            at(1.02, 0.5, 0.72 * side),
            Vec3::new(0.34, 0.2, 0.2) * h,
        );
        oval(
            dark,
            at(1.04, 0.2, 0.93 * side),
            Vec3::new(0.15, 0.14, 0.08) * h,
        );
        let snout = ring_at(look.rings, x + 2.15 * h);
        oval(
            dark,
            Vec3::new(snout[0], snout[1] + 0.35 * snout[2], 0.86 * side * snout[3]),
            Vec3::new(0.1, 0.07, 0.06) * h,
        );
    }
    // The mosaic of flat scutes over the skull.
    for (ahead, asides) in [
        (0.25, &[-0.5, 0., 0.5][..]),
        (0.85, &[-0.28, 0.28]),
        (1.4, &[-0.42, 0., 0.42]),
    ] {
        for aside in asides {
            let skin = skin_at(look.rings, x + ahead * h, *aside);
            osteoderm(horn, skin, [0.27 * h, 0.2 * h, 0.09 * h]);
        }
    }
}

fn armoured(look: &Armour) -> Model {
    let [mut trunk, mut head, mut tail, mut belly] = std::array::from_fn(|_| Builder::default());
    let [mut plates, mut tail_plates, mut horn] = std::array::from_fn(|_| Builder::default());
    let [mut dark, mut beak, mut jaw] = std::array::from_fn(|_| Builder::default());
    let [root, neck] = split_body([&mut tail, &mut trunk, &mut head], look.rings, look.turns);
    let under: Vec<_> = look.rings[look.turns[0]..=look.turns[1]]
        .iter()
        .map(|&[x, y, h, w]| [x, y - 0.13 * h, 0.91 * h, 0.9 * w])
        .collect();
    profile(&mut belly, &under, 0.);
    plating(look, root.x, &mut plates, &mut tail_plates);
    collars(look, &mut trunk, &mut plates);
    face(look, &mut head, &mut horn, &mut dark);
    if look.club {
        // Two big knobs side by side and two small ones behind them, on a stiffened handle.
        let [x, y, ..] = look.rings[0];
        for side in [-1., 1.] {
            let at = |back, out: f32| Vec3::new(x - back, y, out * side);
            oval(&mut tail_plates, at(0., 0.17), Vec3::new(0.32, 0.12, 0.2));
            oval(&mut tail_plates, at(0.24, 0.08), Vec3::new(0.16, 0.1, 0.12));
        }
    }
    // The broad horny beak over the snout's end, and the lower jaw.
    let end = look.rings.len() - 1;
    let [[bx, by, bh, bw], [ex, ey, eh, ew]] = [look.rings[end - 1], look.rings[end]];
    let t = 0.55;
    profile(
        &mut beak,
        &[
            [
                bx + t * (ex - bx),
                by + t * (ey - by),
                1.05 * (bh + t * (eh - bh)),
                1.05 * (bw + t * (ew - bw)),
            ],
            [ex + 0.01, ey - 0.02, 1.02 * eh, 1.03 * ew],
            [ex + 0.05, ey - 0.06, 0.6 * eh, 0.7 * ew],
        ],
        0.,
    );
    let [sx, sy, sh, sw] = look.skull;
    let hinge = Vec3::new(sx + 0.3 * sh, sy - 0.72 * sh, 0.);
    profile(
        &mut jaw,
        &[
            [hinge.x, hinge.y, 0.3 * sh, 0.62 * sw],
            [sx + 1.3 * sh, sy - 0.95 * sh, 0.25 * sh, 0.6 * sw],
            [ex - 0.04, ey - 0.95 * eh, 0.4 * eh, 0.66 * ew],
        ],
        0.,
    );
    let turns = Motion::Head(neck, Style::Giant);
    const HORN: [u8; 3] = [52, 44, 36];
    let legs: Vec<Leg> = [-1., 1.]
        .into_iter()
        .flat_map(|side| [&look.hind, &look.fore].map(|prop| prop.stump(side, &mut trunk)))
        .collect();
    let mut model = vec![
        (painted(trunk, look.hide), Motion::Still),
        (painted(belly, look.belly), Motion::Still),
        (painted(plates, look.plates), Motion::Still),
        (painted(head, look.hide), turns),
        (painted(horn, look.plates), turns),
        (painted(dark, HORN), turns),
        (painted(beak, [88, 72, 56]), turns),
        (painted(jaw, look.belly), Motion::Chew(hinge)),
        (painted(tail, look.hide), Motion::Sway(root)),
        (painted(tail_plates, look.plates), Motion::Sway(root)),
    ];
    for leg in legs {
        leg.onto(&mut model, look.hide, HORN);
    }
    model
}

/// The rings of an iguanodont, from the stiff tail's tip to the beak.
const BROWSING: [[f32; 4]; 17] = [
    [-3.9, 1.6, 0.02, 0.02],
    [-3.1, 1.66, 0.13, 0.075],
    [-2.3, 1.72, 0.23, 0.13],
    [-1.6, 1.77, 0.34, 0.22],
    [-1., 1.77, 0.47, 0.34],
    [-0.4, 1.69, 0.62, 0.5],
    [0.25, 1.59, 0.66, 0.54],
    [0.8, 1.54, 0.57, 0.46],
    [1.24, 1.58, 0.43, 0.33],
    [1.58, 1.72, 0.29, 0.215],
    [1.86, 1.9, 0.23, 0.165],
    [2.1, 2.06, 0.21, 0.15],
    [2.32, 2.11, 0.255, 0.175],
    [2.6, 2.05, 0.255, 0.175],
    [2.88, 1.94, 0.215, 0.14],
    [3.1, 1.84, 0.175, 0.12],
    [3.24, 1.77, 0.14, 0.13],
];
const HAUNCH: Prop = Prop {
    joints: [
        Vec3::new(-0.45, 1.6, 0.3),
        Vec3::new(0.02, 1.04, 0.43),
        Vec3::new(-0.58, 0.52, 0.38),
        Vec3::new(-0.34, 0., 0.38),
    ],
    girth: Girth {
        hip: 0.4,
        knee: 0.255,
        ankle: 0.155,
    },
    foot: Vec3::new(0.19, 0.12, 0.17),
    muscle: Vec3::new(0.5, 0.52, 0.25),
};
const ARM: Prop = Prop {
    joints: [
        Vec3::new(0.96, 1.4, 0.32),
        Vec3::new(0.68, 0.93, 0.42),
        Vec3::new(1., 0.42, 0.34),
        Vec3::new(1.05, 0., 0.34),
    ],
    girth: Girth {
        hip: 0.22,
        knee: 0.15,
        ankle: 0.105,
    },
    foot: Vec3::new(0.135, 0.1, 0.12),
    muscle: Vec3::new(0.28, 0.36, 0.19),
};

/// A hind leg like `prop` on three blunt toes.
fn haunch(prop: &Prop, side: f32, body: &mut Builder) -> Leg {
    let (mut leg, limb) = prop.on(side, body);
    // Everything about the foot by its breadth, over the iguanodont's.
    let k = prop.foot.z / HAUNCH.foot.z;
    let pad = limb.ball + Vec3::Y * 0.11 * k;
    taper(&mut leg.foot, limb.ankle, pad, prop.girth.ankle, 0.15 * k);
    oval(&mut leg.foot, pad, prop.foot);
    for (long, out) in [(0.25, -0.15), (0.33, 0.), (0.25, 0.15)] {
        let toe = pad + Vec3::new(long, -0.035, out) * k;
        taper(&mut leg.foot, pad, toe, 0.095 * k, 0.075 * k);
        oval(
            &mut leg.claws,
            toe + Vec3::new(0.05, -0.012, 0.) * k,
            Vec3::new(0.1, 0.06, 0.066) * k,
        );
    }
    leg
}

/// A foreleg: the hand's three middle fingers bound together into a hoof, the little finger free
/// and the thumb a spike that stands off the wrist.
fn arm(side: f32, body: &mut Builder) -> Leg {
    let (mut leg, limb) = ARM.on(side, body);
    let pad = limb.ball + Vec3::Y * 0.1;
    taper(&mut leg.foot, limb.ankle, pad, 0.088, 0.1);
    oval(&mut leg.foot, pad, ARM.foot);
    for out in [-0.055, 0., 0.055] {
        oval(
            &mut leg.claws,
            pad + Vec3::new(0.09, -0.05, out),
            Vec3::new(0.06, 0.05, 0.036),
        );
    }
    let hand = |x, y, inward: f32| limb.ankle + Vec3::new(x, y, -side * inward);
    let little = hand(-0.05, -0.24, -0.15);
    taper(&mut leg.foot, hand(0., -0.05, -0.05), little, 0.035, 0.022);
    let root = hand(0.05, -0.06, 0.045);
    oval(&mut leg.foot, root, Vec3::splat(0.07));
    taper(&mut leg.claws, root, hand(0.27, 0.12, 0.19), 0.07, 0.004);
    leg
}

fn iguanodont() -> Model {
    let [mut trunk, mut head, mut tail, mut belly] = std::array::from_fn(|_| Builder::default());
    let [mut bands, mut tail_bands, mut dark, mut eyes] =
        std::array::from_fn(|_| Builder::default());
    let [mut beak, mut jaw] = std::array::from_fn(|_| Builder::default());
    let turns = [3, 11];
    let [root, neck] = split_body([&mut tail, &mut trunk, &mut head], &BROWSING, turns);
    bars(&mut tail_bands, &BROWSING[1..=turns[0]]);
    bars(&mut bands, &BROWSING[turns[0]..10]);
    let under: Vec<_> = BROWSING[turns[0]..=turns[1]]
        .iter()
        .map(|&[x, y, h, w]| [x, y - 0.16 * h, 0.87 * h, 0.9 * w])
        .collect();
    profile(&mut belly, &under, 0.);
    let legs: Vec<Leg> = [-1., 1.]
        .into_iter()
        .flat_map(|side| [haunch(&HAUNCH, side, &mut trunk), arm(side, &mut trunk)])
        .collect();
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, side * z);
        // A brow over the eye, the cheek and the nostril.
        oval(&mut head, at(2.5, 2.23, 0.12), Vec3::new(0.13, 0.05, 0.05));
        oval(
            &mut eyes,
            at(2.5, 2.17, 0.145),
            Vec3::new(0.05, 0.045, 0.03),
        );
        oval(
            &mut dark,
            at(2.512, 2.17, 0.163),
            Vec3::new(0.022, 0.03, 0.018),
        );
        oval(
            &mut dark,
            at(3.1, 1.92, 0.105),
            Vec3::new(0.06, 0.03, 0.022),
        );
    }
    profile(
        &mut beak,
        &[
            [3.12, 1.835, 0.178, 0.126],
            [3.25, 1.765, 0.147, 0.142],
            [3.33, 1.7, 0.115, 0.13],
            [3.36, 1.67, 0.07, 0.09],
        ],
        0.,
    );
    let hinge = Vec3::new(2.4, 1.88, 0.);
    profile(
        &mut jaw,
        &[
            [2.4, 1.89, 0.075, 0.13],
            [2.62, 1.83, 0.115, 0.15],
            [2.94, 1.74, 0.1, 0.12],
            [3.24, 1.655, 0.06, 0.105],
        ],
        0.,
    );
    let look = Motion::Head(neck, Style::Grazer);
    let (hide, black, pale) = ([132, 118, 82], [82, 68, 46], [190, 174, 132]);
    let mut model = vec![
        (painted(trunk, hide), Motion::Still),
        (painted(belly, pale), Motion::Still),
        (painted(bands, black), Motion::Still),
        (painted(head, hide), look),
        (painted(dark, [34, 30, 26]), look),
        (painted(eyes, [214, 160, 62]), look),
        (painted(beak, [74, 64, 52]), look),
        (painted(jaw, pale), Motion::Chew(hinge)),
        (painted(tail, hide), Motion::Sway(root)),
        (painted(tail_bands, black), Motion::Sway(root)),
    ];
    for leg in legs {
        leg.onto(&mut model, hide, [66, 56, 44]);
    }
    model
}

/// The rings of *Edmontosaurus*, from the tip of its deep tail to its broad bill.
const DUCKBILL: [[f32; 4]; 19] = [
    [-5.2, 1.98, 0.02, 0.02],
    [-4.2, 2.03, 0.2, 0.08],
    [-3.2, 2.1, 0.34, 0.14],
    [-2.2, 2.17, 0.46, 0.24],
    [-1.4, 2.19, 0.59, 0.39],
    [-0.6, 2.11, 0.77, 0.6],
    [0.2, 2., 0.83, 0.66],
    [0.9, 1.92, 0.72, 0.56],
    [1.45, 1.94, 0.53, 0.39],
    [1.85, 2.08, 0.37, 0.26],
    [2.2, 2.29, 0.29, 0.2],
    [2.5, 2.5, 0.255, 0.18],
    [2.78, 2.6, 0.3, 0.2],
    [3.08, 2.57, 0.32, 0.2],
    [3.4, 2.46, 0.25, 0.155],
    [3.7, 2.35, 0.18, 0.13],
    [3.95, 2.27, 0.135, 0.165],
    [4.14, 2.21, 0.1, 0.21],
    [4.2, 2.19, 0.07, 0.17],
];
/// The rings its tail and its head turn about.
const DUCKBILL_TURNS: [usize; 2] = [4, 11];
const SHANK: Prop = Prop {
    joints: [
        Vec3::new(-0.5, 2., 0.36),
        Vec3::new(0.08, 1.31, 0.51),
        Vec3::new(-0.68, 0.66, 0.45),
        Vec3::new(-0.38, 0., 0.45),
    ],
    girth: Girth {
        hip: 0.5,
        knee: 0.315,
        ankle: 0.185,
    },
    foot: Vec3::new(0.235, 0.145, 0.21),
    muscle: Vec3::new(0.62, 0.66, 0.31),
};
/// Its foreleg is slender, and its fingers go in one hoofed mitten.
const MITTEN: Prop = Prop {
    joints: [
        Vec3::new(1.12, 1.72, 0.4),
        Vec3::new(0.82, 1.16, 0.5),
        Vec3::new(1.16, 0.52, 0.41),
        Vec3::new(1.21, 0., 0.41),
    ],
    girth: Girth {
        hip: 0.225,
        knee: 0.145,
        ankle: 0.09,
    },
    foot: Vec3::new(0.125, 0.1, 0.105),
    muscle: Vec3::new(0.34, 0.44, 0.22),
};

/// The fleshy crest down its neck and back, and the row of spikes it goes over into past the hips
/// (Sereno et al. 2025), on the trunk or on the tail behind `root`.
fn crest(root: f32, trunk: &mut Builder, tail: &mut Builder) {
    let ridge = |x: f32| {
        let [_, y, h, _] = ring_at(&DUCKBILL, x);
        Vec3::new(x, y + h - 0.03, 0.)
    };
    const LEAVES: usize = 24;
    let (front, back) = (2.35, -0.75);
    let along = |i: usize| front + (back - front) * i as f32 / LEAVES as f32;
    for i in 0..LEAVES {
        let [a, b] = [along(i), along(i + 1)];
        let high = |x: f32| {
            let t = (front - x) / (front - back);
            0.05 + 0.2 * (std::f32::consts::PI * t.clamp(0.04, 0.96)).sin().powf(0.6)
        };
        let [low_a, low_b] = [ridge(a), ridge(b)];
        let top = |x: f32, low: Vec3| low + Vec3::Y * high(x);
        let side = Vec3::Z * 0.045;
        trunk.add(
            &[
                low_a + side,
                low_b + side,
                low_b - side,
                low_a - side,
                top(a, low_a),
                top(b, low_b),
            ],
            &[
                [0, 4, 1],
                [1, 4, 5],
                [3, 2, 4],
                [2, 5, 4],
                [0, 3, 4],
                [1, 5, 2],
            ],
        );
    }
    let mut x = back - 0.12;
    while x > -4.7 {
        let on = if x < root { &mut *tail } else { &mut *trunk };
        let high = 0.19 - 0.022 * (back - x);
        let foot = ridge(x);
        taper(on, foot, foot + Vec3::new(-0.09, high, 0.), 0.062, 0.006);
        x -= 0.24;
    }
}

fn edmontosaur() -> Model {
    let [mut trunk, mut head, mut tail, mut belly] = std::array::from_fn(|_| Builder::default());
    let [mut bands, mut tail_bands, mut dark, mut eyes] =
        std::array::from_fn(|_| Builder::default());
    let [mut comb, mut spikes, mut bill, mut jaw] = std::array::from_fn(|_| Builder::default());
    let turns = DUCKBILL_TURNS;
    let [root, neck] = split_body([&mut tail, &mut trunk, &mut head], &DUCKBILL, turns);
    bars(&mut tail_bands, &DUCKBILL[1..=turns[0]]);
    bars(&mut bands, &DUCKBILL[turns[0]..9]);
    let under: Vec<_> = DUCKBILL[turns[0]..=turns[1]]
        .iter()
        .map(|&[x, y, h, w]| [x, y - 0.16 * h, 0.87 * h, 0.9 * w])
        .collect();
    profile(&mut belly, &under, 0.);
    crest(root.x, &mut comb, &mut spikes);
    let mut legs = Vec::new();
    for side in [-1., 1.] {
        legs.push(haunch(&SHANK, side, &mut trunk));
        let (mut fore, limb) = MITTEN.on(side, &mut trunk);
        let pad = limb.ball + Vec3::Y * 0.1;
        taper(&mut fore.foot, limb.ankle, pad, 0.088, 0.092);
        oval(&mut fore.foot, pad, MITTEN.foot);
        oval(
            &mut fore.claws,
            pad + Vec3::new(0.07, -0.045, 0.),
            Vec3::new(0.085, 0.055, 0.088),
        );
        legs.push(fore);
        let at = |x, y, z: f32| Vec3::new(x, y, side * z);
        // The brow over the eye, the long hollow of the nostril and the corner of the mouth.
        oval(&mut head, at(3., 2.75, 0.135), Vec3::new(0.16, 0.06, 0.055));
        oval(
            &mut eyes,
            at(3., 2.67, 0.178),
            Vec3::new(0.06, 0.052, 0.032),
        );
        oval(
            &mut dark,
            at(3.014, 2.67, 0.2),
            Vec3::new(0.026, 0.036, 0.018),
        );
        oval(
            &mut dark,
            at(3.72, 2.4, 0.118),
            Vec3::new(0.17, 0.045, 0.022),
        );
    }
    profile(
        &mut bill,
        &[
            [3.92, 2.285, 0.14, 0.165],
            [4.1, 2.225, 0.112, 0.222],
            [4.24, 2.17, 0.08, 0.215],
            [4.3, 2.14, 0.045, 0.14],
        ],
        0.,
    );
    let hinge = Vec3::new(2.95, 2.33, 0.);
    profile(
        &mut jaw,
        &[
            [2.95, 2.34, 0.09, 0.15],
            [3.2, 2.25, 0.135, 0.165],
            [3.6, 2.16, 0.105, 0.125],
            [3.95, 2.1, 0.07, 0.15],
            [4.2, 2.06, 0.045, 0.17],
        ],
        0.,
    );
    let look = Motion::Head(neck, Style::Grazer);
    let (hide, black, pale) = ([116, 98, 70], [70, 58, 48], [188, 166, 126]);
    let crest = [138, 84, 58];
    let mut model = vec![
        (painted(trunk, hide), Motion::Still),
        (painted(belly, pale), Motion::Still),
        (painted(bands, black), Motion::Still),
        (painted(comb, crest), Motion::Still),
        (painted(head, hide), look),
        (painted(dark, [32, 28, 26]), look),
        (painted(eyes, [206, 150, 66]), look),
        (painted(bill, [70, 62, 54]), look),
        (painted(jaw, pale), Motion::Chew(hinge)),
        (painted(tail, hide), Motion::Sway(root)),
        (painted(tail_bands, black), Motion::Sway(root)),
        (painted(spikes, crest), Motion::Sway(root)),
    ];
    for leg in legs {
        leg.onto(&mut model, hide, [62, 54, 46]);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(model: &Model, part: impl Fn(&Motion) -> bool) -> [Vec3; 2] {
        let points = model
            .iter()
            .filter(|(_, m)| part(m))
            .filter_map(|(Painted(mesh, ..), _)| {
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
            })
            .flatten();
        points.fold([Vec3::MAX, Vec3::MIN], |[lo, hi], &p| {
            [lo.min(p.into()), hi.max(p.into())]
        })
    }

    #[test]
    fn each_stands_on_four_legs_on_the_ground_within_its_footprint() {
        for kind in ALL {
            let model = model(kind);
            let (rear, front, half, _) = footprint(kind);
            let [low, high] = span(&model, |_| true);
            assert!(low.y.abs() < 0.03, "{kind} {low}");
            assert!(low.x >= rear && high.x <= front, "{kind} {low} {high}");
            assert!(
                low.x < rear + 0.1 && high.x > front - 0.1,
                "{kind} {low} {high}"
            );
            assert!(low.z >= -half && high.z <= half, "{kind} {low} {high}");
            assert_eq!(limbs::limbs(model.iter().map(|(_, m)| *m)).len(), 4);
        }
    }

    #[test]
    fn only_the_ankylosaur_has_a_club() {
        let tip = |kind| {
            let model = model(kind);
            let (rear, ..) = footprint(kind);
            let wide = |p: &&[f32; 3]| p[0] < rear + 0.7;
            model
                .iter()
                .filter(|(_, m)| matches!(m, Motion::Sway(_)))
                .filter_map(|(Painted(mesh, ..), _)| {
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
                })
                .flatten()
                .filter(wide)
                .map(|p| p[2])
                .fold(0., f32::max)
        };
        assert!(tip(ANKYLOSAUR) > 0.3);
        for kind in [NODOSAUR, IGUANODONT, EDMONTOSAUR] {
            assert!(tip(kind) < 0.15);
        }
    }

    #[test]
    fn the_armoured_ones_are_broader_than_tall_and_plates_face_out() {
        for look in [&CLUBBED, &SPINY] {
            assert!(look.rings.iter().any(|r| r[3] > 1.5 * r[2]));
            for x in [-1., 0., 0.8] {
                let (at, out) = skin_at(look.rings, x, 0.);
                assert!(out.y > 0.8 && at.z.abs() < 1e-6, "{at} {out}");
                assert!(skin_at(look.rings, x, 1.5).1.z > 0.7);
                assert!(skin_at(look.rings, x, -1.5).1.z < -0.7);
            }
        }
    }
}
