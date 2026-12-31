//! Posters for the world's landmarks, as a tourist board would have them, which the LinkNYC
//! kiosks show for those the fly has not been to yet (Tony, 2026-12-29: "The PSA for landmarks
//! should have the flavor of tourism board ads").
//!
//! A poster is for a whole landmark, not for its parts, and for one that no longer stands too: the
//! fly can go back to when it did.

mod lines;

use std::sync::LazyLock;

use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::discoveries::Find;
use timefly_core::geo::latlon_to_geo;
use timefly_core::landmarks::standing_at;
use timefly_core::landmarks::table::{Entry, Stage, State, shipped};
use timefly_core::landmarks::types::LandmarkType;
use timefly_core::settlement::city::nearest_city_km;

/// A landmark's poster.
#[derive(Clone, Debug)]
pub struct Poster {
    pub entry: &'static Entry,
    /// What a visit to it counts as.
    pub find: Find,
    /// The stage it is pictured in: today's, or for one that no longer stands its last whole one.
    pub stage: &'static Stage,
    /// Where it is, and what the board there says of the place.
    pub place: &'static str,
    pub motto: &'static str,
    /// What the board says of the landmark.
    pub line: &'static str,
    /// When it can be seen.
    pub open: String,
}

/// A number fixed by `text`.
fn draw(text: &str) -> usize {
    let mixed = |h: u32, b: u8| (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    let h = text.bytes().fold(0x811c_9dc5, mixed);
    (h ^ h >> 15) as usize
}

fn found<T: Copy>(list: &[(&str, T)], id: &str) -> Option<T> {
    list.iter().find(|(name, _)| *name == id).map(|(_, v)| *v)
}

/// The place at the head of `entry`'s poster, and its board's motto: its country, or its city in
/// the United States, which has so many of them.
fn place(entry: &Entry) -> (&'static str, &'static str) {
    let anywhere = lines::ANYWHERE[draw(&entry.id) % lines::ANYWHERE.len()];
    let board = |name: &str| {
        let own = lines::COUNTRIES
            .iter()
            .find(|(_, printed, _)| *printed == name);
        own.map_or(anywhere, |(.., motto)| motto)
    };
    if let Some(head) = found(lines::HEADED, &entry.id) {
        return (head, board(head));
    }
    let [lat, lon] = entry.anchor;
    let now = YearCe::PRESENT;
    let Some((city, country, away_km)) = nearest_city_km(latlon_to_geo(lat, lon), now) else {
        return ("The World", anywhere);
    };
    if country == "United States of America" && away_km < CITY_KM {
        let motto = if city == "New York" {
            lines::NEW_YORK
        } else {
            anywhere
        };
        return (city, motto);
    }
    let printed = lines::COUNTRIES.iter().find(|(name, ..)| *name == country);
    printed.map_or((country, anywhere), |(_, name, motto)| (*name, *motto))
}

/// How far (km) from an American city's middle its landmarks may be.
const CITY_KM: f64 = 45.0;

fn line(entry: &Entry) -> &'static str {
    let id = entry.id.as_str();
    if lines::SOLEMN.contains(&id) {
        return lines::REMEMBER;
    }
    let of_type = lines::by_type(LandmarkType::of(entry));
    found(lines::KNOWN, id).unwrap_or_else(|| of_type[draw(id) % of_type.len()])
}

fn printed(year: CalendarYear) -> String {
    match year.get() {
        year @ ..=0 => format!("{} BCE", 1 - year),
        year => format!("{year}"),
    }
}

/// The stage to show of `entry`, and when it can be seen in it.
fn seen(entry: &'static Entry) -> Option<(&'static Stage, String)> {
    // While it was going up there was nothing to come for yet.
    let up = |s: &&Stage| s.state != State::Begun;
    let first = entry.stages.iter().find(up).or(entry.stages.first())?;
    let last = entry.stages.last()?;
    let lost = |s: &Stage| matches!(s.state, State::Gone | State::Destroyed | State::Moved);
    if !lost(last) {
        if lines::SOLEMN.contains(&entry.id.as_str()) {
            return Some((last, String::new()));
        }
        let open = match found(lines::OPENED, &entry.id).unwrap_or(first.from.get()) {
            year if year > 0 => format!("Open since {year}"),
            _ => format!("Here since {}", printed(first.from)),
        };
        return Some((last, open));
    }
    let whole = |s: &&Stage| !lost(s) && !matches!(s.state, State::Begun | State::Ruined);
    let shown = entry.stages.iter().rposition(|s| whole(&s))?;
    let stage = &entry.stages[shown];
    let from = printed(first.from);
    let to = printed(entry.stages[shown + 1].from);
    Some((stage, format!("See it from {from} to {to}")))
}

impl Poster {
    /// Whether it is of a place of mourning, where nobody makes jokes.
    pub fn solemn(&self) -> bool {
        lines::SOLEMN.contains(&self.entry.id.as_str())
    }

    /// All that the picture shows, each in its stage of the same time: the landmark itself and then
    /// what is recorded as a part of it (the Kremlin's towers and walls).
    pub fn parts(&self) -> Vec<(&'static Entry, &'static Stage)> {
        let now = self.entry.stages.last() == Some(self.stage);
        let year = if now {
            CalendarYear::PRESENT
        } else {
            self.stage.from
        };
        let parts = shipped().entries.iter();
        let parts = parts.filter(|e| e.part_of.as_ref() == Some(&self.entry.id));
        let parts = parts.filter_map(|e| Some((e, standing_at(e, year.age())?)));
        std::iter::once((self.entry, self.stage))
            .chain(parts)
            .collect()
    }

    /// The poster of the whole landmark `entry`; `None` when it was never whole.
    fn of(entry: &'static Entry, find: Find) -> Option<Self> {
        let (stage, open) = seen(entry)?;
        let (place, motto) = place(entry);
        Some(Self {
            entry,
            find,
            stage,
            place,
            motto,
            line: line(entry),
            open,
        })
    }
}

/// The landmarks that have posters, the best-known first.
fn landmarks() -> &'static [(&'static Entry, Find)] {
    static ALL: LazyLock<Vec<(&'static Entry, Find)>> = LazyLock::new(|| {
        let whole = |e: &&Entry| e.part_of.is_none() && !lines::NO_POSTER.contains(&e.id.as_str());
        let mut all: Vec<_> = shipped()
            .entries
            .iter()
            .filter(whole)
            .filter(|e| seen(e).is_some())
            .filter_map(|e| Some((e, Find::landmark(e)?)))
            .collect();
        all.sort_by_key(|(e, _)| e.rank);
        all
    });
    &ALL
}

/// Every poster, the best-known landmarks first.
pub fn all() -> impl Iterator<Item = Poster> {
    let landmarks = landmarks().iter();
    landmarks.filter_map(|(entry, find)| Poster::of(entry, *find))
}

/// How many of the best-known landmarks have every other poster.
const FAMOUS: usize = 140;

/// The `k`th poster in turn, of the landmarks that are `wanted`: every other one is of a landmark that
/// everybody knows, while there are any. `None` once none is wanted.
pub fn in_turn(k: usize, wanted: impl Fn(Find) -> bool) -> Option<Poster> {
    let all = landmarks();
    let (famous, others) = all.split_at(FAMOUS.min(all.len()));
    let first = if k.is_multiple_of(2) {
        [famous, others]
    } else {
        [others, famous]
    };
    let (entry, find) = first.into_iter().find_map(|list| {
        // A step that shares no divisor with the list's length goes to each of them once.
        let step = stride(list.len());
        let from = (k / 2).wrapping_mul(step);
        let spot = |i: usize| list[from.wrapping_add(i * step) % list.len()];
        (0..list.len()).map(spot).find(|(_, find)| wanted(*find))
    })?;
    Poster::of(entry, find)
}

fn stride(len: usize) -> usize {
    let shares = |a: usize| {
        let (mut a, mut b) = (a, len);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a != 1
    };
    let near = len * 5 / 13 + 1;
    (near..).find(|&n| !shares(n)).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_landmark_the_tally_names_has_a_poster_but_the_jail() {
        let all = landmarks();
        assert!(all.len() > 1_700, "{}", all.len());
        for (entry, find) in all {
            let poster = Poster::of(entry, *find).expect("a poster");
            assert!(poster.entry.part_of.is_none());
            for text in [poster.place, poster.motto, poster.line] {
                assert!((3..=52).contains(&text.chars().count()), "{text}");
            }
            assert!(!poster.entry.id.contains("rikers"));
        }
        assert!(all.is_sorted_by_key(|(e, _)| e.rank));
    }

    #[test]
    fn the_lines_are_for_landmarks_of_the_table() {
        let has = |id: &str| shipped().entries.iter().any(|e| e.id == id);
        let known = lines::KNOWN.iter().map(|(id, _)| *id);
        let headed = lines::HEADED.iter().map(|(id, _)| *id);
        let listed = lines::SOLEMN.iter().chain(lines::NO_POSTER).copied();
        for id in known.chain(headed).chain(listed) {
            assert!(has(id), "{id}");
        }
        let known = |id: &&str| found(lines::KNOWN, id).is_some();
        assert_eq!(lines::SOLEMN.iter().find(|id| known(id)), None);
    }

    fn poster(id: &str) -> Poster {
        let of = landmarks().iter().find(|(e, _)| e.id == id);
        of.and_then(|(e, find)| Poster::of(e, *find)).expect(id)
    }

    #[test]
    fn a_poster_has_its_places_board_and_when_to_come() {
        let khufu = poster("giza-khufu");
        assert_eq!([khufu.place, khufu.line], ["Egypt", "Built to last. Did."]);
        assert!(khufu.open.starts_with("Here since 2"), "{}", khufu.open);
        assert!(khufu.open.ends_with("BCE"));
        let eiffel = poster("eiffel-tower");
        assert_eq!([eiffel.place, &eiffel.open], ["France", "Open since 1889"]);
        let empire = poster("empire-state-building");
        assert_eq!(
            [empire.place, &empire.open],
            ["New York", "Open since 1931"]
        );
        assert_eq!(
            poster("washingtondc-vietnam-veterans-memorial").line,
            lines::REMEMBER
        );
    }

    #[test]
    fn what_stood_there_first_is_not_its_opening() {
        for &(id, year) in lines::OPENED {
            let (entry, _) = landmarks().iter().find(|(e, _)| e.id == id).expect(id);
            assert!(entry.stages.iter().any(|s| s.from.get() == year), "{id}");
        }
    }

    #[test]
    fn what_is_gone_is_shown_as_it_stood() {
        for id in [
            "bamiyan-buddhas",
            "colossus-of-rhodes",
            "crossing-old-london",
        ] {
            let gone = poster(id);
            assert!(gone.stage.state.has_footprint(), "{id}");
            assert!(gone.open.starts_with("See it from "), "{}", gone.open);
        }
        let giant = poster("colossus-of-rhodes").open;
        assert!(giant.ends_with("to 226 BCE"), "{giant}");
    }

    #[test]
    fn each_wanted_landmark_has_its_turn() {
        let all = landmarks();
        let mut seen: Vec<&str> = (0..2 * all.len())
            .filter_map(|k| in_turn(k, |_| true))
            .map(|p| p.entry.id.as_str())
            .collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), all.len());
        let first = in_turn(0, |_| true).unwrap();
        let next = in_turn(0, |f| f != first.find).unwrap();
        assert_ne!(first.entry.id, next.entry.id);
        assert!(in_turn(3, |_| false).is_none());
        // The last one left has every turn.
        let last = poster("giza-sphinx").find;
        let turn = |k| in_turn(k, |f| f == last).map(|p| p.find);
        assert!((0..9).all(|k| turn(k) == Some(last)));
    }
}
