//! Where and until when the Americas and Australia kept their own settlements after 1500 CE
//! (`data/culture/contact.json`; owner, 2026-12-09: "We should probably get rid of the European
//! timber-frame villages from all of North America at 1526 too").
//!
//! The coverage table's rows run by era band, and the band from 1500 CE gives North America,
//! Australia and most of South America the settlers' families from 1500 ([`super::coverage`]),
//! while the colonial style rules start each region on one date ([`super::styles`]). Contact
//! came area by area over three centuries: Manhattan's Lenape villages stood until New
//! Amsterdam (1624), the Plains' earth lodges and tipi camps until the 1870s, the Inca towns
//! until 1533. So from 1500 until an area's `native_until` year a site in it builds as its
//! people did:
//!
//! - **Family:** the area's, in place of a colonial row's ([`COLONIAL_FAMILIES`]); a row that
//!   already draws native houses (the Andes' adobe and stone, the Arctic's tents) keeps its own.
//!   A camp builds with the area's family where that is a camp family (the Plains' tipis).
//! - **Style:** the area's, else its culture's, never the region's colonial grid.
//!
//! An area is a list of boxes in degrees; the first area in the table with a box holding the
//! site's style cell decides, so a narrow early area listed before a wide late one carves
//! its piece out of it.

use std::sync::OnceLock;

use crate::deep_time::YearsBp;
use crate::geo::GeoDir;

use super::Style;
use super::styles::{STYLE_CELL_DEG, style_cell};

/// The rows a native area's family replaces: the settlers' timber frame and stone.
pub const COLONIAL_FAMILIES: [&str; 2] = ["european-timber", "mediterranean-stone"];

/// The first calendar year the table speaks for: the coverage table's band from 1500 CE.
pub const FROM_YEAR: f64 = 1500.0;

/// One area of the table.
#[derive(Clone, Debug, PartialEq)]
pub struct ContactArea {
    pub id: String,
    pub name: String,
    /// `[south, west, north, east]` in degrees.
    pub boxes: Vec<[f64; 4]>,
    /// The first year (CE) its settlements are the settlers'.
    pub native_until: i32,
    /// The kit family its people build with until then (`None`: the coverage row's).
    pub family: Option<String>,
    /// Its layout style until then (`None`: its culture's).
    pub style: Option<Style>,
}

impl ContactArea {
    fn holds(&self, lat: f64, lon: f64) -> bool {
        self.boxes
            .iter()
            .any(|b| lat >= b[0] && lat < b[2] && lon >= b[1] && lon < b[3])
    }

    /// Whether its own people still build it at `age`.
    pub fn native_at(&self, age: YearsBp) -> bool {
        let year = age.calendar_year();
        year >= FROM_YEAR && year < f64::from(self.native_until)
    }
}

/// Why the table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum ContactError {
    Malformed(String),
    Area(String, &'static str),
}

/// The style named `name` in the table.
fn style_named(name: &str) -> Option<Style> {
    Some(match name {
        "grid" => Style::Grid,
        "longhouses" => Style::Longhouses,
        "stockade" => Style::Stockade,
        "ring" => Style::Ring,
        "plaza" => Style::Plaza,
        "packed" => Style::Packed,
        _ => return None,
    })
}

/// Parses the table: `{ "areas": [{ "id", "name", "boxes": [[s, w, n, e], ...],
/// "native_until", "family"?, "style"?, "source" }] }`. Every area needs a box in range with
/// its south below its north and its west below its east, a year after 1500 and a source.
pub fn contact_from_json(text: &str) -> Result<Vec<ContactArea>, ContactError> {
    let bad = |what: &str| ContactError::Malformed(what.to_string());
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| ContactError::Malformed(e.to_string()))?;
    let mut out = Vec::new();
    for a in value["areas"].as_array().ok_or_else(|| bad("areas"))? {
        let id = a["id"].as_str().ok_or_else(|| bad("id"))?.to_string();
        let refuse = |why: &'static str| ContactError::Area(id.clone(), why);
        let mut boxes = Vec::new();
        for b in a["boxes"].as_array().ok_or_else(|| refuse("boxes"))? {
            let v: Vec<f64> = b
                .as_array()
                .ok_or_else(|| refuse("box"))?
                .iter()
                .filter_map(serde_json::Value::as_f64)
                .collect();
            let [s, w, n, e] = v[..] else {
                return Err(refuse("a box of four numbers"));
            };
            if !(-90.0..=90.0).contains(&s) || !(-90.0..=90.0).contains(&n) || s >= n {
                return Err(refuse("a box's latitudes"));
            }
            if !(-180.0..=180.0).contains(&w) || !(-180.0..=180.0).contains(&e) || w >= e {
                return Err(refuse("a box's longitudes"));
            }
            boxes.push([s, w, n, e]);
        }
        if boxes.is_empty() {
            return Err(refuse("no box"));
        }
        let native_until = a["native_until"]
            .as_i64()
            .filter(|&y| f64::from(y as i32) > FROM_YEAR && y < 2026)
            .ok_or_else(|| refuse("native_until"))? as i32;
        let style = match a["style"].as_str() {
            Some(s) => Some(style_named(s).ok_or_else(|| refuse("style"))?),
            None => None,
        };
        if a["source"].as_str().is_none_or(|t| t.trim().is_empty()) {
            return Err(refuse("no source"));
        }
        out.push(ContactArea {
            name: a["name"].as_str().unwrap_or(&id).to_string(),
            boxes,
            native_until,
            family: a["family"].as_str().map(str::to_string),
            style,
            id,
        });
    }
    Ok(out)
}

/// The compiled-in table, parsed once.
pub fn shipped() -> &'static [ContactArea] {
    static DATA: OnceLock<Vec<ContactArea>> = OnceLock::new();
    DATA.get_or_init(|| {
        contact_from_json(include_str!("../../../../data/culture/contact.json"))
            .expect("the shipped contact table parses")
    })
}

/// The area whose own people still build a site at `geo` and `age`: the first area of the
/// shipped table holding the centre of `geo`'s style cell, if its people still build there at
/// `age` (none before 1500 CE, where the coverage rows' own bands hold).
pub fn native_area(geo: GeoDir, age: YearsBp) -> Option<&'static ContactArea> {
    if age.calendar_year() < FROM_YEAR {
        return None;
    }
    let cell = style_cell(geo);
    let (lat, lon) = (
        (f64::from(cell.0) + 0.5) * STYLE_CELL_DEG,
        (f64::from(cell.1) + 0.5) * STYLE_CELL_DEG,
    );
    shipped()
        .iter()
        .find(|a| a.holds(lat, lon))
        .filter(|a| a.native_at(age))
}

/// The family a site at `geo` and `age` builds with in place of the coverage row `row`, if its
/// area's people still build there and the row is a colonial one.
pub fn native_family(geo: GeoDir, age: YearsBp, row: &str) -> Option<&'static str> {
    if !COLONIAL_FAMILIES.contains(&row) {
        return None;
    }
    native_area(geo, age).and_then(|a| a.family.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn at(lat: f64, lon: f64, year: i32) -> Option<&'static str> {
        native_area(latlon_to_geo(lat, lon), YearsBp::of_year(year)).map(|a| a.id.as_str())
    }

    #[test]
    fn the_shipped_table_parses_and_names_known_families() {
        let areas = shipped();
        assert!(areas.len() > 30);
        for a in areas {
            if let Some(f) = &a.family {
                assert!(
                    super::super::coverage::KIT_FAMILIES
                        .iter()
                        .any(|(id, _)| id == f),
                    "{}: {f}",
                    a.id
                );
            }
        }
        let mut ids: Vec<&str> = areas.iter().map(|a| a.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), areas.len(), "area ids are unique");
    }

    #[test]
    fn manhattan_is_lenape_land_until_new_amsterdam() {
        assert_eq!(at(40.75, -73.98, 1526), Some("new-amsterdam"));
        assert_eq!(at(40.75, -73.98, 1623), Some("new-amsterdam"));
        assert_eq!(at(40.75, -73.98, 1624), None);
        assert_eq!(at(40.75, -73.98, 1776), None);
        // Before 1500 the coverage rows' own bands hold.
        assert_eq!(at(40.75, -73.98, 1400), None);
    }

    #[test]
    fn the_interior_stays_native_at_1776() {
        // Iroquoia (Onondaga), the Ohio country (Chillicothe), the Mandan villages, the
        // Cherokee towns.
        assert_eq!(at(42.95, -76.15, 1776), Some("iroquoia"));
        assert_eq!(at(39.33, -82.98, 1776), Some("ohio-valley"));
        assert_eq!(at(47.3, -101.4, 1776), Some("plains"));
        assert_eq!(at(35.5, -84.2, 1776), Some("southeast-interior"));
        // The seaboard is the settlers' by then.
        assert_eq!(at(42.36, -71.06, 1776), None);
        assert_eq!(at(39.95, -75.16, 1776), None);
        assert_eq!(at(37.2, -76.8, 1776), None);
        // And everything is by 1929.
        assert_eq!(at(47.3, -101.4, 1929), None);
    }

    #[test]
    fn the_south_keeps_its_own_until_the_conquests() {
        assert_eq!(at(-13.52, -71.97, 1526), Some("andes")); // Cusco
        assert_eq!(at(-13.52, -71.97, 1533), None);
        assert_eq!(at(20.97, -89.62, 1526), Some("yucatan")); // Mérida (T'Hó)
        assert_eq!(at(16.93, -89.89, 1690), Some("peten")); // Nojpetén
        assert_eq!(at(-23.0, -43.2, 1526), Some("brazil-southeast")); // Rio
        assert_eq!(at(-25.28, -57.63, 1526), Some("paraguay")); // Asunción
        assert_eq!(at(-3.1, -60.0, 1776), Some("amazonia")); // Manaus
        assert_eq!(at(-33.87, 151.21, 1776), Some("australia"));
        assert_eq!(at(-33.87, 151.21, 1788), None);
    }

    #[test]
    fn a_native_area_replaces_only_a_colonial_row() {
        let manhattan = latlon_to_geo(40.75, -73.98);
        let age = YearsBp::of_year(1526);
        assert_eq!(
            native_family(manhattan, age, "european-timber"),
            Some("eastern-woodlands")
        );
        assert_eq!(native_family(manhattan, age, "northern-arctic"), None);
        assert_eq!(
            native_family(manhattan, YearsBp::of_year(1700), "european-timber"),
            None
        );
    }

    /// What a village and a camp build with and how they're laid out, through the coverage
    /// table's and the style rules' own lookups.
    #[test]
    fn the_settlements_build_as_their_people_did_until_contact() {
        use super::super::Tier;
        use super::super::coverage::family_at;
        use super::super::styles::style_at;
        let built = |lat: f64, lon: f64, year: i32, tier: Tier| {
            let (geo, age) = (latlon_to_geo(lat, lon), YearsBp::of_year(year));
            let style = style_at(geo, age, tier);
            (family_at(geo, age, tier, style), style)
        };
        // Manhattan: Lenape longhouses in 1526, the settlers' timber frame by 1776.
        assert_eq!(
            built(40.78, -73.97, 1526, Tier::Village),
            ("eastern-woodlands", Style::Longhouses)
        );
        assert_ne!(
            built(40.78, -73.97, 1776, Tier::Village).0,
            "eastern-woodlands"
        );
        // The Plains: earth lodges in a village, tipis in a camp, in 1776.
        assert_eq!(built(47.3, -101.4, 1776, Tier::Village).0, "plains");
        assert_eq!(built(44.0, -102.0, 1776, Tier::Camp).0, "plains");
        // Cusco in 1526 is no colonial grid; by 1776 it is.
        assert_ne!(built(-13.52, -71.97, 1526, Tier::Town).1, Style::Colonial);
        assert_eq!(built(-13.52, -71.97, 1776, Tier::Town).1, Style::Colonial);
        // Sydney's people in 1776 camp; Australia's colonial houses come after 1788.
        assert_eq!(built(-33.87, 151.21, 1776, Tier::Village).0, "camps");
        // Rio's Tupinambá: round houses round a plaza, not Mediterranean stone.
        assert_eq!(
            built(-22.9, -43.2, 1526, Tier::Village),
            ("african-round-house", Style::Ring)
        );
    }

    #[test]
    fn bad_tables_are_refused() {
        let table = |area: &str| format!("{{\"areas\": [{area}]}}");
        let ok = r#"{"id": "a", "boxes": [[0, 0, 1, 1]], "native_until": 1600, "source": "s"}"#;
        assert!(contact_from_json(&table(ok)).is_ok());
        for bad in [
            r#"{"id": "a", "boxes": [[1, 0, 0, 1]], "native_until": 1600, "source": "s"}"#,
            r#"{"id": "a", "boxes": [[0, 0, 1]], "native_until": 1600, "source": "s"}"#,
            r#"{"id": "a", "boxes": [], "native_until": 1600, "source": "s"}"#,
            r#"{"id": "a", "boxes": [[0, 0, 1, 1]], "native_until": 1400, "source": "s"}"#,
            r#"{"id": "a", "boxes": [[0, 0, 1, 1]], "native_until": 1600, "source": " "}"#,
            r#"{"id": "a", "boxes": [[0, 0, 1, 1]], "native_until": 1600, "style": "x", "source": "s"}"#,
        ] {
            assert!(contact_from_json(&table(bad)).is_err(), "{bad}");
        }
    }
}
