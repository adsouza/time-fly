//! Carved goddesses. A figure is 1 m tall from its soles to the top of its hair, faces +Z and
//! stands on the origin. It is built of tapering limbs that run into one another, so a few hundred
//! triangles give it a stance, its arms, its jewels and the beast it stands on.
use super::laid::chance;
use super::*;
use crate::geometry::Builder;

/// How she stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    /// Upright on both feet (samabhanga).
    Straight,
    /// Her weight on one leg (dvibhanga).
    Easy,
    /// Bent three times, at the neck, the waist and the knee (tribhanga).
    Bent,
    /// One knee turned out.
    Knee,
    /// A wide lunge (pratyalidha).
    Lunge,
    /// Both knees out and one heel raised.
    Dance,
    /// One foot lifted across the other thigh.
    Foot,
    /// Drawing a bow.
    Bow,
    /// Seated with one leg down (lalitasana).
    Seat,
    /// On a single leg.
    Pillar,
}

/// Whose head she has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    Woman,
    /// The skull of the gaunt Chamunda.
    Gaunt,
    /// Three faces.
    Three,
    Boar,
    Monkey,
    Buffalo,
    Lion,
    Snake,
    Elephant,
}

/// What she stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mount {
    Block,
    Lotus,
    Waves,
    /// A man lying on his back.
    Man,
    Severed,
    Elephant,
    Horned,
    Horse,
    Camel,
    /// A lion, a dog, a boar, a rat or a mongoose, by its height.
    Beast(u8),
    Bird,
    Fish,
    Shell,
    Low,
    Snake,
    Drum,
    Jars,
    Cot,
}

/// What has been struck off her.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hurt {
    #[default]
    Whole,
    /// Her forearms.
    Arms,
    /// Her head and her forearms.
    Head,
    /// Everything over her waist.
    Waist,
}

/// One figure's carving.
#[derive(Clone, Copy, Debug)]
pub struct Carved {
    pub pose: Pose,
    pub head: Head,
    pub arms: usize,
    pub mount: Mount,
    /// Picks what her arms do and hold.
    pub luck: u32,
    pub hurt: Hurt,
    /// Whether she is carved with fewer facets.
    pub lean: bool,
}

/// How much of a figure's height its mount takes.
pub const MOUNT_M: f32 = 0.2;

/// What a figure is carved into. A lean one has fewer sides to every limb, for a temple with more
/// figures than a model could otherwise hold.
#[derive(Default)]
struct Chisel {
    b: Builder,
    lean: bool,
}

impl Chisel {
    fn new(lean: bool) -> Self {
        Self {
            b: Builder::default(),
            lean,
        }
    }
    fn sides(&self, n: usize) -> usize {
        if self.lean {
            (3 * n).div_ceil(4).max(3)
        } else {
            n
        }
    }
}

impl std::ops::Deref for Chisel {
    type Target = Builder;
    fn deref(&self) -> &Builder {
        &self.b
    }
}

impl std::ops::DerefMut for Chisel {
    fn deref_mut(&mut self) -> &mut Builder {
        &mut self.b
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A closed limb of `n` sides through `points`, each with its half width and half depth.
fn limb(b: &mut Chisel, n: usize, points: &[(Vec3, [f32; 2])]) {
    tube(b, n, points, [true; 2]);
}

/// A limb closed at its first and its last end or left open, where another part hides it.
fn tube(b: &mut Chisel, n: usize, points: &[(Vec3, [f32; 2])], closed: [bool; 2]) {
    let n = b.sides(n);
    let ends = points[points.len() - 1].0 - points[0].0;
    let across = if ends.x.abs() < 0.8 * ends.length() {
        Vec3::X
    } else {
        Vec3::Y
    };
    let mut ring = Vec::with_capacity(points.len() * n + 2);
    for (i, (p, r)) in points.iter().enumerate() {
        let (from, to) = (i.saturating_sub(1), (i + 1).min(points.len() - 1));
        let along = (points[to].0 - points[from].0).normalize_or(Vec3::Y);
        let u = (across - along * across.dot(along)).normalize_or(Vec3::Z);
        let w = along.cross(u);
        for k in 0..n {
            let (sin, cos) = (TAU * k as f32 / n as f32).sin_cos();
            ring.push(*p + u * r[0] * cos + w * r[1] * sin);
        }
    }
    let rows = points.len();
    ring.push(points[0].0);
    ring.push(points[rows - 1].0);
    let mut tris = Vec::new();
    for k in 0..n {
        let j = (k + 1) % n;
        for i in 0..rows - 1 {
            let (a, c) = (i * n, (i + 1) * n);
            tris.push([a + k, a + j, c + j]);
            tris.push([a + k, c + j, c + k]);
        }
        if closed[0] {
            tris.push([rows * n, j, k]);
        }
        if closed[1] {
            let top = (rows - 1) * n;
            tris.push([rows * n + 1, top + k, top + j]);
        }
    }
    b.add(&ring, &tris);
}

/// A round limb that grows out of another: open where it leaves it.
fn even(b: &mut Chisel, n: usize, points: &[(Vec3, f32)]) {
    let points: Vec<_> = points.iter().map(|&(p, r)| (p, [r, r])).collect();
    tube(b, n, &points, [false, true]);
}

/// A rounded lump.
fn lump(b: &mut Chisel, n: usize, c: Vec3, r: Vec3) {
    let row = |t: f32| {
        let w = (1. - t * t).sqrt();
        (c + Vec3::Y * r.y * t, [r.x * w, r.z * w])
    };
    if b.lean {
        limb(b, n, &[row(-0.85), row(0.), row(0.85)]);
    } else {
        limb(b, n, &[row(-0.92), row(-0.45), row(0.35), row(0.92)]);
    }
}

/// A flat band round a limb: a girdle, a necklace, a bangle.
fn band(b: &mut Chisel, c: Vec3, r: [f32; 2], tall: f32) {
    let up = Vec3::Y * tall / 2.;
    tube(b, 7, &[(c - up, r), (c + up, r)], [false; 2]);
}

struct Stance {
    hips: Vec3,
    chest: Vec3,
    head: Vec3,
    knees: [Vec3; 2],
    feet: [Vec3; 2],
}

impl Pose {
    fn stance(self) -> Stance {
        let (hips, chest, head, knees, feet) = match self {
            Self::Straight => (
                v(0., 0.49, 0.),
                v(0., 0.72, 0.),
                v(0., 0.885, 0.01),
                [v(-0.05, 0.26, 0.015), v(0.05, 0.26, 0.015)],
                [v(-0.045, 0.035, 0.), v(0.045, 0.035, 0.)],
            ),
            Self::Easy => (
                v(0.035, 0.49, 0.),
                v(-0.005, 0.72, 0.),
                v(0., 0.885, 0.01),
                [v(-0.055, 0.27, 0.05), v(0.075, 0.26, 0.01)],
                [v(-0.075, 0.035, 0.03), v(0.04, 0.035, 0.)],
            ),
            Self::Bent => (
                v(0.055, 0.485, 0.),
                v(-0.03, 0.71, 0.),
                v(0.03, 0.872, 0.01),
                [v(-0.06, 0.27, 0.06), v(0.095, 0.25, 0.01)],
                [v(-0.085, 0.035, 0.03), v(0.035, 0.035, 0.)],
            ),
            Self::Knee => (
                v(0.03, 0.46, 0.),
                v(-0.02, 0.69, 0.),
                v(0.02, 0.852, 0.01),
                [v(-0.15, 0.28, 0.06), v(0.075, 0.24, 0.02)],
                [v(-0.075, 0.035, 0.03), v(0.05, 0.035, 0.)],
            ),
            Self::Lunge | Self::Bow => (
                v(0., 0.44, 0.),
                v(0.02, 0.67, 0.),
                v(0.035, 0.832, 0.01),
                [v(-0.17, 0.29, 0.05), v(0.11, 0.23, 0.01)],
                [v(-0.17, 0.035, 0.02), v(0.2, 0.035, 0.)],
            ),
            Self::Dance => (
                v(0.02, 0.42, 0.),
                v(-0.03, 0.65, 0.),
                v(0.015, 0.812, 0.01),
                [v(-0.19, 0.31, 0.06), v(0.2, 0.29, 0.05)],
                [v(-0.11, 0.035, 0.03), v(0.08, 0.1, 0.05)],
            ),
            Self::Foot => (
                v(0.03, 0.49, 0.),
                v(-0.02, 0.72, 0.),
                v(0.02, 0.882, 0.01),
                [v(-0.16, 0.36, 0.07), v(0.06, 0.26, 0.01)],
                [v(0.03, 0.31, 0.09), v(0.04, 0.035, 0.)],
            ),
            Self::Pillar => (
                v(0., 0.49, 0.),
                v(0., 0.72, 0.),
                v(0., 0.885, 0.01),
                [v(-0.012, 0.26, 0.015), v(0.012, 0.26, 0.015)],
                [v(-0.01, 0.035, 0.), v(0.01, 0.035, 0.)],
            ),
            Self::Seat => (
                v(0., 0.34, 0.),
                v(0., 0.6, 0.),
                v(0., 0.77, 0.01),
                [v(-0.21, 0.33, 0.09), v(0.15, 0.32, 0.12)],
                [v(0.02, 0.28, 0.13), v(0.14, -0.02, 0.13)],
            ),
        };
        Stance {
            hips,
            chest,
            head,
            knees,
            feet,
        }
    }
}

/// An arm: its elbow and its hand from the shoulder, for her left (x > 0).
type Reach = [Vec3; 2];
const HANG: Reach = [Vec3::new(0.06, -0.15, 0.), Vec3::new(0.055, -0.3, 0.03)];
const HIP: Reach = [Vec3::new(0.1, -0.12, -0.01), Vec3::new(0.01, -0.21, 0.06)];
const RAISED: Reach = [Vec3::new(0.09, -0.11, 0.03), Vec3::new(0.1, 0.05, 0.07)];
const OVER: Reach = [Vec3::new(0.1, 0.05, 0.01), Vec3::new(0.05, 0.2, 0.03)];
const BREAST: Reach = [Vec3::new(0.06, -0.14, 0.03), Vec3::new(-0.045, -0.07, 0.11)];
const OUT: Reach = [Vec3::new(0.11, -0.04, 0.), Vec3::new(0.22, 0.01, 0.03)];
/// The arms of a many-armed one, fanned from the lowest to the highest.
const FAN: [Reach; 5] = [
    HANG,
    [Vec3::new(0.1, -0.12, 0.), Vec3::new(0.2, -0.17, 0.03)],
    OUT,
    [Vec3::new(0.11, 0.02, 0.), Vec3::new(0.19, 0.12, 0.03)],
    OVER,
];

fn arms(b: &mut Chisel, c: &Carved, at: Vec3) {
    let front = [HANG, HIP, RAISED, BREAST];
    for (k, side) in [-1., 1.].into_iter().enumerate() {
        let shoulder = at + v(0.1 * side, 0.048, 0.);
        let pick = (chance(c.luck, k) * 3.99) as usize;
        let mut reach: Vec<Reach> = match (c.pose, c.arms) {
            (Pose::Bow, _) if side < 0. => vec![OUT],
            (Pose::Bow, _) => vec![RAISED],
            (_, 0..=2) => {
                let lifted = chance(c.luck, 9) > 0.86 && side > 0.;
                vec![if lifted { OVER } else { front[pick] }]
            }
            (_, 3..=4) => vec![front[[0, 1, 3][pick.min(2)]], FAN[3]],
            (_, 5..=6) => vec![FAN[pick % 2], FAN[2], FAN[4]],
            (_, 7..=8) => vec![BREAST, FAN[1], FAN[2], FAN[4]],
            _ => FAN.to_vec(),
        };
        if c.head == Head::Gaunt {
            reach.truncate(2);
        }
        for (i, [elbow, hand]) in reach.into_iter().enumerate() {
            let turn = |p: Vec3| shoulder + p * v(side, 1., 1.);
            let (elbow, hand) = (turn(elbow), turn(hand));
            // One of a broken figure's arms is often left.
            if c.hurt != Hurt::Whole && (i > 0 || k == c.luck as usize % 3) {
                even(
                    b,
                    5,
                    &[(shoulder, 0.034), (shoulder.lerp(elbow, 0.6), 0.03)],
                );
                continue;
            }
            let tip = hand + (hand - elbow).normalize_or(Vec3::Y) * 0.035;
            let bones = [
                (shoulder, 0.034),
                (elbow, 0.027),
                (hand, 0.019),
                (tip, 0.015),
            ];
            if b.lean {
                even(b, 5, &[bones[0], bones[1], bones[3]]);
            } else {
                even(b, 5, &bones);
            }
            held(b, chance(c.luck + 31, k + 2 * i), hand);
        }
        if c.pose == Pose::Bow && side < 0. && c.hurt == Hurt::Whole {
            let [_, hand] = OUT;
            let hand = shoulder + hand * v(-1., 1., 1.);
            even(
                b,
                4,
                &[
                    (hand + v(0.06, 0.2, 0.), 0.006),
                    (hand + v(-0.01, 0.1, 0.), 0.011),
                    (hand + v(-0.01, -0.1, 0.), 0.011),
                    (hand + v(0.06, -0.2, 0.), 0.006),
                ],
            );
        }
    }
}

/// What a hand holds: mostly nothing, else a skull cup, a sword or a shield.
fn held(b: &mut Chisel, luck: f32, hand: Vec3) {
    if luck > 0.86 {
        lump(b, 5, hand + v(0., 0.025, 0.015), v(0.03, 0.025, 0.03));
    } else if luck > 0.76 {
        limb(
            b,
            4,
            &[
                (hand - Vec3::Y * 0.02, [0.012, 0.006]),
                (hand + v(0.01, 0.17, 0.), [0.016, 0.005]),
            ],
        );
    } else if luck > 0.7 {
        limb(
            b,
            7,
            &[
                (hand + Vec3::Z * 0.01, [0.055, 0.055]),
                (hand + Vec3::Z * 0.03, [0.035, 0.035]),
            ],
        );
    }
}

fn head(b: &mut Chisel, c: &Carved, at: Vec3) {
    let muzzle = |b: &mut Chisel, len: f32, r: [f32; 2], drop: f32| {
        even(
            b,
            6,
            &[
                (at + v(0., 0.005, 0.02), r[0]),
                (at + v(0., -drop, 0.05 + len), r[1]),
            ],
        );
    };
    let ear = |b: &mut Chisel, out: f32, up: f32, r: Vec3| {
        for side in [-1., 1.] {
            lump(b, 4, at + v(side * out, up, -0.005), r);
        }
    };
    match c.head {
        Head::Woman | Head::Gaunt | Head::Three => {
            let slim = if c.head == Head::Gaunt { 0.86 } else { 1. };
            lump(b, 8, at, v(0.058 * slim, 0.072, 0.06));
            if c.head == Head::Three {
                for side in [-1., 1.] {
                    lump(
                        b,
                        6,
                        at + v(0.042 * side, -0.004, 0.002),
                        v(0.036, 0.055, 0.045),
                    );
                }
            }
            // The nose, the ear rings and the hair: a high knot or a wide roll at one side.
            if !b.lean {
                limb(
                    b,
                    3,
                    &[
                        (at + v(0., 0.012, 0.056), [0.007, 0.006]),
                        (at + v(0., -0.014, 0.06), [0.013, 0.012]),
                    ],
                );
            }
            ear(b, 0.066, -0.03, v(0.018, 0.022, 0.016));
            let tilt = (chance(c.luck, 4) - 0.5) * 0.1;
            let wide = 0.045 + 0.03 * chance(c.luck, 5);
            lump(b, 7, at + v(tilt, 0.076, -0.01), v(wide, 0.046, 0.048));
        }
        Head::Boar => {
            lump(b, 7, at, v(0.05, 0.055, 0.055));
            muzzle(b, 0.05, [0.04, 0.024], 0.015);
            ear(b, 0.04, 0.055, v(0.014, 0.026, 0.01));
        }
        Head::Monkey => {
            lump(b, 7, at, v(0.053, 0.055, 0.052));
            muzzle(b, 0.012, [0.036, 0.03], 0.018);
            ear(b, 0.058, 0.005, v(0.014, 0.022, 0.01));
        }
        Head::Buffalo => {
            lump(b, 7, at, v(0.047, 0.055, 0.052));
            muzzle(b, 0.04, [0.04, 0.03], 0.035);
            for side in [-1., 1.] {
                even(
                    b,
                    4,
                    &[
                        (at + v(0.03 * side, 0.04, 0.), 0.014),
                        (at + v(0.085 * side, 0.06, 0.), 0.011),
                        (at + v(0.075 * side, 0.115, 0.), 0.004),
                    ],
                );
            }
        }
        Head::Lion => {
            limb(
                b,
                9,
                &[
                    (at + v(0., 0., -0.03), [0.08, 0.08]),
                    (at + v(0., 0., 0.025), [0.062, 0.062]),
                ],
            );
            lump(b, 7, at + Vec3::Z * 0.015, v(0.046, 0.05, 0.05));
            muzzle(b, 0.02, [0.032, 0.026], 0.018);
        }
        Head::Snake => {
            // A hood of heads spread behind the face.
            limb(
                b,
                8,
                &[
                    (at + v(0., -0.07, -0.015), [0.045, 0.014]),
                    (at + v(0., 0.02, -0.02), [0.095, 0.016]),
                    (at + v(0., 0.1, 0.), [0.055, 0.014]),
                ],
            );
            lump(b, 7, at, v(0.044, 0.052, 0.05));
            muzzle(b, 0.03, [0.034, 0.022], 0.01);
        }
        Head::Elephant => {
            lump(b, 7, at + Vec3::Y * 0.01, v(0.056, 0.062, 0.058));
            ear(b, 0.085, 0., v(0.042, 0.055, 0.012));
            even(
                b,
                6,
                &[
                    (at + v(0., -0.01, 0.045), 0.026),
                    (at + v(0., -0.07, 0.085), 0.02),
                    (at + v(0.012, -0.13, 0.08), 0.016),
                    (at + v(0.045, -0.145, 0.09), 0.012),
                ],
            );
        }
    }
}

fn body(b: &mut Chisel, c: &Carved) {
    let p = c.pose.stance();
    let gaunt = c.head == Head::Gaunt;
    let waist = p.hips.lerp(p.chest, 0.52) + Vec3::Y * 0.005;
    let thin = if gaunt { 0.75 } else { 1. };
    let torso = [
        (p.hips - Vec3::Y * 0.05, [0.08, 0.055]),
        (p.hips + Vec3::Y * 0.008, [0.112, 0.07]),
        (waist, [0.06 * thin, 0.047 * thin]),
        (p.chest, [0.09, 0.058]),
        (p.chest + Vec3::Y * 0.05, [0.1, 0.05]),
        (p.chest + Vec3::Y * 0.084, [0.036, 0.032]),
        (p.head - Vec3::Y * 0.045, [0.028, 0.028]),
    ];
    let left = match c.hurt {
        Hurt::Whole | Hurt::Arms => 7,
        Hurt::Head => 6,
        Hurt::Waist => 3,
    };
    tube(b, 8, &torso[..left], [false, left < 7]);
    if c.hurt == Hurt::Waist {
        // Only her hips and legs are left.
    } else if gaunt {
        for i in 0..4 {
            let y = -0.05 + 0.024 * i as f32;
            band(b, p.chest + Vec3::Y * y, [0.095, 0.063], 0.009);
        }
    } else {
        for side in [-1., 1.] {
            lump(
                b,
                6,
                p.chest + v(0.043 * side, 0.008, 0.048),
                v(0.04, 0.038, 0.037),
            );
        }
    }
    band(b, p.hips + Vec3::Y * 0.004, [0.12, 0.077], 0.024);
    if c.hurt != Hurt::Waist {
        band(b, p.chest + Vec3::Y * 0.066, [0.074, 0.052], 0.016);
    }
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let hip = p.hips + v(0.045 * side, -0.02, 0.);
        let (knee, foot) = (p.knees[i], p.feet[i]);
        let plump = if gaunt { 0.7 } else { 1. };
        let bones = [
            (hip, 0.066 * plump),
            (hip.lerp(knee, 0.5), 0.057 * plump),
            (knee, 0.038),
            (knee.lerp(foot, 0.4), 0.038 * plump),
            (foot, 0.022),
        ];
        if b.lean {
            even(b, 7, &[bones[0], bones[2], bones[4]]);
        } else {
            even(b, 6, &bones);
        }
        if !b.lean {
            band(b, foot + Vec3::Y * 0.018, [0.031, 0.031], 0.016);
        }
        let toe = if foot.y < 0.06 { 0.016 } else { -0.03 };
        limb(
            b,
            5,
            &[
                (foot - Vec3::Y * 0.012, [0.024, 0.024]),
                (
                    v(foot.x + 0.02 * side, foot.y + toe - 0.035, foot.z + 0.075),
                    [0.027, 0.013],
                ),
            ],
        );
    }
    // The ends of her sash hang between her legs.
    if c.pose == Pose::Seat {
        // The cushion she sits on.
        limb(
            b,
            8,
            &[
                (v(0., 0.215, 0.02), [0.15, 0.09]),
                (v(0., 0.25, 0.02), [0.2, 0.12]),
                (v(0., 0.29, 0.02), [0.17, 0.1]),
            ],
        );
    } else {
        limb(
            b,
            4,
            &[
                (p.hips + v(0., -0.02, 0.055), [0.018, 0.01]),
                (v(p.hips.x * 0.6, 0.2, 0.05), [0.012, 0.006]),
            ],
        );
    }
    if c.hurt != Hurt::Waist {
        arms(b, c, p.chest);
    }
    if matches!(c.hurt, Hurt::Whole | Hurt::Arms) {
        head(b, c, p.head);
    }
}

/// A beast seen from the side, its head to -X, standing on the origin and `tall` at the back.
fn beast(b: &mut Chisel, tall: f32, neck: f32, legs: f32, horns: bool) {
    let y = tall - 0.036;
    limb(
        b,
        6,
        &[
            (v(0.13, y - 0.004, 0.), [0.028, 0.026]),
            (v(0.06, y, 0.), [0.04, 0.038]),
            (v(-0.06, y, 0.), [0.04, 0.036]),
            (v(-0.12, y + 0.01, 0.), [0.028, 0.026]),
        ],
    );
    let poll = v(-0.15, y + 0.02 + neck, 0.01);
    even(
        b,
        5,
        &[
            (v(-0.11, y, 0.), 0.026),
            (poll, 0.02),
            (poll + v(-0.05, -0.022, 0.02), 0.013),
        ],
    );
    for x in [-0.09, -0.06, 0.07, 0.105] {
        even(
            b,
            4,
            &[
                (v(x, y, 0.012), legs),
                (v(x + 0.008, 0., 0.018), legs * 0.6),
            ],
        );
    }
    even(
        b,
        3,
        &[
            (v(0.125, y + 0.01, 0.), 0.008),
            (v(0.165, 0.03, 0.01), 0.006),
        ],
    );
    if horns {
        for z in [-0.012, 0.024] {
            even(b, 3, &[(poll, 0.009), (poll + v(0.03, 0.05, z), 0.004)]);
        }
    }
}

fn mount(b: &mut Chisel, m: Mount) {
    const H: f32 = MOUNT_M;
    // The plinth under every mount's feet.
    let plinth = 0.03;
    b.cuboid(v(0., plinth / 2., 0.), v(0.42, plinth, 0.2), Quat::IDENTITY);
    let mut on = Chisel::new(b.lean);
    let h = H - plinth;
    match m {
        Mount::Block => on.cuboid(v(0., h / 2., 0.), v(0.3, h, 0.17), Quat::IDENTITY),
        Mount::Lotus => {
            limb(
                &mut on,
                10,
                &[
                    (v(0., 0., 0.), [0.09, 0.06]),
                    (v(0., 0.05, 0.), [0.055, 0.045]),
                    (v(0., 0.13, 0.), [0.15, 0.085]),
                    (v(0., h, 0.), [0.14, 0.08]),
                ],
            );
            for i in 0..5 {
                let x = (i as f32 - 2.) * 0.052;
                let z = 0.088 - 0.6 * x * x / 0.16;
                limb(
                    &mut on,
                    4,
                    &[
                        (v(x * 0.8, 0.045, z * 0.7), [0.012, 0.01]),
                        (v(x, 0.1, z), [0.026, 0.012]),
                        (v(x * 1.08, 0.15, z), [0.008, 0.008]),
                    ],
                );
            }
        }
        Mount::Waves => {
            for i in 0..3 {
                let y = 0.025 + 0.055 * i as f32;
                let points: Vec<_> = (0..7)
                    .map(|k| {
                        let rise = if (k + i) % 2 == 0 { 0.016 } else { -0.01 };
                        (v((k as f32 - 3.) * 0.056, y + rise, 0.), [0.03, 0.07])
                    })
                    .collect();
                limb(&mut on, 5, &points);
            }
        }
        Mount::Man => {
            limb(
                &mut on,
                6,
                &[
                    (v(-0.11, h * 0.5, 0.), [0.05, 0.06]),
                    (v(0., h * 0.45, 0.), [0.045, 0.05]),
                    (v(0.07, h * 0.45, 0.), [0.05, 0.055]),
                ],
            );
            lump(
                &mut on,
                7,
                v(-0.175, h * 0.55, 0.02),
                v(0.042, 0.042, 0.042),
            );
            for z in [-0.02, 0.045] {
                even(
                    &mut on,
                    5,
                    &[
                        (v(0.06, h * 0.45, z), 0.032),
                        (v(0.13, h * 0.7, z), 0.025),
                        (v(0.19, 0.02, z), 0.017),
                    ],
                );
            }
            even(
                &mut on,
                5,
                &[
                    (v(-0.1, h * 0.5, 0.06), 0.02),
                    (v(-0.02, 0.03, 0.09), 0.015),
                ],
            );
        }
        Mount::Severed => {
            lump(&mut on, 8, v(0., h * 0.48, 0.01), v(0.075, h * 0.52, 0.075));
            lump(&mut on, 6, v(0., h * 0.45, 0.085), v(0.013, 0.025, 0.014));
            for side in [-1., 1.] {
                lump(
                    &mut on,
                    5,
                    v(0.03 * side, h * 0.58, 0.075),
                    v(0.014, 0.008, 0.01),
                );
                lump(
                    &mut on,
                    5,
                    v(0.08 * side, h * 0.4, 0.),
                    v(0.02, 0.045, 0.02),
                );
            }
        }
        Mount::Elephant => {
            beast(&mut on, h, -0.015, 0.024, false);
            lump(&mut on, 6, v(-0.14, h - 0.05, 0.01), v(0.042, 0.046, 0.04));
            lump(
                &mut on,
                5,
                v(-0.115, h - 0.05, 0.045),
                v(0.026, 0.036, 0.008),
            );
            even(
                &mut on,
                5,
                &[
                    (v(-0.17, h - 0.06, 0.02), 0.018),
                    (v(-0.195, 0.02, 0.03), 0.01),
                ],
            );
        }
        Mount::Horned => beast(&mut on, h, 0.015, 0.014, true),
        Mount::Horse => beast(&mut on, h, 0.045, 0.013, false),
        Mount::Camel => {
            beast(&mut on, h - 0.03, 0.06, 0.012, false);
            lump(&mut on, 6, v(0., h - 0.035, 0.), v(0.045, 0.035, 0.03));
        }
        Mount::Beast(tall) => {
            let tall = f32::from(tall) / 100.;
            on.cuboid(
                v(0., (h - tall) / 2., 0.),
                v(0.34, h - tall, 0.17),
                Quat::IDENTITY,
            );
            let mut low = Chisel::new(b.lean);
            beast(&mut low, tall, 0., 0.015, false);
            on.append_shifted(&low, Vec3::Y * (h - tall));
        }
        Mount::Bird => {
            limb(
                &mut on,
                6,
                &[
                    (v(0.17, h * 0.3, 0.), [0.03, 0.012]),
                    (v(0.05, h * 0.6, 0.), [0.045, 0.045]),
                    (v(-0.05, h * 0.68, 0.), [0.045, 0.045]),
                    (v(-0.1, h * 0.75, 0.), [0.022, 0.022]),
                ],
            );
            lump(
                &mut on,
                6,
                v(-0.115, h * 0.95, 0.01),
                v(0.024, 0.024, 0.024),
            );
            even(
                &mut on,
                3,
                &[
                    (v(-0.13, h * 0.95, 0.015), 0.011),
                    (v(-0.18, h * 0.88, 0.02), 0.003),
                ],
            );
            for x in [-0.025, 0.02] {
                even(
                    &mut on,
                    3,
                    &[
                        (v(x, h * 0.45, 0.015), 0.012),
                        (v(x - 0.01, 0., 0.02), 0.009),
                    ],
                );
            }
        }
        Mount::Fish => {
            limb(
                &mut on,
                7,
                &[
                    (v(-0.2, h * 0.4, 0.), [0.02, 0.015]),
                    (v(-0.13, h * 0.5, 0.), [0.055, 0.045]),
                    (v(0., h * 0.5, 0.), [0.07, 0.06]),
                    (v(0.13, h * 0.42, 0.), [0.03, 0.025]),
                    (v(0.2, h * 0.7, 0.), [0.055, 0.01]),
                ],
            );
        }
        Mount::Shell => {
            limb(
                &mut on,
                8,
                &[
                    (v(-0.16, h * 0.35, 0.), [0.02, 0.02]),
                    (v(-0.06, h * 0.5, 0.), [0.065, 0.06]),
                    (v(0.04, h * 0.5, 0.), [0.075, 0.07]),
                    (v(0.09, h * 0.55, 0.), [0.04, 0.045]),
                    (v(0.15, h * 0.6, 0.), [0.012, 0.012]),
                ],
            );
        }
        // A crab, a scorpion, a frog or a tortoise.
        Mount::Low => {
            lump(&mut on, 8, v(0., h * 0.5, 0.), v(0.105, h * 0.5, 0.07));
            lump(
                &mut on,
                6,
                v(-0.125, h * 0.55, 0.02),
                v(0.034, 0.032, 0.032),
            );
            for x in [-0.08, 0., 0.08] {
                even(
                    &mut on,
                    3,
                    &[
                        (v(x, h * 0.4, 0.05), 0.014),
                        (v(x * 1.5, h * 0.45, 0.09), 0.011),
                        (v(x * 1.7, 0., 0.095), 0.008),
                    ],
                );
            }
        }
        Mount::Snake => {
            // Two coils, and the hood raised beside them.
            for (y, r) in [(0.04, 0.15), (0.1, 0.12)] {
                lump(&mut on, 9, v(0.01, y, 0.), v(r, 0.034, 0.075));
            }
            limb(
                &mut on,
                6,
                &[
                    (v(-0.19, 0.03, 0.03), [0.02, 0.02]),
                    (v(-0.2, 0.1, 0.03), [0.045, 0.016]),
                    (v(-0.2, h, 0.04), [0.02, 0.012]),
                ],
            );
            on.cuboid(v(0.01, h - 0.022, 0.), v(0.2, 0.044, 0.12), Quat::IDENTITY);
        }
        Mount::Drum => limb(
            &mut on,
            9,
            &[
                (v(-0.14, h / 2., 0.), [0.05, 0.05]),
                (v(-0.02, h / 2., 0.), [0.085, 0.085]),
                (v(0.14, h / 2., 0.), [0.055, 0.055]),
            ],
        ),
        Mount::Jars => {
            for i in 0..5 {
                let x = (i as f32 - 2.) * 0.068;
                limb(
                    &mut on,
                    6,
                    &[
                        (v(x, 0., 0.02), [0.018, 0.018]),
                        (v(x, 0.06, 0.02), [0.034, 0.034]),
                        (v(x, 0.12, 0.02), [0.014, 0.014]),
                        (v(x, h, 0.02), [0.026, 0.026]),
                    ],
                );
            }
        }
        Mount::Cot => {
            on.cuboid(v(0., h - 0.022, 0.), v(0.34, 0.044, 0.17), Quat::IDENTITY);
            for x in [-0.145, -0.05, 0.05, 0.145] {
                limb(
                    &mut on,
                    5,
                    &[
                        (v(x, 0., 0.06), [0.018, 0.018]),
                        (v(x, 0.06, 0.06), [0.012, 0.012]),
                        (v(x, h - 0.04, 0.06), [0.02, 0.02]),
                    ],
                );
            }
        }
    }
    b.append_shifted(&on, Vec3::Y * plinth);
}

/// The figure's triangles as they show from in front, her back being part of the slab: on her
/// mount, [`MOUNT_M`] up.
pub fn carve(c: &Carved) -> Builder {
    let mut whole = Chisel::new(c.lean);
    let mut she = Chisel::new(c.lean);
    body(&mut she, c);
    if c.pose == Pose::Seat {
        // Her mount bears her cushion, so it is bigger, and her foot hangs down before it.
        let mut under = Chisel::new(c.lean);
        mount(&mut under, c.mount);
        whole.append_with(&under, |p| p * v(1.35, 1.5, 0.9));
        whole.append_shifted(&she, Vec3::Y * (1.5 * MOUNT_M - 0.215));
    } else {
        mount(&mut whole, c.mount);
        whole.append_shifted(&she, Vec3::Y * MOUNT_M);
    }
    whole.facing(Vec3::Z, if c.lean { 0. } else { -0.35 })
}

/// Where a figure stands: her feet, the way she faces and her height with her mount.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub feet: Vec3,
    pub toward: Vec2,
    pub tall: f32,
}

impl Stand {
    /// A point of her own space in the model's.
    pub fn place(&self, p: Vec3) -> Vec3 {
        let k = self.tall / (1. + MOUNT_M);
        let across = Vec2::new(self.toward.y, -self.toward.x);
        let flat = (across * p.x + self.toward * p.z) * k;
        self.feet + Vec3::new(flat.x, p.y * k, flat.y)
    }

    /// Sets her there: carved close up, a block of her stone from further off.
    pub fn set(&self, s: &mut Site, stone: Colour, c: &Carved) {
        if s.full() {
            let carving = carve(c);
            s.m.smooth_part(stone)
                .append_with(&carving, |p| self.place(p));
        } else if s.near() {
            let part = s.m.part(stone);
            let mut slab = Builder::default();
            slab.add(
                &[
                    v(-0.13, 0., 0.04),
                    v(0.13, 0., 0.04),
                    v(0.08, 1.15, 0.04),
                    v(-0.08, 1.15, 0.04),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
            part.append_with(&slab, |p| self.place(p));
        }
        let mid = self.place(v(0., 0.6, 0.));
        s.m.colliders.push(crate::models::Collider {
            yaw: self.toward.x.atan2(self.toward.y),
            centre: mid,
            half: Vec3::new(0.16, 0.6, 0.07) * self.tall / (1. + MOUNT_M),
        });
    }
}

/// The wrap of red cloth and the marigolds that a worshipped figure wears.
pub fn clothe(s: &mut Site, at: &Stand, cloth: Colour, flowers: Colour) {
    if !s.full() {
        return;
    }
    let mut drape = Chisel::default();
    limb(
        &mut drape,
        9,
        &[
            (v(0., 0.22, 0.02), [0.17, 0.11]),
            (v(0., 0.5, 0.02), [0.125, 0.1]),
            (v(0., 0.72, 0.02), [0.11, 0.095]),
            (v(0., 0.96, 0.02), [0.12, 0.085]),
            (v(0., 1.0, 0.02), [0.04, 0.04]),
        ],
    );
    s.m.smooth_part(cloth).append_with(&drape, |p| at.place(p));
    let mut chain = Chisel::default();
    let points: Vec<_> = (0..=8)
        .map(|i| {
            let t = i as f32 / 4. - 1.;
            (v(0.085 * t, 0.66 + 0.3 * t * t, 0.13), [0.017, 0.017])
        })
        .collect();
    limb(&mut chain, 5, &points);
    s.m.smooth_part(flowers)
        .append_with(&chain, |p| at.place(p));
}

/// A standing bull seen from the side, its head to -X.
pub fn bull() -> Builder {
    let mut b = Chisel::default();
    beast(&mut b, 0.17, 0.015, 0.014, true);
    b.b
}
