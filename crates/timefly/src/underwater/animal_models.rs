//! The small animals under the water ([`Swimmer`]): a body and the limbs that beat about their
//! joints ([`Limb`]), painted in their vertices, `+x` ahead and `+y` up, their middle at the
//! origin, in the material of everything under water ([`super::submerged`]).

use std::f32::consts::{PI, TAU};

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use timefly_core::fauna::swimmers::Swimmer;
use timefly_geom::{Builder, oval, profile, scutes, taper};

use super::comb_jelly::comb_jelly;
use super::electric_eel::electric_eel;
use super::firefly_squid::firefly_squid;
use super::hunters::{hammerhead, swordfish};
use super::manatee::manatee;
use super::manta::{self, manta};
use super::octopus::{self, octopus};
use super::sea_star::{self, sea_star};
use super::seahorse::{self, seahorse};

/// A part that turns about its joint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Limb {
    pub joint: Vec3,
    pub axis: Vec3,
    /// How far either way it turns (radians), about the turn it rests at.
    pub reach: f32,
    pub rest: f32,
    /// How far behind the first limb it beats (radians).
    pub lag: f32,
}

impl Limb {
    /// The limb's place on the body at `beat` (radians).
    pub fn at(&self, beat: f64) -> Transform {
        let turn = self.rest + self.reach * (beat as f32 - self.lag).sin();
        Transform::from_translation(self.joint)
            .with_rotation(Quat::from_axis_angle(self.axis, turn))
    }
}

/// The body and the limbs of an animal.
pub(super) struct Model {
    pub body: Mesh,
    pub limbs: Vec<(Mesh, Limb)>,
}

/// How many colourings `kind` comes in.
pub(super) fn coats(kind: Swimmer) -> usize {
    match kind {
        Swimmer::ReefFish => 5,
        Swimmer::Tetra | Swimmer::Ammonite | Swimmer::Jellyfish => 3,
        Swimmer::Crab => 2,
        Swimmer::Seahorse => seahorse::COATS,
        Swimmer::SeaStar => sea_star::COATS,
        Swimmer::MantaRay => manta::COATS,
        Swimmer::Octopus => octopus::COATS,
        _ => 1,
    }
}

/// The scales of a fish.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Scales {
    /// How many there are along its whole length.
    pub along: f32,
    /// How much they shimmer, 0 to 1.
    pub shimmer: f32,
}

/// The scales of `kind`, if it is a fish that has them.
pub(super) fn scales(kind: Swimmer) -> Option<Scales> {
    let (along, shimmer) = match kind {
        Swimmer::Fry => (30.0, 0.85),
        Swimmer::Tetra => (32.0, 0.85),
        Swimmer::Perch => (56.0, 0.45),
        Swimmer::Carp => (32.0, 0.5),
        Swimmer::Trout => (90.0, 0.5),
        Swimmer::ReefFish => (38.0, 0.55),
        Swimmer::Bream => (46.0, 0.8),
        Swimmer::Ganoid => (40.0, 0.75),
        Swimmer::LobeFin => (36.0, 0.3),
        Swimmer::Placoderm
        | Swimmer::Jellyfish
        | Swimmer::Ammonite
        | Swimmer::Trilobite
        | Swimmer::SeaTurtle
        | Swimmer::PondTurtle
        | Swimmer::Crab
        | Swimmer::Penguin
        | Swimmer::Seahorse
        | Swimmer::ElectricEel
        | Swimmer::SeaStar
        | Swimmer::MantaRay
        | Swimmer::Octopus
        | Swimmer::Manatee
        | Swimmer::Swordfish
        | Swimmer::Hammerhead
        | Swimmer::CombJelly
        | Swimmer::FireflySquid => return None,
    };
    Some(Scales { along, shimmer })
}

/// How much of its scales' shimmer a fish's fins have, which have no scales.
const FIN_SHIMMER: f32 = 0.4;

/// `mesh` with `share` of its fish's shimmer: `submerged.wesl` reads it from how far the colours'
/// alpha is over 1.
fn scaly(mut mesh: Mesh, share: f32) -> Mesh {
    if let Some(VertexAttributeValues::Float32x4(colours)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for colour in colours {
            colour[3] = 1.0 + share;
        }
    }
    mesh
}

const SILVER: Vec3 = Vec3::new(0.50, 0.54, 0.56);
const CREAM: Vec3 = Vec3::new(0.62, 0.58, 0.46);
const BLACK: Vec3 = Vec3::new(0.012, 0.013, 0.016);
const WHITE: Vec3 = Vec3::new(0.80, 0.80, 0.77);

/// `b` smoothly shaded, painted by each corner's place and the way it faces.
pub(super) fn painted(b: &Builder, paint: impl Fn(Vec3, Vec3) -> Vec3) -> Mesh {
    let mut mesh = b.smooth_mesh();
    let read = |a| match mesh.attribute(a) {
        Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => Vec::new(),
    };
    let (points, normals) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
    let colours: Vec<[f32; 4]> = points
        .iter()
        .zip(&normals)
        .map(|(p, n)| paint(Vec3::from(*p), Vec3::from(*n)).extend(1.0).to_array())
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_1);
    mesh
}

/// Dark above, pale below, as nearly everything that swims is.
pub(super) fn shaded(back: Vec3, belly: Vec3, n: Vec3) -> Vec3 {
    let t = ((0.35 - n.y) / 0.9).clamp(0.0, 1.0);
    back.lerp(belly, t * t * (3.0 - 2.0 * t))
}

/// A thin fin over the outline `points` (its root first), a little thick at its root.
pub(super) fn fin(b: &mut Builder, points: &[Vec3], thick: Vec3) {
    let middle = points.iter().copied().sum::<Vec3>() / points.len() as f32;
    let n = points.len();
    let mut all = points.to_vec();
    all.extend([middle + thick, middle - thick]);
    let mut tris = Vec::new();
    for k in 0..n {
        let j = (k + 1) % n;
        tris.extend([[k, j, n], [j, k, n + 1]]);
    }
    b.add(&all, &tris);
}

/// An eye of radius `r` lying on the skin at `at`, which faces `out`: a low dome with a black pupil
/// in a ring of the colour `iris`, dark at its rim.
pub(super) fn eye(at: Vec3, out: Vec3, r: f32, iris: Vec3) -> Mesh {
    // How far out each ring is and how high it stands, in radii. The last goes under the skin.
    const RINGS: [[f32; 2]; 5] = [
        [0.60, 0.19],
        [0.68, 0.16],
        [0.88, 0.07],
        [1.0, 0.0],
        [1.0, -0.6],
    ];
    const SIDES: usize = 14;
    let u = out.any_orthonormal_vector();
    let v = out.cross(u);
    let corner = |[far, high]: [f32; 2], k: usize| {
        let (s, c) = (TAU * k as f32 / SIDES as f32).sin_cos();
        at + r * (far * (u * c + v * s) + high * out)
    };
    let mut dome = Builder::default();
    for k in 0..SIDES {
        let j = k + 1;
        dome.add(
            &[
                at + r * 0.3 * out,
                corner(RINGS[0], k),
                corner(RINGS[0], j % SIDES),
            ],
            &[[0, 1, 2]],
        );
        for pair in RINGS.windows(2) {
            dome.add(
                &[
                    corner(pair[0], k),
                    corner(pair[1], k),
                    corner(pair[1], j % SIDES),
                    corner(pair[0], j % SIDES),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
    }
    painted(&dome, |p, _| {
        let far = (p - at).reject_from(out).length() / r;
        if far < 0.64 {
            BLACK
        } else if far < 0.94 {
            iris
        } else {
            iris * 0.15
        }
    })
}

/// A fish's build.
struct Fish {
    long: f32,
    /// Its height and breadth over its length.
    high: f32,
    broad: f32,
    /// How far along it is highest (0 the tail, 1 the snout).
    crest: f32,
    /// The height of its tail fin over its body's, and how deeply it forks.
    tail: f32,
    fork: f32,
    /// The height of the fin on its back over its body's.
    back_fin: f32,
    /// The colour of its eyes round the pupil.
    iris: Vec3,
}

/// The shape of `f`, its tail apart when it is `jointed`.
fn fish(f: &Fish, jointed: bool, paint: impl Fn(Vec3, Vec3) -> Vec3) -> Model {
    let half = 0.5 * f.long;
    let (h, w) = (0.5 * f.high * f.long, 0.5 * f.broad * f.long);
    // From where the tail fin starts to the snout.
    let from = -0.62 * half;
    let at = |t: f32| from + (half - from) * t;
    let swell = |t: f32| {
        let t = if t < f.crest {
            0.5 * t / f.crest
        } else {
            0.5 + 0.5 * (t - f.crest) / (1.0 - f.crest)
        };
        (PI * t).sin().powf(0.75)
    };
    // The paint lies on the corners, so the larger fish have enough of them for their bars.
    let slices: u8 = if jointed { 24 } else { 7 };
    let sections: Vec<[f32; 4]> = (0..=slices)
        .map(|k| {
            let t = f32::from(k) / f32::from(slices);
            let s = swell(t);
            [at(t), 0.0, (h * s).max(0.13 * h), (w * s).max(0.10 * w)]
        })
        .collect();
    let mut body = Builder::default();
    profile(&mut body, &sections, 0.0);
    // Fins above, below and at the sides.
    let mut fins = Builder::default();
    let top = |t: f32| Vec3::new(at(t), 0.85 * h * swell(t), 0.0);
    let thin = Vec3::Z * 0.02 * f.long;
    let up = Vec3::Y * f.back_fin * h;
    fin(
        &mut fins,
        &[
            top(0.28),
            top(0.48),
            top(0.68),
            top(0.60) + up,
            top(0.34) + 0.7 * up,
        ],
        thin,
    );
    let low = |t: f32| top(t) * Vec3::new(1.0, -1.0, 1.0);
    fin(
        &mut fins,
        &[
            low(0.42),
            low(0.26),
            low(0.18) - 0.6 * up,
            low(0.36) - 0.7 * up,
        ],
        thin,
    );
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(at(0.66), -0.25 * h, 0.8 * w * side);
        let out = Vec3::new(-0.13 * f.long, -0.05 * f.long, 0.09 * f.long * side);
        fin(
            &mut fins,
            &[
                root,
                root - Vec3::X * 0.05 * f.long,
                root + out,
                root + 0.7 * out + Vec3::Y * 0.03 * f.long,
            ],
            Vec3::Y * 0.004 * f.long,
        );
    }
    // The eyes lie on the skin of the head, a small fish's the larger for it.
    let (head, eye_r) = (0.82f32, (0.018 + 0.03 * f.high) * f.long);
    let size = swell(head);
    let (y, z) = (0.30 * h * size, 0.30f32.acos().sin() * w * size);
    let narrows = (swell(head + 0.03) - swell(head - 0.03)) / (at(head + 0.03) - at(head - 0.03));
    let out = Vec3::new(
        -narrows / size,
        y / (h * size).powi(2),
        z / (w * size).powi(2),
    )
    .normalize();
    let mut tail = Builder::default();
    let (root, tip, reach) = (0.13 * h, f.tail * h, 0.38 * half);
    fin(
        &mut tail,
        &[
            Vec3::new(0.02 * f.long, root, 0.0),
            Vec3::new(-reach, tip, 0.0),
            Vec3::new(-reach * (1.0 - f.fork), 0.0, 0.0),
            Vec3::new(-reach, -tip, 0.0),
            Vec3::new(0.02 * f.long, -root, 0.0),
        ],
        thin,
    );
    let mut body = scaly(painted(&body, |p, n| paint(p / half, n)), 1.0);
    let fins = painted(&fins, |p, n| paint(p / half, n));
    add(&mut body, &scaly(fins, FIN_SHIMMER));
    for side in [-1.0f32, 1.0] {
        let side = Vec3::new(1.0, 1.0, side);
        let on = Vec3::new(at(head), y, z) + 0.1 * eye_r * out;
        add(&mut body, &eye(on * side, out * side, eye_r, f.iris));
    }
    let joint = Vec3::X * from;
    let tail = scaly(
        painted(&tail, |p, n| paint((p + joint) / half, n)),
        FIN_SHIMMER,
    );
    if jointed {
        let limb = Limb {
            joint,
            axis: Vec3::Y,
            reach: 0.42,
            rest: 0.0,
            lag: 0.0,
        };
        return Model {
            body,
            limbs: vec![(tail, limb)],
        };
    }
    add(&mut body, &tail.translated_by(joint));
    Model {
        body,
        limbs: Vec::new(),
    }
}

pub(super) fn add(whole: &mut Mesh, part: &Mesh) {
    whole.merge(part).expect("the parts share their attributes");
}

/// The model of `kind` in its `coat`th colouring.
pub(super) fn model(kind: Swimmer, coat: usize) -> Model {
    let long = kind.long_m();
    let shape = |high, broad, crest| Fish {
        long,
        high,
        broad,
        crest,
        tail: 1.0,
        fork: 0.45,
        back_fin: 0.45,
        iris: SILVER * 0.9,
    };
    match kind {
        Swimmer::Fry => fish(&shape(0.20, 0.11, 0.62), false, |_, n| {
            shaded(Vec3::new(0.10, 0.17, 0.17), SILVER * 1.3, n)
        }),
        Swimmer::Tetra => {
            let stripe = [
                Vec3::new(0.02, 0.45, 0.62),
                Vec3::new(0.60, 0.10, 0.03),
                Vec3::new(0.62, 0.48, 0.05),
            ][coat % 3];
            fish(&shape(0.30, 0.13, 0.60), false, move |p, n| {
                let body = shaded(Vec3::new(0.16, 0.15, 0.09), SILVER, n);
                body.lerp(stripe, bump((p.y - 0.03) / 0.09))
            })
        }
        Swimmer::Perch => fish(
            &Fish {
                back_fin: 0.8,
                iris: Vec3::new(0.55, 0.33, 0.06),
                ..shape(0.33, 0.17, 0.62)
            },
            true,
            |p, n| {
                let body = shaded(Vec3::new(0.13, 0.16, 0.045), CREAM, n);
                let bar =
                    bump(1.7 * ((9.0 * p.x).sin().abs() - 1.0)) * (0.6 + p.y * 4.0).clamp(0.0, 1.0);
                let red = Vec3::new(0.48, 0.10, 0.03);
                let fins = if p.x < -0.66 || p.y < -0.30 { 0.8 } else { 0.0 };
                body.lerp(BLACK * 2.0, 0.85 * bar).lerp(red, fins)
            },
        ),
        Swimmer::Carp => fish(
            &Fish {
                back_fin: 0.55,
                fork: 0.35,
                iris: Vec3::new(0.45, 0.30, 0.10),
                ..shape(0.33, 0.20, 0.64)
            },
            true,
            |_, n| shaded(Vec3::new(0.16, 0.115, 0.04), Vec3::new(0.42, 0.33, 0.14), n),
        ),
        Swimmer::Trout => fish(
            &Fish {
                fork: 0.2,
                iris: Vec3::new(0.50, 0.42, 0.20),
                ..shape(0.22, 0.13, 0.62)
            },
            true,
            |p, n| {
                let body = shaded(Vec3::new(0.12, 0.13, 0.055), CREAM, n);
                let spot = (23.0 * p.x + 4.0 * p.y).sin() * (31.0 * p.y + 2.0).cos();
                let spots = if n.y > -0.3 {
                    smooth(0.62, 0.8, spot)
                } else {
                    0.0
                };
                let pink = Vec3::new(0.44, 0.17, 0.12);
                body.lerp(pink, 0.35 * bump(p.y / 0.06)).lerp(BLACK, spots)
            },
        ),
        Swimmer::ReefFish => reef_fish(coat, long),
        Swimmer::Bream => fish(
            &Fish {
                back_fin: 0.5,
                iris: Vec3::new(0.48, 0.44, 0.28),
                ..shape(0.42, 0.15, 0.64)
            },
            true,
            |p, n| {
                let gold = 0.25 * bump((p.x - 0.72) / 0.12);
                shaded(Vec3::new(0.16, 0.19, 0.19), SILVER * 1.2, n)
                    .lerp(Vec3::new(0.55, 0.42, 0.08), gold)
            },
        ),
        Swimmer::Ganoid => fish(
            &Fish {
                back_fin: 0.35,
                fork: 0.3,
                iris: Vec3::new(0.35, 0.28, 0.12),
                ..shape(0.32, 0.17, 0.58)
            },
            true,
            |_, n| shaded(Vec3::new(0.12, 0.11, 0.075), Vec3::new(0.38, 0.34, 0.22), n),
        ),
        Swimmer::LobeFin => lobe_fin(long),
        Swimmer::Placoderm => placoderm(long),
        Swimmer::Jellyfish => jellyfish(coat, long),
        Swimmer::Ammonite => ammonite(coat, long),
        Swimmer::Trilobite => trilobite(long),
        Swimmer::SeaTurtle | Swimmer::PondTurtle => turtle(kind, long),
        Swimmer::Crab => crab(coat, long),
        Swimmer::Penguin => penguin(long),
        Swimmer::Seahorse => seahorse(coat, long),
        Swimmer::ElectricEel => electric_eel(long),
        Swimmer::SeaStar => sea_star(coat, long),
        Swimmer::MantaRay => manta(coat, long),
        Swimmer::Octopus => octopus(coat, long),
        Swimmer::Manatee => manatee(long),
        Swimmer::Swordfish => swordfish(long),
        Swimmer::Hammerhead => hammerhead(long),
        Swimmer::CombJelly => comb_jelly(long),
        Swimmer::FireflySquid => firefly_squid(long),
    }
}

/// What the last three of each of `sections` are at `t`, on a smooth curve through them: a body's
/// middle's height and its half height and breadth. The first of each is where it stands, from the
/// snout (0) to the tail (1).
pub(super) fn along(sections: &[[f32; 4]], t: f32) -> [f32; 3] {
    let last = sections.len() - 1;
    let k = sections.windows(2).position(|w| t <= w[1][0]);
    let k = k.unwrap_or(last - 1);
    let (a, b) = (sections[k], sections[k + 1]);
    let (before, after) = (sections[k.saturating_sub(1)], sections[(k + 2).min(last)]);
    let wide = b[0] - a[0];
    let f = ((t - a[0]) / wide).clamp(0.0, 1.0);
    let (f2, f3) = (f * f, f * f * f);
    std::array::from_fn(|j| {
        let j = j + 1;
        let into = (b[j] - before[j]) / (b[0] - before[0]) * wide;
        let out = (after[j] - a[j]) / (after[0] - a[0]) * wide;
        (2.0 * f3 - 3.0 * f2 + 1.0) * a[j]
            + (f3 - 2.0 * f2 + f) * into
            + (3.0 * f2 - 2.0 * f3) * b[j]
            + (f3 - f2) * out
    })
}

fn turtle(kind: Swimmer, long: f32) -> Model {
    if kind == Swimmer::PondTurtle {
        pond_turtle(long)
    } else {
        sea_turtle(long)
    }
}

/// The turtle of the ponds' rocks, afloat: it rows with one front foot and the hind foot across
/// from it, then with the other two.
fn pond_turtle(long: f32) -> Model {
    let sized = |mut mesh: Mesh| {
        mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
        mesh.scaled_by(Vec3::splat(long))
    };
    let (body, feet) = timefly_wildlife::pond_turtle::swimming();
    let limbs = feet.into_iter().map(|foot| {
        let limb = Limb {
            joint: foot.joint * long,
            axis: Vec3::Y * foot.side,
            reach: if foot.front { 0.5 } else { 0.6 },
            rest: -0.1,
            lag: if foot.front == (foot.side > 0.0) {
                0.0
            } else {
                PI
            },
        };
        (sized(foot.mesh), limb)
    });
    Model {
        limbs: limbs.collect(),
        body: sized(body),
    }
}

/// 1 at 0, falling smoothly to 0 at ±1.
pub(super) fn bump(x: f32) -> f32 {
    let t = (1.0 - x * x).max(0.0);
    t * t
}

pub(super) fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Five fish of the reef: a banded one, a blue one, a yellow one, a clown and a parrot.
fn reef_fish(coat: usize, long: f32) -> Model {
    let deep = |high, iris: [f32; 3]| Fish {
        long,
        high,
        broad: 0.13,
        crest: 0.58,
        tail: 0.8,
        fork: 0.3,
        back_fin: 0.55,
        iris: Vec3::from(iris),
    };
    match coat % 5 {
        0 => fish(&deep(0.62, [0.55, 0.40, 0.10]), true, |p, _| {
            let bars = smooth(0.1, 0.3, (6.2 * p.x + 0.4).sin());
            let front = Vec3::new(0.70, 0.62, 0.10);
            WHITE.lerp(BLACK, bars).lerp(front, smooth(0.5, 0.8, p.x))
        }),
        1 => fish(&deep(0.48, [0.42, 0.36, 0.16]), true, |p, _| {
            let blue = Vec3::new(0.012, 0.07, 0.52);
            blue.lerp(Vec3::new(0.62, 0.50, 0.03), smooth(-0.55, -0.7, p.x))
        }),
        2 => fish(&deep(0.60, [0.50, 0.42, 0.22]), true, |_, n| {
            Vec3::new(0.72, 0.52, 0.02) * (0.85 + 0.15 * n.y)
        }),
        3 => fish(&deep(0.40, [0.66, 0.30, 0.04]), true, |p, _| {
            let white = [-0.55, 0.0, 0.52].map(|x: f32| bump((p.x - x) / 0.15));
            let white = smooth(0.3, 0.6, white.into_iter().fold(0.0, f32::max));
            Vec3::new(0.70, 0.17, 0.015).lerp(WHITE, white)
        }),
        _ => fish(&deep(0.38, [0.65, 0.25, 0.12]), true, |p, n| {
            let green = Vec3::new(0.02, 0.36, 0.27);
            let pink = Vec3::new(0.55, 0.16, 0.24);
            green.lerp(pink, 0.6 * smooth(0.0, -0.6, n.y + 2.0 * p.y))
        }),
    }
}

/// A coelacanth's kin: blue-grey, blotched, with fins on fleshy stalks.
fn lobe_fin(long: f32) -> Model {
    let paint = |p: Vec3, n: Vec3| {
        let blotch = (17.0 * p.x).sin() * (23.0 * p.y + 9.0 * p.z).sin();
        shaded(Vec3::new(0.07, 0.10, 0.16), Vec3::new(0.17, 0.21, 0.27), n)
            .lerp(WHITE * 0.7, 0.6 * smooth(0.55, 0.8, blotch))
    };
    let mut whole = fish(
        &Fish {
            long,
            high: 0.27,
            broad: 0.17,
            crest: 0.6,
            tail: 1.0,
            fork: -0.25,
            back_fin: 0.7,
            iris: Vec3::new(0.34, 0.38, 0.20),
        },
        true,
        paint,
    );
    for (k, (x, side)) in [(0.35, 1.0f32), (0.35, -1.0), (-0.15, 1.0), (-0.15, -1.0)]
        .into_iter()
        .enumerate()
    {
        let mut lobe = Builder::default();
        let out = Vec3::new(-0.05, -0.05, 0.09 * side) * long;
        taper(&mut lobe, Vec3::ZERO, out, 0.022 * long, 0.016 * long);
        fin(
            &mut lobe,
            &[
                out * 0.7,
                out * 1.2,
                out * 1.9 - Vec3::X * 0.05 * long,
                out * 1.1 - Vec3::X * 0.09 * long,
            ],
            Vec3::Y * 0.006 * long,
        );
        let limb = Limb {
            joint: Vec3::new(0.5 * long * x, -0.07 * long, 0.055 * long * side),
            axis: Vec3::X,
            reach: 0.35,
            rest: 0.0,
            // Opposite corners together, as a lizard walks.
            lag: if (k == 0) == (k == 3) { PI } else { 0.0 },
        };
        whole
            .limbs
            .push((painted(&lobe, |_, n| paint(Vec3::ZERO, n)), limb));
    }
    whole
}

/// An armoured head and a bare tapering tail.
fn placoderm(long: f32) -> Model {
    let half = 0.5 * long;
    let mut plates = Builder::default();
    profile(
        &mut plates,
        &[
            [0.05, 0.02, 0.24, 0.24],
            [0.25, 0.03, 0.30, 0.32],
            [0.55, 0.02, 0.30, 0.33],
            [0.8, -0.01, 0.23, 0.26],
            [0.97, -0.05, 0.12, 0.15],
            [1.0, -0.06, 0.03, 0.05],
        ]
        .map(|s| s.map(|v| v * half)),
        0.0,
    );
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(0.3, -0.12, 0.28 * side) * half;
        let out = Vec3::new(-0.28, -0.08, 0.32 * side) * half;
        fin(
            &mut plates,
            &[
                root,
                root - Vec3::X * 0.18 * half,
                root + out,
                root + 0.6 * out + Vec3::X * 0.1 * half,
            ],
            Vec3::Y * 0.02 * half,
        );
    }
    let mut body = painted(&plates, |p, n| {
        let q = p / half;
        // Seams between the plates.
        let seam = [0.18, 0.48, 0.74].map(|x: f32| bump((q.x - x - 0.25 * q.z.abs()) / 0.03));
        let seam = seam.into_iter().fold(bump(q.z / 0.02), f32::max);
        shaded(Vec3::new(0.19, 0.11, 0.055), Vec3::new(0.40, 0.31, 0.19), n) * (1.0 - 0.6 * seam)
    });
    for side in [-1.0f32, 1.0] {
        let (on, out) = (
            Vec3::new(0.80, 0.09, 0.235 * side),
            Vec3::new(0.45, 0.45, side),
        );
        let iris = Vec3::new(0.40, 0.30, 0.12);
        add(
            &mut body,
            &eye(on * half, out.normalize(), 0.055 * half, iris),
        );
    }
    let mut tail = Builder::default();
    profile(
        &mut tail,
        &[
            [-0.98, 0.10, 0.03, 0.01],
            [-0.6, 0.03, 0.08, 0.05],
            [-0.25, 0.0, 0.17, 0.14],
            [0.12, 0.02, 0.23, 0.22],
        ]
        .map(|s| s.map(|v| v * half)),
        0.0,
    );
    fin(
        &mut tail,
        &[
            Vec3::new(-0.45, -0.02, 0.0) * half,
            Vec3::new(-1.05, 0.30, 0.0) * half,
            Vec3::new(-0.86, 0.02, 0.0) * half,
            Vec3::new(-0.8, -0.16, 0.0) * half,
        ],
        Vec3::Z * 0.01 * half,
    );
    let tail = painted(&tail, |_, n| {
        shaded(Vec3::new(0.12, 0.11, 0.08), Vec3::new(0.35, 0.30, 0.20), n)
    });
    let limb = Limb {
        joint: Vec3::X * 0.03 * half,
        axis: Vec3::Y,
        reach: 0.22,
        rest: 0.0,
        lag: 0.0,
    };
    Model {
        body,
        limbs: vec![(tail, limb)],
    }
}

/// A bell with a frill of arms, which the water sways ([`super::submerged`]).
fn jellyfish(coat: usize, long: f32) -> Model {
    let tint = [
        Vec3::new(0.42, 0.50, 0.60),
        Vec3::new(0.58, 0.36, 0.44),
        Vec3::new(0.60, 0.50, 0.30),
    ][coat % 3];
    let r = 0.42 * long;
    let mut bell = Builder::default();
    let rim = [
        [0.0, 0.62],
        [0.45, 0.55],
        [0.8, 0.34],
        [1.0, 0.0],
        [0.9, 0.02],
        [0.5, 0.28],
        [0.0, 0.36],
    ];
    let last = rim.len() - 1;
    bell.sheet(last, 14, |around, along| {
        let [out, up] = rim[(along * last as f32).round() as usize];
        let (s, c) = (TAU * around).sin_cos();
        Vec3::new(r * out * c, r * up, -r * out * s)
    });
    let mut body = painted(&bell, |p, _| {
        let spoke = 0.85 + 0.15 * (8.0 * p.z.atan2(p.x)).cos();
        tint * spoke
    });
    let mut arms = Builder::default();
    for k in 0..10 {
        let (s, c) = (TAU * k as f32 / 10.0).sin_cos();
        let out = if k % 2 == 0 { 0.92 } else { 0.3 };
        let deep = if k % 2 == 0 { 0.85 } else { 1.3 };
        let root = Vec3::new(c * out, 0.05, s * out) * r;
        taper(
            &mut arms,
            root,
            root * 0.8 - Vec3::Y * deep * r,
            0.035 * r,
            0.008 * r,
        );
    }
    let mut arms = painted(&arms, |_, _| tint * 0.8);
    if let Some(VertexAttributeValues::Float32x3(points)) = arms.attribute(Mesh::ATTRIBUTE_POSITION)
    {
        let give: Vec<[f32; 4]> = points
            .iter()
            .map(|p| {
                (tint * 0.8)
                    .extend(1.0 - 0.10 * (-p[1] / r).max(0.0) * long)
                    .to_array()
            })
            .collect();
        arms.insert_attribute(Mesh::ATTRIBUTE_COLOR, give);
    }
    add(&mut body, &arms);
    Model {
        body,
        limbs: Vec::new(),
    }
}

/// A ribbed coil with a bunch of arms at its mouth.
fn ammonite(coat: usize, long: f32) -> Model {
    let [shell, band] = [
        [Vec3::new(0.50, 0.38, 0.22), Vec3::new(0.26, 0.11, 0.045)],
        [Vec3::new(0.55, 0.50, 0.38), Vec3::new(0.40, 0.17, 0.06)],
        [Vec3::new(0.30, 0.22, 0.15), Vec3::new(0.50, 0.42, 0.28)],
    ][coat % 3];
    const TURNS: f32 = 2.6;
    let big = 0.46 * long;
    let mut coil = Builder::default();
    // The tube grows as it winds: round `t` from the middle to the mouth, which opens ahead.
    let (rows, sides) = (44, 9);
    coil.sheet(rows, sides, |around, t| {
        let turn = TAU * TURNS * (t - 1.0);
        let size = (-(1.0 - t) * TURNS * 0.62).exp();
        let rib = 1.0 + 0.05 * (13.0 * turn).cos();
        let (s, c) = (TAU * around).sin_cos();
        let tube = 0.36 * big * size * rib;
        let out = big * size * 0.72 + tube * c;
        // The mouth looks along +x at the bottom of the coil.
        let angle = turn - 0.5 * PI;
        Vec3::new(out * angle.cos(), out * angle.sin(), -0.8 * tube * s)
    });
    let mut body = painted(&coil, |p, _| {
        let turn = p.y.atan2(p.x);
        shell.lerp(band, smooth(0.2, 0.6, (13.0 * turn).cos()) * 0.8)
    });
    let mut arms = Builder::default();
    let mouth = Vec3::new(0.05 * big, -0.72 * big, 0.0);
    for k in 0..8 {
        let (s, c) = (TAU * k as f32 / 8.0).sin_cos();
        let root = mouth + Vec3::new(0.0, 0.17 * s, 0.17 * c) * big;
        let tip = root + Vec3::new(0.85, 0.22 * s - 0.05, 0.25 * c) * big;
        taper(&mut arms, root, tip, 0.05 * big, 0.012 * big);
    }
    add(
        &mut body,
        &painted(&arms, |_, _| Vec3::new(0.46, 0.22, 0.16)),
    );
    Model {
        body,
        limbs: Vec::new(),
    }
}

/// A low oval in three lobes, jointed across.
fn trilobite(long: f32) -> Model {
    let half = 0.5 * long;
    let mut b = Builder::default();
    let (rows, cols) = (26, 12);
    b.sheet(rows, cols, |across, along| {
        let x = 1.0 - 2.0 * along;
        let wide = 0.62 * (1.0 - x.abs().powf(2.6)).max(0.0).sqrt() * (1.0 + 0.12 * x);
        let z = 2.0 * across - 1.0;
        // The axis stands over the two side lobes.
        let lobes = 0.17 * bump(z / 0.42) + 0.13 * (1.0 - z * z).max(0.0).sqrt();
        let step = if x.abs() < 0.62 {
            0.02 * (60.0 * along).sin()
        } else {
            0.0
        };
        let y = (lobes + step) * (1.0 - x.abs().powi(4)).max(0.0);
        Vec3::new(x, y, z * wide) * half
    });
    let body = painted(&b, |p, n| {
        let q = p / half;
        let joint = if q.x.abs() < 0.62 {
            0.75 + 0.25 * (31.0 * q.x).sin()
        } else {
            1.0
        };
        Vec3::new(0.15, 0.085, 0.045) * joint * (0.6 + 0.4 * n.y.abs())
    });
    let mut body = body;
    let mut parts = Builder::default();
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(0.85, 0.02, 0.14 * side) * half;
        taper(
            &mut parts,
            root,
            root + Vec3::new(0.55, 0.05, 0.32 * side) * half,
            0.02 * half,
            0.008 * half,
        );
        oval(
            &mut parts,
            Vec3::new(0.62, 0.21, 0.26 * side) * half,
            Vec3::splat(0.07 * half),
        );
    }
    add(&mut body, &painted(&parts, |_, _| BLACK * 3.0));
    Model {
        body,
        limbs: Vec::new(),
    }
}

/// How far a sea turtle's plates stand over the seams between them, over its length.
const SCUTE_THICK: f32 = 0.0025;

/// The colour of its shell's edge and of the seams.
const SEAM: Vec3 = Vec3::new(0.50, 0.44, 0.29);

/// The top of a sea turtle's shell over its length, from a disc of radius 1 (`+x` ahead): low,
/// broadest before its middle and narrowing behind.
fn carapace(p: Vec2) -> Vec3 {
    let broad = 0.30 * (1.0 + 0.24 * p.x - 0.06 * p.x * p.x);
    let high = 0.125 * (1.0 - p.length_squared()).max(0.0).powf(0.7);
    Vec3::new(0.365 * p.x - 0.055, high, broad * p.y)
}

/// The colour of a sea turtle's plate at `p` (all over its length), which grew from `middle`: dark
/// brown with streaks of gold that spread from there, no two plates' alike.
fn scute_paint(p: Vec3, middle: Vec3) -> Vec3 {
    let out = p - middle;
    let turn = out.z.atan2(out.x);
    let own = 40.0 * middle.x + 23.0 * middle.z;
    let streak = 0.5 * (5.0 * turn + own).sin()
        + 0.3 * (8.0 * turn - 1.7 * own).sin()
        + 0.3 * (13.0 * turn + 2.9 * own).sin();
    let far = (out.length() / 0.05).min(1.0);
    let (brown, gold) = (Vec3::new(0.085, 0.045, 0.017), Vec3::new(0.34, 0.20, 0.055));
    brown.lerp(gold, 0.75 * far * smooth(-0.1, 0.9, streak))
}

/// A sea turtle: a flat smooth shell in plates, great front flippers that row, small ones behind.
fn sea_turtle(long: f32) -> Model {
    let s = long;
    let skin = |p: Vec3, n: Vec3| {
        // Dark scales with pale edges.
        let scale = (46.0 * p.x / s).sin() * (46.0 * p.z / s + 8.0 * p.y).sin();
        let top = Vec3::new(0.13, 0.13, 0.075).lerp(CREAM * 0.8, 0.5 * smooth(0.1, -0.3, scale));
        shaded(top, CREAM, n)
    };
    // The pale edge and seams, then the plates on them, then the flat underside.
    let mut dome = Builder::default();
    dome.sheet(8, 32, |around, out| {
        carapace(out * Vec2::from_angle(TAU * around)) * s
    });
    let mut body = painted(&dome, |_, _| SEAM);
    for scute in scutes(0.035, |p| (carapace(p) + SCUTE_THICK * Vec3::Y) * s) {
        let plate = painted(&scute.plate, |p, _| scute_paint(p / s, scute.middle / s));
        add(&mut body, &plate);
    }
    let mut under = Builder::default();
    under.sheet(3, 32, |around, out| {
        let p = out * Vec2::from_angle(-TAU * around);
        let deep = 0.07 * (1.0 - out * out).max(0.0).powf(0.6);
        (carapace(p) * Vec3::new(1.0, 0.0, 1.0) - deep * Vec3::Y) * s
    });
    add(&mut body, &painted(&under, |_, _| CREAM));
    let mut head = Builder::default();
    taper(
        &mut head,
        Vec3::new(0.27, 0.0, 0.0) * s,
        Vec3::new(0.38, 0.015, 0.0) * s,
        0.055 * s,
        0.05 * s,
    );
    oval(
        &mut head,
        Vec3::new(0.425, 0.02, 0.0) * s,
        Vec3::new(0.075, 0.05, 0.05) * s,
    );
    add(&mut body, &painted(&head, skin));
    let mut eyes = Builder::default();
    for side in [-1.0f32, 1.0] {
        oval(
            &mut eyes,
            Vec3::new(0.45, 0.035, 0.043 * side) * s,
            Vec3::splat(0.011 * s),
        );
    }
    add(&mut body, &painted(&eyes, |_, _| BLACK));
    let mut limbs = Vec::new();
    for side in [1.0f32, -1.0] {
        // A long blade swept back from the shoulder, and a short paddle behind.
        for (joint, long, broad, sweep, reach, lag) in [
            (Vec3::new(0.21, 0.0, 0.20), 0.46, 0.075, 0.55, 0.62, 0.0),
            (Vec3::new(-0.27, -0.005, 0.12), 0.20, 0.06, 1.0, 0.22, 1.2),
        ] {
            let mut blade = Builder::default();
            let rings = [
                [0.0, 0.7],
                [0.35, 1.0],
                [0.7, 0.72],
                [0.92, 0.38],
                [1.0, 0.06],
            ];
            let last = rings.len() - 1;
            blade.sheet(last, 8, |around, along| {
                let [out, half] = rings[(along * last as f32).round() as usize];
                let (sin, cos) = (-side * TAU * around).sin_cos();
                let back = -sweep * long * out * out;
                Vec3::new(
                    back + 0.5 * broad * half * cos,
                    0.012 * (1.0 - 0.6 * out) * sin,
                    side * long * out,
                ) * s
            });
            let limb = Limb {
                joint: joint * Vec3::new(1.0, 1.0, side) * s,
                axis: Vec3::X * -side,
                reach,
                rest: 0.05,
                lag,
            };
            limbs.push((painted(&blade, skin), limb));
        }
    }
    Model { body, limbs }
}

/// A swimming crab: its last legs are paddles that whirl over its back.
fn crab(coat: usize, long: f32) -> Model {
    let s = long;
    let [top, claw] = [
        [Vec3::new(0.16, 0.19, 0.12), Vec3::new(0.12, 0.17, 0.34)],
        [Vec3::new(0.34, 0.10, 0.04), Vec3::new(0.42, 0.13, 0.05)],
    ][coat % 2];
    let mut shell = Builder::default();
    // Broad across (z), short fore and aft (x).
    oval(&mut shell, Vec3::ZERO, Vec3::new(0.23, 0.09, 0.40) * s);
    let mut body = painted(&shell, |p, n| {
        let speck = (90.0 * p.x / s).sin() * (70.0 * p.z / s).sin();
        shaded(top * (0.9 + 0.25 * speck), CREAM, n)
    });
    let mut eyes = Builder::default();
    let mut arms = Builder::default();
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(0.20, 0.05, 0.09 * side) * s;
        taper(
            &mut eyes,
            root,
            root + Vec3::new(0.05, 0.05, 0.02 * side) * s,
            0.014 * s,
            0.022 * s,
        );
        let elbow = Vec3::new(0.24, -0.02, 0.47 * side) * s;
        let wrist = Vec3::new(0.42, -0.01, 0.36 * side) * s;
        taper(
            &mut arms,
            Vec3::new(0.10, -0.02, 0.33 * side) * s,
            elbow,
            0.035 * s,
            0.05 * s,
        );
        taper(&mut arms, elbow, wrist, 0.05 * s, 0.06 * s);
        for (tip, r) in [
            (Vec3::new(0.62, 0.03, 0.22 * side), 0.05),
            (Vec3::new(0.60, -0.03, 0.30 * side), 0.03),
        ] {
            taper(&mut arms, wrist, tip * s, r * s, 0.008 * s);
        }
    }
    add(&mut body, &painted(&eyes, |_, _| BLACK));
    add(&mut body, &painted(&arms, |_, n| shaded(claw, CREAM, n)));
    let mut limbs = Vec::new();
    for side in [1.0f32, -1.0] {
        for k in 0..4 {
            let mut leg = Builder::default();
            let back = 0.14 - 0.11 * k as f32;
            let knee = Vec3::new(0.35 * back, 0.05, 0.20 * side) * s;
            let foot = Vec3::new(1.1 * back, -0.13, 0.42 * side) * s;
            if k < 3 {
                taper(&mut leg, Vec3::ZERO, knee, 0.026 * s, 0.022 * s);
                taper(&mut leg, knee, foot, 0.022 * s, 0.006 * s);
            } else {
                // The paddle.
                let hip = Vec3::new(-0.10, 0.06, 0.14 * side) * s;
                taper(&mut leg, Vec3::ZERO, hip, 0.026 * s, 0.022 * s);
                oval(
                    &mut leg,
                    hip + Vec3::new(-0.08, 0.02, 0.05 * side) * s,
                    Vec3::new(0.10, 0.012, 0.055) * s,
                );
            }
            let limb = Limb {
                joint: Vec3::new(back, -0.03, (0.33 - 0.03 * k as f32) * side) * s,
                axis: if k < 3 { Vec3::X * -side } else { Vec3::Y },
                reach: if k < 3 { 0.20 } else { 0.75 },
                rest: 0.0,
                lag: 1.4 * k as f32 + if side > 0.0 { 0.0 } else { PI },
            };
            limbs.push((painted(&leg, |_, n| shaded(top, CREAM, n)), limb));
        }
    }
    Model { body, limbs }
}

/// A penguin at full stretch, with the bubbles it sheds behind it.
fn penguin(long: f32) -> Model {
    let half = 0.5 * long;
    let mut b = Builder::default();
    profile(
        &mut b,
        &[
            [-0.92, 0.0, 0.03, 0.05],
            [-0.72, 0.0, 0.13, 0.14],
            [-0.3, 0.0, 0.27, 0.26],
            [0.15, 0.0, 0.30, 0.28],
            [0.5, 0.01, 0.20, 0.19],
            [0.68, 0.02, 0.16, 0.15],
            [0.82, 0.02, 0.12, 0.11],
            [0.88, 0.01, 0.04, 0.035],
            [1.02, -0.01, 0.012, 0.01],
        ]
        .map(|r| r.map(|v| v * half)),
        0.0,
    );
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(-0.74, -0.06, 0.07 * side) * half;
        taper(
            &mut b,
            root,
            root + Vec3::new(-0.28, -0.03, 0.03 * side) * half,
            0.045 * half,
            0.02 * half,
        );
    }
    let mut body = painted(&b, |p, n| {
        let q = p / half;
        if q.x > 0.86 || q.x < -0.76 {
            return Vec3::new(0.40, 0.13, 0.05);
        }
        // White in front, black behind and all over the head.
        let white = smooth(0.12, -0.12, n.y) * smooth(0.62, 0.52, q.x);
        (BLACK * 1.8).lerp(WHITE, white)
    });
    let mut bubbles = Builder::default();
    for k in 0..26 {
        let t = k as f32 / 26.0;
        let (s, c) = (2.4 * k as f32).sin_cos();
        let out = (0.10 + 0.22 * t) * half;
        let at = Vec3::new(-half * (0.9 + 3.4 * t), out * s + 0.35 * half * t, out * c);
        let r = half * (0.020 + 0.022 * ((7 * k) % 5) as f32 / 4.0) * (1.0 - 0.6 * t);
        b_bubble(&mut bubbles, at, r);
    }
    add(
        &mut body,
        &painted(&bubbles, |_, _| Vec3::new(0.70, 0.80, 0.84)),
    );
    let limbs = [1.0f32, -1.0]
        .map(|side| {
            let mut wing = Builder::default();
            let blade = [[0.0, 0.10], [0.4, 0.13], [0.8, 0.09], [1.0, 0.02]];
            let last = blade.len() - 1;
            wing.sheet(last, 8, |around, along| {
                let [out, broad] = blade[(along * last as f32).round() as usize];
                let (s, c) = (-side * TAU * around).sin_cos();
                Vec3::new(-0.35 * out * out + broad * c, 0.02 * s, side * 0.62 * out) * half
            });
            let limb = Limb {
                joint: Vec3::new(0.32, 0.02, 0.22 * side) * half,
                axis: Vec3::X * -side,
                reach: 0.7,
                rest: 0.0,
                lag: 0.0,
            };
            (painted(&wing, |_, n| shaded(BLACK * 1.8, WHITE, n)), limb)
        })
        .into();
    Model { body, limbs }
}

/// A bubble: eight faces are enough for something so small.
pub(super) fn b_bubble(b: &mut Builder, at: Vec3, r: f32) {
    let p = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| [at + a * r, at - a * r]);
    let [[x, nx], [y, ny], [z, nz]] = p;
    b.add(
        &[x, nx, y, ny, z, nz],
        &[
            [2, 4, 0],
            [2, 1, 4],
            [2, 5, 1],
            [2, 0, 5],
            [3, 0, 4],
            [3, 4, 1],
            [3, 1, 5],
            [3, 5, 0],
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::underwater::submerged::LIGHT_ALPHA;

    fn floats(mesh: &Mesh, a: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        let v = mesh.attribute(a).and_then(|v| v.as_float3()).unwrap();
        v.iter().map(|p| Vec3::from_array(*p)).collect()
    }

    #[test]
    fn every_swimmer_is_as_long_as_it_should_be() {
        for kind in Swimmer::ALL {
            for coat in 0..coats(kind) {
                let m = model(kind, coat);
                let mut points = floats(&m.body, Mesh::ATTRIBUTE_POSITION);
                let mut corners = points.len();
                for (mesh, limb) in &m.limbs {
                    let own = floats(mesh, Mesh::ATTRIBUTE_POSITION);
                    corners += own.len();
                    points.extend(own.iter().map(|p| limb.at(0.0).transform_point(*p)));
                    assert!(limb.axis.is_normalized() && limb.reach > 0.0);
                }
                assert!(points.iter().all(|p| p.is_finite()), "{kind:?}");
                let span = |f: fn(&Vec3) -> f32| {
                    let v = points.iter().map(f);
                    v.clone().fold(f32::MIN, f32::max) - v.fold(f32::MAX, f32::min)
                };
                let most = span(|p| p.x).max(span(|p| p.y)).max(span(|p| p.z));
                let long = kind.long_m();
                let slack = match kind {
                    // Its bubbles, or its threads, trail far behind it.
                    Swimmer::Penguin | Swimmer::CombJelly => 3.2,
                    // Its legs reach out to the sides.
                    Swimmer::Crab => 1.8,
                    _ => 1.5,
                };
                assert!(
                    (0.8 * long..slack * long).contains(&most),
                    "{kind:?}: {most}"
                );
                // An octopus has eight arms, and is alone.
                let budget = if kind == Swimmer::Octopus {
                    15_000
                } else {
                    10_000
                };
                assert!(corners < budget, "{kind:?} has {corners} corners");
            }
        }
    }

    #[test]
    fn coats_differ() {
        for kind in Swimmer::ALL {
            let colour = |coat| {
                let m = model(kind, coat).body;
                match m.attribute(Mesh::ATTRIBUTE_COLOR) {
                    Some(VertexAttributeValues::Float32x4(c)) => c.clone(),
                    _ => panic!("{kind:?} has no colours"),
                }
            };
            for coat in 1..coats(kind) {
                assert_ne!(colour(0), colour(coat), "{kind:?}");
            }
        }
    }

    #[test]
    fn no_closed_body_is_inside_out() {
        // Not a jellyfish or a trilobite, which are open below and so hold nothing.
        for kind in [
            Swimmer::Swordfish,
            Swimmer::Hammerhead,
            Swimmer::CombJelly,
            Swimmer::FireflySquid,
        ] {
            let points = floats(&model(kind, 0).body, Mesh::ATTRIBUTE_POSITION);
            // What its faces hold, which is less than nothing where they look inward.
            let holds: f32 = points
                .as_chunks::<3>()
                .0
                .iter()
                .map(|c| c[0].dot(c[1].cross(c[2])))
                .sum();
            assert!(holds > 0.0, "{kind:?}");
        }
    }

    #[test]
    fn only_fish_shimmer_and_their_eyes_do_not() {
        for kind in Swimmer::ALL {
            let body = model(kind, 0).body;
            let Some(VertexAttributeValues::Float32x4(colours)) =
                body.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("{kind:?} has no colours");
            };
            let shares = |share: f32| colours.iter().any(|c| c[3] == 1.0 + share);
            let fish = scales(kind).is_some();
            assert_eq!(shares(1.0), fish, "{kind:?}'s flanks");
            assert_eq!(shares(FIN_SHIMMER), fish, "{kind:?}'s fins");
            if fish {
                assert!(shares(0.0), "{kind:?}'s eyes");
            } else {
                let shimmers = |a: f32| a > 1.0 && a < LIGHT_ALPHA;
                assert!(!colours.iter().any(|c| shimmers(c[3])), "{kind:?} shimmers");
            }
        }
    }

    #[test]
    fn a_fishs_eyes_lie_on_its_head_with_a_ring_round_the_pupil() {
        let fish = Swimmer::ALL.into_iter().filter(|k| scales(*k).is_some());
        for (kind, coat) in fish.flat_map(|k| (0..coats(k)).map(move |c| (k, c))) {
            let body = model(kind, coat).body;
            let (
                Some(VertexAttributeValues::Float32x3(points)),
                Some(VertexAttributeValues::Float32x3(normals)),
                Some(VertexAttributeValues::Float32x4(colours)),
            ) = (
                body.attribute(Mesh::ATTRIBUTE_POSITION),
                body.attribute(Mesh::ATTRIBUTE_NORMAL),
                body.attribute(Mesh::ATTRIBUTE_COLOR),
            )
            else {
                panic!("{kind:?}");
            };
            // Its eyes alone don't shimmer, its flanks fully.
            let broad = |alpha: f32| {
                let part = points.iter().zip(colours).filter(|(_, c)| c[3] == alpha);
                part.map(|(p, _)| p[2].abs()).fold(0.0, f32::max)
            };
            assert!(broad(1.0) < broad(2.0), "{kind:?} {coat}'s eyes stick out");
            let eyes = || {
                let all = points.iter().zip(normals).zip(colours);
                all.filter(|(_, c)| c[3] == 1.0)
            };
            assert!(eyes().all(|((p, n), _)| p[2] * n[2] > -1e-4 || n[2].abs() < 0.9));
            let bright = |c: &[f32; 4]| c[0].max(c[1]).max(c[2]);
            assert!(eyes().any(|(_, c)| bright(c) < 0.02), "{kind:?}'s pupils");
            assert!(eyes().any(|(_, c)| bright(c) > 0.3), "{kind:?}'s rings");
        }
    }

    #[test]
    fn a_sea_turtles_dark_plates_stand_in_pale_seams() {
        let body = model(Swimmer::SeaTurtle, 0).body;
        let (points, normals) = (
            floats(&body, Mesh::ATTRIBUTE_POSITION),
            floats(&body, Mesh::ATTRIBUTE_NORMAL),
        );
        let Some(VertexAttributeValues::Float32x4(colours)) = body.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours");
        };
        // What shows of the shell from above over the spot `at` on its disc.
        let long = Swimmer::SeaTurtle.long_m();
        let seen = |at: Vec2| {
            let want = carapace(at).xz() * long;
            let hits = (0..points.len()).step_by(3).filter_map(|k| {
                let [a, b, c] = [0, 1, 2].map(|j| points[k + j].xz());
                let whole = (b - a).perp_dot(c - a);
                let (u, v) = (
                    (want - a).perp_dot(c - a) / whole,
                    (b - a).perp_dot(want - a) / whole,
                );
                let inside = whole.abs() > 1e-9 && u >= 0.0 && v >= 0.0 && u + v <= 1.0;
                let high = points[k].y * (1.0 - u - v) + points[k + 1].y * u + points[k + 2].y * v;
                inside.then_some((high, colours[k], normals[k]))
            });
            hits.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
        };
        let bright = |(_, colour, normal): (f32, [f32; 4], Vec3)| {
            assert!(normal.y > 0.0, "the shell faces up");
            colour[0]
        };
        let seam = SEAM.x;
        // Between two plates of the spine, a spine and two side ones, two side ones, and the rim.
        for at in [
            Vec2::new(0.17, 0.02),
            Vec2::new(0.0, 0.30),
            Vec2::new(-0.02, -0.60),
            Vec2::new(0.0, 0.83),
        ] {
            assert_eq!(bright(seen(at)), seam, "{at}");
        }
        for at in [
            Vec2::new(0.02, 0.03),
            Vec2::new(0.25, 0.55),
            Vec2::new(-0.25, -0.55),
            Vec2::new(-0.70, 0.02),
            Vec2::new(0.10, 0.92),
        ] {
            assert!(bright(seen(at)) < 0.8 * seam, "{at}");
        }
    }

    #[test]
    fn flippers_beat_together_and_mirrored() {
        for kind in [Swimmer::SeaTurtle, Swimmer::Penguin] {
            let limbs: Vec<Limb> = model(kind, 0).limbs.iter().map(|l| l.1).collect();
            let half = limbs.len() / 2;
            for k in 0..half {
                for beat in [0.0, 0.7, 2.0, 4.4] {
                    let tip = |l: &Limb| {
                        let out = Vec3::Z * l.joint.z.signum();
                        l.at(beat).transform_point(out)
                    };
                    let (a, b) = (tip(&limbs[k]), tip(&limbs[k + half]));
                    assert!((a.y - b.y).abs() < 1e-5, "{kind:?}");
                    assert!((a.z + b.z).abs() < 1e-5, "{kind:?}");
                }
            }
        }
    }
}
