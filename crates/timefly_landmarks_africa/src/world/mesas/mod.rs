//! Places you go up to, and one you've got to look at very closely. Tunisia and Madagascar.
use super::lofty::{bush, wood};
use super::oases::{DARK, WHITE, door, house, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast},
        ease, hut, tent,
    },
    moons::{folk, odd, tone},
    rift::{ground, mix, slow, thorn},
};

mod forts;
mod hills;
mod springs;

const TILE: Colour = [186, 98, 70];
const SHEEP: Beast = Beast {
    coat: [236, 228, 212],
    size: [1.1, 0.8, 0.44],
    horns: 0.,
};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "zaghouan-temple" => springs::zaghouan(s),
        "sbeitla-temples" => springs::sbeitla(s),
        "mantasoa-works" => springs::mantasoa(s),
        "sainte-marie-church" => springs::church(s),
        "tisavar-fort" => forts::tisavar(s),
        "sfax-walls" => forts::sfax(s),
        "ouled-soltane" => forts::soltane(s),
        "chemtou-hill" => hills::chemtou(s),
        "jebel-tebaga" => hills::tebaga(s),
        "kef-boundary" => hills::kef(s),
        "jugurtha-table" => hills::jugurtha(s),
        "el-mekta" => hills::mekta(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A column with a block at each end.
fn column(s: &mut Site, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2]) {
    s.block(c, [p.x, p.y, 2.6 * r, 2.6 * r], lo - 0.2, lo + 0.3);
    s.post(c, p, &[(r, lo + 0.2), (0.84 * r, lo + h - 0.5)], 8);
    s.block(c, [p.x, p.y, 2.8 * r, 2.8 * r], lo + h - 0.6, lo + h);
}

/// Stones that have come off something, over an oval, wherever `free` says.
fn bits(
    s: &mut Site,
    c: Colour,
    half: [f32; 2],
    n: usize,
    high: impl Fn(Vec2) -> f32,
    free: impl Fn(Vec2) -> bool,
) {
    for i in 0..s.steps(n, n / 2, n / 5) {
        let p = Vec2::from_angle(TAU * odd(i + 21)) * Vec2::from(half) * odd(i + 421).sqrt();
        if free(p) {
            s.boulder(
                tone(c, (26. * odd(i)) as i32 - 13),
                p,
                high(p) - 0.3,
                0.4 + 0.7 * odd(i + 821),
            );
        }
    }
}
