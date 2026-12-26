//! Present-day tidal plumes. Only the renderer sees this separate ODbL data set.
use bevy::prelude::Image;
use half::f16;
use std::{collections::BTreeMap, sync::OnceLock};
use timefly_core::{
    geo::{geo_to_render, latlon_to_geo},
    region::frame::RegionFrame,
    region::grid::{Field, RIVER_NONE, RegionSpec},
};

type Channels = BTreeMap<u32, (f64, Vec<Vec<[f64; 2]>>)>;
fn channels() -> &'static Channels {
    static DATA: OnceLock<Channels> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/hydrology/estuaries.json"))
            .expect("reviewed estuary lines")
    })
}

/// How far a river mouth's tidal current reaches across its channel: this many plume radii
/// from the line, and at least [`TIDE_MIN_REACH_M`], so the whole channel flows to its banks
/// (the Indus's channel is up to about 1.2 km from its line, its plume 768 m wide).
pub const TIDE_REACH: f64 = 3.0;
/// The least reach (m) of a river mouth's tidal current from its line.
pub const TIDE_MIN_REACH_M: f64 = 1500.0;

/// The tidal value of a texel `d` texels from a channel line whose plume reaches `radius` and
/// current `reach` texels: the current's share (1 within the plume, falling to 0 at `reach`)
/// plus the plume's sediment weight (`(1 − d²/r²)²`, 0 outside the plume). So 0 to 1 is the
/// current alone and 1 to 2 the plume over a full current; the shader splits them again
/// (`tide_current` and `tide_plume` in water.wesl).
pub fn tide_value(d: f64, radius: f64, reach: f64) -> f64 {
    let d2 = d * d;
    let current = ((reach * reach - d2) / (reach * reach - radius * radius)).clamp(0., 1.);
    let plume = (1. - d2 / (radius * radius)).max(0.);
    current + plume * plume
}

// Word 3 normally holds two half-precision flow components. Standing sea has no flow, so
// there it carries a river mouth's tide instead: a vector along its channel, downstream (the
// reviewed lines run toward the sea), as long as `tide_value`. Where several channels reach a
// texel, the direction is their downstream directions weighted by their current, and the
// length the largest value, so it turns smoothly round a line's bends and never cancels.
//
// Tidal creeks (`creeks`) carry a tide too, at every era: where a creek's current beats a
// mouth's, its own direction (toward wider water) replaces the mouth's.
pub(super) fn tint(spec: &RegionSpec, field: &Field, image: &mut Image) {
    let mut tides = if spec.snapshot.0 == 0.0 {
        estuary_tides(spec, field)
    } else {
        BTreeMap::new()
    };
    for (i, current, dir) in super::creeks::creek_tides(field) {
        let tide = tides.entry(i).or_insert((0., [0.; 2]));
        if tide.0 < current {
            *tide = (current, dir);
        }
    }
    let bytes = image.data.as_mut().expect("CPU water texture");
    for (i, (value, [x, z])) in tides {
        let len = x.hypot(z);
        if len <= 0. {
            continue;
        }
        let p = i * 16 + 12;
        let tide = [x / len * value, z / len * value].map(|c| f16::from_f64(c).to_bits());
        bytes[p..p + 2].copy_from_slice(&tide[0].to_le_bytes());
        bytes[p + 2..p + 4].copy_from_slice(&tide[1].to_le_bytes());
    }
}

/// Per texel of standing sea the reviewed channels reach: the largest tidal value and the
/// current-weighted sum of their downstream directions.
fn estuary_tides(spec: &RegionSpec, field: &Field) -> BTreeMap<usize, (f64, [f64; 2])> {
    let basis = RegionFrame {
        center: spec.center,
    }
    .basis();
    let n = field.res() as usize;
    let last = (n - 1) as f64;
    let step = field.spacing_m();
    let mut tides: BTreeMap<usize, (f64, [f64; 2])> = BTreeMap::new();
    for (q, lines) in channels().values() {
        // Visual half-width in metres, with a one-texel minimum for the apron.
        let radius = (12.0 * q.sqrt()).clamp(90., 3000.).max(step) / step;
        let reach = (TIDE_REACH * radius).max(TIDE_MIN_REACH_M / step);
        for line in lines {
            let mut prev = None;
            for &[lon, lat] in line {
                let dir = geo_to_render(latlon_to_geo(lat, lon));
                // Do not join across the projection's antipode.
                if spec.center.0.dot(dir.0) < 0.0 {
                    prev = None;
                    continue;
                }
                let (x, z) = basis.dir_to_local(dir).unwrap();
                let end = (x / step + last * 0.5, z / step + last * 0.5);
                let Some((a, b)) = prev.replace(end) else {
                    continue;
                };
                let (u, v) = end;
                let left = (a.min(u) - reach).ceil().max(0.);
                let right = (a.max(u) + reach).floor().min(last);
                let top = (b.min(v) - reach).ceil().max(0.);
                let bottom = (b.max(v) + reach).floor().min(last);
                if left > right || top > bottom {
                    continue;
                }
                let (dx, dz) = (u - a, v - b);
                let len2 = (dx * dx + dz * dz).max(f64::EPSILON);
                let len = len2.sqrt();
                for row in top as usize..=bottom as usize {
                    for col in left as usize..=right as usize {
                        let i = row * n + col;
                        if field.water_level_m()[i] != 0.
                            || field.elevation_m()[i] >= 0.
                            || field.river_at(i) != RIVER_NONE
                        {
                            continue;
                        }
                        let (x, z) = (col as f64 - a, row as f64 - b);
                        let t = ((x * dx + z * dz) / len2).clamp(0., 1.);
                        let d = ((x - t * dx).powi(2) + (z - t * dz).powi(2)).sqrt();
                        let value = tide_value(d, radius, reach);
                        if value > 0. {
                            let current = value.min(1.);
                            let tide = tides.entry(i).or_insert((0., [0.; 2]));
                            tide.0 = tide.0.max(value);
                            tide.1[0] += current * dx / len;
                            tide.1[1] += current * dz / len;
                        }
                    }
                }
            }
        }
    }
    tides
}

#[cfg(test)]
mod tests {
    use super::super::material;
    use super::*;
    use timefly_core::deep_time::YearsBp;

    /// The tide a texel's word 3 carries: its two half-precision components.
    fn tide_at(bytes: &[u8], i: usize) -> [f32; 2] {
        let p = i * 16 + 12;
        [p, p + 2].map(|p| f16::from_le_bytes([bytes[p], bytes[p + 1]]).to_f32())
    }

    #[test]
    fn estuary_all_reviewed_outlets_reach_the_water_texture() {
        assert_eq!(channels().len(), 116);
        let mut field = Field::dry(9, 800., vec![-10.; 81], vec![[0; 4]; 81]);
        field.water_level_m_mut().fill(0.);
        let original = material::water_image(&field);
        for (id, (_, lines)) in channels() {
            for line in lines {
                assert!(line.len() >= 2);
                let [lon, lat] = line[0];
                let spec = RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(0.), 1);
                let mut image = original.clone();
                tint(&spec, &field, &mut image);
                let bytes = image.data.unwrap();
                // On its line: the full plume over the full current.
                let [x, z] = tide_at(&bytes, 40);
                assert!((x.hypot(z) - 2.).abs() < 2e-3, "{id}: {x}, {z}");
                // Only the tide's word changes.
                for (old, new) in original
                    .data
                    .as_ref()
                    .unwrap()
                    .as_chunks::<16>()
                    .0
                    .iter()
                    .zip(bytes.as_chunks::<16>().0.iter())
                {
                    assert_eq!(old[..12], new[..12]);
                }
            }
        }
    }

    /// The tide runs along each channel toward the sea: the reviewed lines run downstream (66
    /// end in the coast mask's water and start on land or in a creek, 2 the other way, the rest
    /// in water or on land at both ends), so the tide at a line's first point points along it, to
    /// its first point past the current's least reach (a line's first few hundred metres can
    /// wind).
    #[test]
    fn estuary_tide_runs_down_the_channel() {
        let mut field = Field::dry(9, 200., vec![-10.; 81], vec![[0; 4]; 81]);
        field.water_level_m_mut().fill(0.);
        let original = material::water_image(&field);
        for (id, (_, lines)) in channels() {
            for line in lines {
                let [lon, lat] = line[0];
                let centre = geo_to_render(latlon_to_geo(lat, lon));
                let spec = RegionSpec::new(centre, YearsBp(0.), 1);
                let basis = RegionFrame { center: centre }.basis();
                // The first point past the current's least reach.
                let Some(next) = line[1..].iter().find_map(|&[lon, lat]| {
                    let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
                    (x.hypot(z) > TIDE_MIN_REACH_M).then_some([x, z])
                }) else {
                    continue;
                };
                let mut image = original.clone();
                tint(&spec, &field, &mut image);
                let [x, z] = tide_at(image.data.as_ref().unwrap(), 40);
                let along = (x as f64 * next[0] + z as f64 * next[1])
                    / (x.hypot(z) as f64 * next[0].hypot(next[1]));
                assert!(along > 0.5, "{id}: tide ({x}, {z}) vs next point {next:?}");
            }
        }
    }

    /// The current runs from the line to its reach and the plume sits within its own radius, as
    /// before: the plume's part is `(1 − d²/r²)²`, the sediment weight the shader always had.
    #[test]
    fn estuary_tide_value_splits_into_current_and_plume() {
        let (radius, reach) = (2.0, 6.0);
        assert_eq!(tide_value(0., radius, reach), 2.);
        assert_eq!(tide_value(radius, radius, reach), 1.);
        assert_eq!(tide_value(reach, radius, reach), 0.);
        assert_eq!(tide_value(2. * reach, radius, reach), 0.);
        let mut last = f64::MAX;
        for k in 0..=120 {
            let d = k as f64 * 0.05;
            let v = tide_value(d, radius, reach);
            assert!(v <= last, "{d}");
            last = v;
            let plume = (1. - d * d / (radius * radius)).max(0.).powi(2);
            assert!(((v - 1.).max(0.) - plume).abs() < 1e-12, "{d}");
        }
        // The Indus at its mouth (4,101 m³/s: a 768 m plume): its banks, up to about 1.2 km
        // from the line, flow with at least half the current (the shader's full current).
        let radius = 12. * 4101f64.sqrt();
        let reach = (TIDE_REACH * radius).max(TIDE_MIN_REACH_M);
        assert!(tide_value(1200., radius, reach) >= 0.5);
        // A small river's channel flows at least TIDE_MIN_REACH_M / 2 out.
        assert!(tide_value(0.5 * TIDE_MIN_REACH_M, 90., TIDE_MIN_REACH_M) >= 0.5);
    }

    /// Tidal creeks carry their tide at every era, not just at Present as the mouths do.
    #[test]
    fn estuary_tint_carries_creeks_at_every_era() {
        let n = 41usize;
        // Open sea in rows 0–9; a creek two texels (200 m) wide down columns 20–21.
        let elevation = (0..n * n)
            .map(|i| {
                if i / n < 10 || (20..=21).contains(&(i % n)) {
                    -10.
                } else {
                    5.
                }
            })
            .collect();
        let mut field = Field::dry(n as u32, 4000., elevation, vec![[0; 4]; n * n]);
        field.water_level_m_mut().fill(0.);
        let spec = RegionSpec::new(geo_to_render(latlon_to_geo(10., 150.)), YearsBp(21_000.), 1);
        let mut image = material::inner_water_image(&field);
        tint(&spec, &field, &mut image);
        let [x, z] = tide_at(image.data.as_ref().unwrap(), 35 * n + 20);
        // Toward the open sea (−z), with the full current.
        assert!(z < -0.95 && x.abs() < 0.2, "({x}, {z})");
    }

    #[test]
    fn estuary_respects_era_shoreline_and_inland_water() {
        let mut field = Field::dry(9, 800., vec![-10.; 81], vec![[0; 4]; 81]);
        field.water_level_m_mut().fill(0.);
        field.elevation_m_mut()[41] = 2.;
        field.water_level_m_mut()[39] = 5.;
        let mut spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(-0.66875, -51.08125)),
            YearsBp(1e6),
            1,
        );
        let mut image = material::inner_water_image(&field);
        let old = image.data.clone();
        tint(&spec, &field, &mut image);
        assert_eq!(old, image.data);
        spec.snapshot = YearsBp(0.);
        tint(&spec, &field, &mut image);
        let old = old.unwrap();
        let new = image.data.unwrap();
        assert_ne!(old[640..656], new[640..656]);
        assert_eq!(old[624..640], new[624..640]);
        assert_eq!(old[656..672], new[656..672]);
        assert_eq!(old[81 * 16..], new[81 * 16..]);
    }
}
