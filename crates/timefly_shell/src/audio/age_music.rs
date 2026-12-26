//! Which piece plays over the globe for the year the time slider shows (owner, 2026-12-22: scores
//! of their own for ranges of years, longer ranges the further back, played when the slider is
//! changed over the globe). [`super::music`] performs them.
//!
//! - **Which.** One for each stretch of years since the first people, 315,000 years ago. Before
//!   them "Deep Time" plays, as it does at Present, where the game opens (owner, 2026-12-22).
//! - **When.** Once the slider has rested in a stretch for a moment, so that a drag across the
//!   ages is not a scramble of them ([`Watch`]).
use timefly_core::deep_time::{CalendarYear, YearsBp};
use timefly_core::settlement::world_parts::FIRST_PEOPLE_YEARS;

/// How long the slider must have rested in another stretch before its piece is turned to (s).
const REST_S: f64 = 0.7;

/// The first people's piece in [`timefly_score::ages`].
const FIRST: &str = "stone";

/// Every later piece, oldest first, and the year it is played from (negative BCE).
const FROM: [(i32, &str); 21] = [
    (-3000, "bronze"),
    (-500, "classical_world"),
    (500, "caravans"),
    (1200, "medieval"),
    (1550, "renaissance"),
    (1700, "baroque"),
    (1800, "storm"),
    (1830, "drawing_room"),
    (1860, "gaslight"),
    (1890, "ragtime"),
    (1914, "hot_jazz"),
    (1930, "swing"),
    (1946, "mambo"),
    (1955, "rock_and_roll"),
    (1964, "beat_and_soul"),
    (1970, "disco"),
    (1980, "synth_pop"),
    (1990, "house"),
    (2000, "electro"),
    (2010, "afrobeats"),
    (2020, "amapiano"),
];

/// The name of the age's piece in [`timefly_score::ages`]; `None` for "Deep Time".
fn piece(age: YearsBp) -> Option<&'static str> {
    let year = age.year();
    if age.0 > FIRST_PEOPLE_YEARS || year >= CalendarYear::PRESENT {
        return None;
    }
    let begun = |from: i32| CalendarYear::from_chronology(from).is_some_and(|from| from <= year);
    let last = FROM.iter().rfind(|&&(from, _)| begun(from));
    Some(last.map_or(FIRST, |&(_, name)| name))
}

/// Follows the year shown, and turns to its piece.
#[derive(Default, Debug)]
pub(super) struct Watch {
    /// The piece turned to; `None` before the first look.
    chosen: Option<Option<&'static str>>,
    /// Another stretch's piece, and since when the slider has rested in it (s).
    turning: Option<(Option<&'static str>, f64)>,
}

impl Watch {
    /// The piece for the age `shown` over the globe at `now_s`; `None` for "Deep Time".
    pub(super) fn piece(&mut self, shown: YearsBp, now_s: f64) -> Option<&'static str> {
        let due = piece(shown);
        let chosen = *self.chosen.get_or_insert(due);
        self.turning = match self.turning {
            _ if due == chosen => None,
            Some((to, since)) if to == due => Some((to, since)),
            _ => Some((due, now_s)),
        };
        if self
            .turning
            .is_some_and(|(_, since)| now_s - since >= REST_S)
        {
            self.turning = None;
            self.chosen = Some(due);
            return due;
        }
        chosen
    }
}

#[cfg(test)]
mod tests {
    use timefly_core::deep_time::bce_age;
    use timefly_score::ages;

    use super::*;

    fn in_year(year: i32) -> YearsBp {
        YearsBp::of_year(year)
    }

    #[test]
    fn every_piece_has_its_years_and_every_year_since_the_first_people_a_piece() {
        let mut named = vec![FIRST];
        named.extend(FROM.iter().map(|&(_, name)| name));
        assert_eq!(named, ages::names().collect::<Vec<_>>());
        assert!(FROM.windows(2).all(|w| w[0].0 < w[1].0));
        for (age, name) in [
            (YearsBp(66.0e6), None),
            (YearsBp(315_001.0), None),
            (YearsBp(315_000.0), Some("stone")),
            (bce_age(3001.0), Some("stone")),
            (bce_age(3000.0), Some("bronze")),
            (bce_age(500.0), Some("classical_world")),
            (in_year(499), Some("classical_world")),
            (in_year(1199), Some("caravans")),
            (in_year(1799), Some("baroque")),
            (in_year(1857), Some("drawing_room")),
            (in_year(1929), Some("hot_jazz")),
            (in_year(1954), Some("mambo")),
            (in_year(1955), Some("rock_and_roll")),
            (YearsBp(26.5), Some("house")),
            (in_year(2019), Some("afrobeats")),
            (in_year(2025), Some("amapiano")),
            (YearsBp(0.0), None),
        ] {
            assert_eq!(piece(age), name, "{age:?}");
        }
    }

    /// Going back, a piece has as many years as the next or more; since 1800 none has over thirty.
    #[test]
    fn the_ranges_grow_going_back() {
        let years = |i: usize| FROM[i + 1].0 - FROM[i].0;
        for (i, &(_, name)) in FROM.iter().enumerate().take(6) {
            assert!(years(i) >= years(i + 1), "{name}");
        }
        assert!((6..20).all(|i| years(i) <= 30));
    }

    #[test]
    fn deep_time_opens_the_game_and_is_there_at_present_again() {
        let mut watch = Watch::default();
        let now = YearsBp(0.0);
        assert_eq!(watch.piece(now, 0.0), None);
        assert_eq!(watch.piece(now, 60.0), None);
        assert_eq!(watch.piece(in_year(2015), 61.0), None);
        assert_eq!(watch.piece(in_year(2015), 61.8), Some("afrobeats"));
        assert_eq!(watch.piece(now, 70.0), Some("afrobeats"));
        assert_eq!(watch.piece(now, 70.8), None, "back at Present");
        // A flight taken up again in 1929 has its music at once.
        assert_eq!(Watch::default().piece(in_year(1929), 0.0), Some("hot_jazz"));
    }

    #[test]
    fn a_drag_across_the_ages_turns_to_the_one_it_rests_in() {
        let mut watch = Watch::default();
        assert_eq!(watch.piece(in_year(2005), 0.0), Some("electro"));
        let mut now_s = 10.0;
        for year in (1850..2005).rev() {
            now_s += 0.02;
            assert_eq!(watch.piece(in_year(year), now_s), Some("electro"), "{year}");
        }
        assert_eq!(
            watch.piece(in_year(1850), now_s + 0.6),
            Some("drawing_room")
        );
        // Moving about inside the stretch changes nothing, nor does a brief look elsewhere.
        assert_eq!(watch.piece(in_year(1835), 20.0), Some("drawing_room"));
        assert_eq!(watch.piece(in_year(1829), 21.0), Some("drawing_room"));
        assert_eq!(watch.piece(in_year(1831), 21.5), Some("drawing_room"));
        assert_eq!(watch.piece(in_year(1829), 22.0), Some("drawing_room"));
        assert_eq!(watch.piece(in_year(1829), 22.6), Some("drawing_room"));
        assert_eq!(watch.piece(in_year(1829), 22.8), Some("storm"));
        assert_eq!(watch.piece(YearsBp(66.0e6), 30.0), Some("storm"));
        assert_eq!(watch.piece(YearsBp(66.0e6), 31.0), None);
    }
}
