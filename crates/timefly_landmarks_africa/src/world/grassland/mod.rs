//! Savannas: a lot of grass, and somebody large standing in it, wondering what you want.
use super::moons::{folk, odd, tone};
use super::*;

pub(super) mod beasts;
mod places;
mod rocks;
mod shores;

/// The top of any flat thing that lies on a pad, clear of the pad.
pub(super) const LOW: f32 = 0.64;
pub(super) const LIME: Colour = [238, 232, 218];
pub(super) const OAK: Colour = [112, 88, 66];
pub(super) const THATCH: Colour = [172, 146, 98];
const GRASS: Colour = [176, 160, 98];
const WATER: Colour = [112, 134, 128];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "moru-gong-rock" => rocks::gong(s),
        "manovo-koumbala" => rocks::koumbala(s),
        "selous-grave" => places::grave(s),
        "great-nile-migration" => places::migration(s),
        "comoe-station" => places::station(s),
        "central-island-craters" => shores::craters(s),
        "bogoria-geysers" => shores::geysers(s),
        "pendjari-waterhole" => shores::waterhole(s),
        "niokolo-simenti" => shores::simenti(s),
        "djoudj-pelicans" => shores::pelicans(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// From 0 at `a` to 1 at `b`, without a corner at either end.
pub(super) fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Ground as high as `high` says, in an oval, with its edge tucked in. `paint` gets the place, how high it
/// is and how steep.
pub(super) fn ground(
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
pub(super) fn crown(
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

/// Dry grass that isn't all one colour.
fn grass(p: Vec2) -> Colour {
    let k = (0.061 * p.x + 0.8 * (0.043 * p.y).sin()).sin() + (0.083 * p.y).cos();
    tone(GRASS, (7. * k) as i32)
}

/// A flat-topped thorn tree.
fn acacia(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(OAK, p, &[(0.05 * h, lo - 0.4), (0.03 * h, lo + 0.8 * h)], 5);
    for (r, y) in [(0.62, 0.74), (0.46, 0.86)] {
        s.post(
            [122, 136, 78],
            p,
            &[
                (0.3 * r * h, lo + y * h),
                (r * h, lo + (y + 0.07) * h),
                (0.7 * r * h, lo + (y + 0.13) * h),
                (0., lo + (y + 0.15) * h),
            ],
            8,
        );
    }
}

/// A tent for one, or for two who get on.
pub(super) fn tent(s: &mut Site, c: Colour, p: Vec2, lo: f32) {
    s.ridged(c, [p.x, p.y, 3.4, 2.6], lo - 0.1, 2.);
}

/// A round hut with a thatched hat.
pub(super) fn hut(s: &mut Site, p: Vec2, lo: f32, r: f32) {
    s.post([206, 178, 138], p, &[(r, lo - 0.3), (r, lo + 2.3)], 10);
    s.post(
        THATCH,
        p,
        &[(1.35 * r, lo + 1.9), (0., lo + 2.3 + 1.2 * r)],
        10,
    );
}
