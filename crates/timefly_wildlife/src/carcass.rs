//! What the hunters feed on: an animal of their time and place lying dead on its side, whole, its
//! legs slack and its head on the ground. The models come after every other, one for each
//! [`Kill`], with the middle of the trunk over the origin, the back toward +Z and the legs toward
//! -Z. [`crate::roam`] sets the hunters round them.

use super::*;
use bitten::Sites;
use cenozoic::Species;
use legs::{Make, Stand, four};
use limbs::{Footing, Limb, Swing};
use modern::Animal;
use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;
use timefly_core::fauna::ancient::Ancient;
use timefly_geom::tube;

/// The first of them, after the cats and bears on their feet.
pub const BASE: usize = on_foot::BASE + on_foot::RESTING.len();

/// How far down (radians) the jaws come at it.
const SLANT: f32 = 0.7;

/// An animal that is eaten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kill {
    Zebra,
    /// A deer without antlers, or an antelope.
    Hind,
    Seal,
    Bison,
    Llama,
    Kangaroo,
    Horned,
    Plated,
    /// A sauropod.
    Browser,
    /// An *Edmontosaurus*.
    Duckbill,
}

impl Kill {
    pub const ALL: [Kill; 10] = {
        use Kill::*;
        [
            Zebra, Hind, Seal, Bison, Llama, Kangaroo, Horned, Plated, Browser, Duckbill,
        ]
    };

    /// The model it lies as.
    pub const fn kind(self) -> usize {
        BASE + self as usize
    }

    /// The one that the dinosaurs' hunters are after when they hunt `prey`.
    pub fn of(prey: Ancient) -> Option<Self> {
        match prey {
            Ancient::Horned => Some(Self::Horned),
            Ancient::Plated => Some(Self::Plated),
            Ancient::Browser => Some(Self::Browser),
            Ancient::Edmontosaur => Some(Self::Duckbill),
            _ => None,
        }
    }

    fn living(self) -> Model {
        match self {
            Self::Zebra => zebras::model(),
            Self::Hind => hind(),
            Self::Seal => seal(),
            Self::Bison => cenozoic::model(Species::Bison),
            Self::Llama => modern::model(Animal::Llama),
            Self::Kangaroo => modern::model(Animal::Roo),
            Self::Horned => grazers::horned(),
            Self::Plated => grazers::plated(),
            Self::Browser => browser(),
            Self::Duckbill => ornithischians::model(ornithischians::EDMONTOSAUR),
        }
    }

    /// Its model, whole and with the holes that hunters tear in it.
    pub fn model(self) -> Model {
        let sites = self.sites();
        bitten::carved(self.whole(), sites, Vec3::Y * self.trunk().wide)
    }

    fn whole(self) -> Model {
        laid(self.living(), self.trunk())
    }

    /// Where it is fed at: four places along its back, from its rump on, two between its legs and
    /// one at its rump.
    pub fn sites(self) -> &'static Sites {
        static ALL: [OnceLock<Sites>; Kill::ALL.len()] =
            [const { OnceLock::new() }; Kill::ALL.len()];
        ALL[self as usize].get_or_init(|| {
            let Trunk {
                back,
                front,
                deep,
                wide,
                ..
            } = self.trunk();
            let long = 0.5 * (front - back);
            let way = |x: f32, z: f32, out: Vec3| {
                let inward = -out * SLANT.cos() - Vec3::Y * SLANT.sin();
                (Vec3::new(x * long, 1.15 * wide, z * deep), inward)
            };
            let ways = [
                way(-0.8, 0.3, Vec3::Z),
                way(-0.27, 0.3, Vec3::Z),
                way(0.27, 0.3, Vec3::Z),
                way(0.8, 0.3, Vec3::Z),
                way(-0.45, -0.3, -Vec3::Z),
                way(0.45, -0.3, -Vec3::Z),
                way(-0.75, 0., -Vec3::X),
            ];
            Sites::new(&self.whole(), ways, 2.5 * deep)
        })
    }

    /// Its trunk (model m).
    pub const fn trunk(self) -> Trunk {
        let [back, front, tall, deep, wide] = match self {
            Self::Zebra => [-0.62, 0.5, 1.02, 0.3, 0.27],
            Self::Hind => [-0.5, 0.42, 0.86, 0.22, 0.17],
            Self::Seal => [-0.4, 0.4, 0.22, 0.22, 0.24],
            Self::Bison => [-0.8, 0.8, 1.15, 0.55, 0.4],
            Self::Llama => [-0.42, 0.4, 0.95, 0.24, 0.2],
            Self::Kangaroo => [-0.3, 0.25, 1., 0.27, 0.28],
            Self::Horned => [-1.4, 1.3, 1.45, 0.85, 0.75],
            Self::Plated => [-1.5, 1.1, 1.5, 0.85, 0.65],
            Self::Browser => [-1.2, 1.2, 1.75, 0.75, 0.6],
            Self::Duckbill => [-1.4, 1.3, 2.02, 0.8, 0.62],
        };
        Trunk {
            back,
            front,
            tall,
            deep,
            wide,
        }
    }
}

/// The part of a body that is fed at, as the animal stands (model m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trunk {
    /// How far its hind and fore ends lie ahead of the animal's middle.
    pub back: f32,
    pub front: f32,
    /// How high the middle of it is.
    pub tall: f32,
    /// Half its depth from back to belly, and half its breadth: how far up it lies on its side.
    pub deep: f32,
    pub wide: f32,
}

/// The kill whose model is `kind`.
pub fn kill(kind: usize) -> Option<Kill> {
    Kill::ALL.get(kind.checked_sub(BASE)?).copied()
}

/// Their models, in the order of [`Kill::ALL`].
pub fn models() -> [Model; Kill::ALL.len()] {
    Kill::ALL.map(Kill::model)
}

/// `model` dead on its left side.
fn laid(model: Model, trunk: Trunk) -> Model {
    let head = model.iter().find_map(|(_, m)| match *m {
        Motion::Head(p, _) | Motion::Nod(p, _) => Some(p),
        _ => None,
    });
    let fore = |limb: &Limb| limb.hip.x > 0.5 * (trunk.back + trunk.front);
    // How far back its tail goes.
    let tip = (model.iter())
        .filter_map(|(Painted(mesh, ..), _)| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3())
        .flatten()
        .map(|p| p[0])
        .fold(f32::MAX, f32::min);
    // It lies with the +Z side of the standing model down.
    let floor = trunk.wide;
    let down = Quat::from_rotation_x(FRAC_PI_2);
    let to_ground = Vec3::new(-0.5 * (trunk.back + trunk.front), -trunk.tall, 0.);
    model
        .into_iter()
        .filter(|(_, motion)| !matches!(motion, Motion::Spit | Motion::Wake(_)))
        .map(|(Painted(mesh, colour, coat), motion)| {
            let swing = match motion {
                Motion::Leg(limb, bone) => slack(&limb, fore(&limb), floor)[bone as usize],
                Motion::Sway(root) | Motion::Swish(root, _) => {
                    // It falls to the ground, whether it stood out or hung.
                    let sag = (0.5 * floor / (root.x - tip).max(0.5)).min(0.1);
                    let turn = Quat::from_rotation_y(sag) * Quat::from_rotation_x(-0.2);
                    about(root, turn)
                }
                Motion::Head(..)
                | Motion::Neck
                | Motion::Nod(..)
                | Motion::Jaw(..)
                | Motion::Ear(_)
                | Motion::Blink(_)
                | Motion::Chew(_)
                | Motion::Munch(..)
                | Motion::Tongue => head.map_or(Swing::REST, |pivot| {
                    let long = (trunk.front - pivot.x).abs().max(0.8);
                    let sag = Quat::from_rotation_y(-(0.55 * floor / long).min(0.3));
                    about(pivot, sag * Quat::from_rotation_z(0.12))
                }),
                _ => Swing::REST,
            };
            let place = Transform::from_translation(Vec3::Y * floor)
                .with_rotation(down)
                .mul_transform(
                    Transform::from_translation(swing.shift + to_ground).with_rotation(swing.turn),
                );
            let mesh = mesh.transformed_by(place);
            (Painted(mesh, colour, coat), Motion::Still)
        })
        .collect()
}

fn about(joint: Vec3, turn: Quat) -> Swing {
    Swing {
        turn,
        shift: joint - turn * joint,
    }
}

/// How the pieces of `limb` lie: a little bent, the upper leg drooping and the lower one on the
/// ground, `floor` out from the body's middle.
fn slack(limb: &Limb, fore: bool, floor: f32) -> [Swing; 4] {
    let tall = limb.hip.y - limb.ball.y;
    let on = if fore { 0.16 } else { -0.14 } * tall;
    let out = if limb.hip.z > 0. {
        floor - 0.07 * tall
    } else {
        limb.ball.z + 0.3 * tall
    };
    let tip = if fore { 0.5 } else { 0.35 };
    limb.bones(Footing {
        ball: Vec3::new(limb.ball.x + on, limb.ball.y + 0.12 * tall, out),
        turn: 0.,
        tip,
        curl: tip,
        give: 0.,
    })
}

/// A deer without antlers, or an antelope, about 1.05 m at the shoulder.
fn hind() -> Model {
    const COAT: [u8; 3] = [158, 103, 62];
    const PALE: [u8; 3] = [222, 199, 164];
    const DARK: [u8; 3] = [42, 33, 29];
    let v = |x, y| Vec3::new(x, y, 0.);
    let [mut body, mut belly, mut neck, mut ears, mut dark, mut rump] =
        std::array::from_fn(|_| Builder::default());
    let spine = [
        (v(-0.62, 0.92), 0.12),
        (v(-0.48, 0.89), 0.205),
        (v(-0.2, 0.85), 0.215),
        (v(0.1, 0.84), 0.22),
        (v(0.36, 0.86), 0.215),
        (v(0.52, 0.92), 0.14),
    ];
    tube(&mut body, &spine, 0.8);
    tube(
        &mut belly,
        &[(v(-0.3, 0.77), 0.15), (v(0.2, 0.75), 0.16)],
        0.8,
    );
    let pivot = v(0.46, 0.96);
    let throat = [
        (v(0.4, 0.92), 0.17),
        (v(0.62, 1.14), 0.1),
        (v(0.76, 1.37), 0.078),
    ];
    tube(&mut neck, &throat, 0.8);
    let face = [
        (v(0.75, 1.42), 0.088),
        (v(0.86, 1.4), 0.082),
        (v(1.02, 1.31), 0.05),
        (v(1.1, 1.27), 0.042),
    ];
    tube(&mut neck, &face, 0.85);
    oval(&mut dark, v(1.13, 1.265), Vec3::new(0.024, 0.026, 0.028));
    oval(&mut rump, v(-0.66, 0.9), Vec3::new(0.09, 0.14, 0.11));
    let mut tail = Builder::default();
    taper(&mut tail, v(-0.71, 0.98), v(-0.79, 0.82), 0.035, 0.02);
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, side * z);
        let ear = [
            (at(0.72, 1.48, 0.05), 0.02),
            (at(0.67, 1.56, 0.11), 0.042),
            (at(0.62, 1.64, 0.17), 0.01),
        ];
        tube(&mut ears, &ear, 1.);
        oval(&mut dark, at(0.86, 1.43, 0.066), Vec3::splat(0.019));
    }
    let head = Motion::Head(pivot, Style::Grazer);
    let mut model = vec![
        (painted(body, COAT), Motion::Still),
        (painted(belly, PALE), Motion::Still),
        (painted(rump, PALE), Motion::Still),
        (painted(tail, PALE), Motion::Sway(v(-0.71, 0.98))),
        (painted(neck, COAT), head),
        (painted(ears, COAT), head),
        (painted(dark, DARK), head),
    ];
    let stand = Stand {
        make: Make::Hooves,
        shoulder: [0.36, 0.82],
        hip: [-0.44, 0.86],
        wide: 0.1,
        astride: 0.09,
        thick: 0.036,
    };
    for leg in four(&stand) {
        leg.onto(&mut model, COAT, DARK);
    }
    skinned(model, coat::Skin::Fur)
}

/// A ringed seal, about 1.4 m long, its foreflippers at its sides and its hind ones behind it.
fn seal() -> Model {
    const COAT: [u8; 3] = [112, 111, 108];
    const PALE: [u8; 3] = [176, 172, 160];
    const DARK: [u8; 3] = [36, 34, 34];
    let v = |x, y| Vec3::new(x, y, 0.);
    let [mut body, mut belly, mut flippers, mut dark] = std::array::from_fn(|_| Builder::default());
    let spine = [
        (v(-0.66, 0.16), 0.07),
        (v(-0.42, 0.2), 0.16),
        (v(-0.05, 0.23), 0.235),
        (v(0.25, 0.23), 0.215),
        (v(0.46, 0.24), 0.14),
        (v(0.6, 0.27), 0.11),
        (v(0.72, 0.25), 0.06),
    ];
    tube(&mut body, &spine, 1.05);
    tube(
        &mut belly,
        &[(v(-0.35, 0.15), 0.12), (v(0.3, 0.16), 0.16)],
        1.05,
    );
    oval(&mut dark, v(0.775, 0.255), Vec3::new(0.018, 0.018, 0.022));
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, side * z);
        taper(
            &mut flippers,
            at(0.24, 0.12, 0.18),
            at(0.05, 0.05, 0.28),
            0.06,
            0.03,
        );
        taper(
            &mut flippers,
            at(-0.64, 0.16, 0.03),
            at(-0.88, 0.14, 0.11),
            0.05,
            0.045,
        );
        oval(&mut dark, at(0.66, 0.31, 0.07), Vec3::splat(0.02));
    }
    let model = vec![
        (painted(body, COAT), Motion::Still),
        (painted(belly, PALE), Motion::Still),
        (painted(flippers, COAT), Motion::Still),
        (painted(dark, DARK), Motion::Still),
    ];
    skinned(model, coat::Skin::Fur)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_lies_on_its_side_on_the_ground() {
        for (kill, model) in Kill::ALL.into_iter().zip(models()) {
            assert_eq!(super::kill(kill.kind()), Some(kill));
            let trunk = kill.trunk();
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for (Painted(mesh, ..), motion) in &model {
                assert!(matches!(motion, Motion::Still | Motion::Bitten(..)));
                let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                for p in at.as_float3().unwrap() {
                    (lo, hi) = (lo.min((*p).into()), hi.max((*p).into()));
                }
            }
            // A horn or the edge of a frill digs in, and the thigh it lies on.
            let horned = matches!(kill, Kill::Bison | Kill::Horned);
            let dug = if horned { 1.3 } else { 0.8 } * trunk.wide;
            assert!((-dug..0.03).contains(&lo.y), "{kill:?} {lo}");
            assert!(hi.y < 3.2 * trunk.wide, "{kill:?} {hi}");
            // Its legs lie to one side of it, farther out than its belly.
            if kill != Kill::Seal {
                assert!(lo.z < -1.5 * trunk.deep, "{kill:?} {lo}");
            }
        }
        assert_eq!(super::kill(BASE - 1), None);
        assert_eq!(super::kill(BASE + Kill::ALL.len()), None);
    }
}
