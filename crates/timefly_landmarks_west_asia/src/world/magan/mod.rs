//! Steps for vegetables, forts for dates, a beach for turtles and a village for the wind.
use super::decapolis::{bits, crowd, flat, rooms};
use super::qamariya::{on, tall};
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bird, bush, door, ease, ground, mix, odd, palm, slow,
    thorn, tone,
};

pub(super) mod forts;
mod shores;
mod slopes;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "rustaq-fort" => forts::rustaq(s),
        "al-hazm" => forts::hazm(s),
        "salut" => forts::salut(s),
        "babak-fort" => forts::babak(s),
        "hallaniyat" => shores::hallaniyat(s),
        "bar-al-hakman" => shores::hakman(s),
        "daymaniyat" => shores::daymaniyat(s),
        "ras-al-jinz" => shores::jinz(s),
        "yemen-terraces" => slopes::terraces(s),
        "jabal-samhan" => slopes::samhan(s),
        "alisadr-cave" => slopes::alisadr(s),
        "nashtifan-windmills" => slopes::nashtifan(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const GOAT: Beast = Beast {
    coat: [66, 58, 54],
    size: [0.9, 0.62, 0.34],
    horns: 0.3,
};

const MUD: Colour = [206, 164, 118];

/// Sand for a town to stand on.
fn dust(p: Vec2) -> Colour {
    mix([218, 188, 150], [198, 166, 128], 0.5 + 0.9 * slow(p, 0.05))
}

/// Sea that's pale by the edge and dark where you'd have to swim.
fn sea(far: f32) -> Colour {
    mix([104, 188, 186], [34, 92, 136], ease(0., 46., far))
}
