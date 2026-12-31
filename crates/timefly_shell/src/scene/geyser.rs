//! The geyser basins' clearings: where the hot ground keeps plants short or away, which the
//! near plants, the distant crowns and the terrain's geothermal paint all read (review 3, F5:
//! the terrain reads it here, not from the volcanoes).

use bevy::math::DVec2;
#[cfg(test)]
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::geyser::{Apron, Basin, sites};
use timefly_core::region::grid::RegionSpec;
use timefly_core::vegetation::{kinds::PlantKind, place::Plant};

struct Field {
    basin: Basin,
    centre: DVec2,
    east: DVec2,
    vents: Vec<(DVec2, &'static Apron)>,
}

impl Field {
    fn offset(&self, d: DVec2) -> Vec2 {
        Vec2::new(d.dot(self.east) as f32, d.dot(self.east.perp()) as f32)
    }

    fn allows(&self, point: DVec2, height: f32, kind: &mut PlantKind) -> bool {
        let offset = self.offset(point - self.centre);
        let cell = (offset / 10.).round().as_ivec2() + IVec2::splat(128);
        if cell.min_element() < 0 || cell.max_element() >= 256 {
            return true;
        }
        let index = (cell.y * 256 + cell.x) as usize;
        let cover = (self.basin.cover()[index / 4] >> (2 * (index % 4))) & 3;
        if matches!(self.basin, Basin::Upper | Basin::Norris) && *kind == PlantKind::BroadleafTree {
            *kind = PlantKind::ConiferTree;
        }
        let limit = match (cover, self.basin) {
            // Low scrub lines the hot terrace. Taller forest starts farther back.
            (2, Basin::Whakarewarewa) if offset.length_squared() < 95. * 95. => 5.,
            (2, Basin::Velikan) => 3., // dense valley scrub
            (2, Basin::Haukadalur) => 6.,
            (2, _) => f32::INFINITY,
            (1, Basin::Tatio) => 0.4,
            (1, _) => 1.2,
            _ => return false,
        };
        height <= limit
            && self.vents.iter().all(|(centre, apron)| {
                let mut d = self.offset(point - centre);
                d.x -= apron.shear * d.y;
                // Keep crowns clear of the irregular sinter edge too.
                (d / (apron.axes * 1.14 + Vec2::splat(height * 0.25))).length_squared() > 1.
            })
    }
}

/// Shared by the near plants, distant crowns and terrain material.
#[derive(Default)]
pub struct GeyserClearings(Vec<Field>);

impl GeyserClearings {
    pub fn new(spec: RegionSpec) -> Self {
        let mut fields = Vec::<Field>::new();
        let frame = spec.frame();
        let local = |lat, lon| {
            frame
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        for (site, x, z) in sites(spec) {
            let basin = site.apron.basin;
            if !fields.iter().any(|f| f.basin == basin) {
                let [lat, lon] = basin.centre();
                let Some(centre) = local(lat, lon) else {
                    continue;
                };
                let Some(north) = local(lat + 0.001, lon) else {
                    continue;
                };
                fields.push(Field {
                    basin,
                    centre,
                    east: (north - centre).normalize().perp(),
                    vents: Vec::new(),
                });
            }
            fields
                .iter_mut()
                .find(|f| f.basin == basin)
                .unwrap()
                .vents
                .push((DVec2::new(x, z), &site.apron));
        }
        Self(fields)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn fit_plant(&self, plant: &mut Plant) -> bool {
        self.0
            .iter()
            .all(|f| f.allows(plant.local_m.xz(), plant.height_m, &mut plant.kind))
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn allows(&self, point: bevy::math::DVec3, height: f32) -> bool {
        let mut kind = PlantKind::BroadleafTree;
        self.0
            .iter()
            .all(|f| f.allows(point.xz(), height, &mut kind))
    }

    // Layout read by geothermal_ground in terrain.wesl. Each cover row holds
    // 32 cells in four exactly representable 16-bit words.
    pub(crate) fn append(&self, rows: &mut Vec<[f32; 4]>) -> f32 {
        if self.is_empty() {
            return 0.;
        }
        let start = rows.len();
        rows.push([self.0.len() as f32, 0., 0., 0.]);
        for field in &self.0 {
            let data = rows.len() + 4 + 2 * field.vents.len();
            let c = field.centre.as_vec2();
            let east = field.east.as_vec2();
            rows.push([c.x, c.y, data as f32, field.vents.len() as f32]);
            rows.push([east.x, east.y, 0., 0.]);
            let (soil, meadow) = match field.basin {
                Basin::Upper => ([0.53, 0.46, 0.37, 0.], [0.29, 0.26, 0.11, 0.]),
                Basin::Norris => ([0.42, 0.35, 0.29, 0.], [0.19, 0.19, 0.08, 0.]),
                Basin::Haukadalur => ([0.25, 0.19, 0.15, 0.], [0.19, 0.235, 0.07, 0.]),
                Basin::Whakarewarewa => ([0.52, 0.51, 0.48, 0.], [0.095, 0.17, 0.052, 0.]),
                Basin::Tatio => ([0.44, 0.265, 0.145, 0.], [0.27, 0.22, 0.08, 0.]),
                Basin::Velikan => ([0.24, 0.16, 0.105, 0.], [0.125, 0.22, 0.047, 0.]),
            };
            rows.extend([soil, meadow]);
            for (centre, a) in &field.vents {
                let p = centre.as_vec2();
                rows.push([p.x, p.y, a.axes.x, a.axes.y]);
                rows.push([a.shear, a.pool_m, 0., 0.]);
            }
            for chunk in field.basin.cover().as_chunks::<8>().0 {
                rows.push(std::array::from_fn(|i| {
                    f32::from(u16::from_le_bytes([chunk[2 * i], chunk[2 * i + 1]]))
                }));
            }
        }
        start as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::region::geyser::{SITES, Site};

    #[test]
    fn every_vent_is_open_and_its_survey_is_shared_with_the_shader() {
        for site in SITES {
            let spec = RegionSpec::new(
                geo_to_render(latlon_to_geo(site.lat, site.lon)),
                YearsBp::of_year(2026),
                7,
            );
            let clearings = GeyserClearings::new(spec);
            assert!(!clearings.allows(DVec3::ZERO, 0.1));
            assert!(!clearings.allows(DVec3::X * 6., 18.));
            let mut rows = vec![[0.; 4]];
            assert_eq!(clearings.append(&mut rows), 1.);
            assert_eq!(rows[1][0] as usize, clearings.0.len());
            let mut h = 2;
            for field in &clearings.0 {
                let data = rows[h][2] as usize;
                assert_eq!(data, h + 4 + 2 * field.vents.len());
                for i in [0, 127, 8191, 16385, 32768, 65535] {
                    let word = rows[data + i / 32][i / 8 % 4] as u16;
                    let class = ((word >> (2 * (i % 8))) & 3) as u8;
                    assert_eq!(class, (field.basin.cover()[i / 4] >> (2 * (i % 4))) & 3);
                }
                h = data + 2048;
            }
            assert_eq!(rows.len(), h);
        }
    }

    #[test]
    fn treeline_follows_the_basin_instead_of_eruption_height() {
        let survey = |site: &Site| {
            GeyserClearings::new(RegionSpec::new(
                geo_to_render(latlon_to_geo(site.lat, site.lon)),
                YearsBp::of_year(2026),
                7,
            ))
        };
        // Conifers west of Steamboat, open ground to the north.
        let norris = survey(&SITES[3]);
        let mut kind = PlantKind::BroadleafTree;
        assert!(
            norris
                .0
                .iter()
                .all(|f| f.allows(-DVec2::X * 100., 14., &mut kind))
        );
        assert_eq!(kind, PlantKind::ConiferTree);
        assert!(!norris.allows(-DVec3::Z * 100., 14.));
        let pohutu = survey(&SITES[6]);
        assert!(!pohutu.allows(-DVec3::X * 60., 18.));
        assert!(pohutu.allows(-DVec3::X * 60., 2.));
        for i in [4, 5, 7, 8, 9, 10] {
            let field = survey(&SITES[i]);
            for x in -10..=10 {
                for z in -10..=10 {
                    assert!(!field.allows(DVec3::new(50. * x as f64, 0., 50. * z as f64), 15.));
                }
            }
        }
    }
}
