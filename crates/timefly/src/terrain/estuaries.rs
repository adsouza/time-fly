//! Present-day tidal plumes. Only the renderer sees this separate ODbL data set.
use bevy::prelude::Image;
use half::f16;
use std::{collections::BTreeMap, sync::OnceLock};
use timefly_core::{
    geo::{geo_to_render, latlon_to_geo},
    worldgen::{
        frame::RegionFrame,
        generate::{Field, RIVER_NONE, RegionSpec},
    },
};

type Channels = BTreeMap<u32, (f64, Vec<Vec<[f64; 2]>>)>;
fn channels() -> &'static Channels {
    static DATA: OnceLock<Channels> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/hydrology/estuaries.json"))
            .expect("reviewed estuary lines")
    })
}

// Word 3 normally holds two half-precision flow components. Standing sea has
// no flow, so its first half can carry a separate sediment weight instead.
pub(super) fn tint(spec: &RegionSpec, field: &Field, image: &mut Image) {
    if spec.snapshot.0 != 0.0 {
        return;
    }
    let basis = RegionFrame {
        center: spec.center,
    }
    .basis();
    let n = field.res() as usize;
    let last = (n - 1) as f64;
    let step = field.spacing_m();
    let bytes = image.data.as_mut().expect("CPU water texture");
    for (q, lines) in channels().values() {
        // Visual half-width in metres, with a one-texel minimum for the apron.
        let radius = (12.0 * q.sqrt()).clamp(90., 3000.).max(step) / step;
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
                let left = (a.min(u) - radius).ceil().max(0.);
                let right = (a.max(u) + radius).floor().min(last);
                let top = (b.min(v) - radius).ceil().max(0.);
                let bottom = (b.max(v) + radius).floor().min(last);
                if left > right || top > bottom {
                    continue;
                }
                let (dx, dz) = (u - a, v - b);
                let len2 = (dx * dx + dz * dz).max(f64::EPSILON);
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
                        let w = 1. - ((x - t * dx).powi(2) + (z - t * dz).powi(2)) / radius.powi(2);
                        if w > 0. {
                            let p = i * 16 + 12;
                            let old = u16::from_le_bytes([bytes[p], bytes[p + 1]]);
                            let value = f16::from_f32((w * w) as f32).to_bits();
                            bytes[p..p + 2].copy_from_slice(&old.max(value).to_le_bytes());
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::material;
    use super::*;
    use timefly_core::deep_time::YearsBp;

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
                assert_eq!(
                    &bytes[40 * 16 + 12..40 * 16 + 14],
                    &f16::ONE.to_le_bytes(),
                    "{id}"
                );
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
                    assert_eq!(old[14..], new[14..]);
                }
            }
        }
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
