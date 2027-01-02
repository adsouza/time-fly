//! Places by the sea where everybody was a sailor, and places up the hill where everybody was fed up with sailors.
use super::decapolis::{BASALT, HONEY, bits, columns, crowd, flat, rooms, span, steppe};
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bush, ease, folk, ground, mix, odd, slow, tone,
};

mod old;
mod river;
mod shore;

/// A sheep.
const SHEEP: Beast = Beast {
    coat: [226, 216, 196],
    size: [0.95, 0.62, 0.42],
    horns: 0.,
};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "batroun-wall" => shore::batroun(s),
        "sidon-sea-castle" => shore::sidon(s),
        "anfeh" => shore::anfeh(s),
        "nahr-el-kalb" => river::dog(s),
        "hama-norias" => river::hama(s),
        "eshmun-temple" => river::eshmun(s),
        "menjez-temple" => old::menjez(s),
        "mount-hermon-temple" => old::hermon(s),
        "tripoli-citadel" => old::tripoli(s),
        "ugarit" => old::ugarit(s),
        "ebla" => old::ebla(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A rowing boat. It's got a seat at the back for whoever isn't rowing.
fn boat(s: &mut Site, c: Colour, p: Vec2, turn: f32, y: f32) {
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 4.4, 1.3], y - 0.2, y + 0.7, [6., 2.]);
        s.block(OAK, [0., 0., 0.5, 1.8], y + 0.7, y + 0.8);
        s.block(OAK, [-1.8, 0., 0.5, 1.5], y + 0.7, y + 0.8);
    });
}

/// The sea, getting darker when it gets further.
fn sea(d: f32) -> Colour {
    mix([92, 166, 176], [44, 104, 142], ease(2., 40., d))
}
