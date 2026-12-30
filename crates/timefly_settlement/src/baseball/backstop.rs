//! The backstop behind home plate: chain link between tall posts, across the corner and a little
//! way along both sides of the field, to keep the ball off whoever is behind.

use bevy_math::{Vec2, Vec3};

use super::Diamond;
use crate::courts::{Part, Parts, STEEL};
use crate::playgrounds::SINK_M;

/// How high it is, and how far (m) it goes on past home along each line, full size.
const HIGH_M: f32 = 4.4;
const WINGS_M: f32 = 7.0;
/// How far (m) behind home it is at most, and inside the field's edge.
const BACK_M: f32 = 5.6;
const INSIDE_M: f32 = 0.3;
/// Its posts' distance apart at most (m).
const PANEL_M: f32 = 2.6;
/// The rails across it: at the top, and between that and the ground.
const RAILS: [f32; 3] = [0.36, 0.68, 1.0];

/// Where it turns and ends, from the third-base side round to the first.
fn corners(diamond: &Diamond) -> [Vec2; 4] {
    let back = (diamond.behind_m - INSIDE_M).min(BACK_M);
    let (wing, cut) = (WINGS_M * diamond.scale, 0.35 * back);
    [(-back, wing), (-back, -cut), (-cut, -back), (wing, -back)].map(|(a, b)| Diamond::at(a, b))
}

/// Its model about home plate, over the ground (m, from that at home) that `ground` gives.
pub fn model(diamond: &Diamond, ground: impl Fn(Vec2) -> f32) -> Vec<Part> {
    let mut parts = Parts::default();
    let part = parts.of(STEEL);
    let high = HIGH_M * (0.4 + 0.6 * diamond.scale);
    let at = |p: Vec2, y: f32| Vec3::new(p.x, ground(p) + y, p.y);
    let mut gone = 0.0;
    let corners = corners(diamond);
    for (side, ends) in corners.windows(2).enumerate() {
        let (from, to) = (ends[0], ends[1]);
        let long = from.distance(to);
        let n = (long / PANEL_M).ceil() as usize;
        let post = |k: usize| from.lerp(to, k as f32 / n as f32);
        for k in usize::from(side > 0)..=n {
            part.solid
                .prism(at(post(k), -SINK_M), at(post(k), high), 0.045);
        }
        for k in 0..n {
            let (a, b) = (post(k), post(k + 1));
            for rail in RAILS {
                part.solid
                    .prism(at(a, rail * high), at(b, rail * high), 0.026);
            }
            let sheet = [at(a, 0.03), at(b, 0.03), at(b, high), at(a, high)];
            let along = [k, k + 1].map(|k| gone + k as f32 / n as f32 * long);
            part.mesh.sheet(sheet, along, true);
        }
        gone += long;
    }
    parts.0
}
