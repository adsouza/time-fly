//! The old towns of Arabia: towers of mud and brick in Yemen, the sanctuary of Marib, the houses of
//! coral in Jeddah, mud palaces in the oases, a tomb cut into a lone rock and a caravan town.
use super::*;
use crate::world::levant_kit::acre::palm;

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

/// A flat patch, `[wide, high]`, on a wall at `at`, the middle of its foot, that looks along `out`.
pub(super) fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
    let across = point(out.perp() * 0.5 * wide, 0.);
    let up = Vec3::Y * high;
    let a = at + point(out * 0.06, 0.);
    let part = s.m.part(c);
    face(
        part,
        &[a - across, a + across, a + across + up, a - across + up],
        point(out, 0.),
    );
}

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

/// Lumps of an old mud wall from `a` to `b`, `t` thick and between `low` and `high`.
pub(super) fn worn_wall(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    t: f32,
    [low, high]: [f32; 2],
    seed: usize,
) {
    let way = b - a;
    let long = way.length();
    let n = ((long / 5.) as usize).clamp(1, s.steps(9, 4, 2));
    s.placed(0.5 * (a + b), way.y.atan2(way.x), |s| {
        for i in 0..n {
            let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
            let h = low + (high - low) * spread(seed * 13 + i * 7);
            let l = long / n as f32 + 0.05;
            s.taper(c, [u, 0., l, t], 0., h, [0.94 * l, 0.7 * t]);
        }
    });
}

/// A roofed ring over `whole` with an open `court`, both `[x, z, l, w]`.
pub(super) fn ring(s: &mut Site, c: Colour, whole: [f32; 4], court: [f32; 4], [lo, hi]: [f32; 2]) {
    let edge = |[x, z, l, w]: [f32; 4]| [x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w];
    let [x0, x1, z0, z1] = edge(whole);
    let [a0, a1, b0, b1] = edge(court);
    for [x0, x1, z0, z1] in [
        [x0, x1, z0, b0],
        [x0, x1, b1, z1],
        [x0, a0, b0, b1],
        [a1, x1, b0, b1],
    ] {
        let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0];
        s.block(c, at, lo, hi);
    }
}
