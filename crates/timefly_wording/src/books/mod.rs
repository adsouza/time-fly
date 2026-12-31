//! The books that people hold: spoofs of each region's own classics, in its own language, with a
//! picture to match on the cover (Tony, 2026-12-30: "Spoof titles with appropriate artwork,
//! localized as appropriate").
//!
//! [`cover`] picks one of those that were written by the year, and [`Binding`] tells how books
//! looked then. The shell prints a sheet ([`SHEET`]) of a shelf's covers in one binding when
//! someone nearby reads one of them.

mod titles;

use super::newspapers::shuffled;
use super::street_signs::{Atlas, StreetVoice};
use timefly_core::deep_time::YearCe;

/// A shelf's covers in one binding, a cell each. Cells past its last title are empty.
pub const SHEET: Atlas = Atlas {
    cols: 8,
    rows: 1,
    cell: [256, 384],
};

/// What is drawn on a cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Art {
    Alpaca,
    Ant,
    Banana,
    Bee,
    Beetle,
    Boat,
    Bowl,
    Bread,
    Cabbage,
    Cake,
    Camel,
    Carrot,
    Cat,
    Cheese,
    Cow,
    Crab,
    Crocodile,
    Dachshund,
    DandyCat,
    Dog,
    Donkey,
    Dromedary,
    Duck,
    Dumplings,
    Egg,
    Elephant,
    Fish,
    Fox,
    Frog,
    Glass,
    Gnome,
    Goat,
    Grapes,
    Hen,
    Kittens,
    Lizard,
    Mitten,
    Monkey,
    Moon,
    Mosquito,
    Mouse,
    Noodles,
    Octopus,
    Olives,
    Orange,
    Owl,
    Pancakes,
    Pear,
    Peas,
    Pie,
    Pig,
    Pigeon,
    Pillow,
    Pot,
    Potato,
    Pudding,
    Pumpkin,
    Rabbit,
    Sausage,
    Sheep,
    Simit,
    Skunk,
    SleepyCat,
    Snail,
    Sock,
    Spoon,
    Strawberry,
    Teacup,
    Teapot,
    Turtle,
    Umbrella,
    Watermelon,
    Whale,
    Windmill,
    Yarn,
}

impl Art {
    pub const ALL: [Self; 75] = [
        Self::Alpaca,
        Self::Ant,
        Self::Banana,
        Self::Bee,
        Self::Beetle,
        Self::Boat,
        Self::Bowl,
        Self::Bread,
        Self::Cabbage,
        Self::Cake,
        Self::Camel,
        Self::Carrot,
        Self::Cat,
        Self::Cheese,
        Self::Cow,
        Self::Crab,
        Self::Crocodile,
        Self::Dachshund,
        Self::DandyCat,
        Self::Dog,
        Self::Donkey,
        Self::Dromedary,
        Self::Duck,
        Self::Dumplings,
        Self::Egg,
        Self::Elephant,
        Self::Fish,
        Self::Fox,
        Self::Frog,
        Self::Glass,
        Self::Gnome,
        Self::Goat,
        Self::Grapes,
        Self::Hen,
        Self::Kittens,
        Self::Lizard,
        Self::Mitten,
        Self::Monkey,
        Self::Moon,
        Self::Mosquito,
        Self::Mouse,
        Self::Noodles,
        Self::Octopus,
        Self::Olives,
        Self::Orange,
        Self::Owl,
        Self::Pancakes,
        Self::Pear,
        Self::Peas,
        Self::Pie,
        Self::Pig,
        Self::Pigeon,
        Self::Pillow,
        Self::Pot,
        Self::Potato,
        Self::Pudding,
        Self::Pumpkin,
        Self::Rabbit,
        Self::Sausage,
        Self::Sheep,
        Self::Simit,
        Self::Skunk,
        Self::SleepyCat,
        Self::Snail,
        Self::Sock,
        Self::Spoon,
        Self::Strawberry,
        Self::Teacup,
        Self::Teapot,
        Self::Turtle,
        Self::Umbrella,
        Self::Watermelon,
        Self::Whale,
        Self::Windmill,
        Self::Yarn,
    ];
}

/// A book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Title {
    /// The year of the book it spoofs, before which nobody could read it.
    pub from: i32,
    /// Scripts that would break in the middle of a word say where their second line starts.
    pub title: &'static str,
    pub author: &'static str,
    pub art: Art,
}

const fn t(from: i32, title: &'static str, author: &'static str, art: Art) -> Title {
    Title {
        from,
        title,
        author,
        art,
    }
}

/// The books of one language and region.
struct Shelf {
    titles: &'static [Title],
}

/// How books are bound and decorated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Binding {
    /// Brown leather, tooled in gold.
    Leather,
    /// Coloured cloth, stamped in gold.
    Cloth,
    /// A paper jacket in two or three flat colours.
    Jacket,
    /// Printed in full colour.
    Colour,
}

impl Binding {
    pub const ALL: [Self; 4] = [Self::Leather, Self::Cloth, Self::Jacket, Self::Colour];

    /// How most books in people's hands in `year` are bound. Rounded: publishers' cloth came in
    /// about 1830, pictures on jackets after the first world war.
    pub fn of(year: YearCe) -> Self {
        match year.0 {
            ..1830.0 => Self::Leather,
            ..1915.0 => Self::Cloth,
            ..1960.0 => Self::Jacket,
            _ => Self::Colour,
        }
    }

    /// The colours (sRGB) that its boards come in.
    fn boards(self) -> [[u8; 3]; 8] {
        let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        match self {
            Self::Leather => [
                0x5a3220, 0x43291c, 0x5b2320, 0x3d3a24, 0x6b4226, 0x38261f, 0x4e2f27, 0x2f3630,
            ],
            Self::Cloth => [
                0x1f4a3a, 0x7a2326, 0x1f3a5c, 0x5a3a1e, 0x4a2748, 0x2c4c50, 0x6b2f1c, 0x34401f,
            ],
            Self::Jacket => [
                0xd9a441, 0x3f7f78, 0xc9553a, 0xe6d7b0, 0x55708f, 0x9aa35a, 0xd8a08a, 0x8c4a52,
            ],
            Self::Colour => [
                0xe0483e, 0x1f7fb8, 0xf2b632, 0x2f9a6a, 0x7a4fa3, 0xef7f3a, 0x15807e, 0xd9517f,
            ],
        }
        .map(rgb)
    }
}

/// What a sheet has on it that people hold to read, or shops lay out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Print {
    /// A press's names and headlines ([`super::newspapers::SHEET`]).
    News(StreetVoice),
    /// A shelf's covers ([`SHEET`]).
    Covers(StreetVoice, Binding),
}

/// The cells of the books on `voice`'s shelf that were written by `year`.
pub fn written(voice: StreetVoice, year: YearCe) -> Vec<u8> {
    let all = titles::of(voice).titles.iter().enumerate();
    all.filter(|(_, book)| YearCe(f64::from(book.from)) <= year)
        .map(|(cell, _)| cell as u8)
        .collect()
}

/// The cell of a book from `voice`'s shelf that someone could read in `year`, none if they had
/// not written any yet. `pick` is any number, and neighbours don't pick alike.
pub fn cover(voice: StreetVoice, year: YearCe, pick: u64) -> Option<u8> {
    let written = written(voice, year);
    let nth = (shuffled(pick) >> 32) as usize % written.len().max(1);
    written.get(nth).copied()
}

/// The book whose cover cell `cell` of `voice`'s sheets has.
pub fn book(voice: StreetVoice, cell: u8) -> Option<&'static Title> {
    titles::of(voice).titles.get(usize::from(cell))
}

/// The colour (sRGB) of the boards of that book.
pub fn board(voice: StreetVoice, cell: u8, binding: Binding) -> [u8; 3] {
    binding.boards()[(voice as usize * 3 + usize::from(cell)) % 8]
}

/// Where a cell is on the sheet: the texture coordinates of the corners from the upper left one
/// round by the right.
pub fn corners(cell: u8) -> [[f32; 2]; 4] {
    let ([left, top], [right, foot]) = SHEET.uv(cell);
    [[left, top], [right, top], [right, foot], [left, foot]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_book_is_whole_and_only_on_one_shelf() {
        let (mut said, mut drawn) = (BTreeSet::new(), BTreeSet::new());
        for voice in StreetVoice::all() {
            let titles = titles::of(voice).titles;
            assert!((6..=SHEET.cells()).contains(&titles.len()), "{voice:?}");
            assert!(titles.is_sorted_by_key(|book| book.from), "{voice:?}");
            for (cell, book) in titles.iter().enumerate() {
                assert_eq!(super::book(voice, cell as u8), Some(book));
                assert!(said.insert(book.title), "{:?} is there twice", book.title);
                drawn.insert(book.art);
                for line in book.title.split('\n').chain([book.author]) {
                    let clean = !line.is_empty() && line.trim() == line;
                    let odd = line.chars().any(|c| c.is_control() || c == '\u{ad}');
                    assert!(clean && !odd, "{voice:?} {line:?}");
                }
            }
            assert_eq!(super::book(voice, titles.len() as u8), None);
        }
        assert!(drawn.into_iter().eq(Art::ALL), "a picture is on no book");
    }

    /// Nobody reads what isn't written, and nearly everyone has something to read once papers and
    /// books are in ordinary homes.
    #[test]
    fn a_book_suits_its_year() {
        for (voice, year) in StreetVoice::all().flat_map(|v| [1776, 1929, 2026].map(|y| (v, y))) {
            let at = YearCe(f64::from(year));
            let picks = (0..200).filter_map(|pick| cover(voice, at, pick));
            let seen: BTreeSet<u8> = picks.collect();
            for &cell in &seen {
                assert!(book(voice, cell).is_some_and(|book| book.from <= year));
            }
            let least = match year {
                2026 => titles::of(voice).titles.len(),
                1929 => 3,
                _ => usize::from(voice != StreetVoice::Swahili),
            };
            assert!(seen.len() >= least, "{voice:?} {year}: {seen:?}");
        }
        assert_eq!(cover(StreetVoice::Swahili, YearCe(1700.0), 5), None);
    }

    #[test]
    fn americans_read_moby_duck_once_he_is_written() {
        let voice = StreetVoice::AmericanEnglish;
        let read = |year: f64| {
            (0..100).any(|pick| {
                let cell = cover(voice, YearCe(year), pick);
                cell.and_then(|c| book(voice, c))
                    .is_some_and(|b| b.title == "Moby Duck")
            })
        };
        assert!(!read(1776.0) && read(1857.0) && read(2026.0));
    }

    #[test]
    fn books_are_bound_as_in_their_time() {
        let of = |year: f64| Binding::of(YearCe(year));
        let stops = [1776.0, 1857.0, 1929.0, 2026.0].map(of);
        assert_eq!(stops, Binding::ALL);
        // Books beside each other are of different colours.
        for (voice, binding) in StreetVoice::all().flat_map(|v| Binding::ALL.map(|b| (v, b))) {
            let boards: BTreeSet<_> = (0..8).map(|cell| board(voice, cell, binding)).collect();
            assert_eq!(boards.len(), 8);
        }
    }

    #[test]
    fn a_cover_is_a_cell_of_the_sheet() {
        assert_eq!(SHEET.size(), [2048, 384]);
        assert_eq!(
            corners(2),
            [[0.25, 0.0], [0.375, 0.0], [0.375, 1.0], [0.25, 1.0]]
        );
    }
}
