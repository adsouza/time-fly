//! Iran after the Arabs came: mosques and tombs under brick domes, a bazaar, a caravanserai and a
//! palace of tiles, a castle on a rock, villages cut into a hill and stacked up one, the oldest
//! water tunnel, a church, and a bridge for a railway.
use super::*;
pub use timefly_landmarks_kit::world::persia_later::{
    BUFF, COBALT, CREAM, FIRED, FLAGS, Iwan, LOW, NIGHT, TURQUOISE, WORN, facing, pointed,
};

mod alamut;
mod arabia;
mod ardabil;
mod caucasus;
mod gachin;
mod golestan;
mod gulf;
mod hawraman;
mod jameh;
mod maymand;
mod oases;
mod qabus;
pub(in crate::world) mod qanat;
mod soltaniyeh;
mod tabriz;
mod thaddeus;
mod veresk;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "jameh-mosque-isfahan" => jameh::mosque(s),
        "soltaniyeh-dome" => soltaniyeh::tomb(s),
        "sheikh-safi-ardabil" => ardabil::shrine(s),
        "tabriz-bazaar" => tabriz::bazaar(s),
        "gonbad-e-qabus" => qabus::tower(s),
        "golestan-palace" => golestan::palace(s),
        "saint-thaddeus-monastery" => thaddeus::monastery(s),
        "deyr-e-gachin" => gachin::inn(s),
        "maymand" => maymand::village(s),
        "alamut-castle" => alamut::castle(s),
        "hawraman-takht" => hawraman::village(s),
        "veresk-bridge" => veresk::bridge(s),
        _ => arabia::build(s, id)
            .or_else(|| caucasus::build(s, id))
            .or_else(|| gulf::build(s, id))
            .or_else(|| oases::build(s, id))?,
    }
    s.m.one_finish_a_colour();
    Some(())
}
