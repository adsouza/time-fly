//! The rider of Madara: a Bulgar khan on horseback, carved high on a cliff with his dog behind
//! him and a lion under his horse. `+x` looks out from the cliff, to the west.
use super::*;

const ROCK: Colour = [174, 162, 136];
const SHADE: Colour = [167, 155, 130];
const DEEP: Colour = [156, 145, 121];
const TURF: Colour = [116, 136, 74];
const CARVED: Colour = [210, 178, 142];
const HALF: Vec2 = Vec2::new(60., 120.);
const TALL: f32 = 100.;
/// Where the relief is: its height over the foot of the cliff, and the smoothed panel's face.
const UP: f32 = 23.;
const FACE: f32 = 22.;

/// How high the fallen earth under the cliff stands, `x` out from it.
fn slope(x: f32) -> f32 {
    12.5 * ((HALF.x - 4. - x) / 34.).clamp(0., 1.) - 1.5
}

/// The cliff's rock, less than nothing inside.
fn cliff(p: Vec3) -> f32 {
    let bulge = 3.4 * (p.z * 0.055).sin()
        + 1.5 * (p.z * 0.13 + 1.9 * (p.z * 0.047 + 1.).sin()).sin()
        + 0.8 * (p.z * 0.29 + 2.3 * (p.z * 0.071).sin()).sin();
    // The panel is smooth, and its surroundings close to it.
    let near = (-(Vec2::new(p.z, p.y - UP - 1.4) / Vec2::new(9., 7.)).length_squared()).exp();
    let lean = 0.09 * (p.y - UP);
    // Toward its ends the cliff bends back into the hill and comes down with it.
    let bend = ((p.z.abs() - 62.) / 50.).max(0.).powi(2);
    // Beds stand out one over another, away from the panel.
    let bed = 0.17 * p.y + 1.3 * (0.045 * p.y).sin();
    let beds = 1.7 * (bed + 0.3 * (0.02 * p.z).sin()).sin().powi(5);
    let face = p.x - FACE - 0.6 - (bulge + beds) * (1. - near) + lean + 0.5 * near + 52. * bend;
    let top = p.y - TALL + 5. + 2.4 * (p.z * 0.06 + 1.).sin() + 1.6 * (p.z * 0.23).sin()
        - 0.03 * (p.x + HALF.x)
        + 16. * bend;
    let end = p.z.abs() - HALF.y + 4. + 0.25 * p.y.max(0.) + 1.5 * (p.y * 0.2).sin();
    // Fallen rock along the foot.
    let foot = 0.75 * (p.y - slope(p.x));
    face.max(top).min(foot).max(end).max(-p.x - HALF.x + 1.)
}

pub(super) fn rider(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let cell = [2.6, 4.6, 9.][s.steps(0, 1, 2)];
        let (lo, hi) = (
            Vec3::new(-HALF.x, -cell, -HALF.y),
            Vec3::new(HALF.x, TALL + 6., HALF.y),
        );
        s.rock_skin(
            cliff,
            [lo, hi],
            cell,
            [DEEP, SHADE, ROCK],
            Some((-1., TURF)),
        );
        s.solid_rock(HALF, TALL + 4., 6., cliff);
        panel(s);
    });
    for i in 0..s.steps(60, 34, 14) {
        let p = Vec2::new(
            30. + 24. * spread(i * 3 + 1),
            2. * (HALF.y - 12.) * (spread(i * 5 + 2) - 0.5),
        );
        let y = slope(p.x);
        if p.y.abs() > 9. {
            s.tree(p, y - 0.5, 6. + 5. * spread(i));
        }
    }
    if s.phase == Some("now") {
        // The platform and the steps up to it.
        s.block(TIMBER, [41., 0., 5., 9.], 0., 8.6);
        for z in [-4.3, 4.3] {
            s.beam(
                STEEL,
                Vec3::new(38.6, 9.6, z),
                Vec3::new(43.4, 9.6, z),
                0.05,
            );
        }
        s.climb(
            PATCH,
            Vec3::new(57., 0., 0.),
            Vec3::new(43.6, 8.6, 0.),
            2.4,
            0.,
        );
    }
}

/// The carving, about 3 m high, on its smoothed face.
fn panel(s: &mut Site) {
    let x = FACE;
    s.block(ROCK, [x - 1.5, 0., 3., 8.6], UP - 1.6, UP + 4.4);
    let out = Vec2::X;
    let at = |deep: f32| Vec3::new(x + deep, UP, 0.);
    // Seen from the front, the rider goes to the right. `out.perp()` is `+z`, to the left.
    let shape = |line: &[(f32, f32)]| -> Vec<Vec2> {
        line.iter().map(|&(u, y)| Vec2::new(-u, y)).collect()
    };
    let horse = shape(&[
        (-1.05, 1.5),
        (-1.35, 1.35),
        (-1.5, 0.7),
        (-1.38, 0.7),
        (-1.2, 1.1),
        (-1.1, 0.85),
        (-1.22, 0.45),
        (-1.12, 0.),
        (-0.95, 0.),
        (-0.98, 0.42),
        (-0.72, 0.85),
        (0.45, 0.8),
        (0.55, 0.4),
        (0.48, 0.),
        (0.66, 0.),
        (0.76, 0.45),
        (0.86, 0.8),
        (1.2, 0.75),
        (1.12, 0.5),
        (1.26, 0.46),
        (1.38, 0.9),
        (1., 1.2),
        (1.06, 1.6),
        (1.3, 1.95),
        (1.62, 1.9),
        (1.66, 2.08),
        (1.3, 2.35),
        (1.1, 2.4),
        (0.8, 1.95),
        (0.5, 1.6),
    ]);
    s.relief(CARVED, at(-0.02), out, &horse, 0.24);
    let man = shape(&[
        (-0.4, 1.5),
        (-0.46, 2.2),
        (-0.3, 2.5),
        (-0.24, 2.62),
        (-0.3, 2.85),
        (-0.12, 3.02),
        (0.08, 2.92),
        (0.1, 2.68),
        (0.02, 2.55),
        (0.3, 2.3),
        (0.72, 2.1),
        (0.7, 1.96),
        (0.2, 2.05),
        (0.12, 1.55),
        (0.3, 1.1),
        (0.42, 0.72),
        (0.2, 0.7),
        (0.02, 1.),
        (-0.1, 1.5),
    ]);
    s.relief(PATCH, at(0.2), out, &man, 0.2);
    let dog = shape(&[
        (-2.9, 0.1),
        (-2.75, 0.5),
        (-3., 0.75),
        (-2.6, 0.72),
        (-2.1, 0.78),
        (-1.95, 0.98),
        (-1.72, 0.86),
        (-1.85, 0.66),
        (-2., 0.3),
        (-1.85, 0.08),
        (-2.1, 0.08),
        (-2.25, 0.42),
        (-2.6, 0.4),
        (-2.66, 0.1),
    ]);
    s.relief(CARVED, at(-0.02), out, &dog, 0.16);
    let lion = shape(&[
        (0.6, -0.75),
        (0.7, -0.3),
        (1.1, -0.18),
        (1.6, -0.2),
        (1.95, 0.),
        (2.3, -0.1),
        (2.35, -0.4),
        (2.1, -0.5),
        (2.05, -0.8),
        (1.85, -0.8),
        (1.8, -0.5),
        (1.1, -0.5),
        (1., -0.8),
        (0.8, -0.8),
    ]);
    s.relief(CARVED, at(-0.02), out, &lion, 0.18);
    // The spear that has struck the lion, and lines of Greek letters.
    s.beam(
        CARVED,
        Vec3::new(x + 0.12, UP + 2.15, -0.2),
        Vec3::new(x + 0.12, UP - 0.3, -1.7),
        0.05,
    );
    if s.near() {
        for i in 0..7 {
            for side in [-1., 1.] {
                let y = UP + 0.5 + 0.42 * i as f32;
                s.block(DEEP, [x, side * 3.3, 0.05, 1.5], y, y + 0.14);
            }
        }
    }
}
