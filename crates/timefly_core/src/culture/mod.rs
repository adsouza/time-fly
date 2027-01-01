//! Culture in the core (M5 plan, D1–D5; Task 3): the chronology's entries, the regions they
//! caption over, which culture a place belongs to at an age, and the captions' wording.
//!
//! - [`entries`]: [`Chronology`], the validated entries compiled in from
//!   `data/culture/chronology.json`.
//! - [`regions`]: [`Regions`], spherical polygons compiled in from `data/culture/regions.json`.
//! - [`attribution`]: [`culture_at`], the spans and the most recent culture per region.
//! - [`captions`]: [`caption_step`], which caption shows and when (D5).
//! - [`epochs`]: the geologic epoch at a deep-time age, and its caption.
//! - Here: [`format_entry_date`] and [`caption_text`], D2's wording.

mod africa;
mod asia;
mod atlantic;
pub mod attribution;
pub mod captions;
mod colonies;
mod dated;
pub mod districts;
pub(crate) mod empires;
mod english_names;
pub mod entries;
pub mod epochs;
mod eras;
mod gaps;
mod homelands;
pub mod hominins;
mod isles;
pub mod kites;
mod occupations;
mod overreach;
mod palestine;
mod parts;
pub mod political;
mod regional;
pub mod regions;
mod rings;
mod settler;
mod since;
mod territories;

#[cfg(test)]
mod caption_tests;
#[cfg(test)]
mod tests;

pub use attribution::{Attribution, Span, culture_at, region_culture, span_of};
pub use captions::{
    CAPTION_FADE_IN_S, CAPTION_FADE_OUT_S, CAPTION_HOLD_S, CAPTION_OPACITY, CAPTION_TOTAL_S,
    CAPTION_WINDOW_S, Caption, CaptionChange, CaptionInput, CaptionState, Subject, Wording,
    caption_line, caption_step,
};
pub use entries::{Chronology, ChronologyError, Convention, Entry, EntryId, EntryKind};
pub use epochs::{EPOCHS, Epoch, epoch_at, epoch_caption};
pub use hominins::Hominin;
pub use regions::{Region, RegionError, RegionId, Regions, SphericalPolygon};
pub use territories::province_names;

/// A dated row's name, and its first and last dates.
#[cfg(test)]
pub(crate) type DatedRow = (String, crate::deep_time::YearCe, crate::deep_time::YearCe);

/// Every dated row of the rulers' tables, by table.
#[cfg(test)]
pub(crate) fn dated_rows() -> [(&'static str, Vec<DatedRow>); 5] {
    [
        ("asia", asia::dated_rows()),
        ("atlantic", atlantic::dated_rows()),
        ("gaps", gaps::dated_rows()),
        ("overreach", overreach::dated_rows()),
        ("dated", dated::dated_rows()),
    ]
}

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
/// Where that region bears the culture's own name (England over England, Sumer over Sumer), its
/// sheet column's region names the place instead, so the caption doesn't say the name twice:
/// *England · Frangistan*, *Thirteen Colonies · North America*.
fn place_name<'a>(regions: &'a Regions, entry: &'a Entry) -> &'a str {
    let name = |id: &'a str| regions.id(id).map(|r| regions.get(r).name.as_str());
    let place = name(&entry.polygon).unwrap_or(entry.polygon.as_str());
    if same_name(place, entry.display_name())
        && let Some(column) = name(&entry.region)
        && !same_name(column, place)
    {
        return column;
    }
    place
}

/// Whether two names are the same but for case, spaces and punctuation.
fn same_name(a: &str, b: &str) -> bool {
    let key = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    key(a) == key(b)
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
        EntryKind::Civilization if entry.attested_by => {
            format!("{} · {place} · present by {date}", entry.display_name())
        }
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
