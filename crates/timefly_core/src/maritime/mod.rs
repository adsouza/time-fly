//! Watercraft (M5 plan D8, Task 13): the cited vessel table (`data/culture/maritime.json`), the
//! routes its vessels sail ([`routes`]), the part of a route a region draws ([`drawn`]) and where
//! a vessel is on its route at a given clock, with its bobbing, roll and sail sway ([`motion`]).
//!
//! - **The table.** Each entry is a vessel type on one water: for now a river reach, given as a
//!   cited upstream end on a named river and either a downstream end or the river's mouth. It has
//!   an era range (years BCE, both ends included), a hull, a speed, a traffic density and its
//!   citations. Sizes the evidence doesn't give are calls, listed in the entry.
//! - **Existence.** A vessel exists only while its era range holds the shown age and its route
//!   validates on that era's rivers ([`routes::validate_chain`]); a date or region change
//!   despawns it before the new world shows (the shell, `crate::ships` in the app).

pub mod drawn;
pub mod motion;
pub mod routes;

#[cfg(test)]
mod tests;

use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, latlon_to_geo};
use crate::settlement::bce_age;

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
}

/// One entry of the vessel table.
#[derive(Clone, Debug, PartialEq)]
pub struct Vessel {
    pub id: String,
    pub name: String,
    pub culture: String,
    pub water: Water,
    /// `(start, end)`: the start the older age.
    pub era: (YearsBp, YearsBp),
    pub hull: Hull,
    /// Its speed along its route (m/s).
    pub speed_mps: f64,
    /// Vessels per 100 km of route.
    pub traffic_per_100km: f64,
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
        ((self.traffic_per_100km * length_m / 100_000.0).round() as u32).max(1)
    }
}

/// Why a vessel table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum VesselsError {
    Malformed(String),
    Vessel(String, &'static str),
}

/// Parses a vessel table: `{ "vessels": [{ "id", "name", "culture", "water": { "kind":
/// "river", "river", "from": [lat, lon], "to": [lat, lon] | null }, "era_bce": [start, end],
/// "hull": { "length_m", "beam_m", "draft_m" }, "speed_mps", "traffic_per_100km",
/// "citations": [...] }] }`. Every vessel needs coordinates in range, an era whose start is
/// before its end, a positive hull, speed and traffic, and at least one citation.
pub fn vessels_from_json(text: &str) -> Result<Vec<Vessel>, VesselsError> {
    let bad = |what: &str| VesselsError::Malformed(what.to_string());
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| VesselsError::Malformed(e.to_string()))?;
    let mut out = Vec::new();
    for v in value["vessels"].as_array().ok_or_else(|| bad("vessels"))? {
        let id = v["id"].as_str().ok_or_else(|| bad("id"))?.to_string();
        let refuse = |why: &'static str| VesselsError::Vessel(id.clone(), why);
        let point = |p: &serde_json::Value| -> Result<GeoDir, VesselsError> {
            let (Some(lat), Some(lon)) = (p[0].as_f64(), p[1].as_f64()) else {
                return Err(refuse("a point"));
            };
            if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
                return Err(refuse("coordinates out of range"));
            }
            Ok(latlon_to_geo(lat, lon))
        };
        let w = &v["water"];
        let water = match w["kind"].as_str() {
            Some("river") => Water::River {
                river: w["river"]
                    .as_str()
                    .ok_or_else(|| refuse("river"))?
                    .to_string(),
                from: point(&w["from"])?,
                to: if w["to"].is_null() {
                    None
                } else {
                    Some(point(&w["to"])?)
                },
            },
            _ => return Err(refuse("water kind")),
        };
        let (Some(start), Some(end)) = (v["era_bce"][0].as_f64(), v["era_bce"][1].as_f64()) else {
            return Err(refuse("era"));
        };
        if start < end {
            return Err(refuse("an era ending before it starts"));
        }
        let positive = |x: &serde_json::Value, why: &'static str| {
            x.as_f64().filter(|x| *x > 0.0).ok_or_else(|| refuse(why))
        };
        let h = &v["hull"];
        let hull = Hull {
            length_m: positive(&h["length_m"], "hull length")?,
            beam_m: positive(&h["beam_m"], "hull beam")?,
            draft_m: positive(&h["draft_m"], "hull draft")?,
        };
        let citations: Vec<String> = v["citations"]
            .as_array()
            .map(|c| {
                c.iter()
                    .filter_map(|t| t.as_str())
                    .filter(|t| !t.trim().is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        if citations.is_empty() {
            return Err(refuse("no citation"));
        }
        out.push(Vessel {
            name: v["name"].as_str().unwrap_or("").to_string(),
            culture: v["culture"].as_str().unwrap_or("").to_string(),
            water,
            era: (bce_age(start), bce_age(end)),
            hull,
            speed_mps: positive(&v["speed_mps"], "speed")?,
            traffic_per_100km: positive(&v["traffic_per_100km"], "traffic")?,
            citations,
            id,
        });
    }
    Ok(out)
}

/// The compiled-in vessel table (`data/culture/maritime.json`), parsed once.
pub fn shipped_vessels() -> &'static [Vessel] {
    static DATA: std::sync::OnceLock<Vec<Vessel>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        vessels_from_json(include_str!("../../../../data/culture/maritime.json"))
            .expect("the shipped vessel table")
    })
}
