//! The model of the hippos ([`timefly_core::fauna::hippos`]), in parts that turn on their joints: a
//! barrel, a head with a jaw and two ears that twitch, and four legs of two parts each. Every part
//! is one mesh with its colours in the vertices and its joint at the origin, faces +X, and is as
//! large as if a hippo were 1 m long; the joints are the core's ([`frame`]).
//!
//! The colours: purplish grey above, brownish pink below and round the eyes, ears and muzzle
//! (Wikipedia, "Hippopotamus").

use bevy_math::prelude::*;
use bevy_math::{DQuat, DVec3};
use bevy_mesh::Mesh;
use bevy_transform::components::Transform;
use timefly_core::fauna::hippos::{Hippo, Leg, Pose, frame};
use timefly_geom::{Builder, loft, oval, shaded_mesh_in, taper};

type Rgb = [u8; 3];

/// What a hippo looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coat {
    Grown(Hippo),
    Calf,
}

impl Coat {
    pub const ALL: [Self; 3] = [
        Self::Grown(Hippo::Common),
        Self::Grown(Hippo::Malagasy),
        Self::Calf,
    ];
}

/// How many parts a hippo has: its barrel, head, jaw and ears, then the thigh and the shank of
/// each leg.
pub const PARTS: usize = 13;
/// Where the jaw and the ears turn on the head.
const JAW: Vec3 = Vec3::new(0.085, -0.045, 0.0);
const EAR: Vec3 = Vec3::new(0.035, 0.070, 0.060);

/// Its head is drawn this much larger than its parts are made.
const HEAD: Vec3 = Vec3::new(1.04, 1.2, 1.2);

struct Paint {
    back: Rgb,
    belly: Rgb,
    muzzle: Rgb,
}

fn paint(coat: Coat) -> Paint {
    match coat {
        Coat::Grown(Hippo::Common) => Paint {
            back: [104, 88, 94],
            belly: [186, 134, 124],
            muzzle: [142, 110, 110],
        },
        Coat::Calf => Paint {
            back: [126, 102, 108],
            belly: [212, 154, 144],
            muzzle: [172, 128, 126],
        },
        // Nobody knows its colours: a pygmy hippo's brown.
        Coat::Grown(Hippo::Malagasy) => Paint {
            back: [92, 78, 70],
            belly: [158, 130, 110],
            muzzle: [122, 100, 88],
        },
    }
}

const DARK: Rgb = [24, 19, 20];
const MOUTH: Rgb = [214, 122, 128];
const TUSK: Rgb = [232, 222, 194];
const NAIL: Rgb = [72, 60, 60];
const GLINT: Rgb = [240, 240, 236];

/// The parts of a hippo of `coat`, in the order [`placed`] gives their places.
pub fn parts(coat: Coat) -> [Mesh; PARTS] {
    let paint = paint(coat);
    let ear = |side| ear(&paint, side);
    let thighs = [0, 1, 2, 3].map(|k| thigh(&paint, k));
    let [a, b, c, d] = thighs;
    [
        barrel(&paint),
        head(&paint),
        jaw(&paint),
        ear(-1.0),
        ear(1.0),
        a,
        shank(&paint),
        b,
        shank(&paint),
        c,
        shank(&paint),
        d,
        shank(&paint),
    ]
}

/// The gradients of a whole hippo are over its height; each part's own are not wanted.
fn mesh(layers: &[(Builder, Rgb)], low: f32) -> Mesh {
    const TALL: f32 = 0.4;
    let up: Vec<(Builder, Rgb)> = layers
        .iter()
        .map(|(b, colour)| {
            let mut moved = Builder::default();
            moved.append_with(b, |p| p + Vec3::Y * low);
            (moved, *colour)
        })
        .collect();
    shaded_mesh_in(&up, TALL).translated_by(Vec3::NEG_Y * low)
}

fn barrel(paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut back, mut belly, mut tail) = (part(), part(), part());
    let hull = [
        [-0.392, 0.010, 0.012, 0.014],
        [-0.375, 0.008, 0.066, 0.068],
        [-0.33, 0.004, 0.112, 0.114],
        [-0.24, 0.002, 0.140, 0.144],
        [-0.12, -0.010, 0.158, 0.162],
        [0.02, -0.012, 0.160, 0.164],
        [0.14, -0.006, 0.152, 0.150],
        [0.23, 0.012, 0.126, 0.124],
        [0.29, 0.022, 0.108, 0.104],
        [0.32, 0.030, 0.070, 0.070],
    ];
    loft(&mut back, &hull, 0.035, 20);
    let under = [
        [-0.31, -0.062, 0.030, 0.050],
        [-0.22, -0.068, 0.076, 0.098],
        [-0.08, -0.072, 0.086, 0.118],
        [0.08, -0.070, 0.086, 0.114],
        [0.20, -0.050, 0.076, 0.090],
        [0.29, -0.026, 0.050, 0.060],
    ];
    loft(&mut belly, &under, 0.04, 16);
    // A short flat tail.
    taper(
        &mut tail,
        Vec3::new(-0.375, 0.055, 0.0),
        Vec3::new(-0.415, -0.03, 0.0),
        0.017,
        0.008,
    );
    let layers = [(back, paint.back), (belly, paint.belly), (tail, paint.back)];
    mesh(&layers, frame::STANDS as f32)
}

fn head(paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut skull, mut muzzle, mut roof) = (part(), part(), part());
    let (mut lids, mut eyes, mut glints, mut holes) = (part(), part(), part(), part());
    loft(
        &mut skull,
        &[
            [-0.06, -0.004, 0.030, 0.030],
            [-0.03, -0.002, 0.084, 0.080],
            [0.03, 0.004, 0.094, 0.092],
            [0.085, 0.010, 0.078, 0.080],
            [0.14, 0.006, 0.056, 0.062],
            [0.20, 0.002, 0.052, 0.066],
            [0.25, 0.0, 0.040, 0.060],
        ],
        0.025,
        18,
    );
    // The broad flat-fronted muzzle, whose lips hang over the jaw.
    loft(
        &mut muzzle,
        &[
            [0.17, -0.002, 0.030, 0.050],
            [0.20, -0.004, 0.050, 0.076],
            [0.245, -0.006, 0.058, 0.092],
            [0.29, -0.006, 0.058, 0.094],
            [0.32, -0.008, 0.050, 0.080],
            [0.335, -0.010, 0.022, 0.044],
        ],
        0.018,
        18,
    );
    oval(
        &mut roof,
        Vec3::new(0.2, -0.044, 0.0),
        Vec3::new(0.115, 0.012, 0.058),
    );
    let mut tusks = part();
    for side in [-1.0f32, 1.0] {
        // The eyes stand up on the brow, so they see over the water; so do the nostrils.
        let eye = Vec3::new(0.098, 0.084, 0.052 * side);
        oval(&mut lids, eye, Vec3::new(0.026, 0.024, 0.021));
        let out = Vec3::new(0.006, 0.004, 0.012 * side);
        oval(&mut eyes, eye + out, Vec3::new(0.014, 0.0125, 0.0125));
        let shine = eye + Vec3::new(0.012, 0.010, 0.021 * side);
        oval(&mut glints, shine, Vec3::splat(0.0036));
        let nostril = Vec3::new(0.292, 0.046, 0.036 * side);
        oval(&mut lids, nostril, Vec3::new(0.022, 0.018, 0.017));
        let hole = nostril + Vec3::new(0.010, 0.014, 0.004 * side);
        oval(&mut holes, hole, Vec3::new(0.0085, 0.006, 0.006));
        // The short upper tusks.
        let root = Vec3::new(0.285, -0.045, 0.06 * side);
        taper(&mut tusks, root, root - Vec3::Y * 0.025, 0.010, 0.007);
    }
    // Bristles on the lips are left out: they show no farther off than a hand.
    mesh(
        &[
            (skull, paint.back),
            (muzzle, paint.muzzle),
            (lids, paint.muzzle),
            (roof, MOUTH),
            (tusks, TUSK),
            (eyes, DARK),
            (glints, GLINT),
            (holes, DARK),
        ],
        0.285,
    )
}

fn jaw(paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut bone, mut tongue, mut tusks) = (part(), part(), part());
    loft(
        &mut bone,
        &[
            [-0.035, 0.0, 0.020, 0.040],
            [0.0, -0.008, 0.034, 0.058],
            [0.08, -0.012, 0.028, 0.056],
            [0.15, -0.012, 0.030, 0.074],
            [0.205, -0.008, 0.028, 0.076],
            [0.232, -0.004, 0.014, 0.052],
        ],
        0.02,
        16,
    );
    oval(
        &mut tongue,
        Vec3::new(0.115, 0.009, 0.0),
        Vec3::new(0.09, 0.013, 0.046),
    );
    for side in [-1.0f32, 1.0] {
        // The great canines, and two teeth that lie forward between them.
        let root = Vec3::new(0.188, 0.0, 0.058 * side);
        let tip = root + Vec3::new(0.010, 0.066, 0.008 * side);
        taper(&mut tusks, root, tip, 0.012, 0.005);
        let root = Vec3::new(0.195, 0.008, 0.016 * side);
        taper(
            &mut tusks,
            root,
            root + Vec3::new(0.045, 0.012, 0.0),
            0.007,
            0.004,
        );
    }
    let chin = paint.belly;
    mesh(&[(bone, chin), (tongue, MOUTH), (tusks, TUSK)], 0.24)
}

fn ear(paint: &Paint, side: f32) -> Mesh {
    let part = Builder::default;
    let (mut skin, mut inside) = (part(), part());
    let tip = Vec3::new(0.004, 0.030, 0.012 * side);
    oval(&mut skin, tip, Vec3::new(0.011, 0.026, 0.019));
    oval(
        &mut inside,
        tip + Vec3::new(0.006, 0.001, 0.003 * side),
        Vec3::new(0.0075, 0.018, 0.012),
    );
    mesh(&[(skin, paint.muzzle), (inside, paint.belly)], 0.35)
}

fn thigh(paint: &Paint, k: usize) -> Mesh {
    let [long, _] = frame::LEG.map(|m| m as f32);
    let hind = k >= 2;
    let mut skin = Builder::default();
    let r = if hind { 0.066 } else { 0.060 };
    // Its muscle lies up along the barrel.
    let swell = Vec3::new(if hind { 0.008 } else { -0.004 }, 0.010, 0.0);
    oval(&mut skin, swell, Vec3::new(1.12 * r, 1.2 * r, 0.82 * r));
    timefly_geom::tube(
        &mut skin,
        &[
            (Vec3::ZERO, r),
            (Vec3::NEG_Y * 0.5 * long, 0.88 * r),
            (Vec3::NEG_Y * long, 0.049),
        ],
        1.0,
    );
    mesh(&[(skin, paint.back)], 0.2)
}

fn shank(paint: &Paint) -> Mesh {
    let part = Builder::default;
    let [_, long] = frame::LEG.map(|m| m as f32);
    let (mut skin, mut foot, mut nails) = (part(), part(), part());
    timefly_geom::tube(
        &mut skin,
        &[
            (Vec3::ZERO, 0.049),
            (Vec3::NEG_Y * 0.35 * long, 0.041),
            (Vec3::NEG_Y * 0.62 * long, 0.042),
        ],
        1.0,
    );
    // Four toes, each with its nail, splayed at the front of a broad pad.
    let pad = Vec3::new(0.008, -long + 0.02, 0.0);
    oval(&mut foot, pad, Vec3::new(0.052, 0.020, 0.050));
    for (ahead, aside) in [
        (0.026, -0.042),
        (0.046, -0.017),
        (0.046, 0.017),
        (0.026, 0.042),
    ] {
        let toe = pad + Vec3::new(ahead, -0.004, aside);
        oval(&mut foot, toe, Vec3::new(0.019, 0.016, 0.014));
        let nail = toe + Vec3::new(0.013, 0.004, aside * 0.12);
        oval(&mut nails, nail, Vec3::new(0.0085, 0.0095, 0.0095));
    }
    mesh(
        &[(skin, paint.back), (foot, paint.muzzle), (nails, NAIL)],
        long,
    )
}

/// Where each of the [`parts`] is on a hippo as `pose` has it, `long_m` long, with the middle of its
/// barrel at `at`. `looks` turns the head further, and `ears` are how far each is turned (radians).
pub fn placed(
    pose: &Pose,
    long_m: f32,
    at: Vec3,
    looks: Quat,
    ears: [f32; 2],
) -> [Transform; PARTS] {
    let body = Transform::from_translation(at)
        .with_rotation(pose.turn.as_quat())
        .with_scale(Vec3::splat(long_m));
    let on = |whole: &Transform, joint: Vec3, turn: Quat| {
        whole.mul_transform(Transform::from_translation(joint).with_rotation(turn))
    };
    let [left, up] = pose.head.map(|v| v as f32);
    let nod = Quat::from_rotation_y(left) * Quat::from_rotation_z(up);
    let head = on(&body, frame::NECK.as_vec3(), looks * nod);
    let head = head.with_scale(head.scale * HEAD);
    let jaw = on(&head, JAW, Quat::from_rotation_z(-pose.gape as f32));
    let [ear_l, ear_r] = [(-1.0, ears[0]), (1.0, ears[1])].map(|(side, turn)| {
        let joint = EAR * Vec3::new(1.0, 1.0, side);
        on(
            &head,
            joint,
            Quat::from_rotation_x(side * 0.35) * Quat::from_rotation_y(turn),
        )
    });
    let mut places = [body; PARTS];
    places[1..5].copy_from_slice(&[head, jaw, ear_l, ear_r]);
    for (k, leg) in pose.legs.into_iter().enumerate() {
        let [thigh, shank] = leg.turns(k).map(|turn| turn.as_quat());
        let [knee, _] = leg.reaches(k).map(|p| p.as_vec3());
        places[5 + 2 * k] = on(&body, frame::HIPS[k].as_vec3(), thigh);
        places[6 + 2 * k] = on(&body, knee, shank);
    }
    places
}

/// Where the [`parts`] are on a hippo 1 m long that stands on the ground at the origin with its
/// mouth a little open, for a sheet of models.
pub fn standing() -> [Transform; PARTS] {
    let pose = Pose {
        at: DVec3::ZERO,
        turn: DQuat::IDENTITY,
        legs: [Leg::default(); 4],
        head: [0.0, 0.05],
        gape: 0.35,
    };
    let at = Vec3::Y * frame::STANDS as f32;
    placed(&pose, 1.0, at, Quat::IDENTITY, [0.0; 2])
}

#[cfg(test)]
mod tests {
    use bevy_mesh::VertexAttributeValues;

    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no points");
        };
        points.iter().copied().map(Vec3::from).collect()
    }

    const STILL: Pose = Pose {
        at: DVec3::ZERO,
        turn: DQuat::IDENTITY,
        legs: [Leg {
            swing: 0.0,
            bend: 0.0,
            out: 0.0,
        }; 4],
        head: [0.0; 2],
        gape: 0.0,
    };

    /// Every point of every part of a hippo 1 m long.
    fn whole(pose: &Pose) -> Vec<(usize, Vec3)> {
        let places = placed(pose, 1.0, Vec3::ZERO, Quat::IDENTITY, [0.0; 2]);
        let parts = parts(Coat::ALL[0]);
        let all = parts.iter().zip(places).enumerate();
        all.flat_map(|(k, (mesh, place))| {
            let points = points(mesh).into_iter();
            points.map(move |p| (k, place.transform_point(p)))
        })
        .collect()
    }

    #[test]
    fn it_is_as_long_and_as_high_as_the_core_says() {
        let all = whole(&STILL);
        let of = |f: fn(Vec3) -> f32| {
            let values = all.iter().map(|(_, p)| f(*p));
            values.fold([f32::MAX, f32::MIN], |[a, b], v| [a.min(v), b.max(v)])
        };
        let [rump, nose] = of(|p| p.x);
        assert!((nose - rump - 1.0).abs() < 0.06, "{} long", nose - rump);
        let [sole, top] = of(|p| p.y);
        assert!((sole + frame::STANDS as f32).abs() < 0.005, "{sole}");
        // Its ears are the highest of it; its barrel is as the core has it.
        assert!(top < 0.18, "{top}");
        let back = all.iter().filter(|(k, _)| *k == 0).map(|(_, p)| p.y);
        let back = back.fold(0.0, f32::max);
        assert!((back - frame::BARREL_HALF.y as f32).abs() < 0.01, "{back}");
    }

    #[test]
    fn its_mouth_opens_wide_with_the_tusks_in_it() {
        let low = |gape: f64| {
            let all = whole(&Pose { gape, ..STILL });
            let jaw = all.into_iter().filter(|(k, _)| *k == 2);
            jaw.map(|(_, p)| p.y).fold(f32::MAX, f32::min)
        };
        assert!(low(1.2) < low(0.0) - 0.12);
    }

    #[test]
    fn a_bent_legs_parts_stay_joined() {
        let leg = Leg {
            swing: 0.9,
            bend: -1.2,
            out: 0.3,
        };
        let pose = Pose {
            legs: [leg; 4],
            ..STILL
        };
        let places = placed(&pose, 2.0, Vec3::ONE, Quat::IDENTITY, [0.0; 2]);
        for k in 0..4 {
            let [thigh, shank] = [places[5 + 2 * k], places[6 + 2 * k]];
            let end = thigh.transform_point(Vec3::NEG_Y * frame::LEG[0] as f32);
            assert!(end.distance(shank.translation) < 1e-4);
            // The legs of the two sides go apart.
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let foot = shank.transform_point(Vec3::NEG_Y * frame::LEG[1] as f32);
            assert!((foot.z - 1.0) * side > 0.17, "{k}: {foot}");
        }
    }
}
