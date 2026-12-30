//! People riding bicycles, today ([`timefly_core::transport::bikes`] has where they ride): the
//! bicycles of the racks ([`crate::street_detail::bike_racks`]) with someone on them, whose legs
//! turn the cranks.
//!
//! A cyclist heads +x, their right is +z, and the wheels stand on y = 0 with the bicycle's middle
//! over the origin. All of them come from a few dozen ([`CYCLISTS`]), so that they share meshes.
use std::f32::consts::TAU;

use bevy_math::{Isometry3d, Quat, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::bike_racks::{Bike, Cycling, bike_in};
use timefly_geom::people::figure::{
    ARM_M, BONES, Clothes, Elbow, LEG_M, flat_shoe, leg_bone, reach, trunk,
};
use timefly_geom::people::shape::Torso;
use timefly_geom::people::{Build, Folk, Hat, Head, Headgear, Layers, Look, Rgb, roll};

use crate::buses::beasts::rolled;
use crate::street_detail::bicycles::{self, CRANK_M, PAINT, Ridden, pedals};

/// How many different cyclists there are where people cycle as much.
pub const CYCLISTS: u32 = 20;
/// The year whose bicycles and clothes they have.
const YEAR: i32 = 2026;

/// From the hips up to the foot of the neck (m), and half the way between the hips' joints, of the
/// usual size.
const TRUNK_M: f32 = 0.51;
const HIP_M: f32 = 0.088;
/// How high (m) over the saddle's middle the hips are.
const SEAT_M: f32 = 0.07;
/// From the ankle down to the sole, and ahead to the ball of the foot, which is on the pedal (m).
const SOLE_M: f32 = 0.071;
const BALL_M: f32 = 0.085;
/// Half a pedal's thickness (m).
const PEDAL_M: f32 = 0.0125;
/// How far (m) a turn of the cranks takes the bicycle.
const TURN_M: f64 = 5.2;
/// How straight a leg gets, and an arm is, of its length.
const STRAIGHT: f32 = 0.96;
const REACH: f32 = 0.93;
/// The least and the most that people lean ahead (radians).
const LEAN: [f32; 2] = [0.06, 1.05];

const SHIRTS: [Rgb; 12] = [
    [236, 236, 232],
    [52, 60, 84],
    [198, 62, 54],
    [92, 132, 168],
    [226, 188, 74],
    [74, 104, 84],
    [44, 44, 48],
    [214, 132, 92],
    [150, 96, 132],
    [128, 134, 140],
    [70, 158, 160],
    [226, 214, 190],
];
const TROUSERS: [Rgb; 6] = [
    [58, 78, 112],
    [44, 52, 74],
    [46, 46, 50],
    [150, 132, 102],
    [84, 88, 94],
    [58, 78, 112],
];
const SHOES: [Rgb; 4] = [[238, 238, 234], [48, 44, 44], [104, 74, 52], [176, 60, 56]];
/// Of those who ride for sport.
const JERSEYS: [Rgb; 6] = [
    [230, 72, 52],
    [250, 210, 60],
    [56, 150, 214],
    [120, 200, 90],
    [240, 240, 236],
    [236, 120, 170],
];
const LYCRA: Rgb = [34, 34, 40];
const HELMETS: [Rgb; 7] = [
    [238, 238, 236],
    [46, 48, 54],
    [204, 58, 50],
    [60, 112, 180],
    [214, 220, 70],
    [46, 48, 54],
    [120, 128, 134],
];

/// How much people cycle where a lane is as `busy` ([`timefly_core::transport::bikes::Lane`]).
pub fn cycling(busy: u8) -> Cycling {
    [Cycling::Little, Cycling::Some, Cycling::Much][usize::from(busy).min(2)]
}

/// Someone on a bicycle: one of the [`CYCLISTS`].
#[derive(Clone, Debug)]
pub struct Cyclist {
    pub look: Look,
    pub bike: Bike,
    seed: u64,
    cycling: Cycling,
    frame: bicycles::Shape,
    /// Where the hips are, and how far the trunk leans ahead (radians).
    hips: Vec3,
    lean: f32,
}

/// What a cyclist is drawn as, in the parts that move: [`Posed`] has where they go.
#[derive(Clone, Debug)]
pub struct Shape<M = Mesh> {
    /// The frame with their trunk and arms.
    pub still: M,
    /// About their hubs, back then front.
    pub wheels: [M; 2],
    pub cranks: M,
    /// Half a leg each, as [`BONES`] has them.
    pub legs: [M; 2],
    /// About the ankle, with the pedal it is on.
    pub shoe: M,
    /// The head, whose neck is in the frame's space.
    pub head: Head,
}

impl<M> Shape<M> {
    /// The same with its meshes put through `each`.
    pub fn map<N>(self, mut each: impl FnMut(M) -> N) -> Shape<N> {
        Shape {
            still: each(self.still),
            wheels: self.wheels.map(&mut each),
            cranks: each(self.cranks),
            legs: self.legs.map(&mut each),
            shoe: each(self.shoe),
            head: self.head,
        }
    }
}

/// Where all that moves of a cyclist is.
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    pub wheels: [Isometry3d; 2],
    pub cranks: Isometry3d,
    /// Both halves of each leg, left then right, and how much each is stretched.
    pub legs: [[(Isometry3d, f32); 2]; 2],
    pub shoes: [Isometry3d; 2],
}

impl Cyclist {
    /// The `k`th of the [`CYCLISTS`] of a place where people cycle as much as `cycling`.
    pub fn new(k: u32, cycling: Cycling) -> Cyclist {
        let seed = 0xb1ce_0000 + (u64::from(k % CYCLISTS) << 4) + cycling as u64;
        let year = YearCe(f64::from(YEAR));
        // Each kind of bicycle as often as in the racks.
        let share = f64::from(roll(seed, 61));
        let bike = bike_in(year, cycling, true, share);
        let look = Look::new(seed, Folk::everyone(YEAR));
        let mut cyclist = Cyclist {
            look,
            bike,
            seed,
            cycling,
            frame: bicycles::Shape::of(bike),
            hips: Vec3::ZERO,
            lean: 0.0,
        };
        cyclist.sit();
        cyclist
    }

    fn size(&self) -> f32 {
        self.look.tall()
    }

    fn is_sporty(&self) -> bool {
        self.bike == Bike::Racer
    }

    /// Sets the saddle so high that the legs are all but straight at their longest, and leans them
    /// ahead until they reach the bars.
    fn sit(&mut self) {
        const TRIES: u8 = 60;
        let most = LEG_M * self.size() * STRAIGHT;
        self.frame.saddle_m = 0.72;
        for _ in 0..TRIES {
            self.hips = self.frame.saddle() + Vec3::Y * SEAT_M;
            let far = (0..24)
                .map(|k| self.shoe(1, TAU * k as f32 / 24.0).translation)
                .map(|ankle| self.hip(1.0).distance(ankle.into()))
                .fold(0.0, f32::max);
            if far >= most {
                break;
            }
            self.frame.saddle_m += 0.006;
        }
        self.lean = LEAN[0];
        for _ in 0..TRIES {
            let far = self.torso().shoulder(1.0).distance(self.grip(1.0));
            if far <= ARM_M * self.size() * REACH || self.lean >= LEAN[1] {
                break;
            }
            self.lean += 0.02;
        }
    }

    fn hip(&self, side: f32) -> Vec3 {
        self.hips + Vec3::Z * side * HIP_M * self.size()
    }

    fn grip(&self, side: f32) -> Vec3 {
        self.frame.grip(self.bike, side)
    }

    fn torso(&self) -> Torso {
        let (ahead, up) = self.lean.sin_cos();
        let neck = self.hips + Vec3::new(ahead, up, 0.0) * TRUNK_M * self.size();
        Torso::new(self.hips, neck, self.size(), self.look.build)
    }

    /// The shoe on a side (0 left, 1 right) about its ankle, once the right crank has come `turn`
    /// radians down from pointing ahead: the heel is up as the foot comes round behind.
    fn shoe(&self, side: usize, turn: f32) -> Isometry3d {
        let arm = Quat::from_rotation_z(-turn) * Vec3::X * CRANK_M;
        let pedal = self.frame.cranks() + pedals(arm)[side];
        let own = turn + if side == 1 { 0.0 } else { TAU / 2.0 };
        let tip = Quat::from_rotation_z(-0.16 - 0.17 * (own - 1.0).sin().max(-0.6));
        let size = self.size();
        let up = Vec3::new(-BALL_M * size, SOLE_M * size + PEDAL_M, 0.0);
        Isometry3d::new(pedal + tip * up, tip)
    }

    /// How they are once they have ridden `ridden_m`.
    pub fn pose(&self, ridden_m: f64) -> Posed {
        let turn = (ridden_m.rem_euclid(TURN_M) / TURN_M) as f32 * TAU;
        let shoes = [0, 1].map(|side| self.shoe(side, turn));
        let legs = [(0, -1.0), (1, 1.0)].map(|(k, side)| {
            let (hip, ankle) = (self.hip(side), shoes[k].translation.into());
            let knees = Vec3::new(1.0, 0.25, 0.08 * side);
            let leg = Elbow::knee(hip, ankle, knees, self.size());
            BONES.map(|half| leg.place(half))
        });
        let hubs = self.frame.hubs();
        Posed {
            wheels: [0, 1].map(|i| {
                let roll = rolled(self.frame.radii[i], ridden_m);
                Isometry3d::new(hubs[i], Quat::from_rotation_z(roll))
            }),
            cranks: Isometry3d::new(self.frame.cranks(), Quat::from_rotation_z(-turn)),
            legs,
            shoes,
        }
    }

    fn pick(&self, of: &[Rgb], salt: u64) -> Rgb {
        of[(roll(self.seed, salt) * of.len() as f32) as usize % of.len()]
    }

    fn clothes(&self) -> Clothes {
        if self.is_sporty() {
            return Clothes {
                sleeves: 0.4,
                legs: 0.45,
                belt: LYCRA,
                ..Clothes::new(self.pick(&JERSEYS, 62), LYCRA, self.pick(&SHOES, 63))
            };
        }
        let warm = roll(self.seed, 64);
        Clothes {
            sleeves: if warm < 0.5 { 0.4 } else { 0.92 },
            legs: if warm < 0.25 { 0.5 } else { 0.97 },
            ..Clothes::new(
                self.pick(&SHIRTS, 62),
                self.pick(&TROUSERS, 65),
                self.pick(&SHOES, 63),
            )
        }
    }

    /// Few wear a helmet where everyone cycles, but for sport all do.
    fn worn(&self) -> Headgear {
        let helmets = match self.cycling {
            _ if self.is_sporty() => 1.0,
            Cycling::Little => 0.7,
            Cycling::Some => 0.45,
            Cycling::Much => 0.15,
        };
        let r = roll(self.seed, 66);
        if r < helmets {
            return Headgear::new(Hat::CycleHelmet, self.pick(&HELMETS, 67));
        }
        if self.look.build == Build::Man && roll(self.seed, 68) < 0.15 {
            return Headgear::new(Hat::Peak, self.pick(&TROUSERS, 67));
        }
        Headgear::BARE
    }

    pub fn shape(&self) -> Shape {
        let (size, clothes, torso) = (self.size(), self.clothes(), self.torso());
        let dressed = (&clothes, self.look.skin());
        let basket = roll(self.seed, 69)
            < if self.bike == Bike::StepThrough {
                0.6
            } else {
                0.1
            };
        let paint = self.pick(&PAINT, 70);
        let bicycle = Ridden::new(self.bike, &self.frame, paint, basket);
        let drawn = |draw: &dyn Fn(&mut Layers)| {
            let mut l = Layers::default();
            draw(&mut l);
            l.mesh()
        };
        Shape {
            still: drawn(&|l| {
                bicycle.still.on(l);
                trunk(l, &torso, &clothes);
                for side in [-1.0, 1.0] {
                    reach(l, (&torso, side), self.grip(side), size, dressed);
                }
            }),
            wheels: [0, 1].map(|i| drawn(&|l| bicycle.wheels[i].on(l))),
            cranks: drawn(&|l| bicycle.cranks.on(l)),
            legs: BONES.map(|half| drawn(&|l| leg_bone(l, half, size, dressed))),
            shoe: drawn(&|l| {
                flat_shoe(l, size, clothes.shoes, [226, 226, 222]);
                let mut under = Layers::default();
                bicycle.pedal.on(&mut under);
                let down = Vec3::new(BALL_M * size, -SOLE_M * size - PEDAL_M, 0.0);
                l.append_with(&under, |p| p + down);
            }),
            head: Head::new(self.look, self.worn(), torso.neck, self.seed),
        }
    }
}

#[cfg(test)]
mod tests;
