//! Gantry Plaza in Long Island City: the soft drink sign on the East River, which reads "Peppy
//! Koala" here, the bottling works whose roof it stood on until 2004, and the two pairs of
//! gantries that lifted the railroad's float bridges.
//!
//! In every plan local `+x` runs south along the river, left to right for a reader on the water,
//! and `+z` points out over it.
mod gantries;
mod script;
mod sign;
#[cfg(test)]
mod tests;
mod works;

use super::*;

/// Dark structural steel, as the frames and gantries are painted.
const STEEL: Colour = [46, 53, 60];

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "acme-koala-sign" => sign::in_the_park(s),
        "acme-koala-works" => works::draw(s)?,
        "long-island-gantries-north" => gantries::north(s)?,
        "long-island-gantries-south" => gantries::south(s)?,
        _ => return None,
    }
    s.m.batch_flat_parts();
    Some(())
}
