//! Um Fruth, the easiest of Wadi Rum's rock bridges to walk up to: wind and rain have cut a hole
//! through a fin of sandstone and left an arch whose top stands 15 m over the sand. `+x` runs
//! along the fin.
use super::*;
use crate::sculpt::{carve, egg, limb, melt};

const RED_ROCK: Colour = [190, 120, 80];
const SHADE: Colour = [162, 96, 64];
const DEEP: Colour = [118, 70, 50];
const HALF: Vec2 = Vec2::new(38., 26.);

/// The distance to the rock at `p`, below 0 inside.
fn rock(p: Vec3) -> f32 {
    // Beds of sandstone weather into shelves.
    let shelf = 0.42 * (p.y * 1.7 + 0.5 * (p.x * 0.21).sin() + 0.4 * (p.z * 0.3).sin()).sin()
        + 0.2 * (p.x * 0.6 + p.z * 0.8).sin();
    let v = Vec3::new;
    let mut d = egg(p, v(-20., 1., -1.), v(14.5, 12.2, 9.5));
    d = melt(d, egg(p, v(-12.5, 3., 1.), v(6.4, 9., 5.4)), 2.5);
    d = melt(d, egg(p, v(15., 0., 0.), v(9., 9.4, 7.6)), 2.5);
    d = melt(d, egg(p, v(25., 0., -4.), v(9., 5.8, 9.)), 2.5);
    // The bridge itself, thickest at the high side.
    let ends = [
        v(-13., 9.2, 0.6),
        v(-3., 12.8, 0.4),
        v(6., 11.8, 0.2),
        v(13., 6.6, 0.),
    ];
    for (i, w) in ends.windows(2).enumerate() {
        let r = [2.3, 1.95, 1.8, 2.4];
        d = melt(d, limb(p, w[0], w[1], [r[i], r[i + 1]]), 1.2);
    }
    // Hollows worn into the foot of the fin.
    d = carve(d, egg(p, v(-24., 3.4, 9.2), v(4.6, 2.6, 2.6)), 0.8);
    d = carve(d, egg(p, v(16., 2.6, 7.6), v(3.2, 1.9, 1.9)), 0.8);
    d += shelf;
    // Sand drifted round the foot.
    let out = (p.xz() / (HALF - 1.5)).length();
    d = melt(d, p.y - 0.85 * (1. - out.powi(6)), 1.6);
    -melt(-d, -(out - 1.) * 22., 1.5)
}

pub(super) fn bridge(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.72,
        Lod::Mid => 1.2,
        Lod::Far => 2.,
    };
    let (lo, hi) = (point(-HALF, -2.), point(HALF, 17.));
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADE, RED_ROCK], None);
    s.solid_rock(HALF, 17., 1.5, rock);
    for i in 0..s.steps(26, 12, 4) {
        let way = radial(i * 7, 26);
        let p = way * Vec2::new(33., 21.) * (0.86 + 0.12 * spread(i * 3 + 1));
        let r = 0.35 + 0.5 * spread(i + 20);
        let y = 0.1;
        let c = if i % 3 == 0 { RED_ROCK } else { [140, 142, 98] };
        s.roundel(
            c,
            p.into(),
            &[(r, y), (0.8 * r, y + 0.8 * r), (0., y + 1.1 * r)],
        );
    }
}
