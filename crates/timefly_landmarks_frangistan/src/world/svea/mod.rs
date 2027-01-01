//! Sweden: a palace by a lake, a wall with towers, a cemetery in a pine wood, two churches on a naval
//! square, an ironworks, a church with a village that's only for Sundays, six masts for talking to America,
//! a farmhouse, a town of the Vikings and a village inside a ring.
use super::france::{COPPER, DARK, FLAGS, GOLD, OAK, facing};
use super::hansa::{COBBLES, PANE, PLASTER, TILES};
use super::lowlands::tree;
use super::rus::{GRASS, LOG, SHAKES, SIDES, STONE, WHITE};
use super::sund::{folk, glaze};

use super::*;

mod birka;
mod drottningholm;
mod eketorp;
mod engelsberg;
mod erikanders;
mod gammelstad;
mod grimeton;
mod karlskrona;
mod skog;
mod visby;

/// The red paint that comes out of the mine at Falun.
pub(super) const FALU: Colour = [148, 58, 46];
const NEEDLES: [Colour; 2] = [[62, 92, 66], [74, 104, 68]];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "drottningholm-palace" => drottningholm::palace(s),
        "visby-wall" => visby::wall(s),
        "skogskyrkogarden" => skog::cemetery(s),
        "karlskrona-square" => karlskrona::square(s),
        "engelsberg-ironworks" => engelsberg::works(s),
        "gammelstad-church-town" => gammelstad::town(s),
        "grimeton-radio" => grimeton::station(s),
        "erik-anders-farm" => erikanders::farm(s),
        "birka" => birka::town(s),
        "eketorp-fort" => eketorp::fort(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A pine: a long bare trunk with its needles at the top.
pub(super) fn pine(s: &mut Site, p: Vec2, high: f32, i: usize) {
    s.post(
        [150, 100, 72],
        p,
        &[(0.02 * high, 0.), (0.014 * high, 0.7 * high)],
        s.steps(6, 4, 3),
    );
    let r = 0.15 * high;
    let line = [
        (0.4 * r, 0.5 * high),
        (r, 0.62 * high),
        (0.8 * r, 0.82 * high),
        (0., high),
    ];
    s.post(NEEDLES[i % 2], p, &line, s.steps(7, 5, 4));
}

/// A wooden house with white corners and windows: its colour and its roof's, where it is, and how high its
/// eaves and its ridge are.
pub(super) fn cottage(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    plan: [f32; 4],
    [eaves, ridge]: [f32; 2],
) {
    let [x, z, l, w] = plan;
    s.block(STONE, [x, z, l + 0.2, w + 0.2], 0., 0.7);
    s.gabled(wall, plan, [eaves, ridge - 0.2]);
    s.block(wall, plan, 0.6, eaves);
    s.ridged(roof, [x, z, l + 0.8, w + 0.8], eaves, ridge - eaves);
    if s.near() {
        for a in [-0.5, 0.5] {
            for b in [-0.5, 0.5] {
                s.block(WHITE, [x + a * l, z + b * w, 0.3, 0.3], 0.6, eaves - 0.05);
            }
        }
    }
}

/// A chimney with a wider top.
pub(super) fn chimney(s: &mut Site, c: Colour, p: Vec2, [lo, hi]: [f32; 2]) {
    s.block(c, [p.x, p.y, 1., 1.], lo, hi);
    s.block(c, [p.x, p.y, 1.25, 1.25], hi - 0.35, hi);
}

pub(super) fn sheep(s: &mut Site, p: Vec2, i: usize) {
    if !s.near() {
        return;
    }
    s.placed(p, 0.9 * i as f32, |s| {
        s.block([224, 218, 204], [0., 0., 1.1, 0.6], 0.95, 1.55);
        s.block(DARK, [0.68, 0., 0.36, 0.3], 1.25, 1.65);
        for (x, z) in [(-0.4, -0.2), (0.4, -0.2), (-0.4, 0.2), (0.4, 0.2)] {
            s.block(DARK, [x, z, 0.1, 0.1], 0.5, 1.);
        }
    });
}
