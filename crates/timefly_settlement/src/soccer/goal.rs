//! The two goals on a soccer field: white posts, crossbar, rear stanchions, and square netting,
//! one on each goal line.

use bevy_math::{Vec2, Vec3};

use super::Pitch;
use crate::courts::{Part, Parts};
use crate::playgrounds::{Colour, SINK_M};

const GOAL_WHITE: Colour = [236, 236, 232];
/// The depth of the top net support as a share of the goal's ground depth.
const TOP_DEPTH: f32 = 0.42;
/// How far (m) above the turf the bottom frame sits, avoiding z-fighting with the painted line.
const BOTTOM_Y: f32 = 0.03;

/// Both goals in the `pitch`'s frame (origin at the practiced goal line centre, `+x` into the
/// field), over the ground (m, from that at the origin) that `ground` gives.
pub fn model(pitch: &Pitch, ground: impl Fn(Vec2) -> f32) -> Vec<Part> {
    let mut parts = Parts::default();
    let part = parts.of(GOAL_WHITE);
    let (hw, h, d) = pitch.goal_size();
    let top_d = TOP_DEPTH * d;
    let r_post = if pitch.small { 0.05 } else { 0.06 };
    let r_bar = 0.025;
    for (line_x, way) in [(0.0, 1.0), (pitch.length_m, -1.0)] {
        let at = |back: f32, y: f32, z: f32| {
            let p = Vec2::new(line_x - way * back, z);
            Vec3::new(p.x, ground(p) + y, p.y)
        };
        for z in [-hw, hw] {
            part.solid.prism(at(0.0, -SINK_M, z), at(0.0, h, z), r_post);
            part.solid
                .prism(at(0.0, BOTTOM_Y, z), at(d, BOTTOM_Y, z), r_bar);
            part.solid.prism(at(0.0, h, z), at(top_d, h, z), r_bar);
            part.solid.prism(at(top_d, h, z), at(d, BOTTOM_Y, z), r_bar);
            let side = [
                at(d, BOTTOM_Y, z),
                at(0.0, BOTTOM_Y, z),
                at(0.0, h, z),
                at(top_d, h, z),
            ];
            part.mesh.sheet(side, [0.0, d], false);
        }
        part.solid
            .prism(at(0.0, h, -hw - r_post), at(0.0, h, hw + r_post), r_post);
        part.solid
            .prism(at(d, BOTTOM_Y, -hw), at(d, BOTTOM_Y, hw), r_bar);
        let roof = [
            at(0.0, h, -hw),
            at(0.0, h, hw),
            at(top_d, h, hw),
            at(top_d, h, -hw),
        ];
        part.mesh.sheet(roof, [0.0, 2.0 * hw], false);
        let back = [
            at(d, BOTTOM_Y, -hw),
            at(d, BOTTOM_Y, hw),
            at(top_d, h, hw),
            at(top_d, h, -hw),
        ];
        part.mesh.sheet(back, [0.0, 2.0 * hw], false);
    }
    parts.0
}
