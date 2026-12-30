//! Edmonton: the company fort of 1830 on the terrace over the river.
use super::*;

mod fort;

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "fort" => fort::build(s),
        _ => return None,
    }
    Some(())
}
