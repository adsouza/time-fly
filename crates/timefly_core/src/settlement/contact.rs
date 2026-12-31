//! Local settlement traditions and contact dates in the Americas, Australia and New Zealand.
//!
//! A site's style cell selects the first matching area whose tradition has started.
//! Its family and layout apply until the local transition year. Keeping the first
//! match after that year lets a colonial foundation take precedence over the wider
//! Indigenous settlement area. Earlier start years distinguish precontact traditions.

use std::sync::OnceLock;

use crate::deep_time::{CalendarYear, YearCe, YearsBp};
use crate::geo::GeoDir;

use super::Style;
use super::styles::{STYLE_CELL_DEG, style_cell};

/// The rows a native area's family replaces: the settlers' timber frame and stone.
pub const COLONIAL_FAMILIES: [&str; 2] = ["european-timber", "mediterranean-stone"];

/// Default start year for an area that only overrides the postcontact band.
pub const FROM_YEAR: CalendarYear = CalendarYear(1500);

/// One area of the table.
#[derive(Clone, Debug, PartialEq)]
pub struct ContactArea {
    pub id: String,
    pub name: String,
    /// `[south, west, north, east]` in degrees.
    pub boxes: Vec<[f64; 4]>,
    /// The first year (CE) its settlements are the settlers'.
    pub native_until: CalendarYear,
    /// First year this settlement tradition is represented.
    pub native_from: CalendarYear,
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
        let year = age.date();
        year >= self.native_from && year < self.native_until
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
            .filter(|&y| y > i64::from(FROM_YEAR.get()) && y < 2026)
            .ok_or_else(|| refuse("native_until"))? as i32;
        let native_from = match a.get("native_from") {
            Some(v) => v
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .filter(|&n| (1..native_until).contains(&n))
                .ok_or_else(|| refuse("native_from"))?,
            None => FROM_YEAR.get(),
        };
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
            native_until: CalendarYear(native_until),
            native_from: CalendarYear(native_from),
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
/// `age`. An area's optional earlier start extends its tradition into precontact times.
pub fn native_area(geo: GeoDir, age: YearsBp) -> Option<&'static ContactArea> {
    let year = age.date();
    if year < YearCe(1.0) {
        return None;
    }
    let cell = style_cell(geo);
    let (lat, lon) = (
        (f64::from(cell.0) + 0.5) * STYLE_CELL_DEG,
        (f64::from(cell.1) + 0.5) * STYLE_CELL_DEG,
    );
    shipped()
        .iter()
        .find(|a| year >= a.native_from && a.holds(lat, lon))
        .filter(|a| a.native_at(age))
}

/// The family a site at `geo` and `age` builds with in place of the coverage row `row`, if its
/// area supplies a local alternative to that regional or colonial family.
pub fn native_family(geo: GeoDir, age: YearsBp, row: &str) -> Option<&'static str> {
    let area = native_area(geo, age)?;
    let regional = matches!(
        row,
        "north-american" | "american-adobe-stone" | "tropical-lowlands" | "lowland-longhouse"
    );
    (regional || COLONIAL_FAMILIES.contains(&row))
        .then_some(area.family.as_deref())
        .flatten()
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
        assert_eq!(at(40.75, -73.98, 1400), Some("new-amsterdam"));
        assert_eq!(at(40.75, -73.98, 999), None);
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
        assert_eq!(at(-3.1, -60.0, 1776), Some("middle-amazon")); // Manaus
        assert_eq!(at(-33.87, 151.21, 1776), Some("nsw-coast"));
        assert_eq!(at(-33.87, 151.21, 1788), None);
    }

    /// At 1857 the colonies hold their founding districts and the gold towns, while the
    /// frontier beyond them, the Amazon's interior and the far West stay their peoples'.
    #[test]
    fn the_1857_frontier_lies_between_the_colonies_and_the_interior() {
        let settled = [
            (-37.81, 144.96), // Melbourne
            (-34.93, 138.6),  // Adelaide
            (-31.95, 115.86), // Perth
            (-27.47, 153.03), // Brisbane
            (-42.88, 147.33), // Hobart
            (-36.85, 174.76), // Auckland
            (-41.29, 174.78), // Wellington
            (-43.53, 172.64), // Christchurch
            (-1.46, -48.5),   // Belém
            (-3.1, -60.02),   // Manaus
            (-15.6, -56.1),   // Cuiabá
            (40.76, -111.89), // Salt Lake City
            (38.58, -121.49), // Sacramento
            (47.6, -122.33),  // Seattle
            (49.9, -97.14),   // the Red River Settlement
        ];
        for (lat, lon) in settled {
            assert_eq!(at(lat, lon, 1857), None, "{lat}, {lon}");
        }
        let native = [
            ((-23.7, 133.88), "australia"),  // Alice Springs
            ((-12.46, 130.84), "australia"), // Darwin
            ((-19.26, 146.82), "australia"), // Townsville
            ((-37.8, 175.3), "waikato-bay-of-plenty"),
            ((-38.9, 175.2), "king-country"),
            ((-11.0, -53.0), "amazonia"),           // the upper Xingu
            ((39.53, -119.81), "nevada-interior"),  // Truckee Meadows (Reno)
            ((33.45, -112.07), "arizona-utah"),     // the Salt River (Phoenix)
            ((43.6, -116.2), "columbia-plateau"),   // Boise
            ((51.05, -114.07), "british-columbia"), // the Bow at Calgary
            ((53.55, -113.49), "western-prairies"), // Fort Edmonton
            ((64.84, -147.72), "far-north"),        // Fairbanks
            ((54.0, -132.14), "haida-gwaii"),       // Masset
            ((49.28, -123.12), "fraser-salish"),    // Vancouver
        ];
        for ((lat, lon), id) in native {
            assert_eq!(at(lat, lon, 1857), Some(id), "{lat}, {lon}");
            assert_eq!(at(lat, lon, 1929), None, "{lat}, {lon} at 1929");
        }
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
            ("lowland-longhouse", Style::Ring)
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
