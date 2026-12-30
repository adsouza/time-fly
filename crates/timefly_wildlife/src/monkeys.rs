//! The models of the monkeys that swing through the forests ([`timefly_core::fauna::monkeys`]):
//! long arms and legs that bend at the elbow and the knee, a head that turns, and a tail of six
//! pieces for those with one. Each part is one mesh in metres with its colours in the vertices and
//! its joint at the origin; [`placed`] puts them where a [`Pose`] has them.
//!
//! The colours are each kind's own (Primate Info Net's and Animal Diversity Web's descriptions,
//! listed in `data/ecology/README.md`), and the lengths of the limbs rounded from the same.

pub mod boughs;
pub mod route;

use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use bevy_transform::components::Transform;
use timefly_core::fauna::monkeys::Monkey;
use timefly_geom::{Builder, loft, oval, shaded_mesh_in, taper, tube};

use route::{Build, Pose, TAIL};

type Rgb = [u8; 3];

/// Which look a monkey has: a white-handed gibbon is buff or black, whatever its sex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Coat {
    pub kind: Monkey,
    pub dark: bool,
}

impl Coat {
    /// The coat of one of `kind` whose own number (0 to 1) is `own`.
    pub fn of(kind: Monkey, own: f32) -> Self {
        Self {
            kind,
            dark: kind == Monkey::LarGibbon && own < 0.5,
        }
    }

    pub fn all() -> impl Iterator<Item = Self> {
        let usual = Monkey::ALL.map(|kind| Self { kind, dark: false });
        let dark = Self {
            kind: Monkey::LarGibbon,
            dark: true,
        };
        usual.into_iter().chain([dark])
    }
}

/// How a kind is made: its lengths are shares of its head and body.
struct Shape {
    /// The upper arm, and the lower with the hand.
    arm: [f32; 2],
    /// The thigh and the shank.
    leg: [f32; 2],
    tail: f32,
    /// How stout its body is.
    stout: f32,
    grasps: bool,
}

struct Paint {
    back: Rgb,
    belly: Rgb,
    upper_arm: Rgb,
    fore_arm: Rgb,
    hand: Rgb,
    thigh: Rgb,
    shank: Rgb,
    foot: Rgb,
    tail: Rgb,
    crown: Rgb,
    face: Rgb,
    /// The fur round the face.
    ruff: Rgb,
}

impl Paint {
    /// One fur all over, with bare hands, feet and face.
    fn plain(fur: Rgb, bare: Rgb) -> Self {
        Self {
            back: fur,
            belly: fur,
            upper_arm: fur,
            fore_arm: fur,
            hand: bare,
            thigh: fur,
            shank: fur,
            foot: bare,
            tail: fur,
            crown: fur,
            face: bare,
            ruff: fur,
        }
    }
}

const BLACK: Rgb = [38, 34, 34];
const WHITE: Rgb = [236, 232, 222];
const DARK: Rgb = [20, 16, 15];
const GLINT: Rgb = [240, 240, 236];

fn shape(kind: Monkey) -> Shape {
    let usual = Shape {
        arm: [0.40, 0.52],
        leg: [0.36, 0.38],
        tail: 1.35,
        stout: 1.0,
        grasps: false,
    };
    match kind {
        Monkey::Spider | Monkey::BlackSpider => Shape {
            arm: [0.50, 0.68],
            leg: [0.42, 0.44],
            tail: 1.65,
            stout: 0.95,
            grasps: true,
        },
        Monkey::LarGibbon => Shape {
            arm: [0.56, 0.82],
            leg: [0.38, 0.38],
            tail: 0.0,
            stout: 0.95,
            grasps: false,
        },
        Monkey::Guereza => Shape {
            tail: 1.25,
            stout: 1.12,
            ..usual
        },
        Monkey::Douc => Shape { tail: 1.1, ..usual },
        Monkey::HanumanLangur => Shape {
            tail: 1.5,
            stout: 0.92,
            ..usual
        },
    }
}

fn paint(coat: Coat) -> Paint {
    match coat.kind {
        Monkey::Spider => Paint {
            belly: [198, 152, 104],
            hand: BLACK,
            foot: BLACK,
            fore_arm: [86, 58, 42],
            crown: [70, 48, 38],
            face: [176, 134, 112],
            ..Paint::plain([146, 88, 52], BLACK)
        },
        Monkey::BlackSpider => Paint {
            face: [204, 118, 104],
            ..Paint::plain(BLACK, [28, 24, 24])
        },
        Monkey::Guereza => Paint {
            ruff: WHITE,
            face: [74, 70, 72],
            tail: WHITE,
            ..Paint::plain(BLACK, [28, 25, 26])
        },
        Monkey::Douc => Paint {
            back: [138, 136, 134],
            belly: [168, 164, 158],
            upper_arm: [138, 136, 134],
            fore_arm: WHITE,
            hand: BLACK,
            thigh: BLACK,
            shank: [146, 48, 34],
            foot: BLACK,
            tail: WHITE,
            crown: [96, 92, 92],
            face: [226, 168, 104],
            ruff: WHITE,
        },
        Monkey::HanumanLangur => Paint {
            belly: [226, 214, 186],
            ruff: [232, 224, 202],
            crown: [222, 212, 188],
            ..Paint::plain([186, 172, 144], BLACK)
        },
        Monkey::LarGibbon => {
            let fur = if coat.dark {
                [50, 42, 38]
            } else {
                [212, 180, 128]
            };
            Paint {
                hand: WHITE,
                foot: WHITE,
                ruff: WHITE,
                face: BLACK,
                ..Paint::plain(fur, WHITE)
            }
        }
    }
}

/// How large the parts of `kind` are that a [`route::Troop`] goes by.
pub fn build(kind: Monkey) -> Build {
    let (made, long) = (shape(kind), kind.body_m());
    Build {
        arm_m: made.arm.iter().sum::<f32>() * long,
        broad_m: 2.0 * SHOULDER * made.stout * long,
        back_m: BACK * long,
        tail_m: made.tail * long,
        grasps: made.grasps,
    }
}

/// From the shoulders to the hips, and to the neck, of the head and body.
const BACK: f32 = 0.6;
const NECK: Vec3 = Vec3::new(0.045, 0.085, 0.0);
/// How far each shoulder is from the middle, for a body of the usual stoutness.
const SHOULDER: f32 = 0.155;
/// Where the hips are, of the head and body.
const HIP: Vec3 = Vec3::new(0.02, -0.57, 0.09);

/// The parts of a monkey in `coat`, in the order [`placed`] gives their places: the body, the
/// head, the upper and lower arm and the thigh and shank of the left and then the right side, and
/// the tail from its root.
pub fn parts(coat: Coat) -> Vec<Mesh> {
    let (made, paint) = (shape(coat.kind), paint(coat));
    let long = coat.kind.body_m();
    let mut all = vec![body(coat.kind, &made, &paint), head(coat.kind, &paint)];
    for side in [-1.0, 1.0] {
        all.push(limb(made.arm[0], [0.062, 0.044], paint.upper_arm));
        all.push(fore_arm(made.arm[1], &paint));
        all.push(limb(made.leg[0], [0.092, 0.056], paint.thigh));
        all.push(shank(made.leg[1], side, &paint));
    }
    if made.tail > 0.0 {
        all.extend((0..TAIL).map(|k| tail(coat.kind, k, made.tail / TAIL as f32, paint.tail)));
    }
    all.into_iter()
        .map(|mesh| mesh.scaled_by(Vec3::splat(long)))
        .collect()
}

fn mesh(layers: &[(Builder, Rgb)], low: f32) -> Mesh {
    let up: Vec<(Builder, Rgb)> = layers
        .iter()
        .map(|(b, colour)| {
            let mut moved = Builder::default();
            moved.append_with(b, |p| p + Vec3::Y * low);
            (moved, *colour)
        })
        .collect();
    shaded_mesh_in(&up, 0.8).translated_by(Vec3::NEG_Y * low)
}

/// A smooth round-ended part that hangs down: at each depth under the origin how far ahead its
/// middle is and how thick it is there, `wide` as broad sideways as it is deep.
fn hung(b: &mut Builder, points: &[[f32; 3]], wide: f32) {
    let end = |[down, fore, r]: [f32; 3], sign: f32, (on, thin): (f32, f32)| {
        [down + sign * on * r, fore, thin * r, wide * thin * r]
    };
    const ROUND: [(f32, f32); 3] = [(0.45, 0.89), (0.8, 0.6), (0.97, 0.24)];
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut sections: Vec<[f32; 4]> = ROUND.iter().rev().map(|c| end(first, -1.0, *c)).collect();
    sections.extend(
        points
            .iter()
            .map(|[down, fore, r]| [*down, *fore, *r, wide * r]),
    );
    sections.extend(ROUND.map(|c| end(last, 1.0, c)));
    let long = sections[sections.len() - 1][0] - sections[0][0];
    let mut along = Builder::default();
    loft(&mut along, &sections, (long / 9.0).max(0.012), 12);
    b.append_with(&along, |p| Vec3::new(p.y, -p.x, p.z));
}

fn body(kind: Monkey, made: &Shape, paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut back, mut belly) = (part(), part());
    let k = made.stout;
    hung(
        &mut back,
        &[
            [-0.055, 0.02, 0.066],
            [0.0, 0.005, 0.108 * k],
            [0.12, -0.005, 0.124 * k],
            [0.30, -0.008, 0.106 * k],
            [0.46, -0.008, 0.104 * k],
            [0.56, -0.012, 0.088 * k],
        ],
        1.22,
    );
    hung(
        &mut belly,
        &[
            [0.03, 0.045, 0.058 * k],
            [0.14, 0.052, 0.080 * k],
            [0.30, 0.044, 0.072 * k],
            [0.47, 0.036, 0.066 * k],
        ],
        1.2,
    );
    let mut layers = vec![(back, paint.back), (belly, paint.belly)];
    if kind == Monkey::Guereza {
        // The white mantle hangs from the shoulders down the flanks and meets over the rump.
        let mut mantle = part();
        const LOCKS: usize = 34;
        for i in 0..LOCKS {
            let u = i as f32 / (LOCKS - 1) as f32 * 2.0 - 1.0;
            // Down one side, across the back's end, and up the other.
            let down = 1.0 - u.abs().powf(2.2);
            let root = Vec3::new(
                -0.05 - 0.075 * (1.0 - u.abs()),
                -0.02 - 0.47 * down,
                0.135 * u.signum() * (u.abs() * 1.6).min(1.0),
            );
            let out = Vec3::new(-0.35 - 0.4 * (1.0 - u.abs()), -1.0, 0.75 * u);
            let tip = root + out.normalize() * 0.2;
            taper(&mut mantle, root, tip, 0.042, 0.012);
        }
        layers.push((mantle, WHITE));
    }
    mesh(&layers, 0.7)
}

fn head(kind: Monkey, paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut crown, mut ruff, mut face) = (part(), part(), part());
    let (mut eyes, mut glints, mut ears) = (part(), part(), part());
    let r = if kind == Monkey::LarGibbon {
        0.104
    } else {
        0.108
    };
    let middle = Vec3::new(0.025, 0.075, 0.0);
    oval(&mut crown, middle, Vec3::new(1.05 * r, r, 0.92 * r));
    // Fur frames the face: a white ring, a beard, or whiskers.
    let front = middle + Vec3::new(0.052, -0.012, 0.0);
    oval(&mut ruff, front, Vec3::new(0.056, 0.092, 0.090));
    let whiskers = match kind {
        Monkey::Douc | Monkey::Guereza => 0.056,
        Monkey::HanumanLangur => 0.04,
        _ => 0.0,
    };
    if whiskers > 0.0 {
        for i in 0..19 {
            let turn = (i as f32 / 18.0 - 0.5) * 3.6;
            let out = Vec3::new(-0.25, -turn.cos(), turn.sin()).normalize();
            let root = front + out * 0.062;
            taper(&mut ruff, root, root + out * whiskers, 0.028, 0.012);
        }
    }
    oval(
        &mut face,
        front + Vec3::X * 0.026,
        Vec3::new(0.042, 0.066, 0.064),
    );
    let muzzle = front + Vec3::new(0.056, -0.032, 0.0);
    oval(&mut face, muzzle, Vec3::new(0.038, 0.030, 0.034));
    let mut mouth = part();
    for side in [-1.0f32, 1.0] {
        let eye = front + Vec3::new(0.060, 0.016, 0.026 * side);
        oval(&mut eyes, eye, Vec3::new(0.011, 0.0125, 0.0125));
        oval(
            &mut glints,
            eye + Vec3::new(0.0095, 0.005, 0.003 * side),
            Vec3::splat(0.0034),
        );
        let ear = middle + Vec3::new(0.0, 0.0, 0.095 * side);
        oval(&mut ears, ear, Vec3::new(0.024, 0.030, 0.012));
        let nostril = muzzle + Vec3::new(0.034, 0.010, 0.007 * side);
        oval(&mut eyes, nostril, Vec3::splat(0.0042));
        // A thin smile.
        let lip = muzzle + Vec3::new(0.031, -0.011, 0.0);
        taper(
            &mut mouth,
            lip,
            lip + Vec3::new(-0.012, 0.004, 0.020 * side),
            0.0032,
            0.002,
        );
    }
    let eyes_in = if paint.face == BLACK || paint.face[0] < 90 {
        [92, 54, 26]
    } else {
        DARK
    };
    mesh(
        &[
            (crown, paint.crown),
            (ruff, paint.ruff),
            (face, paint.face),
            (ears, paint.face),
            (eyes, eyes_in),
            (glints, GLINT),
            (mouth, DARK),
        ],
        0.65,
    )
}

/// A limb's upper part, hanging down.
fn limb(long: f32, [thick, thin]: [f32; 2], fur: Rgb) -> Mesh {
    let mut skin = Builder::default();
    let points = [
        [0.0, 0.0, thick],
        [0.4 * long, 0.0, 0.94 * thick],
        [long, 0.0, thin],
    ];
    hung(&mut skin, &points, 1.0);
    mesh(&[(skin, fur)], 0.5)
}

/// A lower arm with a hand hooked over what it holds at its end.
fn fore_arm(long: f32, paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut skin, mut hand) = (part(), part());
    let wrist = 0.74 * long;
    let points = [
        [0.0, 0.0, 0.045],
        [0.35 * long, 0.0, 0.044],
        [wrist, 0.0, 0.026],
    ];
    hung(&mut skin, &points, 1.0);
    let palm = Vec3::new(-0.012, -0.5 * (wrist + long), 0.0);
    oval(
        &mut hand,
        palm,
        Vec3::new(0.018, 0.5 * (long - wrist) + 0.02, 0.032),
    );
    for k in 0..4 {
        let z = 0.016 * (k as f32 - 1.5);
        let knuckle = Vec3::new(-0.018, -long + 0.01, z);
        let over = Vec3::new(0.014, -long - 0.042, z);
        let tip = Vec3::new(0.046, -long + 0.004, z);
        taper(&mut hand, knuckle, over, 0.012, 0.011);
        taper(&mut hand, over, tip, 0.011, 0.008);
    }
    mesh(&[(skin, paint.fore_arm), (hand, paint.hand)], 0.5)
}

/// A shank with its foot, whose toe lies apart like a thumb.
fn shank(long: f32, side: f32, paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut skin, mut foot) = (part(), part());
    let ankle = 0.94 * long;
    let points = [
        [0.0, 0.0, 0.056],
        [0.35 * long, -0.008, 0.052],
        [ankle, 0.0, 0.028],
    ];
    hung(&mut skin, &points, 1.0);
    let sole = Vec3::NEG_Y * long;
    tube(
        &mut foot,
        &[
            (sole + Vec3::new(-0.02, 0.012, 0.0), 0.026),
            (sole + Vec3::new(0.06, 0.004, 0.0), 0.025),
            (sole + Vec3::new(0.135, -0.018, 0.0), 0.015),
        ],
        1.35,
    );
    let toe = sole + Vec3::new(0.03, 0.0, -0.025 * side);
    taper(
        &mut foot,
        toe,
        toe + Vec3::new(0.05, -0.02, -0.04 * side),
        0.014,
        0.008,
    );
    mesh(&[(skin, paint.shank), (foot, paint.foot)], 0.5)
}

/// The `k`th piece of the tail, hanging down.
fn tail(kind: Monkey, k: usize, long: f32, fur: Rgb) -> Mesh {
    let mut skin = Builder::default();
    let thick = |k: usize| {
        let far = k as f32 / TAIL as f32;
        match kind {
            // A white brush at the end.
            Monkey::Guereza => 0.024 + 0.05 * ((far - 0.45) / 0.35).clamp(0.0, 1.0),
            Monkey::Spider | Monkey::BlackSpider => 0.040 - 0.018 * far,
            _ => 0.028 - 0.012 * far,
        }
    };
    hung(
        &mut skin,
        &[[0.0, 0.0, thick(k)], [long, 0.0, thick(k + 1)]],
        1.0,
    );
    let black_root = kind == Monkey::Guereza && k < 2;
    mesh(&[(skin, if black_root { BLACK } else { fur })], 0.5)
}

/// Turns and moves a part that hangs down from the origin so it reaches from `from` toward `to`,
/// its front as near `fore` as may be.
fn hangs(from: Vec3, to: Vec3, fore: Vec3) -> Transform {
    let up = (from - to).normalize_or(Vec3::Y);
    let front = (fore - up * fore.dot(up)).normalize_or(up.any_orthonormal_vector());
    let turn = Quat::from_mat3(&Mat3::from_cols(front, up, front.cross(up)));
    Transform::from_translation(from).with_rotation(turn)
}

/// The elbow of an arm from `shoulder` to `hand` that bends toward `pole`.
fn elbow(shoulder: Vec3, hand: Vec3, [upper, lower]: [f32; 2], pole: Vec3) -> Vec3 {
    let to = hand - shoulder;
    let far = to.length().clamp(0.05, 0.9995 * (upper + lower));
    let along = to.normalize_or(Vec3::Y);
    let on = (upper * upper - lower * lower + far * far) / (2.0 * far);
    let off = (upper * upper - on * on).max(0.0).sqrt();
    let aside = (pole - along * pole.dot(along)).normalize_or(along.any_orthonormal_vector());
    shoulder + along * on + aside * off
}

/// Where each of the [`parts`] of a monkey of `kind` is as `pose` has it; `looks` turns the head
/// further.
pub fn placed(kind: Monkey, pose: &Pose, looks: Quat) -> Vec<Transform> {
    let (made, long) = (shape(kind), kind.body_m());
    let body = Transform::from_translation(pose.at).with_rotation(pose.turn);
    let on = |p: Vec3| body.transform_point(p * long);
    let [left, up] = pose.head;
    let nod = Quat::from_rotation_y(left) * Quat::from_rotation_z(up);
    let head = Transform::from_translation(on(NECK)).with_rotation(pose.turn * looks * nod);
    let mut all = vec![body, head];
    let arm = made.arm.map(|m| m * long);
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let shoulder = on(Vec3::new(0.0, 0.0, SHOULDER * made.stout * side));
        let hand = pose.hands[k];
        let pole = pose.turn * Vec3::new(-0.2, -0.6, 0.8 * side);
        let bend = elbow(shoulder, hand, arm, pole);
        let fore = pose.turn * Vec3::X;
        all.push(hangs(shoulder, bend, fore));
        all.push(hangs(bend, hand, fore));
        let [swing, knee] = pose.legs[k];
        let out = Quat::from_rotation_x(-0.22 * side);
        let turned = |a: f32| pose.turn * out * Quat::from_rotation_z(a);
        let hip = on(HIP * Vec3::new(1.0, 1.0, side));
        let thigh = Transform::from_translation(hip).with_rotation(turned(swing));
        let joint = thigh.transform_point(Vec3::NEG_Y * made.leg[0] * long);
        all.push(thigh);
        all.push(Transform::from_translation(joint).with_rotation(turned(swing - knee)));
    }
    if made.tail > 0.0 {
        let piece = made.tail * long / TAIL as f32;
        all.extend(pose.tail.windows(2).map(|ends| {
            let stretch = ends[0].distance(ends[1]) / piece;
            hangs(ends[0], ends[1], pose.turn * Vec3::Z).with_scale(Vec3::new(1.0, stretch, 1.0))
        }));
    }
    all
}

/// Where the [`parts`] are on a monkey in `coat` as it swings under a hand, `Reaching` for the next
/// branch in a leap or `Resting`, for a sheet of models.
pub fn shown(coat: Coat, how: &str) -> Vec<Transform> {
    let build = build(coat.kind);
    let trees = [0.0, 9.0, 18.0].map(|x| boughs::Trunk {
        at: Vec3::X * x,
        radius: 0.25,
        lean: Vec3::ZERO,
    });
    let way = boughs::Way::new(trees.to_vec(), build.arm_m, 1);
    let Some(troop) = way.and_then(|way| route::Troop::new(way, build, 1)) else {
        return Vec::new();
    };
    let [under, leaps] = troop.leaps_s();
    let t = match how {
        "Reaching" => leaps,
        "Resting" => troop.round_s() - 2.0,
        _ => under,
    };
    let mut pose = troop.pose(0, t);
    let to = pose.at;
    pose.at -= to;
    for point in pose.hands.iter_mut().chain(&mut pose.tail) {
        *point -= to;
    }
    placed(coat.kind, &pose, Quat::IDENTITY)
}

/// The branches of `way`, with their twigs and leaves, in the troop's frame.
pub fn branches(way: &boughs::Way) -> Mesh {
    let [mut wood, mut near, mut foot, mut dark, mut light] = [(); 5].map(|()| Builder::default());
    for bough in &way.boughs {
        for (k, ends) in bough.points.windows(2).enumerate() {
            let ([a, b], [ra, rb]) = ([ends[0].0, ends[1].0], [ends[0].1, ends[1].1]);
            // A little into the next piece, so that a bend has no gap.
            taper(
                match k {
                    0..3 => &mut foot,
                    3..6 => &mut near,
                    _ => &mut wood,
                },
                a,
                b + (b - a) * (0.4 * rb / a.distance(b).max(1e-3)),
                ra,
                rb,
            );
        }
        let own = |k: u32, salt: u32| boughs::dice(bough.seed ^ (k << 8), 40 + salt);
        let (tip, _) = bough.at(1.0);
        let on = (tip - bough.at(0.9).0).normalize_or(Vec3::X);
        // Twigs near its end, clear of the hands, and one that goes on from its tip.
        const TWIGS: u32 = 5;
        for k in 0..=TWIGS {
            let u = if k == TWIGS {
                1.0
            } else {
                [0.5, 0.62, 0.86, 0.91, 0.96][k as usize]
            };
            let (from, thick) = bough.at(u);
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let across = on.cross(Vec3::Y).normalize_or(Vec3::Z) * side;
            let way = if k == TWIGS {
                on
            } else {
                on * 0.5 + across * (0.5 + 0.4 * own(k, 1)) + Vec3::Y * (0.35 + 0.4 * own(k, 2))
            };
            let way = way.normalize_or(Vec3::Y);
            let long = 0.35 + 0.4 * own(k, 3);
            let end = from + way * long;
            taper(&mut wood, from, end, 0.55 * thick, 0.004);
            const LEAVES: u32 = 11;
            for j in 0..LEAVES {
                let salt = 10 + 5 * j;
                let at = from.lerp(end, 0.25 + 0.75 * (j + 1) as f32 / LEAVES as f32);
                let round = std::f32::consts::TAU * (0.38 * j as f32 + own(k, salt));
                let off = way.any_orthonormal_vector();
                let off = Quat::from_axis_angle(way, round) * off;
                let out = (off + way * 0.6 - Vec3::Y * 0.25 * own(k, salt + 1)).normalize();
                let leaves = if own(k, salt + 2) < 0.6 {
                    &mut dark
                } else {
                    &mut light
                };
                leaf(leaves, at, out, 0.13 + 0.09 * own(k, salt + 3));
            }
        }
    }
    let low = (way.boughs.iter())
        .flat_map(|bough| bough.points.iter().map(|p| p.0.y))
        .fold(f32::MAX, f32::min);
    let layers = [
        (wood, [106, 82, 60]),
        // As dark as the bark it grows out of.
        (foot, [84, 62, 44]),
        (near, [95, 72, 52]),
        (dark, [58, 98, 40]),
        (light, [96, 138, 56]),
    ];
    // The shade is by the height over nought.
    let up: Vec<(Builder, Rgb)> = layers
        .iter()
        .map(|(b, colour)| {
            let mut moved = Builder::default();
            moved.append_with(b, |p| p + Vec3::Y * (1.0 - low));
            (moved, *colour)
        })
        .collect();
    shaded_mesh_in(&up, 1.0).translated_by(Vec3::Y * (low - 1.0))
}

/// A leaf `long` m long that grows from `at` the way `out`, folded along its middle, both faces.
fn leaf(to: &mut Builder, at: Vec3, out: Vec3, long: f32) {
    let wide = out.cross(Vec3::Y).normalize_or(Vec3::X) * 0.24 * long;
    let (mid, tip) = (
        at + out * 0.45 * long,
        at + out * long - Vec3::Y * 0.12 * long,
    );
    let up = Vec3::Y * 0.05 * long;
    for side in [1.0, -1.0] {
        let edge = mid + wide * side + up;
        to.add(&[at, edge, tip], &[[0, 1, 2]]);
        to.add(&[at, edge, tip], &[[0, 2, 1]]);
    }
}

#[cfg(test)]
mod tests {
    use bevy_mesh::VertexAttributeValues;

    use super::boughs::{Trunk, Way};
    use super::route::Troop;
    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no points");
        };
        points.iter().copied().map(Vec3::from).collect()
    }

    fn troop(kind: Monkey) -> Troop {
        let tree = |x: f32, z: f32| Trunk {
            at: Vec3::new(x, 8.0, z),
            radius: 0.3,
            lean: Vec3::ZERO,
        };
        let trees = vec![tree(0.0, 0.0), tree(9.0, 0.5), tree(18.0, 4.0)];
        let build = build(kind);
        Troop::new(Way::new(trees, build.arm_m, 5).unwrap(), build, 3).unwrap()
    }

    #[test]
    fn every_kind_holds_the_branches_by_its_hands_as_it_swings() {
        for coat in Coat::all() {
            let (troop, parts) = (troop(coat.kind), parts(coat));
            let made = shape(coat.kind);
            let long = coat.kind.body_m();
            for k in 0..400 {
                let pose = troop.pose(1, 0.11 * k as f32);
                let places = placed(coat.kind, &pose, Quat::IDENTITY);
                assert_eq!(places.len(), parts.len());
                let grips = [3, 7]
                    .map(|i: usize| places[i].transform_point(Vec3::NEG_Y * made.arm[1] * long));
                let off = [0, 1].map(|h| grips[h].distance(pose.hands[h]));
                for (off, hand) in off.into_iter().zip(pose.hands) {
                    let holds = troop.way.grips.iter().any(|g| g.at.distance(hand) < 1e-3);
                    assert!(!holds || off < 0.05, "{coat:?} at {k}: {off}");
                }
                // Each lower part begins where the upper ends.
                for (upper, lower, long_m) in [(2, 3, made.arm[0]), (4, 5, made.leg[0])] {
                    let end = places[upper].transform_point(Vec3::NEG_Y * long_m * long);
                    assert!(
                        end.distance(places[lower].translation) < 0.02,
                        "{coat:?} {k}"
                    );
                }
            }
        }
    }

    #[test]
    fn they_swing_clear_of_the_trunks() {
        for kind in Monkey::ALL {
            let troop = troop(kind);
            let parts = parts(Coat { kind, dark: false });
            let shapes: Vec<Vec<Vec3>> = parts.iter().map(points).collect();
            let trees = &troop.way.trees;
            let mut near = f32::MAX;
            for k in 0..300 {
                let pose = troop.pose(0, 0.1 * k as f32);
                let places = placed(kind, &pose, Quat::IDENTITY);
                // The body and the head.
                for (shape, place) in shapes.iter().zip(&places).take(2) {
                    for p in shape.iter().step_by(7) {
                        for tree in trees {
                            let off = place.transform_point(*p) - tree.at;
                            near = near.min(off.with_y(0.0).length() - tree.radius);
                        }
                    }
                }
            }
            assert!(near > 0.05, "{kind:?} comes within {near} m of the bark");
        }
    }

    #[test]
    fn a_gibbon_has_no_tail_and_the_others_do() {
        for kind in Monkey::ALL {
            let count = parts(Coat { kind, dark: false }).len();
            let tail = if kind == Monkey::LarGibbon { 0 } else { TAIL };
            assert_eq!(count, 10 + tail, "{kind:?}");
        }
    }

    #[test]
    fn the_branches_mesh_has_leaves_at_every_tree_and_is_small() {
        let troop = troop(Monkey::Spider);
        let points = points(&branches(&troop.way));
        assert!(points.len() < 90_000, "{}", points.len());
        for tree in &troop.way.trees {
            let near = points.iter().filter(|p| p.distance(tree.at) < 4.0);
            assert!(near.count() > 1_000);
        }
    }
}
