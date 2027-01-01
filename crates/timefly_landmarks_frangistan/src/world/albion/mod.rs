//! Britain and Ireland's cathedrals, a very long curved house, a pagoda in a garden, a castle on a
//! plug, a dish for listening to stars, a ring of stones, and two islands where people really shouldn't
//! have been able to live.
use super::france::church::{Church, Look};
use super::france::fronts::{corners, tone};
use super::france::{COPPER, DARK, FLAGS, GOLD, LEAD, LOW, OAK, SLATE, TURF};
use super::france_range::{Range, Top, Walls};
use super::hansa::PANE;
use super::lowlands::tree;
use super::rus::SIDES;
use super::sund::{folk, glaze};
use super::svea::sheep;
use super::*;
use crate::world::facade::bays;

mod churches;
mod houses;
mod islands;
mod rocks;

/// Caen stone, that came over on a boat; the north's brown sandstone; and Bath's own, like toast.
const CAEN: Colour = [216, 206, 182];
const MOOR: Colour = [178, 160, 128];
const BATH: Colour = [222, 200, 154];
const CLEAR: [Colour; 2] = [[196, 210, 216], [214, 204, 172]];
const ROCK: Colour = [128, 122, 114];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "canterbury-cathedral" => churches::canterbury(s),
        "durham-cathedral" => churches::durham(s),
        "fountains-abbey" => churches::fountains(s),
        "blenheim-palace" => houses::blenheim(s),
        "kew-pagoda" => houses::pagoda(s),
        "bath-royal-crescent" => houses::crescent(s),
        "edinburgh-castle" => rocks::edinburgh(s),
        "lovell-telescope" => rocks::lovell(s),
        "ring-of-brodgar" => rocks::brodgar(s),
        "skellig-michael" => islands::skellig(s),
        "st-kilda-village" => islands::kilda(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A smooth step from nought at `a` to one at `b`.
pub(super) fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A number between nought and one that's always the same for the same `i`.
fn odd(i: usize) -> f32 {
    ((i as f32 * 12.9898).sin() * 43_758.547).rem_euclid(1.)
}

fn wobble(p: Vec2, a: f32, b: f32) -> f32 {
    (a * p.x + 1.3 * (b * p.y).sin()).sin() * (b * p.y + 1.1 * (a * p.x).cos()).cos()
}

pub(super) fn mix(a: Colour, b: Colour, t: f32) -> Colour {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| (f32::from(a[i]) + t * (f32::from(b[i]) - f32::from(a[i]))) as u8)
}

/// A square church tower at `p`, `half` out: windows with points on every side in `rows` (their feet and heights),
/// and a pinnacle on each corner, `tip` high.
fn tower(s: &mut Site, c: Colour, p: Vec2, half: f32, [lo, hi, tip]: [f32; 3], rows: &[[f32; 2]]) {
    s.block(c, [p.x, p.y, 2. * half, 2. * half], lo, hi);
    for v in SIDES {
        for &[y, h] in rows {
            for t in bays(1.7 * half, 2) {
                s.light(
                    DARK,
                    point(p + (half + 0.02) * v + t * v.perp(), y),
                    v,
                    [0.52 * half, h],
                    true,
                );
            }
        }
        if s.near() {
            for &[y, _] in rows {
                let q = p + (half + 0.1) * v;
                let along = half * v.perp();
                s.walling(tone(c, 10), [q - along, q + along], 0.4, [y - 1.1, y - 0.6]);
            }
            let q = p + (half - 0.3) * v;
            let along = half * v.perp();
            s.merlons(c, [q - along, q + along], hi, 2.2, [1.2, 1.3, 0.6]);
        }
    }
    corners(s, tone(c, 8), p, half, 0.3 * half, [lo, hi + 0.5, tip]);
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
    let inside = |p: &Vec2| (*p / half).length() < 0.98;
    let peak = (0..=cells[0])
        .flat_map(|i| (0..=cells[1]).map(move |k| Vec2::new(i as f32, k as f32) * step - half))
        .filter(inside)
        .max_by(|a, b| high(*a).total_cmp(&high(*b)));
    let Some(p) = peak else { return };
    let r = 2. * step.max_element();
    let low = (0..8)
        .map(|i| high(p + r * Vec2::from_angle(i as f32 * PI / 4.)))
        .fold(high(p), f32::min);
    s.post(c(p), p, &[(r, low), (0., high(p))], 8);
}
