//! The saved record of what the fly has seen, and the tally made from it.
//!
//! One line of JSON for each sighting: what, when (UTC), where the fly was, the date in the game
//! and, for a landmark, when the fly went inside. New lines go at the end, so saving costs
//! nothing as the record grows and two games running at once lose nothing. A line for a sighting
//! already saved (the same kind and time) replaces it: the visit that then went inside.

use super::kinds::{Find, Section, kinds};
use crate::deep_time::YearsBp;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// One encounter with one kind of thing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sighting {
    /// The kind's id ([`super::Kind::id`]).
    pub find: String,
    /// When it began, RFC 3339 in UTC.
    pub at: String,
    /// Where the fly was (degrees, in the date's own frame), and how high above the sea (m).
    pub lat: f64,
    pub lon: f64,
    pub altitude_m: f64,
    /// The date in the game, in years before present.
    #[serde(rename = "years_bp")]
    pub age: YearsBp,
    /// For a landmark: when the fly went inside, if it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entered: Option<String>,
    /// How many sightings this stands for: more than one once [`Journal::fold`] has put the
    /// oldest together.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub times: u32,
}

fn one() -> u32 {
    1
}

fn is_one(times: &u32) -> bool {
    *times == 1
}

impl Sighting {
    /// Its line in the record, with the line's end.
    pub fn line(&self) -> String {
        let json = serde_json::to_string(self).expect("numbers and strings serialise");
        json + "\n"
    }

    /// Whether this amends a sighting saved before it: a visit under way that then went inside.
    pub fn amends(&self) -> bool {
        self.entered.as_ref().is_some_and(|t| *t != self.at)
    }
}

/// The whole record, as read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Journal {
    /// The sightings, in the order they were saved.
    pub sightings: Vec<Sighting>,
    /// Lines this build cannot read, kept as they are.
    pub unread: Vec<String>,
}

impl Journal {
    pub fn parse(text: &str) -> Journal {
        let mut journal = Journal::default();
        let mut place: HashMap<(String, String), usize> = HashMap::new();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(sighting) = serde_json::from_str::<Sighting>(line) else {
                journal.unread.push(line.into());
                continue;
            };
            let key = (sighting.find.clone(), sighting.at.clone());
            match place.get(&key) {
                Some(&i) => journal.sightings[i] = sighting,
                None => {
                    place.insert(key, journal.sightings.len());
                    journal.sightings.push(sighting);
                }
            }
        }
        journal
    }

    pub fn text(&self) -> String {
        let unread = self.unread.iter().map(|l| format!("{l}\n"));
        unread
            .chain(self.sightings.iter().map(Sighting::line))
            .collect()
    }

    /// Keeps the newest `keep` sightings and puts the older ones of each kind at each date in the
    /// game into one, which has the first one's time and place and counts for them all. For a store of limited size
    /// (a browser's). Returns whether anything changed.
    pub fn fold(&mut self, keep: usize) -> bool {
        let Some(old) = self.sightings.len().checked_sub(keep).filter(|&n| n > 0) else {
            return false;
        };
        let newest = self.sightings.split_off(old);
        let mut folded: Vec<Sighting> = Vec::new();
        let mut place: HashMap<(String, u64), usize> = HashMap::new();
        for sighting in self.sightings.drain(..) {
            let key = (sighting.find.clone(), sighting.age.0.to_bits());
            match place.get(&key) {
                Some(&i) => {
                    folded[i].times = folded[i].times.saturating_add(sighting.times);
                    folded[i].entered = folded[i].entered.take().or(sighting.entered);
                }
                None => {
                    place.insert(key, folded.len());
                    folded.push(sighting);
                }
            }
        }
        let shrank = folded.len() < old;
        self.sightings = folded;
        self.sightings.extend(newest);
        shrank
    }
}

/// How often a kind has been seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub times: u32,
    /// At how many different dates in the game.
    pub dates: u32,
    /// For a landmark: whether the fly has ever been inside.
    pub entered: bool,
}

/// How much of a part of the tally has been found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub found: usize,
    pub of: usize,
    /// The landmarks among them the fly has been inside.
    pub entered: usize,
}

impl std::ops::AddAssign for Found {
    fn add_assign(&mut self, other: Found) {
        self.found += other.found;
        self.of += other.of;
        self.entered += other.entered;
    }
}

/// How often each kind has been seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tally {
    /// By [`Find::index`].
    counts: Vec<Count>,
    /// The kinds with each date in the game they were seen at.
    dates: HashSet<(Find, u64)>,
}

impl Default for Tally {
    fn default() -> Tally {
        Tally {
            counts: vec![Count::default(); kinds().len()],
            dates: HashSet::new(),
        }
    }
}

impl Tally {
    pub fn of(journal: &Journal) -> Tally {
        let mut tally = Tally::default();
        for sighting in &journal.sightings {
            tally.add(sighting, sighting.times);
        }
        tally
    }

    /// Counts `sighting` as it happens.
    pub fn count(&mut self, sighting: &Sighting) {
        let more = if sighting.amends() { 0 } else { sighting.times };
        self.add(sighting, more);
    }

    /// Counts `sighting` as `times` more. One of a kind this build does not know is left out.
    fn add(&mut self, sighting: &Sighting, times: u32) {
        let Some(find) = Find::by_id(&sighting.find) else {
            return;
        };
        let new_date = self.dates.insert((find, sighting.age.0.to_bits()));
        let count = &mut self.counts[find.index()];
        count.dates += u32::from(new_date);
        count.times = count.times.saturating_add(times);
        count.entered |= sighting.entered.is_some();
    }

    pub fn get(&self, find: Find) -> Count {
        self.counts[find.index()]
    }

    /// How much of `section` has been found.
    pub fn found_in(&self, section: Section) -> Found {
        let mut out = Found::default();
        for (_, count) in self.section(section) {
            out += Found {
                found: usize::from(count.times > 0),
                of: 1,
                entered: usize::from(count.entered),
            };
        }
        out
    }

    /// The names and counts of what has been seen in `section`, by name.
    pub fn seen_in(&self, section: Section) -> Vec<(&'static str, Count)> {
        let mut seen: Vec<_> = self
            .section(section)
            .filter(|(_, count)| count.times > 0)
            .collect();
        seen.sort_by_key(|(name, _)| name.to_lowercase());
        seen
    }

    fn section(&self, section: Section) -> impl Iterator<Item = (&'static str, Count)> {
        kinds()
            .iter()
            .zip(&self.counts)
            .filter(move |(kind, _)| kind.section == section)
            .map(|(kind, count)| (kind.name.as_str(), *count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::types::LandmarkType;

    fn sighting(find: &str, second: u32) -> Sighting {
        Sighting {
            find: find.into(),
            at: format!("2026-12-23T01:30:{second:02}.000Z"),
            lat: 27.17515,
            lon: 78.04213,
            altitude_m: 180.0,
            age: YearsBp(100.0),
            entered: None,
            times: 1,
        }
    }

    #[test]
    fn a_line_holds_the_time_the_place_and_the_games_date() {
        assert_eq!(
            sighting("animal/lion", 6).line(),
            "{\"find\":\"animal/lion\",\"at\":\"2026-12-23T01:30:06.000Z\",\"lat\":27.17515,\
             \"lon\":78.04213,\"altitude_m\":180.0,\"years_bp\":100.0}\n"
        );
    }

    #[test]
    fn a_visit_that_goes_inside_replaces_its_line_and_unknown_lines_stay() {
        let visit = sighting("landmark/taj-mahal", 1);
        let inside = Sighting {
            entered: Some("2026-12-23T01:30:09.000Z".into()),
            ..visit.clone()
        };
        let lion = sighting("animal/lion", 2);
        let newer = sighting("animal/unicorn", 3);
        let text = [
            visit.line(),
            lion.line(),
            "{\"find\": 7}\n\n".into(),
            newer.line(),
            inside.line(),
        ]
        .concat();
        let journal = Journal::parse(&text);
        assert_eq!(
            journal.sightings,
            [inside.clone(), lion.clone(), newer.clone()]
        );
        assert_eq!(journal.unread, ["{\"find\": 7}"]);
        assert_eq!(Journal::parse(&journal.text()), journal);

        let tally = Tally::of(&journal);
        let mut live = Tally::default();
        for sighting in [&visit, &lion, &newer, &inside] {
            live.count(sighting);
        }
        assert_eq!(live, tally, "counted as it happens or read back, the same");
        let tombs = Section::Landmarks(LandmarkType::Building);
        let taj = Count {
            times: 1,
            dates: 1,
            entered: true,
        };
        assert_eq!(tally.seen_in(tombs), [("Taj Mahal", taj)]);
        assert_eq!(tally.found_in(tombs).entered, 1);
        assert_eq!(tally.found_in(Section::LivingAnimals).found, 1);
        assert_eq!(tally.found_in(Section::Boats).found, 0);
    }

    #[test]
    fn folding_keeps_the_newest_and_every_count() {
        let mut journal = Journal::default();
        for s in 0..40 {
            let find = ["animal/lion", "boat/dhow", "landmark/taj-mahal"][s as usize % 3];
            journal.sightings.push(sighting(find, s));
        }
        // The lion at another date stays apart from the others.
        journal.sightings[3].age = YearsBp(4_500.0);
        journal.sightings[2].entered = Some("2026-12-23T01:30:03.000Z".into());
        let before = Tally::of(&journal);
        let mut folded = journal.clone();
        assert!(folded.fold(10));
        assert_eq!(folded.sightings.len(), 14);
        assert_eq!(folded.sightings[4..], journal.sightings[30..]);
        assert_eq!(folded.sightings[0].at, journal.sightings[0].at);
        assert_eq!(Tally::of(&folded), before);
        let lion = before.get(Find::by_id("animal/lion").unwrap());
        assert_eq!((lion.times, lion.dates), (14, 2));
        assert_eq!(Journal::parse(&folded.text()), folded);
        assert!(!journal.clone().fold(40));
    }
}
