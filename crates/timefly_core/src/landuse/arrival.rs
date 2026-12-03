//! The human arrival table (M5 plan, D6): when people first lived on each landmass, compiled in
//! from `data/culture/human_arrival.json` (baked by `timefly-bake arrival` from the reviewed
//! outlines). A place in no landmass is unknown.

use std::sync::OnceLock;

use crate::culture::{RegionError, SphericalPolygon};
use crate::deep_time::YearsBp;
use crate::geo::GeoDir;

/// One landmass: its id, name, earliest-occupation age and outline.
#[derive(Clone, Debug)]
pub struct Landmass {
    pub id: String,
    pub name: String,
    /// People have lived here at this age and every younger one.
    pub age: YearsBp,
    pub year_text: String,
    pub source: String,
    pub polygons: Vec<SphericalPolygon>,
}

impl Landmass {
    /// Whether any of the landmass's polygons holds `geo`.
    pub fn contains(&self, geo: GeoDir) -> bool {
        self.polygons.iter().any(|p| p.contains(geo))
    }
}

/// Why an arrival table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrivalError {
    Malformed(String),
    Duplicate(String),
    Polygon(String, RegionError),
}

/// The arrival table, in the file's order.
#[derive(Clone, Debug)]
pub struct Arrival {
    landmasses: Vec<Landmass>,
}

impl Arrival {
    /// Parses a `human_arrival.json` table: `{ "landmasses": [{ "id", "name", "age_years",
    /// "year_text", "source", "polygons": [[[lat, lon], ...], ...] }] }`. Ids must be unique,
    /// ages positive and every polygon valid.
    pub fn from_json(text: &str) -> Result<Arrival, ArrivalError> {
        let bad = |what: &str| ArrivalError::Malformed(what.to_string());
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| ArrivalError::Malformed(e.to_string()))?;
        let mut landmasses: Vec<Landmass> = Vec::new();
        for m in value["landmasses"]
            .as_array()
            .ok_or_else(|| bad("landmasses"))?
        {
            let text_of = |key: &str| -> Result<String, ArrivalError> {
                Ok(m[key].as_str().ok_or_else(|| bad(key))?.to_string())
            };
            let id = text_of("id")?;
            if landmasses.iter().any(|x| x.id == id) {
                return Err(ArrivalError::Duplicate(id));
            }
            let age = m["age_years"]
                .as_f64()
                .filter(|a| *a > 0.0)
                .ok_or_else(|| bad("age_years"))?;
            let mut polygons = Vec::new();
            for poly in m["polygons"].as_array().ok_or_else(|| bad("polygons"))? {
                let pts: Option<Vec<(f64, f64)>> = poly
                    .as_array()
                    .ok_or_else(|| bad("polygon"))?
                    .iter()
                    .map(|p| Some((p[0].as_f64()?, p[1].as_f64()?)))
                    .collect();
                let pts = pts.ok_or_else(|| bad("vertex"))?;
                polygons.push(
                    SphericalPolygon::new(&pts)
                        .map_err(|e| ArrivalError::Polygon(id.clone(), e))?,
                );
            }
            if polygons.is_empty() {
                return Err(bad("a landmass without polygons"));
            }
            landmasses.push(Landmass {
                name: text_of("name")?,
                year_text: text_of("year_text")?,
                source: text_of("source")?,
                id,
                age: YearsBp(age),
                polygons,
            });
        }
        Ok(Arrival { landmasses })
    }

    /// The compiled-in table, parsed once.
    pub fn shipped() -> &'static Arrival {
        static DATA: OnceLock<Arrival> = OnceLock::new();
        DATA.get_or_init(|| {
            Arrival::from_json(include_str!("../../../../data/culture/human_arrival.json"))
                .expect("the shipped arrival table")
        })
    }

    /// Every landmass, in the table's order.
    pub fn landmasses(&self) -> &[Landmass] {
        &self.landmasses
    }

    /// The landmass holding `geo`, if any (they never overlap).
    pub fn landmass_at(&self, geo: GeoDir) -> Option<&Landmass> {
        self.landmasses.iter().find(|m| m.contains(geo))
    }

    /// Whether people lived at `geo` at `age`: `None` where no landmass holds the point.
    pub fn inhabited(&self, geo: GeoDir, age: YearsBp) -> Option<bool> {
        self.landmass_at(geo).map(|m| age.0 <= m.age.0)
    }
}
