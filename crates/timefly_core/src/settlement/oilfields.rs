//! Dated global onshore oilfields (`data/industry/oilfields.json`).
//!
//! Each oilfield is a dated ellipse (`built..gone`) where `timefly_settlement::oilfields` scatters
//! era-appropriate wooden cable-tool derricks, nodding pumpjacks, tank batteries, and modern steel
//! drilling rigs across open, dry, gentle, unreserved ground.

use crate::deep_time::CalendarYear;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::stadiums::seed_of;
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionSpec;
use bevy_math::DVec2;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

/// Default year an onshore field transitions from wooden derricks to steel pumpjacks.
pub const DEFAULT_WOODEN_UNTIL: CalendarYear = CalendarYear(1935);

/// One onshore oilfield entry in `data/industry/oilfields.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OilField {
    pub id: String,
    pub name: String,
    /// `[lat, lon]` of the field's centre.
    pub center: [f64; 2],
    /// `[major, minor]` ellipse semi-axes in km.
    pub semi_axes_km: [f64; 2],
    /// Rotation of the major axis clockwise from north (degrees).
    #[serde(default)]
    pub yaw_deg: f64,
    /// First year of production.
    pub built: i32,
    /// End year (exclusive), if exhausted/closed.
    #[serde(default)]
    pub gone: Option<i32>,
    /// Year before which wooden derricks dominate instead of pumpjacks.
    #[serde(default = "default_wooden_until")]
    pub wooden_until: i32,
    /// Target well-pad density (pads per km²).
    pub density: f32,
    /// Fraction of modern pads carrying a lit gas flare (`0.0..=1.0`).
    #[serde(default)]
    pub flare_share: f32,
}

fn default_wooden_until() -> i32 {
    DEFAULT_WOODEN_UNTIL.get()
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    licence: String,
    sources: Vec<String>,
    fields: Vec<OilField>,
}

/// Why an oilfields table was rejected.
#[derive(Clone, Debug, PartialEq)]
pub enum OilFieldsError {
    Malformed(String),
    Row(String, &'static str),
}

/// Parses and validates an onshore oilfields table.
pub fn parse(text: &str) -> Result<Vec<OilField>, OilFieldsError> {
    let file: File =
        serde_json::from_str(text).map_err(|e| OilFieldsError::Malformed(e.to_string()))?;
    if file.licence.trim().is_empty() || file.sources.iter().all(|s| s.trim().is_empty()) {
        return Err(OilFieldsError::Malformed("no licence or source".into()));
    }
    let mut ids = HashSet::new();
    for f in &file.fields {
        let fresh = ids.insert(f.id.as_str());
        check(f, fresh).map_err(|why| OilFieldsError::Row(f.id.clone(), why))?;
    }
    Ok(file.fields)
}

fn check(f: &OilField, fresh: bool) -> Result<(), &'static str> {
    check_identity(f, fresh)?;
    check_geometry(f)?;
    check_dates_and_rates(f)
}

fn check_identity(f: &OilField, fresh: bool) -> Result<(), &'static str> {
    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if f.id.is_empty() || !f.id.bytes().all(plain) {
        return Err("id must be lowercase letters, digits and hyphens");
    }
    if !fresh {
        return Err("duplicate id");
    }
    Ok(())
}

fn check_geometry(f: &OilField) -> Result<(), &'static str> {
    let [lat, lon] = f.center;
    if !(lat.is_finite() && lon.is_finite() && lat.abs() <= 85.0 && lon.abs() <= 180.0) {
        return Err("center out of range");
    }
    let [a, b] = f.semi_axes_km;
    if !(a.is_finite() && b.is_finite() && a >= b && b > 0.0 && a <= 250.0) {
        return Err("semi_axes_km must satisfy 0 < minor <= major <= 250");
    }
    Ok(())
}

fn check_dates_and_rates(f: &OilField) -> Result<(), &'static str> {
    if !(1850..=CalendarYear::PRESENT.get()).contains(&f.built) {
        return Err("built year out of range");
    }
    if let Some(gone) = f.gone
        && (gone <= f.built || gone > CalendarYear::PRESENT.get() + 1)
    {
        return Err("gone year must follow built");
    }
    if !(f.density.is_finite() && f.density > 0.0 && f.density <= 20.0) {
        return Err("density out of range");
    }
    if !(0.0..=1.0).contains(&f.flare_share) {
        return Err("flare_share must be in 0..=1");
    }
    Ok(())
}

/// An active onshore oilfield projected into a region's local metre frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegionOilField {
    pub centre: DVec2,
    /// Unit vector along the major axis in region-local `(x, z)`.
    pub axis: DVec2,
    pub semi_axes_m: DVec2,
    pub built: CalendarYear,
    pub gone: Option<CalendarYear>,
    pub wooden_until: i32,
    pub density_per_km2: f32,
    pub flare_share: f32,
    pub seed: u32,
}

impl RegionOilField {
    /// Whether region-local point `p` lies inside the field's ellipse.
    pub fn contains(&self, p: DVec2) -> bool {
        let d = p - self.centre;
        let u = d.dot(self.axis) / self.semi_axes_m.x;
        let v = d.dot(self.axis.perp()) / self.semi_axes_m.y;
        u * u + v * v <= 1.0
    }

    /// Whether the ellipse's bounding circle can overlap the axis-aligned box `[lo, hi]`.
    pub fn may_overlap(&self, lo: DVec2, hi: DVec2) -> bool {
        let near = self.centre.clamp(lo, hi);
        near.distance_squared(self.centre) <= self.semi_axes_m.x * self.semi_axes_m.x
    }
}

/// The shipped oilfields JSON text.
pub fn shipped_text() -> &'static str {
    crate::packed::packed_text!("industry/oilfields.json")
}

static SHIPPED: LazyLock<Vec<OilField>> =
    LazyLock::new(|| parse(shipped_text()).expect("the shipped oilfields table validates"));

/// The shipped global onshore oilfields.
pub fn shipped() -> &'static [OilField] {
    &SHIPPED
}

/// Projects the oilfields active at `spec.snapshot` that may overlap `spec`'s region.
pub fn region_oilfields(spec: &RegionSpec) -> Vec<RegionOilField> {
    let year = spec.snapshot.year().get();
    let basis = spec.frame().basis();
    let half_region = REGION_SIZE_M * 0.5;
    let local = |lat: f64, lon: f64| {
        basis
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .map(|(x, z)| DVec2::new(x, z))
    };
    let mut out = Vec::new();
    for f in shipped() {
        if year < f.built || f.gone.is_some_and(|g| year >= g) {
            continue;
        }
        let [lat, lon] = f.center;
        let Some(centre) = local(lat, lon) else {
            continue;
        };
        let semi_axes_m = DVec2::from_array(f.semi_axes_km) * 1000.0;
        if centre.abs().max_element() > half_region + semi_axes_m.x {
            continue;
        }
        let Some(north) = local(lat + 100.0 / 111_195.0, lon).map(|p| (p - centre).normalize())
        else {
            continue;
        };
        let (sin, cos) = f.yaw_deg.to_radians().sin_cos();
        let east = DVec2::new(-north.y, north.x);
        out.push(RegionOilField {
            centre,
            axis: (north * cos + east * sin).normalize(),
            semi_axes_m,
            built: CalendarYear(f.built),
            gone: f.gone.map(CalendarYear),
            wooden_until: f.wooden_until,
            density_per_km2: f.density,
            flare_share: f.flare_share,
            seed: seed_of(&f.id),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::grid::RegionSpec;

    #[test]
    fn shipped_oilfields_validate_and_project_by_date() {
        let fields = shipped();
        assert!(fields.len() >= 45);
        let dir = geo_to_render(latlon_to_geo(31.95, -102.08));
        let permian_1920 = RegionSpec::new(dir, CalendarYear(1920).age(), 0);
        assert!(region_oilfields(&permian_1920).is_empty());
        let permian_1960 = RegionSpec::new(dir, CalendarYear(1960).age(), 0);
        let active = region_oilfields(&permian_1960);
        assert!(!active.is_empty());
        assert!(active[0].contains(active[0].centre));
    }

    #[test]
    fn ellipse_contains_respects_rotation() {
        let f = RegionOilField {
            centre: DVec2::ZERO,
            axis: DVec2::X,
            semi_axes_m: DVec2::new(1000.0, 200.0),
            built: CalendarYear(1950),
            gone: None,
            wooden_until: 1935,
            density_per_km2: 1.0,
            flare_share: 0.1,
            seed: 1,
        };
        assert!(f.contains(DVec2::new(900.0, 0.0)));
        assert!(!f.contains(DVec2::new(0.0, 300.0)));
    }

    #[test]
    fn parse_rejects_invalid_oilfield_rows() {
        let base = |id: &str,
                    center: [f64; 2],
                    axes: [f64; 2],
                    built: i32,
                    gone: Option<i32>,
                    density: f32,
                    flare: f32| {
            OilField {
                id: id.into(),
                name: "Test".into(),
                center,
                semi_axes_km: axes,
                yaw_deg: 0.0,
                built,
                gone,
                wooden_until: 1935,
                density,
                flare_share: flare,
            }
        };
        let valid = base(
            "test-1",
            [30.0, -100.0],
            [10.0, 5.0],
            1950,
            Some(2000),
            1.0,
            0.2,
        );
        assert!(check(&valid, true).is_ok());
        assert_eq!(
            check(
                &base("Bad_Id", [0.0, 0.0], [1.0, 1.0], 1950, None, 1.0, 0.0),
                true
            ),
            Err("id must be lowercase letters, digits and hyphens")
        );
        assert_eq!(check(&valid, false), Err("duplicate id"));
        assert_eq!(
            check(
                &base("ok", [90.0, 0.0], [1.0, 1.0], 1950, None, 1.0, 0.0),
                true
            ),
            Err("center out of range")
        );
        assert_eq!(
            check(
                &base("ok", [0.0, 0.0], [2.0, 3.0], 1950, None, 1.0, 0.0),
                true
            ),
            Err("semi_axes_km must satisfy 0 < minor <= major <= 250")
        );
        assert_eq!(
            check(
                &base("ok", [0.0, 0.0], [1.0, 1.0], 1800, None, 1.0, 0.0),
                true
            ),
            Err("built year out of range")
        );
        assert_eq!(
            check(
                &base("ok", [0.0, 0.0], [1.0, 1.0], 1950, Some(1950), 1.0, 0.0),
                true
            ),
            Err("gone year must follow built")
        );
        assert_eq!(
            check(
                &base("ok", [0.0, 0.0], [1.0, 1.0], 1950, None, 0.0, 0.0),
                true
            ),
            Err("density out of range")
        );
        assert_eq!(
            check(
                &base("ok", [0.0, 0.0], [1.0, 1.0], 1950, None, 1.0, 1.5),
                true
            ),
            Err("flare_share must be in 0..=1")
        );
        let no_meta = r#"{"version":1,"licence":" ","sources":[],"fields":[]}"#;
        assert!(matches!(parse(no_meta), Err(OilFieldsError::Malformed(_))));
    }
}
