//! A bird pecking at the ground, as the farm chickens do: the head stands up a while, then dips
//! to the ground for a short bout of quick jabs and comes back up. Each bird's phase sets how
//! long it stands between bouts and when its bouts come, and each bout takes its own number of
//! jabs, so a yard of hens never pecks in step and no bird repeats itself exactly.
use std::f32::consts::PI;

/// How long the head takes to dip from standing to the hover just above the ground (s).
const LOWER_S: f32 = 0.22;
/// How long it takes to come back up after the bout (s).
const RAISE_S: f32 = 0.3;
/// One jab, from the hover to the ground and back (s).
const JAB_S: f32 = 0.3;
/// The most jabs in a bout (the fewest is one).
const MOST_JABS: u32 = 4;
/// How far down the head hovers between jabs, as a share of the way to the ground.
const HOVER: f32 = 0.6;
/// The fewest seconds between the starts of a bird's bouts; the most is this plus
/// [`SPREAD_S`]. The fewest leaves room for the longest bout and a moment standing.
const EVERY_S: f32 = 2.6;
const SPREAD_S: f32 = 3.4;

/// A number in 0..1 that `x` picks, the same each time.
fn hash(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43_758.547).fract().abs()
}

/// Seconds between the starts of the bouts of the bird with `phase`.
pub(crate) fn interval(phase: f32) -> f32 {
    EVERY_S + SPREAD_S * hash(phase)
}

/// Eased 0..1 over `u` in 0..1.
fn ease(u: f32) -> f32 {
    let u = u.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

/// How far the head of the bird with `phase` is down at `clock` (s): 0 standing, 1 with the
/// beak at the ground.
pub(crate) fn peck(clock: f32, phase: f32) -> f32 {
    let period = interval(phase);
    // Offset each bird's first bout by a share of its own period.
    let shifted = clock + period * hash(phase + 0.37);
    let bout = (shifted / period).floor();
    let t = shifted - bout * period;
    // Each bout its own number of jabs (the bout's number kept small so the hash stays sharp).
    let jabs = 1 + (hash(phase + bout.rem_euclid(97.) * 0.618) * MOST_JABS as f32) as u32;
    let jabs = jabs.min(MOST_JABS);
    let pecking = jabs as f32 * JAB_S;
    if t < LOWER_S {
        HOVER * ease(t / LOWER_S)
    } else if t < LOWER_S + pecking {
        // A quick jab down to the ground and back up to the hover.
        let u = ((t - LOWER_S) / JAB_S).fract();
        HOVER + (1. - HOVER) * (u * PI).sin().powf(0.7)
    } else if t < LOWER_S + pecking + RAISE_S {
        HOVER * (1. - ease((t - LOWER_S - pecking) / RAISE_S))
    } else {
        0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bird stands most of the time, dips now and then to jab right down to the ground, and
    /// moves smoothly: no jump from one frame to the next.
    #[test]
    fn birds_peck_now_and_then_and_smoothly() {
        assert!(EVERY_S > LOWER_S + MOST_JABS as f32 * JAB_S + RAISE_S + 0.5);
        for phase in [0., 0.37, 1.9, 4.2, 6.3, 9.99] {
            let period = interval(phase);
            assert!((EVERY_S..=EVERY_S + SPREAD_S).contains(&period), "{period}");
            let dt = 1. / 120.;
            let samples: Vec<f32> = (0..12_000).map(|i| peck(i as f32 * dt, phase)).collect();
            assert!(samples.iter().all(|s| (0. ..=1.).contains(s)));
            let peak = samples.iter().copied().fold(0., f32::max);
            assert!(peak > 0.97, "{phase}: peak {peak}");
            let up = samples.iter().filter(|s| **s < 0.05).count();
            assert!(up * 2 > samples.len(), "{phase}: up {up}");
            let down = samples.iter().filter(|s| **s > 0.5).count();
            assert!(down * 8 > samples.len(), "{phase}: down {down}");
            let jump = samples
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0., f32::max);
            assert!(jump < 0.12, "{phase}: jump {jump}");
        }
    }

    /// Bouts take different numbers of jabs, so a bird doesn't repeat itself.
    #[test]
    fn bouts_differ() {
        let phase = 2.7;
        let period = interval(phase);
        let jabs: std::collections::BTreeSet<usize> = (0..12)
            .map(|bout| {
                let dt = 1. / 240.;
                let start = bout as f32 * period - period * hash(phase + 0.37);
                let s: Vec<f32> = (0..(period / dt) as usize)
                    .map(|i| peck(start + i as f32 * dt, phase))
                    .collect();
                // Count the times the beak reaches the ground.
                s.windows(3)
                    .filter(|w| w[1] > 0.97 && w[1] >= w[0] && w[1] > w[2])
                    .count()
            })
            .collect();
        assert!(jabs.len() >= 3, "{jabs:?}");
        assert!(jabs.iter().all(|j| (1..=MOST_JABS as usize).contains(j)));
    }

    /// Two hens in a yard are seldom down together.
    #[test]
    fn hens_peck_out_of_step() {
        let together = (0..3000)
            .filter(|i| {
                let t = *i as f32 * 0.02;
                peck(t, 0.5) > 0.5 && peck(t, 2.1) > 0.5
            })
            .count();
        assert!(together < 600, "down together {together} times");
        assert_ne!(interval(0.5), interval(2.1));
    }
}
