//! The score: a MIDI file read into events at their times in seconds.
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

/// The globe's piece.
pub const DEEP_TIME: &[u8] = include_bytes!("../data/deep_time.mid");

/// The name of the marker where a piece goes round.
pub const AGAIN: &[u8] = b"Again";

/// How far a bend can go either way unless a file says otherwise, which ours don't (cents).
const BEND_CENTS: f32 = 200.0;

/// MIDI's sixteen channels.
pub const CHANNELS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Which instrument the channel plays (a General MIDI program, from 0).
    Program(u8),
    /// A controller's new value (0 to 127): loudness, place, pedal.
    Control {
        number: u8,
        value: u8,
    },
    On {
        key: u8,
        velocity: u8,
    },
    Off {
        key: u8,
    },
    /// How far the channel's notes are bent (cents).
    Bend(i16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub at_s: f64,
    pub channel: u8,
    pub action: Action,
}

/// A piece of music, in time order.
#[derive(Clone, Debug, Default)]
pub struct Score {
    pub events: Vec<Event>,
    /// Where its sections start (s): the MIDI file's markers.
    pub sections: Vec<f64>,
    /// When the last note ends (s).
    pub length_s: f64,
    /// Where it goes straight back to its start (s), if it goes round without a rest: a MIDI
    /// marker named [`AGAIN`].
    pub again_s: Option<f64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ScoreError {
    /// Not a readable MIDI file.
    Midi(String),
    /// Timed in film frames, which no score of ours is.
    FilmTiming,
}

impl std::fmt::Display for ScoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Midi(why) => write!(f, "not a MIDI file: {why}"),
            Self::FilmTiming => write!(f, "the MIDI file counts film frames, not beats"),
        }
    }
}

impl std::error::Error for ScoreError {}

enum Raw {
    Tempo(u32),
    Section,
    Again,
    Play(u8, Action),
}

impl Raw {
    /// Order at one instant: the tempo, then programs and controllers, then notes ending, then
    /// notes starting, so a repeated note ends before it starts again.
    fn order(&self) -> u8 {
        match self {
            Self::Tempo(_) | Self::Section | Self::Again => 0,
            Self::Play(_, Action::Program(_)) => 1,
            Self::Play(_, Action::Control { .. } | Action::Bend(_)) => 2,
            Self::Play(_, Action::Off { .. }) => 3,
            Self::Play(_, Action::On { .. }) => 4,
        }
    }
}

impl Score {
    /// Reads a standard MIDI file.
    pub fn parse(bytes: &[u8]) -> Result<Score, ScoreError> {
        let file = Smf::parse(bytes).map_err(|e| ScoreError::Midi(e.to_string()))?;
        let Timing::Metrical(ticks_a_beat) = file.header.timing else {
            return Err(ScoreError::FilmTiming);
        };
        let ticks_a_beat = f64::from(ticks_a_beat.as_int().max(1));
        let mut raw: Vec<(u64, Raw)> = Vec::new();
        for track in &file.tracks {
            let mut tick = 0u64;
            for event in track {
                tick += u64::from(event.delta.as_int());
                let item = match event.kind {
                    TrackEventKind::Meta(MetaMessage::Tempo(t)) => Raw::Tempo(t.as_int()),
                    TrackEventKind::Meta(MetaMessage::Marker(AGAIN)) => Raw::Again,
                    TrackEventKind::Meta(MetaMessage::Marker(_)) => Raw::Section,
                    TrackEventKind::Midi { channel, message } => {
                        let Some(action) = action(message) else {
                            continue;
                        };
                        Raw::Play(channel.as_int(), action)
                    }
                    _ => continue,
                };
                raw.push((tick, item));
            }
        }
        raw.sort_by_key(|(tick, item)| (*tick, item.order()));
        let mut score = Score::default();
        // Until a tempo says otherwise, MIDI plays 120 beats a minute.
        let (mut at_s, mut last_tick, mut s_a_tick) = (0.0, 0u64, 0.5 / ticks_a_beat);
        for (tick, item) in raw {
            at_s += (tick - last_tick) as f64 * s_a_tick;
            last_tick = tick;
            match item {
                Raw::Tempo(us_a_beat) => s_a_tick = f64::from(us_a_beat) * 1e-6 / ticks_a_beat,
                Raw::Section => score.sections.push(at_s),
                Raw::Again => score.again_s = Some(at_s),
                Raw::Play(channel, action) => {
                    if matches!(action, Action::On { .. } | Action::Off { .. }) {
                        score.length_s = at_s;
                    }
                    score.events.push(Event {
                        at_s,
                        channel,
                        action,
                    });
                }
            }
        }
        Ok(score)
    }

    /// The start of the section playing at `at_s`, or the piece's start before the first.
    pub fn section_at(&self, at_s: f64) -> f64 {
        self.sections
            .iter()
            .copied()
            .take_while(|&s| s <= at_s)
            .last()
            .unwrap_or(0.0)
    }
}

fn action(message: MidiMessage) -> Option<Action> {
    match message {
        MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => Some(Action::On {
            key: key.as_int(),
            velocity: vel.as_int(),
        }),
        // A note "on" at no loudness is how some programs write a note's end.
        MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
            Some(Action::Off { key: key.as_int() })
        }
        MidiMessage::Controller { controller, value } => Some(Action::Control {
            number: controller.as_int(),
            value: value.as_int(),
        }),
        MidiMessage::PitchBend { bend } => {
            Some(Action::Bend((bend.as_f32() * BEND_CENTS).round() as i16))
        }
        MidiMessage::ProgramChange { program } => Some(Action::Program(program.as_int())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One track, 10 ticks a beat: a marker, a tempo of 60 beats a minute from beat 1, and two
    /// notes, the second repeating the first's key as it ends.
    fn small() -> Vec<u8> {
        let track: Vec<u8> = [
            &[0u8, 0xC0, 46][..],
            &[0, 0x90, 60, 100],
            &[10, 0xFF, 0x51, 3, 0x0F, 0x42, 0x40],
            &[0, 0xFF, 6, 1, b'b'],
            &[0, 0x90, 60, 90],
            &[0, 0x80, 60, 0],
            &[10, 0x90, 60, 0],
            &[0, 0xE0, 0, 0],
            &[0, 0xFF, 6, 5, b'A', b'g', b'a', b'i', b'n'],
            &[0, 0xFF, 0x2F, 0],
        ]
        .concat();
        let mut file = b"MThd\0\0\0\x06\0\0\0\x01\0\x0A".to_vec();
        file.extend(b"MTrk");
        file.extend((track.len() as u32).to_be_bytes());
        file.extend(track);
        file
    }

    #[test]
    fn ticks_become_seconds_at_the_tempo() {
        let score = Score::parse(&small()).unwrap();
        let times: Vec<_> = score.events.iter().map(|e| (e.at_s, e.action)).collect();
        assert_eq!(
            times,
            vec![
                (0.0, Action::Program(46)),
                (
                    0.0,
                    Action::On {
                        key: 60,
                        velocity: 100
                    }
                ),
                // The first note ends before its key starts again.
                (0.5, Action::Off { key: 60 }),
                (
                    0.5,
                    Action::On {
                        key: 60,
                        velocity: 90
                    }
                ),
                (1.5, Action::Bend(-200)),
                (1.5, Action::Off { key: 60 }),
            ]
        );
        assert_eq!(score.again_s, Some(1.5));
        assert_eq!(score.length_s, 1.5);
        assert_eq!(score.sections, vec![0.5]);
        assert_eq!(score.section_at(0.4), 0.0);
        assert_eq!(score.section_at(1.2), 0.5);
    }

    #[test]
    fn what_is_not_midi_is_refused() {
        assert!(matches!(
            Score::parse(b"not music"),
            Err(ScoreError::Midi(_))
        ));
    }

    #[test]
    fn deep_time_is_whole() {
        let score = Score::parse(DEEP_TIME).unwrap();
        assert!(
            (75.0..120.0).contains(&score.length_s),
            "{}",
            score.length_s
        );
        assert!(score.sections.len() >= 6 && score.sections[0] == 0.0);
        // Every note that starts ends.
        let mut open = std::collections::HashMap::new();
        for e in &score.events {
            match e.action {
                Action::On { key, .. } => *open.entry((e.channel, key)).or_insert(0) += 1,
                Action::Off { key } => *open.entry((e.channel, key)).or_insert(0) -= 1,
                _ => {}
            }
        }
        assert!(open.values().all(|&n| n == 0), "{open:?}");
    }
}
