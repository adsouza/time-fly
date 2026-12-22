//! The orchestra: MIDI events in, stereo sound out.
//!
//! Work is done in blocks of [`BLOCK`] samples: a note starts at the block its time falls in
//! (within a millisecond or two), and loudness and tone move in a straight line across each.
use std::sync::Arc;

use crate::bank::{Bank, ORCHESTRA, Playing};
use crate::reverb::{Hall, one_pole};
use crate::score::{Action, CHANNELS};

/// Samples worked out at a time.
pub const BLOCK: usize = 64;
/// Notes sounding at once, ringing ones included; past this the faintest gives way.
pub const VOICES: usize = 72;
/// A section's second seat starts this far into the recording (s) and this far off (cents).
const SEAT_LATE_S: f64 = 0.11;
const SEAT_CENTS: f64 = 4.0;
/// How far a controller's change moves in a block (a smoothing over some 30 ms).
const GLIDE: f32 = 0.05;
/// The whole orchestra's level, which leaves the fullest bars just under the limiter.
const MASTER: f32 = 1.2;
/// Softer than this (−80 dB) a note is over.
const INAUDIBLE: f32 = 1e-4;

/// One MIDI channel: an instrument in its seat.
#[derive(Clone, Copy)]
struct Channel {
    instrument: Option<usize>,
    volume: f32,
    expression: f32,
    pan: f32,
    hall: f32,
    pedal: bool,
    /// The loudness it plays at now, gliding to what its controllers ask.
    now: f32,
    /// How far its notes are asked to bend and are bent (cents).
    bend: f32,
    bent: f32,
}

impl Channel {
    const NEW: Channel = Channel {
        instrument: None,
        volume: 100.0 / 127.0,
        expression: 1.0,
        pan: 0.5,
        hall: 40.0 / 127.0,
        pedal: false,
        now: -1.0,
        bend: 0.0,
        bent: 0.0,
    };

    fn asked(&self) -> f32 {
        (self.volume * self.expression).powi(2)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// Not sounding.
    Idle,
    /// Held down (or ringing on its own).
    Held,
    /// Let go, but the pedal holds it.
    Pedalled,
    /// Dying away.
    Released,
}

#[derive(Clone, Copy)]
struct Voice {
    stage: Stage,
    channel: usize,
    key: u8,
    instrument: usize,
    zone: usize,
    /// Its place in the recording for each seat, and how fast each moves through it.
    at: [f64; 2],
    step: [f64; 2],
    /// Each seat's share of the left and right.
    seats: [[f32; 2]; 2],
    velocity: f32,
    gain: f32,
    envelope: f32,
    /// Its loudness at the end of the last block.
    last: f32,
    /// The two low-pass stages, a side each.
    tone: [[f32; 2]; 2],
}

impl Voice {
    const IDLE: Voice = Voice {
        stage: Stage::Idle,
        channel: 0,
        key: 0,
        instrument: 0,
        zone: 0,
        at: [0.0; 2],
        step: [0.0; 2],
        seats: [[0.0; 2]; 2],
        velocity: 0.0,
        gain: 0.0,
        envelope: 0.0,
        last: 0.0,
        tone: [[0.0; 2]; 2],
    };
}

/// The sample at `at`, on a smooth curve through its neighbours (Catmull–Rom). A held note's
/// recording goes round `around`; any other ends in silence.
fn sample(samples: &[i16], around: Option<(usize, usize)>, at: f64) -> f32 {
    let i = at as usize;
    let t = (at - i as f64) as f32;
    let get = |i: usize| {
        let i = match around {
            Some((first, end)) if i >= end => first + (i - end) % (end - first),
            _ => i,
        };
        samples.get(i).map_or(0.0, |&s| f32::from(s) / 32768.0)
    };
    let before = match (i, around) {
        (0, _) => 0.0,
        // Just after going round, the sample before the loop's first is the one before its end,
        // which the loop's cross-fade made the same.
        _ => get(i - 1),
    };
    let (a, b, c) = (get(i), get(i + 1), get(i + 2));
    a + 0.5
        * t
        * (b - before
            + t * (2.0 * before - 5.0 * a + 4.0 * b - c + t * (3.0 * (a - b) + c - before)))
}

pub struct Synth {
    bank: Arc<Bank>,
    rate: f32,
    channels: [Channel; CHANNELS],
    voices: [Voice; VOICES],
    hall: Hall,
    /// Endings still to come for notes that a new one at their key has already ended, by channel
    /// and key: a line may touch a key again just before letting it go.
    owed: [[u8; 128]; CHANNELS],
}

impl Synth {
    pub fn new(bank: Arc<Bank>, rate: u32) -> Synth {
        let rate = rate.max(8000) as f32;
        Synth {
            bank,
            rate,
            channels: [Channel::NEW; CHANNELS],
            voices: [Voice::IDLE; VOICES],
            hall: Hall::new(rate),
            owed: [[0; 128]; CHANNELS],
        }
    }

    pub fn rate(&self) -> f32 {
        self.rate
    }

    /// Silence at once: every note stops, the hall empties and the channels start afresh.
    pub fn reset(&mut self) {
        self.channels = [Channel::NEW; CHANNELS];
        self.voices = [Voice::IDLE; VOICES];
        self.owed = [[0; 128]; CHANNELS];
        self.hall.hush();
    }

    /// How many notes are sounding.
    pub fn sounding(&self) -> usize {
        self.voices
            .iter()
            .filter(|v| v.stage != Stage::Idle)
            .count()
    }

    pub fn act(&mut self, channel: u8, action: Action) {
        let index = usize::from(channel) % CHANNELS;
        let c = &mut self.channels[index];
        match action {
            Action::Program(program) => c.instrument = Bank::of_program(program),
            Action::Control { number, value } => {
                let level = f32::from(value) / 127.0;
                match number {
                    7 => c.volume = level,
                    10 => c.pan = level,
                    11 => c.expression = level,
                    64 => {
                        c.pedal = value >= 64;
                        if !c.pedal {
                            self.let_go(index, Stage::Pedalled, None);
                        }
                    }
                    91 => c.hall = level,
                    _ => {}
                }
            }
            Action::Bend(cents) => c.bend = f32::from(cents),
            Action::Off { key } => {
                let owed = &mut self.owed[index][usize::from(key & 127)];
                if *owed > 0 {
                    *owed -= 1;
                } else {
                    self.let_go(index, Stage::Held, Some(key));
                }
            }
            Action::On { key, velocity } => self.start(index, key, velocity),
        }
    }

    /// Ends the channel's notes at `stage` (`key`'s only, if given), or leaves them to the pedal.
    fn let_go(&mut self, channel: usize, stage: Stage, key: Option<u8>) {
        let pedal = self.channels[channel].pedal;
        for v in &mut self.voices {
            if v.stage == stage
                && v.channel == channel
                && key.is_none_or(|k| k == v.key)
                && !ORCHESTRA[v.instrument].rings
            {
                v.stage = if pedal {
                    Stage::Pedalled
                } else {
                    Stage::Released
                };
            }
        }
    }

    fn start(&mut self, channel: usize, key: u8, velocity: u8) {
        let c = self.channels[channel];
        let Some(instrument) = c.instrument else {
            return;
        };
        let Some(zone) = self
            .bank
            .instruments
            .get(instrument)
            .and_then(|i| i.zone_for(key))
        else {
            return;
        };
        let playing = &ORCHESTRA[instrument];
        let (z, recording) = &self.bank.instruments[instrument].zones[zone];
        // The same string struck again stops its old ring.
        for v in &mut self.voices {
            if v.stage != Stage::Idle && v.channel == channel && v.key == key {
                if v.stage == Stage::Held && !playing.rings {
                    let owed = &mut self.owed[channel][usize::from(key & 127)];
                    *owed = owed.saturating_add(1);
                }
                v.stage = Stage::Released;
            }
        }
        let slot = (0..VOICES)
            .min_by(|&a, &b| {
                let loud = |v: &Voice| match v.stage {
                    Stage::Idle => -1.0,
                    _ => v.last,
                };
                loud(&self.voices[a]).total_cmp(&loud(&self.voices[b]))
            })
            .unwrap_or(0);
        let step = |cents: f64| {
            2f64.powf((f64::from(key) - f64::from(z.key) + cents / 100.0) / 12.0)
                * f64::from(recording.rate)
                / f64::from(self.rate)
        };
        // Equal power across the seats, a side each when the section is spread.
        let seat = |off: f32| {
            let place = (c.pan + off * 0.5).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
            [place.cos(), place.sin()]
        };
        let (cents, seats) = if playing.spread > 0.0 {
            let share = |s: [f32; 2]| s.map(|x| x * std::f32::consts::FRAC_1_SQRT_2);
            (
                SEAT_CENTS,
                [share(seat(-playing.spread)), share(seat(playing.spread))],
            )
        } else {
            (0.0, [seat(0.0), [0.0; 2]])
        };
        let velocity = f32::from(velocity) / 127.0;
        self.voices[slot] = Voice {
            stage: Stage::Held,
            channel,
            key,
            instrument,
            zone,
            at: [0.0, SEAT_LATE_S * f64::from(recording.rate)],
            step: [step(-cents * 0.5), step(cents * 0.5)],
            seats,
            velocity,
            gain: z.gain * playing.level * velocity.powf(1.7),
            ..Voice::IDLE
        };
    }

    /// Adds nothing to and takes nothing from `out`: fills it with the next [`BLOCK`] samples (or
    /// fewer).
    pub fn block(&mut self, out: &mut [[f32; 2]]) {
        let n = out.len().min(BLOCK);
        let out = &mut out[..n];
        let mut dry = [[0.0f32; 2]; BLOCK];
        let mut wet = [[0.0f32; 2]; BLOCK];
        for c in &mut self.channels {
            let asked = c.asked();
            // A channel's first block starts where its controllers put it.
            c.now = if c.now < 0.0 {
                asked
            } else {
                c.now + GLIDE * (asked - c.now)
            };
            c.bent += GLIDE * (c.bend - c.bent);
        }
        for v in &mut self.voices {
            if v.stage == Stage::Idle {
                continue;
            }
            let c = &self.channels[v.channel];
            let playing = &ORCHESTRA[v.instrument];
            let (zone, recording) = &self.bank.instruments[v.instrument].zones[v.zone];
            v.envelope = envelope(v, playing, n as f32 / self.rate);
            let loud = v.envelope * v.gain * c.now;
            let rise = (loud - v.last) / n as f32;
            let keep = one_pole(brightness(v, playing, c.expression), self.rate);
            let seats = if playing.spread > 0.0 { 2 } else { 1 };
            let bend = if c.bent.abs() < 0.01 {
                1.0
            } else {
                2f64.powf(f64::from(c.bent) / 1200.0)
            };
            for i in 0..n {
                let mut x = [0.0f32; 2];
                for seat in 0..seats {
                    let s = sample(&recording.samples, zone.around, v.at[seat]);
                    v.at[seat] += v.step[seat] * bend;
                    x[0] += s * v.seats[seat][0];
                    x[1] += s * v.seats[seat][1];
                }
                let level = v.last + rise * (i + 1) as f32;
                for side in 0..2 {
                    v.tone[0][side] += keep * (x[side] - v.tone[0][side]);
                    v.tone[1][side] += keep * (v.tone[0][side] - v.tone[1][side]);
                    let y = v.tone[1][side] * level;
                    dry[i][side] += y;
                    wet[i][side] += y * c.hall;
                }
            }
            v.last = loud;
            // Go round the loop, or end with the recording.
            let mut over = v.stage == Stage::Released && loud < INAUDIBLE;
            match zone.around {
                Some((first, end)) => {
                    for at in &mut v.at {
                        while *at >= end as f64 {
                            *at -= (end - first) as f64;
                        }
                    }
                }
                None => over |= v.at[0] >= recording.samples.len() as f64,
            }
            if over {
                v.stage = Stage::Idle;
            }
        }
        for (i, frame) in out.iter_mut().enumerate() {
            let hall = self.hall.hear(wet[i]);
            for side in 0..2 {
                frame[side] = limit(MASTER * (dry[i][side] + hall[side]));
            }
        }
    }
}

/// The note's rise and fall, `dt` seconds on.
fn envelope(v: &Voice, playing: &Playing, dt: f32) -> f32 {
    match v.stage {
        Stage::Released => v.envelope * (-4.6 * dt / playing.release_s).exp(),
        // A loud note speaks sooner than a soft one.
        _ => (v.envelope + dt / (playing.attack_s * (1.4 - 0.9 * v.velocity))).min(1.0),
    }
}

/// Where the tone's top sits (Hz): higher the harder the note is played and, for held notes, the
/// louder the player swells; never below a few of the note's own partials.
fn brightness(v: &Voice, playing: &Playing, expression: f32) -> f32 {
    let force = (v.velocity * (0.4 + 0.6 * expression)).clamp(0.0, 1.0);
    let hz = playing.dark_hz * (playing.bright_hz / playing.dark_hz).powf(force);
    let pitch = 440.0 * 2f32.powf((f32::from(v.key) - 69.0) / 12.0);
    hz.max(2.5 * pitch)
}

/// Leaves quiet sound as it is and bends the loudest peaks under full scale.
fn limit(x: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let over = x.abs() - KNEE;
    if over <= 0.0 {
        x
    } else {
        (KNEE + (1.0 - KNEE) * (over / (1.0 - KNEE)).tanh()).copysign(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank::Recording;

    const RATE: u32 = 44_100;

    /// Every recording a steady tone at its own key, so pitch and loudness can be measured.
    fn tones() -> Arc<Bank> {
        Bank::load(|file| {
            let key: f32 = file
                .trim_end_matches(".ogg")
                .rsplit('_')
                .next()?
                .parse()
                .ok()?;
            let hz = 440.0 * 2f32.powf((key - 69.0) / 12.0);
            let wave = move |i| 0.3 * (std::f32::consts::TAU * hz * i as f32 / RATE as f32).sin();
            Some(Recording::new((0..RATE as usize * 6).map(wave), RATE))
        })
    }

    fn play(synth: &mut Synth, seconds: f32) -> Vec<[f32; 2]> {
        let mut out = vec![[0.0; 2]; (seconds * RATE as f32) as usize / BLOCK * BLOCK];
        for block in out.chunks_mut(BLOCK) {
            synth.block(block);
        }
        out
    }

    fn rms(sound: &[[f32; 2]]) -> f32 {
        (sound.iter().map(|[l, r]| l * l + r * r).sum::<f32>() / sound.len() as f32).sqrt()
    }

    fn started(program: u8, key: u8, velocity: u8) -> Synth {
        let mut synth = Synth::new(tones(), RATE);
        synth.act(0, Action::Program(program));
        synth.act(
            0,
            Action::Control {
                number: 91,
                value: 0,
            },
        );
        synth.act(0, Action::On { key, velocity });
        synth
    }

    /// How many times a second the left side crosses zero upward: the pitch of a steady tone.
    fn crossings(sound: &[[f32; 2]]) -> f32 {
        let ups = sound.windows(2).filter(|w| w[0][0] < 0.0 && w[1][0] >= 0.0);
        ups.count() as f32 * RATE as f32 / sound.len() as f32
    }

    #[test]
    fn a_bend_moves_the_pitch_and_lets_go() {
        let mut synth = Synth::new(tones(), RATE);
        synth.act(0, Action::Program(73));
        synth.act(
            0,
            Action::On {
                key: 72,
                velocity: 100,
            },
        );
        play(&mut synth, 0.3);
        let straight = crossings(&play(&mut synth, 1.0));
        synth.act(0, Action::Bend(200));
        play(&mut synth, 0.3);
        let bent = crossings(&play(&mut synth, 1.0));
        synth.act(0, Action::Bend(0));
        play(&mut synth, 0.3);
        let back = crossings(&play(&mut synth, 1.0));
        let tone = 2f32.powf(2.0 / 12.0);
        assert!((bent / straight - tone).abs() < 0.01, "{straight} {bent}");
        assert!((back / straight - 1.0).abs() < 0.01, "{straight} {back}");
    }

    #[test]
    fn a_note_sounds_at_its_pitch() {
        // The flute has no recording at 78, so it plays one a little fast or slow.
        for (program, key) in [(73, 78u8), (46, 57), (0, 66)] {
            let out = play(&mut started(program, key, 100), 1.0);
            let half = &out[RATE as usize / 4..];
            let turns = half
                .windows(2)
                .filter(|w| w[0][0] < 0.0 && w[1][0] >= 0.0)
                .count();
            let hz = turns as f32 / (half.len() as f32 / RATE as f32);
            let asked = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
            assert!(
                (hz / asked - 1.0).abs() < 0.01,
                "{program}: {hz} for {asked}"
            );
        }
    }

    #[test]
    fn harder_is_louder_and_a_swell_follows_expression() {
        let soft = rms(&play(&mut started(73, 76, 40), 0.5));
        let hard = rms(&play(&mut started(73, 76, 110), 0.5));
        assert!(hard > 3.0 * soft, "{hard} {soft}");
        let mut synth = started(73, 76, 80);
        let before = rms(&play(&mut synth, 0.5));
        synth.act(
            0,
            Action::Control {
                number: 11,
                value: 40,
            },
        );
        play(&mut synth, 0.3);
        assert!(rms(&play(&mut synth, 0.5)) < 0.3 * before);
    }

    #[test]
    fn a_held_note_goes_round_its_loop_until_let_go() {
        let mut synth = started(73, 76, 90);
        play(&mut synth, 12.0);
        assert!(rms(&play(&mut synth, 0.5)) > 0.01, "still sounding");
        synth.act(0, Action::Off { key: 76 });
        play(&mut synth, 1.5);
        assert_eq!(synth.sounding(), 0);
    }

    #[test]
    fn a_cymbal_rings_on_and_the_pedal_holds_a_piano() {
        let mut cymbal = started(119, 60, 90);
        cymbal.act(0, Action::Off { key: 60 });
        play(&mut cymbal, 2.5);
        assert_eq!(cymbal.sounding(), 1);

        let mut piano = Synth::new(tones(), RATE);
        piano.act(0, Action::Program(0));
        piano.act(
            0,
            Action::Control {
                number: 64,
                value: 127,
            },
        );
        piano.act(
            0,
            Action::On {
                key: 60,
                velocity: 90,
            },
        );
        piano.act(0, Action::Off { key: 60 });
        play(&mut piano, 1.5);
        assert_eq!(piano.sounding(), 1, "the pedal is down");
        piano.act(
            0,
            Action::Control {
                number: 64,
                value: 0,
            },
        );
        play(&mut piano, 1.5);
        assert_eq!(piano.sounding(), 0, "the pedal is up");
    }

    /// A held line may strike a key again before letting it go: the old note's end, when it
    /// comes, is not the new one's.
    #[test]
    fn a_note_struck_again_outlasts_the_old_ones_end() {
        let mut synth = started(43, 38, 90);
        play(&mut synth, 1.0);
        synth.act(
            0,
            Action::On {
                key: 38,
                velocity: 90,
            },
        );
        play(&mut synth, 0.1);
        synth.act(0, Action::Off { key: 38 });
        play(&mut synth, 4.0);
        assert_eq!(synth.sounding(), 1);
        assert!(rms(&play(&mut synth, 0.2)) > 0.01);
        synth.act(0, Action::Off { key: 38 });
        play(&mut synth, 3.0);
        assert_eq!(synth.sounding(), 0);
    }

    #[test]
    fn too_many_notes_stay_within_the_voices_and_full_scale() {
        let mut synth = started(46, 40, 127);
        for i in 0..200u32 {
            synth.act(
                0,
                Action::On {
                    key: 40 + (i % 40) as u8,
                    velocity: 127,
                },
            );
            synth.act(1, Action::Program(48));
            synth.act(
                1,
                Action::On {
                    key: 55 + (i % 30) as u8,
                    velocity: 127,
                },
            );
            let out = play(&mut synth, 0.05);
            assert!(out.iter().flatten().all(|x| x.abs() <= 1.0));
        }
        assert!(synth.sounding() <= VOICES);
    }

    #[test]
    fn an_unknown_instrument_is_silent() {
        let mut synth = started(127, 60, 100);
        assert_eq!(rms(&play(&mut synth, 0.1)), 0.0);
        assert_eq!(synth.sounding(), 0);
    }

    #[test]
    fn a_reset_is_silence() {
        let mut synth = started(48, 60, 100);
        play(&mut synth, 0.5);
        synth.reset();
        assert_eq!(rms(&play(&mut synth, 0.2)), 0.0);
    }
}
