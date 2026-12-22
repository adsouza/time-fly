//! The instruments: which recordings each is made of, and how it is played.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;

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

pub const ORCHESTRA: [Playing; 14] = [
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
    pub zones: Vec<(Zone, Recording)>,
}

impl Instrument {
    /// The recording nearest to `key`.
    pub fn zone_for(&self, key: u8) -> Option<usize> {
        let off = |z: &Zone| (z.key - f32::from(key)).abs();
        (0..self.zones.len())
            .min_by(|&a, &b| off(&self.zones[a].0).total_cmp(&off(&self.zones[b].0)))
    }
}

/// The orchestra with its sounds, in [`ORCHESTRA`]'s order.
#[derive(Clone, Debug, Default)]
pub struct Bank {
    pub instruments: Vec<Instrument>,
}

/// The files the orchestra needs, in [`ORCHESTRA`]'s order.
pub fn files() -> impl Iterator<Item = String> {
    table().into_iter().flatten().map(|z| z.file)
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
    pub fn load(mut sound: impl FnMut(&str) -> Option<Recording>) -> Arc<Bank> {
        let instruments = table()
            .into_iter()
            .map(|zones| Instrument {
                zones: zones
                    .into_iter()
                    .filter_map(|zone| {
                        let recording = sound(&zone.file)?;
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
        assert_eq!(files().count(), rows.values().map(Vec::len).sum::<usize>());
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
