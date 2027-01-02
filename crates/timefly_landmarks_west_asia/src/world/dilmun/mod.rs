//! Sharjah's far corner, Bahrain and Jericho. A lot of it's under a heap, and the heap's the good bit.
use super::anadolu::{HORSE, arches};
use super::barjeel::hull;
use super::decapolis::{bits, crowd, flat, rooms};
use super::magan::forts::box_wall;
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LEAF, LOW, OAK, beast, bird, bush, camel, ease, ground, mix, odd, palm,
    slow, thorn, tone,
};

mod courts;
mod mounds;
mod shores;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "sharjah-rock-art" => shores::rocks(s),
        "mleiha" => mounds::mleiha(s),
        "hatta-tombs" => mounds::hatta(s),
        "hamad-town-mounds" => mounds::hamad(s),
        "barbar-temple" => mounds::barbar(s),
        "saar" => mounds::saar(s),
        "hawar-islands" => shores::hawar(s),
        "bab-al-bahrain" => courts::bab(s),
        "awali" => courts::awali(s),
        "anthedon" => shores::anthedon(s),
        "herod-winter-palace" => courts::winter(s),
        "qasr-al-yahud" => courts::yahud(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Pale stone with the sun on.
const PALE: Colour = [222, 204, 172];

/// Some ground with nothing on it yet.
fn dust(p: Vec2) -> Colour {
    mix([222, 198, 160], [202, 174, 136], 0.5 + 0.9 * slow(p, 0.05))
}

/// A column, or as much of one as there is.
fn column(s: &mut Site, c: Colour, p: Vec2, r: f32, lo: f32, hi: f32, whole: bool) {
    let n = s.steps(12, 9, 6);
    s.post(c, p, &[(1.3 * r, lo - 0.3), (1.3 * r, lo + 0.3)], n);
    s.post(c, p, &[(r, lo + 0.25), (0.88 * r, hi)], n);
    if whole {
        s.post(
            tone(c, 8),
            p,
            &[(0.9 * r, hi - 0.1), (1.5 * r, hi + 0.9 * r)],
            n,
        );
    }
}
