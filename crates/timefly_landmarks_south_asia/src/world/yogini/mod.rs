//! Three open-air temples of the yoginis (ranks 1194 to 1196), at Hirapur and Ranipur-Jharial in
//! Odisha and at Bhedaghat over the Narmada: a ring wall with a goddess in every niche or bay of its
//! inner face, and the sky over its court.
//!
//! [`laid`] lays the walls stone by stone, [`figure`] carves the goddesses, and each temple has its
//! own file. In each +X is east and +Z south, and a wall's angles run from the east by the south,
//! clockwise from above, as the yoginis are numbered.
use super::*;

mod bhedaghat;
mod figure;
mod hirapur;
mod laid;
mod ranipur;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        bhedaghat::ID => bhedaghat::temple(s),
        hirapur::ID => hirapur::temple(s),
        ranipur::ID => ranipur::temple(s),
        _ => return None,
    }
    Some(())
}
