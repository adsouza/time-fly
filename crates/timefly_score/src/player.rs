//! Plays the piece round and round: when to start, stop, rest and take up again.
use std::sync::Arc;

use crate::bank::Bank;
use crate::score::{Action, Score};
use crate::synth::{BLOCK, Synth};

/// How long the music takes to come up and to die away when it is started or stopped (s).
pub const FADE_IN_S: f32 = 1.5;
pub const FADE_OUT_S: f32 = 3.0;
/// How long it takes to make way for another piece that is about to start (s).
pub const MAKE_WAY_S: f32 = 1.2;
/// The same for a piece that goes round without a rest: it is short, so it starts at once.
pub const START_S: f32 = 0.2;
/// The last chord's ring (s), and the quiet before the piece starts over (s).
pub const RING_S: f64 = 7.0;
pub const REST_S: f64 = 20.0;

/// The piece, its orchestra, and how far it has got.
pub struct Player {
    score: Arc<Score>,
    synth: Synth,
    /// Where in the piece it is (s), and the next event to come.
    at_s: f64,
    next: usize,
    /// Its loudness: 0 when stopped, 1 once faded in.
    fade: f32,
    /// How long it takes to die away (s).
    fade_out_s: f32,
}

impl Player {
    pub fn new(score: Arc<Score>, bank: Arc<Bank>, rate: u32) -> Player {
        let mut player = Player {
            score,
            synth: Synth::new(bank, rate),
            at_s: 0.0,
            next: 0,
            fade: 0.0,
            fade_out_s: FADE_OUT_S,
        };
        player.seek(0.0);
        player
    }

    /// Where in the piece it is (s).
    pub fn at_s(&self) -> f64 {
        self.at_s
    }

    /// The start of the section it has reached (s).
    pub fn section_s(&self) -> f64 {
        self.score.section_at(self.at_s)
    }

    /// Whether it makes no sound and stays where it is.
    pub fn stopped(&self) -> bool {
        self.fade == 0.0
    }

    /// How long it takes to die away from now on (s): [`FADE_OUT_S`] or [`MAKE_WAY_S`].
    pub fn die_away_over(&mut self, seconds: f32) {
        self.fade_out_s = seconds;
    }

    /// Goes to `at_s` in silence, with every instrument and controller as the piece has them there.
    pub fn seek(&mut self, at_s: f64) {
        self.synth.reset();
        self.at_s = at_s;
        self.next = 0;
        while let Some(event) = self.score.events.get(self.next)
            && event.at_s < at_s
        {
            if !matches!(event.action, Action::On { .. } | Action::Off { .. }) {
                self.synth.act(event.channel, event.action);
            }
            self.next += 1;
        }
    }

    /// Fills `out` with the next stretch of music. With `on` false it fades out and stops, and the
    /// next time it is on it takes up again from the start of the section it had reached. Once
    /// stopped it costs nothing.
    pub fn fill(&mut self, out: &mut [[f32; 2]], on: bool) {
        for block in out.chunks_mut(BLOCK) {
            if !on && self.stopped() {
                block.fill([0.0; 2]);
                continue;
            }
            self.block(block, on);
            if self.stopped() {
                self.seek(self.section_s());
            }
        }
    }

    fn block(&mut self, block: &mut [[f32; 2]], on: bool) {
        let dt = block.len() as f32 / self.synth.rate();
        let end_s = self.at_s + f64::from(dt);
        while let Some(event) = self.score.events.get(self.next)
            && event.at_s < end_s
        {
            self.synth.act(event.channel, event.action);
            self.next += 1;
        }
        self.synth.block(block);
        let from = self.fade;
        self.fade = if on {
            let fade_in_s = match self.score.again_s {
                Some(_) => START_S,
                None => FADE_IN_S,
            };
            (from + dt / fade_in_s).min(1.0)
        } else {
            (from - dt / self.fade_out_s).max(0.0)
        };
        if from < 1.0 || self.fade < 1.0 {
            let n = block.len() as f32;
            for (i, frame) in block.iter_mut().enumerate() {
                let f = from + (self.fade - from) * (i + 1) as f32 / n;
                // Squared, a fade sounds even.
                *frame = frame.map(|x| x * f * f);
            }
        }
        self.at_s = end_s;
        match self.score.again_s {
            // Round again with the last notes still ringing.
            Some(again_s) if self.at_s >= again_s => {
                self.at_s -= again_s;
                self.next = 0;
            }
            None if self.at_s >= self.score.length_s + RING_S + REST_S => self.seek(0.0),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank::Recording;
    use crate::score::Event;

    const RATE: u32 = 8000;

    /// A flute note every second for 10 s, in two sections.
    fn player() -> Player {
        Player::new(Arc::new(score()), bank(), RATE)
    }

    fn score() -> Score {
        let mut score = Score {
            events: vec![Event {
                at_s: 0.0,
                channel: 0,
                action: Action::Program(73),
            }],
            sections: vec![0.0, 5.0],
            length_s: 10.0,
            again_s: None,
        };
        for i in 0..10 {
            let note = |at_s, action| Event {
                at_s,
                channel: 0,
                action,
            };
            let start = f64::from(i);
            score.events.push(note(
                start,
                Action::On {
                    key: 76,
                    velocity: 100,
                },
            ));
            score
                .events
                .push(note(start + 0.9, Action::Off { key: 76 }));
        }
        score
    }

    fn bank() -> Arc<Bank> {
        Bank::load(|_| {
            let wave = |i: usize| if i % 20 < 10 { 0.3 } else { -0.3 };
            Some(Recording::new((0..300_000).map(wave), 44_100))
        })
    }

    /// The loudest sample of the next `seconds`.
    fn loudest(player: &mut Player, seconds: f64, on: bool) -> f32 {
        let mut out = vec![[0.0; 2]; (seconds * f64::from(RATE)) as usize];
        player.fill(&mut out, on);
        out.iter().flatten().fold(0.0, |m, x| m.max(x.abs()))
    }

    #[test]
    fn it_waits_in_silence_until_it_is_on_then_fades_in() {
        let mut p = player();
        assert_eq!(loudest(&mut p, 1.0, false), 0.0);
        assert_eq!(p.at_s(), 0.0);
        let first = loudest(&mut p, 0.5, true);
        loudest(&mut p, 4.0, true);
        let full = loudest(&mut p, 1.0, true);
        assert!(first > 0.0 && full > 4.0 * first, "{first} {full}");
    }

    #[test]
    fn stopped_it_dies_away_and_takes_up_again_from_its_section() {
        let mut p = player();
        loudest(&mut p, 7.0, true);
        loudest(&mut p, f64::from(FADE_OUT_S) + 0.1, false);
        assert!(p.stopped());
        assert_eq!(p.at_s(), 5.0);
        assert_eq!(loudest(&mut p, 1.0, false), 0.0);
        assert_eq!(p.at_s(), 5.0);
        // The flute is still the flute.
        assert!(loudest(&mut p, 2.0, true) > 0.0);
    }

    #[test]
    fn it_makes_way_for_another_piece_sooner() {
        let mut p = player();
        loudest(&mut p, 7.0, true);
        p.die_away_over(MAKE_WAY_S);
        loudest(&mut p, f64::from(MAKE_WAY_S) - 0.2, false);
        assert!(!p.stopped());
        loudest(&mut p, 0.3, false);
        assert!(p.stopped());
    }

    #[test]
    fn a_brief_stop_only_dips() {
        let mut p = player();
        loudest(&mut p, 5.5, true);
        loudest(&mut p, 1.0, false);
        loudest(&mut p, 0.5, true);
        assert!((p.at_s() - 7.0).abs() < 0.05, "{}", p.at_s());
    }

    #[test]
    fn it_rests_then_starts_over() {
        let mut p = player();
        loudest(&mut p, 10.0 + RING_S, true);
        assert!(
            loudest(&mut p, REST_S - 0.5, true) < 1e-3,
            "the rest is quiet"
        );
        loudest(&mut p, 1.0, true);
        assert!(p.at_s() < 1.0, "{}", p.at_s());
    }

    #[test]
    fn a_piece_that_goes_round_starts_at_once_and_never_rests() {
        let round = Score {
            again_s: Some(10.0),
            ..score()
        };
        let mut p = Player::new(Arc::new(round), bank(), RATE);
        assert!(loudest(&mut p, 0.3, true) > 0.1 * loudest(&mut p, 0.5, true));
        for _ in 0..25 {
            assert!(loudest(&mut p, 1.0, true) > 0.0);
        }
        assert!((p.at_s() - 5.8).abs() < 0.05, "{}", p.at_s());
        // Its last notes ring on over the seam: nothing is cut off.
        assert!(p.synth.sounding() > 0);
    }

    #[test]
    fn how_it_is_asked_for_does_not_matter() {
        let (mut a, mut b) = (player(), player());
        let mut whole = vec![[0.0; 2]; 64 * 90];
        a.fill(&mut whole, true);
        let mut parts = vec![[0.0; 2]; 64 * 90];
        for part in parts.chunks_mut(64 * 7) {
            b.fill(part, true);
        }
        assert_eq!(whole, parts);
    }
}
