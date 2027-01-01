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

use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::BLEND_APRON_TEXELS;
use crate::region::bedrock::{self, AgeBand, Lithology};
use crate::region::fine_relief::FINE_RELIEF_MAX_YEARS;
use crate::region::grid::{Field, RegionGrid, RegionSpec};
use crate::table_read::{Fault, ReadError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The shipped table.
pub const STRATA_JSON: &str = include_str!("../../../../data/terrain/strata.json");
/// The datum lattice's spacing (m).
pub const DATUM_CELL_M: f64 = 4_000.0;
/// The square (m) round each datum node whose heights it ranks.
pub const DATUM_WINDOW_M: f64 = 12_000.0;
/// The percentile of those heights the datum takes.
pub const DATUM_PERCENTILE: f64 = 0.95;
/// Minimum dry relief (m) and slope (rise over run) before laying a Macrostrat fallback zone.
const FALLBACK_MIN_RELIEF_M: f32 = 120.0;
const FALLBACK_MIN_SLOPE: f32 = 0.14;
const FALLBACK_FEATHER_M: f64 = 4_000.0;
const FALLBACK_MAX_DATUM_STEPS: f64 = 20.0;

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

/// Lays the shipped canyon zones into `grid`'s inner field, falling back to a single Macrostrat
/// bedrock zone on steep dry consolidated-rock terrain in eras up to [`FINE_RELIEF_MAX_YEARS`].
pub fn lay(grid: &mut RegionGrid) {
    let mut zones = zones_in(shipped(), &grid.spec, &grid.inner, grid.apron.spacing_m());
    if zones.is_empty()
        && grid.spec.snapshot.0 <= FINE_RELIEF_MAX_YEARS
        && let Some(fallback) = bedrock_zone(&grid.spec, &grid.inner, grid.apron.spacing_m())
    {
        zones.push(fallback);
    }
    grid.inner.strata = zones;
}

/// Bounds of steep dry terrain (padded by [`FALLBACK_FEATHER_M`], clamped to `[-half, half]`)
/// and the field's dry relief (m), or `None` for flat plains and open ocean.
fn steep_bounds(field: &Field, half: f64) -> Option<([f64; 2], [f64; 2], f32)> {
    let n = field.res() as usize;
    if n < 3 {
        return None;
    }
    let s = field.spacing_m();
    let stride = if n > 257 { 2 } else { 1 };
    let half_field = field.size_m / 2.0;
    let elev = field.elevation_m();
    let water = field.water_level_m();
    let inv2s = 1.0 / (2.0 * s as f32);

    let (mut min_h, mut max_h) = (f32::INFINITY, f32::NEG_INFINITY);
    let mut max_slope = 0.0f32;
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let mut seen_steep = false;

    for row in (1..n - 1).step_by(stride) {
        let z = -half_field + row as f64 * s;
        if z.abs() > half {
            continue;
        }
        for col in (1..n - 1).step_by(stride) {
            let x = -half_field + col as f64 * s;
            if x.abs() > half {
                continue;
            }
            let i = row * n + col;
            let h = elev[i];
            if water[i] > h + 0.5 {
                continue;
            }
            min_h = min_h.min(h);
            max_h = max_h.max(h);
            let gx = (elev[i + 1] - elev[i - 1]) * inv2s;
            let gz = (elev[i + n] - elev[i - n]) * inv2s;
            let slope = gx.hypot(gz);
            max_slope = max_slope.max(slope);
            if slope >= FALLBACK_MIN_SLOPE {
                lo = [lo[0].min(x), lo[1].min(z)];
                hi = [hi[0].max(x), hi[1].max(z)];
                seen_steep = true;
            }
        }
    }

    let relief_m = max_h - min_h;
    if !seen_steep || relief_m < FALLBACK_MIN_RELIEF_M || max_slope < FALLBACK_MIN_SLOPE {
        return None;
    }
    let mut out_lo = [
        (lo[0] - FALLBACK_FEATHER_M).max(-half),
        (lo[1] - FALLBACK_FEATHER_M).max(-half),
    ];
    let mut out_hi = [
        (hi[0] + FALLBACK_FEATHER_M).min(half),
        (hi[1] + FALLBACK_FEATHER_M).min(half),
    ];
    for a in 0..2 {
        let span = out_hi[a] - out_lo[a];
        if span < DATUM_CELL_M {
            let mid = 0.5 * (out_lo[a] + out_hi[a]);
            out_lo[a] = (mid - 0.5 * DATUM_CELL_M).max(-half);
            out_hi[a] = (out_lo[a] + DATUM_CELL_M).min(half);
            out_lo[a] = (out_hi[a] - DATUM_CELL_M).max(-half);
        }
    }
    if out_hi[0] - out_lo[0] < DATUM_CELL_M || out_hi[1] - out_lo[1] < DATUM_CELL_M {
        return None;
    }
    Some((out_lo, out_hi, relief_m))
}

fn texel_slope(field: &Field, x: f64, z: f64) -> Option<f32> {
    let n = field.res() as i64;
    let s = field.spacing_m();
    let half_field = field.size_m / 2.0;
    let col = (((x + half_field) / s).round() as i64).clamp(1, n - 2) as usize;
    let row = (((z + half_field) / s).round() as i64).clamp(1, n - 2) as usize;
    let n_u = n as usize;
    let i = row * n_u + col;
    let elev = field.elevation_m();
    let h = elev[i];
    if field.water_level_m()[i] > h + 0.5 {
        return None;
    }
    let inv2s = 1.0 / (2.0 * s as f32);
    let gx = (elev[i + 1] - elev[i - 1]) * inv2s;
    let gz = (elev[i + n_u] - elev[i - n_u]) * inv2s;
    Some(gx.hypot(gz))
}

/// Slope-weighted dominant consolidated `(Lithology, AgeBand)` sampled across `[lo, hi]`.
fn dominant_bedrock(
    spec: &RegionSpec,
    field: &Field,
    lo: [f64; 2],
    hi: [f64; 2],
) -> Option<(Lithology, AgeBand)> {
    let basis = spec.frame().basis();
    let mut weights: BTreeMap<(u8, u8), f64> = BTreeMap::new();
    let mut consolidated_total = 0.0f64;
    let mut unconsolidated_total = 0.0f64;

    for i in 0..=6 {
        let z = lo[1] + (hi[1] - lo[1]) * f64::from(i) / 6.0;
        for j in 0..=6 {
            let x = lo[0] + (hi[0] - lo[0]) * f64::from(j) / 6.0;
            let Some(slope) = texel_slope(field, x, z) else {
                continue;
            };
            let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(x, z)));
            let Some(cell) = bedrock::at_or_near(lat, lon) else {
                continue;
            };
            let w = 1.0 + f64::from(slope) * 8.0;
            if cell.is_consolidated() {
                let key = (cell.lithology() as u8, cell.age() as u8);
                *weights.entry(key).or_default() += w;
                consolidated_total += w;
            } else {
                unconsolidated_total += w;
            }
        }
    }

    if consolidated_total <= 0.0 || unconsolidated_total > consolidated_total * 2.0 {
        return None;
    }
    let (&(lith, age), _) = weights
        .iter()
        .max_by(|a, b| a.1.total_cmp(b.1).then_with(|| b.0.cmp(a.0)))?;
    Some((Lithology::from_u8(lith), AgeBand::from_u8(age)))
}

struct BedrockProfile {
    units: Vec<StrataUnit>,
    basement_rgb: [f32; 3],
    warp_m: f32,
}

fn tint_rgb(rgb: [f32; 3], mul: [f32; 3]) -> [f32; 3] {
    [
        (rgb[0] * mul[0]).clamp(0.04, 0.85),
        (rgb[1] * mul[1]).clamp(0.04, 0.85),
        (rgb[2] * mul[2]).clamp(0.04, 0.85),
    ]
}

fn age_tint(lith: Lithology, age: AgeBand) -> [f32; 3] {
    if matches!(lith, Lithology::Carbonate) && matches!(age, AgeBand::Cretaceous) {
        return [1.08, 1.07, 1.05];
    }
    let sed = matches!(
        lith,
        Lithology::Carbonate
            | Lithology::Sandstone
            | Lithology::Shale
            | Lithology::Sedimentary
            | Lithology::Evaporite
    );
    if sed
        && matches!(
            age,
            AgeBand::JurassicTriassic | AgeBand::LatePaleozoic | AgeBand::EarlyPaleozoic
        )
    {
        return [1.06, 0.96, 0.88];
    }
    if matches!(age, AgeBand::Precambrian)
        && matches!(
            lith,
            Lithology::Granitic
                | Lithology::MaficPlutonic
                | Lithology::SchistSlate
                | Lithology::Gneiss
                | Lithology::Metamorphic
        )
    {
        return [0.90, 0.90, 0.94];
    }
    [1.0, 1.0, 1.0]
}

fn bedrock_profile(lith: Lithology, age: AgeBand) -> BedrockProfile {
    let mul = age_tint(lith, age);
    let unit = |t, cliff, run, c_rgb, s_rgb| {
        StrataUnit::new(t, cliff, run, tint_rgb(c_rgb, mul), tint_rgb(s_rgb, mul))
    };
    let (units, base, warp_m) = match lith {
        Lithology::Carbonate => (
            vec![
                unit(95.0, 0.72, 0.18, [0.60, 0.56, 0.47], [0.43, 0.39, 0.32]),
                unit(65.0, 0.58, 0.22, [0.54, 0.50, 0.42], [0.39, 0.36, 0.29]),
            ],
            [0.38, 0.35, 0.29],
            35.0,
        ),
        Lithology::Sandstone => (
            vec![
                unit(90.0, 0.62, 0.14, [0.56, 0.33, 0.21], [0.35, 0.18, 0.11]),
                unit(60.0, 0.46, 0.16, [0.49, 0.29, 0.18], [0.30, 0.15, 0.09]),
            ],
            [0.27, 0.16, 0.11],
            45.0,
        ),
        Lithology::Shale => (
            vec![unit(
                45.0,
                0.42,
                0.18,
                [0.29, 0.26, 0.22],
                [0.22, 0.20, 0.17],
            )],
            [0.19, 0.17, 0.14],
            30.0,
        ),
        Lithology::Evaporite => (
            vec![unit(
                50.0,
                0.52,
                0.16,
                [0.64, 0.57, 0.46],
                [0.48, 0.39, 0.29],
            )],
            [0.42, 0.35, 0.26],
            35.0,
        ),
        Lithology::MaficVolcanic => (
            vec![
                unit(45.0, 0.58, 0.15, [0.11, 0.10, 0.09], [0.17, 0.14, 0.11]),
                unit(35.0, 0.52, 0.18, [0.14, 0.12, 0.10], [0.19, 0.15, 0.12]),
            ],
            [0.11, 0.09, 0.08],
            35.0,
        ),
        Lithology::FelsicVolcanic => (
            vec![unit(
                80.0,
                0.52,
                0.16,
                [0.38, 0.28, 0.21],
                [0.26, 0.20, 0.15],
            )],
            [0.23, 0.18, 0.13],
            45.0,
        ),
        Lithology::Volcanic => (
            vec![unit(
                65.0,
                0.52,
                0.16,
                [0.27, 0.22, 0.18],
                [0.21, 0.17, 0.13],
            )],
            [0.18, 0.14, 0.11],
            40.0,
        ),
        Lithology::Granitic => (
            vec![unit(
                180.0,
                0.55,
                0.42,
                [0.46, 0.44, 0.41],
                [0.36, 0.34, 0.31],
            )],
            [0.31, 0.29, 0.27],
            15.0,
        ),
        Lithology::MaficPlutonic => (
            vec![unit(
                160.0,
                0.52,
                0.38,
                [0.16, 0.16, 0.15],
                [0.12, 0.12, 0.11],
            )],
            [0.10, 0.10, 0.09],
            15.0,
        ),
        Lithology::SchistSlate => (
            vec![unit(
                55.0,
                0.48,
                0.24,
                [0.24, 0.23, 0.22],
                [0.18, 0.17, 0.16],
            )],
            [0.15, 0.14, 0.14],
            25.0,
        ),
        Lithology::Gneiss => (
            vec![unit(
                140.0,
                0.52,
                0.38,
                [0.32, 0.30, 0.28],
                [0.23, 0.21, 0.20],
            )],
            [0.19, 0.18, 0.17],
            20.0,
        ),
        Lithology::QuartziteMarble => (
            vec![unit(
                90.0,
                0.65,
                0.25,
                [0.54, 0.50, 0.44],
                [0.39, 0.35, 0.30],
            )],
            [0.33, 0.30, 0.26],
            25.0,
        ),
        Lithology::Metamorphic => (
            vec![unit(
                120.0,
                0.50,
                0.34,
                [0.28, 0.26, 0.24],
                [0.20, 0.18, 0.17],
            )],
            [0.17, 0.16, 0.15],
            20.0,
        ),
        Lithology::Sedimentary | Lithology::Unconsolidated | Lithology::None => (
            vec![
                unit(80.0, 0.55, 0.18, [0.44, 0.36, 0.28], [0.31, 0.25, 0.19]),
                unit(55.0, 0.48, 0.22, [0.38, 0.31, 0.24], [0.27, 0.22, 0.17]),
            ],
            [0.25, 0.20, 0.15],
            35.0,
        ),
    };
    BedrockProfile {
        units,
        basement_rgb: tint_rgb(base, mul),
        warp_m,
    }
}

fn build_datum(field: &Field, lo: [f64; 2], hi: [f64; 2]) -> (f64, u32, u32, Vec<f32>) {
    let max_span = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    let cell_m = DATUM_CELL_M.max(max_span / FALLBACK_MAX_DATUM_STEPS);
    let cols = ((hi[0] - lo[0]) / cell_m).ceil().max(1.0) as u32 + 1;
    let rows = ((hi[1] - lo[1]) / cell_m).ceil().max(1.0) as u32 + 1;
    let mut datum = Vec::with_capacity((cols * rows) as usize);
    for r in 0..rows {
        for c in 0..cols {
            let x = lo[0] + f64::from(c) * cell_m;
            let z = lo[1] + f64::from(r) * cell_m;
            datum.push(rim_m(field, x, z));
        }
    }
    (cell_m, cols, rows, datum)
}

fn bedrock_zone(spec: &RegionSpec, field: &Field, apron_spacing_m: f64) -> Option<StrataZone> {
    let half = field.size_m / 2.0 - BLEND_APRON_TEXELS * apron_spacing_m;
    let (lo, hi, relief_m) = steep_bounds(field, half)?;
    let (lith, age) = dominant_bedrock(spec, field, lo, hi)?;
    let profile = bedrock_profile(lith, age);
    let period_m: f32 = profile.units.iter().map(|u| u.thickness_m).sum();
    let repeats = (relief_m.clamp(300.0, 2_400.0) / period_m).ceil().max(1.0);
    let (cell_m, datum_cols, datum_rows, datum_m) = build_datum(field, lo, hi);
    Some(StrataZone {
        id: format!("macrostrat-{}-{}", lith.slug(), age.slug()),
        rect_m: [lo[0] as f32, lo[1] as f32, hi[0] as f32, hi[1] as f32],
        feather_m: FALLBACK_FEATHER_M as f32,
        warp_m: profile.warp_m,
        depth_m: repeats * period_m,
        period_m,
        basement_rgb: profile.basement_rgb,
        units: profile.units,
        datum_origin_m: [lo[0] as f32, lo[1] as f32],
        datum_cell_m: cell_m as f32,
        datum_cols,
        datum_rows,
        datum_m,
    })
}

#[cfg(test)]
#[path = "strata_tests.rs"]
mod tests;
