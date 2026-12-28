//! The Sphere: a ball 157 m across that stands 112 m high, so its lowest third is cut off by the
//! ground (<https://en.wikipedia.org/wiki/Sphere_(venue)>). All of it is one screen.
use super::*;
use timefly_landmarks_kit::models::SCREEN_RADIUS_M;

const HEIGHT_M: f32 = 112.;
/// The dark between the lights.
const UNLIT: Colour = [18, 18, 22];

pub(super) fn build(s: &mut Site) {
    let middle = HEIGHT_M - SCREEN_RADIUS_M;
    let foot = (-middle / SCREEN_RADIUS_M).asin();
    let rows = s.steps(36, 24, 12);
    let profile: Vec<(f32, f32)> = (0..=rows)
        .map(|i| {
            let up = foot + (0.5 * PI - foot) * i as f32 / rows as f32;
            (
                (SCREEN_RADIUS_M * up.cos()).max(0.),
                middle + SCREEN_RADIUS_M * up.sin(),
            )
        })
        .collect();
    let sides = s.steps(96, 64, 32);
    s.with_finish(Finish::Screen, |s| {
        timefly_landmarks_kit::castles::round(&mut s.m, UNLIT, Vec2::ZERO, &profile, sides);
    });
    // The paving it stands on.
    let edge = SCREEN_RADIUS_M * foot.cos();
    s.ring(PALE, Vec2::ZERO, [edge - 1., edge + 6.], 0., 0.6);
}
