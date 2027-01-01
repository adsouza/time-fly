//! Places where somebody very old is lying in the rock, and places next to them where somebody lived a bit
//! more lately. From all over the world, since stones don't mind.
use super::boreal::fir;
use super::spray::{odd, shore};
use super::virreinal::{LIME, OAK, PANE, folk, pane, tone};
use super::*;

mod africa;
mod badlands;
mod cliffs;
mod race;
mod south;
mod vaureal;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;
const BONE: Colour = [214, 202, 178];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "dinosaur-park-badlands" => badlands::badlands(s),
        "miguasha-cliff" => cliffs::miguasha(s),
        "joggins-cliffs" => cliffs::joggins(s),
        "cape-race-lighthouse" => race::light(s),
        "vaureal-falls" => vaureal::falls(s),
        "riversleigh-bluff" => south::bluff(s),
        "mungo-woolshed" => south::woolshed(s),
        "maotianshan-dig" => south::maotian(s),
        "venterskroon" => africa::village(s),
        "makhonjwa-cableway" => africa::cableway(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// From 0 at `a` to 1 at `b`, without a corner at either end.
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Ground as high as `high` says, in an oval, with its edge tucked in. `paint` gets the place, how high it
/// is and how steep.
fn ground(
    s: &mut Site,
    half: [f32; 2],
    cells: [usize; 2],
    high: impl Fn(Vec2) -> f32,
    paint: impl Fn(Vec2, f32, f32) -> Colour,
) {
    let v = Vec2::from(half);
    let tucked = |p: Vec2| {
        let k = 1. - ease(0.78, 0.98, (p / v).length());
        LOW * (2. * k - 1.) + k * high(p)
    };
    s.land(v, cells, tucked, |p, steep| {
        ((p / v).length() < 1.).then(|| paint(p, high(p), steep))
    });
    crown(s, v, cells, |p| paint(p, high(p), 0.), tucked);
}

/// The top of the land, put back on by hand: from far off every other corner's skipped, and it might be the
/// one that matters.
fn crown(
    s: &mut Site,
    half: Vec2,
    cells: [usize; 2],
    c: impl Fn(Vec2) -> Colour,
    high: impl Fn(Vec2) -> f32,
) {
    if s.full() {
        return;
    }
    let step = 2. * half / Vec2::new(cells[0] as f32, cells[1] as f32);
    let peak = (0..=cells[0])
        .flat_map(|i| (0..=cells[1]).map(move |k| Vec2::new(i as f32, k as f32) * step - half))
        .max_by(|a, b| high(*a).total_cmp(&high(*b)));
    let Some(p) = peak else { return };
    let r = 2. * step.max_element();
    let low = (0..8)
        .map(|i| high(p + r * Vec2::from_angle(i as f32 * PI / 4.)))
        .fold(high(p), f32::min);
    s.post(c(p), p, &[(r, low), (0., high(p))], 8);
}

/// A layer's colour, `y` up, out of `bands`, each `deep`.
fn layer(bands: &[Colour], y: f32, deep: f32) -> Colour {
    bands[(y.max(0.) / deep) as usize % bands.len()]
}
