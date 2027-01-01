//! Denisova Cave in the Altai Mountains: a limestone cliff housing a vaulted Main Chamber, the
//! East Gallery alcove, and a skylight chimney where Denisovans and Neanderthals both sheltered.
//! `+z` looks out toward the Anuy river valley.
use super::*;
use crate::sculpt::{carve, melt};

const ROCK: Colour = [166, 168, 162];
const SHADE: Colour = [128, 130, 126];
const DEEP: Colour = [82, 84, 82];
const EARTH: Colour = [128, 108, 84];
const TIMBER: Colour = [116, 86, 56];
const BONE: Colour = [218, 210, 192];
const HIDE: Colour = [148, 110, 76];
const HALF: Vec2 = Vec2::new(41., 32.);

/// Signed distance to the Altai limestone cliff (negative inside rock).
fn rock(p: Vec3) -> f32 {
    let ragged = 1.2 * (p.x * 0.17 + 1.3 * (p.y * 0.19 + 0.4).sin()).sin()
        + 0.55 * (p.y * 0.68 + p.x * 0.31).sin()
        + 0.3 * (p.x * 0.77 - p.z * 0.45).sin();
    let front = p.z - 10. - ragged + 0.12 * p.y;
    let ridge = 24. - 0.012 * p.x * p.x - 0.38 * (5. - p.z).max(0.)
        + 1.4 * (p.x * 0.21).sin()
        + 0.7 * (p.z * 0.29).sin();
    let mut d = -melt(-front, -(p.y - ridge) * 0.85, 3.);
    let out = (p.xz() / (HALF - 2.5)).length();
    d = melt(d, p.y - 1.1 * (1. - 0.9 * out.powi(8)), 2.);
    let edge = (out - 1.) * 22.;
    d = -melt(-d, -edge, 2.);

    // Main Chamber vaulted arch opening at +z.
    let deep = ((10. - p.z) / 18.).clamp(-0.6, 1.2);
    let wide = 8.2 * (1. - 0.32 * deep.max(0.).powi(2));
    let high = 8.5 * (1. - 0.25 * deep.max(0.));
    let main_q = Vec2::new((p.x + 0.25 * ragged) / wide, (p.y - 1.0) / high);
    let main = ((main_q.length() - 1.) * high * 0.8)
        .max(-(p.z + 8.))
        .max(1.0 - p.y);
    // East Gallery alcove branching to +x.
    let east_q = Vec3::new((p.x - 9.5) / 6.2, (p.y - 1.2) / 5.0, (p.z + 1.5) / 4.2);
    let east = ((east_q.length() - 1.) * 4.5).max(1.0 - p.y);
    // Natural skylight chimney rising from the Main Chamber vault.
    let chimney = (Vec2::new(p.x + 0.8, p.z + 1.2).length() - 1.8).max(5.5 - p.y);

    carve(carve(carve(d, main, 0.9), east, 0.8), chimney, 0.7)
}

fn hearth(s: &mut Site, x: f32, z: f32, lit: bool) {
    for i in 0..8 {
        let p = Vec2::new(x, z) + radial(i, 8) * 0.72;
        s.block(SHADE, [p.x, p.y, 0.30, 0.30], 1.0, 1.32);
    }
    s.roundel(DARK, [x, z], &[(0.58, 1.0), (0.22, 1.24)]);
    if lit {
        s.roundel(
            [228, 130, 48],
            [x, z],
            &[(0.28, 1.1), (0.28, 1.35), (0., 1.95)],
        );
    }
}

pub(super) fn cave(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.9,
        Lod::Mid => 1.6,
        Lod::Far => 3.2,
    };
    let (lo, hi) = (
        Vec3::new(-HALF.x, -2., -HALF.y),
        Vec3::new(HALF.x, 28., HALF.y),
    );
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADE, ROCK], None);
    s.solid_rock(HALF, 26., 2., rock);
    match s.phase {
        Some("fires") => {
            hearth(s, -2.5, 5.2, true);
            hearth(s, 3.0, 6.2, true);
            for i in 0..4 {
                let p = Vec3::new(-5.2, 1.2 + 0.1 * i as f32, 6.2 + 0.18 * i as f32);
                s.beam(TIMBER, p, p + Vec3::X * 1.5, 0.06);
            }
        }
        Some("needles") => {
            hearth(s, -2.2, 5.0, true);
            hearth(s, 3.2, 6.0, true);
            // Hide drying rack and bone-working stone where eyed needles were shaped.
            for x in [4.8, 6.6] {
                s.beam(TIMBER, Vec3::new(x, 1.0, 8.8), Vec3::new(x, 3.0, 8.0), 0.06);
            }
            let pelt = [
                Vec3::new(4.7, 1.1, 8.9),
                Vec3::new(6.7, 1.1, 8.9),
                Vec3::new(6.6, 2.9, 8.1),
                Vec3::new(4.8, 2.9, 8.1),
            ];
            for out in [Vec3::Z, Vec3::NEG_Z] {
                face(s.m.part(HIDE), &pelt, out);
            }
            s.block(SHADE, [1.2, 4.2, 0.9, 0.7], 1.0, 1.48);
            s.beam(
                BONE,
                Vec3::new(1.0, 1.52, 4.2),
                Vec3::new(1.38, 1.52, 4.24),
                0.025,
            );
        }
        Some("dug") => {
            // Excavation grid trenches and wooden walkways inside the chamber.
            for (x, z, l, w) in [(-2.0, 4.0, 3.2, 2.6), (3.4, 2.5, 2.4, 2.2)] {
                s.block(DARK, [x, z, l, w], 0.9, 1.18);
                for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    let p = Vec2::new(x, z) + Vec2::new(u * l, v * w) * 0.5;
                    s.beam(METAL, point(p, 1.0), point(p, 1.9), 0.04);
                }
                s.block(EARTH, [x + 0.55 * l, z + 0.7 * w, 1.5, 1.1], 0.9, 1.46);
            }
            s.block(TIMBER, [0.4, 7.6, 1.6, 5.2], 0.95, 1.18);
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
    fn a_fly_can_go_into_denisova_cave() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = crate::world::build("denisova-cave", Some("empty"), None, lod).unwrap();
            let (mut top, mut mx, mut mz, mut tris) = (0.0_f32, 0.0_f32, 0.0_f32, 0usize);
            for t in m.triangles() {
                tris += 1;
                for p in t {
                    top = top.max(p.y);
                    mx = mx.max(p.x.abs());
                    mz = mz.max(p.z.abs());
                }
            }
            assert!(top > 20.0 && tris > 0 && tris <= 65_000 && mx <= 43.0 && mz <= 34.0);
        }
        let m = crate::world::build("denisova-cave", Some("empty"), None, Lod::Full).unwrap();
        for z in [16., 10., 4., -2., -5.] {
            assert!(!blocked(&m, Vec3::new(0., 3.5, z)), "shut at {z}");
        }
        assert!(blocked(&m, Vec3::new(0., 13., -4.)), "no roof");
        assert!(blocked(&m, Vec3::new(0., 3.5, -14.)), "no back wall");
    }
}
