//! The rest of Yemen's towns, and some of them are only mud, and it's the best mud I've ever seen.
use super::decapolis::{bits, crowd, flat, rooms};
use super::qamariya::{LIME, on, tall};
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bush, camel, ease, ground, mix, odd, palm, slow, tone,
};

mod mud;
mod rocks;
mod water;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "tarim" => mud::tarim(s),
        "seiyun-palace" => mud::seiyun(s),
        "mukalla-palace" => mud::mukalla(s),
        "habban" => mud::habban(s),
        "al-hawtah" => mud::hawtah(s),
        "al-qarrah" => rocks::qarrah(s),
        "bayt-baws" => rocks::baws(s),
        "shabwa" => rocks::shabwa(s),
        "hajar-kahlan" => rocks::kahlan(s),
        "aden-tanks" => water::tanks(s),
        "aden-salt-pans" => water::pans(s),
        "shuran-crater" => water::shuran(s),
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
    mix([218, 184, 142], [196, 160, 120], 0.5 + 0.9 * slow(p, 0.05))
}
