//! Watercraft (M5 plan D8, Tasks 13 and 19): the cited vessel table
//! (`data/culture/maritime.json`), the routes its vessels sail ([`routes`]), the part of a route
//! a region draws ([`drawn`]), where a vessel is on its route at a given clock, with its bobbing,
//! roll and sail sway ([`motion`]), and what the table's parts must say together ([`table`]).
//!
//! - **The table.** Each type gives a hull, a speed and the span it was in use. Each entry puts a
//!   type on one water for an era inside that span: a river reach (a cited upstream end on a
//!   named river and either a downstream end or the river's mouth), a lake (a point on its open
//!   water), or a coast or sea lane (waypoints at sea). An entry has a traffic density and its
//!   own citations. Sizes the evidence doesn't give are calls, listed in the table.
//! - **Existence.** A vessel exists only while its era range holds the shown age and its route
//!   validates on that era's water ([`routes::validate_chain`] for rivers); a date or region
//!   change despawns it before the new world shows (the shell, `crate::ships` in the app). Lakes,
//!   coasts and sea lanes are routed in Task 20; until then only the river kits sail.

pub mod drawn;
pub mod harbours;
pub mod lanes;
pub mod motion;
pub mod routes;
pub mod sea_ice;
pub mod table;
pub mod wildlife;

#[cfg(test)]
mod tests;

use crate::deep_time::bce_age;
use crate::deep_time::{PRESENT_YEAR_CE, YearsBp};
use crate::geo::{GeoDir, latlon_to_geo};

/// A hull's size (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hull {
    pub length_m: f64,
    pub beam_m: f64,
    pub draft_m: f64,
}

/// The water a vessel sails.
#[derive(Clone, Debug, PartialEq)]
pub enum Water {
    /// A reach of a named river from `from` (upstream) down to `to`, or to the river's mouth
    /// when `to` is `None`.
    River {
        river: String,
        from: GeoDir,
        to: Option<GeoDir>,
    },
    /// A named lake, found by a point on its open water.
    Lake { lake: String, at: GeoDir },
    /// A route along a coast: waypoints at sea, in order.
    Coast { name: String, points: Vec<GeoDir> },
    /// A route across open sea: waypoints at sea, in order.
    SeaLane { name: String, points: Vec<GeoDir> },
}

impl Water {
    /// The table's name for its kind.
    pub fn kind(&self) -> &'static str {
        match self {
            Water::River { .. } => "river",
            Water::Lake { .. } => "lake",
            Water::Coast { .. } => "coast",
            Water::SeaLane { .. } => "sea_lane",
        }
    }
}

/// A vessel type: its hull, speed and the span it was in use.
#[derive(Clone, Debug, PartialEq)]
pub struct VesselType {
    pub id: String,
    pub name: String,
    /// `(start, end)`: the start the older age.
    pub era: (YearsBp, YearsBp),
    pub hull: Hull,
    /// Its speed along its route (m/s).
    pub speed_mps: f64,
    pub citations: Vec<String>,
}

/// One entry of the vessel table: a type on one water for an era.
#[derive(Clone, Debug, PartialEq)]
pub struct Vessel {
    pub id: String,
    /// Its [`VesselType`]'s id.
    pub type_id: String,
    /// Its type's name.
    pub name: String,
    pub culture: String,
    pub water: Water,
    /// `(start, end)`: the start the older age.
    pub era: (YearsBp, YearsBp),
    /// Its type's hull.
    pub hull: Hull,
    /// Its type's speed along its route (m/s).
    pub speed_mps: f64,
    /// Vessels per 100 km of route.
    pub traffic_per_100km: f64,
    /// The entry's own citations (for its water and era); its type has more.
    pub citations: Vec<String>,
}

impl Vessel {
    /// Whether its era range holds `age` (both ends included).
    pub fn in_era(&self, age: YearsBp) -> bool {
        age.0 <= self.era.0.0 && age.0 >= self.era.1.0
    }

    /// How many of it sail a route `length_m` long: its traffic density over that length,
    /// rounded, and at least one on any route.
    pub fn count_on(&self, length_m: f64) -> u32 {
        self.count_among(length_m, None)
    }

    /// How many of it sail a route `length_m` long whose shores hold `density_per_km2` people
    /// (HYDE's, the mean along the route; `None` where unknown): its traffic times
    /// [`traffic_factor`], at least one. On a coast or sea lane, at most
    /// [`OPEN_WATER_PER_SIGHT`] within [`SIGHT_M`] (open-sea traffic stays sparse).
    pub fn count_among(&self, length_m: f64, density_per_km2: Option<f32>) -> u32 {
        let per_100km = self.traffic_per_100km * traffic_factor(density_per_km2);
        let count = ((per_100km * length_m / 100_000.0).round() as u32).max(1);
        if !matches!(self.water, Water::Coast { .. } | Water::SeaLane { .. }) {
            return count;
        }
        // On each leg of the ping-pong cycle, adjacent slots must be strictly
        // farther apart than a full sight window, including both endpoints.
        let limit = ((length_m / SIGHT_M).ceil() as u32).saturating_sub(1);
        count.min(limit.max(OPEN_WATER_PER_SIGHT as u32))
    }

    /// Even spacing on the full cycle gives at most one boat per direction
    /// in any sight window. Other waters retain independent slot phases.
    pub fn starting_phase_m(&self, slot: u32, count: u32, length_m: f64) -> f64 {
        if matches!(self.water, Water::Coast { .. } | Water::SeaLane { .. }) && count > 1 {
            let cycle = 2.0 * length_m;
            (motion::phase_m(&self.id, 0, length_m) + cycle * f64::from(slot) / f64::from(count))
                % cycle
        } else {
            motion::phase_m(&self.id, slot, length_m)
        }
    }
}

/// The population density (people per km²) at which a route carries the table's traffic.
pub const REFERENCE_DENSITY_PER_KM2: f64 = 10.0;
/// The traffic factor's bounds.
pub const TRAFFIC_FACTOR_RANGE: (f64, f64) = (0.25, 4.0);
/// A boat is in sight this far (m) either way along a lane, and open water keeps to this many in
/// sight.
pub const SIGHT_M: f64 = 8_000.0;
pub const OPEN_WATER_PER_SIGHT: f64 = 2.0;

/// How much busier than the table's traffic a route is whose shores hold `density_per_km2`
/// people: the square root of the density over [`REFERENCE_DENSITY_PER_KM2`], within
/// [`TRAFFIC_FACTOR_RANGE`]; 1 where the density is unknown. A route through a valley of 160
/// people per km² (the New Kingdom Nile) carries four times the table's boats; one through
/// forest of half a person per km², a quarter.
pub fn traffic_factor(density_per_km2: Option<f32>) -> f64 {
    let Some(d) = density_per_km2 else {
        return 1.0;
    };
    let (lo, hi) = TRAFFIC_FACTOR_RANGE;
    (f64::from(d.max(0.0)) / REFERENCE_DENSITY_PER_KM2)
        .sqrt()
        .clamp(lo, hi)
}

/// The vessel table: its types and its entries.
#[derive(Clone, Debug, PartialEq)]
pub struct VesselTable {
    pub types: Vec<VesselType>,
    pub vessels: Vec<Vessel>,
}

/// Why a vessel table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum VesselsError {
    Malformed(String),
    /// A type refused (its id and why).
    Type(String, &'static str),
    /// A vessel refused (its id and why).
    Vessel(String, &'static str),
}

/// A year as the table writes it: `"2600 BCE"`, `"1950 CE"` or `"present"`, as years before
/// the game's present.
pub fn parse_year(text: &str) -> Option<YearsBp> {
    let text = text.trim();
    if text == "present" {
        return Some(YearsBp(0.0));
    }
    let (number, era) = text.split_once(' ')?;
    let year: f64 = number.parse().ok().filter(|y: &f64| *y >= 1.0)?;
    match era {
        "BCE" => Some(bce_age(year)),
        "CE" if year <= f64::from(PRESENT_YEAR_CE) => {
            Some(YearsBp(f64::from(PRESENT_YEAR_CE) - year))
        }
        _ => None,
    }
}

/// An `era` pair: its start the older year.
fn era_of(value: &serde_json::Value) -> Result<(YearsBp, YearsBp), &'static str> {
    let year = |k: usize| value[k].as_str().and_then(parse_year).ok_or("era");
    let (start, end) = (year(0)?, year(1)?);
    if start.0 < end.0 {
        return Err("an era ending before it starts");
    }
    Ok((start, end))
}

/// Non-empty citation strings.
fn citations_of(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .map(|c| {
            c.iter()
                .filter_map(|t| t.as_str())
                .filter(|t| !t.trim().is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// A positive number.
fn positive(x: &serde_json::Value) -> Option<f64> {
    x.as_f64().filter(|x| *x > 0.0)
}

/// A `[lat, lon]` point.
fn point_of(p: &serde_json::Value) -> Result<GeoDir, &'static str> {
    let (Some(lat), Some(lon)) = (p[0].as_f64(), p[1].as_f64()) else {
        return Err("a point");
    };
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err("coordinates out of range");
    }
    Ok(latlon_to_geo(lat, lon))
}

/// A `water` object.
fn water_of(w: &serde_json::Value) -> Result<Water, &'static str> {
    let name = |key: &str, why: &'static str| {
        w[key]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .ok_or(why)
    };
    let points = || -> Result<Vec<GeoDir>, &'static str> {
        let points = w["points"]
            .as_array()
            .ok_or("points")?
            .iter()
            .map(point_of)
            .collect::<Result<Vec<_>, _>>()?;
        if points.len() < 2 {
            return Err("fewer than two points");
        }
        Ok(points)
    };
    Ok(match w["kind"].as_str() {
        Some("river") => Water::River {
            river: name("river", "river")?,
            from: point_of(&w["from"])?,
            to: if w["to"].is_null() {
                None
            } else {
                Some(point_of(&w["to"])?)
            },
        },
        Some("lake") => Water::Lake {
            lake: name("lake", "lake")?,
            at: point_of(&w["at"])?,
        },
        Some("coast") => Water::Coast {
            name: name("name", "name")?,
            points: points()?,
        },
        Some("sea_lane") => Water::SeaLane {
            name: name("name", "name")?,
            points: points()?,
        },
        _ => return Err("water kind"),
    })
}

/// Parses a vessel table (`data/culture/maritime.json`): `{ "types": [{ "id", "name", "era":
/// [start, end], "hull": { "length_m", "beam_m", "draft_m" }, "speed_mps", "citations": [...]
/// }], "vessels": [{ "id", "type", "culture", "water": {...}, "era": [start, end],
/// "traffic_per_100km", "citations": [...] }] }`. A water is `{ "kind": "river", "river",
/// "from": [lat, lon], "to": [lat, lon] | null }`, `{ "kind": "lake", "lake", "at": [lat, lon]
/// }` or `{ "kind": "coast" | "sea_lane", "name", "points": [[lat, lon], ...] }`. Every type
/// and vessel needs an era whose start is no later than its end and at least one citation;
/// every type a positive hull and speed; every vessel a known type, coordinates in range, two
/// points or more on a coast or lane, and a positive traffic. What the parts say together (a
/// vessel's era inside its type's, a stop in range) is [`table::faults`]'s.
pub fn table_from_json(text: &str) -> Result<VesselTable, VesselsError> {
    let bad = |what: &str| VesselsError::Malformed(what.to_string());
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| VesselsError::Malformed(e.to_string()))?;
    let mut types = Vec::new();
    for t in value["types"].as_array().ok_or_else(|| bad("types"))? {
        let id = t["id"].as_str().ok_or_else(|| bad("type id"))?.to_string();
        let refuse = |why: &'static str| VesselsError::Type(id.clone(), why);
        let h = &t["hull"];
        let hull = Hull {
            length_m: positive(&h["length_m"]).ok_or_else(|| refuse("hull length"))?,
            beam_m: positive(&h["beam_m"]).ok_or_else(|| refuse("hull beam"))?,
            draft_m: positive(&h["draft_m"]).ok_or_else(|| refuse("hull draft"))?,
        };
        let citations = citations_of(&t["citations"]);
        if citations.is_empty() {
            return Err(refuse("no citation"));
        }
        types.push(VesselType {
            name: t["name"].as_str().unwrap_or("").to_string(),
            era: era_of(&t["era"]).map_err(refuse)?,
            hull,
            speed_mps: positive(&t["speed_mps"]).ok_or_else(|| refuse("speed"))?,
            citations,
            id,
        });
    }
    let mut vessels = Vec::new();
    for v in value["vessels"].as_array().ok_or_else(|| bad("vessels"))? {
        let id = v["id"].as_str().ok_or_else(|| bad("id"))?.to_string();
        let refuse = |why: &'static str| VesselsError::Vessel(id.clone(), why);
        let ty = v["type"]
            .as_str()
            .and_then(|t| types.iter().find(|ty: &&VesselType| ty.id == t))
            .ok_or_else(|| refuse("unknown type"))?;
        let water = water_of(&v["water"]).map_err(refuse)?;
        let era = era_of(&v["era"]).map_err(refuse)?;
        let citations = citations_of(&v["citations"]);
        if citations.is_empty() {
            return Err(refuse("no citation"));
        }
        vessels.push(Vessel {
            type_id: ty.id.clone(),
            name: ty.name.clone(),
            culture: v["culture"].as_str().unwrap_or("").to_string(),
            water,
            era,
            hull: ty.hull,
            speed_mps: ty.speed_mps,
            traffic_per_100km: positive(&v["traffic_per_100km"])
                .ok_or_else(|| refuse("traffic"))?,
            citations,
            id,
        });
    }
    Ok(VesselTable { types, vessels })
}

/// The vessels of [`table_from_json`].
pub fn vessels_from_json(text: &str) -> Result<Vec<Vessel>, VesselsError> {
    table_from_json(text).map(|t| t.vessels)
}

/// The compiled-in vessel table (`data/culture/maritime.json`), parsed once.
pub fn shipped_table() -> &'static VesselTable {
    static DATA: std::sync::OnceLock<VesselTable> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        table_from_json(include_str!("../../../../data/culture/maritime.json"))
            .expect("the shipped vessel table")
    })
}

/// The compiled-in table's vessels.
pub fn shipped_vessels() -> &'static [Vessel] {
    &shipped_table().vessels
}
