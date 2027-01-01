//! Kenya again, and then Egypt. Some stones that are somebody, some that say something, and a pyramid that
//! changed its mind.
use super::congo::{FLOOR, LEAF, forest};
use super::grassland::beasts::{Beast, beast, bird, croc, elephant};
use super::grassland::{LIME, LOW, OAK, THATCH, ease, tent};
use super::moons::{folk, odd, tone};
use super::rift::waters::palm;
use super::rift::{cow, ground, mix, slow, thorns};
use super::*;

mod egypt;
mod heights;
mod nile;
mod oases;
mod stones;

const SAND: Colour = [214, 190, 146];
const STONE: Colour = [206, 184, 142];
const DARK_DOOR: Colour = [62, 50, 42];
const MUD: Colour = [176, 142, 104];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "lake-paradise" => heights::paradise(s),
        "mount-kulal" => heights::kulal(s),
        "treetops" => heights::treetops(s),
        "olorgesailie" => stones::axes(s),
        "kalokol-pillars" => stones::pillars(s),
        "kakapel" => stones::kakapel(s),
        "siwa-oracle" => oases::oracle(s),
        "shali-siwa" => oases::shali(s),
        "qasr-qarun" => oases::qarun(s),
        "serabit-el-khadim" => egypt::serabit(s),
        "bent-pyramid" => egypt::bent(s),
        "pelusium-theatre" => nile::pelusium(s),
        "dendera-hathor" => nile::dendera(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A flat stone with a round top, standing up, its face along `turn`.
fn stela(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, [w, h]: [f32; 2]) {
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 0.32, w], lo - 0.3, lo + h - 0.3 * w);
        s.taper(
            c,
            [0., 0., 0.32, w],
            lo + h - 0.3 * w,
            lo + h,
            [0.32, 0.4 * w],
        );
    });
}

/// Sand, or something very like it, with ripples if you look.
fn sandy(p: Vec2) -> Colour {
    mix(SAND, [196, 168, 124], 0.5 + 0.7 * slow(p, 0.05))
}

/// A dark flat thing on a wall: a window, or a door if you're lucky. `at` is the middle of its bottom edge.
fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    s.patch(
        c,
        at + 0.03 * Vec3::new(out.x, 0., out.y),
        out,
        [-0.5 * w, 0.5 * w],
        [0., h],
    );
}
