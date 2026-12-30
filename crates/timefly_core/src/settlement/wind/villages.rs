//! Which villages had windmills, and of which kinds: `data/industry/windmills.json`.
use super::Mill;
use crate::deep_time::{CalendarYear, YearCe, YearsBp};
use crate::ranges::Area;
use crate::settlement::sites::seed_unit_at;
use crate::settlement::{Site, Tier};
use serde::Deserialize;
use std::sync::LazyLock;

/// The most mills one place has.
const MOST: usize = 5;

const STREAM_COUNT: u32 = 0x4d01;
const STREAM_KIND: u32 = 0x4d02;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(rename = "about")]
    _about: String,
    rows: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    region: String,
    chance: f64,
    kinds: Vec<Mill>,
    areas: Vec<Area>,
}

impl Row {
    fn check(&self, table: &str) {
        let place = &self.region;
        assert!(
            (0. ..=1.).contains(&self.chance) && !self.kinds.is_empty(),
            "{table}, {place}: a chance from 0 to 1, and a kind"
        );
        for area in &self.areas {
            area.check()
                .unwrap_or_else(|e| panic!("{table}, {place}: {e}"));
        }
    }

    fn kind(&self, seed: u32) -> Mill {
        let roll = seed_unit_at(seed, STREAM_KIND, 0) * self.kinds.len() as f64;
        self.kinds[(roll as usize).min(self.kinds.len() - 1)]
    }
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    const NAME: &str = "data/industry/windmills.json";
    let table: Table =
        serde_json::from_str(include_str!("../../../../../data/industry/windmills.json"))
            .unwrap_or_else(|e| panic!("{NAME}: {e}"));
    for row in &table.rows {
        row.check(NAME);
    }
    table
});

/// How a country ground its grain by the wind.
#[derive(Clone, Copy)]
pub struct Custom(&'static Row);

/// The custom of a present-day `lat`, `lon` (degrees) at `age`, where there was one.
pub fn custom(age: YearsBp, lat: f64, lon: f64) -> Option<Custom> {
    let holds = |r: &&Row| r.areas.iter().any(|a| a.contains(age, lat, lon));
    TABLE.rows.iter().find(holds).map(Custom)
}

impl Custom {
    /// The mills that `site` has, each by its seed.
    pub fn mills(&self, site: &Site) -> Vec<(Mill, u32)> {
        let share = match site.tier {
            _ if !site.farming => 0.,
            Tier::Camp => 0.,
            Tier::Hamlet => 0.5,
            Tier::Village => 1.,
            Tier::MarketTown => 2.2,
            Tier::Town => 5.,
        };
        // One seed_unit for each, so that a town has about its share of them.
        let one = share * self.0.chance / MOST as f64;
        let seeds = (0..MOST).map(|k| {
            let roll = seed_unit_at(site.seed, STREAM_COUNT, k as u64);
            (
                roll,
                site.seed.wrapping_add((k as u32).wrapping_mul(0x9E37_79B9)),
            )
        });
        seeds
            .filter(|(roll, _)| *roll < one)
            .map(|(_, seed)| (self.0.kind(seed), seed))
            .collect()
    }
}

/// The kind of a surviving mill, no pump, that nobody recorded: of the rows of its place, the one that
/// holds in `year`, or else the last before it.
pub fn kind_at(year: CalendarYear, lat: f64, lon: f64, seed: u32) -> Mill {
    let covering = |r: &'static Row| {
        let areas = r.areas.iter().filter(|a| a.covers(lat, lon));
        let since = areas.map(|a| a.since_ce.unwrap_or(YearCe::NEG_INFINITY));
        since.reduce(YearCe::max).map(|s| (s, r))
    };
    let rows: Vec<_> = TABLE
        .rows
        .iter()
        .filter(|r| !r.kinds.iter().any(|k| k.pumps()))
        .filter_map(covering)
        .collect();
    let begun = rows.iter().filter(|(s, _)| *s <= YearCe::from(year));
    let last = |a: &&(YearCe, &Row), b: &&(YearCe, &Row)| a.0.total_cmp(b.0);
    match begun.max_by(last).or(rows.iter().min_by(last)) {
        Some((_, row)) => row.kind(seed),
        // The rest of the world's were built by northern Europeans, or on the Mediterranean.
        None if lat > 45. => Mill::Tower,
        None => Mill::Stone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(year: i32, lat: f64, lon: f64) -> Vec<Mill> {
        custom(YearsBp::of_year(year), lat, lon).map_or(Vec::new(), |c| c.0.kinds.clone())
    }

    const HOLLAND: (f64, f64) = (52.4, 4.8);
    const SUFFOLK: (f64, f64) = (52.2, 1.2);
    const LA_MANCHA: (f64, f64) = (39.4, -3.1);
    const NASHTIFAN: (f64, f64) = (34.43, 60.18);
    const IOWA: (f64, f64) = (42., -93.5);

    #[test]
    fn mills_come_with_their_century() {
        let (lat, lon) = SUFFOLK;
        assert!(kinds(1100, lat, lon).is_empty());
        assert_eq!(kinds(1200, lat, lon), [Mill::Post]);
        assert!(kinds(1820, lat, lon).contains(&Mill::Smock));
        let (lat, lon) = HOLLAND;
        assert_eq!(kinds(1526, lat, lon), [Mill::Post]);
        assert!(kinds(1655, lat, lon).contains(&Mill::Smock));
        let (lat, lon) = LA_MANCHA;
        assert!(kinds(1526, lat, lon).is_empty());
        assert_eq!(kinds(1600, lat, lon), [Mill::Stone]);
        let (lat, lon) = NASHTIFAN;
        assert!(kinds(500, lat, lon).is_empty());
        assert_eq!(kinds(960, lat, lon), [Mill::Panemone]);
        assert!(kinds(1900, IOWA.0, IOWA.1).iter().all(|k| k.pumps()));
        assert_eq!(kinds(1950, IOWA.0, IOWA.1), [Mill::FarmPump]);
        for year in [1600, 1776, 1857, 2026] {
            assert!(kinds(year, IOWA.0, IOWA.1).is_empty());
        }
    }

    #[test]
    fn villages_have_none_left_today() {
        for (lat, lon) in [HOLLAND, SUFFOLK, LA_MANCHA, NASHTIFAN] {
            assert!(kinds(1974, lat, lon).is_empty());
            assert!(kinds(2026, lat, lon).is_empty());
        }
    }

    #[test]
    fn a_surviving_mill_is_of_its_countrys_kind() {
        let at = |(lat, lon): (f64, f64)| -> Vec<Mill> {
            (0..200)
                .map(|seed| kind_at(CalendarYear::PRESENT, lat, lon, seed))
                .collect()
        };
        assert!(at(LA_MANCHA).iter().all(|m| *m == Mill::Stone));
        assert!(at(NASHTIFAN).iter().all(|m| *m == Mill::Panemone));
        assert!(at(HOLLAND).contains(&Mill::Smock) && at(HOLLAND).contains(&Mill::Tower));
        assert!(at(IOWA).iter().all(|m| *m == Mill::Stone));
        assert!(at((60.5, -20.)).iter().all(|m| *m == Mill::Tower));
    }
}
