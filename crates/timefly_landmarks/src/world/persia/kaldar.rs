//! Kaldar, one of the caves above Khorramabad where Neanderthals and then the first modern people
//! of the Zagros made their fires.
use super::*;
use crate::sculpt::{carve, melt, surface};

const ROCK: Colour = [184, 176, 158];
const SHADE: Colour = [146, 138, 124];
const DEEP: Colour = [92, 86, 78];
const HALF: Vec2 = Vec2::new(44., 34.);

/// The distance to the rock at `p`, below 0 inside. The cave opens toward `+z`: 17 m wide, 7 m high
/// and 16 m deep.
fn rock(p: Vec3) -> f32 {
    let ragged = 1.3 * (p.x * 0.19 + 1.4 * (p.y * 0.17 + 0.6).sin()).sin()
        + 0.55 * (p.y * 0.75 + p.x * 0.33 + 1.1 * (p.x * 0.27).sin()).sin()
        + 0.3 * (p.x * 0.83 - p.y * 0.4 + p.z * 0.5).sin();
    let front = p.z - 9. - ragged + 0.14 * p.y;
    let ridge = 21. - 0.011 * p.x * p.x - 0.42 * (4. - p.z).max(0.)
        + 1.3 * (p.x * 0.23).sin()
        + 0.8 * (p.x * 0.5 + p.z * 0.2).sin();
    let mut d = -melt(-front, -(p.y - ridge) * 0.8, 3.);
    // The slope of earth and stones before the mouth.
    let out = (p.xz() / (HALF - 2.)).length();
    d = melt(d, p.y - 1.1 * (1. - 0.9 * out.powi(8)), 2.);
    let edge = (out - 1.) * 24.;
    d = -melt(-d, -edge, 2.);
    // A low arch of a room, narrowing inward.
    let deep = ((9. - p.z) / 16.).clamp(-0.6, 1.2);
    let wide = 8.5 * (1. - 0.5 * deep.max(0.).powi(2));
    let high = 7. * (1. - 0.45 * deep.max(0.));
    let q = Vec2::new((p.x + 0.3 * ragged) / wide, (p.y - 1.) / high);
    let hollow = ((q.length() - 1.) * high * 0.8)
        .max(-(p.z + 7.))
        .max(1.1 - p.y);
    carve(d, hollow, 0.8)
}

pub(super) fn cave(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.85,
        Lod::Mid => 1.5,
        Lod::Far => 3.2,
    };
    let (lo, hi) = (
        Vec3::new(-HALF.x, -2., -HALF.y),
        Vec3::new(HALF.x, 25., HALF.y),
    );
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADE, ROCK], None);
    s.solid_rock(HALF, 24., 2., rock);
    match s.phase {
        Some("fires") => {
            // Hearths by the mouth, wood beside them, and a windbreak of hides.
            for (x, z) in [(-3., 5.), (3.4, 6.6)] {
                for i in 0..9 {
                    let p = Vec2::new(x, z) + radial(i, 9) * 0.75;
                    s.block(SHADE, [p.x, p.y, 0.32, 0.32], 1., 1.35);
                }
                s.roundel(DARK, [x, z], &[(0.6, 1.), (0.2, 1.25)]);
                s.roundel(
                    [226, 128, 46],
                    [x, z],
                    &[(0.28, 1.1), (0.3, 1.35), (0., 2.)],
                );
            }
            for i in 0..5 {
                let p = Vec3::new(-5.4, 1.2 + 0.1 * i as f32, 6.4 + 0.2 * i as f32);
                s.beam(TIMBER, p, p + Vec3::X * 1.6, 0.07);
            }
            for x in [5.6, 7.4] {
                let foot = Vec3::new(x, 1., 9.6);
                s.beam(TIMBER, foot, foot + Vec3::new(0., 2.4, -1.), 0.06);
            }
            let hide = [
                Vec3::new(5.4, 1., 9.7),
                Vec3::new(7.6, 1., 9.7),
                Vec3::new(7.5, 3.2, 8.8),
                Vec3::new(5.5, 3.2, 8.8),
            ];
            for out in [Vec3::Z, Vec3::NEG_Z] {
                face(s.m.part([150, 112, 78]), &hide, out);
            }
        }
        Some("dug") => {
            // The diggers' square trenches, and the string round them.
            for (x, z, l) in [(-2.4, 5., 3.), (3., 3., 2.)] {
                s.block(DARK, [x, z, l, l], 0.9, 1.16);
                for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    let p = Vec2::new(x, z) + Vec2::new(u, v) * 0.5 * l;
                    s.beam(METAL, point(p, 1.), point(p, 1.9), 0.04);
                }
                s.block(EARTH, [x + 0.6 * l, z + 0.9 * l, 1.6, 1.2], 0.9, 1.5);
            }
        }
        _ => (),
    }
}

impl Site<'_> {
    /// The surface of `rock` between `lo` and `hi`, in three tones from the deepest hollows out.
    /// Level ground above `turf`'s height takes its colour instead.
    pub(in crate::world) fn rock_skin(
        &mut self,
        rock: impl Fn(Vec3) -> f32,
        [lo, hi]: [Vec3; 2],
        cell: f32,
        tones: [Colour; 3],
        turf: Option<(f32, Colour)>,
    ) {
        let skin = surface(&rock, lo, hi, cell);
        for (tone, c) in skin.by_openness(&rock, 2.6).into_iter().zip(tones) {
            for t in tone {
                let up = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().y;
                let c = match turf {
                    Some((lo, green)) if up > 0.9 && t[0].y > lo => green,
                    _ => c,
                };
                self.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
            }
        }
    }

    /// Boxes for `rock` up to `high` over a floor `half` each way, in columns `cell` wide. Over a
    /// cave its roof alone, so that a fly can go in.
    pub(in crate::world) fn solid_rock(
        &mut self,
        half: Vec2,
        high: f32,
        cell: f32,
        rock: impl Fn(Vec3) -> f32,
    ) {
        let n = (half / cell).as_ivec2();
        let top = (2. * high) as i32;
        for i in -n.x..n.x {
            for k in -n.y..n.y {
                let p = (Vec2::new(i as f32, k as f32) + 0.5) * cell;
                let mut from: Option<f32> = None;
                for j in 0..=top {
                    let y = 0.5 * j as f32;
                    let inside = j < top && rock(point(p, y)) < 0.;
                    match (inside, from) {
                        (true, None) => from = Some(y),
                        (false, Some(lo)) => {
                            if y - lo > 0.4 {
                                let size = Vec3::new(cell, y - lo, cell);
                                self.m.collide(point(p, 0.5 * (lo + y)), size);
                            }
                            from = None;
                        }
                        _ => (),
                    }
                }
            }
        }
    }
}
