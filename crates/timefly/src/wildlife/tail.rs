//! A grazer's tail swish, shared by the wild grazers and the farm stock: the tail hangs almost
//! still, then every few seconds flicks side to side for about a second to brush off the flies.
//! Each animal's phase sets both when its flicks come and how far apart they are, so a herd or
//! a pen never swishes in step.
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// How long one swish lasts (s).
const SWISH_S: f32 = 1.4;
/// Side-to-side beats in one swish.
const BEATS: f32 = 2.;
/// The fewest seconds between the starts of an animal's swishes; the most is this plus
/// [`SPREAD_S`].
const EVERY_S: f32 = 3.5;
const SPREAD_S: f32 = 6.;
/// The slow sway between swishes (radians), so a tail is never quite dead still.
const IDLE_RAD: f32 = 0.05;
/// How far the tail lifts out behind at the height of a swish, as a share of its swing.
const LIFT: f32 = 0.3;
/// A horse's or a cow's swing at the height of a swish (radians).
pub(crate) const SWISH_RAD: f32 = 0.55;

/// A number in 0..1 that `x` picks, the same each time.
fn hash(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43_758.547).fract().abs()
}

/// Seconds between the starts of the swishes of the animal with `phase`.
pub(crate) fn interval(phase: f32) -> f32 {
    EVERY_S + SPREAD_S * hash(phase)
}

/// The tail's turn about its root at `clock` (s) for the animal with `phase`, peaking at
/// `amplitude` radians. Models face +X with the tail hanging down from the rump, so the swing
/// is about +X (the tip sweeps across the hind legs) and the lift about +Z (the tip rises out
/// behind).
pub(crate) fn swish(clock: f32, phase: f32, amplitude: f32) -> Quat {
    let period = interval(phase);
    // Offset each animal's first swish by a share of its own period.
    let t = (clock + period * hash(phase + 0.37)).rem_euclid(period);
    let idle = IDLE_RAD * (clock * 0.9 + phase * 3.).sin();
    let (side, lift) = if t < SWISH_S {
        let u = t / SWISH_S;
        let envelope = (u * PI).sin();
        (
            amplitude * envelope * (u * BEATS * TAU).sin(),
            LIFT * amplitude * envelope,
        )
    } else {
        (0., 0.)
    };
    Quat::from_rotation_x(side + idle) * Quat::from_rotation_z(-lift)
}

/// `turn` about `root`, as the shift it adds to a part at the origin (model metres).
pub(crate) fn shift(root: Vec3, turn: Quat) -> Vec3 {
    root - turn * root
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swing(turn: Quat) -> f32 {
        // The hanging tip's sideways sweep (m per m of tail).
        (turn * Vec3::NEG_Y).z.abs()
    }

    /// A tail hangs nearly still most of the time and swishes now and then, out to about the
    /// amplitude, and two animals don't swish together.
    #[test]
    fn tails_swish_now_and_then_and_out_of_step() {
        for phase in [0., 0.37, 1.9, 4.2, 6.3] {
            let period = interval(phase);
            assert!((EVERY_S..=EVERY_S + SPREAD_S).contains(&period), "{period}");
            let samples: Vec<f32> = (0..2000)
                .map(|i| swing(swish(i as f32 * 0.02, phase, SWISH_RAD)))
                .collect();
            let peak = samples.iter().copied().fold(0., f32::max);
            assert!(peak > 0.4 && peak < 0.62, "{phase}: peak {peak}");
            let quiet = samples.iter().filter(|s| **s < 0.08).count();
            assert!(quiet * 2 > samples.len(), "{phase}: quiet {quiet}");
            // The tip only ever rises out behind (−X), never forward into the legs.
            assert!(
                (0..2000)
                    .all(|i| (swish(i as f32 * 0.02, phase, SWISH_RAD) * Vec3::NEG_Y).x <= 1e-4)
            );
        }
        let apart = (0..500)
            .filter(|i| {
                let t = *i as f32 * 0.04;
                (swing(swish(t, 0.5, SWISH_RAD)) > 0.2) && (swing(swish(t, 2.1, SWISH_RAD)) > 0.2)
            })
            .count();
        assert!(apart < 50, "swished together {apart} times");
        assert_ne!(interval(0.5), interval(2.1));
    }

    #[test]
    fn the_root_stays_put() {
        let root = Vec3::new(-0.96, 1.16, 0.);
        let turn = swish(0.7, 0.3, SWISH_RAD);
        assert!((shift(root, turn) + turn * root - root).length() < 1e-6);
    }
}
