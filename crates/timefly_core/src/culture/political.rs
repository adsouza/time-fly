//! Dated OHM jurisdictions and place names, independent of cultural chronology.
//! The flight loads one ten-degree caption tile, while the globe uses uncut survey rings.
use super::regional;
use crate::deep_time::{YearCe, day_date};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::sync::OnceLock;

type Names = BTreeMap<String, String>;
pub(super) type Bounds = [f64; 4];
pub type Ring = Vec<[i32; 2]>;

#[derive(Deserialize)]
struct Jurisdiction {
    #[serde(deserialize_with = "day_date::deserialize")]
    start: YearCe,
    #[serde(deserialize_with = "day_date::deserialize")]
    end: YearCe,
    level: u16,
    disputed: bool,
    approximate: bool,
    names: Names,
    source_id: String,
    #[serde(default)]
    claimants: String,
    #[serde(default)]
    history: Vec<NamePeriod>,
}

#[derive(Deserialize)]
struct NamePeriod {
    #[serde(deserialize_with = "day_date::deserialize")]
    start: YearCe,
    #[serde(deserialize_with = "day_date::deserialize")]
    end: YearCe,
    names: Names,
    approximate: bool,
}

impl Jurisdiction {
    // The survey nests some Russian federal subjects under an oblast.
    // City administrative okrugs share level 5 but are local divisions.
    fn nested_autonomous_okrug(&self, year: YearCe) -> bool {
        self.level > 4
            && self
                .name_at(year, "en")
                .is_some_and(|(name, _)| name.contains("Autonomous Okrug"))
    }

    fn name_at(&self, year: YearCe, lang: &str) -> Option<(&str, bool)> {
        if self.history.is_empty() {
            return Some((name(&self.names, lang)?, self.approximate));
        }
        let phase = self
            .history
            .iter()
            .find(|r| r.start <= year && year < r.end)?;
        Some((
            name(&phase.names, lang)?,
            self.approximate || phase.approximate,
        ))
    }
}

#[derive(Deserialize)]
struct PlaceName {
    lon: f64,
    lat: f64,
    radius_km: f64,
    #[serde(deserialize_with = "day_date::deserialize")]
    start: YearCe,
    #[serde(deserialize_with = "day_date::deserialize")]
    end: YearCe,
    names: Names,
    /// The record's date precision, which captions leave out.
    #[serde(rename = "approximate")]
    _approximate: bool,
    source_id: String,
}

/// Survey places whose record runs on past a documented rename. OHM dates the
/// hamlet of Kou (n2126682012) from about 1100 with no end, beside its own
/// Honolulu node (n2126682013) from 1809, when Kamehameha I moved his court
/// to the harbour. Kou sits nearer the fly, so it would otherwise win to 2026.
const PLACE_ENDS: [(&str, YearCe); 1] = [("n2126682012", YearCe(1809.))];

#[derive(Deserialize)]
struct Area {
    bounds: Bounds,
    owners: Vec<usize>,
}

pub(super) fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid political survey pack")
}

fn integer(bytes: &mut &[u8]) -> io::Result<u32> {
    Ok(u32::from_le_bytes(
        *bytes
            .split_off(..4)
            .ok_or_else(invalid)?
            .first_chunk()
            .ok_or_else(invalid)?,
    ))
}

pub(super) struct Pack<H> {
    pub(super) header: H,
    pub(super) polygons: Vec<Vec<Ring>>,
}

pub(super) fn unpack<H: serde::de::DeserializeOwned>(bytes: &[u8]) -> io::Result<Pack<H>> {
    let mut raw = Vec::new();
    ruzstd::decoding::StreamingDecoder::new(bytes)
        .map_err(io::Error::other)?
        .read_to_end(&mut raw)?;
    let mut body = raw.as_slice();
    let n = integer(&mut body)? as usize;
    let header = serde_json::from_slice(body.split_off(..n).ok_or_else(invalid)?)?;
    let mut polygons = Vec::new();
    while !body.is_empty() {
        let count = integer(&mut body)?;
        let mut rings = Vec::new();
        for _ in 0..count {
            let n = integer(&mut body)? as usize;
            let slice = body
                .split_off(..n.checked_mul(8).ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            let mut xy = [0i32; 2];
            let ring = slice
                .as_chunks::<8>()
                .0
                .iter()
                .map(|pair| {
                    for (v, b) in xy.iter_mut().zip(pair.as_chunks::<4>().0) {
                        *v = v.wrapping_add(i32::from_le_bytes(*b));
                    }
                    xy
                })
                .collect();
            rings.push(ring);
        }
        polygons.push(rings);
    }
    Ok(Pack { header, polygons })
}

/// Canonical longitude and cell at either side of the date line.
pub fn cell(lon: f64, lat: f64) -> (u16, u16) {
    let x = ((lon + 180.).rem_euclid(360.) / 10.).floor() as u16;
    let y = ((lat + 90.) / 10.).floor().clamp(0., 17.) as u16;
    (x, y)
}

/// Some caption districts predate the first observation in their OHM tile.
/// The caller still checks that the tile exists before requesting it.
pub fn has_regional_history(lon: f64, lat: f64, year: YearCe) -> bool {
    regional::frontier(lon, lat, year)
        .and_then(|f| f.jurisdiction(year))
        .is_some()
        || super::territories::area(lon, lat)
            .and_then(|area| area.jurisdictions(lon, lat, year, false, "en"))
            .is_some()
}

// These Moscow survey records only carry a Russian name. Keep it
// for other map languages and use the English district name in English.
const MOSCOW_DISTRICTS: [(&str, &str); 15] = [
    ("r2835296", "Strogino District"),
    ("r2835444", "Pokrovskoye-Streshnevo District"),
    ("r2835446", "Severnoye Tushino District"),
    ("r2835447", "Yuzhnoye Tushino District"),
    ("r2835484", "Tverskoy District"),
    ("r2835485", "Arbat District"),
    ("r2835488", "Central Administrative Okrug"),
    ("r2835490", "Khamovniki District"),
    ("r2835491", "Presnensky District"),
    ("r2835492", "Meshchansky District"),
    ("r2835493", "Krasnoselsky District"),
    ("r2835494", "Basmanny District"),
    ("r2835495", "Tagansky District"),
    ("r2835496", "Zamoskvorechye District"),
    ("r2835497", "Yakimanka District"),
];

fn moscow_district(source: &str) -> Option<&'static str> {
    MOSCOW_DISTRICTS
        .iter()
        .find(|(id, _)| *id == source)
        .map(|(_, name)| *name)
}

pub(super) fn english(lang: &str) -> bool {
    lang.split('-')
        .next()
        .is_some_and(|tag| tag.eq_ignore_ascii_case("en"))
}

fn name<'a>(names: &'a Names, lang: &str) -> Option<&'a str> {
    let found = tagged(names, lang).or_else(|| names.get("").filter(|n| !n.is_empty()))?;
    // An English map never shows a name in another script, whether the survey
    // gives no English name or tags a local one as English.
    Some(
        english(lang)
            .then(|| super::english_names::english(found))
            .flatten()
            .unwrap_or(found),
    )
}

/// The survey's name for `lang`, trying the tag and then its parent languages.
fn tagged<'a>(names: &'a Names, lang: &str) -> Option<&'a String> {
    let mut tag = lang;
    loop {
        if let Some((_, value)) = names
            .get_key_value(tag)
            .or_else(|| names.iter().find(|(k, _)| k.eq_ignore_ascii_case(tag)))
            && !value.is_empty()
        {
            return Some(value);
        }
        tag = tag.rsplit_once('-')?.0;
    }
}

/// The survey's records of the Russian state itself, which the occupation
/// line replaces in the lands Russia took (see regional.rs). Divisions such as oblasts and republics stay.
fn russian_state(r: &Jurisdiction, year: YearCe) -> bool {
    r.name_at(year, "en").is_some_and(|(name, _)| {
        matches!(
            name,
            "Grand Principality of Moscow"
                | "Tsardom of Russia"
                | "Russian Empire"
                | "Russian Republic"
                | "Russian Soviet Federative Socialist Republic"
                | "Soviet Union"
                | "Russia"
                | "Uryankhay Krai"
        )
    })
}

/// Russian Cyrillic in Latin letters, after the BGN/PCGN romanization, with
/// the Bashkir, Tatar and Sakha letters some survey names use. Е and Ё are
/// iotated at the start of a word and after a vowel or sign (see [`latin`]).
const LATIN: [(char, &str); 43] = [
    ('а', "a"),
    ('б', "b"),
    ('в', "v"),
    ('г', "g"),
    ('д', "d"),
    ('е', "e"),
    ('ё', "ë"),
    ('ж', "zh"),
    ('з', "z"),
    ('и', "i"),
    ('й', "y"),
    ('к', "k"),
    ('л', "l"),
    ('м', "m"),
    ('н', "n"),
    ('о', "o"),
    ('п', "p"),
    ('р', "r"),
    ('с', "s"),
    ('т', "t"),
    ('у', "u"),
    ('ф', "f"),
    ('х', "kh"),
    ('ц', "ts"),
    ('ч', "ch"),
    ('ш', "sh"),
    ('щ', "shch"),
    ('ъ', ""),
    ('ы', "y"),
    ('ь', ""),
    ('э', "e"),
    ('ю', "yu"),
    ('я', "ya"),
    ('ә', "ä"),
    ('ө', "ö"),
    ('ү', "ü"),
    ('ҡ', "q"),
    ('қ', "q"),
    ('ғ', "gh"),
    ('ҙ', "dh"),
    ('ҫ', "th"),
    ('һ', "h"),
    ('ң', "ng"),
];

/// Russian Cyrillic in Latin letters (Красноярск → Krasnoyarsk). Other text
/// passes through unchanged.
fn latin(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut iotated = true;
    for c in s.chars() {
        let lower = c.to_lowercase().next().unwrap_or(c);
        let roman = match LATIN.iter().find(|&&(k, _)| k == lower) {
            Some(('е', _)) if iotated => "ye",
            Some(('ё', _)) if iotated => "yo",
            Some(&(_, roman)) => roman,
            None => {
                out.push(c);
                iotated = !c.is_alphabetic() || "aeiouy".contains(lower);
                continue;
            }
        };
        let mut letters = roman.chars();
        if c.is_uppercase() {
            out.extend(letters.next().map(|first| first.to_ascii_uppercase()));
        }
        out.extend(letters);
        iotated = "аеёиоуыэюяъь".contains(lower);
    }
    out
}

/// A survey place name as the map language shows it. Many towns in the lands
/// Russia took carry only a Russian name; an English map spells them in Latin.
fn place_name(name: &str, occupied: bool, lang: &str) -> String {
    if occupied && english(lang) {
        latin(name)
    } else {
        name.to_owned()
    }
}

/// Whether the survey keeps a different, non-Russian administration here
/// (Japan's on northern Sakhalin in 1920–25, Circassia until 1864).
fn foreign_rule<'a>(records: impl IntoIterator<Item = &'a Jurisdiction>, year: YearCe) -> bool {
    records
        .into_iter()
        .any(|r| !r.disputed && r.level == 2 && !russian_state(r, year))
}

/// Whether a survey record stays beside the occupation line. That line takes
/// the Russian state's slot. Seen from high up it stands alone with the
/// peoples' lands. A foreign administration keeps the survey's own line.
fn beside_occupation(
    r: &Jurisdiction,
    occupied: bool,
    foreign: bool,
    local: bool,
    year: YearCe,
) -> bool {
    r.disputed || !occupied || foreign || (local && !russian_state(r, year))
}

type Label = (bool, std::cmp::Reverse<u16>, String);

/// Put a regional jurisdiction line after the undisputed labels. An occupation
/// names the peoples' lands where no dated division orients the line.
fn insert_regional_line(
    labels: &mut Vec<Label>,
    line: &str,
    foreign: bool,
    local: bool,
    land: Option<&str>,
) {
    let occupation = line.ends_with("occupation") || line.ends_with("claim");
    if occupation && foreign {
        return;
    }
    let index = labels.partition_point(|(disputed, _, _)| !disputed);
    let land = land.filter(|_| occupation && (!local || index == 0));
    labels.splice(
        index..index,
        land.into_iter()
            .chain(line.split(" · "))
            .map(|name| (false, std::cmp::Reverse(2), name.to_owned())),
    );
}

/// The survey's approximate dates stay in the source tags: a caption names
/// the place, not the record's precision.
fn labelled(s: &str, disputed: bool) -> String {
    if disputed {
        format!("{s} (disputed)")
    } else {
        s.to_owned()
    }
}

pub(super) fn within(rings: &[Ring], lon: f64, lat: f64) -> bool {
    let (x, y) = (lon * 1e7, lat * 1e7);
    let mut inside = false;
    for ring in rings {
        let Some(last) = ring.last() else { continue };
        let [mut u, mut v] = last.map(f64::from);
        for [a, b] in ring.iter().map(|p| p.map(f64::from)) {
            let side = (x - u) * (b - v) - (y - v) * (a - u);
            if side.abs() < 1e-5 && x >= a.min(u) && x <= a.max(u) && y >= b.min(v) && y <= b.max(v)
            {
                return true;
            }
            if (v > y) != (b > y) && x < u + (a - u) * (y - v) / (b - v) {
                inside = !inside;
            }
            (u, v) = (a, b);
        }
    }
    inside
}

pub struct CaptionTile {
    jurisdictions: Vec<Jurisdiction>,
    places: Vec<PlaceName>,
    areas: Vec<Area>,
    polygons: Vec<Vec<Ring>>,
}

#[derive(Default)]
pub struct LocationCaption {
    pub place: Option<String>,
    pub jurisdictions: Vec<String>,
    /// Whether the survey names a division here below the state or province, even one the line
    /// leaves out because the place has its name.
    pub names_local_division: bool,
}

impl LocationCaption {
    /// The caption as the screen shows it (Tony, 17 December 2026): the
    /// line, with an occupation's bracket dropped, and each earlier
    /// occupier the bracket named on a line of its own, oldest first.
    pub fn lines(&self) -> (String, Vec<String>) {
        let mut earlier = Vec::new();
        let line = self
            .jurisdictions
            .iter()
            .map(|label| {
                let (head, before) = super::since::split(label);
                earlier.extend(before.into_iter().map(str::to_owned));
                head
            })
            .collect::<Vec<_>>()
            .join(" · ");
        (line, earlier)
    }
}

/// A point and what lies round it whatever the year, found once: dating an occupation reads the
/// caption at up to hundreds of earlier years ([`since`](super::since)).
struct Spot {
    /// Degrees, −180..180.
    lon: f64,
    lat: f64,
    /// The areas that hold it.
    areas: Vec<usize>,
    /// The places whose settlement radius reaches it, nearest first.
    places: Vec<usize>,
    /// The areas that hold each of the tile's places, read at the first year that asks.
    over_places: Vec<OnceLock<Vec<usize>>>,
}

impl Spot {
    fn new(tile: &CaptionTile, lon: f64, lat: f64) -> Spot {
        let lon = (lon + 180.).rem_euclid(360.) - 180.;
        let mut near: Vec<(f64, usize)> = tile
            .places
            .iter()
            .enumerate()
            .filter_map(|(k, p)| {
                let dx = ((p.lon - lon + 180.).rem_euclid(360.) - 180.) * lat.to_radians().cos();
                let km = dx.hypot(p.lat - lat) * 111.195;
                (km <= p.radius_km).then_some((km, k))
            })
            .collect();
        near.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        Spot {
            lon,
            lat,
            areas: tile.areas_over(lon, lat),
            places: near.into_iter().map(|(_, k)| k).collect(),
            over_places: vec![OnceLock::new(); tile.places.len()],
        }
    }

    fn areas_over_place(&self, tile: &CaptionTile, k: usize) -> &[usize] {
        let p = &tile.places[k];
        self.over_places[k].get_or_init(|| tile.areas_over(p.lon, p.lat))
    }
}

impl CaptionTile {
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let Pack {
            header: (jurisdictions, mut places, areas),
            polygons,
        } = unpack::<(Vec<Jurisdiction>, Vec<PlaceName>, Vec<Area>)>(bytes)?;
        for place in &mut places {
            if let Some(&(_, end)) = PLACE_ENDS.iter().find(|(id, _)| *id == place.source_id) {
                place.end = place.end.min(end);
            }
        }
        if areas.len() != polygons.len()
            || areas
                .iter()
                .flat_map(|a| &a.owners)
                .any(|&i| i >= jurisdictions.len())
        {
            return Err(invalid());
        }
        Ok(Self {
            jurisdictions,
            places,
            areas,
            polygons,
        })
    }

    /// Select the closest attested name within its settlement radius. Keep peer
    /// sovereign observations and explicit competing claims; show a local division
    /// when close. An occupation line names the year it began.
    pub fn at(&self, lon: f64, lat: f64, year: YearCe, lang: &str, local: bool) -> LocationCaption {
        let spot = Spot::new(self, lon, lat);
        let caption = self.undated(&spot, year, lang, local);
        if !english(lang) {
            return caption;
        }
        LocationCaption {
            jurisdictions: super::since::dated(
                caption.jurisdictions,
                year,
                |y| self.undated(&spot, y, lang, local).jurisdictions,
                |who, y| {
                    (!super::eras::covers(lon, lat, y))
                        .then(|| super::empires::began(who, lon, lat, y))
                        .flatten()
                },
            ),
            ..caption
        }
    }

    /// The present-day country at a point, by the survey's latest level 2
    /// record (some countries' records end a few years before the present).
    fn country_now(&self, spot: &Spot) -> Option<&str> {
        let now = super::colonies::NOW;
        const LATEST: YearCe = YearCe(1990.);
        spot.areas
            .iter()
            .flat_map(|&k| &self.areas[k].owners)
            .map(|&i| &self.jurisdictions[i])
            .filter(|r| r.level == 2 && !r.disputed && r.start <= now && r.end > LATEST)
            .max_by(|a, b| a.end.total_cmp(b.end).then(a.start.total_cmp(b.start)))
            .and_then(|r| r.name_at(YearCe(r.end.min(now).0 - 0.01), "en"))
            .map(|(n, _)| n)
    }

    /// Whether a colonial survey record covered the point at some time
    /// between `from` and `year`.
    fn colonial_record(&self, spot: &Spot, from: YearCe, year: YearCe) -> bool {
        spot.areas
            .iter()
            .flat_map(|&k| &self.areas[k].owners)
            .any(|&i| {
                let r = &self.jurisdictions[i];
                !r.disputed
                    && r.start <= year
                    && r.end > from
                    && r.name_at(r.start.max(from), "en")
                        .is_some_and(|(n, _)| super::colonies::colonial(n))
            })
    }

    fn undated(&self, spot: &Spot, year: YearCe, lang: &str, local: bool) -> LocationCaption {
        let (lon, lat) = (spot.lon, spot.lat);
        let frontier = regional::frontier(lon, lat, year);
        let (hits, in_siberia) = self.hits(&spot.areas, year, frontier.is_some());
        let frontier = frontier.filter(|_| in_siberia);
        let regional_label = frontier.and_then(|f| f.jurisdiction(year));
        let region = super::palestine::area(lon, lat);
        let replacement = region.and_then(|area| {
            // OHM has the Crusader kingdom only in part of the region.
            let kingdom = self.hit(&hits, "r2839736");
            area.jurisdictions(year, lang, local, hits.is_empty(), kingdom)
        });
        let territory = super::territories::area(lon, lat);
        let replacement = replacement
            .or_else(|| territory.and_then(|area| area.jurisdictions(lon, lat, year, local, lang)));
        let naming = Naming {
            lon,
            lat,
            year,
            lang,
            replaced: replacement.is_some(),
            frontier: frontier.is_some(),
            regional: regional_label.is_some(),
            new_hampshire: year >= YearCe(1741.0) && self.hit(&hits, "r2861371"),
            delaware: DELAWARE.iter().any(|source| self.hit(&hits, source)),
            region,
        };
        let named: Vec<_> = hits
            .iter()
            .filter_map(|&i| naming.name(&self.jurisdictions[i]))
            .collect();
        let levels = Levels::of(&named, year, local, lang, lon, lat, territory);
        let occupied = regional_label.is_some();
        let foreign = foreign_rule(named.iter().map(|(r, _)| *r), year);
        let mut labels: Vec<_> = named
            .into_iter()
            .filter(|(r, _)| beside_occupation(r, occupied, foreign, local, year))
            .filter(|(r, _)| levels.shows(r, local))
            .filter(|(_, (n, _))| !super::gaps::bookkeeping(n))
            .map(|(r, (n, _))| levels.label(r, super::gaps::plain(n), lang))
            .collect();
        if let Some(name) = levels.province {
            labels.push((false, std::cmp::Reverse(4), name.to_owned()));
        }
        labels.sort();
        if let Some(line) = regional_label {
            let land = regional::land(lon, lat, year);
            insert_regional_line(&mut labels, line, foreign, local, land);
        }
        let place = self.place(spot, year, lang, in_siberia, &hits, levels.us);
        let replaced_county = replacement
            .as_ref()
            .filter(|line| {
                local && line.len() >= 2 && line.last().is_some_and(|c| c == "United States")
            })
            .and_then(|_| self.county(&hits, year, lang));
        let counted = replaced_county.is_some();
        let mut jurisdictions = replacement.unwrap_or_default();
        if let Some(county) = replaced_county
            && place.as_ref() != Some(&county)
        {
            jurisdictions.insert(0, county);
        }
        let names_local_division = names_local_division(&labels) || counted;
        append_labels(&mut jurisdictions, labels, place.as_ref(), levels.us, lang);
        let jurisdictions = super::settler::with_status(
            jurisdictions,
            territory,
            (lon, lat, year),
            local,
            english(lang),
        );
        LocationCaption {
            place,
            jurisdictions: self.with_power(jurisdictions, territory, spot, year, lang),
            names_local_division,
        }
    }

    /// English captions name the colonial power holding the place (see `colonies`).
    fn with_power(
        &self,
        jurisdictions: Vec<String>,
        territory: Option<super::territories::Area>,
        spot: &Spot,
        year: YearCe,
        lang: &str,
    ) -> Vec<String> {
        if !english(lang) {
            return jurisdictions;
        }
        let (lon, lat) = (spot.lon, spot.lat);
        let at = (lon, lat, year);
        if super::eras::covers(lon, lat, year) {
            return super::eras::with_occupier(jurisdictions, at);
        }
        // The survey has no record of Ukraine as a country.
        let country = || match territory {
            Some(super::territories::Area::Ukraine | super::territories::Area::Donbas) => {
                Some("Ukraine")
            }
            _ => self.country_now(spot),
        };
        let filled = super::isles::fill(super::gaps::correct(jurisdictions, at), at);
        let filled = super::asia::fill(super::parts::fill(filled, at), at);
        let filled = super::atlantic::fill(filled, at);
        let jurisdictions = super::colonies::with_power(
            super::gaps::fill(filled, country, at),
            || self.country_now(spot),
            territory,
            (lon, lat, year),
            |from| self.colonial_record(spot, from, year),
        );
        super::empires::with_empire(jurisdictions, (lon, lat, year))
            .into_iter()
            .map(super::asia::without_years)
            .collect()
    }

    /// The areas that hold a point, whatever their years.
    fn areas_over(&self, lon: f64, lat: f64) -> Vec<usize> {
        self.areas
            .iter()
            .zip(&self.polygons)
            .enumerate()
            .filter(|(_, (area, rings))| {
                let [w, s, e, n] = area.bounds;
                w <= lon && lon <= e && s <= lat && lat <= n && within(rings, lon, lat)
            })
            .map(|(k, _)| k)
            .collect()
    }

    /// The records of `areas` live in `year`, and whether one of the areas lies in the editorial
    /// Siberian overlay (`mask`: a frontier applies here).
    fn hits(&self, areas: &[usize], year: YearCe, mask: bool) -> (BTreeSet<usize>, bool) {
        let mut in_siberia = false;
        let mut hits = BTreeSet::new();
        for area in areas.iter().map(|&k| &self.areas[k]) {
            // Clip the editorial overlay at the present-day coastline and
            // international boundary, including both sides of the date line.
            in_siberia |= mask
                && area
                    .owners
                    .iter()
                    .any(|&i| self.jurisdictions[i].source_id == "r2890065");
            hits.extend(area.owners.iter().copied().filter(|&i| {
                let r = &self.jurisdictions[i];
                r.start <= year && year < r.end
            }));
        }
        (hits, in_siberia)
    }

    /// Whether a hit is the survey's record `source`.
    fn hit(&self, hits: &BTreeSet<usize>, source: &str) -> bool {
        hits.iter()
            .any(|&i| self.jurisdictions[i].source_id == source)
    }

    /// The nearest attested place whose settlement radius holds the spot and
    /// does not belong to a different country, state or municipality. Falls
    /// back to a containing municipal polygon matched to an active city/town
    /// place inside it when no place radius reaches the spot (e.g. uptown NYC).
    fn place(
        &self,
        spot: &Spot,
        year: YearCe,
        lang: &str,
        in_siberia: bool,
        here: &BTreeSet<usize>,
        us: bool,
    ) -> Option<String> {
        let same_jurisdiction = |cand: &BTreeSet<usize>| {
            [2u16, 4, 8].into_iter().all(|level| {
                let mut a = here
                    .iter()
                    .copied()
                    .filter(|&i| {
                        !self.jurisdictions[i].disputed && self.jurisdictions[i].level == level
                    })
                    .peekable();
                let mut b = cand
                    .iter()
                    .copied()
                    .filter(|&i| {
                        !self.jurisdictions[i].disputed && self.jurisdictions[i].level == level
                    })
                    .peekable();
                if a.peek().is_none() || b.peek().is_none() {
                    return true;
                }
                let a_ids: BTreeSet<&str> = a
                    .map(|i| self.jurisdictions[i].source_id.as_str())
                    .collect();
                b.any(|i| a_ids.contains(self.jurisdictions[i].source_id.as_str()))
            })
        };
        let format_place = |p: &PlaceName| {
            let n = place_name(name(&p.names, lang)?, in_siberia, lang);
            Some(labelled(&n, false))
        };
        let live = |p: &PlaceName| p.start <= year && year < p.end;
        for &k in &spot.places {
            let p = &self.places[k];
            if live(p)
                && same_jurisdiction(&self.hits(spot.areas_over_place(self, k), year, false).0)
            {
                return format_place(p);
            }
        }
        // Fallback: match the most specific containing undisputed municipal
        // polygon (level 8, or level 5 in the US for consolidated cities like
        // NYC where level 6 is the county) to an active city/town place
        // (radius >= 4 km) inside it. Outside the US, level 5/6 may be a
        // district (e.g. Indore) whose name belongs on the jurisdiction line.
        let mut containing: Vec<usize> = here
            .iter()
            .copied()
            .filter(|&i| {
                let r = &self.jurisdictions[i];
                !r.disputed && (r.level == 8 || (us && r.level == 5))
            })
            .collect();
        containing.sort_by_key(|&i| std::cmp::Reverse(self.jurisdictions[i].level));
        for ji in containing {
            let Some((jname, _)) = self.jurisdictions[ji].name_at(year, lang) else {
                continue;
            };
            let jbase = labelled(jname, false);
            let seat = self.places.iter().enumerate().find(|&(k, p)| {
                live(p)
                    && p.radius_km >= 4.0
                    && format_place(p).as_deref() == Some(jbase.as_str())
                    && self
                        .hits(spot.areas_over_place(self, k), year, false)
                        .0
                        .contains(&ji)
            });
            if let Some((_, p)) = seat {
                return format_place(p);
            }
        }
        None
    }

    /// Hawaiʻi keeps its own state and country wording. The survey's county goes in front, as
    /// for the other states: the latest-starting county-level record hit.
    fn county(&self, hits: &BTreeSet<usize>, year: YearCe, lang: &str) -> Option<String> {
        hits.iter()
            .map(|&i| &self.jurisdictions[i])
            .filter(|r| !r.disputed && r.level == 6)
            .max_by(|a, b| a.start.total_cmp(b.start))
            .and_then(|r| r.name_at(year, lang))
            .map(|(n, _)| labelled(n, false))
    }
}

/// The survey's records for the Lower Counties on the Delaware.
const DELAWARE: [&str; 6] = [
    "r2777817", "r2777818", "r2777828", "r2777829", "r2777839", "r2777840",
];

/// A survey record kept for a caption, with its name and whether that is approximate.
type Named<'t> = (&'t Jurisdiction, (&'t str, bool));

/// What decides which survey records a caption names, and how ([`CaptionTile::at`]).
struct Naming<'a> {
    lon: f64,
    lat: f64,
    year: YearCe,
    lang: &'a str,
    /// An editorial replacement line applies here.
    replaced: bool,
    /// The Siberian frontier applies here.
    frontier: bool,
    /// A regional jurisdiction line applies here.
    regional: bool,
    new_hampshire: bool,
    delaware: bool,
    region: Option<super::palestine::Area>,
}

impl Naming<'_> {
    fn name<'t>(&self, r: &'t Jurisdiction) -> Option<Named<'t>> {
        if self.skips(r) {
            return None;
        }
        let (n, approximate) = r.name_at(self.year, self.lang)?;
        Some((r, (self.renamed(r, n), approximate)))
    }

    /// Whether the record gives way to another line here.
    fn skips(&self, r: &Jurisdiction) -> bool {
        if r.disputed {
            return false;
        }
        self.replaced
            // A single 1640–1667 outline both anticipates the advance
            // and disappears mid-expansion. Keep dated local divisions.
            || (self.frontier && r.source_id == "r2961395")
            || (self.regional
                && matches!(
                    r.names
                        .get("en")
                        .or_else(|| r.names.get(""))
                        .map(String::as_str),
                    Some("Qing" | "Outer Mongolia" | "Kazakh Khanate" | "Dzungar Khanate")
                ))
            || (self.new_hampshire && r.source_id == "r2861369")
            || r.name_at(self.year, "en").is_some_and(|(n, _)| {
                super::overreach::denied(n, self.lon, self.lat, self.year)
            })
            // The survey groups the US with its territories as a
            // level 1 "United States Empire". The country leads instead.
            || (r.level < 2
                && r.name_at(self.year, "en").map(|(n, _)| n) == Some("United States Empire"))
    }

    fn renamed<'t>(&self, r: &Jurisdiction, mut n: &'t str) -> &'t str {
        if english(self.lang) {
            // Only the island footprints select "Taiwan". OHM also
            // places the Republic of China on Hainan into 1950.
            if r.level == 2 && !r.disputed && n == "People's Republic of China" {
                n = "China";
            }
            n = match r.source_id.as_str() {
                "r2847766" | "r2847767" if self.lat >= 38. => "Virginia charter claim",
                "r2847778" | "r2861342" if self.delaware => "Lower Counties on the Delaware",
                "r2841674" if self.lon < -88. && self.lat > 28. => "Spanish Louisiana",
                _ => n,
            };
        }
        if r.level == 2
            && !r.disputed
            && r.names.get("en").is_some_and(|s| s == "Israel")
            && let Some(country) = self
                .region
                .and_then(|area| area.country(self.year, self.lang))
        {
            n = country;
        }
        n
    }
}

/// Which administrative levels a caption shows ([`CaptionTile::at`]).
struct Levels<'t> {
    /// The highest level among the undisputed records.
    top: Option<u16>,
    /// The country, where it shows country, state/province and one local administration.
    three_levels: bool,
    russia: bool,
    us: bool,
    okrug: Option<&'t str>,
    district: Option<&'t str>,
    division: Option<u16>,
    province: Option<&'static str>,
}

impl<'t> Levels<'t> {
    fn of(
        named: &[Named<'t>],
        year: YearCe,
        local: bool,
        lang: &str,
        lon: f64,
        lat: f64,
        territory: Option<super::territories::Area>,
    ) -> Self {
        let levels = named
            .iter()
            .filter_map(|(r, _)| (r.level > 0 && !r.disputed).then_some(r.level));
        let country = country(named, year);
        // Display country, state/province and one local administration.
        // OHM's own levels are 2, 3/4 and 5+ respectively. A district can
        // coexist with a supplemented province. Overlapping district records
        // sometimes retain an old name, so prefer the most recent start.
        // In the US the local level is the county, or the consolidated
        // city-county or borough that OHM records at the county level (6).
        let three_levels = matches!(
            country,
            Some("India" | "China" | "Russia" | "United States")
        );
        let russia = country == Some("Russia");
        let us = country == Some("United States");
        let okrug = if local && russia {
            named
                .iter()
                .find(|(r, _)| !r.disputed && r.nested_autonomous_okrug(year))
                .map(|(r, _)| r.source_id.as_str())
        } else {
            None
        };
        let district = if local && three_levels {
            district(named, year, lang, russia, us, okrug)
        } else {
            None
        };
        // Russia's level 3 is a grouping of federal subjects. Do not
        // substitute it for a missing subject or show it as a district.
        let division = if okrug.is_some() {
            None
        } else if russia || (country.is_some() && levels.clone().any(|l| l == 4)) {
            Some(4)
        } else if three_levels {
            Some(3)
        } else {
            levels.clone().max()
        };
        let china_local = local && country == Some("China");
        let province = if china_local && (english(lang) || !has_province(named)) {
            match territory {
                Some(super::territories::Area::HongKong) => Some("Hong Kong"),
                Some(super::territories::Area::Macao) => Some("Macao"),
                _ => super::territories::province(lon, lat, year, lang),
            }
        } else {
            None
        };
        Levels {
            top: levels.min(),
            three_levels,
            russia,
            us,
            okrug,
            district,
            division,
            province,
        }
    }

    /// Whether the caption shows this record's level.
    fn shows(&self, r: &Jurisdiction, local: bool) -> bool {
        r.disputed
            || r.level == 2
            || (!self.three_levels && (self.top.is_none() || Some(r.level) == self.top))
            || (local && self.province.is_none() && Some(r.level) == self.division)
            || self.okrug == Some(r.source_id.as_str())
            || self.district == Some(r.source_id.as_str())
    }

    fn label(&self, r: &Jurisdiction, n: &str, lang: &str) -> Label {
        let n = if self.russia && english(lang) && !r.disputed && !r.names.contains_key("en") {
            moscow_district(&r.source_id).unwrap_or(n)
        } else {
            n
        };
        (
            r.disputed,
            std::cmp::Reverse(r.level),
            if r.claimants.is_empty() {
                labelled(n, r.disputed)
            } else {
                format!("{} (claimed by {})", labelled(n, false), r.claimants)
            },
        )
    }
}

/// Use the active country record, never a modern border projected
/// back onto the Raj, the Dominion, the Qing or the Republic of China.
/// An editorial replacement has already removed ordinary survey hits.
fn country(named: &[Named<'_>], year: YearCe) -> Option<&'static str> {
    named.iter().find_map(|(r, _)| {
        if r.level != 2 || r.disputed {
            return None;
        }
        let (name, _) = r.name_at(year, "en")?;
        match name {
            "India" if year >= super::territories::date(1950, 1, 26) => Some("India"),
            "People's Republic of China" if year >= super::territories::date(1949, 10, 1) => {
                Some("China")
            }
            "Russia" if year >= super::territories::date(1991, 12, 26) => Some("Russia"),
            "United States" => Some("United States"),
            _ => None,
        }
    })
}

/// Whether an undisputed state or province (level 3 or 4) is among the records.
fn has_province(named: &[Named<'_>]) -> bool {
    named
        .iter()
        .any(|(r, _)| !r.disputed && (3..=4).contains(&r.level))
}

/// The local administration a caption shows below the state or province.
fn district<'t>(
    named: &[Named<'t>],
    year: YearCe,
    lang: &str,
    russia: bool,
    us: bool,
    okrug: Option<&str>,
) -> Option<&'t str> {
    // OHM records Washington, D.C. as both a level 4 district and a
    // level 6 "District Of Columbia Federal District". Show it once.
    let us_state = named
        .iter()
        .find(|(r, _)| us && !r.disputed && r.level == 4)
        .map(|(_, (n, _))| n.to_lowercase());
    let repeats_state = |r: &Jurisdiction| {
        us_state.as_ref().is_some_and(|state| {
            r.name_at(year, lang).is_some_and(|(n, _)| {
                let n = n.to_lowercase();
                n.strip_prefix(state.as_str())
                    .is_some_and(|rest| rest.is_empty() || rest == " federal district")
            })
        })
    };
    named
        .iter()
        .map(|(r, _)| *r)
        .filter(|r| {
            !r.disputed
                && r.level > 4
                && (!us || (r.level == 6 && !repeats_state(r)))
                && okrug != Some(r.source_id.as_str())
        })
        .max_by(|a, b| {
            // Moscow's districts sit inside administrative okrugs.
            if russia && a.level != b.level {
                a.level.cmp(&b.level)
            } else {
                a.start.total_cmp(b.start)
            }
        })
        .map(|r| r.source_id.as_str())
}

/// Whether the labels name a division below the state or province.
fn names_local_division(labels: &[Label]) -> bool {
    labels
        .iter()
        .any(|(disputed, level, _)| !disputed && level.0 > 4)
}

/// Appends the sorted labels to the caption's jurisdictions, once each.
fn append_labels(
    jurisdictions: &mut Vec<String>,
    labels: Vec<Label>,
    place: Option<&String>,
    us: bool,
    lang: &str,
) {
    for (_, std::cmp::Reverse(level), mut label) in labels {
        if english(lang) && label.contains("Greenland") {
            label = label.replace("Greenland", "Nunaat");
        }
        // A US state keeps its slot beside a city of the same name
        // (New York). A consolidated city-county named like the city
        // on the place line is shown once, dated or not.
        let echoes_place = place.is_some_and(|p| *p == label);
        if (!echoes_place || (us && level == 4)) && !jurisdictions.contains(&label) {
            jurisdictions.push(label);
        }
    }
}

#[derive(Deserialize)]
struct BoundaryDate {
    #[serde(deserialize_with = "day_date::deserialize")]
    start: YearCe,
    #[serde(deserialize_with = "day_date::deserialize")]
    end: YearCe,
    level: u16,
    disputed: bool,
}

#[derive(Deserialize)]
pub struct MapCity {
    pub lon: f64,
    pub lat: f64,
    #[serde(deserialize_with = "day_date::deserialize")]
    start: YearCe,
    #[serde(deserialize_with = "day_date::deserialize")]
    end: YearCe,
    pub city: bool,
    /// The record's population: today's at every date, and 0 for fourteen cities in fifteen.
    /// [`crate::settlement::city_names`] knows the sizes.
    #[serde(rename = "population")]
    _population: u64,
    names: Names,
    /// The record's date precision, which labels leave out.
    #[serde(rename = "approximate")]
    _approximate: bool,
}

impl MapCity {
    pub fn label(&self, lang: &str) -> Option<String> {
        Some(labelled(name(&self.names, lang)?, false))
    }

    /// The record's English and local names, to match it with other tables of cities.
    pub fn known_as(&self) -> impl Iterator<Item = &str> {
        let local = self.names.get("").map(String::as_str);
        name(&self.names, "en").into_iter().chain(local)
    }

    pub fn stands_in(&self, year: YearCe) -> bool {
        self.start <= year && year < self.end
    }

    /// Whether one record's span ends where the other's starts, give or take `slack` years.
    pub fn adjoins(&self, other: &MapCity, slack: f64) -> bool {
        let meet = |end: YearCe, start: YearCe| (end.0 - start.0).abs() <= slack;
        meet(self.end, other.start) || meet(other.end, self.start)
    }
}

/// Geographic outlines use 10⁻⁵ degrees. Components and interior rings remain independent.
pub struct GlobeBorders {
    dates: Vec<BoundaryDate>,
    pub cities: Vec<MapCity>,
    areas: Vec<Area>,
    pub polygons: Vec<Vec<Ring>>,
}

#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub enum BorderStyle {
    Division,
    Sovereign,
    Disputed,
}

impl GlobeBorders {
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let Pack {
            header: (dates, areas, cities),
            polygons,
        } = unpack::<(Vec<BoundaryDate>, Vec<Area>, Vec<MapCity>)>(bytes)?;
        if areas.len() != polygons.len()
            || areas
                .iter()
                .flat_map(|a| &a.owners)
                .any(|&i| i >= dates.len())
        {
            return Err(invalid());
        }
        Ok(Self {
            dates,
            areas,
            polygons,
            cities,
        })
    }

    pub fn active(
        &self,
        year: YearCe,
        detail: bool,
    ) -> impl Iterator<Item = (usize, BorderStyle)> + '_ {
        self.areas.iter().enumerate().filter_map(move |(i, a)| {
            let active = a.owners.iter().map(|&k| &self.dates[k]).filter(|d| {
                d.start <= year
                    && year < d.end
                    && (d.disputed || d.level <= if detail { 4 } else { 2 })
            });
            let style = active
                .map(|d| {
                    if d.disputed {
                        BorderStyle::Disputed
                    } else if d.level <= 2 {
                        BorderStyle::Sovereign
                    } else {
                        BorderStyle::Division
                    }
                })
                .max()?;
            Some((i, style))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map_pack(file: &str) -> Vec<u8> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets/ohm-political");
        std::fs::read(root.join(file))
            .expect("fetch historical packs with packaging/fetch_historical.py")
    }

    fn jurisdictions(lon: f64, lat: f64, year: YearCe, local: bool) -> String {
        let (x, y) = cell(lon, lat);
        let line = CaptionTile::decode(&map_pack(&format!("{x}-{y}.opm")))
            .unwrap()
            .at(lon, lat, year, "en", local)
            .jurisdictions
            .join(" · ");
        super::super::since::undated(&line)
    }

    #[test]
    fn regional_siberian_frontier_changes_by_river_basin() {
        for (lon, lat, year, expected) in [
            (68.52, 58.15, 1526., "Khanate of Sibir"),
            (68.52, 58.15, 1585., "Khanate of Sibir · Russian conquest"),
            (
                68.52,
                58.15,
                1600.,
                "Siberian Tatar lands · Russian occupation",
            ),
            (84.95, 56.49, 1600., ""),
            (
                84.95,
                56.49,
                1604.,
                "Tom Tatar and Selkup lands · Russian occupation",
            ),
            (129.73, 62.03, 1631., ""),
            (129.73, 62.03, 1632., "Sakha lands · Russian occupation"),
            (129.73, 62.03, 1857., "Yakutsk Oblast · Russian occupation"),
            (129.73, 62.03, 1929., "Yakut ASSR · Soviet occupation"),
            (
                129.73,
                62.03,
                1991.,
                "Yakutskaya-Sakha SSR · Soviet occupation",
            ),
            (104.3, 52.29, 1650., ""),
            (104.3, 52.29, 1700., "Buryaad lands · Russian occupation"),
            (104.3, 52.29, 1776., "Buryaad lands · Russian occupation"),
            (158.65, 53.04, 1700., "Itelmen lands · Russian occupation"),
            (131.89, 43.12, 1776., "Qing"),
            (131.89, 43.12, 1860.85, "Qing"),
            (131.89, 43.12, 1860.9, "Udege lands · Russian occupation"),
            (131.89, 43.12, 2026., "Primorsky Krai · Russian occupation"),
            (177.51, 64.73, 1776., ""),
            (
                -169.81,
                66.16,
                1800.,
                "Yupik and Luoravetlan lands · Russian claim",
            ),
            (94.45, 51.72, 1929., "Tuvan People's Republic"),
            (94.45, 51.72, 1991., "Tuvan SSR · Soviet occupation"),
            (53., 67.64, 1526., "Nenets lands · Russian occupation"),
            (
                142.95,
                53.59,
                1880.,
                "Nivkh and Uilta lands · Russian occupation",
            ),
            (
                142.95,
                53.59,
                1910.,
                "Nivkh and Uilta lands · Russian occupation",
            ),
            // Japan held northern Sakhalin from 1920 to 1925.
            (
                142.95,
                53.59,
                1922.,
                "Far Eastern Republic · Empire of Japan",
            ),
            (
                142.74,
                46.96,
                1910.,
                "Karafuto Prefecture · Empire of Japan",
            ),
            (
                142.74,
                46.96,
                1991.,
                "Southern Sakhalin · Soviet occupation",
            ),
            (145.86, 44.03, 2026., "Kuril Islands · Russian occupation"),
            // The Volga, the Urals and the North Caucasus.
            (49.12, 55.79, 1526., "Khanate of Qazan"),
            (
                49.12,
                55.79,
                1776.,
                "Kazan Governorate · Russian occupation",
            ),
            (49.12, 55.79, 1929., "Tatar ASSR · Soviet occupation"),
            (48.04, 46.35, 1526., "Khanate of Astrakhan"),
            (48.04, 46.35, 2026., "Astrakhan Oblast · Russian occupation"),
            (55.97, 54.74, 1929., "Bashkir ASSR · Soviet occupation"),
            (
                44.26,
                46.31,
                1776.,
                "Astrakhan Governorate · Russian occupation",
            ),
            (50.84, 61.67, 1526., "Komi lands · Russian occupation"),
            (43.6, 43.49, 1857., "Circassia"),
            (
                43.6,
                43.49,
                2026.,
                "Kabardino-Balkarian Republic · Russian occupation",
            ),
            (45.69, 43.32, 1929., "Chechen AO · Soviet occupation"),
            (
                47.5,
                42.98,
                1857.,
                "Dagestani peoples' lands · Russian occupation",
            ),
        ] {
            assert_eq!(
                jurisdictions(lon, lat, YearCe(year), true),
                expected,
                "{lon} {lat} {year}"
            );
        }
        // Seen from high up the peoples' lands lead.
        assert_eq!(
            jurisdictions(129.73, 62.03, YearCe(2026.), false),
            "Sakha lands · Russian occupation"
        );
        assert_eq!(
            jurisdictions(129.73, 62.03, YearCe(1929.), false),
            "Sakha lands · Soviet occupation"
        );
        assert_eq!(
            jurisdictions(49.12, 55.79, YearCe(2026.), false),
            "Tatar lands · Russian occupation"
        );
        // Moscow's own lands keep the survey's country.
        assert!(!jurisdictions(37.617, 55.755, YearCe(1776.), false).contains("occupation"));
        assert!(has_regional_history(129.73, 62.03, YearCe(1632.)));
        assert!(!has_regional_history(129.73, 62.03, YearCe(1631.)));
    }

    #[test]
    fn siberian_towns_with_only_a_russian_name_read_in_latin_letters() {
        for (cyrillic, roman) in [
            ("Красноярск", "Krasnoyarsk"),
            ("Владивосток", "Vladivostok"),
            ("Новосибирск", "Novosibirsk"),
            ("Ново-Николаевск", "Novo-Nikolayevsk"),
            ("Якутск", "Yakutsk"),
            ("Ербогачён", "Yerbogachën"),
            ("Щучье", "Shchuchye"),
            ("Имән-ҡала", "Imän-qala"),
            ("Kyzyl", "Kyzyl"),
        ] {
            assert_eq!(latin(cyrillic), roman);
        }
        let (lon, lat) = (92.85, 56.01);
        let (x, y) = cell(lon, lat);
        let tile = CaptionTile::decode(&map_pack(&format!("{x}-{y}.opm"))).unwrap();
        assert_eq!(
            tile.at(lon, lat, YearCe(2026.), "en", true)
                .place
                .as_deref(),
            Some("Krasnoyarsk")
        );
        assert_eq!(
            tile.at(lon, lat, YearCe(2026.), "ru", true)
                .place
                .as_deref(),
            Some("Красноярск")
        );
    }

    #[test]
    fn regional_north_american_jurisdictions_preserve_quebec_and_independence_dates() {
        for (lon, lat, year, expected) in [
            (-79.38, 43.65, 1775., "Province of Quebec · British claim"),
            (-51.72, 64.18, 1775., "Nunaat · Danish occupation"),
            (
                -70.757,
                43.077,
                1775.,
                "New Hampshire Colony · British occupation",
            ),
            (
                -75.566,
                39.663,
                1775.,
                "Lower Counties on the Delaware · British occupation",
            ),
            (-75.15, 39.95, 1775., "Pennsylvania · British occupation"),
            (
                -90.07,
                29.954,
                1775.,
                "Spanish Louisiana · Spanish occupation",
            ),
            (
                -71.06,
                42.36,
                1607.,
                "Virginia charter claim · English Empire",
            ),
        ] {
            let line = jurisdictions(lon, lat, YearCe(year), true);
            assert!(line.ends_with(expected), "{lon} {lat} {year} {line}");
        }
        assert_eq!(
            jurisdictions(-51.72, 64.18, YearCe(2026.), false),
            "Nunaat · Danish Realm"
        );
        assert!(
            jurisdictions(-71.06, 42.36, YearCe(1776. + 185. / 366.), false)
                .contains("United States (disputed)")
        );
        // After the Treaty of Paris the original states read "United States":
        // Royce records no cession there, so nothing marks the land as taken.
        assert!(
            jurisdictions(-71.06, 42.36, YearCe(1783. + 245. / 365.), true)
                .ends_with("Massachusetts · United States")
        );
    }

    #[test]
    fn us_captions_read_county_state_and_occupation_at_every_stop() {
        for (lon, lat, year, local, expected) in [
            (
                -83.0,
                40.0,
                1857.,
                true,
                "Franklin County · Ohio · US occupation",
            ),
            (
                -83.0,
                40.0,
                1929.,
                true,
                "Franklin County · Ohio · US occupation",
            ),
            (
                -83.0,
                40.0,
                2026.,
                true,
                "Franklin County · Ohio · US occupation",
            ),
            (
                -83.0,
                40.0,
                1929.,
                false,
                "Shawnee, Wyandot and Lenape lands",
            ),
            (
                -83.0,
                40.0,
                2026.,
                false,
                "Shawnee, Wyandot and Lenape lands",
            ),
            (
                -90.2,
                38.63,
                1857.,
                true,
                "St. Louis County · Missouri · United States",
            ),
            // The city-county shares the place line's name.
            (-90.2, 38.63, 1929., true, "Missouri · United States"),
            (-122.42, 37.77, 1857., true, "California · US occupation"),
            (-122.42, 37.77, 1991., true, "California · US occupation"),
            (
                -73.99,
                40.73,
                1991.,
                true,
                "New York County · New York · United States",
            ),
            (
                -73.95,
                40.65,
                1857.,
                true,
                "Kings County · New York · United States",
            ),
            (
                -104.99,
                39.74,
                1857.,
                true,
                "Arapahoe County · Kansas Territory · US claim",
            ),
            (
                -77.04,
                38.9,
                2026.,
                true,
                "District of Columbia · United States",
            ),
            (
                -149.9,
                61.22,
                1929.,
                true,
                "Third Judicial District · Alaska Territory · US claim",
            ),
            // Puerto Rico keeps the survey's wording.
            (-66.1, 18.45, 1929., true, "Puerto Rico · US occupation"),
            (-66.1, 18.45, 2026., false, "United States"),
            (
                -157.86,
                21.31,
                1929.,
                true,
                "Honolulu County · Territory of Hawaiʻi · US occupation",
            ),
            (-157.86, 21.31, 1929., false, "Hawaiʻi"),
            (
                -157.86,
                21.31,
                2026.,
                true,
                "Honolulu County · Hawaiʻi · US occupation",
            ),
        ] {
            assert_eq!(
                jurisdictions(lon, lat, YearCe(year), local),
                expected,
                "{lon} {lat} {year} {local}"
            );
        }
    }

    fn german_tile() -> CaptionTile {
        CaptionTile::decode(&map_pack("19-14.opm")).unwrap()
    }

    #[test]
    fn leipzig_changes_jurisdiction_on_the_reunification_date() {
        let tile = german_tile();
        let day = 1990.0 + 275.0 / 365.0;
        let before = tile.at(12.37, 51.34, YearCe(day - 1.0 / 365.0), "en", false);
        let after = tile.at(12.37, 51.34, YearCe(day), "en", false);
        assert!(
            before.jurisdictions.iter().any(|s| s == "East Germany"),
            "{:?}",
            before.jurisdictions
        );
        assert!(
            after.jurisdictions.iter().any(|s| s == "Germany"),
            "{:?}",
            after.jurisdictions
        );
        assert!(!after.jurisdictions.contains(&"East Germany".to_owned()));
    }

    #[test]
    fn renamed_city_uses_active_source_and_requested_language() {
        let tile = CaptionTile::decode(&map_pack("21-14.opm")).unwrap();
        let old = tile.at(30.33291, 59.93446, YearCe(1991.6), "en", true);
        assert!(
            !old.jurisdictions.iter().any(|s| s == "Saint Petersburg"),
            "{:?}",
            old.jurisdictions
        );
        assert!(old.jurisdictions.contains(&"Soviet Union".to_string()));
        assert_eq!(
            tile.at(30.33291, 59.93446, YearCe(1991.6), "en", true)
                .place
                .as_deref(),
            Some("Leningrad")
        );
        assert_eq!(
            tile.at(30.35385, 59.93180, YearCe(1991.8), "en", true)
                .place
                .as_deref(),
            Some("Saint Petersburg")
        );
        assert_eq!(
            tile.at(30.35385, 59.93180, YearCe(1991.8), "ru", true)
                .place
                .as_deref(),
            Some("Санкт-Петербург")
        );
    }

    #[test]
    fn kou_reads_as_honolulu_from_1809() {
        // The survey's Kou point, 40 m from its 1809 Honolulu node.
        let (lon, lat) = (-157.8582036, 21.3043973);
        let (x, y) = cell(lon, lat);
        let tile = CaptionTile::decode(&map_pack(&format!("{x}-{y}.opm"))).unwrap();
        let place = |year| tile.at(lon, lat, YearCe(year), "en", true).place;
        for year in [1776., 1808.9] {
            // OHM dates the hamlet "1100~"; the caption leaves that out.
            assert_eq!(place(year).as_deref(), Some("Kou"), "{year}");
        }
        for year in [1809., 1857., 1929., 1991., 2026.] {
            assert_eq!(place(year).as_deref(), Some("Honolulu"), "{year}");
        }
    }

    #[test]
    fn competing_claims_retain_their_separate_intervals() {
        let tile = CaptionTile::decode(&map_pack("7-12.opm")).unwrap();
        let labels = |y| {
            tile.at(-103.26, 33.92, YearCe(y), "en", false)
                .jurisdictions
        };
        for (year, expected) in [
            (1836. + 60. / 366., false),  // March 1
            (1836. + 61. / 366., true),   // March 2
            (1845. + 360. / 365., true),  // December 27
            (1845. + 361. / 365., false), // December 28
        ] {
            let active = labels(year);
            assert_eq!(
                active.contains(&"Joint Mexico-Texas Claim (disputed)".to_string()),
                expected,
                "{year}: {active:?}"
            );
            assert_eq!(
                active.contains(&"Republic of Texas".to_string()),
                expected,
                "{year}: {active:?}"
            );
        }
    }

    #[test]
    fn palestine_separates_country_from_administration_on_both_sides_of_jerusalem() {
        let tile = CaptionTile::decode(&map_pack("21-12.opm")).unwrap();
        // Egypt's occupation of Gaza carries the run back through the
        // mandate to the Ottomans; Jordan's administration of the West Bank
        // does not.
        const GAZA: &str = "Israeli occupation since 1967 (Crusader since 1099, Ayyubid since 1187, Mamluk since 1260, Ottoman since 1516, British since 1917, Egyptian since 1948)";
        const RAFAH: &str = GAZA;
        const WEST_BANK: &str = "Israeli occupation since 1967";
        for (lon, lat, division, since) in [
            (34.4668, 31.5017, "Gaza Strip", GAZA),
            (34.25, 31.287, "Gaza Strip", RAFAH),
            (35.204, 31.904, "West Bank", WEST_BANK),
            (35.202, 31.705, "West Bank", WEST_BANK),
            (35.096, 31.53, "West Bank", WEST_BANK),
            (35.262, 32.222, "West Bank", WEST_BANK),
            (35.46, 31.856, "West Bank", WEST_BANK),
            (35.234, 31.778, "East Jerusalem", WEST_BANK),
        ] {
            for year in [1968., 1991., 1995., 2005., 2006., 2026.] {
                assert_eq!(
                    tile.at(lon, lat, YearCe(year), "en", true).jurisdictions,
                    [division, "Palestine", since],
                    "{lon}, {lat} in {year}"
                );
                assert_eq!(
                    tile.at(lon, lat, YearCe(year), "en", false).jurisdictions,
                    ["Palestine", since]
                );
            }
        }
        // On screen each earlier occupier takes a line of its own.
        assert_eq!(
            tile.at(34.4668, 31.5017, YearCe(2026.), "en", false)
                .lines(),
            (
                "Palestine · Israeli occupation since 1967".to_owned(),
                [
                    "Crusader since 1099",
                    "Ayyubid since 1187",
                    "Mamluk since 1260",
                    "Ottoman since 1516",
                    "British since 1917",
                    "Egyptian since 1948"
                ]
                .map(str::to_owned)
                .to_vec()
            )
        );
        for (lon, lat, district) in [
            (35.22, 31.78, "Jerusalem District"),
            (34.752, 32.054, "Tel Aviv District"),
            (34.99, 32.81, "Haifa Subdistrict"),
        ] {
            assert_eq!(
                tile.at(lon, lat, YearCe(2026.), "en", true).jurisdictions,
                [district, "Occupied Palestine"]
            );
            assert_eq!(
                tile.at(lon, lat, YearCe(2026.), "en", false).jurisdictions,
                ["Occupied Palestine"]
            );
        }
        assert_eq!(
            tile.at(35.234, 31.778, YearCe(2026.), "ar-PS", true)
                .jurisdictions,
            ["القدس الشرقية", "فلسطين", "الاحتلال الإسرائيلي"]
        );
        assert_eq!(
            tile.at(35.22, 31.78, YearCe(2026.), "he", false)
                .jurisdictions,
            ["פלסטין הכבושה"]
        );
        assert_eq!(
            tile.at(35.91, 31.95, YearCe(2026.), "en", false)
                .jurisdictions,
            ["Jordan"]
        );
        assert_eq!(
            tile.at(34.4668, 31.5017, YearCe(2026.), "en", true)
                .place
                .as_deref(),
            Some("Gaza")
        );
    }

    #[test]
    fn palestine_caption_transitions_are_date_bounded() {
        let tile = CaptionTile::decode(&map_pack("21-12.opm")).unwrap();
        let labels = |x, y, year| {
            super::super::since::undated(
                &tile
                    .at(x, y, YearCe(year), "en", true)
                    .jurisdictions
                    .join(" · "),
            )
        };
        for (lon, lat, day, before, after) in [
            (
                35.22,
                31.78,
                1948. + 134. / 366.,
                "Palestine Mandate · British occupation",
                "Occupied Palestine",
            ),
            (
                34.4668,
                31.5017,
                1948. + 134. / 366.,
                "Palestine Mandate · British occupation",
                "Palestine · Egyptian occupation",
            ),
            (
                34.4668,
                31.5017,
                1956. + 307. / 366.,
                "All-Palestine Government · Egyptian occupation",
                "Palestine · Israeli occupation",
            ),
            (
                34.4668,
                31.5017,
                1957. + 65. / 365.,
                "Israeli occupation",
                "Palestine · Egyptian occupation",
            ),
            (
                34.4668,
                31.5017,
                1967. + 156. / 365.,
                "Palestine · Egyptian occupation",
                "Israeli occupation",
            ),
            (
                35.234,
                31.778,
                1967. + 157. / 365.,
                "Jordanian administration",
                "Israeli occupation",
            ),
            (
                35.204,
                31.904,
                1967. + 160. / 365.,
                "Jordanian administration",
                "Israeli occupation",
            ),
        ] {
            assert!(
                labels(lon, lat, day - 0.001).ends_with(before),
                "{day} before"
            );
            assert!(labels(lon, lat, day).ends_with(after), "{day} after");
        }
        assert_eq!(
            labels(34.4668, 31.5017, 1100.),
            "Palestine · Crusader occupation"
        );
        // Palestine's earlier eras (Tony, survey doc D8): the Hasmonean
        // kingdom and the caliphates are its own.
        for (year, expected) in [
            (-419., "Palestine · Achaemenid occupation"),
            (-100., "Hasmonean Kingdom"),
            (26., "Province of Judaea · Roman occupation"),
            (250., "Province of Syria Palaestina · Roman occupation"),
            (520., "Province of Palaestina Prima · Byzantine occupation"),
            (640., "Rashidun Caliphate"),
            (1100., "Kingdom of Jerusalem · Crusader occupation"),
            (1200., "Palestine · Ayyubid occupation"),
            (1870., "Palestine · Ottoman occupation"),
            (1897., "Palestine · Ottoman occupation"),
            (1919., "Palestine · British occupation"),
            (1921., "Palestine · British occupation"),
            (1929., "Palestine Mandate · British occupation"),
        ] {
            assert_eq!(labels(35.234, 31.778, year), expected, "{year}");
        }
    }

    #[test]
    fn holes_edges_and_date_line_cells() {
        let ring = |a, b| vec![[a, a], [b, a], [b, b], [a, b]];
        let rings = vec![ring(0, 10000000), ring(2500000, 7500000)];
        assert!(within(&rings, 0.1, 0.5));
        assert!(!within(&rings, 0.5, 0.5));
        assert!(within(&rings, 0.25, 0.5));
        assert!(!within(&rings, 1.5, 0.5));
        assert_eq!(cell(180., 90.), cell(-180., 90.));
        assert!(
            german_tile()
                .at(12.37, 51.34, YearCe(-1e6), "en", true)
                .jurisdictions
                .is_empty()
        );
    }

    #[test]
    fn every_caption_name_is_english() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets/ohm-political");
        let mut foreign = std::collections::BTreeSet::new();
        for entry in std::fs::read_dir(&root).expect("fetch historical packs") {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "opm") {
                continue;
            }
            let tile = CaptionTile::decode(&std::fs::read(&path).unwrap()).unwrap();
            let names =
                tile.places
                    .iter()
                    .map(|p| &p.names)
                    .chain(tile.jurisdictions.iter().flat_map(|j| {
                        std::iter::once(&j.names).chain(j.history.iter().map(|h| &h.names))
                    }));
            foreign.extend(
                names
                    .filter_map(|n| name(n, "en"))
                    .filter(|n| !crate::culture::english_names::latin_letters(n))
                    .map(str::to_owned),
            );
        }
        assert!(
            foreign.is_empty(),
            "add these to data/culture/political/english-names.json: {foreign:?}"
        );
    }

    #[test]
    fn every_globe_city_label_is_english() {
        let map = GlobeBorders::decode(&map_pack("globe.opg")).unwrap();
        let foreign: Vec<_> = map
            .cities
            .iter()
            .filter_map(|city| city.label("en"))
            .filter(|label| !crate::culture::english_names::latin_letters(label))
            .collect();
        assert!(
            foreign.is_empty(),
            "add these to data/culture/political/english-names.json: {foreign:?}"
        );
        let chengdu = map.cities.iter().find(|c| {
            (c.lon - 104.06).abs() < 0.01 && (c.lat - 30.66).abs() < 0.01 && c.end > YearCe(2026.0)
        });
        assert_eq!(
            chengdu.and_then(|c| c.label("en")).as_deref(),
            Some("Chengdu")
        );
        assert!(
            map.cities
                .iter()
                .any(|c| c.label("zh").as_deref() == Some("成都市"))
        );
    }

    #[test]
    fn globe_uses_dated_levels_and_attested_city_names() {
        let map = GlobeBorders::decode(&map_pack("globe.opg")).unwrap();
        assert_eq!(map.active(YearCe(-1e6), true).count(), 0);
        let wide = map.active(YearCe(1990.), false).count();
        assert!(wide > 0 && map.active(YearCe(1990.), true).count() > wide);
        for (y, expected) in [(1991.6, "Leningrad"), (1991.8, "Saint Petersburg")] {
            assert!(
                map.cities
                    .iter()
                    .filter(|p| p.city && p.stands_in(YearCe(y)))
                    .any(|p| (p.lon - 30.34).abs() < 0.02
                        && (p.lat - 59.93).abs() < 0.02
                        && p.label("en").as_deref() == Some(expected))
            );
        }
    }

    #[test]
    fn moscow_survey_ids_read_as_english_district_names() {
        assert_eq!(moscow_district("r2835485"), Some("Arbat District"));
        assert_eq!(moscow_district("r2835497"), Some("Yakimanka District"));
        assert_eq!(moscow_district("r1"), None);
        let ids: std::collections::HashSet<_> = MOSCOW_DISTRICTS.iter().map(|(id, _)| id).collect();
        assert_eq!(ids.len(), MOSCOW_DISTRICTS.len());
    }

    #[test]
    fn place_never_crosses_state_borders_and_falls_back_to_containing_city() {
        let place_at = |lon: f64, lat: f64| {
            let (x, y) = cell(lon, lat);
            CaptionTile::decode(&map_pack(&format!("{x}-{y}.opm")))
                .unwrap()
                .at(lon, lat, YearCe(2026.), "en", true)
                .place
        };
        // Union Square and Morningside Heights must not borrow Hoboken / Cliffside Park across the Hudson.
        assert_eq!(place_at(-73.991, 40.735).as_deref(), Some("New York"));
        assert_eq!(place_at(-73.966, 40.804).as_deref(), Some("New York"));
        // Philadelphia waterfront (PA) must not read Camden (NJ).
        assert_ne!(place_at(-75.140, 39.950).as_deref(), Some("Camden"));
        // Georgetown (DC) must not read Arlington (VA).
        assert_ne!(place_at(-77.063, 38.905).as_deref(), Some("Arlington"));
    }
}
