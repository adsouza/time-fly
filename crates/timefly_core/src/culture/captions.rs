//! Which caption shows, and when (M5 plan, D5; Task 6). The shell owns the text node and its fade;
//! [`caption_step`] owns the choice.
//!
//! - **Point and age.** The ground point below the fly and the shown age. Only entries whose
//!   polygon holds the point can caption, and none before its date.
//! - **The epoch first.** Older than the Holocene, a stay's first caption names the geologic
//!   epoch ([`epoch_at`]): *Late Cretaceous · Mesozoic era · 100.5 to 66 million years ago*, on the
//!   globe and in a region (owner, 2026-12-04).
//! - **Cultures only.** Captions name civilizations, their phases, ends and arrivals. Inventions
//!   and one-off events and finds never caption (owner, 2026-12-04): they read as the name of the
//!   place in the caption line.
//! - **Eligible** (D5): an entry whose date is at most [`CAPTION_WINDOW_S`] older than the age on
//!   the log scale ([`log_position`]), or whose date the last age change crossed from older to younger, as long as
//!   it is younger than the next older stop: a long jump forward (21 ka to 4,285 years, or to the
//!   present) crosses thousands of years, and their entries are history by then. A civilization
//!   shows this way only while its span still covers the age. In a region
//!   at a stop, also the arrival captions: the culture [`culture_at`] names first (smallest region
//!   first), with how long it has existed, then the place's other entries dated after the next
//!   older stop, oldest first, each with how long before the age it was (*years earlier*; *years
//!   ago* at the present). A civilization that began and ended in that time stays in the data but
//!   not in the list, nor does its end (owner, 2026-12-04).
//! - **One at a time**, in this order: the epoch, the arrival caption, the arrival list (oldest
//!   first), then a
//!   just-crossed date, then the smallest polygon, kind ([`kind_rank`]), the nearest date and the
//!   id. The rest wait until the current one has faded out.
//! - **Stays.** An entry shows once per stay. A new stay starts when the shell's `stay` count
//!   changes (a hop, a region entry or exit) or the age changes; it cancels a caption in flight,
//!   so going back across a date cancels its caption.
//! - **Landmarks** (landmark plan D7, ruling L3): in a region, within a landmark's caption radius
//!   (scaled by its size), its name and the stage shown, *Great Pyramid of Khufu · built around
//!   2560 BCE*. A famous wreck's names the year it sank, an underwater sculpture's the year it was placed. After every culture caption, nearest first, once per stay.
//! - **The centred line.** While "Descending…" or "Reconstructing the world as it was…" shows,
//!   nothing starts, and a caption in flight is cancelled and may show again afterwards.

use std::collections::BTreeSet;

use super::attribution::{culture_at, span_of};
use super::entries::{Chronology, Entry, EntryId, EntryKind};
use super::epochs::{epoch_at, epoch_caption};
use super::regions::Regions;
use super::{capitalised, caption_text, format_entry_date, place_name};
use crate::deep_time::{StopCatalog, YearCe, YearsBp, log_position};
use crate::geo::GeoDir;

/// How far younger than its date, on the log scale, an entry stays eligible on its own (D5).
pub const CAPTION_WINDOW_S: f64 = 0.0025;
/// A caption fades in over this long (seconds).
pub const CAPTION_FADE_IN_S: f64 = 1.0;
/// Then holds at full strength for this long.
pub const CAPTION_HOLD_S: f64 = 5.0;
/// Then fades out over this long.
pub const CAPTION_FADE_OUT_S: f64 = 1.5;
/// A caption's whole time on screen.
pub const CAPTION_TOTAL_S: f64 = CAPTION_FADE_IN_S + CAPTION_HOLD_S + CAPTION_FADE_OUT_S;
/// The caption line's opacity at full strength (D5: about 70%).
pub const CAPTION_OPACITY: f32 = 0.7;

/// How a caption is worded.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Wording {
    /// D2's table: *Natufians · Levant · began 12,000 BCE*.
    Entry,
    /// The culture below on arrival at a stop: *Harappan civilization · Indus Valley · for 350
    /// years, since 2610 BCE*.
    Arrival,
    /// An arrival list entry: *Aryans arrive · South Asia · 90 years earlier, 1750 BCE*.
    Ago,
    /// The geologic epoch: *Late Cretaceous · Mesozoic era · 100.5 to 66 million years ago*.
    Epoch,
}

/// What a caption names: a chronology entry, or an epoch (an index into
/// [`EPOCHS`](super::epochs::EPOCHS)).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    Entry(EntryId),
    Epoch(usize),
    Place(&'static str),
    Eruption(&'static str, &'static str),
    /// A landmark by ID, in the stage of that index (landmark plan D7).
    Landmark(&'static str, usize),
}

/// One caption to show: what it names, how it is worded, and the line.
#[derive(Clone, Debug, PartialEq)]
pub struct Caption {
    pub subject: Subject,
    pub wording: Wording,
    pub text: String,
}

impl Caption {
    /// The entry it names, unless it names an epoch.
    pub fn entry(&self) -> Option<EntryId> {
        match self.subject {
            Subject::Entry(id) => Some(id),
            Subject::Epoch(_)
            | Subject::Place(_)
            | Subject::Eruption(..)
            | Subject::Landmark(..) => None,
        }
    }
}

/// What the shell should do with the caption line this frame.
#[derive(Clone, Debug, PartialEq)]
pub enum CaptionChange {
    /// Start fading this caption in (replacing nothing: the line is free).
    Show(Caption),
    /// Take the caption in flight down at once.
    Cancel,
    None,
}

/// What [`caption_step`] remembers between frames.
#[derive(Clone, Debug, PartialEq)]
pub struct CaptionState {
    /// What was shown in this stay (an arrival caption counts as its civilization's).
    pub shown: BTreeSet<Subject>,
    /// The caption in flight and the time it started (seconds).
    pub current: Option<(Subject, f64)>,
    /// The age at the last step.
    pub last_age: YearsBp,
    /// The age before the last age change (equal to `last_age` until one happens).
    pub changed_from: YearsBp,
    /// The shell's stay count at the last step.
    pub stay: u32,
}

impl CaptionState {
    /// A fresh state at `age` and stay count `stay`, nothing shown.
    pub fn new(age: YearsBp, stay: u32) -> CaptionState {
        CaptionState {
            shown: BTreeSet::new(),
            current: None,
            last_age: age,
            changed_from: age,
            stay,
        }
    }
}

/// What the shell gathers each frame for [`caption_step`].
#[derive(Copy, Clone, Debug)]
pub struct CaptionInput<'a> {
    pub chron: &'a Chronology,
    pub regions: &'a Regions,
    pub stops: &'a StopCatalog,
    /// The ground point below the fly.
    pub geo: GeoDir,
    /// The shown age.
    pub age: YearsBp,
    /// The shell's stay count: it goes up on a hop, a region entry and a region exit.
    pub stay: u32,
    /// Whether the fly is in a region (arrival captions are a region's).
    pub in_region: bool,
    /// Whether the dive or reconstruction line is showing.
    pub centred_line_busy: bool,
    /// The clock, in seconds.
    pub now_s: f64,
    /// The Great Wall's sections, once the shell has loaded them (landmark plan Task 10).
    pub wall: Option<&'a crate::landmarks::lines::Sections>,
    /// The canals' courses, once the shell has them (landmark plan Task 11).
    pub canals: Option<&'a crate::landmarks::canals::Courses>,
}

/// D5's kind order for ties: `Civilization`, `End`, `Admixture`, `Phase`, `Event`, `Technology`.
pub fn kind_rank(kind: EntryKind) -> u8 {
    match kind {
        EntryKind::Civilization => 0,
        EntryKind::End => 1,
        EntryKind::Admixture => 2,
        EntryKind::Phase => 3,
        EntryKind::Event => 4,
        EntryKind::Technology => 5,
    }
}

/// Two ages closer than this (years) are the same age.
const SAME_AGE_YEARS: f64 = 0.5;

fn same_age(a: YearsBp, b: YearsBp) -> bool {
    (a.0 - b.0).abs() < SAME_AGE_YEARS
}

/// A count of years: exact up to 1,000, then *about* and two significant figures (D2).
pub fn years_count_text(count: f64) -> String {
    let n = count.round().max(0.0) as u64;
    if n == 1 {
        return "1 year".to_string();
    }
    if n <= 1_000 {
        return format!("{} years", grouped(n));
    }
    let magnitude = 10u64.pow(n.ilog10() - 1);
    let rounded = (n as f64 / magnitude as f64).round() as u64 * magnitude;
    format!("about {} years", grouped(rounded))
}

/// `n` with a comma every three digits from four digits up.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// The line for `entry` worded as `wording` at `age` (D2's arrival wording), its first letter
/// capitalised (the sheet writes `first Australians`). At the entry's own date, the arrival and ago
/// wordings fall back to D2's table (*began 2610 BCE* at the 2610 BCE stop), and so does the epoch
/// wording, which names no entry.
pub fn caption_line(
    chron: &Chronology,
    regions: &Regions,
    entry: &Entry,
    wording: Wording,
    age: YearsBp,
) -> String {
    let since = entry.game_age.0 - age.0;
    if entry.attested_by
        || matches!(wording, Wording::Entry | Wording::Epoch)
        || since < SAME_AGE_YEARS
    {
        return caption_text(chron, regions, entry);
    }
    let place = place_name(regions, entry);
    let date = format_entry_date(entry);
    let count = years_count_text(since);
    if wording == Wording::Arrival {
        let name = capitalised(entry.display_name());
        return format!("{name} · {place} · for {count}, since {date}");
    }
    // The subject as D2 words it, before its last ` · `.
    let full = caption_text(chron, regions, entry);
    let subject = capitalised(full.split(" · ").next().unwrap_or(entry.display_name()));
    // Before the shown age, which is the present only at the present.
    let ago = if age.0 < SAME_AGE_YEARS {
        "ago"
    } else {
        "earlier"
    };
    match entry.kind {
        EntryKind::Civilization => format!("{subject} · {place} · began {count} {ago}, {date}"),
        EntryKind::Technology => format!("{subject} · {place} · {count} {ago}, by {date}"),
        _ => format!("{subject} · {place} · {count} {ago}, {date}"),
    }
}

/// The captioned entries whose polygon holds the point, as ids.
fn entries_here(chron: &Chronology, regions: &Regions, geo: GeoDir) -> Vec<EntryId> {
    let here = regions.containing_by_coast(geo);
    let ids: Vec<&str> = here.iter().map(|&r| regions.get(r).id.as_str()).collect();
    chron
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.is_captioned() && ids.contains(&e.polygon.as_str()))
        .map(|(i, _)| EntryId(i))
        .collect()
}

/// Local history within sight of London's early settlements. A continental chronology entry
/// can cover this reach centuries before it applies there (Rome in 26 CE).
fn early_london_caption(geo: GeoDir, age: YearsBp) -> Option<&'static str> {
    let year = age.date();
    if !(YearCe(-799.0)..YearCe(1066.0)).contains(&year) {
        return None;
    }
    let (lat, lon) = crate::geo::geo_to_latlon(geo);
    if !(51.46..=51.56).contains(&lat) || !(-0.19..=0.0).contains(&lon) {
        return None;
    }
    // Reuse the occupation dates from the city bake. The landscape has its own label in
    // the intervals when there is no town. 43 CE marks the invasion, before the foundation.
    #[derive(serde::Deserialize)]
    struct Dates {
        from: crate::deep_time::YearCe,
        until: crate::deep_time::YearCe,
    }
    #[derive(serde::Deserialize)]
    struct Phase {
        caption: String,
        occupation: Dates,
    }
    #[derive(serde::Deserialize)]
    struct History {
        phases: Vec<Phase>,
    }
    static HISTORY: std::sync::LazyLock<History> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!(
            "../../../../data/culture/cities/early_london.json"
        ))
        .expect("London's occupation phases")
    });
    if let Some(phase) = HISTORY
        .phases
        .iter()
        .find(|p| p.occupation.from <= year && year < p.occupation.until)
    {
        return Some(&phase.caption);
    }
    Some(if year < YearCe(43.0) {
        "Iron Age Britain · Thames valley"
    } else if year < YearCe(47.0) {
        "Roman conquest · Thames valley"
    } else {
        "Post-Roman Britain · Thames valley"
    })
}

pub(super) fn beijing_arrival(lat: f64, lon: f64, year: YearCe) -> Option<&'static str> {
    if !(39.4..=41.1).contains(&lat) || !(115.4..=117.5).contains(&lon) {
        return None;
    }
    if (super::rings::date(1937, 7, 29)..super::rings::date(1945, 8, 15)).contains(&year) {
        return Some("Japanese occupation · Beiping");
    }
    match year.0 {
        220.0..265.0 => Some("Cao Wei · Youzhou"),
        265.0..317.0 => Some("Western Jin · Youzhou"),
        317.0..397.0 => Some("Sixteen Kingdoms · Youzhou"),
        397.0..534.0 => Some("Northern Wei · Youzhou"),
        534.0..550.0 => Some("Eastern Wei · Youzhou"),
        550.0..577.0 => Some("Northern Qi · Youzhou"),
        577.0..581.0 => Some("Northern Zhou · Youzhou"),
        907.0..938.0 => Some("Five Dynasties · Youzhou"),
        938.0..1122.0 => Some("Liao dynasty · Nanjing (Yanjing)"),
        1122.0..1125.0 => Some("Northern Song · Yanshan"),
        1125.0..1153.0 => Some("Jin dynasty · Yanjing"),
        1153.0..1215.0 => Some("Jin dynasty · Zhongdu"),
        1215.0..1271.0 => Some("Mongol Empire · Yanjing"),
        _ => None,
    }
}

/// Year `n` BCE as [`YearCe`] counts it (0 is 1 BCE).
pub(super) use super::rings::bce;

pub(super) fn hanoi_arrival(lat: f64, lon: f64, year: YearCe) -> Option<&'static str> {
    if !(20.4..=21.6).contains(&lat) || !(105.2..=106.5).contains(&lon) {
        return None;
    }
    let d = |y, m, day| super::rings::date(y, m, day).0;
    let eras: &[(f64, f64, &str)] = &[
        (bce(257), bce(179), "Âu Lạc · Cổ Loa"),
        (bce(179), bce(111), "Nanyue · Cổ Loa"),
        (bce(111), 40.0, "Han dynasty · Giao Chỉ"),
        (40.0, 43.0, "Trưng Sisters · Mê Linh"),
        (43.0, 544.0, "Chinese domination · Giao Chỉ (Long Biên)"),
        (544.0, 602.0, "Early Lý (Vạn Xuân) · Long Biên"),
        (602.0, 938.0, "Tang–Sui · Annam Protectorate (Đại La)"),
        (938.0, 968.0, "Ngô dynasty · Cổ Loa"),
        (968.0, 1009.0, "Đinh & Early Lê · Đại Cồ Việt"),
        (1009.0, 1225.0, "Lý dynasty · Đại Việt (Thăng Long)"),
        (1225.0, 1400.0, "Trần dynasty · Đại Việt (Thăng Long)"),
        (1400.0, 1407.0, "Hồ dynasty · Đông Đô"),
        (1407.0, 1428.0, "Ming occupation · Đông Quan"),
        (1428.0, 1527.0, "Later Lê · Đại Việt (Đông Kinh)"),
        (1527.0, 1592.0, "Mạc dynasty · Đông Kinh"),
        (1592.0, 1789.0, "Restored Lê & Trịnh Lords · Đông Kinh"),
        (1789.0, 1802.0, "Tây Sơn · Bắc Thành"),
        (1802.0, 1883.0, "Nguyễn dynasty · Việt Nam (Hà Nội)"),
        (1883.0, d(1945, 3, 9), "French Indochina · Tonkin (Hanoi)"),
        (d(1945, 3, 9), d(1945, 9, 2), "Japanese occupation · Hanoi"),
        (
            d(1945, 9, 2),
            d(1946, 12, 19),
            "Democratic Republic of Vietnam · Hanoi",
        ),
        (d(1946, 12, 19), d(1954, 10, 10), "French-held Hanoi"),
    ];
    eras.iter()
        .find(|&&(start, end, _)| (YearCe(start)..YearCe(end)).contains(&year))
        .map(|&(_, _, text)| text)
}

pub(super) fn xian_arrival(lat: f64, lon: f64, year: YearCe) -> Option<&'static str> {
    if !(34.05..=34.50).contains(&lat) || !(108.60..=109.35).contains(&lon) {
        return None;
    }
    const ERAS: &[(f64, f64, &str)] = &[
        (bce(4800), bce(3600), "Yangshao culture · Banpo"),
        (bce(1046), bce(771), "Western Zhou · Feng-Hao"),
        (bce(350), bce(221), "State of Qin · Xianyang"),
        (bce(221), bce(202), "Qin dynasty · Xianyang"),
        (bce(202), 9.0, "Western Han · Chang'an"),
        (9.0, 25.0, "Xin dynasty · Chang'an"),
        (25.0, 220.0, "Eastern Han · Chang'an"),
        (220.0, 265.0, "Cao Wei · Chang'an"),
        (265.0, 316.0, "Western Jin · Chang'an"),
        (
            316.0,
            582.0,
            "Sixteen Kingdoms & Northern Dynasties · Chang'an",
        ),
        (582.0, 618.0, "Sui dynasty · Daxing"),
        (618.0, 907.0, "Tang dynasty · Chang'an"),
        (907.0, 1127.0, "Five Dynasties & Northern Song · Jingzhao"),
        (1127.0, 1234.0, "Jin dynasty · Jingzhao"),
        (1234.0, 1271.0, "Mongol Empire · Jingzhao"),
        (1271.0, 1368.0, "Yuan dynasty · Fengyuan"),
        (1368.0, 1644.0, "Ming dynasty · Xi'an"),
        (1644.0, 1912.0, "Qing dynasty · Xi'an"),
        (1912.0, 1932.0, "Republic of China · Xi'an"),
        (1932.0, 1945.0, "Republic of China · Xijing"),
        (1945.0, 1949.0, "Republic of China · Xi'an"),
    ];
    ERAS.iter()
        .find(|&&(from, until, _)| YearCe(from) <= year && year < YearCe(until))
        .map(|&(_, _, text)| text)
}

/// A local arrival and the broad chronology polygon it supersedes on this approach.
fn local_arrival(geo: GeoDir, age: YearsBp) -> Option<(&'static str, &'static str)> {
    if let Some(text) = early_london_caption(geo, age) {
        return Some((text, "frangistan"));
    }
    let year = age.date();
    let (lat, lon) = crate::geo::geo_to_latlon(geo);
    if let Some(text) = beijing_arrival(lat, lon, year) {
        return Some((text, "china"));
    }
    if let Some(text) = hanoi_arrival(lat, lon, year) {
        return Some((text, "southeast-asia"));
    }
    if let Some(text) = xian_arrival(lat, lon, year) {
        return Some((text, "china"));
    }
    if let Some(text) = super::palestine::arrival(lon, lat, year) {
        return Some((text, "levant"));
    }
    // The Lilyvale midden and the historic cove anchor the late precolonial
    // landscape. Seasonal use of the shore gives no permanent village plan.
    if (YearCe(1450.0)..YearCe(1788.0)).contains(&year)
        && (-33.867..=-33.854).contains(&lat)
        && (151.205..=151.216).contains(&lon)
    {
        return Some(("Gadigal Country · Warrane (Sydney Cove)", "australia"));
    }
    if (YearCe(1513.0)..YearCe(1527.0)).contains(&year)
        && (-6.137..=-6.119).contains(&lat)
        && (106.8..=106.82).contains(&lon)
    {
        return Some(("Kingdom of Sunda · Sunda Kelapa", "java"));
    }
    // The Husain Shahi period in Bengal overlaps the Mughal conquest of Delhi.
    if (YearCe(1494.0)..YearCe(1538.0)).contains(&year)
        && (23.695..=23.72).contains(&lat)
        && (90.40..=90.427).contains(&lon)
    {
        return Some(("Bengal Sultanate · Dhaka", "india"));
    }
    // Only the central harbour and its two shores. The island and southern
    // Kowloon were ceded separately, in August 1842 and October 1860.
    if (114.14..=114.195).contains(&lon) && (22.265..=22.325).contains(&lat) {
        let cession = if lat < 22.29 {
            YearCe(1842.0 + 240.0 / 365.0)
        } else {
            YearCe(1860.0 + 297.0 / 366.0)
        };
        if year >= cession && year < super::rings::date(1997, 7, 1) {
            let text = if (YearCe(1941.0 + 358.0 / 365.0)..YearCe(1945.0 + 241.0 / 365.0))
                .contains(&year)
            {
                "Japanese occupation · Hong Kong"
            } else {
                "British Hong Kong · Victoria Harbour"
            };
            return Some((text, "china"));
        }
    }
    if (YearCe(1886.0)..YearCe(1950.0)).contains(&year)
        && (-26.215..=-26.17).contains(&lat)
        && (28.025..=28.067).contains(&lon)
    {
        return Some(("Johannesburg · Witwatersrand goldfields", "southern-africa"));
    }
    if (YearCe(1518.0)..YearCe(1687.0)).contains(&year)
        && (17.37..=17.393).contains(&lat)
        && (78.392..=78.413).contains(&lon)
    {
        return Some(("Qutb Shahi sultanate · Golkonda", "south-india"));
    }
    None
}

/// The captions eligible now, in the order they should show.
fn queue(input: &CaptionInput, changed_from: YearsBp) -> Vec<Caption> {
    let CaptionInput {
        chron,
        regions,
        stops,
        geo,
        age,
        ..
    } = *input;
    let (lat, lon) = crate::geo::geo_to_latlon(geo);
    let year = age.date();
    let mut here = entries_here(chron, regions, geo);
    let in_region = |polygon: &str| here.iter().any(|&id| chron.get(id).polygon == polygon);
    let territory = super::territories::area(lon, lat);
    let year_ce = age.date();
    let regional = regional_arrival(lon, lat, year_ce, territory, in_region);
    let colonies = (YearCe(1732.0)..YearCe(1776.0 + 185. / 366.)).contains(&year)
        && (in_region("thirteen-colonies")
            // The simplified Delaware River boundary misses part of Philadelphia.
            || in_region("lenapehoking"));
    let communities = super::homelands::communities(lon, lat, year_ce, territory, in_region);
    let q = Queue {
        chron,
        regions,
        geo,
        age,
        next_older: stops.next(age),
        nunaat: territory == Some(super::rings::Area::Nunaat),
        has_regional_arrival: regional.is_some() || !communities.is_empty(),
        local: local_arrival(geo, age),
    };
    // A local period replaces the broad Levant culture, but dated arrivals
    // (for example the Persians in 539 BCE) still belong in the history.
    here.retain(|&id| {
        q.relevant(id)
            || (chron.get(id).polygon == "levant" && chron.get(id).kind == EntryKind::Admixture)
    });
    let mut out: Vec<Caption> = Vec::new();
    if let Some(epoch) = epoch_at(age) {
        out.push(Caption {
            subject: Subject::Epoch(epoch),
            wording: Wording::Epoch,
            text: epoch_caption(epoch),
        });
    }
    let at_stop = input.in_region && stops.stops().iter().any(|s| same_age(s.age, age));
    if at_stop {
        q.stop_captions(&here, regional, communities, colonies, &mut out);
    }
    q.recent_captions(&here, changed_from, &mut out);
    // Landmarks last, nearest first, so a culture's caption is never cut short (landmark plan
    // D7). They stand only in a region's close-up detail.
    if input.in_region {
        out.extend(landmark_captions(input));
    }
    out
}

/// The region-wide arrival caption at a place, if any: a disputed or occupied territory's own,
/// else the regional one, else the broad Southern Africa and Mainland China lines.
fn regional_arrival(
    lon: f64,
    lat: f64,
    year: crate::deep_time::YearCe,
    territory: Option<super::rings::Area>,
    in_region: impl Fn(&str) -> bool,
) -> Option<&'static str> {
    let regional = super::regional::arrival(lon, lat, year).filter(|_| {
        // Some small islands and inlets fall outside the simplified regions.
        // Allow a coastal sample within about 5 km of the detailed shore.
        [
            "northern-eurasia",
            "steppes",
            "north-america",
            "isthmus",
            "lesser-antilles",
        ]
        .iter()
        .any(|p| in_region(p))
            || [(0., 0.), (0.04, 0.), (-0.04, 0.), (0., 0.04), (0., -0.04)]
                .iter()
                .any(|&(dy, dx)| crate::hydrology::coastmask::land_at(lat + dy, lon + dx))
    });
    // The Siraya coast round Tainan, then the Dutch at Zeelandia, have entries of their own; the
    // island-wide line speaks for the rest of Taiwan.
    let siraya_coast =
        (YearCe(1500.0)..YearCe(1662.0)).contains(&year) && in_region("southwest-taiwan");
    territory
        .filter(|_| !siraya_coast)
        .and_then(|area| area.arrival(lon, lat, year))
        .or(regional)
        .or_else(|| {
            // Toutswe and Schroda share the broad Southern Africa polygon
            // in the source. The local arrivals above locate each site.
            ((YearCe(700.0)..YearCe(1300.0)).contains(&year) && in_region("southern-africa"))
                .then_some("Farming and pastoral communities · Southern Africa")
        })
}

/// What [`queue`] knows of the place and date while it lines up entry captions.
struct Queue<'a> {
    chron: &'a Chronology,
    regions: &'a Regions,
    geo: GeoDir,
    age: YearsBp,
    /// The next older stop.
    next_older: YearsBp,
    /// The place is in Nunaat (Arctic wording).
    nunaat: bool,
    /// A regional arrival or a community caption stands here.
    has_regional_arrival: bool,
    /// The local arrival here and the polygon it replaces ([`local_arrival`]).
    local: Option<(&'static str, &'static str)>,
}

impl Queue<'_> {
    fn caption(&self, id: EntryId, wording: Wording) -> Caption {
        let e = self.chron.get(id);
        let mut text = caption_line(self.chron, self.regions, e, wording, self.age);
        if self.nunaat && e.region == "arctic" {
            text = text
                .replace(" · Eastern Arctic · ", " · Nunaat · ")
                .replace(" · Arctic · ", " · Nunaat · ");
        }
        Caption {
            subject: Subject::Entry(id),
            wording,
            text,
        }
    }

    /// Applies to both the arrival and the queued history. A second, continent-wide
    /// civilization would otherwise follow the local one.
    fn relevant(&self, id: EntryId) -> bool {
        let entry = self.chron.get(id);
        if entry.polygon == "thirteen-colonies" {
            // The 1607 entry marks Jamestown. It cannot date all thirteen
            // colonies or serve as the cultural identity of the whole coast.
            return false;
        }
        if self.has_regional_arrival
            && matches!(entry.kind, EntryKind::Civilization | EntryKind::End)
        {
            return false;
        }
        // The local arrival also stands for the smaller regions drawn inside the one it
        // replaces: Beijing's Jin line over North China's, Hanoi's dynasties over Vietnam's.
        self.local.is_none_or(|(_, polygon)| {
            let area = |id: &str| self.regions.id(id).map(|r| self.regions.area_km2(r));
            match (area(&entry.polygon), area(polygon)) {
                (Some(inner), Some(outer)) => entry.polygon != polygon && inner > outer,
                _ => entry.polygon != polygon,
            }
        })
    }

    /// Began and ended since the next older stop, or the end of one that did: kept in the data,
    /// left out of captions (owner, 2026-12-04).
    fn came_and_went(&self, id: EntryId) -> bool {
        let e = self.chron.get(id);
        match e.kind {
            EntryKind::Civilization => {
                e.game_age.0 < self.next_older.0
                    && span_of(self.chron, id)
                        .end
                        .is_some_and(|end| end.0 >= self.age.0)
            }
            EntryKind::End => e
                .ends
                .is_some_and(|civ| self.chron.get(civ).game_age.0 < self.next_older.0),
            _ => false,
        }
    }

    /// The civilization that holds this ground now: the smallest region's.
    fn arriving(&self) -> Option<EntryId> {
        culture_at(self.chron, self.regions, self.geo, self.age)
            .into_iter()
            .find(|a| self.relevant(a.civilization))
            .map(|a| a.civilization)
    }

    /// A civilization that began over a wider region than the arriving one's: it did not reach
    /// the ground the narrower region marks out (the Qing in 1644 did not hold Yarkent's
    /// Kashgar, nor the Mughals Goa in 1526).
    fn overshadowed(&self, id: EntryId, arrival: Option<EntryId>) -> bool {
        let area = |id: EntryId| {
            let region = self.regions.id(&self.chron.get(id).polygon);
            region.map(|r| self.regions.area_km2(r))
        };
        self.chron.get(id).kind == EntryKind::Civilization
            && arrival.is_some_and(|here| area(id) > area(here))
    }

    /// A stop's captions in a region: eruptions, arrivals, the arriving civilization, what began
    /// since the next older stop (oldest first) and the Thirteen Colonies.
    fn stop_captions(
        &self,
        here: &[EntryId],
        regional: Option<&'static str>,
        communities: Vec<&'static str>,
        colonies: bool,
        out: &mut Vec<Caption>,
    ) {
        let (chron, age) = (self.chron, self.age);
        for (id, event, text) in crate::region::volcano::eruptions(
            crate::geo::geo_to_render(self.geo),
            age,
            self.next_older,
        ) {
            out.push(Caption {
                subject: Subject::Eruption(id, event),
                wording: Wording::Entry,
                text,
            });
        }
        let arrivals = self.local.map(|(text, _)| text).or(regional);
        let has_local_arrival = self.local.is_some() || self.has_regional_arrival;
        for text in arrivals.into_iter().chain(communities) {
            out.push(Caption {
                subject: Subject::Place(text),
                wording: Wording::Arrival,
                text: text.into(),
            });
        }
        let arrival = self.arriving();
        if let Some(civ) = arrival {
            out.push(self.caption(civ, Wording::Arrival));
        } else if !has_local_arrival {
            let (lat, lon) = crate::geo::geo_to_latlon(self.geo);
            if let Some(text) = super::hominins::caption_at(lat, lon, age) {
                out.push(Caption {
                    subject: Subject::Place(text),
                    wording: Wording::Arrival,
                    text: text.into(),
                });
            }
        }
        let mut since: Vec<EntryId> = here
            .iter()
            .copied()
            .filter(|&id| {
                let e = chron.get(id);
                Some(id) != arrival
                    && e.game_age.0 < self.next_older.0
                    && e.game_age.0 >= age.0
                    && !self.came_and_went(id)
                    && !self.overshadowed(id, arrival)
            })
            .collect();
        // Oldest first; the chronology is sorted oldest first, so ties keep its order.
        since.sort_by(|a, b| {
            chron
                .get(*b)
                .game_age
                .0
                .total_cmp(&chron.get(*a).game_age.0)
                .then(a.cmp(b))
        });
        out.extend(since.into_iter().map(|id| self.caption(id, Wording::Ago)));
        if colonies {
            let text = "Thirteen Colonies · British America";
            out.push(Caption {
                subject: Subject::Place(text),
                wording: if arrival.is_none() && !has_local_arrival {
                    Wording::Arrival
                } else {
                    Wording::Entry
                },
                text: text.into(),
            });
        }
    }

    /// The entries not yet captioned that began within the caption window or were crossed since
    /// `changed_from`: crossed first, then the smallest polygon, kind, nearest date.
    fn recent_captions(&self, here: &[EntryId], changed_from: YearsBp, out: &mut Vec<Caption>) {
        let (chron, regions, age) = (self.chron, self.regions, self.age);
        let s_age = log_position(age);
        // Only since the next older stop: a long jump forward crosses whole eras.
        let crossed = |e: &Entry| {
            e.game_age.0 >= age.0
                && e.game_age.0 < changed_from.0
                && e.game_age.0 < self.next_older.0
        };
        // A civilization only while it lasts.
        let current = |id: EntryId| {
            chron.get(id).kind != EntryKind::Civilization || span_of(chron, id).covers(age)
        };
        let arrival = self.arriving();
        let mut rest: Vec<(bool, EntryId)> = here
            .iter()
            .copied()
            .filter(|id| out.iter().all(|c| c.entry() != Some(*id)))
            .filter(|&id| current(id) && !self.came_and_went(id))
            .filter(|&id| !self.overshadowed(id, arrival))
            .filter_map(|id| {
                let e = chron.get(id);
                let windowed =
                    e.game_age.0 >= age.0 && log_position(e.game_age) - s_age <= CAPTION_WINDOW_S;
                (windowed || crossed(e)).then_some((crossed(e), id))
            })
            .collect();
        let area = |id: EntryId| {
            regions
                .id(&chron.get(id).polygon)
                .map_or(f64::INFINITY, |r| regions.area_km2(r))
        };
        rest.sort_by(|(ca, a), (cb, b)| {
            let (ea, eb) = (chron.get(*a), chron.get(*b));
            cb.cmp(ca)
                .then(area(*a).total_cmp(&area(*b)))
                .then(kind_rank(ea.kind).cmp(&kind_rank(eb.kind)))
                .then((ea.game_age.0 - age.0).total_cmp(&(eb.game_age.0 - age.0)))
                .then(a.cmp(b))
        });
        out.extend(
            rest.into_iter()
                .map(|(_, id)| self.caption(id, Wording::Entry)),
        );
    }
}

impl CaptionInput<'_> {
    /// The name of the nearest landmark that captions here, without its stage: *Great Pyramid of
    /// Khufu*.
    pub fn landmark(&self) -> Option<String> {
        let nearest = landmark_captions(self).into_iter().next()?;
        nearest.text.split(" · ").next().map(str::to_owned)
    }
}

/// The landmarks' captions near the fly, nearest first. The Great Wall, a line rather than a
/// footprint, captions within its own reach of the nearest stretch, in the look there; ground
/// marks (the Nazca lines) within theirs of the nearest mark.
fn landmark_captions(input: &CaptionInput) -> Vec<Caption> {
    use crate::landmarks::{canals, lines, marks, wrecks};
    let (geo, age) = (input.geo, input.age);
    let mut near: Vec<(f64, Caption)> = crate::landmarks::near(geo, age)
        .into_iter()
        .map(|n| {
            let caption = Caption {
                subject: Subject::Landmark(n.entry.id.as_str(), n.stage),
                wording: Wording::Entry,
                text: crate::landmarks::caption_text(n.entry, &n.entry.stages[n.stage]),
            };
            (n.distance_m, caption)
        })
        .collect();
    let (lat, lon) = crate::geo::geo_to_latlon(geo);
    let wall = input
        .wall
        .and_then(|w| lines::near(w, [lat, lon], age, lines::CAPTION_RADIUS_M));
    if let Some((look, d)) = wall {
        near.push((
            d,
            Caption {
                subject: Subject::Landmark(look.landmark_id(), look.code()),
                wording: Wording::Entry,
                text: lines::caption_text(&look),
            },
        ));
    }
    let canal = input
        .canals
        .and_then(|c| canals::near(c, [lat, lon], age, canals::CAPTION_RADIUS_M));
    if let Some((canal, text, d)) = canal {
        near.push((d, landmark_caption(canal.id.as_str(), text)));
    }
    if let Some((site, text, d)) = marks::near([lat, lon], age, marks::CAPTION_RADIUS_M) {
        near.push((d, landmark_caption(site.id.as_str(), text)));
    }
    let falling = crate::falls::near(crate::geo::geo_to_render(geo), age);
    near.extend(falling.map(|(site, d)| (d, landmark_caption(&site.falls.name, site.caption()))));
    let lying = wrecks::near(geo, age, wrecks::CAPTION_RADIUS_M);
    near.extend(lying.map(|(wreck, d)| (d, landmark_caption(&wreck.name, wreck.caption()))));
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, c)| c).collect()
}

/// A canal's or ground mark's caption, coded by its text.
fn landmark_caption(id: &'static str, text: String) -> Caption {
    Caption {
        subject: Subject::Landmark(id, crate::landmarks::canals::caption_code(&text)),
        wording: Wording::Entry,
        text,
    }
}

/// One frame of D5: what the caption line should do, and the state for the next frame (see the
/// module notes).
pub fn caption_step(input: &CaptionInput, state: &CaptionState) -> (CaptionChange, CaptionState) {
    let mut next = state.clone();
    let age_changed = !same_age(input.age, state.last_age);
    if age_changed {
        next.changed_from = state.last_age;
        next.last_age = input.age;
    }
    if age_changed || input.stay != state.stay {
        next.stay = input.stay;
        next.shown.clear();
        if next.current.take().is_some() {
            return (CaptionChange::Cancel, next);
        }
    }

    if let Some((id, started)) = next.current {
        if input.centred_line_busy {
            // It may show again once the line has gone.
            next.shown.remove(&id);
            next.current = None;
            return (CaptionChange::Cancel, next);
        }
        if input.now_s - started < CAPTION_TOTAL_S {
            return (CaptionChange::None, next);
        }
        next.current = None;
    }
    if input.centred_line_busy {
        return (CaptionChange::None, next);
    }

    match queue(input, next.changed_from)
        .into_iter()
        .find(|c| !next.shown.contains(&c.subject))
    {
        Some(caption) => {
            next.shown.insert(caption.subject);
            next.current = Some((caption.subject, input.now_s));
            (CaptionChange::Show(caption), next)
        }
        None => (CaptionChange::None, next),
    }
}
