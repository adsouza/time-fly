//! Recorded clearings: land HYDE leaves unknown that history records as cleared (checkpoint B,
//! 2026-12-10: Rapa Nui stood under full forest at 1991 and Present, hiding Ahu Tongariki's moai).
//!
//! **Why.** The baked HYDE steps are 15′ cells (`cells_per_deg` 4), and an island smaller than
//! a cell or two has no value there: Rapa Nui and Tahiti read unknown at every step. Unknown land
//! stays natural, so the climate's forest grew over an island that has been grassland since the
//! seventeenth century.
//!
//! **The rule.** `data/landuse/recorded_clearings.json` holds, per clearing, a box (`[west,
//! south, east, north]` degrees), the years its clearing ran between (`[start, end]` CE, linear
//! from none to all) and the cropland and pasture shares it reaches. Inside the box each share is
//! at least the clearing's share times the fraction of its years passed ([`apply`]), an unknown
//! share counting as none; the built-up share is taken as none where unknown, so the clearing
//! (their sum) is known. Population stays as HYDE has it. Before the start year nothing changes.

use crate::deep_time::YearCe;
use crate::table_read::{Fault, ReadError};
use std::sync::OnceLock;

use serde::Deserialize;

use super::LandUseSample;

/// The shipped clearings' JSON.
pub const RECORDED_CLEARINGS_JSON: &str =
    include_str!("../../../../data/landuse/recorded_clearings.json");

/// One recorded clearing.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Clearing {
    pub id: String,
    pub name: String,
    /// `[west, south, east, north]` degrees.
    pub bbox: [f64; 4],
    /// `[start, end]` calendar years (CE, negative BCE): none cleared at the start, all by the end.
    pub years: [YearCe; 2],
    pub pasture: f32,
    pub cropland: f32,
    pub sources: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[allow(dead_code)]
    note: String,
    clearings: Vec<Clearing>,
}

impl Clearing {
    /// Whether `(lat, lon)` lies in the box.
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        let [w, s, e, n] = self.bbox;
        (s..=n).contains(&lat) && (w..=e).contains(&lon)
    }

    /// How much of the clearing has happened by calendar `year`, 0 to 1.
    pub fn progress(&self, year: YearCe) -> f32 {
        let [a, b] = self.years;
        if year <= a {
            0.0
        } else if year >= b {
            1.0
        } else {
            ((year - a) / (b - a)) as f32
        }
    }
}

/// Parses a clearings file, checking each clearing's box, years and shares.
pub fn parse(json: &str) -> Result<Vec<Clearing>, ReadError> {
    let file: File = serde_json::from_str(json)?;
    for c in &file.clearings {
        let [w, s, e, n] = c.bbox;
        if !(w < e && s < n && (-180.0..=180.0).contains(&w) && (-180.0..=180.0).contains(&e))
            || !((-90.0..=90.0).contains(&s) && (-90.0..=90.0).contains(&n))
        {
            return Err(Fault::rule("bad box").at(&c.id));
        }
        if c.years[0] >= c.years[1] {
            return Err(Fault::Order("the years").at(&c.id));
        }
        let shares = [c.pasture, c.cropland];
        if shares.iter().any(|s| !(0.0..=1.0).contains(s)) || c.pasture + c.cropland > 1.0 {
            return Err(Fault::rule("shares out of range").at(&c.id));
        }
        if c.sources.is_empty() {
            return Err(Fault::Missing("sources").at(&c.id));
        }
    }
    Ok(file.clearings)
}

/// The shipped clearings, parsed once. Their tests guarantee they parse.
pub fn shipped() -> &'static [Clearing] {
    static CLEARINGS: OnceLock<Vec<Clearing>> = OnceLock::new();
    CLEARINGS.get_or_init(|| {
        parse(RECORDED_CLEARINGS_JSON).expect("the shipped recorded clearings parse")
    })
}

/// Raises `s` to the recorded clearings over `(lat, lon)` at calendar `year` (module notes).
pub fn apply(s: &mut LandUseSample, clearings: &[Clearing], lat: f64, lon: f64, year: YearCe) {
    for c in clearings.iter().filter(|c| c.contains(lat, lon)) {
        let k = c.progress(year);
        if k <= 0.0 {
            continue;
        }
        let raise = |v: Option<f32>, to: f32| Some(v.unwrap_or(0.0).max(to * k));
        s.pasture = raise(s.pasture, c.pasture);
        s.cropland = raise(s.cropland, c.cropland);
        s.built = Some(s.built.unwrap_or(0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAPA_NUI: (f64, f64) = (-27.125788, -109.276965);

    #[test]
    fn the_shipped_clearings_parse() {
        assert!(!shipped().is_empty());
        let ids: std::collections::HashSet<_> = shipped().iter().map(|c| &c.id).collect();
        assert_eq!(ids.len(), shipped().len(), "ids repeat");
    }

    #[test]
    fn rapa_nui_is_open_grass_by_1991_and_wooded_before_its_settlers() {
        let (lat, lon) = RAPA_NUI;
        let at = |year| {
            let mut s = LandUseSample::default();
            apply(&mut s, shipped(), lat, lon, year);
            s
        };
        assert_eq!(
            at(YearCe(1000.0)),
            LandUseSample::default(),
            "nothing before the clearing"
        );
        let mid = at(YearCe(1526.0));
        let half = mid.pasture.unwrap();
        assert!(half > 0.3 && half < 0.9, "half cleared in 1526: {half}");
        for year in [1991.0, 2026.0] {
            let s = at(YearCe(year));
            assert!(s.pasture.unwrap() >= 0.9, "{year}: {s:?}");
            assert!(
                super::super::clearing(&s).unwrap() >= 0.9,
                "{year}: clearing known"
            );
            assert_eq!(s.density_per_km2, None, "population stays HYDE's");
        }
    }

    #[test]
    fn a_clearing_only_raises_hydes_shares() {
        let c = &shipped()[0];
        let (lat, lon) = RAPA_NUI;
        let mut s = LandUseSample {
            pasture: Some(0.99),
            cropland: Some(0.01),
            built: Some(0.0),
            ..Default::default()
        };
        apply(&mut s, std::slice::from_ref(c), lat, lon, YearCe(2000.0));
        assert_eq!(s.pasture, Some(0.99));
        assert_eq!(s.cropland, Some(0.01));
        let mut far = LandUseSample::default();
        apply(&mut far, shipped(), 48.85, 2.35, YearCe(2000.0));
        assert_eq!(far, LandUseSample::default(), "nothing outside the boxes");
    }

    #[test]
    fn bad_clearings_are_refused() {
        let bad = RECORDED_CLEARINGS_JSON.replace("1700.0", "1100.0");
        assert!(parse(&bad).is_err());
        let bad = RECORDED_CLEARINGS_JSON.replace("\"pasture\": 0.95", "\"pasture\": 1.5");
        assert!(parse(&bad).is_err());
    }
}
