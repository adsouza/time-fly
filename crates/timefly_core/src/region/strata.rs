//! Rock-layer zones: the canyons whose walls step down in cliffs and ledges of layered rock
//! (`data/terrain/strata.json`), laid into a region's inner field in eras drawn from today's
//! terrain. The drawn rule is [`crate::terrain::strata`]'s; this module reads the table and
//! places each zone in the region frame with its datum.
//!
//! **The datum.** A wall's layers are counted down from the rim plateau the canyon is cut into
//! (the Kaibab Limestone caps the Grand Canyon's rims on both sides, 400 m apart in height).
//! The region measures it from its own drawn ground: on a lattice [`DATUM_CELL_M`] apart, the
//! 95th percentile of the inner field's heights within [`DATUM_WINDOW_M`] (every second texel),
//! read bilinearly. Against GLO-30 that puts the Grand Canyon's at 2,184 m at Yavapai Point
//! (rim 2,130 m), 2,572 m at Bright Angel Point (2,510 m) and 2,076 m at Hermits Rest (2,030 m).

use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::BLEND_APRON_TEXELS;
use crate::region::fine_relief::FINE_RELIEF_MAX_YEARS;
use crate::region::grid::{Field, RegionGrid, RegionSpec};
use crate::table_read::{Fault, ReadError};
use serde::Deserialize;
use std::sync::OnceLock;

/// The shipped table.
pub const STRATA_JSON: &str = include_str!("../../../../data/terrain/strata.json");
/// The datum lattice's spacing (m).
pub const DATUM_CELL_M: f64 = 4_000.0;
/// The square (m) round each datum node whose heights it ranks.
pub const DATUM_WINDOW_M: f64 = 12_000.0;
/// The percentile of those heights the datum takes.
pub const DATUM_PERCENTILE: f64 = 0.95;

/// One unit of a stack: a cliff of hard rock over a slope of soft rock.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrataUnit {
    #[allow(dead_code)]
    #[serde(default)]
    rock: String,
    pub thickness_m: f32,
    /// The cliff's share of the unit's height.
    pub cliff: f32,
    /// The cliff's share of the unit's run across the wall.
    pub run: f32,
    pub cliff_rgb: [f32; 3],
    pub slope_rgb: [f32; 3],
}

/// One zone of the table.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrataTable {
    pub id: String,
    /// `[west, south, east, north]` (degrees).
    #[serde(rename = "box")]
    pub bounds: [f64; 4],
    pub feather_m: f32,
    pub warp_m: f32,
    /// Repeat the units down to this depth (a whole number of repeats); once when absent.
    #[serde(default)]
    pub repeat_to_m: Option<f32>,
    pub basement: [f32; 3],
    pub units: Vec<StrataUnit>,
}

impl StrataUnit {
    pub fn new(
        thickness_m: f32,
        cliff: f32,
        run: f32,
        cliff_rgb: [f32; 3],
        slope_rgb: [f32; 3],
    ) -> StrataUnit {
        StrataUnit {
            rock: String::new(),
            thickness_m,
            cliff,
            run,
            cliff_rgb,
            slope_rgb,
        }
    }
}

impl StrataTable {
    fn period_m(&self) -> f32 {
        self.units.iter().map(|u| u.thickness_m).sum()
    }

    fn check(&self) -> Result<(), Fault> {
        let bad = |what: &'static str| Err(Fault::rule(what));
        let [w, s, e, n] = self.bounds;
        if !(w < e && s < n && (-180.0..=180.0).contains(&w) && (-180.0..=180.0).contains(&e))
            || !(-90.0..=90.0).contains(&s)
            || !(-90.0..=90.0).contains(&n)
        {
            return bad("box is not [west, south, east, north] in degrees");
        }
        if self.units.is_empty() {
            return bad("no units");
        }
        if self.feather_m.is_nan()
            || self.feather_m <= 0.0
            || self.warp_m.is_nan()
            || self.warp_m < 0.0
        {
            return bad("feather_m must be positive and warp_m not negative");
        }
        for u in &self.units {
            if u.thickness_m.is_nan()
                || u.thickness_m <= 0.0
                || !(u.run > 0.0 && u.run < u.cliff && u.cliff < 1.0)
            {
                return bad("a unit needs thickness_m > 0 and 0 < run < cliff < 1");
            }
            if u.cliff_rgb
                .iter()
                .chain(&u.slope_rgb)
                .any(|c| !(0.0..=1.0).contains(c))
            {
                return bad("colours are linear RGB in [0, 1]");
            }
        }
        if let Some(depth) = self.repeat_to_m {
            let n = depth / self.period_m();
            if !(n >= 1.0 && (n - n.round()).abs() < 1e-4) {
                return bad("repeat_to_m must be a whole number of the units' thickness");
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[allow(dead_code)]
    comment: String,
    zones: Vec<StrataTable>,
}

/// Parses `{ "comment", "zones": [...] }` and checks every zone.
pub fn parse(json: &str) -> Result<Vec<StrataTable>, ReadError> {
    let t: Table = serde_json::from_str(json)?;
    for z in &t.zones {
        z.check()
            .map_err(|f| f.at(format_args!("strata zone {}", z.id)))?;
    }
    Ok(t.zones)
}

/// The shipped zones, parsed once. Their tests guarantee they parse.
pub fn shipped() -> &'static [StrataTable] {
    static ZONES: OnceLock<Vec<StrataTable>> = OnceLock::new();
    ZONES.get_or_init(|| parse(STRATA_JSON).expect("the shipped strata parse"))
}

/// A zone in a region: its rectangle in the region frame, its stack and its datum lattice.
#[derive(Clone, Debug, PartialEq)]
pub struct StrataZone {
    pub id: String,
    /// `[x0, z0, x1, z1]` (region-local m), inside the inner field's blend.
    pub rect_m: [f32; 4],
    pub feather_m: f32,
    pub warp_m: f32,
    /// The stack's bottom (m below the datum) and one pass of its units.
    pub depth_m: f32,
    pub period_m: f32,
    pub basement_rgb: [f32; 3],
    pub units: Vec<StrataUnit>,
    /// The datum lattice's first node (region-local m), spacing, columns and rows (at least 2
    /// each), and its heights (m), row-major from `origin_m`.
    pub datum_origin_m: [f32; 2],
    pub datum_cell_m: f32,
    pub datum_cols: u32,
    pub datum_rows: u32,
    pub datum_m: Vec<f32>,
}

impl StrataZone {
    /// The datum (m) at local `(x, z)`: the lattice read bilinearly with the coordinate clamped,
    /// as the fields are (`c0 = min(floor(u), n − 2)`). Mirrored by `strata_datum` in
    /// `terrain_cdlod.wesl`.
    pub fn datum_at(&self, x: f32, z: f32) -> f32 {
        let (lc, lr) = ((self.datum_cols - 1) as f32, (self.datum_rows - 1) as f32);
        let u = ((x - self.datum_origin_m[0]) / self.datum_cell_m).clamp(0.0, lc);
        let v = ((z - self.datum_origin_m[1]) / self.datum_cell_m).clamp(0.0, lr);
        let (c0, r0) = (u.floor().min(lc - 1.0), v.floor().min(lr - 1.0));
        let (fu, fv) = (u - c0, v - r0);
        let (c, r, n) = (c0 as usize, r0 as usize, self.datum_cols as usize);
        let at = |rr: usize, cc: usize| self.datum_m[rr * n + cc];
        let top = at(r, c) + (at(r, c + 1) - at(r, c)) * fu;
        let bottom = at(r + 1, c) + (at(r + 1, c + 1) - at(r + 1, c)) * fu;
        top + (bottom - top) * fv
    }

    /// The most the zone moves the ground (m): a unit's thickness, plus the wander's reach
    /// both ways on walls up to 2 in 1.
    pub fn max_offset_m(&self) -> f32 {
        let t = self.units.iter().map(|u| u.thickness_m).fold(0.0, f32::max);
        t + 4.0 * self.warp_m
    }
}

impl StrataZone {
    /// The zone as bytes, for a region's [`to_bytes`](super::grid::RegionGrid::to_bytes).
    pub(crate) fn write(&self, w: &mut super::grid_codec::Writer) {
        w.str(&self.id);
        for x in self.rect_m {
            w.f32(x);
        }
        w.f32(self.feather_m);
        w.f32(self.warp_m);
        w.f32(self.depth_m);
        w.f32(self.period_m);
        for x in self.basement_rgb {
            w.f32(x);
        }
        w.len(self.units.len());
        for u in &self.units {
            w.str(&u.rock);
            w.f32(u.thickness_m);
            w.f32(u.cliff);
            w.f32(u.run);
            for x in u.cliff_rgb.into_iter().chain(u.slope_rgb) {
                w.f32(x);
            }
        }
        w.f32(self.datum_origin_m[0]);
        w.f32(self.datum_origin_m[1]);
        w.f32(self.datum_cell_m);
        w.u32(self.datum_cols);
        w.u32(self.datum_rows);
        w.f32s(&self.datum_m);
    }

    /// The zone [`write`](Self::write) wrote.
    pub(crate) fn read(
        r: &mut super::grid_codec::Reader,
    ) -> Result<StrataZone, super::grid_codec::GridDecodeError> {
        let id = r.string()?;
        let rect_m = r.floats()?;
        let [feather_m, warp_m, depth_m, period_m] = r.floats()?;
        let basement_rgb = r.floats()?;
        let n = r.len(40)?;
        let units = (0..n)
            .map(|_| StrataUnit::read(r))
            .collect::<Result<_, super::grid_codec::GridDecodeError>>()?;
        let [x, z, datum_cell_m] = r.floats()?;
        Ok(StrataZone {
            id,
            rect_m,
            feather_m,
            warp_m,
            depth_m,
            period_m,
            basement_rgb,
            units,
            datum_origin_m: [x, z],
            datum_cell_m,
            datum_cols: r.u32()?,
            datum_rows: r.u32()?,
            datum_m: r.f32s()?,
        })
    }
}

impl StrataUnit {
    fn read(
        r: &mut super::grid_codec::Reader,
    ) -> Result<StrataUnit, super::grid_codec::GridDecodeError> {
        let rock = r.string()?;
        let [thickness_m, cliff, run, cr, cg, cb, sr, sg, sb] = r.floats()?;
        Ok(StrataUnit {
            rock,
            thickness_m,
            cliff,
            run,
            cliff_rgb: [cr, cg, cb],
            slope_rgb: [sr, sg, sb],
        })
    }
}

/// Two zones with every field set, for byte round trips.
#[cfg(any(test, feature = "test-tables"))]
pub fn test_zones() -> Vec<StrataZone> {
    let unit = |rock: &str, t: f32| StrataUnit {
        rock: rock.to_owned(),
        thickness_m: t,
        cliff: 0.4,
        run: 0.2,
        cliff_rgb: [0.1, 0.2, 0.3],
        slope_rgb: [0.4, 0.5, 0.6],
    };
    let zone = |id: &str, units: Vec<StrataUnit>| StrataZone {
        id: id.to_owned(),
        rect_m: [-1.0, -2.0, 3.0, 4.0],
        feather_m: 500.0,
        warp_m: 20.0,
        depth_m: 900.0,
        period_m: 300.0,
        basement_rgb: [0.7, 0.6, 0.5],
        units,
        datum_origin_m: [-8_000.0, -8_000.0],
        datum_cell_m: 4_000.0,
        datum_cols: 2,
        datum_rows: 3,
        datum_m: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
    };
    vec![
        zone("grand-canyon", vec![unit("kaibab", 90.0), unit("", 40.0)]),
        zone("empty", Vec::new()),
    ]
}

/// The zones of `tables` that reach `field` (the inner field of `spec`'s region), clipped to
/// the field inside its blend into the apron, with their datum measured from its heights. None
/// in eras older than [`FINE_RELIEF_MAX_YEARS`].
pub fn zones_in(
    tables: &[StrataTable],
    spec: &RegionSpec,
    field: &Field,
    apron_spacing_m: f64,
) -> Vec<StrataZone> {
    if spec.snapshot.0 > FINE_RELIEF_MAX_YEARS {
        return Vec::new();
    }
    let basis = spec.frame().basis();
    let half = field.size_m / 2.0 - BLEND_APRON_TEXELS * apron_spacing_m;
    let mut out = Vec::new();
    for t in tables {
        let [w, s, e, n] = t.bounds;
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        let mut seen = 0;
        for i in 0..=4 {
            for j in 0..=4 {
                let lat = s + (n - s) * f64::from(i) / 4.0;
                let lon = w + (e - w) * f64::from(j) / 4.0;
                if let Some((x, z)) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon))) {
                    lo = [lo[0].min(x), lo[1].min(z)];
                    hi = [hi[0].max(x), hi[1].max(z)];
                    seen += 1;
                }
            }
        }
        if seen < 25 {
            continue;
        }
        let lo = lo.map(|v| v.max(-half));
        let hi = hi.map(|v| v.min(half));
        if hi[0] - lo[0] < DATUM_CELL_M || hi[1] - lo[1] < DATUM_CELL_M {
            continue;
        }
        let cols = ((hi[0] - lo[0]) / DATUM_CELL_M).ceil() as u32 + 1;
        let rows = ((hi[1] - lo[1]) / DATUM_CELL_M).ceil() as u32 + 1;
        let mut datum = Vec::with_capacity((cols * rows) as usize);
        for r in 0..rows {
            for c in 0..cols {
                let x = lo[0] + f64::from(c) * DATUM_CELL_M;
                let z = lo[1] + f64::from(r) * DATUM_CELL_M;
                datum.push(rim_m(field, x, z));
            }
        }
        let period = t.period_m();
        out.push(StrataZone {
            id: t.id.clone(),
            rect_m: [lo[0] as f32, lo[1] as f32, hi[0] as f32, hi[1] as f32],
            feather_m: t.feather_m,
            warp_m: t.warp_m,
            depth_m: t.repeat_to_m.unwrap_or(period),
            period_m: period,
            basement_rgb: t.basement,
            units: t.units.clone(),
            datum_origin_m: [lo[0] as f32, lo[1] as f32],
            datum_cell_m: DATUM_CELL_M as f32,
            datum_cols: cols,
            datum_rows: rows,
            datum_m: datum,
        });
    }
    out
}

/// The [`DATUM_PERCENTILE`] of `field`'s heights within [`DATUM_WINDOW_M`] of local `(x, z)`,
/// every second texel.
fn rim_m(field: &Field, x: f64, z: f64) -> f32 {
    let n = field.res() as i64;
    let spacing = field.spacing_m();
    let texel = |m: f64| ((m + field.size_m / 2.0) / spacing).round() as i64;
    let r = (DATUM_WINDOW_M / 2.0 / spacing).round() as i64;
    let (cx, cz) = (texel(x), texel(z));
    let mut heights = Vec::with_capacity(((r + 1) * (r + 1)) as usize);
    for row in ((cz - r).max(0)..=(cz + r).min(n - 1)).step_by(2) {
        for col in ((cx - r).max(0)..=(cx + r).min(n - 1)).step_by(2) {
            heights.push(field.elevation_m()[(row * n + col) as usize]);
        }
    }
    let k = ((heights.len() - 1) as f64 * DATUM_PERCENTILE).round() as usize;
    *heights.select_nth_unstable_by(k, f32::total_cmp).1
}

/// Lays the shipped zones into `grid`'s inner field.
pub fn lay(grid: &mut RegionGrid) {
    let zones = zones_in(shipped(), &grid.spec, &grid.inner, grid.apron.spacing_m());
    grid.inner.strata = zones;
}

#[cfg(test)]
#[path = "strata_tests.rs"]
mod tests;
