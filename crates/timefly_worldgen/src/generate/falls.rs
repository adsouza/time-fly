//! Lays the surveyed ground of the great waterfalls ([`timefly_core::falls`]) into the regions that
//! hold them: cliff, river above and river below, over whatever the fields have there.
//! [`super::city_ground`] lays the hilly cities' ground the same way, before them, and Central Park's
//! hills ([`timefly_core::landmarks::park_ground`]) come last.

use bevy_math::DVec2;
use timefly_core::deep_time::YearsBp;
use timefly_core::falls::made::{Land, River};
use timefly_core::falls::{self, Falls};
use timefly_core::landmarks::{self, park_ground};
use timefly_core::region::BLEND_APRON_TEXELS;
use timefly_core::region::falls_ground::{FallsGround, FallsPatch};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{blended_height_m, blended_water, fields_height_m};
use timefly_core::work::Checkpoint;
use timefly_core::works::MAX_GRADED_STEP_M;

/// Up to this many years ago the fields' ground is today's, to the metre. Before that the sea's
/// level and the ice's weight have moved it, and a patch moves with the ground round it...
pub(super) const SAME_GROUND_YEARS: f64 = 3_000.0;
/// ...where the two differ by more (m) than the fields' smoothing accounts for.
const MOVED_M: f32 = 6.0;
/// Half the width (m) of the widest river over a listed falls: standing water's is without end.
const WIDEST_RIVER_M: f32 = 600.0;
/// Water of at least this half-width (m) beside a listed falls' river stays as it is.
const BROAD_M: f32 = 60.0;

/// Lays every falls that runs at the grid's date and lies in the part of the field drawn alone.
pub(super) async fn lay(grid: &mut RegionGrid, checkpoint: &mut impl Checkpoint) {
    if grid.inner.spacing_m() > MAX_GRADED_STEP_M {
        return;
    }
    let basis = grid.spec.frame().basis();
    // The falls' patches come first: `falls::standing` counts on it.
    let cities = grid.inner.falls().patches().to_vec();
    let mut patches = Vec::new();
    for falls in falls::all() {
        if !within(grid, &basis, falls) {
            continue;
        }
        checkpoint.checkpoint().await;
        let moved = |places: &[([f32; 2], f32)]| moved_m(grid, places, grid.spec.snapshot);
        patches.extend(
            (falls.ground(grid.spec.snapshot, &basis, &Fields(grid), moved)).unwrap_or_default(),
        );
    }
    patches.extend(cities);
    // Last: a falls is found by its place among the patches (`falls::standing`).
    patches.extend(park_hills(grid));
    grid.inner.set_falls(FallsGround::new(patches));
}

/// Central Park's hills over its level pad, while there is a park.
fn park_hills(grid: &RegionGrid) -> Option<FallsPatch> {
    let standing = landmarks::for_region_in(landmarks::table::shipped(), &grid.spec);
    let park = standing.iter().find(|l| l.entry.id == park_ground::PARK)?;
    let level = |p: DVec2| fields_height_m(grid, p.x, p.y);
    Some(park_ground::patch(park, level))
}

/// Whether all of a falls' patches lie in the part of the inner field that is drawn alone.
fn within(grid: &RegionGrid, basis: &FrameBasis, falls: &Falls) -> bool {
    let edge = grid.inner.size_m / 2.0 - BLEND_APRON_TEXELS * grid.apron.spacing_m();
    falls.patches.iter().all(|p| {
        let reach = p.reach_m();
        p.place(basis)
            .is_some_and(|(c, _)| c.into_iter().all(|m| m.abs() + reach < edge))
    })
}

/// How far (m) the fields' ground has moved since the survey: the middle of the differences at
/// `places`, each with its surveyed height.
fn moved_m(grid: &RegionGrid, places: &[([f32; 2], f32)], age: YearsBp) -> f32 {
    if age.0 <= SAME_GROUND_YEARS {
        return 0.0;
    }
    middle_shift_m(grid, places.iter().copied())
}

/// The region's own ground and rivers, which the listed falls are made from.
struct Fields<'a>(&'a RegionGrid);

impl Land for Fields<'_> {
    fn height_m(&self, [x, z]: [f32; 2]) -> f32 {
        blended_height_m(self.0, f64::from(x), f64::from(z))
    }

    fn river(&self, [x, z]: [f32; 2]) -> Option<River> {
        let water = blended_water(self.0, f64::from(x), f64::from(z));
        let is_river =
            water.thickness_m > 0.0 && water.ribbon_m > 0.0 && water.half_width_m < WIDEST_RIVER_M;
        is_river.then_some(River {
            level_m: water.level_m,
            half_width_m: water.half_width_m,
            inside_m: water.ribbon_m,
        })
    }

    fn lake_m(&self, [x, z]: [f32; 2]) -> Option<f32> {
        let water = blended_water(self.0, f64::from(x), f64::from(z));
        let broad = water.thickness_m > 0.0 && water.half_width_m > BROAD_M;
        broad.then_some(water.level_m)
    }
}

/// How far (m) the blended ground stands over surveyed heights in the middle of `places`: 0 where
/// that is no more than its smoothing.
pub(super) fn middle_shift_m(
    grid: &RegionGrid,
    places: impl Iterator<Item = ([f32; 2], f32)>,
) -> f32 {
    let mut differences: Vec<f32> = places
        .map(|([x, z], h)| blended_height_m(grid, f64::from(x), f64::from(z)) - h)
        .collect();
    let middle = differences.len() / 2;
    if differences.is_empty() {
        return 0.0;
    }
    let (_, moved, _) = differences.select_nth_unstable_by(middle, f32::total_cmp);
    if moved.abs() < MOVED_M { 0.0 } else { *moved }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::Vec3;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::grid::{Field, RegionSpec};

    fn region(falls: &Falls, years: f64, ground: f32) -> RegionGrid {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(falls.lat, falls.lon)),
            YearsBp(years),
            1,
        );
        let field = Field::dry(
            129,
            40_000.0,
            vec![ground; 129 * 129],
            vec![[0; 4]; 129 * 129],
        );
        RegionGrid {
            spec,
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        }
    }

    fn laid(id: &str, years: f64, ground: f32) -> RegionGrid {
        let falls = falls::all().iter().find(|f| f.id == id).expect("a falls");
        let mut grid = region(falls, years, ground);
        futures_lite::future::block_on(lay(&mut grid, &mut ()));
        grid
    }

    #[test]
    fn a_region_holds_the_cliff_of_its_falls() {
        let grid = laid("kaieteur", 0.0, 440.0);
        assert_eq!(grid.inner.falls().patches().len(), 1);
        let (x, z) = (0.0, 0.0);
        let near: Vec<f64> = (-20..20)
            .map(|k| f64::from(blended_height_m(&grid, x, z + f64::from(k) * 10.0)))
            .collect();
        let (low, high) = near
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), &h| (a.min(h), b.max(h)));
        assert!(high - low > 200.0, "{low} to {high}");
    }

    #[test]
    fn older_ground_carries_the_falls_with_it() {
        let height = |years: f64, ground: f32| {
            laid("victoria", years, ground).inner.falls().patches()[0].base_m
        };
        let now = height(0.0, 890.0);
        assert_eq!(height(0.0, 930.0), now, "today's survey stands as it is");
        let moved = height(10_000.0, 930.0) - now;
        assert!((30.0..50.0).contains(&moved), "{moved}");
    }

    #[test]
    fn no_falls_before_its_river() {
        assert!(laid("niagara", 21_000.0, 170.0).inner.falls().is_empty());
        assert!(!laid("niagara", 11_995.0, 170.0).inner.falls().is_empty());
    }

    #[test]
    fn central_park_has_its_hills_while_there_is_a_park() {
        let park = |year: i32| {
            let entries = &landmarks::table::shipped().entries;
            let entry = entries.iter().find(|e| e.id == park_ground::PARK).unwrap();
            let [lat, lon] = entry.anchor;
            let spec = RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                YearsBp::of_year(year),
                1,
            );
            let flat = vec![20.0; 129 * 129];
            let field = Field::dry(129, 40_000.0, flat, vec![[0; 4]; 129 * 129]);
            let mut grid = RegionGrid {
                spec,
                inner: field.clone(),
                apron: field,
                boulders: Vec::new(),
            };
            futures_lite::future::block_on(lay(&mut grid, &mut ()));
            grid
        };
        let grid = park(2026);
        let standing = landmarks::for_region_in(landmarks::table::shipped(), &grid.spec);
        let placed = standing.iter().find(|l| l.entry.id == park_ground::PARK);
        let height = |u: f64, v: f64| {
            let p = placed.unwrap().point(u, v);
            blended_height_m(&grid, p.x, p.y)
        };
        let blockhouse = park_ground::hill_m([1951.0, -180.0]);
        assert!((height(1951.0, -180.0) - 20.0 - blockhouse).abs() < 0.1);
        assert!((height(0.0, 414.0) - 20.0).abs() < 0.1);
        assert!(grid.inner.falls().patches().iter().all(|p| p.land));
        assert!(park(1850).inner.falls().is_empty());
    }

    /// Level ground round the park, graded for its sights and with its hills.
    fn graded_park(year: i32) -> RegionGrid {
        let entries = &landmarks::table::shipped().entries;
        let entry = entries.iter().find(|e| e.id == park_ground::PARK).unwrap();
        let [lat, lon] = entry.anchor;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            1,
        );
        let flat = vec![20.0; 129 * 129];
        let field = Field::dry(129, 40_000.0, flat, vec![[0; 4]; 129 * 129]);
        let mut grid = RegionGrid {
            spec,
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        };
        timefly_core::works::grade(&mut grid, &|_, _| false);
        futures_lite::future::block_on(lay(&mut grid, &mut ()));
        grid
    }

    #[test]
    fn central_park_s_sights_stand_among_its_hills() {
        let grid = graded_park(2026);
        let standing = landmarks::for_region_in(landmarks::table::shipped(), &grid.spec);
        let find = |id: &str| standing.iter().find(|l| l.entry.id == id).unwrap();
        let height = |p: DVec2| blended_height_m(&grid, p.x, p.y) - 20.0;
        // The Mall, on the hill behind it, doesn't fill the way under Bethesda Terrace.
        let terrace = find("central-park-bethesda-terrace");
        for u in [-60.0, -40.0, -20.0, 0.0, 40.0] {
            assert!((height(terrace.point(u, 0.0)) + 0.1).abs() < 0.05, "{u}");
        }
        // The Blockhouse has level ground, and its hill falls away close by.
        let blockhouse = find("central-park-blockhouse");
        let top = height(blockhouse.centre);
        assert!((height(blockhouse.point(10.0, 10.0)) - top).abs() < 0.05);
        let near = blockhouse.point(41.0, 0.0);
        let hill = park_ground::over(find(park_ground::PARK), near);
        assert!((height(near) - hill).abs() < 0.1 && top - hill > 5.0);
    }

    #[test]
    fn no_rock_of_central_park_hangs_over_the_ground_of_a_sight() {
        for year in [1900, 1929, 1974, 2026] {
            let grid = graded_park(year);
            let standing = landmarks::for_region_in(landmarks::table::shipped(), &grid.spec);
            let park = standing.iter().find(|l| l.entry.id == park_ground::PARK);
            let park = park.unwrap();
            for at in park_ground::ROCKS.cells() {
                let quad = park_ground::ROCKS.quad(at).unwrap();
                let mid = quad.iter().sum::<Vec3>() / 4.0;
                let here = [mid.x, mid.z];
                let p = park.point(f64::from(mid.x), f64::from(mid.z));
                let ground = blended_height_m(&grid, p.x, p.y) - 20.0;
                let gap = park_ground::hill_m(here) - ground;
                let sides = park_ground::sides_m(here);
                assert!(gap < sides.max(0.6), "{year} {here:?}: {gap} over {sides}");
            }
        }
    }
}
