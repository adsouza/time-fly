//! Gates, mostly. Some of them have still got a town behind them and some of them are only guarding the wind.
use super::decapolis::{BASALT, HONEY, bits, columns, crowd, flat, rooms, span, steppe};
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bush, camel, ease, folk, ground, mix, odd, palm, slow,
    tone,
};

mod gates;
mod lake;
mod rocks;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "dura-europos" => gates::dura(s),
        "raqqa-baghdad-gate" => gates::raqqa(s),
        "tel-dan-gate" => gates::dan(s),
        "qasr-al-hayr-al-sharqi" => gates::hayr(s),
        "apamea" => gates::apamea(s),
        "maaloula" => rocks::maaloula(s),
        "arwad" => rocks::arwad(s),
        "tartus-cathedral" => rocks::tartus(s),
        "baram-synagogue" => lake::baram(s),
        "capernaum" => lake::capernaum(s),
        "tabgha" => lake::tabgha(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A donkey, with its ears thinking.
const DONKEY: Beast = Beast {
    coat: [146, 126, 106],
    size: [1.3, 1., 0.5],
    horns: 0.,
};

/// A goat. It's looking at your sandwich.
const GOAT: Beast = Beast {
    coat: [66, 58, 54],
    size: [0.9, 0.62, 0.34],
    horns: 0.3,
};

/// A half-round tower stuck on a wall, its round side on `+z`.
fn bulge(s: &mut Site, c: Colour, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    s.post(c, p, &[(1.05 * r, lo), (r, hi)], s.steps(12, 10, 6));
}
