//! Reconcile dated OHM surface evidence with the generated hydrograph before fitting built works.
use bevy_math::DVec2;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::hydrology::{lakemap, params::LOWLAND_SPEED_MS};
use timefly_core::landmarks::{canals, waterways};
use timefly_core::region::grid::{
    ECOLOGY_WATER_FADE, Field, NO_WATER_DROP_M, RIVER_NONE, RegionGrid, RegionSpec, decode_river,
};

pub(super) fn grade(grid: &mut RegionGrid) {
    if grid.inner.spacing_m() > 320. {
        return;
    }
    let water = waterways::for_region(&grid.spec);
    remove_displaced(&mut grid.inner, &water.displaced);
    for pool in water.pools.iter().filter(|p| p.reservoir) {
        fill_pool(grid, pool);
    }
    canals::grade_channels(&mut grid.inner, &water.rivers, LOWLAND_SPEED_MS[0], true);
    canals::grade_connected_channels(&mut grid.inner, &water.canals, canals::CANAL_FLOW_MPS, true);
    // Resolve banks against the already graded centreline. A sub-texel bank cannot
    // independently contribute a standing-water tap beside the same running water.
    for pool in water.pools.iter().filter(|p| !p.reservoir) {
        fill_pool(grid, pool);
    }
}

fn pixels(f: &Field, lo: f64, hi: f64) -> std::ops::Range<i32> {
    let at = |v: f64| (v + f.size_m / 2.) / f.spacing_m();
    (at(lo).ceil() as i32).clamp(0, f.res() as i32)
        ..(at(hi).floor() as i32 + 1).clamp(0, f.res() as i32)
}

fn remove_displaced(f: &mut Field, reaches: &[canals::Piece]) {
    for reach in reaches {
        for s in reach.points.windows(2) {
            let (a, b) = (s[0], s[1]);
            let ab = b - a;
            let unit = ab.normalize_or_zero();
            let pad = reach.look.width_m / 2. + 1.5 * f.spacing_m();
            let lo = a.min(b) - pad;
            let hi = a.max(b) + pad;
            for r in pixels(f, lo.y, hi.y) {
                for c in pixels(f, lo.x, hi.x) {
                    let i = r as usize * f.res() as usize + c as usize;
                    if !f.is_river(i) {
                        continue;
                    }
                    let [_, east, north, offset] = decode_river(f.river()[i]);
                    let flow = DVec2::new(east.into(), -f64::from(north)).normalize_or_zero();
                    let (x, z) = f.local_of(r as u32, c as u32);
                    let p = DVec2::new(x, z);
                    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0., 1.);
                    // Require compatible flow and a matching centreline, protecting crossing tributaries.
                    if flow.dot(unit).abs() < 0.8
                        || (p.distance(a + t * ab) - f64::from(offset.abs())).abs() > pad / 2.
                    {
                        continue;
                    }
                    f.river_mut()[i] = RIVER_NONE;
                    f.water_level_m_mut()[i] = f.elevation_m()[i] - NO_WATER_DROP_M as f32;
                }
            }
        }
    }
}

fn curated_reservoir(spec: &RegionSpec, p: DVec2) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(spec.frame().local_to_dir(p.x, p.y)));
    let map = lakemap::shipped_reservoir_map();
    map.reservoir_at(lat, lon)
        .and_then(|id| map.year(id))
        .is_some_and(|fill| fill > spec.snapshot.year())
        || lakemap::shipped_reservoir_lakes()
            .reservoir_at(lat, lon)
            .is_some()
}

/// The ground a bank polygon covers, and its width: twice area over perimeter, as for a long strip.
fn extent(rings: &[Vec<DVec2>]) -> (f64, f64) {
    let mut perimeter = 0.;
    let mut area2 = 0.;
    for (i, ring) in rings.iter().enumerate() {
        let cross: f64 = ring
            .windows(2)
            .map(|p| {
                perimeter += p[0].distance(p[1]);
                p[0].perp_dot(p[1])
            })
            .sum();
        area2 += if i == 0 { cross.abs() } else { -cross.abs() };
    }
    (0.5 * area2, area2 / perimeter.max(1.))
}

fn fill_pool(grid: &mut RegionGrid, pool: &waterways::Pool) {
    let Some(anchor) = pool.rings.first().and_then(|r| r.first()) else {
        return;
    };
    let level = pool
        .level
        .or_else(|| grid.inner.height_at(anchor.x, anchor.y))
        .or_else(|| grid.apron.height_at(anchor.x, anchor.y));
    let Some(level) = level else {
        return;
    };
    let f = &mut grid.inner;
    let (area, width) = extent(&pool.rings);
    let narrow_bank = !pool.reservoir && width < f.spacing_m();
    // A basin smaller than one texel would flood the whole of any texel it held: a mill race of
    // 140 m became a lake of 600 m.
    if !pool.reservoir && area < f.spacing_m().powi(2) {
        return;
    }
    let (min, max) = pool
        .rings
        .iter()
        .flatten()
        .map(|p| p.y)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        });
    let mut crossings = Vec::new();
    for r in pixels(f, min, max) {
        let (_, z) = f.local_of(r as u32, 0);
        crossings.clear();
        for ring in &pool.rings {
            for pair in ring.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if (a.y > z) != (b.y > z) {
                    crossings.push(a.x + (z - a.y) * (b.x - a.x) / (b.y - a.y));
                }
            }
        }
        crossings.sort_unstable_by(f64::total_cmp);
        // Even-odd fill preserves islands and holes in mapped multipolygons.
        for pair in crossings.as_chunks::<2>().0 {
            for c in pixels(f, pair[0], pair[1]) {
                let i = r as usize * f.res() as usize + c as usize;
                if narrow_bank && f.is_river(i) {
                    continue;
                }
                let (x, z) = f.local_of(r as u32, c as u32);
                if pool.reservoir && curated_reservoir(&grid.spec, DVec2::new(x, z)) {
                    continue;
                }
                let bed = f.elevation_m()[i];
                if !f.is_river(i) && bed < f.water_level_m()[i] {
                    continue;
                }
                // A riverbank polygon follows its valley. A reservoir has one shoreline datum.
                let surface = if pool.reservoir { level } else { bed };
                f.elevation_m_mut()[i] = bed.min(surface - 1.);
                f.water_level_m_mut()[i] = surface;
                f.river_mut()[i] = RIVER_NONE;
                f.ecology_mut()[i][ECOLOGY_WATER_FADE] = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::grid::encode_river;

    fn grid() -> RegionGrid {
        let field = Field::dry(21, 2000., vec![25.; 441], vec![[0; 4]; 441]);
        RegionGrid {
            spec: RegionSpec::new(
                geo_to_render(latlon_to_geo(-45., -120.)),
                YearsBp::of_year(1900),
                2,
            ),
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        }
    }

    #[test]
    fn unmapped_region_keeps_every_original_grid_layer() {
        let mut g = grid();
        let original = g.clone();
        grade(&mut g);
        assert_eq!(g, original);
    }
    #[test]
    fn reservoir_fills_its_outline_and_leaves_island_dry() {
        let mut grid = grid();
        let ring = |r: f64| {
            vec![
                DVec2::new(-r, -r),
                DVec2::new(r, -r),
                DVec2::new(r, r),
                DVec2::new(-r, r),
                DVec2::new(-r, -r),
            ]
        };
        let p = waterways::Pool {
            rings: vec![ring(700.), ring(200.)],
            level: Some(24.),
            reservoir: true,
        };
        fill_pool(&mut grid, &p);
        let wet = |c| timefly_core::terrain::drawn::field_wet(&grid.inner, DVec2::new(c, 0.));
        assert!(wet(-400.) && wet(400.));
        assert!(!wet(0.) && !wet(900.));
        assert_eq!(grid.inner.water_level_m()[10 * 21 + 14], 24.);
        assert_eq!(grid.inner.elevation_m()[10 * 21 + 14], 23.);
    }
    #[test]
    fn a_bank_narrower_than_one_texel_keeps_the_running_water_tap() {
        let mut g = grid();
        let centre = 10 * 21 + 10;
        let river = encode_river(17.5, 0.3, 0., 0.);
        g.inner.river_mut()[centre] = river;
        g.inner.water_level_m_mut()[centre] = 25.;
        let a = DVec2::new(-700., -20.);
        let b = DVec2::new(700., 20.);
        let p = waterways::Pool {
            rings: vec![vec![a, DVec2::new(b.x, a.y), b, DVec2::new(a.x, b.y), a]],
            reservoir: false,
            level: None,
        };
        fill_pool(&mut g, &p);
        assert_eq!(g.inner.river()[centre], river);
    }

    #[test]
    fn a_basin_smaller_than_one_texel_floods_none() {
        // The mill basin at Shushtar, 140 m by 210 m, held one point of the grid.
        let mut g = grid();
        let dry = g.clone();
        let [a, b] = [DVec2::new(-45., -45.), DVec2::new(45., 45.)];
        let p = waterways::Pool {
            rings: vec![vec![a, DVec2::new(b.x, a.y), b, DVec2::new(a.x, b.y), a]],
            reservoir: false,
            level: None,
        };
        fill_pool(&mut g, &p);
        assert_eq!(g, dry);
    }

    #[test]
    fn tiffany_pond_stops_impounding_at_the_dated_dam_removal() {
        for (year, wet) in [(1799, false), (1800, true), (2016, true), (2017, false)] {
            let mut g = grid();
            g.spec = RegionSpec::new(
                geo_to_render(latlon_to_geo(42.1238, -70.808954)),
                YearsBp::of_year(year),
                2,
            );
            for p in waterways::for_region(&g.spec)
                .pools
                .iter()
                .filter(|p| p.reservoir)
            {
                fill_pool(&mut g, p);
            }
            assert_eq!(
                timefly_core::terrain::drawn::field_wet(&g.inner, DVec2::ZERO),
                wet,
                "{year}"
            );
        }
    }
    #[test]
    fn displacement_leaves_crossing_tributary_and_standing_water_intact() {
        let mut f = grid().inner;
        let i = 10 * 21 + 10;
        f.river_mut()[i] = encode_river(20., 0.8, 0., 0.);
        f.river_mut()[i + 1] = encode_river(20., 0., 0.8, 0.);
        f.water_level_m_mut()[i..=i + 2].fill(30.);
        let reach = canals::Piece {
            reach: "w1".into(),
            look: canals::Look {
                state: canals::State::Water,
                width_m: 35.,
                depth_m: 1.,
                level_m: None,
                embanked: false,
                painted: false,
                fields_m: 0.0,
                caption: String::new(),
            },
            points: vec![DVec2::new(-600., 0.), DVec2::new(600., 0.)],
            half_widths: Vec::new(),
        };
        remove_displaced(&mut f, &[reach]);
        assert!(!f.is_river(i) && f.water_level_m()[i] < f.elevation_m()[i]);
        assert!(f.is_river(i + 1));
        assert_eq!(f.water_level_m()[i + 2], 30.);
    }
}
