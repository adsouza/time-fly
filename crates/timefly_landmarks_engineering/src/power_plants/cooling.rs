//! The great cooling towers: hyperbolic shells of concrete on a ring of slanted legs.

use super::*;

/// A tower's narrowest radius and its mouth's, as shares of its foot's, and how high the narrowest
/// place lies.
const THROAT: f32 = 0.57;
const MOUTH: f32 = 0.62;
const THROAT_AT: f32 = 0.78;

/// The shell's radius (m) at the share `t` of its height, for a foot of radius `foot`.
fn shell(foot: f32, t: f32) -> f32 {
    // A hyperbola through the foot and the throat, and one through the throat and the mouth.
    let (edge, far) = if t < THROAT_AT {
        (1., THROAT_AT)
    } else {
        (MOUTH, 1. - THROAT_AT)
    };
    let u = (t - THROAT_AT) / far;
    foot * THROAT * (1. + ((edge / THROAT).powi(2) - 1.) * u * u).sqrt()
}

/// The cooling tower at `[x, z]` whose foot is `across` metres wide. `own` is its plant's seed and
/// its number there.
pub(super) fn tower(m: &mut Model, [x, z, across]: [f32; 3], own: (u32, usize), lod: Lod) {
    let (at, foot) = (Vec2::new(x, z), across / 2.);
    let high = PowerPlant::tower_height_m(across);
    let n = resolution(lod, 48, 28, 12);
    let rings = resolution(lod, 16, 9, 4);
    // The shell hangs over its legs, through which the air comes in.
    let sill = if lod == Lod::Full { 0.07 } else { 0. };
    let y = |t: f32| YARD_M + high * t;
    let profile: Vec<(f32, f32)> = (0..=rings)
        .map(|k| sill + (1. - sill) * k as f32 / rings as f32)
        .map(|t| (shell(foot, t), y(t)))
        .collect();
    lathe_sides(m.round_part(CONCRETE), at, &profile, n, 0.);
    lid(m, at, foot, high, n);
    match lod {
        Lod::Full => legs(m, at, [foot * 1.03, shell(foot, sill) - 0.4], y(sill) + 0.5),
        Lod::Mid => {
            let dark = [(foot * 1.004, YARD_M), (foot * 0.985, y(0.06))];
            lathe_sides(m.round_part(SHELL_INSIDE), at, &dark, n, 0.);
        }
        Lod::Far => {}
    }
    let basin = [
        (foot * 1.06, YARD_M - FOOTING_M),
        (foot * 1.06, YARD_M + 0.8),
    ];
    lathe(m.round_part(CONCRETE_DARK), at, &basin, n, 0.);
    let solid: Vec<(f32, f32)> = [0., 0.3, 0.6, 1.].map(|t| (shell(foot, t), y(t))).to_vec();
    round_colliders(m, at, &solid);
    let first = TAU * unit(own.0, 90 + own.1 as u32);
    for facing in [first, first + FRAC_PI_2 * 2.] {
        let size = 0.62 * foot;
        m.round_logo(at, y(0.72), facing, size, |h| {
            shell(foot, ((h - YARD_M) / high).clamp(0., 1.))
        });
    }
    m.plumes.push(Plume {
        foot: Vec3::new(x, y(0.96), z),
        width_m: 2. * MOUTH * foot,
        height_m: 1.9 * high,
        thick: 1.,
    });
}

/// What is seen down the mouth: the shell's inside, and the dark below.
fn lid(m: &mut Model, at: Vec2, foot: f32, high: f32, n: usize) {
    let (r, top) = (shell(foot, 1.), YARD_M + high);
    let rim = [(r, top), (r - 1., top)];
    lathe_sides(m.part(CONCRETE), at, &rim, n, 0.);
    let inside = [
        (r - 1., top),
        (r - 2.5, top - 0.12 * high),
        (0., top - 0.13 * high),
    ];
    lathe_sides(m.part(SHELL_INSIDE), at, &inside, n, 0.);
}

/// The slanted legs, from the radius `radii[0]` on the ground to `radii[1]` at the height `top`.
fn legs(m: &mut Model, at: Vec2, radii: [f32; 2], top: f32) {
    const PAIRS: usize = 28;
    let point = |r: f32, k: f32, y: f32| {
        let (s, c) = (TAU * k / PAIRS as f32).sin_cos();
        Vec3::new(at.x + r * c, y, at.y + r * s)
    };
    let b = m.part(CONCRETE);
    for k in 0..PAIRS {
        for lean in [-0.5, 0.5] {
            let foot = point(radii[0], k as f32, YARD_M - 1.);
            wire(b, foot, point(radii[1], k as f32 + lean, top), 0.55);
        }
    }
    // The dark between them: what falls inside.
    let inner = [(radii[1] - 3., YARD_M), (radii[1] - 3., top)];
    lathe_sides(m.round_part(SHELL_INSIDE), at, &inner, 24, 0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_narrows_to_its_throat_and_opens_again() {
        let at = |t: f32| shell(50., t);
        assert!((at(0.) - 50.).abs() < 1e-3 && (at(1.) - 31.).abs() < 1e-3);
        assert!((at(THROAT_AT) - 28.5).abs() < 1e-3);
        assert!(at(0.3) > at(0.6) && at(0.9) > at(0.8));
    }
}
