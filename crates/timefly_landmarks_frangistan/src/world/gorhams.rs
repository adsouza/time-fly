//! Gorham's Cave on the eastern cliff of Gibraltar: a steep limestone sea cliff pierced by a tall
//! narrow fissure entrance where the last Neanderthals looked out across a wider coastal plain.
//! `+z` faces east over the terrace and Mediterranean.
use super::*;
use crate::sculpt::{carve, melt};

const ROCK: Colour = [196, 192, 180];
const SHADE: Colour = [152, 148, 138];
const DEEP: Colour = [96, 94, 88];
const TIMBER: Colour = [118, 88, 58];
const EARTH: Colour = [150, 128, 96];
const HIDE: Colour = [148, 114, 82];
const HALF: Vec2 = Vec2::new(38., 31.);

/// Signed distance to the Gibraltar sea cliff and tall Gothic-like fissure cave.
fn rock(p: Vec3) -> f32 {
    let ragged = 1.1 * (p.x * 0.21 + 1.2 * (p.y * 0.16 + 0.4).sin()).sin()
        + 0.45 * (p.y * 0.75 + p.x * 0.35).sin()
        + 0.25 * (p.x * 0.85 - p.z * 0.5).sin();
    let front = p.z - 8. - ragged + 0.08 * p.y;
    let ridge = 32. - 0.015 * p.x * p.x - 0.25 * (4. - p.z).max(0.) + 1.1 * (p.x * 0.24).sin();
    let mut d = -melt(-front, -(p.y - ridge) * 0.85, 2.8);
    // Coastal sandy terrace before the mouth.
    let out = (p.xz() / (HALF - 2.5)).length();
    d = melt(d, p.y - 1.0 * (1. - 0.9 * out.powi(8)), 2.);
    let edge = (out - 1.) * 22.;
    d = -melt(-d, -edge, 2.);

    // Tall narrow sea-cut fissure opening toward +z.
    let deep = ((8. - p.z) / 18.).clamp(-0.5, 1.2);
    let wide = 5.4 * (1. - 0.35 * deep.max(0.).powi(2));
    let high = 16.0 * (1. - 0.35 * deep.max(0.));
    let q = Vec2::new((p.x + 0.2 * ragged) / wide, (p.y - 1.0) / high);
    let hollow = ((q.length() - 1.) * wide * 1.1)
        .max(-(p.z + 10.))
        .max(1.0 - p.y);
    carve(d, hollow, 0.8)
}

pub(super) fn cave(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.95,
        Lod::Mid => 1.7,
        Lod::Far => 3.3,
    };
    let (lo, hi) = (
        Vec3::new(-HALF.x, -2., -HALF.y),
        Vec3::new(HALF.x, 35., HALF.y),
    );
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADE, ROCK], None);
    s.solid_rock(HALF, 33., 2., rock);
    match s.phase {
        Some("fires") => {
            for (x, z) in [(-1.4, 4.8), (1.6, 5.8)] {
                for i in 0..7 {
                    let p = Vec2::new(x, z) + radial(i, 7) * 0.6;
                    s.block(SHADE, [p.x, p.y, 0.26, 0.26], 1.0, 1.3);
                }
                s.roundel(DARK, [x, z], &[(0.48, 1.0), (0.18, 1.2)]);
                s.roundel(
                    [228, 130, 46],
                    [x, z],
                    &[(0.24, 1.1), (0.24, 1.32), (0., 1.85)],
                );
            }
            for x in [2.8, 4.2] {
                s.beam(TIMBER, Vec3::new(x, 1.0, 8.6), Vec3::new(x, 2.9, 7.8), 0.05);
            }
            let pelt = [
                Vec3::new(2.7, 1.1, 8.7),
                Vec3::new(4.3, 1.1, 8.7),
                Vec3::new(4.2, 2.8, 7.9),
                Vec3::new(2.8, 2.8, 7.9),
            ];
            for out in [Vec3::Z, Vec3::NEG_Z] {
                face(s.m.part(HIDE), &pelt, out);
            }
        }
        Some("dug") => {
            s.block(DARK, [-0.5, 4.2, 3.0, 2.8], 0.9, 1.16);
            for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let p = Vec2::new(-0.5, 4.2) + Vec2::new(u * 3.0, v * 2.8) * 0.5;
                s.beam(METAL, point(p, 1.0), point(p, 1.85), 0.04);
            }
            s.block(EARTH, [1.5, 6.2, 1.4, 1.0], 0.9, 1.42);
            s.block(TIMBER, [-2.4, 7.6, 1.2, 4.8], 0.95, 1.2);
        }
        _ => (),
    }
    s.m.one_finish_a_colour();
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_landmarks_kit::test_models::blocked;

    #[test]
    fn a_fly_can_go_into_gorhams_cave() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = crate::world::build("gorhams-cave", Some("empty"), None, lod).unwrap();
            let (mut top, mut mx, mut mz, mut tris) = (0.0_f32, 0.0_f32, 0.0_f32, 0usize);
            for t in m.triangles() {
                tris += 1;
                for p in t {
                    top = top.max(p.y);
                    mx = mx.max(p.x.abs());
                    mz = mz.max(p.z.abs());
                }
            }
            assert!(top > 20.0 && tris > 0 && tris <= 65_000 && mx <= 40.0 && mz <= 33.0);
        }
        let m = crate::world::build("gorhams-cave", Some("empty"), None, Lod::Full).unwrap();
        for z in [16., 9., 3., -2., -7.] {
            assert!(!blocked(&m, Vec3::new(0., 4.0, z)), "shut at {z}");
        }
        assert!(blocked(&m, Vec3::new(0., 22., -5.)), "no roof");
        assert!(blocked(&m, Vec3::new(0., 4.0, -15.)), "no back wall");
    }
}
