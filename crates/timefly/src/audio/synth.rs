//! Sounds made in code (sound plan D1): short struck sounds built from a few decaying partials
//! and a filtered noise transient. Each is a pure function of its kind and variant, so the same
//! build always makes the same samples, and a test can check them.

/// The rate every synthesised sound is made at (Hz).
pub const SAMPLE_RATE: u32 = 44_100;

/// What the fly struck (mirrors `fly_camera::BumpSurface`, which the shell maps onto this).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strike {
    /// A soft tock: bark over a trunk's hollow body.
    Wood,
    /// A bright click: stone, a boulder or a cliff.
    Rock,
    /// A dull knock: a masonry or concrete wall.
    Wall,
}

impl Strike {
    pub const ALL: [Strike; 3] = [Strike::Wood, Strike::Rock, Strike::Wall];
}

/// Variants per strike, so repeated bumps don't sound mechanical.
pub const VARIANTS: u32 = 4;

/// One decaying partial: frequency (Hz), amplitude and decay time constant (s).
struct Partial {
    hz: f32,
    amp: f32,
    tau_s: f32,
}

/// The partials and the noise transient of each strike: `(partials, noise amplitude, noise
/// decay (s), noise low-pass cut-off (Hz))`.
fn recipe(strike: Strike) -> (Vec<Partial>, f32, f32, f32) {
    let p = |hz, amp, tau_s| Partial { hz, amp, tau_s };
    match strike {
        // A hollow wooden body: a low mode with two inharmonic overtones that die quickly.
        Strike::Wood => (
            vec![
                p(460.0, 0.9, 0.045),
                p(1_090.0, 0.35, 0.022),
                p(1_870.0, 0.15, 0.012),
            ],
            0.35,
            0.004,
            3_500.0,
        ),
        // Stone rings high and briefly; most of the sound is the click of the contact.
        Strike::Rock => (
            vec![
                p(2_150.0, 0.45, 0.018),
                p(3_420.0, 0.3, 0.011),
                p(5_100.0, 0.18, 0.007),
            ],
            0.8,
            0.003,
            9_000.0,
        ),
        // A wall is heavy and damped: a low thud with a little mid knock.
        Strike::Wall => (
            vec![
                p(170.0, 0.9, 0.06),
                p(410.0, 0.4, 0.03),
                p(980.0, 0.12, 0.012),
            ],
            0.45,
            0.006,
            1_800.0,
        ),
    }
}

/// A small deterministic generator (xorshift32): the same seed makes the same noise.
struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// Uniform in [-1, 1).
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

/// The samples of one strike (mono, [`SAMPLE_RATE`], peak normalised to 0.9).
///
/// The variant detunes every partial by up to ±7% and reseeds the noise.
pub fn strike(strike: Strike, variant: u32) -> Vec<f32> {
    let (partials, noise_amp, noise_tau_s, cutoff_hz) = recipe(strike);
    let mut noise = Noise::new(variant.wrapping_add(17 * strike as u32 + 1));
    let detune = 1.0 + 0.07 * noise.next();
    let longest = partials.iter().map(|p| p.tau_s).fold(noise_tau_s, f32::max);
    // Until the slowest part has fallen by about 60 dB.
    let len = (longest * 7.0 * SAMPLE_RATE as f32) as usize;
    let dt = 1.0 / SAMPLE_RATE as f32;
    // One-pole low-pass for the transient.
    let alpha = 1.0 - (-std::f32::consts::TAU * cutoff_hz * dt).exp();
    let mut lp = 0.0;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 * dt;
        let mut s = 0.0;
        for p in &partials {
            s += p.amp * (std::f32::consts::TAU * p.hz * detune * t).sin() * (-t / p.tau_s).exp();
        }
        lp += alpha * (noise.next() - lp);
        s += noise_amp * lp * (-t / noise_tau_s).exp();
        // A 1 ms attack, so the first sample does not click.
        s *= (t / 0.001).min(1.0);
        out.push(s);
    }
    normalise(&mut out, 0.9);
    out
}

/// Scales `samples` so the loudest is `peak` (silence stays silent).
pub fn normalise(samples: &mut [f32], peak: f32) {
    let max = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if max > 0.0 {
        let k = peak / max;
        samples.iter_mut().for_each(|s| *s *= k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strikes_are_short_finite_and_normalised() {
        for kind in Strike::ALL {
            for v in 0..VARIANTS {
                let s = strike(kind, v);
                assert!(
                    !s.is_empty() && s.len() < SAMPLE_RATE as usize / 2,
                    "{kind:?} {v}"
                );
                assert!(s.iter().all(|x| x.is_finite()));
                let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                assert!((peak - 0.9).abs() < 1e-4, "{kind:?} {v}: {peak}");
                // Starts and ends quietly: no click at either end.
                assert!(
                    s[0].abs() < 0.05 && s[s.len() - 1].abs() < 0.01,
                    "{kind:?} {v}"
                );
            }
        }
    }

    #[test]
    fn the_same_variant_is_the_same_sound_and_variants_differ() {
        assert_eq!(strike(Strike::Wood, 2), strike(Strike::Wood, 2));
        assert_ne!(strike(Strike::Wood, 1), strike(Strike::Wood, 2));
        assert_ne!(strike(Strike::Wood, 1), strike(Strike::Rock, 1));
    }

    /// Wood sounds lower than rock: more of its energy sits below 1 kHz (zero crossings as a
    /// rough pitch).
    #[test]
    fn rock_is_brighter_than_wood_and_wall_is_the_lowest() {
        let crossings = |s: &[f32]| {
            let n = s.len().min(SAMPLE_RATE as usize / 50);
            s[..n]
                .windows(2)
                .filter(|w| w[0].signum() != w[1].signum())
                .count()
        };
        let (wood, rock, wall) = (
            crossings(&strike(Strike::Wood, 0)),
            crossings(&strike(Strike::Rock, 0)),
            crossings(&strike(Strike::Wall, 0)),
        );
        assert!(
            rock > wood && wood > wall,
            "rock {rock}, wood {wood}, wall {wall}"
        );
    }
}
