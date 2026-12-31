//! What the newspapers say that people hold: made-up papers with funny headlines, each region's in
//! its own language and with its own jokes (Tony, 2026-12-30: "Florida man bites talking dog").
//!
//! [`press`] tells who prints the papers of a place, [`edition`] picks one of theirs at random,
//! and [`text`] says what a cell of a press's sheet has on it ([`SHEET`]). The shell letters each
//! press's sheet when someone nearby holds one of its papers.

mod words;

use crate::street_signs::{Atlas, StreetVoice, spoken};
use timefly_core::deep_time::YearCe;
use timefly_core::geo::GeoDir;

/// The headlines of each press; the last four tell of a dragonfly, the player's, that comes from
/// nowhere or vanishes before people's eyes (Tony, 2026-12-31).
pub const HEADLINES: usize = 14;

/// A press's sheet: a cell for each headline, then one for the name of its broadsheet and one for
/// that of its tabloid.
pub const SHEET: Atlas = Atlas {
    cols: 4,
    rows: 4,
    cell: [512, 192],
};
const _: () = assert!(SHEET.cells() == HEADLINES + 2);

/// How far down its cell a paper's name starts and ends, in shares of the cell.
pub const NAME_BAND: [f32; 2] = [0.25, 0.75];

/// The papers of one language and region.
struct Press {
    /// From when on people there had them in their homes. Rounded, from general knowledge: the
    /// first papers are often older, and few people saw them.
    from: i32,
    /// The names of the broadsheet and of the tabloid.
    names: [&'static str; 2],
    /// Each with the year before which its joke makes no sense, 0 for none. Scripts that would
    /// break in the middle of a word say where their second line starts.
    headlines: [(i32, &'static str); HEADLINES],
}

/// Who prints the papers that people at `geo` read in `year`; `None` where and when they have none.
pub fn press(geo: GeoDir, year: YearCe) -> Option<StreetVoice> {
    let voice = spoken(geo, year)?;
    (year >= YearCe(f64::from(words::of(voice).from))).then_some(voice)
}

/// The cells of what one paper has on its pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edition {
    pub name: u8,
    /// The headline on the front page, and another one inside.
    pub front: u8,
    pub inside: u8,
}

/// One of the papers that `voice` could print in `year`: `pick` is any number, and neighbours
/// don't pick alike.
pub fn edition(voice: StreetVoice, year: YearCe, tabloid: bool, pick: u64) -> Edition {
    let all = &words::of(voice).headlines;
    let fits = |&k: &usize| YearCe(f64::from(all[k].0)) <= year;
    let count = (0..HEADLINES).filter(fits).count().max(1);
    let mixed = shuffled(pick);
    let roll = |shift: u32, of: usize| (mixed >> shift) as u32 as usize % of.max(1);
    let front = roll(32, count);
    let inside = (front + 1 + roll(8, count - 1)) % count;
    let cell = |nth: usize| (0..HEADLINES).filter(fits).nth(nth).unwrap_or(0) as u8;
    Edition {
        name: name_cell(tabloid),
        front: cell(front),
        inside: cell(inside),
    }
}

/// `pick` with its bits shuffled, so that neighbours are far apart.
pub(super) fn shuffled(pick: u64) -> u64 {
    let mixed = (pick ^ pick >> 31).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (mixed ^ mixed >> 29).wrapping_mul(0xBF58_476D_1CE4_E5B9)
}

/// The cell of the name of a press's broadsheet or its tabloid.
pub fn name_cell(tabloid: bool) -> u8 {
    (HEADLINES + usize::from(tabloid)) as u8
}

/// Where a cell's words are on the sheet: the texture coordinates of the corners from the upper
/// left one round by the right.
pub fn corners(cell: u8) -> [[f32; 2]; 4] {
    let ([left, top], [right, foot]) = SHEET.uv(cell);
    let [top, foot] = if usize::from(cell) < HEADLINES {
        [top, foot]
    } else {
        NAME_BAND.map(|share| top + (foot - top) * share)
    };
    [[left, top], [right, top], [right, foot], [left, foot]]
}

/// What cell `cell` of `voice`'s sheet says.
pub fn text(voice: StreetVoice, cell: u8) -> &'static str {
    let (words, cell) = (words::of(voice), usize::from(cell) % SHEET.cells());
    match words.headlines.get(cell) {
        Some(headline) => headline.1,
        None => words.names[cell - HEADLINES],
    }
}

/// Whether `voice`'s papers open from the right, as their pages are written.
pub fn opens_from_right(voice: StreetVoice) -> bool {
    use StreetVoice as V;
    matches!(
        voice,
        V::Arabic | V::Persian | V::Japanese | V::ChineseTraditional
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::latlon_to_geo;

    fn cells() -> impl Iterator<Item = u8> {
        0..SHEET.cells() as u8
    }

    #[test]
    fn every_press_has_its_own_clean_words() {
        let mut said = std::collections::BTreeSet::new();
        for (voice, cell) in StreetVoice::all().flat_map(|v| cells().map(move |c| (v, c))) {
            let text = text(voice, cell);
            let lines: Vec<&str> = text.split('\n').collect();
            assert!(lines.len() <= 2, "{voice:?} {text:?}");
            for line in lines {
                assert!(
                    !line.is_empty() && line.trim() == line,
                    "{voice:?} {text:?}"
                );
                let odd = line.chars().any(|c| c.is_control() || c == '\u{ad}');
                assert!(!odd, "{voice:?} {text:?}");
            }
            // The Danes', the Swedes' and others' tabloids all buzz.
            let headline = usize::from(cell) < HEADLINES;
            assert!(!headline || said.insert(text), "{text:?} is said twice");
        }
    }

    /// A press has something to print from its first year on.
    #[test]
    fn a_headline_suits_its_year() {
        for voice in StreetVoice::all() {
            let words = words::of(voice);
            for year in [words.from, 1857, 1929, 2026] {
                if year < words.from {
                    continue;
                }
                let mut seen = std::collections::BTreeSet::new();
                for pick in 0..400 {
                    let paper = edition(voice, YearCe(f64::from(year)), false, pick);
                    for cell in [paper.front, paper.inside] {
                        let (from, text) = words.headlines[usize::from(cell)];
                        assert!(from <= year, "{voice:?} {year}: {text:?}");
                    }
                    assert_ne!(paper.front, paper.inside);
                    seen.insert(paper.front);
                }
                assert!(seen.len() >= 5, "{voice:?} {year}: {}", seen.len());
            }
        }
    }

    #[test]
    fn neighbours_read_different_headlines() {
        let year = YearCe(2026.0);
        let picks = |k: u64| edition(StreetVoice::AmericanEnglish, year, true, k).front;
        let alike = (0..1000).filter(|k| picks(*k) == picks(k + 1)).count();
        assert!(alike < 200, "{alike}");
        let florida = (0..1000).filter(|k| picks(*k) == 0).count();
        assert!((50..200).contains(&florida), "{florida}");
        assert_eq!(
            text(StreetVoice::AmericanEnglish, 0),
            "Florida Man Bites Talking Dog"
        );
    }

    #[test]
    fn each_region_reads_its_own_papers_once_it_has_them() {
        use StreetVoice::*;
        for (city, lat, lon, year, want) in [
            ("New York", 40.71, -74.01, 1776.0, Some(AmericanEnglish)),
            ("New York", 40.71, -74.01, 1526.0, None),
            ("London", 51.51, -0.13, 1776.0, Some(BritishEnglish)),
            ("London", 51.51, -0.13, 1526.0, None),
            ("Montreal", 45.50, -73.57, 1991.0, Some(QuebecFrench)),
            ("Tokyo", 35.68, 139.76, 1857.0, None),
            ("Tokyo", 35.68, 139.76, 1929.0, Some(Japanese)),
            ("Cairo", 30.04, 31.24, 1929.0, Some(Arabic)),
            ("Beijing", 39.90, 116.41, 1991.0, Some(ChineseSimplified)),
            ("Rome", 41.89, 12.49, 100.0, None),
        ] {
            let read = press(latlon_to_geo(lat, lon), YearCe(year));
            assert_eq!(read, want, "{city} in {year}");
        }
    }

    #[test]
    fn the_names_have_the_last_cells() {
        let voice = StreetVoice::AmericanEnglish;
        assert_eq!(text(voice, name_cell(false)), "THE DAILY FLY");
        assert_eq!(text(voice, name_cell(true)), "BUZZ");
        assert_eq!(SHEET.size(), [2048, 768]);
        assert_eq!(corners(5)[0], [0.25, 0.25]);
        // The middle half of the last row.
        let [a, _, c, _] = corners(name_cell(true));
        let near = |v: f32, want: f32| (v - want).abs() < 1e-6;
        assert!(near(a[1], 13.0 / 16.0) && near(c[1], 15.0 / 16.0) && near(c[0], 1.0));
    }
}
