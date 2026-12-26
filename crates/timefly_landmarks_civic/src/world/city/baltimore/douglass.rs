//! Frederick Douglass at the maritime park, by Marc Andre Robinson (2006): a great head in bronze,
//! set down on the bricks, carved with the kit of [`crate::presidents`]. This is the older
//! Douglass of the photographs: a mane swept back from a high parting, a strong brow and a full
//! beard.
use super::*;
use crate::presidents::{Features, comb, face as bare_head, locks};
use crate::sculpt::{Carving, carve, egg, limb, melt, surface};
use std::sync::OnceLock;

/// The bronze in its hollows, on its slopes and in the open.
const BRONZES: [Colour; 3] = [[52, 42, 32], [86, 68, 48], [118, 94, 64]];
/// One of the head's own units, from the chin to the crown, and how high the chin is (m).
const UNIT: f32 = 1.3;
const CHIN: f32 = 0.46;

const FACE: Features = Features {
    cheek: 0.316,
    jaw: 0.242,
    chin: 0.014,
    brow: 0.018,
    hollow: -0.3,
    nose: [0.063, 0.535, 0.315],
    arch: 0.006,
    mouth: [0.118, 0.02],
    lids: 0.037,
};

fn likeness(p: Vec3) -> f32 {
    let v = Vec3::new;
    let side = v(p.x.abs(), p.y, p.z);
    let mut d = bare_head(p, &FACE);
    // Full cheeks, out to the beard.
    let cheek = egg(side, v(0.215, 0.27, 0.14), v(0.1, 0.18, 0.19));
    d = melt(d, cheek, 0.06);
    let neck = limb(p, v(0., 0.1, -0.06), v(0., -0.4, -0.1), [0.25, 0.3]);
    d = melt(d, neck, 0.05);
    // The mane: high over the brow, and full behind the ears down to the collar.
    let strands = 0.034 * locks(24. * comb(p) + 9. * p.z + 1.4 * (13. * p.y).sin());
    let crown = egg(p, v(0., 0.66, -0.08), v(0.45, 0.48, 0.48));
    let back = egg(side, v(0.25, 0.42, -0.2), v(0.24, 0.36, 0.25));
    let mane = melt(crown, back, 0.1) - strands;
    let open = egg(p, v(0., 0.33, 0.42), v(0.28, 0.485, 0.36));
    d = melt(d, carve(mane, open, 0.03).max(0.08 - p.y), 0.012);
    // The beard: down from the ears, full on the chin, and a moustache over the lip.
    let curl = 0.016 * locks(70. * side.x + 42. * (p.y + 0.4 * p.z) + 1.5 * (38. * p.y).sin());
    let along_jaw = limb(side, v(0.3, 0.34, 0.05), v(0.24, 0.12, 0.17), [0.04, 0.075]).min(limb(
        side,
        v(0.24, 0.12, 0.17),
        v(0.07, 0.02, 0.32),
        [0.075, 0.1],
    ));
    let tip = egg(p, v(0., -0.02, 0.33), v(0.17, 0.15, 0.12));
    let lip = egg(p, v(0., 0.185, 0.46), v(0.125, 0.042, 0.1));
    let beard = carve(melt(along_jaw, tip, 0.06) - curl, lip, 0.02);
    d = melt(d, beard, 0.012);
    let moustache = limb(
        side,
        v(0.015, 0.248, 0.425),
        v(0.15, 0.195, 0.36),
        [0.03, 0.026],
    ) - 0.4 * curl;
    melt(d, moustache, 0.014)
}

fn carved(lod: Lod) -> &'static Carving {
    static KEPT: [OnceLock<Carving>; 3] = [const { OnceLock::new() }; 3];
    let (slot, cell) = match lod {
        Lod::Full => (0, 0.026),
        Lod::Mid => (1, 0.06),
        Lod::Far => (2, 0.14),
    };
    let (low, high) = (Vec3::new(-0.56, -0.36, -0.62), Vec3::new(0.56, 1.2, 0.66));
    KEPT[slot].get_or_init(|| surface(likeness, low, high, cell))
}

/// The head on ground at `y`, looking along `+z`.
pub(super) fn head(s: &mut Site, y: f32) {
    let lay = |p: Vec3| Vec3::Y * (y + CHIN) + p * UNIT;
    for (triangles, colour) in carved(s.lod)
        .by_openness(likeness, 0.06)
        .into_iter()
        .zip(BRONZES)
    {
        let part = s.m.smooth_part(colour);
        for t in triangles {
            part.add(&t.map(lay), &[[0, 1, 2]]);
        }
    }
    for (centre, size) in [
        (Vec3::new(0., 0.5, 0.), Vec3::new(0.8, 1.1, 0.9)),
        (Vec3::new(0., -0.18, -0.05), Vec3::new(0.5, 0.34, 0.6)),
    ] {
        s.m.collide(lay(centre), size * UNIT);
    }
}
