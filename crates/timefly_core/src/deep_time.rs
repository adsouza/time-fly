//! Deep-time model: years before present, the time slider's scale, the stop catalog and labels.

use std::sync::OnceLock;

/// Years before present (the game's "now" is 2026 CE).
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct YearsBp(pub f64);

/// The last glacial maximum, 21,000 years ago: the oldest recent stop. From here on the game
/// draws today's geography (karst, coasts), living plants (fruit, crops, palms) and living
/// animals; before it, fossil assemblages. The one name for the cutoff ([`YearsBp::is_recent`]).
pub const LAST_GLACIAL_MAXIMUM: YearsBp = YearsBp(21_000.0);

/// The game age of a year BCE (`n` BCE is [`PRESENT_YEAR_CE`]` + n − 1` years ago).
pub fn bce_age(year_bce: f64) -> YearsBp {
    YearsBp(f64::from(PRESENT_YEAR_CE) + year_bce - 1.0)
}

impl YearsBp {
    /// Accept only playable ages at external input boundaries.
    pub fn checked(years: f64) -> Option<Self> {
        (0.0..=MAX_YEARS_BP).contains(&years).then_some(Self(years))
    }

    pub fn from_myr(m: f64) -> YearsBp {
        YearsBp(m * 1.0e6)
    }

    pub fn myr(self) -> f64 {
        self.0 / 1.0e6
    }

    /// The date at this age as a continuous calendar year (CE; astronomical, so 0 is 1 BCE):
    /// the game's present minus the age. Use it where a date is compared with fractional
    /// years; for "which year is it", use [`YearsBp::year`].
    pub fn calendar_year(self) -> f64 {
        f64::from(PRESENT_YEAR_CE) - self.0
    }

    /// The date at this age as a typed continuous calendar year ([`YearCe`]).
    pub fn date(self) -> YearCe {
        YearCe(self.calendar_year())
    }

    /// The calendar year this age falls in. The one rounding rule: a date in mid-1857 is
    /// in 1857, so the continuous date is floored. At the slider's stops (whole years) it is
    /// exact.
    pub fn year(self) -> CalendarYear {
        let year = self.calendar_year().floor();
        // Ages run to 540 Myr, inside i32; clamp rather than wrap on a stray input.
        CalendarYear(year.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32)
    }

    /// The age of calendar year `year` CE.
    pub fn of_year(year: i32) -> YearsBp {
        YearsBp(f64::from(PRESENT_YEAR_CE - year))
    }

    /// The age of a continuous date (fractional years CE; negative is astronomical BCE), the
    /// inverse of [`YearsBp::calendar_year`].
    pub fn of_date(year_ce: f64) -> YearsBp {
        YearsBp(f64::from(PRESENT_YEAR_CE) - year_ce)
    }

    /// Converts a conventional BP age (counted from 1950 CE) to years before the game's present.
    pub fn from_1950_bp(years: f64) -> YearsBp {
        YearsBp(years + (PRESENT_YEAR_CE - BP_REFERENCE_YEAR_CE) as f64)
    }

    /// Whether this age is at or after the last glacial maximum ([`LAST_GLACIAL_MAXIMUM`]):
    /// the recent stops, drawn with today's geography, living plants and animals.
    pub fn is_recent(self) -> bool {
        (0.0..=LAST_GLACIAL_MAXIMUM.0).contains(&self.0)
    }

    /// This age as a conventional BP age (counted from 1950 CE), the inverse of
    /// [`YearsBp::from_1950_bp`].
    pub fn bp_1950(self) -> f64 {
        self.0 - (PRESENT_YEAR_CE - BP_REFERENCE_YEAR_CE) as f64
    }
}

/// A calendar year, astronomically numbered: 1 is 1 CE, 0 is 1 BCE and -1 is 2 BCE. The
/// game's dated tables (landmarks, cities, airports, rail lines) are kept in calendar years,
/// so this is their one type. Years CE compare directly with plain numbers
/// (`year >= 1826`). A table written the chronology's way (negative BCE, no year zero)
/// converts at parse time through [`CalendarYear::from_chronology`] or
/// [`chronology_year`].
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct CalendarYear(pub i32);

impl CalendarYear {
    /// The game's present.
    pub const PRESENT: CalendarYear = CalendarYear(PRESENT_YEAR_CE);

    /// A year as the chronology writes it: negative BCE, no year zero (`-400` is 400 BCE).
    /// Returns `None` for 0, which no such table may hold.
    pub const fn from_chronology(year: i32) -> Option<CalendarYear> {
        match year {
            0 => None,
            y if y < 0 => Some(CalendarYear(y + 1)),
            y => Some(CalendarYear(y)),
        }
    }

    /// This year the chronology's way: negative BCE, no year zero.
    pub const fn chronology(self) -> i32 {
        if self.0 <= 0 { self.0 - 1 } else { self.0 }
    }

    /// The astronomical number, for arithmetic between years.
    pub const fn get(self) -> i32 {
        self.0
    }

    /// The game age at the start of this year.
    pub fn age(self) -> YearsBp {
        YearsBp(f64::from(PRESENT_YEAR_CE) - f64::from(self.0))
    }

    /// This year as a continuous date, to compare with [`YearsBp::calendar_year`].
    pub fn as_f64(self) -> f64 {
        f64::from(self.0)
    }
}

impl PartialEq<i32> for CalendarYear {
    fn eq(&self, other: &i32) -> bool {
        self.0 == *other
    }
}

impl PartialOrd<i32> for CalendarYear {
    fn partial_cmp(&self, other: &i32) -> Option<std::cmp::Ordering> {
        Some(self.0.cmp(other))
    }
}

/// So many years later.
impl std::ops::Add<i32> for CalendarYear {
    type Output = CalendarYear;
    fn add(self, years: i32) -> CalendarYear {
        CalendarYear(self.0 + years)
    }
}

/// So many years earlier.
impl std::ops::Sub<i32> for CalendarYear {
    type Output = CalendarYear;
    fn sub(self, years: i32) -> CalendarYear {
        CalendarYear(self.0 - years)
    }
}

/// The years from `earlier` to this year.
impl std::ops::Sub for CalendarYear {
    type Output = i32;
    fn sub(self, earlier: CalendarYear) -> i32 {
        self.0 - earlier.0
    }
}

impl From<CalendarYear> for f64 {
    fn from(year: CalendarYear) -> f64 {
        year.as_f64()
    }
}

// The other way round too, so a range of plain years holds a `CalendarYear`
// (`(850..=1431).contains(&year)`).
impl PartialEq<CalendarYear> for i32 {
    fn eq(&self, other: &CalendarYear) -> bool {
        *self == other.0
    }
}

impl PartialOrd<CalendarYear> for i32 {
    fn partial_cmp(&self, other: &CalendarYear) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other.0))
    }
}

impl std::fmt::Display for CalendarYear {
    /// `1857`, or `400 BCE`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 <= 0 {
            write!(f, "{} BCE", 1 - self.0)
        } else {
            write!(f, "{}", self.0)
        }
    }
}

/// A continuous calendar date (fractional years CE; astronomical, so `0.0` is 1 BCE and `-1.0`
/// is 2 BCE). Pairs with [`CalendarYear`] (whole years) and [`YearsBp`] (age before present)
/// where day-level dates matter, such as historical borders, colonies and dated captions.
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct YearCe(pub f64);

impl YearCe {
    /// The game's present.
    pub const PRESENT: YearCe = YearCe(PRESENT_YEAR_CE as f64);
    /// No upper bound.
    pub const INFINITY: YearCe = YearCe(f64::INFINITY);
    /// No lower bound.
    pub const NEG_INFINITY: YearCe = YearCe(f64::NEG_INFINITY);

    /// A whole astronomical year as a continuous date.
    pub const fn year(y: i32) -> Self {
        Self(y as f64)
    }

    /// A proleptic Gregorian calendar date `(year, month, day)` as a fractional year CE.
    pub const fn from_ymd(year: u16, month: usize, day: u16) -> Self {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let first: u16 = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][month - 1];
        let offset = first + day - 1 + (leap && month > 2) as u16;
        Self(year as f64 + offset as f64 / if leap { 366. } else { 365. })
    }

    /// A whole [`CalendarYear`] at the start of that year.
    pub const fn from_calendar(y: CalendarYear) -> Self {
        Self(y.0 as f64)
    }

    /// Snap a raw fractional year CE to the nearest day of its year.
    pub fn snap_day(raw: f64) -> Self {
        let year = raw.floor() as i32;
        let leap =
            year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0);
        let days = if leap { 366.0 } else { 365.0 };
        Self(f64::from(year) + ((raw - f64::from(year)) * days).round() / days)
    }

    /// The game age corresponding to this date.
    pub fn age(self) -> YearsBp {
        YearsBp::of_date(self.0)
    }

    pub fn total_cmp(self, other: Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }

    pub fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }

    pub fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }

    /// The greatest representable date strictly below this one.
    pub const fn next_down(self) -> Self {
        Self(self.0.next_down())
    }
}

impl From<CalendarYear> for YearCe {
    fn from(year: CalendarYear) -> Self {
        Self::from_calendar(year)
    }
}

impl PartialEq<f64> for YearCe {
    fn eq(&self, other: &f64) -> bool {
        self.0 == *other
    }
}

impl PartialOrd<f64> for YearCe {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other)
    }
}

// The other way round too, so a range of plain dates holds a `YearCe`
// (`(1193.0..1803.0).contains(&year)`).
impl PartialEq<YearCe> for f64 {
    fn eq(&self, other: &YearCe) -> bool {
        *self == other.0
    }
}

impl PartialOrd<YearCe> for f64 {
    fn partial_cmp(&self, other: &YearCe) -> Option<std::cmp::Ordering> {
        self.partial_cmp(&other.0)
    }
}

/// The years from `earlier` to this date.
impl std::ops::Sub for YearCe {
    type Output = f64;
    fn sub(self, earlier: YearCe) -> f64 {
        self.0 - earlier.0
    }
}

/// So many years later.
impl std::ops::Add<f64> for YearCe {
    type Output = YearCe;
    fn add(self, years: f64) -> YearCe {
        YearCe(self.0 + years)
    }
}

/// So many years earlier.
impl std::ops::Sub<f64> for YearCe {
    type Output = YearCe;
    fn sub(self, years: f64) -> YearCe {
        YearCe(self.0 - years)
    }
}

impl PartialEq<CalendarYear> for YearCe {
    fn eq(&self, other: &CalendarYear) -> bool {
        self.0 == other.as_f64()
    }
}

impl PartialOrd<CalendarYear> for YearCe {
    fn partial_cmp(&self, other: &CalendarYear) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.as_f64())
    }
}

impl std::fmt::Display for YearCe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Serde for a fractional CE date snapped to the nearest day of its year.
pub mod day_date {
    use super::YearCe;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<YearCe, D::Error> {
        Ok(YearCe::snap_day(f64::deserialize(d)?))
    }

    pub fn serialize<S: Serializer>(date: &YearCe, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(date.0)
    }
}

/// Serde for a year field written the chronology's way (negative BCE, no year zero):
/// `#[serde(with = "crate::deep_time::chronology_year")]`. Year zero is refused.
pub mod chronology_year {
    use super::CalendarYear;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<CalendarYear, D::Error> {
        let year = i32::deserialize(d)?;
        CalendarYear::from_chronology(year).ok_or_else(|| D::Error::custom("there is no year zero"))
    }

    pub fn serialize<S: Serializer>(year: &CalendarYear, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i32(year.chronology())
    }

    /// The same for an optional field (`#[serde(default, with = "…::chronology_year::option")]`).
    pub mod option {
        use super::CalendarYear;
        use serde::{Deserialize, Deserializer, Serializer, de::Error};

        pub fn deserialize<'de, D: Deserializer<'de>>(
            d: D,
        ) -> Result<Option<CalendarYear>, D::Error> {
            match Option::<i32>::deserialize(d)? {
                None => Ok(None),
                Some(year) => CalendarYear::from_chronology(year)
                    .map(Some)
                    .ok_or_else(|| D::Error::custom("there is no year zero")),
            }
        }

        pub fn serialize<S: Serializer>(
            year: &Option<CalendarYear>,
            s: S,
        ) -> Result<S::Ok, S::Error> {
            match year {
                Some(y) => s.serialize_some(&y.chronology()),
                None => s.serialize_none(),
            }
        }
    }
}

pub const MAX_YEARS_BP: f64 = 540.0e6;
pub const SLIDER_OFFSET_YEARS: f64 = 50.0;
pub const PRESENT_YEAR_CE: i32 = 2026;
pub const BP_REFERENCE_YEAR_CE: i32 = 1950;

/// The recent years the slider favours: from the present back to this age (years BP), the oldest
/// cultural stop's. Most of the stops are in them.
pub const SLIDER_RECENT_YEARS: f64 = CULTURAL_STOP_MAX_AGE;
/// The share of the slider's length the last [`SLIDER_RECENT_YEARS`] take (Tony, 2026-12-23:
/// more of the slider for recent years). On the plain log scale they would take 0.34.
pub const SLIDER_RECENT_SHARE: f64 = 0.7;

/// Ratio spanned by the log scale: `(YM + Y0) / Y0`.
fn log_span() -> f64 {
    (MAX_YEARS_BP + SLIDER_OFFSET_YEARS) / SLIDER_OFFSET_YEARS
}

/// Where an age sits on the plain log scale, 0 at the present and 1 at 540 Ma; ages outside are
/// clamped. The cultural stops, their least gap and the caption window are measured on it, so
/// none of them moves when the slider's shape does.
pub fn log_position(y: YearsBp) -> f64 {
    let y = y.0.clamp(0.0, MAX_YEARS_BP);
    ((y + SLIDER_OFFSET_YEARS) / SLIDER_OFFSET_YEARS).ln() / log_span().ln()
}

/// Inverse of [`log_position`]; a position outside [0, 1] is clamped.
pub fn log_position_to_years(p: f64) -> YearsBp {
    let p = p.clamp(0.0, 1.0);
    YearsBp(SLIDER_OFFSET_YEARS * log_span().powf(p) - SLIDER_OFFSET_YEARS)
}

/// Maps a slider position in [0, 1] to an age; out-of-range input is clamped. The slider is the
/// log scale with one bend: its first [`SLIDER_RECENT_SHARE`] holds the last
/// [`SLIDER_RECENT_YEARS`], and deep time shares the rest.
pub fn slider_to_years(s: f64) -> YearsBp {
    let s = s.clamp(0.0, 1.0);
    let bend = log_position(YearsBp(SLIDER_RECENT_YEARS));
    log_position_to_years(if s <= SLIDER_RECENT_SHARE {
        s / SLIDER_RECENT_SHARE * bend
    } else {
        1.0 - (1.0 - s) / (1.0 - SLIDER_RECENT_SHARE) * (1.0 - bend)
    })
}

/// Inverse of [`slider_to_years`]; ages outside [0, 540 Ma] are clamped.
pub fn years_to_slider(y: YearsBp) -> f64 {
    let p = log_position(y);
    let bend = log_position(YearsBp(SLIDER_RECENT_YEARS));
    if p <= bend {
        p / bend * SLIDER_RECENT_SHARE
    } else {
        1.0 - (1.0 - p) / (1.0 - bend) * (1.0 - SLIDER_RECENT_SHARE)
    }
}

/// Ages (years BP, ascending) at which baked snapshots exist.
pub const STANDARD_SNAPSHOTS: [f64; 24] = [
    0.0, 97.0, 500.0, 1e3, 2e3, 5e3, 1e4, 2.1e4, 5e4, 1e5, 1e6, 5e6, 1e7, 2e7, 3.5e7, 5e7, 6.6e7,
    1e8, 1.5e8, 2e8, 2.5e8, 3e8, 4e8, 5.4e8,
];

/// The closest two stops may sit on the log scale ([`log_position`]; about 43 years at 1 ka, 407
/// at 10 ka).
pub const MIN_STOP_GAP_S: f64 = 0.0025;
/// The even steps between the 1 ka snapshot and [`CULTURAL_STOP_MAX_AGE`] (O12).
pub const CULTURAL_STOP_INTERVALS: u32 = 31;
/// The oldest cultural stop's age (years BP).
pub const CULTURAL_STOP_MAX_AGE: f64 = 12_000.0;
/// The most cultural stops a catalog may hold.
pub const MAX_CULTURAL_STOPS: usize = 50;
/// The stop for the first people: the round date nearest the first known *Homo sapiens* (Jebel
/// Irhoud, Morocco, 315 ± 34 ka), about half way between the 100 ka and 1 Ma snapshots.
pub const FIRST_PEOPLE: YearsBp = YearsBp(300_000.0);

/// Whether a stop is a baked snapshot or one of the cultural stops between them (M5 D4).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum StopKind {
    Standard,
    Cultural,
}

/// One place the time keys, the slider and the dive snap can land.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Stop {
    pub age: YearsBp,
    pub kind: StopKind,
}

/// Why a stop catalog was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogError {
    /// More than [`MAX_CULTURAL_STOPS`] cultural stops.
    TooManyCultural(usize),
    /// A list isn't strictly ascending (the age that breaks it).
    Unsorted(f64),
    /// A cultural stop repeats a standard one.
    Duplicate(f64),
    /// Two stops closer than [`MIN_STOP_GAP_S`] on the log scale.
    TooClose(f64, f64),
    /// No standard stops at all.
    Empty,
}

/// Every stop, standard and cultural, ascending in age (M5 D4). The standard snapshots stay a
/// const for the bake and the globe frames; everything that steps or snaps time asks the
/// catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct StopCatalog {
    stops: Vec<Stop>,
}

impl StopCatalog {
    /// A catalog of `standard` snapshots and `cultural` stops, each list strictly ascending. Refused
    /// with more than [`MAX_CULTURAL_STOPS`] cultural stops, a repeated age, or two stops closer
    /// than [`MIN_STOP_GAP_S`] on the log scale.
    pub fn new(standard: &[f64], cultural: &[YearsBp]) -> Result<StopCatalog, CatalogError> {
        if standard.is_empty() {
            return Err(CatalogError::Empty);
        }
        if cultural.len() > MAX_CULTURAL_STOPS {
            return Err(CatalogError::TooManyCultural(cultural.len()));
        }
        let ascending = |ages: &mut dyn Iterator<Item = f64>| -> Result<(), CatalogError> {
            let mut last = f64::NEG_INFINITY;
            for a in ages {
                if a.partial_cmp(&last) != Some(std::cmp::Ordering::Greater) {
                    return Err(CatalogError::Unsorted(a));
                }
                last = a;
            }
            Ok(())
        };
        ascending(&mut standard.iter().copied())?;
        ascending(&mut cultural.iter().map(|c| c.0))?;
        if let Some(c) = cultural.iter().find(|c| standard.contains(&c.0)) {
            return Err(CatalogError::Duplicate(c.0));
        }
        let mut stops: Vec<Stop> = standard
            .iter()
            .map(|&a| Stop {
                age: YearsBp(a),
                kind: StopKind::Standard,
            })
            .chain(cultural.iter().map(|&age| Stop {
                age,
                kind: StopKind::Cultural,
            }))
            .collect();
        stops.sort_by(|a, b| a.age.0.total_cmp(&b.age.0));
        for pair in stops.windows(2) {
            let gap = log_position(pair[1].age) - log_position(pair[0].age);
            if gap < MIN_STOP_GAP_S {
                return Err(CatalogError::TooClose(pair[0].age.0, pair[1].age.0));
            }
        }
        Ok(StopCatalog { stops })
    }

    /// The standard snapshots and the cultural stop grid, built once.
    pub fn shipped() -> &'static StopCatalog {
        static CATALOG: OnceLock<StopCatalog> = OnceLock::new();
        CATALOG.get_or_init(|| {
            // The modern and medieval dates sit outside the evenly spaced ancient grid.
            let mut cultural = [
                1991, 1974, 1950, 1900, 1857, 1820, 1776, 1728, 1655, 1600, 1450, 1350, 1200,
            ]
            .map(|year| YearsBp(f64::from(PRESENT_YEAR_CE - year)))
            .to_vec();
            cultural.extend(cultural_stop_grid());
            cultural.push(FIRST_PEOPLE);
            StopCatalog::new(&STANDARD_SNAPSHOTS, &cultural).expect("the shipped stop catalog")
        })
    }

    /// Every stop, ascending in age.
    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// The next stop strictly older than `y`; stays at the oldest.
    pub fn next(&self, y: YearsBp) -> YearsBp {
        self.stops
            .iter()
            .map(|s| s.age)
            .find(|s| s.0 > y.0)
            .unwrap_or(self.stops[self.stops.len() - 1].age)
    }

    /// The next stop strictly younger than `y`; stays at the youngest.
    pub fn prev(&self, y: YearsBp) -> YearsBp {
        self.stops
            .iter()
            .rev()
            .map(|s| s.age)
            .find(|s| s.0 < y.0)
            .unwrap_or(self.stops[0].age)
    }

    /// The stop nearest `age` in slider position (parent spec §6.2, §11.2), the younger one on a
    /// tie.
    pub fn nearest(&self, age: YearsBp) -> YearsBp {
        let s = years_to_slider(age);
        let distance = |y: YearsBp| (years_to_slider(y) - s).abs();
        self.stops
            .iter()
            .map(|s| s.age)
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
            .unwrap_or(self.stops[0].age)
    }
}

/// The cultural stops (M5 D4, O12): [`CULTURAL_STOP_INTERVALS`] even steps on the log scale from
/// the 1 ka snapshot to [`CULTURAL_STOP_MAX_AGE`]. A point closer than [`MIN_STOP_GAP_S`] to a
/// standard snapshot is dropped (the snapshot stands in for it), and the rest are rounded to
/// calendar decades. The chronology plays no part, so new entries never move a stop.
pub fn cultural_stop_grid() -> Vec<YearsBp> {
    let from = log_position(YearsBp(1.0e3));
    let step =
        (log_position(YearsBp(CULTURAL_STOP_MAX_AGE)) - from) / f64::from(CULTURAL_STOP_INTERVALS);
    (1..=CULTURAL_STOP_INTERVALS)
        .map(|i| from + f64::from(i) * step)
        .filter(|&p| {
            STANDARD_SNAPSHOTS
                .iter()
                .all(|&s| (log_position(YearsBp(s)) - p).abs() >= MIN_STOP_GAP_S)
        })
        .map(|p| round_to_calendar_decade(log_position_to_years(p)))
        .collect()
}

/// `age` moved to the nearest decade of its calendar year (4,635.4 game years, 2610.4 BCE,
/// becomes 2610 BCE), never past [`CULTURAL_STOP_MAX_AGE`]. CE n is `PRESENT_YEAR_CE - n` years
/// ago and BCE n is `PRESENT_YEAR_CE + n - 1`. Meant for ages from 1 ka up, where every CE year
/// rounded is at least 10 (`PRESENT_YEAR_CE` is under 2,995).
pub fn round_to_calendar_decade(age: YearsBp) -> YearsBp {
    let present = f64::from(PRESENT_YEAR_CE);
    let decade = |year: f64| (year / 10.0).round() * 10.0;
    let rounded = if age.0 <= present - 1.0 {
        present - decade(present - age.0)
    } else {
        present - 1.0 + decade(age.0 - present + 1.0)
    };
    // Past the oldest stop's age, the younger decade instead (12,000 is 9975 BCE: 9970 BCE).
    YearsBp(if rounded > CULTURAL_STOP_MAX_AGE {
        rounded - 10.0
    } else {
        rounded
    })
}

/// Human-readable age label for the time slider.
///
/// The unit is chosen from the rounded value, so an age that rounds up to the next unit's
/// threshold is promoted (999,500 reads "1 million years ago", not "1000 thousand").
pub fn format_years_bp(y: YearsBp) -> String {
    let v = y.0;
    if v < 0.5 {
        return "Present".to_string();
    }
    let years = v.round() as u64;
    // Keep these lowercase for the reconstruction sentence.
    if years == 35 {
        return "a few decades ago".into();
    }
    if years == 76 {
        return "about 75 years ago".into();
    }
    if years == 97 {
        return "about a century ago".into();
    }
    if years == 169 {
        return "about 170 years ago".into();
    }
    if years == 1 {
        return "1 year ago".to_string();
    }
    if let Some(about) = about_stop(v, years) {
        return about;
    }
    if years < 10_000 {
        return format!("{} years ago", group_thousands(years));
    }
    let thousands = (v / 1.0e3).round() as u64;
    if thousands < 1_000 {
        return format!("{thousands} thousand years ago");
    }
    // Tenths of a million, rounded.
    let tenths = (v / 1.0e5).round() as u64;
    if tenths < 100 {
        let (whole, frac) = (tenths / 10, tenths % 10);
        if frac == 0 {
            format!("{whole} million years ago")
        } else {
            format!("{whole}.{frac} million years ago")
        }
    } else {
        // Round the age itself, not the tenths: rounding twice turns 42.4985 Ma into
        // 425 tenths and then 43 million.
        format!("{} million years ago", (v / 1.0e6).round() as u64)
    }
}

/// A stop at an uneven age reads as a round one, "about 825 years ago" for 1200 CE (Tony,
/// 2026-12-21: this wording for all stops). Ages under 1,000 round to 25 years, ages under
/// 10,000 to two figures ("about 3,600 years ago" for 1620 BCE), older ones to the thousand.
/// Ages between stops, met while dragging, keep their exact count.
fn about_stop(v: f64, years: u64) -> Option<String> {
    if !StopCatalog::shipped()
        .stops()
        .iter()
        .any(|s| (s.age.0 - v).abs() < 0.5)
    {
        return None;
    }
    let step = match years {
        0..1_000 => 25,
        1_000..10_000 => 100,
        _ => 1_000,
    };
    let round = (years + step / 2) / step * step;
    if round == years {
        return None;
    }
    Some(if round < 10_000 {
        format!("about {} years ago", group_thousands(round))
    } else {
        format!("about {} thousand years ago", round / 1_000)
    })
}

fn group_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_is_the_floor_of_the_date_and_exact_at_stops() {
        assert_eq!(YearsBp(169.0).year(), CalendarYear(1857));
        assert_eq!(YearsBp(168.5).year(), CalendarYear(1857));
        assert_eq!(YearsBp(169.2).year(), CalendarYear(1856));
        assert_eq!(YearsBp(0.0).year(), CalendarYear::PRESENT);
        assert_eq!(CalendarYear(1857).age(), YearsBp(169.0));
        assert!(YearsBp(169.0).year() >= 1857 && YearsBp(169.0).year() < 1858);
    }

    #[test]
    fn chronology_years_have_no_year_zero() {
        assert_eq!(
            CalendarYear::from_chronology(-400),
            Some(CalendarYear(-399))
        );
        assert_eq!(CalendarYear::from_chronology(-1), Some(CalendarYear(0)));
        assert_eq!(CalendarYear::from_chronology(1), Some(CalendarYear(1)));
        assert_eq!(CalendarYear::from_chronology(0), None);
        for y in [-3000, -1, 1, 1857] {
            assert_eq!(CalendarYear::from_chronology(y).unwrap().chronology(), y);
        }
        assert_eq!(CalendarYear(-399).to_string(), "400 BCE");
        assert_eq!(CalendarYear(1857).to_string(), "1857");
        // 400 BCE is 2,425 years before 2026 CE.
        assert_eq!(
            CalendarYear::from_chronology(-400).unwrap().age(),
            YearsBp(2425.0)
        );
    }

    #[test]
    fn a_chronology_field_parses_and_refuses_year_zero() {
        #[derive(serde::Deserialize)]
        struct Row {
            #[serde(with = "chronology_year")]
            from: CalendarYear,
            #[serde(default, with = "chronology_year::option")]
            until: Option<CalendarYear>,
        }
        let row: Row = serde_json::from_str(r#"{"from": -400, "until": 1500}"#).unwrap();
        assert_eq!(
            (row.from, row.until),
            (CalendarYear(-399), Some(CalendarYear(1500)))
        );
        let row: Row = serde_json::from_str(r#"{"from": 3}"#).unwrap();
        assert_eq!(row.until, None);
        assert!(serde_json::from_str::<Row>(r#"{"from": 0}"#).is_err());
    }

    #[test]
    fn calendar_years_round_trip() {
        assert_eq!(YearsBp(0.0).calendar_year(), f64::from(PRESENT_YEAR_CE));
        assert_eq!(YearsBp::of_year(1526), YearsBp(500.0));
        assert_eq!(YearsBp::of_year(1600).calendar_year(), 1600.0);
        assert_eq!(bce_age(1.0).calendar_year(), 0.0);
    }
    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * b.abs().max(1.0)
    }

    #[test]
    fn slider_endpoints() {
        assert_eq!(slider_to_years(0.0).0, 0.0);
        assert!(close(slider_to_years(1.0).0, 540.0e6, 1e-9));
    }
    #[test]
    fn log_scale_midpoints_and_known_ages() {
        assert!(close(
            log_position_to_years(0.25).0,
            2816.328442963292,
            1e-9
        ));
        assert!(close(
            log_position_to_years(0.5).0,
            164266.77485880742,
            1e-9
        ));
        assert!(close(
            log_position_to_years(0.75).0,
            9419666.908675905,
            1e-9
        ));
        assert!((log_position(YearsBp(66.0e6)) - 0.8702126358373475).abs() < 1e-9);
        assert!((log_position(YearsBp(21_000.0)) - 0.3731158781360922).abs() < 1e-9);
        for p in [0.0, 0.1, 0.37, 0.8, 1.0] {
            assert!((log_position(log_position_to_years(p)) - p).abs() < 1e-9);
        }
    }
    #[test]
    fn slider_round_trips() {
        for s in [0.0, 0.1, 0.37, 0.7, 0.8, 1.0] {
            assert!((years_to_slider(slider_to_years(s)) - s).abs() < 1e-9);
        }
    }
    #[test]
    fn the_slider_gives_most_of_its_length_to_recent_years() {
        let at = |y: f64| years_to_slider(YearsBp(y));
        assert!((at(SLIDER_RECENT_YEARS) - SLIDER_RECENT_SHARE).abs() < 1e-12);
        // The last thousand years, 14 stops of them, take about two fifths.
        assert!((0.38..0.40).contains(&at(1.0e3)), "{}", at(1.0e3));
        // Evenly stretched within each side of the bend, so a stop's neighbours keep their
        // proportions.
        for (young, mid, old) in [(100.0, 1.0e3, 1.0e4), (1.0e5, 1.0e6, 1.0e8)] {
            let on = |f: fn(YearsBp) -> f64| {
                let f = |y| f(YearsBp(y));
                (f(mid) - f(young)) / (f(old) - f(young))
            };
            assert!((on(years_to_slider) - on(log_position)).abs() < 1e-9);
        }
        // Every stop keeps room to be picked: 6 px on a 1,280 px window.
        let closest = catalog()
            .stops()
            .windows(2)
            .map(|w| at(w[1].age.0) - at(w[0].age.0))
            .fold(f64::INFINITY, f64::min);
        assert!(closest > 0.005, "{closest}");
    }
    #[test]
    fn slider_clamps() {
        assert_eq!(slider_to_years(-0.5).0, 0.0);
        assert!(close(slider_to_years(1.5).0, 540.0e6, 1e-9));
        assert_eq!(years_to_slider(YearsBp(-10.0)), 0.0);
        assert_eq!(years_to_slider(YearsBp(1.0e12)), 1.0);
    }
    #[test]
    fn bp_reference_year() {
        assert_eq!(YearsBp::from_1950_bp(0.0).0, 76.0);
        assert_eq!(YearsBp::from_1950_bp(21_000.0).0, 21_076.0);
    }
    fn catalog() -> &'static StopCatalog {
        StopCatalog::shipped()
    }

    /// Appendix A's cultural stops, youngest first.
    const APPENDIX_A: [f64; 27] = [
        1086.0, 1176.0, 1276.0, 1386.0, 1506.0, 1636.0, 1776.0, 2255.0, 2445.0, 2655.0, 2875.0,
        3115.0, 3365.0, 3645.0, 3955.0, 4285.0, 4635.0, 5435.0, 5885.0, 6365.0, 6895.0, 7465.0,
        8075.0, 8745.0, 9465.0, 11085.0, 11995.0,
    ];

    fn cultural() -> Vec<f64> {
        catalog()
            .stops()
            .iter()
            .filter(|s| s.kind == StopKind::Cultural)
            .map(|s| s.age.0)
            .collect()
    }

    #[test]
    fn stop_stepping() {
        let c = catalog();
        let recent = [
            0., 35., 52., 76., 97., 126., 169., 206., 250., 298., 371., 426., 500., 576., 676.,
            826., 1000.,
        ];
        for pair in recent.windows(2) {
            assert_eq!(c.next(YearsBp(pair[0])).0, pair[1]);
            assert_eq!(c.prev(YearsBp(pair[1])).0, pair[0]);
        }
        assert_eq!(c.next(YearsBp(150.0)).0, 169.0);
        assert_eq!(c.prev(YearsBp(150.0)).0, 126.0);
        assert_eq!(c.next(YearsBp(180.0)).0, 206.0);
        assert_eq!(c.prev(YearsBp(180.0)).0, 169.0);
        assert_eq!(c.prev(YearsBp(0.0)).0, 0.0);
        assert_eq!(c.next(YearsBp(540.0e6)).0, 540.0e6);
        assert_eq!(c.prev(YearsBp(540.0e6)).0, 400.0e6);
        // 1 ka steps to 940 CE, then 850 CE; the grid's last stop steps to 21 ka, and the first
        // people stand alone between 100 ka and 1 Ma.
        assert_eq!(c.next(YearsBp(1.0e3)).0, 1086.0);
        assert_eq!(c.next(YearsBp(1086.0)).0, 1176.0);
        assert_eq!(c.prev(YearsBp(1086.0)).0, 1.0e3);
        assert_eq!(c.next(YearsBp(11995.0)).0, 2.1e4);
        assert_eq!(c.prev(YearsBp(2.1e4)).0, 11995.0);
        assert_eq!(c.next(YearsBp(1.0e5)), FIRST_PEOPLE);
        assert_eq!(c.next(FIRST_PEOPLE).0, 1.0e6);
    }

    #[test]
    fn the_catalog_holds_every_standard_snapshot() {
        let standard: Vec<f64> = catalog()
            .stops()
            .iter()
            .filter(|s| s.kind == StopKind::Standard)
            .map(|s| s.age.0)
            .collect();
        assert_eq!(standard, STANDARD_SNAPSHOTS);
        assert!(
            catalog()
                .stops()
                .windows(2)
                .all(|w| w[0].age.0 < w[1].age.0)
        );
    }

    #[test]
    fn modern_and_ancient_cultural_stops() {
        assert_eq!(
            cultural()[..13],
            [
                35., 52., 76., 126., 169., 206., 250., 298., 371., 426., 576., 676., 826.
            ]
        );
        assert_eq!(cultural()[13..40], APPENDIX_A);
        assert_eq!(cultural()[40..], [FIRST_PEOPLE.0]);
        assert_eq!(cultural_stop_grid().len(), 27);
        assert!(cultural().len() <= MAX_CULTURAL_STOPS);
    }

    #[test]
    fn cultural_stops_are_even_on_the_log_scale() {
        // Before rounding, each grid point is a whole number of even steps from 1 ka; rounding to
        // a decade moves it by at most 5 years, a fraction of a step.
        let from = log_position(YearsBp(1.0e3));
        let step = (log_position(YearsBp(CULTURAL_STOP_MAX_AGE)) - from)
            / f64::from(CULTURAL_STOP_INTERVALS);
        assert!((step - 0.00486).abs() < 1e-5, "{step}");
        let mut taken = Vec::new();
        for &age in &cultural()[13..40] {
            let k = (log_position(YearsBp(age)) - from) / step;
            assert!((k - k.round()).abs() < 0.1, "{age} is {k} steps from 1 ka");
            taken.push(k.round() as u32);
        }
        // The steps dropped are those next to the 2 ka, 5 ka and 10 ka snapshots.
        let dropped: Vec<u32> = (1..=CULTURAL_STOP_INTERVALS)
            .filter(|k| !taken.contains(k))
            .collect();
        assert_eq!(dropped, [8, 9, 20, 29]);
    }

    #[test]
    fn generated_cultural_stops_round_to_calendar_decades() {
        assert_eq!(round_to_calendar_decade(YearsBp(4635.4)), YearsBp(4635.0)); // 2610 BCE
        assert_eq!(round_to_calendar_decade(YearsBp(1085.99)), YearsBp(1086.0)); // 940 CE
        assert_eq!(round_to_calendar_decade(YearsBp(2257.06)), YearsBp(2255.0)); // 230 BCE
        // Never past the oldest stop's age: 9975 BCE goes to 9970, not 9980.
        assert_eq!(
            round_to_calendar_decade(YearsBp(12_000.0)),
            YearsBp(11_995.0)
        );
        for YearsBp(age) in cultural_stop_grid() {
            let year = if age <= 2025.0 {
                2026.0 - age
            } else {
                age - 2025.0
            };
            assert_eq!(year % 10.0, 0.0, "{age}");
        }
    }

    #[test]
    fn stops_are_at_least_the_minimum_gap_apart() {
        let stops = catalog().stops();
        let closest = stops
            .windows(2)
            .map(|w| log_position(w[1].age) - log_position(w[0].age))
            .fold(f64::INFINITY, f64::min);
        assert!(closest >= MIN_STOP_GAP_S, "{closest}");
        assert!((closest - 0.0034).abs() < 5e-5, "{closest}");
    }

    #[test]
    fn the_constructor_rejects_close_or_unsorted_stops() {
        let standard = [0.0, 1.0e3, 1.0e4];
        let ok = StopCatalog::new(&standard, &[YearsBp(2.0e3)]).unwrap();
        assert_eq!(ok.stops().len(), 4);
        assert_eq!(
            StopCatalog::new(&standard, &[YearsBp(1.02e3)]),
            Err(CatalogError::TooClose(1.0e3, 1.02e3))
        );
        assert_eq!(
            StopCatalog::new(&standard, &[YearsBp(3.0e3), YearsBp(2.0e3)]),
            Err(CatalogError::Unsorted(2.0e3))
        );
        assert_eq!(
            StopCatalog::new(&[0.0, 1.0e4, 1.0e3], &[]),
            Err(CatalogError::Unsorted(1.0e3))
        );
        assert_eq!(
            StopCatalog::new(&standard, &[YearsBp(1.0e3)]),
            Err(CatalogError::Duplicate(1.0e3))
        );
        assert_eq!(
            StopCatalog::new(&standard, &[YearsBp(2.0e3), YearsBp(2.0e3)]),
            Err(CatalogError::Unsorted(2.0e3))
        );
        let many: Vec<YearsBp> = (1..=MAX_CULTURAL_STOPS + 1)
            .map(|i| YearsBp(2.0e4 * i as f64))
            .collect();
        assert_eq!(
            StopCatalog::new(&standard, &many),
            Err(CatalogError::TooManyCultural(MAX_CULTURAL_STOPS + 1))
        );
        assert_eq!(StopCatalog::new(&[], &[]), Err(CatalogError::Empty));
        // Thirty well-spaced cultural stops are allowed.
        let thirty: Vec<YearsBp> = (0..30).map(|i| YearsBp(2.0e4 * 1.2f64.powi(i))).collect();
        assert!(StopCatalog::new(&standard, &thirty).is_ok());
    }

    #[test]
    fn nearest_is_by_slider_position_and_younger_on_a_tie() {
        let c = StopCatalog::new(&[0.0, 1.0e3, 1.0e4], &[]).unwrap();
        // Exactly half way on the slider between 1 ka and 10 ka.
        let mid = slider_to_years(
            (years_to_slider(YearsBp(1.0e3)) + years_to_slider(YearsBp(1.0e4))) / 2.0,
        );
        assert_eq!(c.nearest(mid), YearsBp(1.0e3));
        assert_eq!(c.nearest(YearsBp(mid.0 + 1.0)), YearsBp(1.0e4));
        // 1555 BCE (3,580 years) snaps to the 1620 BCE stop, not 1340 BCE.
        assert_eq!(catalog().nearest(YearsBp(3580.0)), YearsBp(3645.0));
    }
    #[test]
    fn labels() {
        assert_eq!(format_years_bp(YearsBp(0.0)), "Present");
        assert_eq!(format_years_bp(YearsBp(100.0)), "100 years ago");
        assert_eq!(format_years_bp(YearsBp(9_999.0)), "9,999 years ago");
        assert_eq!(format_years_bp(YearsBp(21_000.0)), "21 thousand years ago");
        assert_eq!(
            format_years_bp(YearsBp(1_500_000.0)),
            "1.5 million years ago"
        );
        assert_eq!(format_years_bp(YearsBp(5_000_000.0)), "5 million years ago");
        assert_eq!(format_years_bp(YearsBp(66.0e6)), "66 million years ago");
        assert_eq!(format_years_bp(YearsBp(540.0e6)), "540 million years ago");
    }
    #[test]
    fn label_unit_boundaries() {
        let l = |v: f64| format_years_bp(YearsBp(v));
        assert_eq!(l(0.49), "Present");
        assert_eq!(l(0.5), "1 year ago");
        assert_eq!(l(1.4), "1 year ago");
        assert_eq!(l(9_999.4), "9,999 years ago");
        assert_eq!(l(9_999.5), "10 thousand years ago");
        assert_eq!(l(999_499.0), "999 thousand years ago");
        assert_eq!(l(999_500.0), "1 million years ago");
        assert_eq!(l(9_949_999.0), "9.9 million years ago");
        assert_eq!(l(9_950_000.0), "10 million years ago");
        assert_eq!(l(10_000_000.0), "10 million years ago");
        // Rounded once, not via tenths (425 tenths would round on to 43).
        assert_eq!(l(42_498_528.9), "42 million years ago");
    }
    #[test]
    fn uneven_stops_read_as_round_ages() {
        let l = |v: f64| format_years_bp(YearsBp(v));
        // 1200, 1350, 1450, 1600, 1655 and 1728 CE.
        assert_eq!(l(826.0), "about 825 years ago");
        assert_eq!(l(676.0), "about 675 years ago");
        assert_eq!(l(576.0), "about 575 years ago");
        assert_eq!(l(426.0), "about 425 years ago");
        assert_eq!(l(371.0), "about 375 years ago");
        assert_eq!(l(298.0), "about 300 years ago");
        // The cultural grid: 940 CE, 1620 BCE, 9440 BCE and 9970 BCE.
        assert_eq!(l(1_086.0), "about 1,100 years ago");
        assert_eq!(l(3_645.0), "about 3,600 years ago");
        assert_eq!(l(11_085.0), "about 11 thousand years ago");
        assert_eq!(l(11_995.0), "about 12 thousand years ago");
        // Round stops and ages between stops keep their own words.
        assert_eq!(l(250.0), "250 years ago");
        assert_eq!(l(1_000.0), "1,000 years ago");
        assert_eq!(l(21_000.0), "21 thousand years ago");
        assert_eq!(l(827.0), "827 years ago");
        assert_eq!(l(11_086.0), "11 thousand years ago");
    }
    #[test]
    fn every_stop_has_its_own_words() {
        let labels: Vec<_> = StopCatalog::shipped()
            .stops()
            .iter()
            .map(|s| format_years_bp(s.age))
            .collect();
        let mut unique = labels.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), labels.len(), "{labels:?}");
    }
    #[test]
    fn snapshots_ascending() {
        assert!(STANDARD_SNAPSHOTS.windows(2).all(|w| w[0] < w[1]));
    }
}
