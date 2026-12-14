//! The pastoral frontier: pasture HYDE spreads over a whole colony before its settlers' flocks
//! reached it (the 1857 stop's renders, 2026-12-14: faint grazing round Alice Springs, fifteen
//! years before the Overland Telegraph).
//!
//! **Why.** HYDE allocates a country's grazing over its cells, so the 1850 and 1900 steps put
//! thin pasture across the Australian interior. Between them the stop reads a blend, and the
//! interior shows grazing while its own people still held it.
//!
//! **The rule.** The contact table (`data/culture/contact.json`) marks with `"herds": false` the
//! areas whose own people kept no grazing herds (Australia and New Zealand). The first such area
//! holding a place decides it: before its `native_until` year the place reads no pasture, a
//! known share becoming none and an unknown one staying unknown ([`apply`]). Cropland, built-up
//! land and population stay as HYDE has them. The table belongs to the settlements; this module
//! reads its data file, not its code.

use std::sync::OnceLock;

use serde::Deserialize;

use super::LandUseSample;

/// The contact table's JSON, read for its frontiers.
pub const CONTACT_JSON: &str = include_str!("../../../../data/culture/contact.json");

/// An area its settlers' herds had not yet reached.
#[derive(Clone, Debug, PartialEq)]
pub struct Frontier {
    pub id: String,
    /// `[south, west, north, east]` degrees, as the contact table has them.
    pub boxes: Vec<[f64; 4]>,
    /// The first calendar year its land can carry the settlers' pasture.
    pub until: f64,
}

#[derive(Deserialize)]
struct Area {
    id: String,
    boxes: Vec<[f64; 4]>,
    native_until: i32,
    herds: Option<bool>,
}

#[derive(Deserialize)]
struct File {
    areas: Vec<Area>,
}

impl Frontier {
    /// Whether `(lat, lon)` lies in one of its boxes.
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        self.boxes
            .iter()
            .any(|b| lat >= b[0] && lat < b[2] && lon >= b[1] && lon < b[3])
    }
}

/// The frontiers in `json` (the contact table's form), in table order.
pub fn parse(json: &str) -> Result<Vec<Frontier>, String> {
    let file: File = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(file
        .areas
        .into_iter()
        .filter(|a| a.herds == Some(false))
        .map(|a| Frontier {
            id: a.id,
            boxes: a.boxes,
            until: f64::from(a.native_until),
        })
        .collect())
}

/// The shipped frontiers, parsed once.
pub fn shipped() -> &'static [Frontier] {
    static FRONTIERS: OnceLock<Vec<Frontier>> = OnceLock::new();
    FRONTIERS.get_or_init(|| parse(CONTACT_JSON).expect("the shipped contact table parses"))
}

/// Whether the first frontier holding `(lat, lon)` still keeps the settlers' pasture out in
/// calendar `year`.
pub fn withheld(frontiers: &[Frontier], lat: f64, lon: f64, year: f64) -> bool {
    frontiers
        .iter()
        .find(|f| f.contains(lat, lon))
        .is_some_and(|f| year < f.until)
}

/// Clears `s`'s known pasture where the frontier holds (module notes).
pub fn apply(s: &mut LandUseSample, frontiers: &[Frontier], lat: f64, lon: f64, year: f64) {
    if s.pasture.is_some() && withheld(frontiers, lat, lon, year) {
        s.pasture = Some(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(lat: f64, lon: f64, year: f64) -> bool {
        withheld(shipped(), lat, lon, year)
    }

    #[test]
    fn the_shipped_frontiers_are_australia_and_new_zealand() {
        let ids: Vec<_> = shipped().iter().map(|f| f.id.as_str()).collect();
        assert!(
            ids.contains(&"australia") && ids.contains(&"south-island"),
            "{ids:?}"
        );
        assert!(
            !ids.contains(&"andes") && !ids.contains(&"plains"),
            "{ids:?}"
        );
    }

    #[test]
    fn the_interior_carries_no_pasture_until_the_settlers_reach_it() {
        // Alice Springs, Melbourne, Bathurst and the Waikato at the 1857 stop.
        assert!(held(-23.70, 133.88, 1857.0));
        assert!(!held(-37.81, 144.96, 1857.0));
        assert!(!held(-33.42, 149.58, 1857.0));
        assert!(held(-37.79, 175.28, 1857.0));
        // The interior by 1929; Canterbury's runs from 1840; the Andes' llamas always.
        assert!(!held(-23.70, 133.88, 1929.0));
        assert!(!held(-43.53, 172.64, 1857.0));
        assert!(!held(-13.53, -71.97, 1500.0));
    }

    #[test]
    fn only_known_pasture_is_cleared() {
        let mut s = LandUseSample {
            pasture: Some(0.07),
            cropland: Some(0.01),
            ..LandUseSample::default()
        };
        apply(&mut s, shipped(), -23.70, 133.88, 1857.0);
        assert_eq!((s.pasture, s.cropland), (Some(0.0), Some(0.01)));
        let mut unknown = LandUseSample::default();
        apply(&mut unknown, shipped(), -23.70, 133.88, 1857.0);
        assert_eq!(unknown.pasture, None);
        let mut later = LandUseSample {
            pasture: Some(0.3),
            ..LandUseSample::default()
        };
        apply(&mut later, shipped(), -23.70, 133.88, 1900.0);
        assert_eq!(later.pasture, Some(0.3));
    }
}
