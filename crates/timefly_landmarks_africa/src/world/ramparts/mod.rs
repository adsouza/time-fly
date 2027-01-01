//! Walls for kings and pits for cows, a church with its feet in the sea, and a hole in a roof on purpose. Uganda, Zimbabwe and Senegal.
use super::coast::baobab;
use super::lofty::bush;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast, bird, elephant},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};
use crate::sculpt::{carve, melt};

mod coast;
mod hills;
mod roofs;
mod walls;

const GRANITE: Colour = [176, 162, 148];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "palabek-fort" => walls::palabek(s),
        "naletale" => walls::naletale(s),
        "ziwa" => walls::ziwa(s),
        "chilojo-cliffs" => hills::chilojo(s),
        "mavhuradonha" => hills::bats(s),
        "mount-binga" => hills::binga(s),
        "hydrobase" => coast::hydrobase(s),
        "carabane-church" => coast::carabane(s),
        "sarpan" => coast::sarpan(s),
        "podor-fort" => coast::podor(s),
        "impluvium-house" => roofs::impluvium(s),
        "cekeen-tumuli" => roofs::cekeen(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// How high you'd land, coming straight down.
fn top_of(rock: impl Fn(Vec3) -> f32, p: Vec2, from: f32) -> f32 {
    let mut y = from;
    while rock(Vec3::new(p.x, y, p.y)) > 0. && y > 0. {
        y -= 0.25;
    }
    y
}

/// Lumps, for rock.
fn bumps(p: Vec3) -> f32 {
    (0.42 * p.x + 1.3 * (0.31 * p.z).sin()).sin() * (0.37 * p.y + 0.5 * (0.4 * p.z).cos()).cos()
}
