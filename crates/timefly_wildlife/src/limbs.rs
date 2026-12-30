//! Jointed legs: a leg is three rigid pieces (thigh, shin and foot) that swing about its joints
//! so that the ball of the foot stays where the gait ([`crate::roam`]) puts it.

use crate::modern::Arm;
use crate::{Model, Motion, painted};
use bevy_math::{Quat, Vec3};
use timefly_geom::{Builder, oval, taper};

/// A leg's joints as the animal stands at rest, in model metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limb {
    pub hip: Vec3,
    pub knee: Vec3,
    pub ankle: Vec3,
    /// What it stands on, on the ground.
    pub ball: Vec3,
}

/// The pieces of a leg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bone {
    Thigh,
    Shin,
    Foot,
    /// What stays flat on the ground as the foot rolls over the ball.
    Toes,
}

/// Where a foot is, in the frame of the body it belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footing {
    pub ball: Vec3,
    /// How far it is turned from the way the body faces (radians about +y).
    pub turn: f32,
    /// How far its heel is raised (radians).
    pub tip: f32,
    /// How far its toes are bent down (radians).
    pub curl: f32,
    /// How far (model m) the top of the leg can slide in the flesh to let it reach, as a shoulder
    /// blade does.
    pub give: f32,
}

/// A rigid move of one piece from its place at rest: a point `p` of it goes to `turn * p + shift`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    pub turn: Quat,
    pub shift: Vec3,
}

impl Swing {
    pub const REST: Swing = Swing {
        turn: Quat::IDENTITY,
        shift: Vec3::ZERO,
    };

    pub fn apply(self, p: Vec3) -> Vec3 {
        self.turn * p + self.shift
    }

    /// The turn that takes the piece from `a`–`b` at rest to lie from `at` toward `to`.
    fn between(a: Vec3, b: Vec3, at: Vec3, to: Vec3) -> Swing {
        let turn = Quat::from_rotation_arc((b - a).normalize(), (to - at).normalize_or(Vec3::Y));
        Swing {
            turn,
            shift: at - turn * a,
        }
    }
}

/// The most of a leg's length it stretches to.
const STRETCH: f32 = 0.985;

impl Limb {
    /// Standing at rest.
    pub fn at_rest(&self) -> Footing {
        Footing {
            ball: self.ball,
            turn: 0.,
            tip: 0.,
            curl: 0.,
            give: 0.,
        }
    }

    /// How far (model m) its foot reaches ahead of and behind where it rests, with the hip `sunk`
    /// lower and with `give` at its top.
    pub fn reach(&self, sunk: f32, give: f32) -> f32 {
        let long = (self.thigh_m() + self.shin_m()) * STRETCH + give;
        let high = self.hip.y - self.ankle.y - sunk;
        (long * long - high * high).max(0.).sqrt() - (self.ankle.x - self.hip.x).abs()
    }

    fn thigh_m(&self) -> f32 {
        self.hip.distance(self.knee)
    }

    fn shin_m(&self) -> f32 {
        self.knee.distance(self.ankle)
    }

    /// How its pieces lie, by [`Bone`], with its foot at `foot`. A foot out of reach comes
    /// off the ground after the leg.
    pub fn bones(&self, foot: Footing) -> [Swing; 4] {
        let set = Quat::from_rotation_y(foot.turn) * Quat::from_rotation_z(-foot.tip);
        let heel = foot.ball + set * (self.ankle - self.ball);
        let (thigh, shin) = (self.thigh_m(), self.shin_m());
        let way = (heel - self.hip).normalize_or(Vec3::NEG_Y);
        let far = (heel - self.hip).length();
        let most = (thigh + shin) * STRETCH;
        let hip = self.hip + way * (far - most).clamp(0., foot.give);
        let long = far.clamp((thigh - shin).abs() * 1.02, most);
        let ankle = hip + way * long;
        // The knee bends the way it does at rest.
        let rest = (self.ankle - self.hip).normalize();
        let out = Quat::from_rotation_arc(rest, way)
            * (self.knee - self.hip).reject_from_normalized(rest);
        let along = (thigh * thigh - shin * shin + long * long) / (2. * long);
        let aside = (thigh * thigh - along * along).max(0.).sqrt();
        let knee = hip + way * along + out.normalize_or(Vec3::X) * aside;
        let under = Swing {
            turn: set,
            shift: ankle - set * self.ankle,
        };
        let flat = Quat::from_rotation_y(foot.turn) * Quat::from_rotation_z(-foot.curl);
        [
            Swing::between(self.hip, self.knee, hip, knee),
            Swing::between(self.knee, self.ankle, knee, ankle),
            under,
            Swing {
                turn: flat,
                shift: under.apply(self.ball) - flat * self.ball,
            },
        ]
    }
}

/// How thick a leg is (m) at its hip, its knee and its ankle.
#[derive(Clone, Copy, Debug)]
pub struct Girth {
    pub hip: f32,
    pub knee: f32,
    pub ankle: f32,
}

/// A leg being built: its joints and its pieces, each round at both ends so that a bent joint
/// never opens.
pub struct Leg {
    limb: Limb,
    pub thigh: Builder,
    pub shin: Builder,
    pub foot: Builder,
    pub toes: Builder,
    /// Its claws, nails or hooves: on its toes if those are apart from the foot.
    pub claws: Builder,
}

impl Leg {
    pub fn new(limb: Limb, girth: Girth) -> Self {
        let [mut thigh, mut shin] = [Builder::default(), Builder::default()];
        oval(&mut thigh, limb.hip, Vec3::splat(girth.hip));
        taper(&mut thigh, limb.hip, limb.knee, girth.hip, girth.knee);
        oval(&mut thigh, limb.knee, Vec3::splat(1.06 * girth.knee));
        taper(
            &mut shin,
            limb.knee,
            limb.ankle,
            0.97 * girth.knee,
            girth.ankle,
        );
        oval(&mut shin, limb.ankle, Vec3::splat(1.04 * girth.ankle));
        Self {
            thigh,
            shin,
            ..Self::bare(limb)
        }
    }

    /// A leg with nothing on its joints yet.
    pub fn bare(limb: Limb) -> Self {
        Self {
            limb,
            thigh: Builder::default(),
            shin: Builder::default(),
            foot: Builder::default(),
            toes: Builder::default(),
            claws: Builder::default(),
        }
    }

    pub fn limb(&self) -> &Limb {
        &self.limb
    }

    /// Adds its pieces to `model` in the colours of its skin and its claws.
    pub fn onto(self, model: &mut Model, skin: [u8; 3], claw: [u8; 3]) {
        self.feathered(model, skin, skin, claw);
    }

    /// The same, its thigh in the colour of the body's `coat`.
    pub fn feathered(self, model: &mut Model, coat: [u8; 3], skin: [u8; 3], claw: [u8; 3]) {
        use Bone::*;
        let tips = if self.toes.is_empty() { Foot } else { Toes };
        for (piece, colour, bone) in [
            (self.thigh, coat, Thigh),
            (self.shin, skin, Shin),
            (self.foot, skin, Foot),
            (self.toes, skin, Toes),
            (self.claws, claw, tips),
        ] {
            if !piece.is_empty() {
                model.push((painted(piece, colour), Motion::Leg(self.limb, bone)));
            }
        }
    }
}

/// The legs of `model`, hind legs first.
pub fn limbs(motions: impl IntoIterator<Item = Motion>) -> Vec<Limb> {
    let mut all: Vec<Limb> = motions
        .into_iter()
        .filter_map(|m| match m {
            Motion::Leg(limb, Bone::Thigh) | Motion::Feed(Arm::Upper, limb) => Some(limb),
            _ => None,
        })
        .collect();
    all.sort_by(|a, b| {
        let key = |l: &Limb| (l.hip.x, l.hip.z);
        key(a).partial_cmp(&key(b)).expect("joints are finite")
    });
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMB: Limb = Limb {
        hip: Vec3::new(0., 1.85, 0.34),
        knee: Vec3::new(0.42, 1.22, 0.42),
        ankle: Vec3::new(-0.22, 0.62, 0.4),
        ball: Vec3::new(0.08, 0., 0.4),
    };

    #[test]
    fn a_leg_at_rest_does_not_move() {
        for bone in LIMB.bones(LIMB.at_rest()) {
            for p in [LIMB.hip, LIMB.knee, LIMB.ankle, LIMB.ball] {
                assert!(bone.apply(p).distance(p) < 1e-4);
            }
        }
    }

    #[test]
    fn joints_hold_and_the_ball_stays_where_it_is_put() {
        for i in -8..=8 {
            for j in 0..4 {
                let foot = Footing {
                    ball: LIMB.ball + Vec3::new(0.1 * i as f32, 0.08 * j as f32, 0.),
                    turn: 0.05 * i as f32,
                    tip: 0.1 * j as f32,
                    curl: 0.05 * j as f32,
                    give: 0.,
                };
                let [thigh, shin, set, toes] = LIMB.bones(foot);
                assert!(thigh.apply(LIMB.hip).distance(LIMB.hip) < 1e-4);
                assert!(thigh.apply(LIMB.knee).distance(shin.apply(LIMB.knee)) < 1e-3);
                assert!(shin.apply(LIMB.ankle).distance(set.apply(LIMB.ankle)) < 1e-3);
                assert!(set.apply(LIMB.ball).distance(foot.ball) < 1e-3, "{i} {j}");
                assert!(toes.apply(LIMB.ball).distance(foot.ball) < 1e-3, "{i} {j}");
                // The knee never folds the other way.
                let shank = (shin.apply(LIMB.ankle) - LIMB.hip).normalize();
                let knee = thigh.apply(LIMB.knee) - LIMB.hip;
                assert!(knee.reject_from_normalized(shank).x > 0.);
            }
        }
    }

    #[test]
    fn a_leg_that_gives_reaches_farther_and_no_farther_than_it_may() {
        let far = |give| Footing {
            ball: LIMB.ball + Vec3::X * 1.6,
            give,
            ..LIMB.at_rest()
        };
        let sole = |give| LIMB.bones(far(give))[2].apply(LIMB.ball);
        let short = far(0.).ball.distance(sole(0.));
        assert!(short > 0.15, "{short}");
        assert!((short - far(0.1).ball.distance(sole(0.1)) - 0.1).abs() < 1e-3);
        assert!(far(0.6).ball.distance(sole(0.6)) < 1e-3);
        let hip = LIMB.bones(far(0.1))[0].apply(LIMB.hip);
        assert!((hip.distance(LIMB.hip) - 0.1).abs() < 1e-3);
        assert!(LIMB.reach(0.05, 0.1) > LIMB.reach(0.05, 0.) + 0.1);
    }

    #[test]
    fn a_foot_out_of_reach_leaves_the_ground_rather_than_the_leg() {
        let far = Footing {
            ball: LIMB.ball + Vec3::X * 4.,
            ..LIMB.at_rest()
        };
        let [_, shin, set, _] = LIMB.bones(far);
        assert!(shin.apply(LIMB.ankle).distance(set.apply(LIMB.ankle)) < 1e-3);
        assert!(set.apply(LIMB.ball).x < 2.);
    }
}
