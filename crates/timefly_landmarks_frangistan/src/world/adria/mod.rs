//! The Adriatic and the Aegean: carved cathedrals on small islands, a bishop's yard with mosaics, forts of
//! knights and Venetians, a bridge like a caterpillar, and temples older than the pyramids.
use super::alps::ringed;
use super::danube::panes;
use super::france::fronts::cross;
use super::france::{DARK, FLAGS, LOW, OAK};
use super::hansa::{PANE, TILES};
use super::lowlands::tree;
use super::moravia::standing;
use crate::world::facade::bays;

use super::*;

mod corfu;
mod ggantija;
mod guaita;
mod plakida;
mod porec;
mod rhodes;
mod saflieni;
mod sibenik;
mod stari_grad;
mod trogir;

const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
const PALE: Colour = [226, 216, 194];
const STONE: Colour = [208, 192, 158];
const SHADE: Colour = [178, 164, 136];
const COBBLES: Colour = [158, 150, 136];
const SLATE: Colour = [150, 146, 136];
const GRASS: Colour = [126, 142, 82];
const DUST: Colour = [204, 184, 144];
const WOOD: Colour = [118, 86, 60];
const ROCK: Colour = [166, 158, 144];
const SCRUB: Colour = [112, 126, 80];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "trogir-cathedral" => trogir::cathedral(s),
        "sibenik-cathedral" => sibenik::cathedral(s),
        "euphrasian-basilica" => porec::basilica(s),
        "stari-grad-plain" => stari_grad::fields(s),
        "rhodes-grand-master" => rhodes::palace(s),
        "corfu-old-fortress" => corfu::fortress(s),
        "plakida-bridge" => plakida::bridge(s),
        "hal-saflieni" => saflieni::hypogeum(s),
        "ggantija-temples" => ggantija::temples(s),
        "san-marino-guaita" => guaita::tower(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The angles from `a` to `b` in `n` steps.
fn arc([a, b]: [f32; 2], n: usize) -> impl Iterator<Item = Vec2> + Clone {
    (0..=n).map(move |i| Vec2::from_angle(a + (b - a) * i as f32 / n as f32))
}

/// A round roof of stone along `+x`: `[x0, x1]` its ends, `[z, y]` the middle of its circle, `[r, rise]`
/// its half width and height, and `turn` the part of the half circle that it covers.
fn barrel(
    s: &mut Site,
    c: Colour,
    [x0, x1]: [f32; 2],
    [z, y]: [f32; 2],
    [r, rise]: [f32; 2],
    turn: [f32; 2],
) {
    let n = s.steps(8, 6, 3);
    let line: Vec<_> = arc(turn, n)
        .map(|v| (z + r * v.x, y + rise * v.y))
        .collect();
    let part = s.m.part(c);
    for w in line.windows(2) {
        let [(za, ya), (zb, yb)] = [w[0], w[1]];
        let quad = [
            Vec3::new(x0, ya, za),
            Vec3::new(x1, ya, za),
            Vec3::new(x1, yb, zb),
            Vec3::new(x0, yb, zb),
        ];
        let out = Vec3::new(0., 0.5 * (ya + yb) - y + 0.01, 0.5 * (za + zb) - z);
        face(part, &quad, out);
    }
}

/// A wall of rough stones without mortar from `a` to `b`: a leaning heap with a flat top.
fn dry(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], high: f32, thick: f32) {
    let along = b - a;
    s.placed(0.5 * (a + b), along.y.atan2(along.x), |s| {
        let l = along.length();
        s.taper(
            c,
            [0., 0., l + thick, thick],
            0.,
            high,
            [l + 0.6 * thick, 0.6 * thick],
        );
    });
}

/// Battlements and all: a square tower with a flat top.
fn keep(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2]) {
    s.block(c, [x, z, l, w], lo, hi);
    let line = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .map(|(a, b)| Vec2::new(x + a * (0.5 * l - 0.4), z + b * (0.5 * w - 0.4)));
    ringed(s, c, &line, [hi - 0.1, hi + 1.3], 0.8, true);
}
