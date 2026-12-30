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
//!   coasts and sea lanes are routed by [`lanes`].
//! - **Boating places** ([`BoatingPlace`]): towns whose canals are their streets (Venice). Boats
//!   there go on rounds between the walls ([`rounds`]) instead of up and down a route. So do those
//!   on a landmark's pool ([`Pool`]).
//! - **Ferries** ([`ferries`]): ferries shuttle about a harbour, or across a strait.

pub mod drawn;
pub mod ferries;
pub mod harbours;
pub mod lanes;
pub mod motion;
pub mod rounds;
pub mod routes;
pub mod sea_ice;
pub mod table;
pub mod wildlife;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use bevy_math::DVec2;

use crate::deep_time::{PRESENT_YEAR_CE, YearsBp, bce_age};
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
    /// The canals of a boating place, or its lake: all of them, or up and down its [`BoatLine`].
    Boating {
        place: Arc<BoatingPlace>,
        on_the_line: bool,
    },
    /// The routes of these ferry operators, each a `network` of the table of [`ferries`].
    Ferries { networks: Vec<String> },
}

/// A place known for the boats on its small waters, which go on [`rounds`].
#[derive(Clone, Debug, PartialEq)]
pub struct BoatingPlace {
    pub id: String,
    pub name: String,
    /// Its middle, where its mark stands.
    pub at: GeoDir,
    /// Whether its mark shows on the globe as well as over its region. A place in a big city
    /// that other landmarks already lead to is left off, so as not to crowd it.
    pub on_globe: bool,
    /// The reaches of the canal table that are its waters: whole ids, or their beginnings.
    pub reaches: Vec<String>,
    /// The park's lake that is its water, in place of canals.
    pub pond: Option<Pond>,
    /// Courses over open water that its canals open into.
    pub open: Vec<OpenCourse>,
    /// Bridges that leave boats less than the canal's width.
    pub narrows: Vec<Narrows>,
    /// Its water buses' line.
    pub line: Option<BoatLine>,
    /// The pool of a landmark, where that is its only water.
    pub pool: Option<Pool>,
}

/// The pool of a landmark (the lagoon of the Venetian in Las Vegas), which stands on the landmark's
/// ground and not at the level of any water about it. Its points are metres from the landmark's
/// middle, along its footprint and across it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pool {
    /// The landmark's id.
    pub landmark: String,
    /// Its surface above the landmark's base (m).
    pub water_m: f64,
    /// The closed course that its boats go round.
    pub course: Vec<DVec2>,
    /// Where boats lie moored, and the way each heads.
    pub moorings: Vec<(DVec2, DVec2)>,
}

/// A park's lake that boats are let out on.
#[derive(Clone, Debug, PartialEq)]
pub struct Pond {
    /// The park's id in the landmark table, and the name of its water there.
    pub landmark: String,
    pub water: String,
    /// The rows that boats for hire are drawn up in.
    pub rows: Vec<Row>,
}

/// Boats side by side at a landing stage.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The middle of the first boat, and of the last.
    pub ends: [GeoDir; 2],
    pub boats: u32,
    /// Which way they head (degrees clockwise from north).
    pub heading_deg: f64,
}

/// A bridge that boats pass through an opening of, or not at all, while it stood.
#[derive(Clone, Debug, PartialEq)]
pub struct Narrows {
    pub at: GeoDir,
    /// Half the opening's width (m): 0 where boats can't pass.
    pub half_m: f64,
    /// From its building until it went.
    pub era: (YearsBp, YearsBp),
}

impl Narrows {
    pub fn stands_at(&self, age: YearsBp) -> bool {
        self.era.0.0 >= age.0 && age.0 > self.era.1.0
    }
}

impl BoatingPlace {
    /// Whether the canal table's `reach` is one of its waters.
    pub fn holds(&self, reach: &str) -> bool {
        self.reaches.iter().any(|r| reach.starts_with(r.as_str()))
    }
}

/// A course over open water, clear of the shore on both sides.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenCourse {
    pub name: String,
    /// How far (m) on each side of it a canal's mouth still opens into it.
    pub half_m: f64,
    pub points: Vec<GeoDir>,
}

/// A line of water buses up and down one canal.
#[derive(Clone, Debug, PartialEq)]
pub struct BoatLine {
    /// The canal table's reach that it goes along.
    pub reach: String,
    /// Where the middle of a hull lies alongside each landing stage.
    pub stops: Vec<GeoDir>,
}

impl Water {
    /// The table's name for its kind.
    pub fn kind(&self) -> &'static str {
        match self {
            Water::River { .. } => "river",
            Water::Lake { .. } => "lake",
            Water::Coast { .. } => "coast",
            Water::SeaLane { .. } => "sea_lane",
            Water::Boating { .. } => "boating",
            Water::Ferries { .. } => "ferries",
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
    /// Vessels per 100 km of route, or of a boating place's canals. 0 for ferries, whose
    /// timetable says how many there are.
    pub traffic_per_100km: f64,
    /// Whether it comes to raid the shores it passes, whose harbours moor none of it.
    pub raids: bool,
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

    /// Whether it is so seldom seen on its river that a region shows it on the longest of its
    /// stretches there only, not one on every stretch.
    pub fn is_rare(&self) -> bool {
        matches!(self.water, Water::River { .. }) && self.traffic_per_100km < RARE_PER_100KM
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

/// Fewer boats than this to 100 km of river are rare ([`Vessel::is_rare`]).
pub const RARE_PER_100KM: f64 = 0.3;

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
    pub places: Vec<Arc<BoatingPlace>>,
    pub vessels: Vec<Vessel>,
}

/// Why a vessel table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum VesselsError {
    Malformed(String),
    /// A type refused (its id and why).
    Type(String, &'static str),
    /// A boating place refused (its id and why).
    Place(String, &'static str),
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
    let year = number.parse().ok().filter(|y: &f64| *y >= 1.0)?;
    match era {
        "BCE" => Some(bce_age(year)),
        "CE" if year <= f64::from(PRESENT_YEAR_CE) => Some(YearsBp::of_date(year)),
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

/// A list of `[lat, lon]` points, two or more.
fn points_of(value: &serde_json::Value) -> Result<Vec<GeoDir>, &'static str> {
    let points = value
        .as_array()
        .ok_or("points")?
        .iter()
        .map(point_of)
        .collect::<Result<Vec<_>, _>>()?;
    if points.len() < 2 {
        return Err("fewer than two points");
    }
    Ok(points)
}

/// The non-empty text at `key`.
fn text_of(w: &serde_json::Value, key: &'static str) -> Result<String, &'static str> {
    w[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .ok_or(key)
}

/// A place's `pond`.
fn pond_of(p: &serde_json::Value) -> Result<Pond, &'static str> {
    let rows = p["rows"].as_array().map_or(&[][..], Vec::as_slice);
    Ok(Pond {
        landmark: text_of(p, "landmark")?,
        water: text_of(p, "water")?,
        rows: rows
            .iter()
            .map(|r| {
                Ok(Row {
                    ends: [point_of(&r["from"])?, point_of(&r["to"])?],
                    boats: r["boats"].as_u64().filter(|n| *n > 1).ok_or("boats")? as u32,
                    heading_deg: r["heading_deg"].as_f64().ok_or("heading_deg")?,
                })
            })
            .collect::<Result<_, &'static str>>()?,
    })
}

/// `[x, y, ...]`: `N` numbers.
fn metres_of<const N: usize>(p: &serde_json::Value) -> Result<[f64; N], &'static str> {
    let p = p.as_array().ok_or("not a list of numbers")?;
    let p: Option<Vec<f64>> = p.iter().map(serde_json::Value::as_f64).collect();
    let p: Option<[f64; N]> = p.and_then(|p| p.try_into().ok());
    p.ok_or("not a list of numbers")
}

/// A place's `pool` object.
fn pool_of(p: &serde_json::Value) -> Result<Pool, &'static str> {
    let list = |key: &'static str| p[key].as_array().ok_or(key);
    let course: Vec<DVec2> = list("course_m")?
        .iter()
        .map(|p| metres_of(p).map(DVec2::from_array))
        .collect::<Result<_, _>>()?;
    if course.len() < 3 {
        return Err("a course of fewer than three points");
    }
    Ok(Pool {
        landmark: text_of(p, "landmark")?,
        water_m: positive(&p["water_m"]).ok_or("water_m")?,
        course,
        moorings: list("moorings_m")?
            .iter()
            .map(|m| {
                let [x, y, heading_deg] = metres_of(m)?;
                Ok((
                    DVec2::new(x, y),
                    DVec2::from_angle(heading_deg.to_radians()),
                ))
            })
            .collect::<Result<_, &'static str>>()?,
    })
}

/// A `places` object but for its id.
fn place_of(id: String, p: &serde_json::Value) -> Result<BoatingPlace, &'static str> {
    let reaches: Vec<String> = p["reaches"]
        .as_array()
        .ok_or("reaches")?
        .iter()
        .filter_map(|r| r.as_str().map(str::to_string))
        .collect();
    let open = p["open"].as_array().map_or(&[][..], Vec::as_slice);
    if citations_of(&p["citations"]).is_empty() {
        return Err("no citation");
    }
    Ok(BoatingPlace {
        id,
        name: text_of(p, "name")?,
        at: point_of(&p["at"])?,
        on_globe: p["on_globe"].as_bool().ok_or("on_globe")?,
        reaches,
        pond: match &p["pond"] {
            serde_json::Value::Null => None,
            pond => Some(pond_of(pond)?),
        },
        open: open
            .iter()
            .map(|o| {
                Ok(OpenCourse {
                    name: text_of(o, "name")?,
                    half_m: positive(&o["half_m"]).ok_or("half_m")?,
                    points: points_of(&o["points"])?,
                })
            })
            .collect::<Result<_, &'static str>>()?,
        narrows: p["narrows"]
            .as_array()
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|n| {
                Ok(Narrows {
                    at: point_of(&n["at"])?,
                    half_m: n["half_m"].as_f64().filter(|m| *m >= 0.0).ok_or("half_m")?,
                    era: era_of(&n["era"])?,
                })
            })
            .collect::<Result<_, &'static str>>()?,
        line: match &p["line"] {
            serde_json::Value::Null => None,
            line => Some(BoatLine {
                reach: text_of(line, "reach")?,
                stops: line["stops"]
                    .as_array()
                    .ok_or("stops")?
                    .iter()
                    .map(|s| point_of(&s["at"]))
                    .collect::<Result<_, _>>()?,
            }),
        },
        pool: match &p["pool"] {
            serde_json::Value::Null => None,
            pool => Some(pool_of(pool)?),
        },
    })
}

/// A `water` object.
fn water_of(w: &serde_json::Value, places: &[Arc<BoatingPlace>]) -> Result<Water, &'static str> {
    Ok(match w["kind"].as_str() {
        Some("river") => Water::River {
            river: text_of(w, "river")?,
            from: point_of(&w["from"])?,
            to: if w["to"].is_null() {
                None
            } else {
                Some(point_of(&w["to"])?)
            },
        },
        Some("lake") => Water::Lake {
            lake: text_of(w, "lake")?,
            at: point_of(&w["at"])?,
        },
        Some("coast") => Water::Coast {
            name: text_of(w, "name")?,
            points: points_of(&w["points"])?,
        },
        Some("sea_lane") => Water::SeaLane {
            name: text_of(w, "name")?,
            points: points_of(&w["points"])?,
        },
        Some("boating") => {
            let id = text_of(w, "place")?;
            let place = places.iter().find(|p| p.id == id).ok_or("unknown place")?;
            let on_the_line = w["on_the_line"].as_bool().unwrap_or(false);
            if on_the_line && place.line.is_none() {
                return Err("a place without a line");
            }
            Water::Boating {
                place: place.clone(),
                on_the_line,
            }
        }
        Some("ferries") => Water::Ferries {
            networks: serde_json::from_value(w["networks"].clone()).map_err(|_| "networks")?,
        },
        _ => return Err("water kind"),
    })
}

/// The boating places that have boats at `age`.
pub fn boating_places(age: YearsBp) -> impl Iterator<Item = &'static BoatingPlace> {
    let table = shipped_table();
    let boats_on = move |place: &BoatingPlace| {
        table.vessels.iter().any(|v| {
            v.in_era(age)
                && matches!(&v.water, Water::Boating { place: on, .. } if on.id == place.id)
        })
    };
    let places = table.places.iter().map(|place| &**place);
    places.filter(move |place| boats_on(place))
}

/// Parses a vessel table (`data/culture/maritime.json`): `{ "types": [{ "id", "name", "era":
/// [start, end], "hull": { "length_m", "beam_m", "draft_m" }, "speed_mps", "citations": [...] }],
/// "places": [{ "id", "name", "at", "on_globe", "reaches": [...], "pond": { "landmark", "water",
/// "rows": [{ "from", "to", "boats", "heading_deg" }] } | null, "open": [{ "name", "half_m",
/// "points" }], "narrows": [{ "name", "at", "half_m", "era" }], "line": { "reach", "stops": [{
/// "name", "at" }] } | null, "pool": { "landmark", "water_m", "course_m": [[x, y], ...],
/// "moorings_m": [[x, y, heading_deg], ...] } | null, "citations": [...] }], "vessels": [{ "id",
/// "type", "culture", "water": {...}, "era": [start, end], "traffic_per_100km", "raids": true,
/// "citations": [...] }] }` (`raids` may be left out: not a raider). A water is `{ "kind": "river", "river", "from": [lat, lon], "to": [lat, lon] | null }`,
/// `{ "kind": "lake", "lake", "at": [lat, lon] }`, `{ "kind": "coast" | "sea_lane", "name",
/// "points": [[lat, lon], ...] }`, `{ "kind": "boating", "place", "on_the_line" }` or `{ "kind":
/// "ferries", "networks" }`. Every type
/// and vessel needs an era whose start is no later than its end and at least one citation; every
/// type a positive hull and speed; every vessel a known type, coordinates in range, two points or
/// more on a coast or lane, and a positive traffic (but for ferries). What the parts say together (a vessel's era
/// inside its type's, a stop in range) is [`table::faults`]'s.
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
    let mut places = Vec::new();
    for p in value["places"].as_array().ok_or_else(|| bad("places"))? {
        let id = p["id"].as_str().ok_or_else(|| bad("place id"))?;
        let refuse = |why| VesselsError::Place(id.to_string(), why);
        places.push(Arc::new(place_of(id.to_string(), p).map_err(refuse)?));
    }
    let mut vessels = Vec::new();
    for v in value["vessels"].as_array().ok_or_else(|| bad("vessels"))? {
        let id = v["id"].as_str().ok_or_else(|| bad("id"))?.to_string();
        let refuse = |why: &'static str| VesselsError::Vessel(id.clone(), why);
        let ty = v["type"]
            .as_str()
            .and_then(|t| types.iter().find(|ty: &&VesselType| ty.id == t))
            .ok_or_else(|| refuse("unknown type"))?;
        let water = water_of(&v["water"], &places).map_err(refuse)?;
        let era = era_of(&v["era"]).map_err(refuse)?;
        let citations = citations_of(&v["citations"]);
        if citations.is_empty() {
            return Err(refuse("no citation"));
        }
        let traffic_per_100km = match (&water, positive(&v["traffic_per_100km"])) {
            // Its boats keep to a timetable.
            (Water::Ferries { .. }, None) => 0.0,
            (_, traffic) => traffic.ok_or_else(|| refuse("traffic"))?,
        };
        let raids = match &v["raids"] {
            serde_json::Value::Null => false,
            raids => raids.as_bool().ok_or_else(|| refuse("raids"))?,
        };
        vessels.push(Vessel {
            type_id: ty.id.clone(),
            name: ty.name.clone(),
            culture: v["culture"].as_str().unwrap_or("").to_string(),
            water,
            era,
            hull: ty.hull,
            speed_mps: ty.speed_mps,
            traffic_per_100km,
            raids,
            citations,
            id,
        });
    }
    Ok(VesselTable {
        types,
        places,
        vessels,
    })
}

/// The vessels of [`table_from_json`].
pub fn vessels_from_json(text: &str) -> Result<Vec<Vessel>, VesselsError> {
    table_from_json(text).map(|t| t.vessels)
}

/// The compiled-in vessel table (`data/culture/maritime.json`), parsed once.
pub fn shipped_table() -> &'static VesselTable {
    static DATA: std::sync::OnceLock<VesselTable> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        table_from_json(crate::packed::packed_text!("culture/maritime.json"))
            .expect("the shipped vessel table")
    })
}

/// The compiled-in table's vessels.
pub fn shipped_vessels() -> &'static [Vessel] {
    &shipped_table().vessels
}
