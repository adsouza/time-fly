//! Cable railways (funiculars and San Francisco's cable cars): the line table and when each
//! line runs. `data/railways/cable.bin`, baked by `tools/bakers/bake_cable_rail.py`.
use crate::deep_time::CalendarYear;

const DATA: &[u8] = include_bytes!("../../../../data/railways/cable.bin");

/// How a line's cars are hauled and look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Funicular,
    California,
    Mason,
    Hyde,
}

/// One line: its two directions as table points (latitude and longitude in 1e-7 degrees, then
/// a byte; [`super::local`] places them).
pub struct Line {
    pub id: u32,
    pub opened: u16,
    pub kind: Kind,
    pub out: &'static [[u8; 9]],
    pub back: &'static [[u8; 9]],
}

/// Every line in the table. The table is compiled in and checked by its tests.
pub fn lines() -> impl Iterator<Item = Line> {
    let mut data = DATA;
    std::iter::from_fn(move || {
        if data.is_empty() {
            return None;
        }
        let (header, rest) = data.split_at(11);
        let word = |i| u16::from_le_bytes([header[i], header[i + 1]]);
        let (out, rest) = rest.split_at(9 * usize::from(word(7)));
        let (back, rest) = rest.split_at(9 * usize::from(word(9)));
        data = rest;
        Some(Line {
            id: u32::from_le_bytes(header[..4].try_into().unwrap()),
            opened: word(4),
            kind: match header[6] {
                0 => Kind::Funicular,
                1 => Kind::California,
                2 => Kind::Mason,
                3 => Kind::Hyde,
                _ => unreachable!("unknown cable railway type"),
            },
            out: out.as_chunks::<9>().0,
            back: back.as_chunks::<9>().0,
        })
    })
}

impl Line {
    /// Whether the line runs in `year` ([`super::open`]).
    pub fn runs(&self, year: CalendarYear) -> bool {
        super::open(self.opened, year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_runs_at_the_present_and_dated_ones_from_their_opening() {
        let mut ids = std::collections::BTreeSet::new();
        for l in lines() {
            assert!(ids.insert(l.id));
            assert!(l.runs(CalendarYear::PRESENT));
            assert!(!l.out.is_empty());
            if l.opened == 0 {
                assert!(!l.runs(CalendarYear::PRESENT - 1));
            } else {
                assert!(!l.runs(CalendarYear(i32::from(l.opened) - 1)));
                assert!(l.runs(CalendarYear(i32::from(l.opened))));
            }
        }
        assert_eq!(ids.len(), 650);
    }
}
