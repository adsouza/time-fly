//! Things you might've seen, and then you get nearer and you have. Algeria and Tunisia.
use super::gulfs::camel;
use super::lofty::{bush, wood};
use super::oases::{WHITE, door, house, palm, palms};
use super::*;
use super::{
    grassland::{
        LOW, OAK,
        beasts::{Beast, beast, bird},
        ease, tent,
    },
    moons::{folk, odd, tone},
    rift::{ground, mix, slow, thorn},
};

mod parks;
mod salt;
mod stones;

const STAG: Beast = Beast {
    coat: [146, 92, 62],
    size: [1.9, 1.3, 0.5],
    horns: 0.9,
};
const ORYX: Beast = Beast {
    coat: [236, 226, 206],
    size: [1.7, 1.2, 0.46],
    horns: 1.,
};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "garet-el-djenoun" => parks::garet(s),
        "lake-tonga" => parks::tonga(s),
        "tikjda" => parks::tikjda(s),
        "el-feija" => parks::feija(s),
        "bou-hedma" => parks::hedma(s),
        "chott-el-djerid" => salt::chott(s),
        "souf-ghouts" => salt::ghouts(s),
        "taghit" => salt::taghit(s),
        "gabes-oasis" => salt::gabes(s),
        "nedroma-mosque" => stones::nedroma(s),
        "tebessa-arch" => stones::arch(s),
        "kbor-klib" => stones::kbor(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A cedar: a few flat green plates on a stick.
fn cedar(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(
        [112, 92, 76],
        p,
        &[(0.05 * h, lo - 0.5), (0.02 * h, lo + 0.95 * h)],
        5,
    );
    for k in 0..s.steps(4, 3, 2) {
        let n = s.steps(4, 3, 2) as f32;
        let (v, r) = (
            lo + h * (0.34 + 0.6 * k as f32 / n),
            h * (0.36 - 0.26 * k as f32 / n),
        );
        s.post(
            [66, 96, 76],
            p,
            &[(0.5 * r, v - 0.03 * h), (r, v), (0.1 * r, v + 0.1 * h)],
            7,
        );
    }
}
