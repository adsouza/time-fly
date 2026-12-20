//! Historical lakes drained before the present day (`data/hydrology/historical_lakes.json`),
//! beginning with the five-lake Basin of Mexico system (Texcoco, Xochimilco, Chalco, Xaltocan
//! and Zumpango) and its staged colonial and modern drainage (*Desagüe*).
//!
//! Present-day Natural Earth (`lake_map.bin`) holds no water in the Basin of Mexico. Inside a
//! recent era (`hydro.data_lakes`), each active historical lake supplies its surface elevation
//! and signed shore distance to both region generation and the globe's lake texture.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::deep_time::CalendarYear;

/// Compiled-in historical lake polygons.
pub const HISTORICAL_LAKES_JSON: &str =
    include_str!("../../../../data/hydrology/historical_lakes.json");

/// Synthetic lake tap identifier used when a texel is filled by a historical lake polygon
/// rather than a lattice lake in `EraHydrology::lakes`.
pub const HISTORICAL_LAKE_ID: u16 = u16::MAX;

/// Distance (m) outside a historical lake's outer rim over which low ground feathers smoothly
/// onto the surrounding basin floor.
pub const SHORE_BLEND_M: f64 = 200.0;

const METRES_PER_DEG: f64 = 111_195.0;

/// One historical lake stage.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HistoricalLake {
    pub id: String,
    pub name: String,
    pub source: String,
    pub level_m: f32,
    /// Inclusive start year (CE); `None` means present from the last glacial maximum.
    pub from_ce: Option<i32>,
    /// Exclusive end year (CE): water for `year < until_ce`, dry land from `until_ce` on.
    pub until_ce: i32,
    /// Outer shoreline polygon, `[lat, lon]` degrees, non-closed.
    pub ring: Vec<[f64; 2]>,
    /// Dry islands inside `ring`, `[lat, lon]` degrees, non-closed.
    #[serde(default)]
    pub holes: Vec<Vec<[f64; 2]>>,
    /// `[west, south, east, north]` degrees, expanded by `SHORE_BLEND_M`.
    #[serde(skip)]
    bbox: [f64; 4],
}

/// A historical lake query result at `(lat, lon, year)`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Sample {
    /// Surface water elevation (m above sea level).
    pub level_m: f32,
    /// Signed distance (m) to the nearest shoreline: negative inside water, positive on land
    /// (either on an island hole or within [`SHORE_BLEND_M`] outside the outer shore).
    pub shore_m: f64,
    /// True when the point lies inside an island hole rather than on the outer shore bank.
    pub on_island: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[allow(dead_code)]
    comment: String,
    lakes: Vec<HistoricalLake>,
}

fn poly_dist(ring: &[[f64; 2]], lat: f64, lon: f64, cos_lat: f64) -> (bool, f64) {
    let k = cos_lat * METRES_PER_DEG;
    let at = |[a, b]: [f64; 2]| ((b - lon) * k, (a - lat) * METRES_PER_DEG);
    let mut inside = false;
    let mut nearest = f64::INFINITY;
    let n = ring.len();
    for i in 0..n {
        let (x0, y0) = at(ring[i]);
        let (x1, y1) = at(ring[(i + 1) % n]);
        if (y0 > 0.0) != (y1 > 0.0) && x0 + (0.0 - y0) * (x1 - x0) / (y1 - y0) > 0.0 {
            inside = !inside;
        }
        let (dx, dy) = (x1 - x0, y1 - y0);
        let t = (-(x0 * dx + y0 * dy) / (dx * dx + dy * dy).max(f64::EPSILON)).clamp(0.0, 1.0);
        nearest = nearest.min((x0 + dx * t).hypot(y0 + dy * t));
    }
    (inside, nearest)
}

impl HistoricalLake {
    fn active_in(&self, year: CalendarYear) -> bool {
        let y = year.get();
        self.from_ce.is_none_or(|f| y >= f) && y < self.until_ce
    }

    fn eval(&self, lat: f64, lon: f64) -> Option<Sample> {
        let [w, s, e, n] = self.bbox;
        if !((w..=e).contains(&lon) && (s..=n).contains(&lat)) {
            return None;
        }
        let cos_lat = lat.to_radians().cos().max(1e-4);
        let (in_outer, d_outer) = poly_dist(&self.ring, lat, lon, cos_lat);
        if !in_outer {
            return (d_outer <= SHORE_BLEND_M).then_some(Sample {
                level_m: self.level_m,
                shore_m: d_outer,
                on_island: false,
            });
        }
        let mut shore_dist = d_outer;
        for hole in &self.holes {
            let (in_hole, d_hole) = poly_dist(hole, lat, lon, cos_lat);
            if in_hole {
                return Some(Sample {
                    level_m: self.level_m,
                    shore_m: d_hole,
                    on_island: true,
                });
            }
            shore_dist = shore_dist.min(d_hole);
        }
        Some(Sample {
            level_m: self.level_m,
            shore_m: -shore_dist,
            on_island: false,
        })
    }

    fn check(&mut self) -> Result<(), String> {
        if self.ring.len() < 3
            || self.holes.iter().any(|h| h.len() < 3)
            || self.id.trim().is_empty()
            || self.name.trim().is_empty()
            || self.source.trim().is_empty()
        {
            return Err(format!(
                "{}: needs id, name, source and rings with at least three points",
                self.id
            ));
        }
        if !self.level_m.is_finite() {
            return Err(format!("{}: non-finite level_m", self.id));
        }
        if self.from_ce.is_some_and(|f| f >= self.until_ce) {
            return Err(format!("{}: from_ce must be before until_ce", self.id));
        }
        if let Some(p) = std::iter::once(&self.ring)
            .chain(&self.holes)
            .flatten()
            .find(|[lat, lon]| !(-90.0..=90.0).contains(lat) || !(-180.0..=180.0).contains(lon))
        {
            return Err(format!("{}: {p:?} is no [lat, lon]", self.id));
        }
        let lats = self.ring.iter().map(|p| p[0]);
        let lons = self.ring.iter().map(|p| p[1]);
        let s = lats.clone().fold(f64::INFINITY, f64::min);
        let n = lats.fold(f64::NEG_INFINITY, f64::max);
        let w = lons.clone().fold(f64::INFINITY, f64::min);
        let e = lons.fold(f64::NEG_INFINITY, f64::max);
        let mid_lat = (s + n) * 0.5;
        let pad_lat = SHORE_BLEND_M / METRES_PER_DEG;
        let pad_lon = pad_lat / mid_lat.to_radians().cos().max(1e-4);
        self.bbox = [w - pad_lon, s - pad_lat, e + pad_lon, n + pad_lat];
        Ok(())
    }
}

/// Parses and validates a historical lakes JSON table.
pub fn parse(json: &str) -> Result<Vec<HistoricalLake>, String> {
    let mut table: Table = serde_json::from_str(json).map_err(|e| e.to_string())?;
    for lake in &mut table.lakes {
        lake.check()?;
    }
    let mut ids: Vec<&str> = table.lakes.iter().map(|l| l.id.as_str()).collect();
    ids.sort_unstable();
    if let Some(w) = ids.windows(2).find(|w| w[0] == w[1]) {
        return Err(format!("{}: listed twice", w[0]));
    }
    Ok(table.lakes)
}

/// The shipped historical lakes, parsed once.
pub fn shipped() -> &'static [HistoricalLake] {
    static LAKES: OnceLock<Vec<HistoricalLake>> = OnceLock::new();
    LAKES.get_or_init(|| parse(HISTORICAL_LAKES_JSON).expect("shipped historical lakes parse"))
}

fn joint_bounds() -> [f64; 4] {
    static BOUNDS: OnceLock<[f64; 4]> = OnceLock::new();
    *BOUNDS.get_or_init(|| {
        shipped().iter().map(|l| l.bbox).fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            },
        )
    })
}

/// Samples the active historical lake at `(lat, lon)` in `year`.
/// Water samples (`shore_m < 0.0`) beat nearby bank samples; among water samples, the highest
/// surface elevation wins.
pub fn sample(lat: f64, lon: f64, year: CalendarYear) -> Option<Sample> {
    let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
    let [w, s, e, n] = joint_bounds();
    if !((w..=e).contains(&lon) && (s..=n).contains(&lat)) {
        return None;
    }
    let mut best_water: Option<Sample> = None;
    let mut best_land: Option<Sample> = None;
    for lake in shipped().iter().filter(|l| l.active_in(year)) {
        let Some(hit) = lake.eval(lat, lon) else {
            continue;
        };
        if hit.shore_m < 0.0 {
            if best_water.is_none_or(|b| hit.level_m > b.level_m) {
                best_water = Some(hit);
            }
        } else if best_land.is_none_or(|b| hit.shore_m < b.shore_m) {
            best_land = Some(hit);
        }
    }
    best_water.or(best_land)
}

/// The water surface level (m) at `(lat, lon)` in `year` if inside a historical lake's water.
pub fn level_at(lat: f64, lon: f64, year: CalendarYear) -> Option<f32> {
    sample(lat, lon, year)
        .filter(|s| s.shore_m < 0.0)
        .map(|s| s.level_m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_historical_lakes_parse_and_validate() {
        let lakes = shipped();
        assert!(lakes.len() >= 11);
        assert!(lakes.iter().any(|l| l.id == "texcoco-pre-1650"));
    }

    #[test]
    fn lake_texcoco_drains_across_stages() {
        let open_texcoco = (19.47, -99.00);
        for yr in [-2000, 26, 250, 1026, 1526, 1776, 1857, 1929] {
            assert!(
                level_at(open_texcoco.0, open_texcoco.1, CalendarYear(yr)).is_some(),
                "expected open Lake Texcoco to hold water in {yr}"
            );
        }
        for yr in [1950, 1991, 2026] {
            assert!(
                level_at(open_texcoco.0, open_texcoco.1, CalendarYear(yr)).is_none(),
                "expected Lake Texcoco to be drained in {yr}"
            );
        }

        // West of the island/colonial expansion: water in 1526, dry by 1776.
        let west_channel = (19.433, -99.115);
        assert!(level_at(west_channel.0, west_channel.1, CalendarYear(1526)).is_some());
        assert!(level_at(west_channel.0, west_channel.1, CalendarYear(1776)).is_none());
    }

    #[test]
    fn tenochtitlan_and_basin_towns_stay_dry() {
        let dry_1526 = [
            ("Tenochtitlan/Zócalo", 19.433, -99.133),
            ("Tlatelolco", 19.455, -99.140),
            ("Templo Mayor", 19.435, -99.1314),
            ("Texcoco", 19.5044, -98.8914),
            ("Tenayuca", 19.5322, -99.1685),
            ("Coyoacán", 19.3493, -99.1636),
            ("Chapultepec", 19.4204, -99.1819),
            ("Tepeyac", 19.4858, -99.1118),
            ("Xochimilco", 19.2636, -99.1047),
            ("Chalco", 19.2619, -98.8978),
            ("Tláhuac", 19.2705, -99.0033),
            ("Xaltocan", 19.713, -99.051),
        ];
        for (name, lat, lon) in dry_1526 {
            assert!(
                level_at(lat, lon, CalendarYear(1526)).is_none(),
                "{name} must stay dry in 1526"
            );
        }
        // Tenochtitlan island explicitly reports on_island = true.
        let zocalo = sample(19.433, -99.133, CalendarYear(1526)).unwrap();
        assert!(zocalo.on_island && zocalo.shore_m > 0.0);

        // Balbuena airfield sits dry in 1929.
        assert!(level_at(19.424, -99.092, CalendarYear(1929)).is_none());
    }
}
