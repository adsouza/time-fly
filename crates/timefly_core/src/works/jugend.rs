//! Surveyed valley around the Jugend ridge. The coarse Alpine terrain stands above the
//! castle and the Pöllat, so a narrow channel alone cuts an isolated hole around the castle.
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::grid::RegionGrid;
use bevy_math::DVec2;

const N: usize = 73;
const STEP_M: f64 = 50.;
const HALF_M: f64 = 1800.;
const HEIGHTS: &[u8; N * N * 2] =
    include_bytes!("../../../../data/landmarks/sites/jugend-heights.bin");
const LAT: f64 = 47.55756;
const LON: f64 = 10.74951;

/// The WGS84 survey in its east/north tangent plane; elevations in metres.
fn height(east: f64, north: f64) -> f64 {
    let grid = |x: f64| ((x + HALF_M) / STEP_M).clamp(0., (N - 1) as f64);
    let x = grid(east);
    let y = grid(north);
    let i = (x.floor() as usize).min(N - 2);
    let j = (y.floor() as usize).min(N - 2);
    let sample = |i: usize, j: usize| {
        let p = (j * N + i) * 2;
        f64::from(i16::from_le_bytes([HEIGHTS[p], HEIGHTS[p + 1]]))
    };
    let tx = x - i as f64;
    let ty = y - j as f64;
    let lerp = |a, b, t| a + (b - a) * t;
    lerp(
        lerp(sample(i, j), sample(i + 1, j), tx),
        lerp(sample(i, j + 1), sample(i + 1, j + 1), tx),
        ty,
    )
}

pub(super) fn grade(grid: &mut RegionGrid) {
    if grid.spec.snapshot.0 > crate::region::fine_relief::FINE_RELIEF_MAX_YEARS {
        return;
    }
    let frame = grid.spec.frame();
    let local = |lat, lon| {
        frame
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .map(|(x, z)| DVec2::new(x, z))
    };
    let Some(centre) = local(LAT, LON) else {
        return;
    };
    let half = grid.inner.size_m * 0.5;
    let reach = HALF_M * std::f64::consts::SQRT_2;
    if centre.abs().max_element() > half + reach {
        return;
    }
    let Some(north) = local(LAT + 0.001, LON).map(|n| (n - centre).normalize()) else {
        return;
    };
    let east = north.perp();
    let n = grid.inner.res() as usize;
    let step = grid.inner.size_m / (n - 1) as f64;
    let ix = |x: f64| ((x + half) / step).floor().clamp(0., (n - 1) as f64) as usize;
    for row in ix(centre.y - reach)..=ix(centre.y + reach + step) {
        for col in ix(centre.x - reach)..=ix(centre.x + reach + step) {
            let v = DVec2::new(col as f64 * step - half, row as f64 * step - half) - centre;
            let (e, north_m) = (v.dot(east), v.dot(north));
            let edge = HALF_M - e.abs().max(north_m.abs());
            if edge <= 0. {
                continue;
            }
            let i = row * n + col;
            if grid.inner.is_river(i)
                || grid.inner.elevation_m()[i] <= grid.inner.water_level_m()[i]
            {
                continue;
            }
            let t = (edge / 450.).min(1.);
            let w = t * t * (3. - 2. * t);
            let old = grid.inner.elevation_m()[i] as f64;
            grid.inner.elevation_m_mut()[i] = (old + (height(e, north_m) - old) * w) as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn survey_holds_the_castle_above_the_pollat() {
        let castle = height(0., 0.);
        assert!((castle - 966.).abs() < 5.);
        assert!(height(150., -50.) < castle - 25.);
        assert!(height(0., -700.) > castle);
    }
}
