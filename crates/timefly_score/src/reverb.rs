//! The hall: eight delay lines that feed one another (a feedback delay network), their highs
//! dying sooner than their lows, behind a short smear so no echo stands out.

/// How long the hall takes to die away by 60 dB (s).
const T60_S: f32 = 3.4;
/// The walls' distances, as delays (s): no two in a simple ratio.
const LINES_S: [f32; 8] = [
    0.0371, 0.0433, 0.0497, 0.0571, 0.0637, 0.0719, 0.0811, 0.0907,
];
const SMEAR_S: [f32; 4] = [0.0047, 0.0036, 0.0127, 0.0093];
const PREDELAY_S: f32 = 0.022;
/// Above this the hall swallows sound faster (Hz), and below this it hears little (Hz).
const DAMP_HZ: f32 = 3600.0;
const LOW_CUT_HZ: f32 = 140.0;

/// A ring of past samples.
struct Delay {
    past: Vec<f32>,
    at: usize,
}

impl Delay {
    fn new(seconds: f32, rate: f32) -> Delay {
        Delay {
            past: vec![0.0; ((seconds * rate) as usize).max(1)],
            at: 0,
        }
    }

    /// The oldest sample.
    fn read(&self) -> f32 {
        self.past[self.at]
    }

    /// Replaces the oldest sample.
    fn write(&mut self, x: f32) {
        self.past[self.at] = x;
        self.at += 1;
        if self.at == self.past.len() {
            self.at = 0;
        }
    }

    /// An all-pass: every pitch comes out as loud as it went in, spread in time.
    fn smear(&mut self, x: f32) -> f32 {
        const G: f32 = 0.62;
        let old = self.read();
        let inner = x - G * old;
        self.write(inner);
        old + G * inner
    }
}

/// The smoothing factor of a one-pole low-pass at `hz`.
pub fn one_pole(hz: f32, rate: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz / rate).exp()
}

pub struct Hall {
    predelay: [Delay; 2],
    smears: [[Delay; 4]; 2],
    lines: [Delay; 8],
    keep: [f32; 8],
    damped: [f32; 8],
    damp: f32,
    low: [f32; 2],
    low_cut: f32,
}

impl Hall {
    pub fn new(rate: f32) -> Hall {
        let smear = |side: usize| {
            // The two sides differ a little, so the hall is wide.
            SMEAR_S.map(|s| Delay::new(s * [1.0, 1.13][side], rate))
        };
        Hall {
            predelay: [Delay::new(PREDELAY_S, rate), Delay::new(PREDELAY_S, rate)],
            smears: [smear(0), smear(1)],
            lines: LINES_S.map(|s| Delay::new(s, rate)),
            keep: LINES_S.map(|s| 10f32.powf(-3.0 * s / T60_S)),
            damped: [0.0; 8],
            damp: one_pole(DAMP_HZ, rate),
            low: [0.0; 2],
            low_cut: one_pole(LOW_CUT_HZ, rate),
        }
    }

    /// The hall's answer to one stereo sample.
    pub fn hear(&mut self, input: [f32; 2]) -> [f32; 2] {
        let mut sides = [0.0; 2];
        for (side, out) in sides.iter_mut().enumerate() {
            let x = self.predelay[side].read();
            self.predelay[side].write(input[side]);
            self.low[side] += self.low_cut * (x - self.low[side]);
            let mut x = x - self.low[side];
            for smear in &mut self.smears[side] {
                x = smear.smear(x);
            }
            *out = x;
        }
        let mut v = [0.0; 8];
        for (i, x) in v.iter_mut().enumerate() {
            let heard = self.lines[i].read();
            self.damped[i] += self.damp * (heard - self.damped[i]);
            *x = self.damped[i] * self.keep[i];
        }
        let out = [v[0] - v[2] + v[4] - v[6], v[1] - v[3] + v[5] - v[7]];
        // Each line goes on into all the others (a Hadamard matrix, which loses nothing).
        for step in [1, 2, 4] {
            for i in 0..8 {
                if i & step == 0 {
                    let (a, b) = (v[i], v[i + step]);
                    v[i] = a + b;
                    v[i + step] = a - b;
                }
            }
        }
        for (i, line) in self.lines.iter_mut().enumerate() {
            line.write(sides[i % 2] * 0.5 + v[i] * std::f32::consts::FRAC_1_SQRT_2 * 0.5);
        }
        out
    }

    /// Empties the hall.
    pub fn hush(&mut self) {
        let delays = self
            .predelay
            .iter_mut()
            .chain(self.smears.iter_mut().flatten())
            .chain(&mut self.lines);
        for delay in delays {
            delay.past.fill(0.0);
        }
        self.damped = [0.0; 8];
        self.low = [0.0; 2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loudness (RMS) of the hall's answer to a click, over each half second.
    fn click(rate: f32) -> Vec<f32> {
        let mut hall = Hall::new(rate);
        let half = (rate / 2.0) as usize;
        (0..10)
            .map(|chunk| {
                let sum: f32 = (0..half)
                    .map(|i| {
                        let x = if chunk == 0 && i == 0 { 1.0 } else { 0.0 };
                        let [l, r] = hall.hear([x, x]);
                        l * l + r * r
                    })
                    .sum();
                (sum / half as f32).sqrt()
            })
            .collect()
    }

    #[test]
    fn a_click_dies_away_at_the_halls_pace_at_any_rate() {
        for rate in [44_100.0, 48_000.0] {
            let heard = click(rate);
            assert!(heard.windows(2).all(|w| w[1] < w[0]), "{heard:?}");
            // 60 dB in 3.4 s is 35 dB in 2 s; the damped highs go sooner.
            let fall = 20.0 * (heard[1] / heard[5]).log10();
            assert!((33.0..60.0).contains(&fall), "{fall} dB in 2 s at {rate}");
        }
    }

    #[test]
    fn a_hushed_hall_is_silent() {
        let mut hall = Hall::new(44_100.0);
        for _ in 0..5000 {
            hall.hear([0.5, -0.5]);
        }
        hall.hush();
        for _ in 0..10_000 {
            assert_eq!(hall.hear([0.0; 2]), [0.0; 2]);
        }
    }
}
