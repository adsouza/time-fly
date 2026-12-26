//! The bell caves of Bet Guvrin: chalk pits dug from a small hole in the hard crust downward,
//! wider and wider, until they met. The floor lies 16 m under the fields.
use super::*;
use crate::sculpt::{carve, melt};

const CHALK: Colour = [232, 222, 196];
const SHADE: Colour = [206, 192, 162];
const DEEP: Colour = [160, 144, 116];
const TURF: Colour = [172, 162, 116];
const TOP: f32 = 16.;
const HALF: Vec2 = Vec2::new(48., 34.);

/// Each bell: where its hole is, its radius on the floor and whether its crown has fallen in.
const BELLS: [(f32, f32, f32, bool); 9] = [
    (-28., -12., 11., false),
    (-10., -15., 12., true),
    (10., -13., 11.5, false),
    (28., -14., 10., false),
    (-24., 9., 11., false),
    (-3., 6., 13., false),
    (18., 8., 12., true),
    (35., 6., 7., false),
    (-37., -1., 6., false),
];

/// The distance to the chalk at `p`, below 0 inside.
fn chalk(p: Vec3, open: bool) -> f32 {
    let ragged = 0.22 * (p.x * 0.7 + p.y * 1.3).sin() + 0.18 * (p.z * 0.9 - p.y * 0.8).sin();
    let mut d = p.y - TOP;
    for (x, z, r, fallen) in BELLS {
        let q = Vec2::new(p.x - x, p.z - z);
        let t = (p.y / TOP).clamp(0., 1.);
        // A bell: straight-sided below, closing to a hole a metre or two across.
        let neck = if fallen && open { 0.52 * r } else { 1.3 };
        let wide = neck + (r - neck) * (1. - t.powf(2.2)).max(0.).powf(0.62);
        let bell = (q.length() - wide - ragged) * 0.75;
        d = carve(d, bell, 0.5);
    }
    // An open cut leads in from the south.
    let way = ((p.x + 3.).abs() - 3.2).max(6. - p.z) * 0.9;
    d = carve(d, way, 0.5);
    // The floor, level with earth trodden down over the dust of the quarrying.
    melt(
        d,
        p.y - 0.75 - 0.14 * (p.x * 0.4).sin() * (p.z * 0.5).cos(),
        0.2,
    )
}

pub(super) fn bells(s: &mut Site) {
    let open = s.phase != Some("quarry");
    let cell = match s.lod {
        Lod::Full => 1.05,
        Lod::Mid => 1.9,
        Lod::Far => 3.6,
    };
    let rock = |p: Vec3| {
        let edge = (p.x.abs() - HALF.x + 0.6).max(p.z.abs() - HALF.y + 0.6);
        chalk(p, open).max(edge)
    };
    let (lo, hi) = (point(-HALF, -1.), point(HALF, TOP + 3.));
    s.rock_skin(
        rock,
        [lo, hi],
        cell,
        [DEEP, SHADE, CHALK],
        Some((TOP - 1.5, TURF)),
    );
    s.solid_rock(HALF, TOP + 1., 2., rock);
    // Thin turf on the hard crust, away from the holes.
    let clear = |p: Vec2| {
        BELLS.iter().all(|&(x, z, r, fallen)| {
            let hole = if fallen && open { 0.52 * r } else { 1.3 };
            p.distance(Vec2::new(x, z)) > hole + 2.6
        }) && ((p.x + 3.).abs() > 6. || p.y < 2.)
    };
    for i in 0..s.steps(240, 90, 24) {
        let p = Vec2::new(spread(i * 2 + 1) - 0.5, spread(i * 5 + 3) - 0.5) * (HALF - 3.) * 2.;
        if clear(p) {
            let r = 0.7 + 1.2 * spread(i + 9);
            let c = if i % 3 == 0 { LEAF } else { SCRUB };
            s.roundel(
                c,
                p.into(),
                &[
                    (r, TOP - 0.3),
                    (0.7 * r, TOP + 0.5 * r),
                    (0., TOP + 0.7 * r),
                ],
            );
        }
    }
    // One tall carob keeps the same height at every distance.
    s.tree(Vec2::new(40., 26.), TOP - 0.2, 6.);
    if open {
        for (i, &(x, z, r, fallen)) in BELLS.iter().enumerate() {
            if fallen {
                s.strewn(CHALK, [x, z, r, r], 0.7, s.steps(12, 6, 3), 2.);
                s.tree(Vec2::new(x + 0.2 * r, z), 0.8, 5. + i as f32 * 0.3);
            }
        }
    } else {
        // Blocks cut and stacked, and the windlass over each hole.
        for &(x, z, _, _) in &BELLS {
            for i in 0..s.steps(6, 4, 2) {
                let p = [x + 2. + 0.8 * (i % 3) as f32, z + 3. + 0.8 * (i / 3) as f32];
                s.block(CHALK, [p[0], p[1], 0.7, 0.7], 0.7, 1.4);
            }
            for side in [-1.8, 1.8] {
                let p = Vec2::new(x + side, z);
                s.beam(TIMBER, point(p, TOP - 0.2), point(p, TOP + 1.6), 0.09);
            }
            let y = TOP + 1.5;
            s.beam(
                TIMBER,
                Vec3::new(x - 2., y, z),
                Vec3::new(x + 2., y, z),
                0.11,
            );
            if s.near() {
                s.beam(TIMBER, Vec3::new(x, y, z), Vec3::new(x, 3., z), 0.04);
            }
        }
    }
}
