//! The old towns of Arabia: towers of mud and brick in Yemen, the sanctuary of Marib, the houses of
//! coral in Jeddah, mud palaces in the oases, a tomb cut into a lone rock and a caravan town.
use super::*;
use crate::world::levant_kit::acre::palm;
pub(super) use timefly_landmarks_kit::world::masonry::arabia::pane;
pub(super) use timefly_landmarks_kit::world::masonry::arabia::ring;
pub(super) use timefly_landmarks_kit::world::masonry::arabia::worn_wall;

mod barran;
mod faw;
mod hegra;
mod hofuf;
mod nasseef;
mod salwa;
mod salwa_units;
mod sanaa;
mod shibam;
mod shibam_houses;
mod zabid;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "sanaa-tower-houses" => sanaa::quarter(s),
        "shibam" => shibam::town(s),
        "zabid-great-mosque" => zabid::mosque(s),
        "barran-temple" => barran::temple(s),
        "nasseef-house" => nasseef::house(s),
        "salwa-palace" => salwa::palace(s),
        "qasr-al-farid" => hegra::tomb(s),
        "qaryat-al-faw" => faw::market(s),
        "qasr-ibrahim" => hofuf::fort(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The dust of the towns, the mud of their walls, and the white of gypsum and lime.
pub(super) const DUST: Colour = [188, 164, 126];
pub(super) const CLAY: Colour = [182, 146, 104];
pub(super) const GYPSUM: Colour = [232, 226, 212];

/// The four sides of a house `[l, w]` about the origin that narrows by the share `lean` over its
/// height `h`: calls `f` with each side's way out, its length, and how far out it is at a height.
fn sides(
    [l, w]: [f32; 2],
    h: f32,
    lean: f32,
    mut f: impl FnMut(usize, Vec2, f32, &dyn Fn(f32) -> f32),
) {
    for (i, out) in [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X]
        .into_iter()
        .enumerate()
    {
        let (long, deep) = if i < 2 { (l, w) } else { (w, l) };
        f(i, out, long, &|y| 0.5 * deep * (1. - lean * y / h));
    }
}
