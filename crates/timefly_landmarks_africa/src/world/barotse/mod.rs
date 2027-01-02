//! Zambia. It's mostly river, and then there's a bit where they hadn't finished pouring it.
use super::congo::{ape, forest};
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast, bird, croc, elephant, hippo},
        ease, hut, tent,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod rocks;
mod soggy;
mod stories;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "kalambo-camp" => stories::kalambo(s),
        "lealui" => soggy::lealui(s),
        "chirundu-fossil-forest" => rocks::chirundu(s),
        "ingombe-ilede" => stories::sleeping_cow(s),
        "mwela-rocks" => rocks::mwela(s),
        "zambezi-source" => soggy::source(s),
        "bangweulu" => soggy::bangweulu(s),
        "kafue-flats" => soggy::kafue(s),
        "kasanka-bat-forest" => stories::kasanka(s),
        "lower-zambezi" => soggy::lower(s),
        "mutinondo" => rocks::mutinondo(s),
        "hammarskjold-memorial" => stories::hammarskjold(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A lechwe. It's an antelope that likes having wet feet.
const fn lechwe(coat: Colour) -> Beast {
    Beast {
        coat,
        size: [1.5, 1., 0.44],
        horns: 0.7,
    }
}

fn straw(p: Vec2) -> Colour {
    mix([196, 182, 112], [152, 158, 86], 0.5 + 0.8 * slow(p, 0.05))
}

/// A fire. You can sit by it.
fn fire(s: &mut Site, p: Vec2, y: f32) {
    for (r, h, c) in [(0.8, 1., [226, 122, 46]), (0.46, 1.7, [246, 192, 76])] {
        s.post(c, p, &[(r, y - 0.2), (0., y + h)], 6);
    }
}
