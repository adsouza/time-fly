//! Cameroon, Chad and Sudan. There's a town made of coral, and a very big lump of mud, and fifty-three ovens, and a skull that's older than everybody.
use std::f32::consts::FRAC_PI_2;

use super::gulfs::{camel, dhow};
use super::lofty::bush;
use super::mudworks::{MUD, mudhouse};
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast, bird, elephant, hippo},
        ease, hut, tent,
    },
    moons::{folk, odd, tone},
    pylons::deserts::giraffe,
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod iron;
mod lakes;
mod towns;
mod woods;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "suakin" => towns::suakin(s),
        "kerma-deffufa" => towns::kerma(s),
        "old-dongola" => towns::dongola(s),
        "ouara" => towns::ouara(s),
        "begon" => iron::begon(s),
        "tele-nugar" => iron::nugar(s),
        "djourab" => iron::djourab(s),
        "korup" => woods::korup(s),
        "bimbia" => woods::bimbia(s),
        "zakouma" => lakes::zakouma(s),
        "lake-chad-bol" => lakes::bol(s),
        "wadi-howar" => lakes::howar(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Sand, with the wind in it.
pub(super) fn sand(p: Vec2) -> Colour {
    mix([226, 182, 128], [206, 156, 102], 0.5 + 0.8 * slow(p, 0.05))
}

/// A wall that's been out in the weather, so the top's gone wobbly. Each bit's as high as it feels like, up to `h`.
pub(super) fn crumbly(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    thick: f32,
    [lo, h]: [f32; 2],
    seed: usize,
) {
    let n = ((b - a).length() / 5.).ceil().max(1.) as usize;
    for i in 0..n {
        let at = |k: usize| a.lerp(b, k as f32 / n as f32);
        let v = h * (0.35 + 0.65 * odd(seed + i));
        s.walling(
            tone(c, (i % 3) as i32 * 5 - 5),
            [at(i), at(i + 1)],
            thick,
            [lo - 0.5, lo + v],
        );
    }
}

/// The four sides of a yard or a house, as pairs of corners.
pub(super) fn sides([x, z, l, w]: [f32; 4]) -> [[Vec2; 2]; 4] {
    let c = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
        .map(|(a, b)| Vec2::new(x + a * l, z + b * w));
    [[c[0], c[1]], [c[1], c[2]], [c[2], c[3]], [c[3], c[0]]]
}
