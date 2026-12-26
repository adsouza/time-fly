//! The Fighting Cocks of Ha Long Bay: two small limestone stacks on thin legs, beak to beak over
//! the water. `+x` runs east, from the cock to the hen.
use super::*;
use crate::sculpt::{carve, melt};

const HALF: Vec2 = Vec2::new(23., 10.);
const ROCK: Colour = [158, 152, 138];
const SHADOW: Colour = [118, 114, 104];
const DEEP: Colour = [78, 78, 72];

/// The distance to an upright egg of radii `r` about `c`, near enough.
fn egg(p: Vec3, c: [f32; 3], r: [f32; 3]) -> f32 {
    let r = Vec3::from(r);
    (((p - Vec3::from(c)) / r).length() - 1.) * r.min_element()
}

fn rock(p: Vec3) -> f32 {
    let ragged = 0.3 * (0.9 * p.x + 1.3 * (0.8 * p.y).sin()).sin()
        + 0.2 * (1.7 * p.z - 0.9 * p.y).sin()
        + 0.13 * (2.6 * p.x + 1.9 * p.z + 1.2 * p.y).sin();
    // The cock: foot, body, a tail that stands up behind and a head held high.
    let cock = [
        egg(p, [-11., -2., 0.], [6.4, 1.9, 4.6]),
        egg(p, [-11.4, 1.6, 0.2], [2.7, 3.4, 2.2]),
        egg(p, [-11.6, 5.8, 0.], [6., 3., 3.7]),
        egg(p, [-15.6, 8., -0.3], [2.5, 3., 2.6]),
        egg(p, [-7.2, 8.6, 0.2], [2.4, 3.5, 2.3]),
        egg(p, [-4.8, 9., 0.2], [2., 1., 1.1]),
    ];
    // The hen, lower and rounder.
    let hen = [
        egg(p, [9.4, -2., 0.], [6., 1.9, 4.4]),
        egg(p, [9.8, 1.4, -0.2], [2.5, 3.2, 2.1]),
        egg(p, [10., 5.2, 0.], [6.2, 2.8, 3.9]),
        egg(p, [14.4, 6.8, 0.], [2.5, 2.2, 2.5]),
        egg(p, [5., 7.2, 0.], [2., 2.6, 1.9]),
        egg(p, [3.1, 7.4, 0.], [1.6, 0.8, 0.9]),
    ];
    let join = |parts: [f32; 6]| parts.into_iter().reduce(|a, b| melt(a, b, 1.6));
    let d = join(cock).unwrap_or(9.).min(join(hen).unwrap_or(9.)) + ragged;
    // The tide has eaten a groove round both.
    let groove = (p.y - 1.1).abs() - 0.5;
    let core = 1.9 - (p.x + 11.4).hypot(p.z).min((p.x - 9.8).hypot(p.z));
    carve(d, groove.max(core), 0.8)
}

pub(super) fn cocks(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.42,
        Lod::Mid => 0.75,
        Lod::Far => 1.4,
    };
    let (lo, hi) = (point(-HALF, -3.4), point(HALF, 13.6));
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADOW, ROCK], None);
    s.solid_rock(HALF, 13., 0.5, rock);
    // Shrubs grow on their backs.
    for i in 0..s.steps(26, 18, 10) {
        let bird = if i % 2 == 0 { -11.6 } else { 10. };
        let p = Vec2::new(
            bird + 10. * (spread(i * 7 + 2) - 0.5),
            4.6 * (spread(i * 3 + 8) - 0.5),
        );
        let y = (12..46)
            .rev()
            .map(|k| 0.25 * k as f32)
            .find(|&y| rock(point(p, y)) < 0.);
        if let Some(y) = y {
            s.tree(p, y - 0.2, 0.9 + 0.8 * spread(i));
        }
    }
}
