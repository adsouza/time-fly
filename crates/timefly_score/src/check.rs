//! What the tests ask of every piece that goes round.
use std::ops::{Range, RangeInclusive};

use crate::bank::{self, Bank};
use crate::score::{Action, CHANNELS, Score};

/// It lasts as long as it should, starts at once and has nothing hanging over where it goes round.
pub(crate) fn goes_round_cleanly(name: &str, midi: &[u8], lasts_s: Range<f64>) {
    let score = Score::parse(midi).unwrap();
    let again_s = score.again_s.expect(name);
    assert!(lasts_s.contains(&again_s), "{name}: {again_s} s");
    assert!(score.length_s <= again_s, "{name}: a note hangs over");
    let first = score
        .events
        .iter()
        .find(|e| matches!(e.action, Action::On { .. }))
        .unwrap();
    assert!(first.at_s < 0.1, "{name} starts at {}", first.at_s);
    let (mut open, mut bent) = ([[0i32; 128]; CHANNELS], [0i16; CHANNELS]);
    for e in &score.events {
        match e.action {
            Action::On { key, .. } => open[e.channel as usize][key as usize] += 1,
            Action::Off { key } => open[e.channel as usize][key as usize] -= 1,
            Action::Bend(cents) => bent[e.channel as usize] = cents,
            _ => {}
        }
    }
    assert!(open.iter().flatten().all(|&n| n == 0), "{name}: open notes");
    for (channel, _) in bent.iter().enumerate().filter(|(_, cents)| **cents != 0) {
        let mut own = score.events.iter().map(|e| (e.channel as usize, e.action));
        let bends = own.find(|(c, action)| {
            *c == channel && matches!(action, Action::Bend(_) | Action::On { .. })
        });
        assert!(
            matches!(bends, Some((_, Action::Bend(_)))),
            "{name}: channel {channel}'s first note is played bent the second time"
        );
    }
}

/// Every channel has an instrument, and none plays more than an octave from its recordings, where
/// it would sound like another. The files it needs are few enough.
pub(crate) fn has_its_players(name: &str, midi: &[u8], files: RangeInclusive<usize>) {
    let score = Score::parse(midi).unwrap();
    let mut playing = [None; CHANNELS];
    for e in &score.events {
        match e.action {
            Action::Program(p) => playing[e.channel as usize] = Bank::of_program(p),
            Action::On { key, .. } => {
                let player = playing[e.channel as usize].expect(name);
                let off = bank::keys_off(player, key).expect(name);
                assert!(off <= 12.0, "{name}: key {key} is {off} from {player}'s");
            }
            _ => {}
        }
    }
    let needed = bank::files(&score).len();
    assert!(files.contains(&needed), "{name}: {needed} files");
}
