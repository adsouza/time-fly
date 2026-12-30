//! London's two Tates: the national collection of British art on Millbank, open since 1897, and
//! the modern one in the power station on Bankside, since 2000. The fly may go into both. Their
//! pictures are the Guggenheim's parodies and more, each gallery with those of its own kind.
mod britain;
mod modern;

use super::galleries::*;
use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::{Head, Opening, Wall, bays};

/// One of the two.
pub(super) fn build(s: &mut Site, name: &str) {
    match name {
        "tate-britain" => britain::draw(s),
        _ => modern::draw(s),
    }
}
