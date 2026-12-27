//! Freshwater turtles that sun themselves on the rocks at the water's edge: which rocks have some,
//! and how they lie there. Pure rules; whoever draws rocks tells where they are, and the shell
//! sets the turtles on them. A tidal river's boulders have them too ([`boulder_baskers`]).

use bevy_math::{DVec2, Vec2};

use crate::geo::{geo_to_latlon, render_to_geo};
use crate::region::grid::RegionGrid;
use crate::region::tidal_rivers;
use crate::terrain::blended_water;
use crate::vegetation::kinds::PlantKind;
use crate::vegetation::place::Plant;

/// A rock at least this wide (m, its half-width) has room for turtles...
pub const BASKING_HALF_M: f32 = 0.7;
/// ...and this share of those has some, one to so many.
const BASKED_SHARE: f32 = 0.55;
const BASKERS_MOST: u32 = 3;
/// A turtle's length (m): sliders and painted turtles, young and full-grown.
const LONG_M: [f32; 2] = [0.15, 0.28];

/// A turtle on a rock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basker {
    /// Its place from the middle of the rock's top (m).
    pub at: Vec2,
    /// The way it faces (radians about +y from +x): over the water, more or less.
    pub yaw: f32,
    pub long_m: f32,
    pub seed: u32,
}

fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x9e37_79b9);
    for m in [0x2c1b_3c6d_u32, 0x297a_2d39] {
        h ^= h >> 15;
        h = h.wrapping_mul(m);
    }
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// The turtles on a rock `half_m` in half-width, its open water lying along `toward` (a unit
/// vector). They lie side by side.
pub fn baskers(half_m: f32, toward: Vec2, seed: u32) -> Vec<Basker> {
    if half_m < BASKING_HALF_M || unit(seed, 5) >= BASKED_SHARE {
        return Vec::new();
    }
    let count = (1 + (unit(seed, 6) * BASKERS_MOST as f32) as u32).min(BASKERS_MOST);
    (0..count)
        .map(|k| {
            let own = seed ^ (k + 1).wrapping_mul(0xc2b2_ae3d);
            let across = (k as f32 - 0.5 * (count - 1) as f32) * 0.5 * half_m;
            Basker {
                at: toward.perp() * across + toward * 0.1 * half_m,
                yaw: (-toward.y).atan2(toward.x) + 1.1 * (unit(own, 1) - 0.5),
                long_m: LONG_M[0] + (LONG_M[1] - LONG_M[0]) * unit(own, 2),
                seed: own,
            }
        })
        .collect()
}

/// How much of a boulder's radius its top gives a turtle to lie on.
const BOULDER_TOP: f32 = 0.8;
/// One in so many of a tidal river's boulders at the water has turtles come to it.
const BOULDERS_SOUGHT: u32 = 3;
/// Turtles climb no higher (m) than this above the water.
const CLIMB_M: f64 = 1.3;
/// The water beside a boulder is looked for this far (m) from its middle...
const BESIDE_M: f64 = 4.0;
/// ...and is at least this deep (m) there.
const BESIDE_DEPTH_M: f32 = 0.12;

/// The turtles on a boulder at the edge of a tidal river; none on any other plant.
pub fn boulder_baskers(grid: &RegionGrid, boulder: &Plant) -> Vec<Basker> {
    let half_m = BOULDER_TOP * boulder.height_m;
    if boulder.kind != PlantKind::Boulder
        || half_m < BASKING_HALF_M
        || boulder.local_m.y + f64::from(boulder.height_m) > CLIMB_M
        || !boulder.seed.is_multiple_of(BOULDERS_SOUGHT)
    {
        return Vec::new();
    }
    let at = DVec2::new(boulder.local_m.x, boulder.local_m.z);
    let (lat, lon) = geo_to_latlon(render_to_geo(grid.spec.frame().local_to_dir(at.x, at.y)));
    if !tidal_rivers::holds(grid.spec.snapshot, lat, lon) {
        return Vec::new();
    }
    // The deepest water round it is the open river.
    let depth = |way: DVec2| {
        let p = at + BESIDE_M * way;
        let water = blended_water(grid, p.x, p.y);
        if water.level_m.abs() < 0.01 {
            water.thickness_m
        } else {
            0.0
        }
    };
    (0..8)
        .map(|k| DVec2::from_angle(f64::from(k) * std::f64::consts::FRAC_PI_4))
        .map(|way| (depth(way), way))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(deep, _)| *deep >= BESIDE_DEPTH_M)
        .map(|(_, way)| baskers(half_m, way.as_vec2(), boulder.seed))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turtles_lie_on_some_broad_rocks_clear_of_one_another() {
        let mut had = 0;
        for seed in 0..1_000u32 {
            let seed = seed.wrapping_mul(0x85eb_ca6b);
            assert!(baskers(0.5, Vec2::X, seed).is_empty());
            let all = baskers(0.75, Vec2::Y, seed);
            had += usize::from(!all.is_empty());
            for (k, a) in all.iter().enumerate() {
                assert!(a.at.length() + 0.4 * a.long_m < 0.75, "{a:?}");
                // It looks out over the water.
                let ahead = Vec2::new(a.yaw.cos(), -a.yaw.sin());
                assert!(ahead.y > 0.8, "{a:?}");
                for b in &all[k + 1..] {
                    assert!(
                        a.at.distance(b.at) > 0.36 * (a.long_m + b.long_m),
                        "{a:?} {b:?}"
                    );
                }
            }
        }
        assert!((450..650).contains(&had), "{had}");
    }

    #[test]
    fn boulder_baskers_places_turtles_only_on_qualifying_tidal_river_boulders() {
        use crate::deep_time::YearsBp;
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::region::grid::{Field, RegionSpec};
        let make_grid = |lat: f64, lon: f64| {
            let res = 17u32;
            let n = (res * res) as usize;
            let mut elev = vec![0.5f32; n];
            let water = vec![0.0f32; n];
            // Deep water on the +x side of the centre.
            for z in 0..res {
                for x in (res / 2 + 1)..res {
                    elev[(z * res + x) as usize] = -2.0;
                }
            }
            let mut field = Field::dry(res, 64.0, elev, vec![[0; 4]; n]);
            field.water_level_m_mut().copy_from_slice(&water);
            RegionGrid {
                spec: RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(0.0), 0),
                inner: field.clone(),
                apron: field,
                boulders: Vec::new(),
            }
        };
        let hudson = make_grid(40.8020, -73.9840);
        let away = make_grid(40.5500, -73.9500);
        let plant = |kind, height_m, y, seed| Plant {
            kind,
            local_m: bevy_math::DVec3::new(0.0, y, 0.0),
            height_m,
            yaw: 0.0,
            seed,
            biome: crate::region::biome::BiomeClass::TemperateBroadleaf,
            era: crate::region::biome::VegetationEra::Modern,
        };
        assert!(boulder_baskers(&hudson, &plant(PlantKind::ConiferTree, 1.0, 0.0, 0)).is_empty());
        assert!(boulder_baskers(&hudson, &plant(PlantKind::Boulder, 0.5, 0.0, 0)).is_empty());
        assert!(boulder_baskers(&hudson, &plant(PlantKind::Boulder, 1.0, 1.0, 0)).is_empty());
        assert!(boulder_baskers(&hudson, &plant(PlantKind::Boulder, 1.0, 0.0, 1)).is_empty());
        assert!(boulder_baskers(&away, &plant(PlantKind::Boulder, 1.0, 0.0, 0)).is_empty());
        assert!((0..20).any(|k| {
            !boulder_baskers(&hudson, &plant(PlantKind::Boulder, 1.0, 0.0, k * 3)).is_empty()
        }));
    }
}
