//! The instruments: which recordings each is made of, and how it is played.
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::score::{Action, CHANNELS, Score};

/// The recordings, by instrument (written by `tools/music/build_instruments.py`).
const TABLE: &str = include_str!("../data/instruments.json");

/// How an instrument is played.
#[derive(Clone, Copy, Debug)]
pub struct Playing {
    /// Its name in the recordings' table.
    pub name: &'static str,
    /// The General MIDI programs that call for it.
    pub programs: &'static [u8],
    /// How long a note takes to come up and to die away once let go (s).
    pub attack_s: f32,
    pub release_s: f32,
    /// Whether a note rings on after it is let go, as a cymbal does.
    pub rings: bool,
    /// How far apart its two seats stand (0 to 1): a section is heard twice, a moment apart and a
    /// hair out of tune, to either side; 0 is one player in one place.
    pub spread: f32,
    /// The tone's top (Hz) played as softly and as loudly as can be.
    pub dark_hz: f32,
    pub bright_hz: f32,
    /// Its loudness against the others.
    pub level: f32,
}

const fn playing(name: &'static str, programs: &'static [u8]) -> Playing {
    Playing {
        name,
        programs,
        attack_s: 0.002,
        release_s: 0.35,
        rings: false,
        spread: 0.0,
        dark_hz: 1800.0,
        bright_hz: 11700.0,
        level: 1.0,
    }
}

pub const ORCHESTRA: [Playing; 55] = [
    Playing {
        dark_hz: 1400.0,
        bright_hz: 9800.0,
        ..playing("piano", &[0, 1, 2])
    },
    Playing {
        release_s: 0.9,
        dark_hz: 2100.0,
        level: 0.7,
        ..playing("harp", &[46])
    },
    Playing {
        release_s: 1.6,
        dark_hz: 2400.0,
        level: 1.25,
        ..playing("vibraphone", &[11])
    },
    Playing {
        attack_s: 0.16,
        release_s: 0.55,
        spread: 0.7,
        dark_hz: 2000.0,
        bright_hz: 8400.0,
        level: 1.3,
        ..playing("violins", &[40, 48, 49])
    },
    Playing {
        attack_s: 0.18,
        release_s: 0.6,
        spread: 0.6,
        dark_hz: 1500.0,
        bright_hz: 6500.0,
        ..playing("violas", &[41])
    },
    Playing {
        attack_s: 0.18,
        release_s: 0.6,
        spread: 0.5,
        dark_hz: 1200.0,
        bright_hz: 5800.0,
        level: 0.85,
        ..playing("cellos", &[42])
    },
    Playing {
        attack_s: 0.15,
        release_s: 0.6,
        spread: 0.2,
        dark_hz: 800.0,
        bright_hz: 3400.0,
        ..playing("bass", &[43])
    },
    Playing {
        release_s: 0.2,
        dark_hz: 1500.0,
        bright_hz: 9000.0,
        ..playing("short_strings", &[45])
    },
    Playing {
        attack_s: 0.14,
        release_s: 0.5,
        spread: 0.8,
        dark_hz: 1800.0,
        bright_hz: 8000.0,
        ..playing("tremolo", &[44])
    },
    Playing {
        attack_s: 0.05,
        release_s: 0.25,
        dark_hz: 3300.0,
        level: 1.4,
        ..playing("flute", &[73])
    },
    Playing {
        attack_s: 0.04,
        release_s: 0.22,
        dark_hz: 2400.0,
        bright_hz: 9100.0,
        level: 1.7,
        ..playing("clarinet", &[71])
    },
    Playing {
        attack_s: 0.06,
        release_s: 0.35,
        dark_hz: 1000.0,
        bright_hz: 4900.0,
        level: 1.7,
        ..playing("horn", &[60])
    },
    Playing {
        release_s: 1.2,
        dark_hz: 800.0,
        bright_hz: 3200.0,
        ..playing("timpani", &[47])
    },
    Playing {
        release_s: 1.5,
        rings: true,
        dark_hz: 4500.0,
        bright_hz: 15600.0,
        ..playing("cymbal", &[119])
    },
    // --- the parts of the world's own ---
    Playing {
        attack_s: 0.03,
        release_s: 0.18,
        dark_hz: 2600.0,
        bright_hz: 9000.0,
        level: 1.5,
        ..playing("recorder", &[74])
    },
    Playing {
        attack_s: 0.05,
        release_s: 0.25,
        dark_hz: 1600.0,
        bright_hz: 6500.0,
        level: 1.6,
        ..playing("bass_recorder", &[77])
    },
    Playing {
        attack_s: 0.03,
        release_s: 0.18,
        dark_hz: 2600.0,
        bright_hz: 8000.0,
        level: 1.3,
        ..playing("ocarina", &[79])
    },
    Playing {
        attack_s: 0.04,
        release_s: 0.15,
        dark_hz: 2200.0,
        bright_hz: 8000.0,
        level: 1.1,
        ..playing("harmonica", &[22])
    },
    Playing {
        attack_s: 0.06,
        release_s: 0.2,
        dark_hz: 900.0,
        bright_hz: 6000.0,
        level: 1.3,
        ..playing("didgeridoo", &[109])
    },
    Playing {
        attack_s: 0.04,
        release_s: 0.16,
        dark_hz: 2200.0,
        bright_hz: 9000.0,
        level: 1.1,
        ..playing("fiddle", &[110])
    },
    Playing {
        release_s: 0.3,
        dark_hz: 2000.0,
        bright_hz: 10000.0,
        ..playing("strumstick", &[105])
    },
    Playing {
        release_s: 0.7,
        dark_hz: 2200.0,
        bright_hz: 11000.0,
        ..playing("zither", &[107])
    },
    Playing {
        release_s: 0.5,
        dark_hz: 2600.0,
        bright_hz: 11000.0,
        ..playing("psaltery", &[15])
    },
    Playing {
        rings: true,
        dark_hz: 2000.0,
        bright_hz: 9000.0,
        ..playing("balafon", &[13])
    },
    Playing {
        release_s: 0.8,
        dark_hz: 1800.0,
        bright_hz: 9000.0,
        ..playing("mbira", &[108])
    },
    Playing {
        rings: true,
        dark_hz: 1800.0,
        bright_hz: 8000.0,
        ..playing("marimba", &[12])
    },
    Playing {
        release_s: 0.4,
        dark_hz: 2600.0,
        bright_hz: 12000.0,
        ..playing("metallophone", &[9])
    },
    Playing {
        attack_s: 0.5,
        release_s: 1.8,
        dark_hz: 3000.0,
        ..playing("bowed_metal", &[92])
    },
    Playing {
        attack_s: 0.4,
        release_s: 1.4,
        dark_hz: 4000.0,
        ..playing("glasses", &[98])
    },
    Playing {
        release_s: 0.25,
        dark_hz: 700.0,
        bright_hz: 4000.0,
        ..playing("plucked_bass", &[32])
    },
    Playing {
        rings: true,
        dark_hz: 3000.0,
        bright_hz: 14000.0,
        ..playing("percussion", &[117])
    },
    Playing {
        release_s: 1.5,
        rings: true,
        dark_hz: 2500.0,
        bright_hz: 12000.0,
        ..playing("gongs", &[14])
    },
    Playing {
        attack_s: 0.05,
        release_s: 0.4,
        dark_hz: 900.0,
        bright_hz: 5000.0,
        level: 1.4,
        ..playing("beast_horn", &[58])
    },
    Playing {
        release_s: 0.6,
        rings: true,
        dark_hz: 1200.0,
        bright_hz: 6000.0,
        level: 1.2,
        ..playing("beast_roar", &[126])
    },
    Playing {
        rings: true,
        dark_hz: 500.0,
        bright_hz: 2000.0,
        level: 1.3,
        ..playing("beast_boom", &[116])
    },
    Playing {
        rings: true,
        dark_hz: 4000.0,
        ..playing("beast_chirp", &[123])
    },
    // --- the ages' own ---
    Playing {
        release_s: 0.2,
        dark_hz: 4000.0,
        bright_hz: 12000.0,
        level: 0.9,
        ..playing("harpsichord", &[6])
    },
    Playing {
        release_s: 0.2,
        dark_hz: 2200.0,
        bright_hz: 11000.0,
        ..playing("upright_piano", &[3])
    },
    Playing {
        attack_s: 0.04,
        release_s: 0.2,
        dark_hz: 2200.0,
        bright_hz: 9000.0,
        level: 1.1,
        ..playing("oboe", &[68])
    },
    Playing {
        attack_s: 0.02,
        release_s: 0.14,
        dark_hz: 2000.0,
        bright_hz: 11000.0,
        level: 0.95,
        ..playing("trumpet", &[56])
    },
    Playing {
        attack_s: 0.02,
        release_s: 0.14,
        dark_hz: 3000.0,
        level: 1.1,
        ..playing("muted_trumpet", &[59])
    },
    Playing {
        attack_s: 0.025,
        release_s: 0.16,
        dark_hz: 1200.0,
        bright_hz: 7500.0,
        level: 2.0,
        ..playing("trombone", &[57])
    },
    // (General MIDI has a tuba, 58, but the beasts' horn has its number.)
    Playing {
        release_s: 0.12,
        dark_hz: 900.0,
        bright_hz: 4500.0,
        level: 1.1,
        ..playing("tuba", &[61])
    },
    Playing {
        attack_s: 0.02,
        release_s: 0.14,
        dark_hz: 1800.0,
        bright_hz: 9000.0,
        level: 1.1,
        ..playing("saxophone", &[66])
    },
    Playing {
        release_s: 0.3,
        dark_hz: 2600.0,
        bright_hz: 11000.0,
        ..playing("fm_piano", &[5])
    },
    Playing {
        release_s: 0.06,
        dark_hz: 2600.0,
        bright_hz: 10000.0,
        ..playing("clavinet", &[7])
    },
    Playing {
        release_s: 0.08,
        dark_hz: 900.0,
        bright_hz: 4200.0,
        ..playing("electric_bass", &[33])
    },
    Playing {
        release_s: 0.1,
        dark_hz: 2200.0,
        bright_hz: 8500.0,
        ..playing("electric_guitar", &[27])
    },
    Playing {
        attack_s: 0.006,
        release_s: 0.06,
        dark_hz: 3000.0,
        bright_hz: 9000.0,
        level: 1.0,
        ..playing("electric_organ", &[16])
    },
    Playing {
        attack_s: 0.12,
        release_s: 0.5,
        spread: 0.7,
        dark_hz: 1500.0,
        bright_hz: 7000.0,
        level: 0.8,
        ..playing("synth_pad", &[89])
    },
    Playing {
        attack_s: 0.006,
        release_s: 0.12,
        dark_hz: 2000.0,
        bright_hz: 9000.0,
        level: 0.8,
        ..playing("synth_lead", &[81])
    },
    Playing {
        release_s: 0.06,
        dark_hz: 900.0,
        bright_hz: 6000.0,
        ..playing("synth_bass", &[38])
    },
    Playing {
        release_s: 0.2,
        dark_hz: 2000.0,
        bright_hz: 10000.0,
        ..playing("synth_pluck", &[88])
    },
    Playing {
        release_s: 0.12,
        dark_hz: 1200.0,
        bright_hz: 5000.0,
        level: 1.2,
        ..playing("log_drum", &[115])
    },
    Playing {
        rings: true,
        dark_hz: 3500.0,
        bright_hz: 15000.0,
        ..playing("drum_kit", &[118])
    },
];

/// One recording and how to play it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    /// Its file's name.
    pub file: String,
    /// The pitch it was played at, as a MIDI key (60 is middle C), with its error in tuning.
    pub key: f32,
    /// What brings it to the loudness every recording is played at.
    pub gain: f32,
    /// Where a held note goes round: the first sample of the loop, and the one after its last.
    #[serde(rename = "loop", default)]
    pub around: Option<(usize, usize)>,
}

/// A recording's sound: one channel, as 16-bit numbers to take half the memory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    pub samples: Vec<i16>,
    pub rate: u32,
}

impl Recording {
    pub fn new(samples: impl Iterator<Item = f32>, rate: u32) -> Recording {
        Recording {
            samples: samples
                .map(|s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16)
                .collect(),
            rate,
        }
    }
}

/// An instrument's zones, each with its sound.
#[derive(Clone, Debug, Default)]
pub struct Instrument {
    pub zones: Vec<(Zone, Arc<Recording>)>,
}

impl Instrument {
    /// The recording nearest to `key`.
    pub fn zone_for(&self, key: u8) -> Option<usize> {
        nearest(self.zones.iter().map(|(z, _)| z.key), key)
    }
}

/// The orchestra with its sounds, in [`ORCHESTRA`]'s order.
#[derive(Clone, Debug, Default)]
pub struct Bank {
    pub instruments: Vec<Instrument>,
}

/// The files `score` needs: for each of its notes, the recording nearest in pitch.
pub fn files(score: &Score) -> BTreeSet<String> {
    let table = table();
    let mut playing = [None; CHANNELS];
    let mut files = BTreeSet::new();
    for event in &score.events {
        let channel = usize::from(event.channel) % CHANNELS;
        match event.action {
            Action::Program(program) => playing[channel] = Bank::of_program(program),
            Action::On { key, .. } => {
                if let Some(zone) = playing[channel].and_then(|i: usize| {
                    nearest(table[i].iter().map(|z| z.key), key).map(|z| &table[i][z])
                }) {
                    files.insert(zone.file.clone());
                }
            }
            _ => {}
        }
    }
    files
}

/// How far (keys) the instrument at `player` in [`ORCHESTRA`] must move its nearest recording to
/// play `key`.
pub fn keys_off(player: usize, key: u8) -> Option<f32> {
    let zones = &table()[player];
    let i = nearest(zones.iter().map(|z| z.key), key)?;
    Some((zones[i].key - f32::from(key)).abs())
}

/// Which of `keys` is nearest to `key`.
fn nearest(keys: impl Iterator<Item = f32>, key: u8) -> Option<usize> {
    keys.map(|k| (k - f32::from(key)).abs())
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// Each instrument's zones, in [`ORCHESTRA`]'s order.
fn table() -> Vec<Vec<Zone>> {
    let mut rows: BTreeMap<String, Vec<Zone>> =
        serde_json::from_str(TABLE).expect("instruments.json is checked by the tests");
    ORCHESTRA
        .iter()
        .map(|p| rows.remove(p.name).unwrap_or_default())
        .collect()
}

impl Bank {
    /// The orchestra from its files' sounds, as `sound` gives them. A file it has no sound for is
    /// left out, and its neighbours play its notes.
    pub fn load<R: Into<Arc<Recording>>>(mut sound: impl FnMut(&str) -> Option<R>) -> Arc<Bank> {
        let instruments = table()
            .into_iter()
            .map(|zones| Instrument {
                zones: zones
                    .into_iter()
                    .filter_map(|zone| {
                        let recording = sound(&zone.file)?.into();
                        zone.fits(&recording).then_some((zone, recording))
                    })
                    .collect(),
            })
            .collect();
        Arc::new(Bank { instruments })
    }

    /// The instrument a General MIDI program calls for.
    pub fn of_program(program: u8) -> Option<usize> {
        ORCHESTRA.iter().position(|p| p.programs.contains(&program))
    }
}

impl Zone {
    /// Whether `recording` is long enough for this zone's loop.
    fn fits(&self, recording: &Recording) -> bool {
        recording.rate > 0
            && match self.around {
                Some((first, end)) => first < end && end <= recording.samples.len(),
                None => !recording.samples.is_empty(),
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::Event;

    #[test]
    fn every_player_has_recordings_and_every_recording_a_player() {
        let rows: BTreeMap<String, Vec<Zone>> = serde_json::from_str(TABLE).unwrap();
        assert_eq!(rows.len(), ORCHESTRA.len());
        for (playing, zones) in ORCHESTRA.iter().zip(table()) {
            assert!(!zones.is_empty(), "{} has no recordings", playing.name);
            assert!(zones.iter().all(|z| z.gain > 0.0));
            assert!(
                zones.windows(2).all(|z| z[0].key < z[1].key),
                "{}: keys rise",
                playing.name
            );
        }
    }

    #[test]
    fn a_piece_asks_only_for_the_files_it_plays() {
        let on = |channel, key| Event {
            at_s: 0.0,
            channel,
            action: Action::On { key, velocity: 90 },
        };
        let program = |channel, program| Event {
            at_s: 0.0,
            channel,
            action: Action::Program(program),
        };
        let score = Score {
            events: vec![
                on(0, 40), // before anyone sits there
                program(0, 46),
                program(1, 127), // nobody plays that
                on(0, 38),
                on(0, 39),
                on(0, 76),
                on(1, 60),
            ],
            ..Score::default()
        };
        let files: Vec<String> = files(&score).into_iter().collect();
        assert_eq!(files, ["harp_38.ogg", "harp_76.ogg"]);
    }

    #[test]
    fn the_nearest_recording_plays_a_key() {
        let bank = Bank::load(|_| Some(Recording::new(std::iter::repeat_n(0.0, 1 << 18), 44_100)));
        let harp = &bank.instruments[Bank::of_program(46).unwrap()];
        for key in 38..=79 {
            let zone = &harp.zones[harp.zone_for(key).unwrap()].0;
            assert!((zone.key - f32::from(key)).abs() <= 4.0, "{key}: {zone:?}");
        }
        assert_eq!(Bank::of_program(127), None);
    }

    #[test]
    fn a_missing_or_cut_file_is_left_out() {
        let bank = Bank::load(|file| match file {
            "harp_38.ogg" => None,
            "violins_55.ogg" => Some(Recording::new(std::iter::repeat_n(0.0, 100), 44_100)),
            _ => Some(Recording::new(std::iter::repeat_n(0.0, 1 << 18), 44_100)),
        });
        let count = |program| {
            bank.instruments[Bank::of_program(program).unwrap()]
                .zones
                .len()
        };
        assert_eq!((count(46), count(48)), (10, 9));
    }

    /// Every recording is there and holds its loop. An Ogg file's last page says how many samples
    /// it has, so none needs decoding.
    #[test]
    fn the_files_are_there_and_long_enough() {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../timefly/assets/sounds/score/"
        );
        for zone in table().into_iter().flatten() {
            let bytes = std::fs::read(format!("{folder}{}", zone.file)).unwrap();
            let page = bytes.windows(4).rposition(|w| w == b"OggS").unwrap();
            let samples = u64::from_le_bytes(bytes[page + 6..page + 14].try_into().unwrap());
            let needed = zone.around.map_or(1, |(_, end)| end as u64);
            assert!(samples >= needed, "{}: {samples} of {needed}", zone.file);
        }
    }
}
