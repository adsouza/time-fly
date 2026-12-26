//! Ottoman towns and the old Balkans: mosques of domes and of wooden pillars, steep towns of white
//! houses, a castle and a bridge, a field of carved stones, and churches of the Byzantine kind.
use super::*;
use crate::world::persia_later::arabia::pane;
use crate::world::persia_later::gulf::{each_side, rampart};
use crate::world::persia_later::maghreb::{WAYS, hillside};

mod berat;
mod beysehir;
mod bursa;
mod drina;
mod gjirokastra;
mod gracanica;
mod kaneo;
mod kotor;
mod radimlja;
mod safranbolu;
mod sopocani;
mod studenica;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bursa-ulu-cami" => bursa::mosque(s),
        "safranbolu-houses" => safranbolu::town(s),
        "esrefoglu-mosque" => beysehir::mosque(s),
        "mehmed-pasa-bridge" => drina::bridge(s),
        "berat-mangalem" => berat::quarter(s),
        "gjirokastra-castle" => gjirokastra::castle(s),
        "kaneo-church" => kaneo::church(s),
        "radimlja-stecci" => radimlja::field(s),
        "kotor-cathedral" => kotor::cathedral(s),
        "sopocani-monastery" => sopocani::monastery(s),
        "studenica-monastery" => studenica::monastery(s),
        "gracanica-monastery" => gracanica::church(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const CLAY: Colour = [172, 92, 62];
const LEAD: Colour = [128, 138, 144];
const LIME: Colour = [234, 230, 218];
const BEAM: Colour = [104, 76, 52];
const RUBBLE: Colour = [162, 150, 130];
const GRASS: Colour = [118, 128, 72];
const PALE_STONE: Colour = [212, 202, 178];

/// A roof with four slopes over `[x, z, l, w]`, standing out half a metre from the walls.
pub(super) fn hip(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
    let (l, w) = (l + 1., w + 1.);
    let cap = [(l - w).max(0.1), (w - l).max(0.1)];
    s.block(c, [x, z, l, w], eaves, eaves + 0.14);
    s.taper(c, [x, z, l, w], eaves + 0.14, eaves + rise, cap);
}

/// A roof with two slopes whose ridge runs along `x`.
pub(super) fn saddle(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
    s.taper(
        c,
        [x, z, l + 0.5, w + 0.7],
        eaves,
        eaves + rise,
        [l + 0.5, 0.1],
    );
}

/// A small dome on a drum of eight sides with a window in each: `[r, lo, hi, tip]`.
fn lantern(s: &mut Site, wall: Colour, roof: Colour, p: Vec2, [r, lo, hi, tip]: [f32; 4]) {
    let n = s.steps(16, 8, 8);
    s.post(wall, p, &[(r, lo), (r, hi)], n);
    let rise = tip - hi;
    let cap = [
        (1.14 * r, hi - 0.1),
        (1.1 * r, hi + 0.1 * rise),
        (0.78 * r, hi + 0.62 * rise),
        (0.36 * r, hi + 0.92 * rise),
        (0., tip),
    ];
    s.post(roof, p, &cap, n);
    for i in 0..s.steps(8, 8, 0) {
        let way = radial(i, 8);
        let at = point(p + way * r, lo + 0.22 * (hi - lo));
        pane(s, NIGHT, at, way, [0.28 * r, 0.6 * (hi - lo)]);
    }
}

/// The round end of a church, half of it sunk in the wall behind, under half a cone.
fn apse(s: &mut Site, wall: Colour, roof: Colour, p: Vec2, [r, top]: [f32; 2]) {
    let n = s.steps(16, 10, 6);
    s.post(wall, p, &[(r, 0.), (r, top)], n);
    s.post(roof, p, &[(1.1 * r, top - 0.05), (0., top + 0.6 * r)], n);
}

/// A thin cross on a small ball.
fn cross(s: &mut Site, p: Vec2, y: f32, h: f32) {
    let c = [206, 172, 84];
    s.beam(c, point(p, y - 0.2), point(p, y + h), 0.05 * h);
    let arm = Vec3::X * 0.3 * h;
    let at = point(p, y + 0.66 * h);
    s.beam(c, at - arm, at + arm, 0.05 * h);
}

/// A minaret like a pencil: a square foot, a slim shaft, a balcony and a tall lead point.
fn pencil(s: &mut Site, c: Colour, p: Vec2, [r, h]: [f32; 2], capped: bool) {
    let n = s.steps(14, 9, 6);
    s.block(c, [p.x, p.y, 2.5 * r, 2.5 * r], 0., 0.24 * h);
    s.post(
        c,
        p,
        &[(1.25 * r, 0.24 * h), (r, 0.3 * h), (0.94 * r, 0.7 * h)],
        n,
    );
    s.post(
        c,
        p,
        &[
            (0.94 * r, 0.665 * h),
            (1.6 * r, 0.7 * h),
            (1.6 * r, 0.735 * h),
        ],
        n,
    );
    s.post(c, p, &[(0.76 * r, 0.7 * h), (0.76 * r, 0.83 * h)], n);
    if capped {
        s.post(
            LEAD,
            p,
            &[(0.95 * r, 0.83 * h), (0.5 * r, 0.92 * h), (0., h)],
            n,
        );
    }
}

/// The colours of a house: its lower walls, the upper ones, and its shutters and timbers.
#[derive(Clone, Copy)]
struct Look {
    foot: Colour,
    wall: Colour,
    wood: Colour,
}

/// A house of the Ottoman kind: a stone foot, one or two floors that stand out over the street with
/// a row of windows on every side, and a wide low roof. `[x, z, l, w]`, turned by `turn`.
fn konak(s: &mut Site, look: Look, [x, z, l, w]: [f32; 4], turn: f32, [lo, foot, top]: [f32; 3]) {
    s.placed(Vec2::new(x, z), turn, |s| {
        s.block(look.foot, [0., 0., l, w], (lo - 4.).max(0.), lo + foot);
        s.block(look.wall, [0., 0., l + 1., w + 1.], lo + foot, lo + top);
        hip(
            s,
            CLAY,
            [0., 0., l + 1., w + 1.],
            lo + top,
            0.2 * l.min(w) + 0.4,
        );
        if !s.near() {
            return;
        }
        let door = arch(1.7, 2.5, false, s.steps(4, 2, 1));
        s.relief(
            look.wood,
            Vec3::new(0.18 * l, lo.max(LOW), 0.5 * w),
            Vec2::Y,
            &door,
            0.08,
        );
        let floors = ((top - foot) / 2.7).round().max(1.) as usize;
        let high = (top - foot) / floors as f32;
        for f in 0..floors {
            let y = lo + foot + high * f as f32;
            s.block(look.wood, [0., 0., l + 1.14, w + 1.14], y - 0.1, y + 0.12);
            windows(s, look.wood, [l + 1., w + 1.], y + 0.3 * high, 0.56 * high);
        }
    });
}

/// Rows of tall windows with frames, on all four sides of a block about the origin.
fn windows(s: &mut Site, frame: Colour, [l, w]: [f32; 2], y: f32, h: f32) {
    for (i, out) in WAYS.into_iter().enumerate() {
        let (long, deep) = if i % 2 == 0 { (w, l) } else { (l, w) };
        let n = (long / 2.).floor().max(1.) as usize;
        let across = out.perp();
        for k in 0..n {
            let u = long * ((k as f32 + 0.5) / n as f32 - 0.5);
            let at = point(out * 0.5 * deep + across * u, y);
            pane(s, frame, at, out, [1.05, h]);
            if s.full() {
                let lift = point(out * 0.04, 0.1);
                pane(s, NIGHT, at + lift, out, [0.8, h - 0.2]);
            }
        }
    }
}
