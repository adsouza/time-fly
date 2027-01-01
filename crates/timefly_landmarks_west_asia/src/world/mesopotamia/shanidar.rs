//! Shanidar Cave in the Zagros Mountains of northern Iraq: a wide arched cavern in ochre
//! limestone where Neanderthals sheltered and buried their dead. `+z` faces south down the valley.
use super::*;
use crate::sculpt::{carve, melt};

const ROCK: Colour = [194, 172, 138];
const SHADE: Colour = [152, 132, 102];
const DEEP: Colour = [96, 82, 66];
const HALF: Vec2 = Vec2::new(46., 36.);

/// Signed distance to the Zagros ochre limestone cliff (negative inside rock).
fn rock(p: Vec3) -> f32 {
    let ragged = 1.4 * (p.x * 0.16 + 1.1 * (p.y * 0.19 + 0.3).sin()).sin()
        + 0.55 * (p.y * 0.72 + p.x * 0.29).sin()
        + 0.3 * (p.x * 0.8 - p.z * 0.45).sin();
    let front = p.z - 12. - ragged + 0.14 * p.y;
    let ridge = 26. - 0.009 * p.x * p.x - 0.36 * (6. - p.z).max(0.)
        + 1.3 * (p.x * 0.2).sin()
        + 0.7 * (p.z * 0.26).sin();
    let mut d = -melt(-front, -(p.y - ridge) * 0.82, 3.2);
    let out = (p.xz() / (HALF - 2.5)).length();
    d = melt(d, p.y - 1.1 * (1. - 0.9 * out.powi(8)), 2.);
    let edge = (out - 1.) * 24.;
    d = -melt(-d, -edge, 2.);

    // Broad triangular-arched Zagros cavern opening toward +z.
    let deep = ((12. - p.z) / 22.).clamp(-0.5, 1.2);
    let wide = 15.0 * (1. - 0.36 * deep.max(0.).powi(2));
    let high = 10.5 * (1. - 0.30 * deep.max(0.));
    let q = Vec2::new((p.x + 0.3 * ragged) / wide, (p.y - 1.0) / high);
    let hollow = ((q.length() - 1.) * high * 0.82)
        .max(-(p.z + 10.))
        .max(1.0 - p.y);
    carve(d, hollow, 0.9)
}

pub(super) fn cave(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 1.0,
        Lod::Mid => 1.8,
        Lod::Far => 3.5,
    };
    let (lo, hi) = (
        Vec3::new(-HALF.x, -2., -HALF.y),
        Vec3::new(HALF.x, 30., HALF.y),
    );
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADE, ROCK], None);
    s.solid_rock(HALF, 28., 2., rock);
    match s.phase {
        Some("fires") => {
            for (x, z) in [(-4.8, 6.0), (4.2, 6.6)] {
                for i in 0..8 {
                    let p = Vec2::new(x, z) + radial(i, 8) * 0.78;
                    s.block(SHADE, [p.x, p.y, 0.34, 0.34], 1.0, 1.35);
                }
                s.roundel(DARK, [x, z], &[(0.62, 1.0), (0.22, 1.26)]);
                s.roundel(
                    [228, 128, 44],
                    [x, z],
                    &[(0.30, 1.1), (0.30, 1.38), (0., 2.05)],
                );
            }
            for i in 0..5 {
                let p = Vec3::new(-8.0, 1.2 + 0.1 * i as f32, 7.2 + 0.2 * i as f32);
                s.beam(TIMBER, p, p + Vec3::X * 1.8, 0.07);
            }
        }
        Some("dug") => {
            for (x, z, l, w) in [(-3.0, 3.0, 4.0, 3.0), (4.2, 1.5, 3.2, 2.8)] {
                s.block(DARK, [x, z, l, w], 0.9, 1.18);
                for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    let p = Vec2::new(x, z) + Vec2::new(u * l, v * w) * 0.5;
                    s.beam(METAL, point(p, 1.0), point(p, 1.95), 0.04);
                }
                s.block(EARTH, [x + 0.55 * l, z + 0.75 * w, 1.8, 1.3], 0.9, 1.55);
            }
        }
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_landmarks_kit::test_models::blocked;

    #[test]
    fn a_fly_can_go_into_shanidar_cave() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = crate::world::build("shanidar-cave", Some("empty"), None, lod).unwrap();
            let (mut top, mut mx, mut mz, mut tris) = (0.0_f32, 0.0_f32, 0.0_f32, 0usize);
            for t in m.triangles() {
                tris += 1;
                for p in t {
                    top = top.max(p.y);
                    mx = mx.max(p.x.abs());
                    mz = mz.max(p.z.abs());
                }
            }
            assert!(top > 20.0 && tris > 0 && tris <= 65_000 && mx <= 48.0 && mz <= 38.0);
        }
        let m = crate::world::build("shanidar-cave", Some("empty"), None, Lod::Full).unwrap();
        for z in [18., 10., 4., -2., -8.] {
            assert!(!blocked(&m, Vec3::new(0., 3.5, z)), "shut at {z}");
        }
        assert!(blocked(&m, Vec3::new(0., 16., -6.)), "no roof");
        assert!(blocked(&m, Vec3::new(0., 3.5, -18.)), "no back wall");
    }
}
