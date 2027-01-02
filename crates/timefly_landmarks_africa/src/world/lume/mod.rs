//! Holes and squares: a volcano full of salt, a mountain with a bite out of it, and some towns with nice steps.
use super::gulfs::dhow;
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{bird, elephant},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{cow, ground, mix, slow},
    ylang::{
        craters::bowl,
        shores::{beach, turtle},
    },
};

mod bites;
mod courts;
mod squares;
mod waves;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "pedra-de-lume" => bites::lume(s),
        "ngwenya-mines" => bites::ngwenya(s),
        "cova-do-paul" => bites::cova(s),
        "cha-das-caldeiras" => bites::caldeiras(s),
        "nova-sintra" => squares::sintra(s),
        "praia-plato" => squares::praia(s),
        "sao-filipe" => squares::filipe(s),
        "tarrafal-camp" => squares::tarrafal(s),
        "loango-memorial" => waves::loango(s),
        "conkouati" => waves::conkouati(s),
        "raso-islet" => waves::raso(s),
        "mbe-makoko" => courts::makoko(s),
        "qohaito" => courts::qohaito(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const ASH: Colour = [74, 68, 66];
const TILE: Colour = [186, 102, 74];

/// A house in Cabo Verde, painted. Somebody's allowed to choose, and nobody's ever chosen brown. `turn` is the way
/// the door looks, and it's `floors` high.
fn casa(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, [l, w]: [f32; 2], floors: usize) {
    s.placed(p, turn, |s| {
        let h = 3.5 * floors as f32;
        s.block(c, [0., 0., l, w], lo - 1., lo + h);
        s.block(
            tone(WHITE, -4),
            [0., 0., l + 0.3, w + 0.3],
            lo + h - 0.3,
            lo + h,
        );
        s.taper(
            TILE,
            [0., 0., l + 0.7, w + 0.7],
            lo + h,
            lo + h + 0.2 * w,
            [l - 0.7 * w, 0.3],
        );
        if !s.near() {
            return;
        }
        let bays = (l / 2.9) as usize;
        for side in [-1., 1.] {
            let z = side * (0.5 * w + 0.03);
            for f in 0..floors {
                for b in 0..bays {
                    let x = (b as f32 - 0.5 * (bays - 1) as f32) * 2.9;
                    let y = lo + 3.5 * f as f32;
                    let door = f == 0 && b == bays / 2;
                    let (a, t) = if door { (0., 2.5) } else { (0.9, 2.5) };
                    let green: Colour = if door { [92, 66, 50] } else { [72, 112, 96] };
                    s.block(green, [x, z, 1., 0.12], y + a, y + t);
                }
            }
        }
        if floors > 1 {
            // A balcony, for finding out what everybody's doing.
            let z = 0.5 * w + 0.6;
            s.block([126, 92, 66], [0., z, 0.8 * l, 1.2], lo + 3.3, lo + 3.5);
            s.block(
                [126, 92, 66],
                [0., z + 0.5, 0.8 * l, 0.12],
                lo + 4.3,
                lo + 4.45,
            );
            for i in 0..s.steps(9, 5, 0) {
                let x = 0.78 * l * (i as f32 / 8. - 0.5);
                s.block([126, 92, 66], [x, z + 0.5, 0.1, 0.1], lo + 3.5, lo + 4.35);
            }
        }
    });
}

/// The colours you can have.
const PAINT: [Colour; 6] = [
    [236, 196, 112],
    [226, 152, 132],
    [172, 202, 206],
    [238, 232, 216],
    [196, 212, 162],
    [232, 176, 152],
];
