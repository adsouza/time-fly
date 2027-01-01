//! Bulgaria and Byzantine Greece: striped churches with eight-sided towers, monasteries on rocks where
//! nobody else would build, a Roman drum with a minaret, and a chapel in a cliff.
use super::alps::ringed;
use super::danube::panes;
use super::france::fronts::cross;
use super::france::{DARK, FLAGS, GOLD, LOW, OAK};
use super::hansa::{PANE, TILES};
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;

mod asinou;
mod boyana;
mod ivanovo;
mod loukas;
mod mystras;
mod nessebar;
mod patmos;
mod rila;
mod rotunda;
mod simonopetra;
mod trinity;

const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
const LIME: Colour = [240, 237, 228];
const STONE: Colour = [206, 192, 162];
const BRICKS: Colour = [170, 96, 70];
const GRASS: Colour = [118, 140, 78];
const WOOD: Colour = [118, 86, 60];
const LEAD: Colour = [136, 142, 148];
const ROCK: Colour = [156, 148, 136];
const SCRUB: Colour = [106, 122, 78];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "rila-monastery" => rila::monastery(s),
        "boyana-church" => boyana::church(s),
        "ivanovo-rock-church" => ivanovo::cliff(s),
        "nessebar-pantocrator" => nessebar::church(s),
        "simonopetra-monastery" => simonopetra::monastery(s),
        "meteora-holy-trinity" => trinity::rock(s),
        "thessaloniki-rotunda" => rotunda::drum_of_galerius(s),
        "mystras-pantanassa" => mystras::church(s),
        "hosios-loukas" => loukas::monastery(s),
        "patmos-monastery" => patmos::monastery(s),
        "asinou-church" => asinou::church(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall of stone with thin rows of brick in it, `gap` metres apart.
fn banded(s: &mut Site, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2], gap: f32) {
    s.block(STONE, [x, z, l, w], lo, hi);
    let n = ((hi - lo) / gap) as usize;
    for i in 1..n {
        let y = lo + gap * i as f32;
        s.block(BRICKS, [x, z, l + 0.06, w + 0.06], y - 0.16, y + 0.16);
    }
}

/// A half-round apse in the same stripes.
fn banded_apse(s: &mut Site, p: Vec2, r: f32, [lo, hi]: [f32; 2], gap: f32) {
    s.post(STONE, p, &[(r, lo), (r, hi)], 12);
    let n = ((hi - lo) / gap) as usize;
    for i in 1..n {
        let y = lo + gap * i as f32;
        s.post(BRICKS, p, &[(r + 0.04, y - 0.16), (r + 0.04, y + 0.16)], 12);
    }
}

/// A dome of tiles on an eight-sided drum with a window in each side, as Byzantine churches have.
fn byzantine_dome(s: &mut Site, [wall, roof]: [Colour; 2], p: Vec2, r: f32, [lo, eaves]: [f32; 2]) {
    s.post(wall, p, &[(r, lo), (r, eaves)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        let at = p + v * (0.925 * r + 0.04);
        let high = eaves - lo - 0.5;
        s.light(BRICKS, point(at, lo + 0.3), v, [0.5 * r, high], false);
        s.light(
            PANE,
            point(at + v * 0.05, lo + 0.4),
            v,
            [0.3 * r, high - 0.35],
            false,
        );
    }
    s.post(
        roof,
        p,
        &[
            (1.12 * r, eaves - 0.1),
            (1.02 * r, eaves + 0.3 * r),
            (0.72 * r, eaves + 0.62 * r),
            (0.1, eaves + 0.84 * r),
        ],
        8,
    );
    cross(s, p, eaves + 0.8 * r, 0.6 + 0.25 * r);
}

/// A roof with a gable over the four corners `line`, whose first and third sides are the ends.
fn saddle_over(s: &mut Site, c: Colour, line: [Vec2; 4], [lo, hi]: [f32; 2]) {
    let [a, b, d, e] = line;
    let [p, q] = [0.5 * (a + e), 0.5 * (b + d)];
    let part = s.m.part(c);
    let up = |v: Vec2, y: f32| point(v, y);
    let out = |m: Vec2| point(m - 0.5 * (p + q), 4.);
    face(
        part,
        &[up(a, lo), up(b, lo), up(q, hi), up(p, hi)],
        out(0.5 * (a + b)),
    );
    face(
        part,
        &[up(d, lo), up(e, lo), up(p, hi), up(q, hi)],
        out(0.5 * (d + e)),
    );
    face(part, &[up(a, lo), up(e, lo), up(p, hi)], out(p));
    face(part, &[up(b, lo), up(d, lo), up(q, hi)], out(q));
}

/// A balcony of wood along the wall from `a` to `b`, on struts that lean back to the wall below it.
fn balcony(s: &mut Site, [a, b]: [Vec2; 2], v: Vec2, y: f32) {
    let long = a.distance(b);
    let deep = 1.3;
    s.with_finish(Finish::Timber, |s| {
        s.strip(
            WOOD,
            [a + v * 0.5 * deep, b + v * 0.5 * deep],
            [y - 0.16, y],
            deep,
        );
        s.strip(WOOD, [a + v * deep, b + v * deep], [y + 0.9, y + 1.], 0.1);
        let n = ((long / 1.6) as usize).max(2);
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            let q = p + v * deep;
            s.beam(WOOD, point(p, y - 1.5), point(q, y - 0.1), 0.08);
            s.block(WOOD, [q.x, q.y, 0.1, 0.1], y, y + 2.3);
        }
        s.strip(
            WOOD,
            [a + v * 0.6 * deep, b + v * 0.6 * deep],
            [y + 2.3, y + 2.42],
            1.4 * deep,
        );
    });
}
