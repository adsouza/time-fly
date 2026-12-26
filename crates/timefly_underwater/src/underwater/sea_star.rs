//! A sea star: five blunt arms flat on the bed, set with pale knobs.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_geom::Builder;

use super::animal_models::{Model, painted, smooth};

/// How many colourings it comes in.
pub(super) const COATS: usize = 5;

const ARMS: f32 = 5.0;

/// How far its edge reaches at `round` (radians), as a share of an arm: rounded tips and notches.
fn edge(round: f32) -> f32 {
    // How far from the line of the nearest arm (radians).
    let across = PI / ARMS * between(round);
    // An arm is a blunt wedge about its line; the disc fills the notches.
    let wedge = 0.33 / (across.sin() + 0.33 * across.cos());
    // Its tip is round.
    let round = (1.0 - (across / 0.21).powi(2)).max(0.0).sqrt();
    let tip = 0.80 + 0.20 * round;
    wedge.min(tip).max(0.36)
}

/// How far `round` (radians) is from the line of an arm, 0, toward the notch between two, 1.
fn between(round: f32) -> f32 {
    2.0 * ((round * ARMS / TAU + 0.5).rem_euclid(1.0) - 0.5).abs()
}

/// The skin, the knobs, and the tips of its arms.
fn coat_of(coat: usize) -> [Vec3; 3] {
    let c = |r, g, b| Vec3::new(r, g, b);
    match coat % COATS {
        // The common one of the North Atlantic, the ochre star's purple, a red one, a cushion of
        // sand, and a blue one.
        0 => [
            c(0.64, 0.25, 0.05),
            c(0.82, 0.58, 0.32),
            c(0.72, 0.38, 0.12),
        ],
        1 => [
            c(0.27, 0.07, 0.25),
            c(0.66, 0.50, 0.60),
            c(0.36, 0.13, 0.30),
        ],
        2 => [
            c(0.55, 0.05, 0.04),
            c(0.76, 0.34, 0.20),
            c(0.40, 0.03, 0.04),
        ],
        3 => [
            c(0.55, 0.42, 0.24),
            c(0.30, 0.17, 0.09),
            c(0.62, 0.51, 0.34),
        ],
        _ => [
            c(0.04, 0.16, 0.50),
            c(0.24, 0.42, 0.68),
            c(0.05, 0.12, 0.38),
        ],
    }
}

/// The model `long` m from tip to tip.
pub(super) fn sea_star(coat: usize, long: f32) -> Model {
    let [skin, knob, tip] = coat_of(coat);
    // Tip to tip is 1.9 arms.
    let arm = long / 1.9;
    let (rows, sides) = (16, 80);
    let mut top = Builder::default();
    // Out from the middle over the top, and in again a little under the edge.
    top.sheet(rows, sides, |around, k| {
        let round = TAU * around;
        let reach = edge(round);
        let (s, c) = round.sin_cos();
        let out = (k / 0.92).min(1.0);
        let under = ((k - 0.92) / 0.08).max(0.0);
        // The ridge along each arm: higher on its line than at its sides.
        let off = between(round);
        let r = reach * out;
        let ridge = (1.0 - (off * 0.9).powi(2) * smooth(0.12, 0.5, r)).max(0.0);
        let high = 0.17 * (1.0 - out.powi(4)).max(0.0).sqrt() * (1.0 - 0.55 * r) * ridge.max(0.25);
        // Its tips curl up a little.
        let curl = 0.05 * smooth(0.75, 1.0, r);
        let bumps = 0.012 * ((26.0 * r).sin() * (9.0 * off + 1.0).cos()).max(0.0) * (1.0 - out);
        let r = r * (1.0 - 0.12 * under);
        Vec3::new(r * c, high + bumps + curl + 0.02 * (1.0 - under), r * s) * arm
    });
    let mesh = painted(&top, |p, n| {
        let q = p / arm;
        let r = q.xz().length();
        let round = q.z.atan2(q.x);
        let off = between(round);
        // Rows of knobs along the arms, a pale line down each, and a dot off the middle.
        let rows = (21.0 * r).sin() * (11.0 * off * r.max(0.3)).cos() * smooth(0.05, 0.2, r);
        let line = smooth(0.10, 0.03, off * r)
            * smooth(0.12, 0.25, r)
            * smooth(0.2, 0.9, (30.0 * r).sin());
        let dots = smooth(0.45, 0.85, rows).max(line);
        let plate = smooth(0.05, 0.03, q.xz().distance(Vec2::new(-0.12, 0.05)));
        let own = skin.lerp(tip, smooth(0.45, 1.0, r));
        own.lerp(knob, (0.75 * dots).max(0.9 * plate)) * (0.72 + 0.28 * n.y.max(0.0))
    });
    Model {
        body: mesh,
        limbs: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_five_arms() {
        let steps = 720;
        let at = |k: i32| edge(TAU * k as f32 / steps as f32);
        let tips = (0..steps)
            .filter(|k| at(*k) > at(k - 1) && at(*k) >= at(k + 1))
            .count();
        assert_eq!(tips, 5);
        assert!((at(0) - 1.0).abs() < 1e-3);
        // Deep notches between them.
        assert!(at(steps / 10) < 0.45, "{}", at(steps / 10));
    }
}
