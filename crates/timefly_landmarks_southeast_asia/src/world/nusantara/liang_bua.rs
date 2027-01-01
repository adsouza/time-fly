//! Liang Bua on Flores: a vaulted tropical karst limestone cavern where *Homo floresiensis*
//! sheltered for more than a hundred millennia. `+z` looks out toward the Wae Racang valley.
use super::*;
use crate::sculpt::{carve, melt};

const ROCK: Colour = [164, 158, 138];
const SHADE: Colour = [124, 120, 102];
const DEEP: Colour = [80, 76, 66];
const EARTH: Colour = [132, 106, 78];
const STALACTITE: Colour = [190, 180, 156];
const HALF: Vec2 = Vec2::new(43., 35.);

/// Signed distance to the Flores karst hill and wide dome cavern (negative inside rock).
fn rock(p: Vec3) -> f32 {
    let ragged = 1.4 * (p.x * 0.16 + 1.2 * (p.y * 0.18 + 0.5).sin()).sin()
        + 0.6 * (p.y * 0.6 + p.z * 0.27).sin()
        + 0.35 * (p.x * 0.72 - p.y * 0.4).sin();
    let q = Vec2::new(p.x / 36., (p.z + 5.) / 30.);
    let ridge = 25. - 14. * q.length_squared().min(1.6)
        + 1.3 * (p.x * 0.2).sin()
        + 0.8 * (p.z * 0.25).sin();
    let front = p.z - 12. - ragged + 0.10 * p.y;
    let mut d = -melt(-front, -(p.y - ridge) * 0.8, 3.5);
    let out = (p.xz() / (HALF - 2.5)).length();
    d = melt(d, p.y - 1.0 * (1. - 0.9 * out.powi(8)), 2.);
    let edge = (out - 1.) * 24.;
    d = -melt(-d, -edge, 2.);

    // Broad high cathedral dome opening wide at +z.
    let deep = ((12. - p.z) / 22.).clamp(-0.5, 1.2);
    let wide = 16.5 * (1. - 0.38 * deep.max(0.).powi(2));
    let high = 12.5 * (1. - 0.28 * deep.max(0.));
    let cq = Vec2::new((p.x + 0.3 * ragged) / wide, (p.y - 1.0) / high);
    let hollow = ((cq.length() - 1.) * high * 0.8)
        .max(-(p.z + 10.))
        .max(1.0 - p.y);
    carve(d, hollow, 1.0)
}

pub(super) fn cave(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 1.0,
        Lod::Mid => 1.8,
        Lod::Far => 3.5,
    };
    let (lo, hi) = (
        Vec3::new(-HALF.x, -2., -HALF.y),
        Vec3::new(HALF.x, 28., HALF.y),
    );
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADE, ROCK], Some((8., TURF)));
    s.solid_rock(HALF, 26., 2., rock);

    // Tropical karst stalactites hanging from the upper brow near the mouth.
    let cones = s.steps(7, 4, 2);
    for i in 0..cones {
        let u = (i as f32 / (cones.max(1) as f32)) - 0.45;
        let x = u * 18.0 + 0.8 * (i as f32 * 2.3).sin();
        let top = 12.0 - 0.03 * x * x;
        let len = 1.6 + 1.4 * spread(i * 5 + 1);
        s.beam(
            STALACTITE,
            Vec3::new(x, top + 0.4, 9.5 - 1.5 * spread(i * 3)),
            Vec3::new(x, top - len, 9.5 - 1.5 * spread(i * 3)),
            0.22,
        );
    }

    // Karst hilltop trees clear of the open cave mouth; keep the tallest across LODs for top_m.
    let mut hilltop = Vec::new();
    for i in 0..14 {
        let px = -28. + 56. * spread(i * 7 + 3);
        let pz = -24. + 20. * spread(i * 11 + 2);
        let top = (6..26)
            .rev()
            .map(|y| y as f32)
            .find(|&y| rock(Vec3::new(px, y, pz)) < 0.);
        if let Some(y) = top {
            hilltop.push((Vec2::new(px, pz), y - 0.7, 4.5 + 4.0 * spread(i)));
        }
    }
    let highest = hilltop.iter().map(|t| t.1 + t.2).fold(0., f32::max);
    let shown = s.steps(14, 7, 3);
    for (i, t) in hilltop.into_iter().enumerate() {
        if i < shown || t.1 + t.2 == highest {
            s.tree(t.0, t.1, t.2);
        }
    }

    match s.phase {
        Some("fires") => {
            for (x, z) in [(-4.2, 6.2), (3.8, 7.0)] {
                for i in 0..7 {
                    let p = Vec2::new(x, z) + radial(i, 7) * 0.65;
                    s.block(SHADE, [p.x, p.y, 0.28, 0.28], 1.0, 1.3);
                }
                s.roundel(DARK, [x, z], &[(0.5, 1.0), (0.2, 1.2)]);
                s.roundel(
                    [228, 128, 44],
                    [x, z],
                    &[(0.24, 1.1), (0.22, 1.32), (0., 1.85)],
                );
            }
        }
        Some("dug") => {
            for (x, z, l) in [(-3.0, 3.5, 3.4), (3.8, 2.0, 2.8)] {
                s.block(DARK, [x, z, l, l], 0.85, 1.15);
                for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    let p = Vec2::new(x, z) + Vec2::new(u, v) * 0.5 * l;
                    s.beam(METAL, point(p, 1.0), point(p, 1.85), 0.04);
                }
                s.block(EARTH, [x + 0.55 * l, z + 0.8 * l, 1.5, 1.1], 0.9, 1.45);
            }
            s.block(TIMBER, [0.0, 7.0, 12.0, 0.9], 1.0, 1.25);
        }
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_landmarks_kit::test_models::blocked;

    #[test]
    fn a_fly_can_go_into_liang_bua() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = crate::world::build("liang-bua", Some("empty"), None, lod).unwrap();
            let (mut top, mut mx, mut mz, mut tris) = (0.0_f32, 0.0_f32, 0.0_f32, 0usize);
            for t in m.triangles() {
                tris += 1;
                for p in t {
                    top = top.max(p.y);
                    mx = mx.max(p.x.abs());
                    mz = mz.max(p.z.abs());
                }
            }
            assert!(top > 20.0 && tris > 0 && tris <= 65_000 && mx <= 45.0 && mz <= 37.0);
        }
        let m = crate::world::build("liang-bua", Some("empty"), None, Lod::Full).unwrap();
        for z in [18., 10., 2., -4., -8.] {
            assert!(!blocked(&m, Vec3::new(0., 4.0, z)), "shut at {z}");
        }
        assert!(blocked(&m, Vec3::new(0., 17., -6.)), "no roof");
        assert!(blocked(&m, Vec3::new(0., 4.0, -18.)), "no back wall");
    }
}
