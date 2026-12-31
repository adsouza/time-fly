//! Street signs and highway signs. The map data holds no street names, so the streets of every
//! city get made-up ones, funny in the language and manner of the place (Tony, 2026-12-27: the
//! crossing of "This way" and "That way", "Yonder" as a direction), and its highways get
//! signs that are no help ("You should have gotten off at the last exit").
//!
//! - **What they say**: [`voices`]. A city's streets take their names from [`PAIRS`] pairs, one
//!   half for the streets of one direction and the other for those across, so any crossing reads
//!   as a joke and some as the matched one.
//! - **How they look**: [`looks`], each country's colours and whether its names stand on posts or
//!   hang on the walls at the corners.
//!
//! The shell places them (`timefly_settlement::street_detail::signs`) and draws each voice's
//! texts into one atlas for each kind of sign.

mod looks;
mod voices;

pub use looks::{
    HighwayPaint, HighwaySigns, Mount, StreetPaint, StreetSigns, has_canvas_canopies,
    highway_signs, spoken, street_signs,
};
pub use voices::StreetVoice;

use std::ops::Range;

/// Pairs of crossing street names in each voice.
pub const PAIRS: usize = 16;
/// Fingerpost directions in each voice.
pub const YONDERS: usize = 8;
/// Highway messages in each voice.
pub const MESSAGES: usize = 12;
/// The messages for just past an exit, for two lanes, for more, and for anywhere.
pub const AFTER_EXIT: Range<usize> = 0..3;
pub const TWO_LANES: Range<usize> = 3..6;
pub const MANY_LANES: Range<usize> = 6..8;
pub const ANY_ROAD: Range<usize> = 8..12;

/// The street signs' atlas: a cell for each name, then each direction.
pub const STREET_ATLAS: Atlas = Atlas {
    cols: 8,
    rows: 5,
    cell: [256, 64],
};
/// The highway signs' atlas.
pub const HIGHWAY_ATLAS: Atlas = Atlas {
    cols: 4,
    rows: 3,
    cell: [512, 256],
};
const _: () = assert!(STREET_ATLAS.cells() == PAIRS * 2 + YONDERS);
const _: () = assert!(HIGHWAY_ATLAS.cells() == MESSAGES);

/// A texture of equal cells, a sign's face in each.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Atlas {
    pub cols: u32,
    pub rows: u32,
    /// A cell's width and height (texels).
    pub cell: [u32; 2],
}

impl Atlas {
    pub const fn cells(self) -> usize {
        (self.cols * self.rows) as usize
    }

    /// The texture's width and height (texels).
    pub const fn size(self) -> [u32; 2] {
        [self.cols * self.cell[0], self.rows * self.cell[1]]
    }

    /// A cell's first texel.
    pub const fn origin(self, cell: u8) -> [u32; 2] {
        let cell = cell as u32;
        [
            cell % self.cols * self.cell[0],
            cell / self.cols * self.cell[1],
        ]
    }

    /// A cell's top left and bottom right texture coordinates.
    pub fn uv(self, cell: u8) -> ([f32; 2], [f32; 2]) {
        let (o, size) = (self.origin(cell), self.size());
        let at = |k: usize, texel: u32| texel as f32 / size[k] as f32;
        (
            [at(0, o[0]), at(1, o[1])],
            [at(0, o[0] + self.cell[0]), at(1, o[1] + self.cell[1])],
        )
    }
}

/// The cell of a pair's name for the streets of one direction (`across`: for the other).
pub fn name_cell(pair: usize, across: bool) -> u8 {
    (pair % PAIRS * 2 + usize::from(across)) as u8
}

/// The cell of a fingerpost's direction.
pub fn yonder_cell(k: usize) -> u8 {
    (PAIRS * 2 + k % YONDERS) as u8
}

/// What cell `cell` of the street signs' atlas says.
pub fn street_text(voice: StreetVoice, cell: u8) -> &'static str {
    let (words, cell) = (voice.words(), usize::from(cell) % STREET_ATLAS.cells());
    match (words.pairs.get(cell / 2), cell % 2) {
        (Some(pair), 0) => pair.0,
        (Some(pair), _) => pair.1,
        (None, _) => words.yonder[cell - PAIRS * 2],
    }
}

/// What cell `cell` of the highway signs' atlas says.
pub fn highway_text(voice: StreetVoice, cell: u8) -> &'static str {
    voice.words().highway[usize::from(cell) % MESSAGES]
}

/// The message over a highway of `lanes` lanes one way, just past an exit or not, `pick` telling
/// signs of the same kind apart.
pub fn highway_message(lanes: u8, after_exit: bool, pick: u64) -> u8 {
    let of = |range: Range<usize>| (range.start + (pick >> 8) as usize % range.len()) as u8;
    if after_exit {
        of(AFTER_EXIT)
    } else if pick % 5 < 2 {
        of(ANY_ROAD)
    } else if lanes <= 2 {
        of(TWO_LANES)
    } else {
        of(MANY_LANES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(voice: StreetVoice) -> Vec<&'static str> {
        let streets = (0..STREET_ATLAS.cells() as u8).map(|c| street_text(voice, c));
        let highways = (0..MESSAGES as u8).map(|c| highway_text(voice, c));
        streets.chain(highways).collect()
    }

    #[test]
    fn every_voice_has_its_own_clean_words() {
        for voice in StreetVoice::all() {
            let all = texts(voice);
            for (i, text) in all.iter().enumerate() {
                let lines: Vec<&str> = text.split('\n').collect();
                // Only a highway sign has room for a second line.
                let room = if i < STREET_ATLAS.cells() { 1 } else { 2 };
                assert!(lines.len() <= room, "{voice:?} {text:?}");
                for line in lines {
                    assert_eq!(line.trim(), line, "{voice:?}");
                    assert!(!line.is_empty(), "{voice:?} {i}");
                    // Any other control mark or a soft hyphen would show as a box.
                    assert!(
                        !line.chars().any(|c| c.is_control() || c == '\u{ad}'),
                        "{voice:?} {text:?}"
                    );
                }
                assert!(!all[..i].contains(text), "{voice:?} says {text:?} twice");
            }
        }
    }

    #[test]
    fn names_and_directions_fill_the_atlas_once() {
        let mut cells: Vec<u8> = (0..PAIRS)
            .flat_map(|p| [name_cell(p, false), name_cell(p, true)])
            .chain((0..YONDERS).map(yonder_cell))
            .collect();
        cells.sort_unstable();
        assert_eq!(cells, (0..STREET_ATLAS.cells() as u8).collect::<Vec<_>>());
        let voice = StreetVoice::AmericanEnglish;
        assert_eq!(street_text(voice, name_cell(0, false)), "This Way");
        assert_eq!(street_text(voice, name_cell(0, true)), "That Way");
        assert_eq!(street_text(voice, yonder_cell(0)), "Yonder");
    }

    #[test]
    fn an_atlas_cell_is_where_its_texture_coordinates_say() {
        assert_eq!(STREET_ATLAS.size(), [2048, 320]);
        assert_eq!(STREET_ATLAS.origin(9), [256, 64]);
        let (a, b) = STREET_ATLAS.uv(9);
        assert_eq!((a, b), ([0.125, 0.2], [0.25, 0.4]));
        let (_, last) = HIGHWAY_ATLAS.uv(MESSAGES as u8 - 1);
        assert_eq!(last, [1.0, 1.0]);
    }

    #[test]
    fn a_highway_message_suits_its_road() {
        for pick in (0..4000u64).map(|k| k.wrapping_mul(0x9E37_79B9_7F4A_7C15)) {
            let is = |lanes, after| usize::from(highway_message(lanes, after, pick));
            assert!(AFTER_EXIT.contains(&is(2, true)));
            assert!(AFTER_EXIT.contains(&is(4, true)));
            assert!(!MANY_LANES.contains(&is(2, false)) && !AFTER_EXIT.contains(&is(2, false)));
            assert!(!TWO_LANES.contains(&is(4, false)) && !AFTER_EXIT.contains(&is(4, false)));
        }
    }
}
