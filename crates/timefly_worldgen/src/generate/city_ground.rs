//! Lays the surveyed hills of the hilly cities ([`timefly_core::city_ground`]) into the regions that
//! hold them. The shore and the lakes stay the fields' own: the survey takes the ground over from
//! a few steps inland, so no water moves.

use timefly_core::city_ground;
use timefly_core::hydrology::coastmask;
use timefly_core::region::falls_ground::{FallsGround, FallsPatch};
use timefly_core::region::fine_relief::FINE_RELIEF_MAX_YEARS;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::drawn::field_wet;
use timefly_core::work::Checkpoint;
use timefly_core::works::{MAX_GRADED_STEP_M, inland_wet};

use super::falls::{SAME_GROUND_YEARS, middle_shift_m};

/// How far (m) inland the survey starts to take the ground over, and has all of it.
const SHORE_M: [f64; 2] = [15.0, 80.0];
/// The same from a lake or a river, in nodes.
const LAKE_NODES: [f64; 2] = [1.0, 5.0];
/// How many nodes apart the wet ground is looked for.
const WET_STRIDE: usize = 2;
/// In an older region the ground's shift is told from every so many nodes, over the low ground,
/// whose heights the survey and the fields read alike.
const SHIFT_STRIDE: usize = 97;
const LOW_M: std::ops::Range<f32> = 5.0..60.0;

/// Lays every city whose middle the inner field holds.
pub(super) async fn lay(grid: &mut RegionGrid, checkpoint: &mut impl Checkpoint) {
    let age = grid.spec.snapshot.0;
    if grid.inner.spacing_m() > MAX_GRADED_STEP_M || age > FINE_RELIEF_MAX_YEARS {
        return;
    }
    let basis = grid.spec.frame().basis();
    let half = grid.inner.size_m / 2.0;
    let mut patches = Vec::new();
    for city in city_ground::all() {
        let inside = |(c, _): ([f64; 2], f64)| c.into_iter().all(|m| m.abs() < half);
        if !city.patch.place(&basis).is_some_and(inside) {
            continue;
        }
        checkpoint.checkpoint().await;
        let Some(mut patch) = city.ground(&basis) else {
            continue;
        };
        checkpoint.checkpoint().await;
        let lakes = lakes(grid, &patch, checkpoint).await;
        let year = grid.spec.snapshot.year();
        let columns = patch.columns as usize;
        for j in 0..patch.rows as usize {
            for i in 0..columns {
                let [x, z] = patch.node_at(i, j).map(f64::from);
                let k = j * columns + i;
                // Off the surveyed shores, the ground over the sea.
                let shore = coastmask::fine_land_m(basis.local_to_dir(x, z), year)
                    .map_or(1.0, |m| ramp(SHORE_M, m));
                let share = shore.min(ramp(LAKE_NODES, f64::from(lakes[k])));
                patch.nodes[k][1] = share as f32;
            }
            checkpoint.checkpoint().await;
        }
        if age > SAME_GROUND_YEARS {
            let low = (patch.nodes.iter().enumerate())
                .step_by(SHIFT_STRIDE)
                .filter(|(_, n)| n[1] >= 1.0 && LOW_M.contains(&n[0]))
                .map(|(k, n)| (patch.node_at(k % columns, k / columns), n[0]));
            let shift = middle_shift_m(grid, low);
            patch.raise(shift);
        }
        patches.push(patch);
    }
    if !patches.is_empty() {
        grid.inner.set_falls(FallsGround::new(patches));
    }
}

/// 0 up to the first of `edges` and 1 from the second, smooth between.
fn ramp([from, to]: [f64; 2], at: f64) -> f64 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How many nodes each node lies from the lakes and rivers the fields draw, up to a few.
async fn lakes(
    grid: &RegionGrid,
    patch: &FallsPatch,
    checkpoint: &mut impl Checkpoint,
) -> Vec<f32> {
    let (columns, rows) = (patch.columns as usize, patch.rows as usize);
    let far = LAKE_NODES[1] as f32 + 1.0;
    let mut away = vec![far; columns * rows];
    let reach = far.ceil() as usize + WET_STRIDE;
    for j in (0..rows).step_by(WET_STRIDE) {
        for i in (0..columns).step_by(WET_STRIDE) {
            let [x, z] = patch.node_at(i, j).map(f64::from);
            if !inland_wet(&grid.inner, (x, z).into(), &field_wet) {
                continue;
            }
            for row in j.saturating_sub(reach)..(j + reach + 1).min(rows) {
                for column in i.saturating_sub(reach)..(i + reach + 1).min(columns) {
                    let d = (row as f32 - j as f32).hypot(column as f32 - i as f32);
                    let node = &mut away[row * columns + column];
                    *node = node.min((d - 1.0).max(0.0));
                }
            }
        }
        checkpoint.checkpoint().await;
    }
    away
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::grid::{Field, RegionSpec};
    use timefly_core::terrain::blended_height_m;

    /// San Francisco on level ground, `ground` high, with a lake where `lake` is.
    fn laid(years: f64, ground: f32, lake: Option<[f64; 2]>) -> (RegionGrid, FrameAt) {
        let centre = geo_to_render(latlon_to_geo(37.76, -122.44));
        let spec = RegionSpec::new(centre, YearsBp(years), 1);
        let n = 257;
        let field = Field::dry(
            n,
            75_000.0,
            vec![ground; 257 * 257],
            vec![[0; 4]; 257 * 257],
        );
        let mut grid = RegionGrid {
            spec,
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        };
        let at = FrameAt(grid.spec.frame().basis());
        if let Some(lake) = lake {
            let [x, z] = at.local(lake);
            for i in timefly_core::terrain::taps(&grid.inner, x, z).0 {
                grid.inner.water_level_m_mut()[i] = ground + 2.0;
            }
        }
        futures_lite::future::block_on(lay(&mut grid, &mut ()));
        (grid, at)
    }

    struct FrameAt(timefly_core::region::frame::FrameBasis);

    impl FrameAt {
        fn local(&self, [lat, lon]: [f64; 2]) -> [f64; 2] {
            let (x, z) = self
                .0
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            [x, z]
        }

        fn height(&self, grid: &RegionGrid, place: [f64; 2]) -> f32 {
            let [x, z] = self.local(place);
            blended_height_m(grid, x, z)
        }
    }

    const NOB_HILL: [f64; 2] = [37.7936, -122.4151];

    #[test]
    fn a_hill_stands_over_the_fields_ground_and_the_bay_keeps_its_own() {
        let (grid, at) = laid(0.0, 20.0, None);
        assert!((at.height(&grid, NOB_HILL) - 113.0).abs() < 4.0);
        // Off the Embarcadero.
        assert_eq!(at.height(&grid, [37.8000, -122.3900]), 20.0);
    }

    #[test]
    fn a_lake_keeps_the_ground_round_it() {
        let (grid, at) = laid(0.0, 20.0, Some(NOB_HILL));
        assert_eq!(at.height(&grid, NOB_HILL), 20.0);
    }

    #[test]
    fn older_ground_carries_the_hills_with_it_and_deep_time_has_none() {
        let hill = |years: f64, ground: f32| {
            let (grid, at) = laid(years, ground, None);
            at.height(&grid, NOB_HILL)
        };
        assert_eq!(hill(0.0, 20.0), hill(0.0, 60.0));
        assert!(hill(10_000.0, 60.0) > hill(10_000.0, 20.0) + 30.0);
        assert_eq!(hill(66e6, 60.0), 60.0);
    }
}
