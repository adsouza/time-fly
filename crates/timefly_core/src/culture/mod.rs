//! Culture in the core (M5 plan, D1–D5; Task 3): the chronology's entries, the regions they
//! caption over, which culture a place belongs to at an age, and the captions' wording.
//!
//! - [`entries`]: [`Chronology`], the validated entries compiled in from
//!   `data/culture/chronology.json`.
//! - [`regions`]: [`Regions`], spherical polygons compiled in from `data/culture/regions.json`.
//! - [`attribution`]: [`culture_at`], the spans and the most recent culture per region.
//! - [`captions`]: [`caption_step`], which caption shows and when (D5).
//! - Here: [`format_entry_date`] and [`caption_text`], D2's wording.

pub mod attribution;
pub mod captions;
pub mod entries;
pub mod regions;

#[cfg(test)]
mod caption_tests;
#[cfg(test)]
mod tests;

use crate::deep_time::YearsBp;

pub use attribution::{Attribution, Span, culture_at, region_culture, span_of};
pub use captions::{
    CAPTION_FADE_IN_S, CAPTION_FADE_OUT_S, CAPTION_HOLD_S, CAPTION_OPACITY, CAPTION_TOTAL_S,
    CAPTION_WINDOW_S, Caption, CaptionChange, CaptionInput, CaptionState, Wording, caption_line,
    caption_step,
};
pub use entries::{Chronology, ChronologyError, Convention, Entry, EntryId, EntryKind};
pub use regions::{Region, RegionError, RegionId, Regions, SphericalPolygon};

/// A year with a thousands separator from five digits up, as the sheet writes it (`8000`,
/// `18,000`).
fn year_text(year: u32) -> String {
    if year < 10_000 {
        return year.to_string();
    }
    let digits = year.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// The entry's date in its source convention (D2): `12,000 BCE`, `850 CE`, `about 45,000 BP`.
pub fn format_entry_date(entry: &Entry) -> String {
    let year = year_text(entry.year);
    match entry.convention {
        Convention::Bce => format!("{year} BCE"),
        Convention::Ce => format!("{year} CE"),
        Convention::ApproxBp => format!("about {year} BP"),
    }
}

/// A game age as a calendar year (`2610 BCE`, `550 CE`), for a span's end, which the core keeps
/// only as a game age. The present is [`PRESENT_CE`].
fn age_year_text(age: YearsBp) -> String {
    let years = age.0.round();
    if years >= PRESENT_CE {
        // 1 BCE is game age PRESENT_CE: there is no year 0.
        format!("{} BCE", year_text((years - PRESENT_CE + 1.0) as u32))
    } else {
        format!("{} CE", year_text((PRESENT_CE - years) as u32))
    }
}

/// The calendar year the game's present is (the chronology's `present_ce`).
const PRESENT_CE: f64 = 2026.0;

/// The name with its first letter capitalised (the sheet writes technologies and events in lower
/// case: `pottery`, `cold snap`).
fn capitalised(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The display name of the region the entry captions over (its polygon id if the table lacks it).
fn place_name<'a>(regions: &'a Regions, entry: &'a Entry) -> &'a str {
    regions
        .id(&entry.polygon)
        .map_or(entry.polygon.as_str(), |r| regions.get(r).name.as_str())
}

/// The entry's caption (D2's table), placed by its polygon's region name:
///
/// | Kind | Wording |
/// |---|---|
/// | `Civilization` | *Natufians · Levant · began 12,000 BCE* |
/// | `Phase` | *Assyrians, new phase · Mesopotamia · 911 BCE* |
/// | `End` | *End of Caral · Andes · 1800 BCE* (the civilization it ends) |
/// | `Admixture` | *Persians arrive · Egypt · 525 BCE* |
/// | `Event` | *Unification · Egypt · 3100 BCE* |
/// | `Technology` | *Pottery · China · by 18,000 BCE* |
pub fn caption_text(chron: &Chronology, regions: &Regions, entry: &Entry) -> String {
    let place = place_name(regions, entry);
    let date = format_entry_date(entry);
    match entry.kind {
        EntryKind::Civilization => format!("{} · {place} · began {date}", entry.display_name()),
        EntryKind::Phase => format!("{}, new phase · {place} · {date}", entry.display_name()),
        EntryKind::End => {
            let ended = entry
                .ends
                .map_or(entry.display_name(), |e| chron.get(e).display_name());
            format!("End of {ended} · {place} · {date}")
        }
        EntryKind::Admixture => format!("{} arrive · {place} · {date}", entry.display_name()),
        EntryKind::Event => format!("{} · {place} · {date}", capitalised(&entry.name)),
        EntryKind::Technology => format!("{} · {place} · by {date}", capitalised(&entry.name)),
    }
}
