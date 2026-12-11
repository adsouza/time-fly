//! The chronology's entries (M5 plan, D1 and D2), compiled in from `data/culture/chronology.json`
//! (baked by `timefly-bake chronology` from the owner's sheet and the reviewed mapping).

use std::sync::OnceLock;

use crate::deep_time::YearsBp;

/// What an entry is, and what it does to attribution (D2).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum EntryKind {
    /// Starts a span.
    Civilization,
    /// A later row naming a civilization whose span is still open: renews it, starts nothing.
    Phase,
    /// Ends the span its `ends` names.
    End,
    /// Joins the open span's admixtures; ends nothing.
    Admixture,
    Event,
    Technology,
}

impl EntryKind {
    fn parse(s: &str) -> Option<EntryKind> {
        Some(match s {
            "Civilization" => EntryKind::Civilization,
            "Phase" => EntryKind::Phase,
            "End" => EntryKind::End,
            "Admixture" => EntryKind::Admixture,
            "Event" => EntryKind::Event,
            "Technology" => EntryKind::Technology,
            _ => return None,
        })
    }
}

/// How the sheet wrote the entry's year (D1).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Convention {
    Bce,
    Ce,
    ApproxBp,
}

/// An entry's index in [`Chronology::entries`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(pub usize);

/// One row of the chronology (D1's entry fields).
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// `<region>-<slug(name)>-<convention><year>`.
    pub id: String,
    /// The sheet's column.
    pub region: String,
    pub name: String,
    pub kind: EntryKind,
    pub convention: Convention,
    /// The year as written, in its convention.
    pub year: u32,
    /// The sheet's year cell as written (`18,000`, `850`).
    pub source_text: String,
    pub game_age: YearsBp,
    pub uncertain: bool,
    /// The date bounds evidence of presence rather than a founding.
    pub attested_by: bool,
    /// The region whose outline it captions over: its column's, or a smaller override (D3).
    pub polygon: String,
    /// For an `End`: the civilization it ends.
    pub ends: Option<EntryId>,
    /// For a `Civilization`: the one it closes in its column (Appendix B).
    pub replaces: Option<EntryId>,
    /// For a `Civilization`: the game age its span closes at, from the mapping's end dates (younger
    /// than its start). `None` for a culture still here, or one an `End` or a successor closes.
    pub end: Option<YearsBp>,
    /// The name captions show, where the sheet's reads as something else (the mapping's
    /// `labels`: *Harappa* reads as the city, so the civilization shows as *Harappan
    /// civilization*). `None` shows [`Entry::name`].
    pub label: Option<String>,
}

impl Entry {
    /// The name captions show: the label if the mapping gives one, else the sheet's name.
    pub fn display_name(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.name)
    }

    /// Whether captions name it: civilizations, their phases, ends and arrivals. Inventions
    /// (`Technology`) and one-off events and finds (`Event`) stay out of captions (owner,
    /// 2026-12-04); farming and settlements still read them.
    pub fn is_captioned(&self) -> bool {
        !matches!(self.kind, EntryKind::Technology | EntryKind::Event)
    }
}

/// Why a chronology was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum ChronologyError {
    Malformed(String),
    Unsorted(String),
    DuplicateId(String),
    UnknownLink(String),
    BadLink(String),
}

/// The validated chronology: entries oldest first, ids unique, and every `ends` and `replaces`
/// naming an earlier `Civilization` in the same column.
#[derive(Clone, Debug)]
pub struct Chronology {
    entries: Vec<Entry>,
}

/// A raw entry before its links resolve: `(entry, ends id, replaces id)`.
pub type PendingEntry = (Entry, Option<String>, Option<String>);

impl Chronology {
    /// Validates `entries` with their links given as ids (see [`Chronology`]).
    pub fn new(raw: Vec<PendingEntry>) -> Result<Chronology, ChronologyError> {
        for pair in raw.windows(2) {
            if pair[1].0.game_age.0 > pair[0].0.game_age.0 {
                return Err(ChronologyError::Unsorted(pair[1].0.id.clone()));
            }
        }
        let mut entries: Vec<Entry> = Vec::with_capacity(raw.len());
        for (mut entry, ends, replaces) in raw {
            if entries.iter().any(|e| e.id == entry.id) {
                return Err(ChronologyError::DuplicateId(entry.id));
            }
            let link =
                |target: Option<String>, what: &str| -> Result<Option<EntryId>, ChronologyError> {
                    let Some(target) = target else {
                        return Ok(None);
                    };
                    let at = entries.iter().position(|e| e.id == target).ok_or_else(|| {
                        ChronologyError::UnknownLink(format!("{} {what} {target}", entry.id))
                    })?;
                    let named = &entries[at];
                    if named.kind != EntryKind::Civilization || named.region != entry.region {
                        return Err(ChronologyError::BadLink(format!(
                            "{} {what} {target}",
                            entry.id
                        )));
                    }
                    Ok(Some(EntryId(at)))
                };
            entry.ends = link(ends, "ends")?;
            entry.replaces = link(replaces, "replaces")?;
            let ends_ok = (entry.kind == EntryKind::End) == entry.ends.is_some();
            let replaces_ok = entry.replaces.is_none() || entry.kind == EntryKind::Civilization;
            let end_ok = entry.end.is_none_or(|end| {
                entry.kind == EntryKind::Civilization && end.0 < entry.game_age.0
            });
            if !ends_ok || !replaces_ok || !end_ok {
                return Err(ChronologyError::BadLink(entry.id));
            }
            entries.push(entry);
        }
        Ok(Chronology { entries })
    }

    /// Parses and validates a `chronology.json` table.
    pub fn from_json(text: &str) -> Result<Chronology, ChronologyError> {
        let bad = |what: &str| ChronologyError::Malformed(what.to_string());
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| ChronologyError::Malformed(e.to_string()))?;
        let mut raw: Vec<PendingEntry> = Vec::new();
        for e in value["entries"].as_array().ok_or_else(|| bad("entries"))? {
            let text_of = |key: &str| e[key].as_str().map(str::to_string).ok_or_else(|| bad(key));
            let id = text_of("id")?;
            let kind =
                EntryKind::parse(e["kind"].as_str().unwrap_or("")).ok_or_else(|| bad(&id))?;
            let convention = match e["convention"].as_str() {
                Some("bce") => Convention::Bce,
                Some("ce") => Convention::Ce,
                Some("approx_bp") => Convention::ApproxBp,
                _ => return Err(bad(&id)),
            };
            let year = e["year"]
                .as_u64()
                .and_then(|y| u32::try_from(y).ok())
                .ok_or_else(|| bad(&id))?;
            let game_age = e["game_age"].as_f64().ok_or_else(|| bad(&id))?;
            let entry = Entry {
                region: text_of("region")?,
                name: text_of("name")?,
                kind,
                convention,
                year,
                source_text: text_of("source_text")?,
                game_age: YearsBp(game_age),
                attested_by: e["attested_by"].as_bool().unwrap_or(false),
                uncertain: e["uncertain"].as_bool().unwrap_or(false),
                polygon: text_of("polygon")?,
                ends: None,
                replaces: None,
                end: e["end_game_age"].as_f64().map(YearsBp),
                label: e["label"].as_str().map(str::to_string),
                id,
            };
            raw.push((
                entry,
                e["ends"].as_str().map(str::to_string),
                e["replaces"].as_str().map(str::to_string),
            ));
        }
        Chronology::new(raw)
    }

    /// The compiled-in chronology, parsed once.
    pub fn shipped() -> &'static Chronology {
        static DATA: OnceLock<Chronology> = OnceLock::new();
        DATA.get_or_init(|| {
            Chronology::from_json(crate::packed::packed_text!("culture/chronology.json"))
                .expect("the shipped chronology")
        })
    }

    /// Every entry, oldest first.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The entry at `id`.
    pub fn get(&self, id: EntryId) -> &Entry {
        &self.entries[id.0]
    }

    /// The entry with this string id.
    pub fn find(&self, id: &str) -> Option<EntryId> {
        self.entries.iter().position(|e| e.id == id).map(EntryId)
    }
}
