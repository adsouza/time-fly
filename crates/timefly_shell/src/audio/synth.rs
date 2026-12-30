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
pub(super) struct Noise(u32);

impl Noise {
    pub(super) fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// Uniform in [-1, 1).
    pub(super) fn next(&mut self) -> f32 {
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

/// A moment of the game's own that has a sound (sound plan PR 6): light and short (D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    /// Diving into a region: a falling rush of air.
    Dive,
    /// Climbing out to the globe: a rising rush.
    Climb,
    /// The time slider passing a stop: a soft tick.
    Tick,
    /// A bug shot: a camera's shutter.
    Shutter,
    /// The game starting: a gust of wind, then a dragonfly's buzz that darts away (Tony,
    /// 2026-12-14). Once per launch; on the web it waits for the first click.
    Launch,
    /// The dragonfly going under the water: a small plunge and the bubbles it takes down.
    Plunge,
    /// The nymph coming up: water falling away, and drips.
    Emerge,
    /// One kick of the swimming nymph's legs: a soft swish.
    Stroke,
}

impl Gesture {
    pub const ALL: [Gesture; 8] = [
        Gesture::Dive,
        Gesture::Climb,
        Gesture::Tick,
        Gesture::Shutter,
        Gesture::Launch,
        Gesture::Plunge,
        Gesture::Emerge,
        Gesture::Stroke,
    ];
}

/// A state-variable band-pass filter, retuned every sample (for sweeps).
struct BandPass {
    low: f32,
    band: f32,
}

impl BandPass {
    fn step(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        let f = 2.0
            * (std::f32::consts::PI * hz.min(SAMPLE_RATE as f32 / 6.0) / SAMPLE_RATE as f32).sin();
        let high = x - self.low - self.band / q;
        self.band += f * high;
        self.low += f * self.band;
        self.band
    }
}

/// A smooth bump from 0 to 1 and back over `0..=1`, peaking at `peak`.
fn swell(u: f32, peak: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    let x = if u < peak {
        u / peak
    } else {
        1.0 - (u - peak) / (1.0 - peak)
    };
    (std::f32::consts::FRAC_PI_2 * x).sin().powi(2)
}

/// Air rushing through a band whose centre glides from `from_hz` to `to_hz` (exponentially)
/// over `len_s`, swelling to its loudest at `peak` of the way.
pub(super) fn rush(len_s: f32, from_hz: f32, to_hz: f32, peak: f32, seed: u32) -> Vec<f32> {
    let n = (len_s * SAMPLE_RATE as f32) as usize;
    let mut noise = Noise::new(seed);
    let mut bp = BandPass {
        low: 0.0,
        band: 0.0,
    };
    (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let hz = from_hz * (to_hz / from_hz).powf(u);
            bp.step(noise.next(), hz, 1.6) * swell(u, peak)
        })
        .collect()
}

/// A click: a short ring at `hz` over a breath of noise.
fn click(hz: f32, tau_s: f32, seed: u32) -> Vec<f32> {
    let n = (tau_s * 8.0 * SAMPLE_RATE as f32) as usize;
    let mut noise = Noise::new(seed);
    let dt = 1.0 / SAMPLE_RATE as f32;
    (0..n)
        .map(|i| {
            let t = i as f32 * dt;
            let ring = (std::f32::consts::TAU * hz * t).sin() + 0.4 * noise.next();
            ring * (-t / tau_s).exp() * (t / 0.0005).min(1.0)
        })
        .collect()
}

/// Adds `part` into `out` from `at_s`, growing `out` as needed.
pub(super) fn mix_in(out: &mut Vec<f32>, part: &[f32], at_s: f32, gain: f32) {
    let start = (at_s * SAMPLE_RATE as f32) as usize;
    if out.len() < start + part.len() {
        out.resize(start + part.len(), 0.0);
    }
    for (o, p) in out[start..].iter_mut().zip(part) {
        *o += gain * p;
    }
}

/// A dragonfly's buzz: wings beating ~38 times a second over a reedy tone, darting away (its
/// pitch falling as it leaves, Doppler-like) and fading fast: down 29 dB a second, so it is
/// all but gone within one.
fn dragonfly(len_s: f32, seed: u32) -> Vec<f32> {
    let n = (len_s * SAMPLE_RATE as f32) as usize;
    let mut noise = Noise::new(seed);
    let dt = 1.0 / SAMPLE_RATE as f32;
    let (mut phase, mut wing) = (0.0f32, 0.0f32);
    let mut lp = 0.0;
    (0..n)
        .map(|i| {
            let t = i as f32 * dt;
            let u = t / len_s;
            let pitch = 1.0 - 0.25 * u;
            phase = (phase + 210.0 * pitch * dt).fract();
            wing = (wing + 38.0 * pitch * dt).fract();
            // A reedy tone: a soft-clipped saw.
            let tone = (3.0 * (2.0 * phase - 1.0)).tanh();
            // Each wingbeat a puff.
            let beat = (std::f32::consts::PI * wing).sin().powi(4);
            lp += 0.15 * (noise.next() - lp);
            let attack = (t / 0.05).min(1.0);
            let fade = (-t / 0.3).exp();
            (0.6 * tone + 0.8 * lp) * (0.25 + 0.75 * beat) * attack * fade
        })
        .collect()
}

/// A bubble: a round blip at `hz` that rises as it shrinks away.
fn bubble(hz: f32, tau_s: f32) -> Vec<f32> {
    let n = (tau_s * 7.0 * SAMPLE_RATE as f32) as usize;
    let dt = 1.0 / SAMPLE_RATE as f32;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 * dt;
            phase = (phase + hz * (1.0 + 0.12 * t / tau_s) * dt).fract();
            (std::f32::consts::TAU * phase).sin() * (-t / tau_s).exp() * (t / 0.002).min(1.0)
        })
        .collect()
}

/// `count` bubbles between `from_s` and `to_s`, crowded toward the start, each `hz` or up to
/// twice that: `(when (s), its samples, its level)`.
pub(super) fn bubbles(
    count: u32,
    from_s: f32,
    to_s: f32,
    hz: f32,
    seed: u32,
) -> Vec<(f32, Vec<f32>, f32)> {
    let mut noise = Noise::new(seed);
    let mut share = move || 0.5 + 0.5 * noise.next();
    (0..count)
        .map(|_| {
            let at = from_s + (to_s - from_s) * share().powi(2);
            let pitch = hz * (1.0 + share());
            // Bigger bubbles sound lower and longer.
            (at, bubble(pitch, 9.0 / pitch), 0.3 + 0.7 * share())
        })
        .collect()
}

/// How long the underwater bed runs before it repeats (s).
const UNDERWATER_S: f32 = 11.0;

/// What is heard under the water all the while (mono, [`SAMPLE_RATE`], peak normalised to 0.9): a
/// deep, slowly swelling hush and now and then a few bubbles. It loops: its end runs on into its
/// start.
pub fn underwater_bed() -> Vec<f32> {
    let n = (UNDERWATER_S * SAMPLE_RATE as f32) as usize;
    let join = SAMPLE_RATE as usize;
    let mut noise = Noise::new(211);
    let (mut a, mut b) = (0.0f32, 0.0f32);
    // Two one-pole low-passes, at 160 Hz.
    let alpha = 1.0 - (-std::f32::consts::TAU * 160.0 / SAMPLE_RATE as f32).exp();
    let mut hush: Vec<f32> = (0..n + join)
        .map(|i| {
            a += alpha * (noise.next() - a);
            b += alpha * (a - b);
            // Whole swells in the loop, so they join up too.
            let turn = std::f32::consts::TAU * i as f32 / n as f32;
            b * (1.0 + 0.30 * (2.0 * turn).sin() + 0.18 * (5.0 * turn + 1.0).sin())
        })
        .collect();
    // The second past the end fades out over the start.
    let past = hush.split_off(n);
    for (i, (s, p)) in hush.iter_mut().zip(past).enumerate() {
        let t = std::f32::consts::FRAC_PI_2 * i as f32 / join as f32;
        *s = *s * t.sin() + p * t.cos();
    }
    normalise(&mut hush, 0.6);
    for (k, from_s) in [1.3f32, 4.6, 5.9, 9.4].into_iter().enumerate() {
        let few = bubbles(
            3 + k as u32 % 3,
            from_s,
            from_s + 0.7,
            420.0,
            220 + k as u32,
        );
        for (at_s, blip, level) in few {
            let start = (at_s * SAMPLE_RATE as f32) as usize;
            for (i, s) in blip.iter().enumerate() {
                hush[(start + i) % n] += 0.10 * level * s;
            }
        }
    }
    normalise(&mut hush, 0.9);
    hush
}

/// The samples of a gesture (mono, [`SAMPLE_RATE`], peak normalised to 0.9).
pub fn gesture(g: Gesture) -> Vec<f32> {
    let mut out = match g {
        Gesture::Dive => rush(1.6, 2600.0, 280.0, 0.3, 101),
        Gesture::Climb => rush(1.6, 280.0, 2600.0, 0.7, 102),
        Gesture::Tick => click(3300.0, 0.003, 103),
        Gesture::Shutter => {
            let mut out = click(2400.0, 0.004, 104);
            mix_in(&mut out, &click(1100.0, 0.009, 105), 0.07, 0.8);
            out
        }
        Gesture::Launch => {
            let mut out = rush(1.3, 350.0, 900.0, 0.45, 106);
            mix_in(&mut out, &rush(1.1, 1400.0, 500.0, 0.3, 107), 0.25, 0.6);
            mix_in(&mut out, &dragonfly(1.4, 108), 0.95, 0.55);
            out
        }
        Gesture::Plunge => {
            let mut out = rush(0.7, 2200.0, 260.0, 0.12, 109);
            for (at_s, blip, level) in bubbles(16, 0.12, 1.3, 330.0, 110) {
                mix_in(&mut out, &blip, at_s, 0.35 * level);
            }
            out
        }
        Gesture::Emerge => {
            let mut out = rush(0.8, 320.0, 1900.0, 0.45, 111);
            for (at_s, drip, level) in bubbles(7, 0.45, 1.5, 1100.0, 112) {
                mix_in(&mut out, &drip, at_s, 0.3 * level);
            }
            out
        }
        Gesture::Stroke => rush(0.55, 520.0, 240.0, 0.25, 113),
    };
    // Fade the last 10 ms, so nothing ends on a click.
    let tail = (SAMPLE_RATE as usize / 100).min(out.len());
    let len = out.len();
    for (k, s) in out[len - tail..].iter_mut().enumerate() {
        *s *= 1.0 - k as f32 / tail as f32;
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
    fn gestures_are_finite_normalised_and_end_quietly() {
        for g in Gesture::ALL {
            let s = gesture(g);
            assert!(s.iter().all(|x| x.is_finite()), "{g:?}");
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((peak - 0.9).abs() < 1e-4, "{g:?}: {peak}");
            assert!(s[0].abs() < 0.05 && s[s.len() - 1].abs() < 1e-3, "{g:?}");
        }
        let seconds = |g| gesture(g).len() as f32 / SAMPLE_RATE as f32;
        assert!(seconds(Gesture::Tick) < 0.05, "a tick is a tick");
        assert!(seconds(Gesture::Shutter) < 0.25);
        assert!((2.0..3.0).contains(&seconds(Gesture::Launch)));
    }

    #[test]
    fn the_underwater_bed_is_low_and_joins_up() {
        let s = underwater_bed();
        assert_eq!(s.len(), (UNDERWATER_S * SAMPLE_RATE as f32) as usize);
        assert!(s.iter().all(|x| x.is_finite()));
        // Across the join it steps no more than anywhere else.
        let step = |a: f32, b: f32| (a - b).abs();
        let most = s.windows(2).map(|w| step(w[0], w[1])).fold(0.0, f32::max);
        assert!(step(s[0], s[s.len() - 1]) <= most);
        // As loud over the join as before it, and never silent.
        let loud =
            |part: &[f32]| (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt();
        let quietest = s
            .chunks(SAMPLE_RATE as usize / 2)
            .map(loud)
            .fold(1.0, f32::min);
        assert!(quietest > 0.05, "{quietest}");
        // Far lower than the plunge.
        let crossings = |s: &[f32]| {
            let turns = s
                .windows(2)
                .filter(|w| w[0].signum() != w[1].signum())
                .count();
            turns as f32 / s.len() as f32
        };
        assert!(crossings(&s) < 0.5 * crossings(&gesture(Gesture::Plunge)));
    }

    /// The dive's rush falls and the climb's rises: brighter at the start of a dive than at
    /// its end, and the other way round for a climb (zero crossings as a rough pitch).
    #[test]
    fn dives_fall_and_climbs_rise() {
        let crossings = |s: &[f32]| {
            s.windows(2)
                .filter(|w| w[0].signum() != w[1].signum())
                .count()
        };
        let halves = |g| {
            let s = gesture(g);
            let (a, b) = s.split_at(s.len() / 2);
            (crossings(a), crossings(b))
        };
        let (dive_start, dive_end) = halves(Gesture::Dive);
        let (climb_start, climb_end) = halves(Gesture::Climb);
        assert!(dive_start * 2 > dive_end * 3, "{dive_start} {dive_end}");
        assert!(climb_end * 2 > climb_start * 3, "{climb_start} {climb_end}");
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
