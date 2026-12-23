//! Which culture a place belongs to at an age (M5 plan, D5's attribution query; rulings O3).
//!
//! - **Spans.** A `Civilization` starts a span at its date. The span closes at its end date (the
//!   mapping's), the first later `End` that names it, or the first later `Civilization` that
//!   `replaces` it, whichever comes first; at that date it is already closed. Nothing is attributed
//!   before a span starts.
//! - **Most recent.** Of the spans covering the age in a region, the one started or renewed most
//!   recently wins: a `Phase` (a later row with the same name, in the same column, while the span is
//!   open) renews its span, as O3 counts it for ends. Ties go to the later row.
//! - **Per region.** Each region containing the point is asked on its own, smallest first, with the
//!   entries whose `polygon` is that region. A region with no covering span returns nothing.
//! - **Admixtures** are the region's `Admixture` entries dated from the span's start to the age.

use super::entries::{Chronology, EntryId, EntryKind};
use super::overreach::denied;
use super::regions::{RegionId, Regions};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon};

/// One region's culture at an age.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribution {
    pub region: RegionId,
    pub civilization: EntryId,
    pub admixtures: Vec<EntryId>,
}

/// A civilization's span: its start, the age it closes at (if it does), and its renewals.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub civilization: EntryId,
    pub start: YearsBp,
    pub end: Option<YearsBp>,
    pub renewals: Vec<YearsBp>,
}

impl Span {
    /// Whether the span covers `age`: started (at or before it) and not yet closed.
    pub fn covers(&self, age: YearsBp) -> bool {
        age.0 <= self.start.0 && self.end.is_none_or(|end| age.0 > end.0)
    }

    /// The game age of the span's latest start or renewal by `age` (smaller is more recent).
    fn latest_by(&self, age: YearsBp) -> f64 {
        self.renewals
            .iter()
            .filter(|r| r.0 >= age.0)
            .fold(self.start.0, |m, r| m.min(r.0))
    }
}

/// The span of the civilization at `civ`.
pub fn span_of(chron: &Chronology, civ: EntryId) -> Span {
    let entries = chron.entries();
    let c = &entries[civ.0];
    debug_assert_eq!(c.kind, EntryKind::Civilization);
    let linked = entries[civ.0 + 1..]
        .iter()
        .filter(|e| e.ends == Some(civ) || e.replaces == Some(civ))
        .map(|e| e.game_age)
        .next();
    // The earlier of the two closes it: the larger game age.
    let end = match (linked, c.end) {
        (Some(a), Some(b)) => Some(if a.0 >= b.0 { a } else { b }),
        (a, b) => a.or(b),
    };
    let renewals = entries
        .iter()
        .enumerate()
        .filter(|&(i, e)| {
            e.kind == EntryKind::Phase
                && e.region == c.region
                && e.name == c.name
                && phase_target(chron, EntryId(i)) == Some(civ)
        })
        .map(|(_, e)| e.game_age)
        .collect();
    Span {
        civilization: civ,
        start: c.game_age,
        end,
        renewals,
    }
}

/// The civilization a `Phase` renews: the latest earlier `Civilization` with its name in its column
/// whose span is open at the phase's date.
pub fn phase_target(chron: &Chronology, phase: EntryId) -> Option<EntryId> {
    let entries = chron.entries();
    let p = &entries[phase.0];
    (0..phase.0).rev().map(EntryId).find(|&i| {
        let e = &entries[i.0];
        e.kind == EntryKind::Civilization && e.region == p.region && e.name == p.name && {
            let closed = entries[i.0 + 1..phase.0]
                .iter()
                .any(|x| x.ends == Some(i) || x.replaces == Some(i))
                || e.end.is_some_and(|end| end.0 >= p.game_age.0);
            !closed
        }
    })
}

/// The culture of `region` at `age`, if a span covers it (see the module notes).
pub fn region_culture(
    chron: &Chronology,
    regions: &Regions,
    region: RegionId,
    age: YearsBp,
) -> Option<Attribution> {
    let id = &regions.get(region).id;
    let entries = chron.entries();
    let best = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.kind == EntryKind::Civilization && &e.polygon == id && e.game_age.0 >= age.0
        })
        .map(|(i, _)| span_of(chron, EntryId(i)))
        .filter(|s| s.covers(age))
        // Most recent start or renewal; ties to the later row.
        .min_by(|a, b| {
            a.latest_by(age)
                .total_cmp(&b.latest_by(age))
                .then(b.civilization.cmp(&a.civilization))
        })?;
    let admixtures = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.kind == EntryKind::Admixture
                && &e.polygon == id
                && e.game_age.0 <= best.start.0
                && e.game_age.0 >= age.0
        })
        .map(|(i, _)| EntryId(i))
        .collect();
    Some(Attribution {
        region,
        civilization: best.civilization,
        admixtures,
    })
}

/// The cultures at `geo` and `age`: one per region containing the point that has a covering span,
/// smallest region first (D5). A culture is left out where its region is wider than its lands
/// ([`super::overreach`]).
pub fn culture_at(
    chron: &Chronology,
    regions: &Regions,
    geo: GeoDir,
    age: YearsBp,
) -> Vec<Attribution> {
    let (lat, lon) = geo_to_latlon(geo);
    regions
        .containing_by_coast(geo)
        .into_iter()
        .filter_map(|r| region_culture(chron, regions, r, age))
        .filter(|a| {
            let e = chron.get(a.civilization);
            !denied(e.label.as_ref().unwrap_or(&e.name), lon, lat, age.date())
        })
        .collect()
}
