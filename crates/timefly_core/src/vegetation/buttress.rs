//! Buttress roots: the tall plank-like fins round the foot of many rainforest giants (kapoks,
//! tualangs, figs, dipterocarps), which brace a tree whose roots run shallow. One table for each
//! mesh variant of a [`ButtressTree`](super::kinds::PlantKind::ButtressTree), read by the mesh
//! builder (`timefly_plant_models::meshes`) and by the fly's colliders (`scene::obstacles`), so the fly stops
//! at the planks it sees and can slip between them.
//!
//! Real ones stand up to about 9 m tall, one to seven round a tree and most often three to five.
//! A tree of 40 m here shows planks 5–8 m tall that run out 5–7 m, above the
//! [`PLANT_EMBED`](super::place::PLANT_EMBED) share of it that stands in the ground.

use super::kinds::PLANT_VARIANTS;

/// The trunk's radius above its buttresses, as a share of the tree's height.
pub const TRUNK_RADIUS: f32 = 0.028;

/// One plank, every length a share of the tree's height, in the tree's own frame: its base is
/// the mesh's (sunk a little into the ground), its heading before the tree's yaw.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Buttress {
    /// The way it runs out from the trunk (radians, from `+x` toward `+z`).
    pub heading: f32,
    /// How far from the trunk's axis its toe lies.
    pub reach: f32,
    /// How high up the trunk it starts.
    pub height: f32,
    /// How far its toe swings sideways off the straight, toward `+heading`.
    pub bend: f32,
}

const fn b(heading: f32, reach: f32, height: f32, bend: f32) -> Buttress {
    Buttress {
        heading,
        reach,
        height,
        bend,
    }
}

/// Each variant's planks: unevenly spaced, no two alike.
const BUTTRESSES: [&[Buttress]; PLANT_VARIANTS] = [
    &[
        b(0.2, 0.169, 0.209, 0.025),
        b(1.35, 0.144, 0.165, -0.019),
        b(2.75, 0.175, 0.220, 0.015),
        b(3.95, 0.150, 0.182, 0.025),
        b(5.15, 0.163, 0.198, -0.025),
    ],
    &[
        b(0.5, 0.188, 0.231, -0.025),
        b(2.2, 0.156, 0.187, 0.022),
        b(3.6, 0.181, 0.220, 0.025),
        b(5.3, 0.163, 0.198, -0.015),
    ],
    &[
        b(0.1, 0.144, 0.165, 0.019),
        b(1.05, 0.163, 0.198, -0.025),
        b(2.2, 0.138, 0.160, 0.015),
        b(3.2, 0.169, 0.204, 0.025),
        b(4.25, 0.144, 0.171, -0.019),
        b(5.35, 0.163, 0.187, 0.025),
    ],
];

/// The planks round a tree of mesh `variant`.
pub fn buttresses(variant: usize) -> &'static [Buttress] {
    BUTTRESSES[variant.min(PLANT_VARIANTS - 1)]
}

/// How far from its axis a tree of mesh `variant` spreads its planks: the longest one's reach.
pub fn spread(variant: usize) -> f32 {
    buttresses(variant)
        .iter()
        .map(|b| b.reach)
        .fold(0.0, f32::max)
}

impl Buttress {
    /// The plank's top edge `t` of the way out (0 at the trunk's axis, 1 at the toe):
    /// `[x, y, z]`, sweeping down steeply by the trunk and running out low.
    pub fn edge(&self, t: f32) -> [f32; 3] {
        let (sin, cos) = self.heading.sin_cos();
        let (out, side) = (self.reach * t, self.bend * t * t);
        [
            cos * out - sin * side,
            self.height * (1.0 - t).max(0.0).powf(1.25),
            sin * out + cos * side,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vegetation::place::PLANT_EMBED;

    #[test]
    fn planks_are_as_tall_and_as_many_as_real_ones() {
        for v in 0..PLANT_VARIANTS {
            let planks = buttresses(v);
            assert!((3..=7).contains(&planks.len()), "variant {v}");
            // On a 40 m tree, above the ground it is sunk into.
            for p in planks {
                let shown = 40.0 * (p.height - PLANT_EMBED);
                assert!((4.0..=9.0).contains(&shown), "variant {v}: {shown} m");
                assert!(p.reach > 3.0 * TRUNK_RADIUS && p.reach <= spread(v));
            }
        }
    }

    #[test]
    fn a_planks_edge_falls_from_the_trunk_to_its_toe() {
        for p in (0..PLANT_VARIANTS).flat_map(buttresses) {
            let edge: Vec<[f32; 3]> = (0..=8).map(|i| p.edge(i as f32 / 8.0)).collect();
            assert_eq!(edge[0], [0.0, p.height, 0.0]);
            assert_eq!(edge[8][1], 0.0);
            let out = |e: &[f32; 3]| e[0].hypot(e[2]);
            assert!(out(&edge[8]) >= p.reach && out(&edge[8]) < 1.05 * p.reach);
            for w in edge.windows(2) {
                assert!(w[1][1] < w[0][1] && out(&w[1]) > out(&w[0]));
            }
            // Hollow: the middle hangs below the straight line from top to toe.
            assert!(edge[4][1] < 0.45 * p.height);
        }
    }
}
