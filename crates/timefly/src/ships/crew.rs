//! The people who row and pole the boats of the boating places ([`super::craft`]): what they wear
//! and how they hold themselves. Each boat has one of several who may work it, and their heads
//! turn to the fly ([`crate::people`]).

use std::collections::HashMap;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_geom::people::figure::{self, Bone, Clothes, LEG_M, Pose};
use timefly_geom::people::shape::Torso;
use timefly_geom::people::{Folk, Head, Headgear, Layers, Look};

use super::craft::{Motion, What};
use super::{ShipAssets, ShipStroke};
use crate::people::{daylit, head_on};

/// How many people a place aboard is filled from.
const FOLK: u64 = 16;

/// What a rower wears, and who they may be.
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub clothes: Clothes,
    pub worn: Headgear,
    pub folk: Folk,
}

/// How someone holds themselves aboard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Post {
    /// On their feet.
    Standing,
    /// On a thwart, the floor this far (m) over their hips: less than 0.
    Sitting { floor_m: f32 },
}

/// Someone who works a boat.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    dress: Dress,
    post: Post,
    /// Whether their place is ahead of the middle: two aboard one boat are at its two ends.
    ahead: bool,
}

/// A part of them that moves by itself, modelled facing ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Someone who stands, but for their arms, about their feet.
    Standing,
    /// The legs of someone who sits, and the rest of them, both about the hips.
    Legs,
    Trunk,
    /// Half of either arm of theirs.
    Arm(Bone),
}

impl Hand {
    pub fn new(dress: Dress, post: Post, at: Vec3) -> Self {
        let ahead = at.x > 0.0;
        Hand { dress, post, ahead }
    }

    fn seed(&self, who: u64) -> u64 {
        2 * (who % FOLK) + u64::from(self.ahead) + 0xb0a7
    }

    fn look(&self, who: u64) -> Look {
        Look::new(self.seed(who), self.dress.folk)
    }

    /// The trunk of the `who`th of those who may work it, from where they are modelled.
    fn torso(&self, look: &Look) -> Torso {
        let up_m = 0.51 * look.tall();
        match self.post {
            Post::Standing => standing(up_m).torso(look.build),
            Post::Sitting { .. } => {
                let hips = Vec3::NEG_Y * 0.04;
                Torso::new(hips, hips + Vec3::new(0.03, up_m, 0.0), 1.0, look.build)
            }
        }
    }

    /// Where their shoulder on `side` is (1 their right).
    pub fn shoulder(&self, who: u64, side: f32) -> Vec3 {
        self.torso(&self.look(who)).shoulder(side)
    }

    /// Their `part`, with their head if it has one, if the boat has the `who`th of those who may
    /// work it.
    pub fn part(&self, part: Part, who: u64) -> (Mesh, Option<Head>) {
        let look = self.look(who);
        let clothes = &self.dress.clothes;
        let torso = self.torso(&look);
        let mut l = Layers::default();
        match part {
            Part::Standing => {
                l = figure::armless(&look, clothes, &standing(0.51 * look.tall()));
            }
            Part::Trunk => figure::trunk(&mut l, &torso, clothes),
            Part::Legs => {
                let floor_m = match self.post {
                    Post::Standing => -LEG_M,
                    Post::Sitting { floor_m } => floor_m,
                };
                for side in [-1.0, 1.0] {
                    let hip = Vec3::Z * side * 0.088;
                    let ankle = Vec3::new(0.7, floor_m + 0.09, side * 0.12);
                    let dress = (clothes, look.skin());
                    figure::leg(&mut l, hip, ankle, Vec3::Y, 1.0, dress);
                }
            }
            Part::Arm(bone) => figure::bone(&mut l, bone, 1.0, (clothes, look.skin())),
        }
        let head = matches!(part, Part::Standing | Part::Trunk)
            .then(|| Head::new(look, self.dress.worn, torso.neck, self.seed(who)));
        (l.mesh(), head)
    }
}

/// Someone on their feet, one ahead of the other, leaning a little into the oar.
fn standing(up_m: f32) -> Pose {
    let hips = Vec3::new(0.02, 0.9, 0.0);
    Pose {
        hips,
        neck: hips + Vec3::new(0.06, up_m, 0.0),
        // Their arms move by themselves.
        hands: [Vec3::ZERO; 2],
        ankles: [Vec3::new(-0.2, 0.07, -0.1), Vec3::new(0.2, 0.07, 0.1)],
        knees: Vec3::X,
        size: 1.0,
    }
}

/// A part of someone aboard a boat of this vessel, the `limb`th of its crew's: it is modelled once
/// it is there ([`draw_crews`]).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Aboard {
    pub vessel: usize,
    pub limb: usize,
    pub who: u64,
}

/// Someone's part that has yet to be modelled.
type New = (
    Entity,
    &'static Aboard,
    &'static VisibilityRange,
    &'static RenderLayers,
    &'static mut ShipStroke,
);

type Shapes = HashMap<(usize, usize, u64), (Handle<Mesh>, Option<Head>)>;

/// Draws those who have come aboard since, each like all who look the same in the same boats.
pub(super) fn draw_crews(
    mut commands: Commands,
    mut new: Query<New, Without<Mesh3d>>,
    assets: Option<Res<ShipAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shapes: Local<Shapes>,
) {
    let Some(assets) = assets else {
        return;
    };
    for (entity, aboard, range, layers, mut stroke) in &mut new {
        let who = aboard.who % FOLK;
        let Some(what) = assets.crewman(aboard.vessel, aboard.limb) else {
            continue;
        };
        // Their shoulders are where they are on this body.
        if let (What::Body(hand, _), ShipStroke::Crew(Motion::Arm(arm))) = (what, &mut *stroke) {
            arm.shoulder = hand.shoulder(who, arm.side);
        }
        let shape = shapes.entry((aboard.vessel, aboard.limb, who));
        let (mesh, head) = shape.or_insert_with(|| {
            let (mesh, head) = what.mesh(who);
            (meshes.add(mesh), head)
        });
        commands.entity(entity).try_insert(Mesh3d(mesh.clone()));
        if let Some(head) = *head {
            commands.spawn((
                head_on(entity, head),
                daylit(),
                range.clone(),
                layers.clone(),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ships::craft::craft;
    use crate::ships::meshes::triangle_count;
    use timefly_core::maritime::shipped_table;

    fn crew() -> Vec<(String, Hand, Part)> {
        let boats = shipped_table().types.iter();
        let boats = boats.filter_map(|t| Some((t.id.clone(), craft(&t.id, &t.hull)?)));
        let mut all = Vec::new();
        for (id, craft) in boats {
            for limb in craft.crew {
                if let What::Body(hand, part) = limb.what {
                    all.push((id.clone(), hand, part));
                }
            }
        }
        all
    }

    /// Everyone aboard has one head and a light body, and no two in a row look alike.
    #[test]
    fn every_boat_is_worked_by_one_of_many() {
        let mut heads = 0;
        for (id, hand, part) in crew() {
            let mut looks = Vec::new();
            for who in 0..FOLK {
                let (mesh, head) = hand.part(part, who);
                assert!(triangle_count(&mesh) < 2_600, "{id}: {part:?}");
                assert_eq!(head.is_some(), matches!(part, Part::Standing | Part::Trunk));
                looks.extend(head.map(|h| h.look));
            }
            heads += usize::from(!looks.is_empty());
            assert!(looks.windows(2).all(|w| w[0] != w[1]), "{id}");
        }
        assert!(heads >= 10, "{heads}");
    }
}
