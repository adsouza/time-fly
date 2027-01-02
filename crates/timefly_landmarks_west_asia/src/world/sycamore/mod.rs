//! A harbour that sank, a village like a wheel, and a hill made of pencils.
use super::decapolis::{BASALT, bits, columns, crowd, flat, rooms, span};
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bird, bush, cow, ease, ground, mix, odd, palm, slow,
    tone,
};

mod farms;
mod stone;
mod walls;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "khirbat-al-minya" => walls::minya(s),
        "ramla-white-tower" => walls::ramla(s),
        "mount-zion" => walls::zion(s),
        "belvoir-castle" => walls::belvoir(s),
        "caesarea" => walls::caesarea(s),
        "bet-shean" => walls::bet_shean(s),
        "nahalal" => farms::nahalal(s),
        "hula-lake" => farms::hula(s),
        "mount-arbel" => stone::arbel(s),
        "makhtesh-ramon" => stone::ramon(s),
        "har-karkom" => stone::karkom(s),
        "timna" => stone::timna(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// An ibex. The horns are the main part.
const IBEX: Beast = Beast {
    coat: [176, 142, 102],
    size: [1.2, 0.8, 0.42],
    horns: 0.9,
};

/// A goat.
const GOAT: Beast = Beast {
    coat: [66, 58, 54],
    size: [0.9, 0.62, 0.34],
    horns: 0.3,
};

/// A donkey with a job.
const DONKEY: Beast = Beast {
    coat: [146, 126, 106],
    size: [1.3, 1., 0.5],
    horns: 0.,
};

const TILE: Colour = [192, 108, 76];
