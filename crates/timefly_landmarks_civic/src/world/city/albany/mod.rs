//! Albany, New York.
mod dudley;

use super::*;

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        // The building stands as far north of the middle of its lawn as its steps reach south.
        "dudley-observatory" => s.set_down([0., dudley::SOUTH_OF_MIDDLE], 0., dudley::observatory),
        _ => return None,
    }
    s.m.batch_flat_parts();
    Some(())
}
