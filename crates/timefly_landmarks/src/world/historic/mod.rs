//! Dated monuments and residential ensembles of historic towns. All lengths in metres.
//! Local +X follows the bearing in the catalogue, +Z points to its right.
use super::*;
mod maghreb;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "uqba-mosque" => maghreb::uqba_mosque(s),
        "aghlabid-basins" => maghreb::aghlabid_basins(s),
        _ => return None,
    }
    Some(())
}

const SAND: Colour = [206, 175, 127];
const LIME: Colour = [229, 220, 193];
const WOOD: Colour = [101, 60, 38];

/// Four separate wings leave the court open, including for collision.
fn court(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], depth: f32, base: f32, top: f32) {
    for sign in [-1., 1.] {
        s.block(c, [x, z + sign * (w - depth) * 0.5, l, depth], base, top);
        s.block(
            c,
            [x + sign * (l - depth) * 0.5, z, depth, w - 2. * depth],
            base,
            top,
        );
    }
}

fn dome(s: &mut Site, c: Colour, p: [f32; 2], base: f32, r: f32) {
    s.turn(
        c,
        p,
        &[
            (r, base),
            (r, base + 0.22 * r),
            (r * 0.85, base + 0.6 * r),
            (r * 0.52, base + 0.86 * r),
            (0., base + r),
        ],
    );
}
