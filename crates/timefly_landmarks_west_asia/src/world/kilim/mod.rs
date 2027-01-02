//! Turkey, the fifth lot. Two very long bridges, two very high rocks and a hospital with a band.
use super::anadolu::{MARBLE, SHEEP, TILE, arches, cottage, panes, seats};
use super::beylik::{LEAD, keep, minaret, walls};
use super::decapolis::{bits, crowd, flat};
use super::esnaf::{inside, sea};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, beast, bird, bush, canoe, ease, ground, hut, mix, odd, slow, tent,
    tone,
};

mod bridges;
pub(super) use bridges::span;
mod rocks;
mod sultans;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "amasya-royal-tombs" => rocks::amasya(s),
        "midas-monument" => rocks::midas(s),
        "van-fortress" => rocks::van(s),
        "bodrum-castle" => rocks::bodrum(s),
        "uzunkopru-bridge" => bridges::uzun(s),
        "malabadi-bridge" => bridges::malabadi(s),
        "aspendos" => bridges::aspendos(s),
        "kibyra" => bridges::kibyra(s),
        "yildiz-palace" => sultans::yildiz(s),
        "bayezid-complex-edirne" => sultans::bayezid(s),
        "nuruosmaniye-mosque" => sultans::nuruosmaniye(s),
        "kizilirmak-delta" => sultans::delta(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A pine, or a poplar if it's thin.
pub(super) fn pine(s: &mut Site, p: Vec2, g: f32, [r, h]: [f32; 2], i: usize) {
    let c = tone([64, 102, 66], (i as i32 * 7) % 21 - 10);
    s.post(c, p, &[(0.4, g - 0.4), (r, g + 0.3 * h), (0., g + h)], 6);
}
