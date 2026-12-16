//! Tidal creeks: sea channels too narrow for the wind to raise waves on (a delta's creeks, a
//! lagoon's channels, a narrow strait). Their water runs with the tide between its banks rather
//! than lapping at them like a beach, so they carry a tide toward wider water, as a river's
//! tidal mouth does (`estuaries`). Swell runs into an inlet's mouth, so the current eases in
//! over its first [`CREEK_SHELTER_M`] from the open water, and a short cove keeps its surf.
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use timefly_core::region::grid::{Field, RIVER_NONE};

/// Sea channels up to about this half-width (m) are creeks: the current eases out between
/// this and [`CREEK_HALF_WIDTH_M`]`[1]`, so channels under about 1 km across flow and wider
/// water (the Indus's main channel, fjords, bays) keeps its waves.
pub const CREEK_HALF_WIDTH_M: [f64; 2] = [400., 600.];
/// A creek's current eases in between these distances (m) along it from the open water.
pub const CREEK_SHELTER_M: [f64; 2] = [500., 2000.];
/// Fields with texels coarser than this (m), the apron's, draw no creeks: a texel is already
/// wider than a creek, and the apron is too far off to see the swash.
pub const CREEK_MAX_TEXEL_M: f64 = 400.;

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Standing sea at a texel: its water at the sea's level (every era's heights put the sea at
/// 0 m), over ground below it, and no river.
pub fn sea_mask(field: &Field) -> Vec<bool> {
    let n = field.res() as usize;
    (0..n * n)
        .map(|i| {
            field.water_level_m()[i] == 0.
                && field.elevation_m()[i] < 0.
                && field.river_at(i) == RIVER_NONE
        })
        .collect()
}

/// Each sea texel's distance (texels) to the nearest texel that is not sea, by a two-pass
/// chamfer (1 along an axis, √2 on a diagonal): 1 beside the shore. Outside the field counts as
/// neither. Not sea: 0.
pub fn shore_distance(sea: &[bool], n: usize) -> Vec<f32> {
    const D: f32 = std::f32::consts::SQRT_2;
    let mut d: Vec<f32> = sea.iter().map(|&s| if s { f32::MAX } else { 0. }).collect();
    let relax = |d: &mut Vec<f32>, i: usize, j: usize, w: f32| {
        if d[j] + w < d[i] {
            d[i] = d[j] + w;
        }
    };
    for r in 0..n {
        for c in 0..n {
            let i = r * n + c;
            if c > 0 {
                relax(&mut d, i, i - 1, 1.);
            }
            if r > 0 {
                relax(&mut d, i, i - n, 1.);
                if c > 0 {
                    relax(&mut d, i, i - n - 1, D);
                }
                if c + 1 < n {
                    relax(&mut d, i, i - n + 1, D);
                }
            }
        }
    }
    for r in (0..n).rev() {
        for c in (0..n).rev() {
            let i = r * n + c;
            if c + 1 < n {
                relax(&mut d, i, i + 1, 1.);
            }
            if r + 1 < n {
                relax(&mut d, i, i + n, 1.);
                if c + 1 < n {
                    relax(&mut d, i, i + n + 1, D);
                }
                if c > 0 {
                    relax(&mut d, i, i + n - 1, D);
                }
            }
        }
    }
    d
}

/// The largest of `v` within `k` texels (a square window) of texel `i`.
fn window_max(v: &[f32], n: usize, k: usize, i: usize) -> f32 {
    let (r, c) = (i / n, i % n);
    let cols = c.saturating_sub(k)..=(c + k).min(n - 1);
    (r.saturating_sub(k)..=(r + k).min(n - 1))
        .flat_map(|rr| cols.clone().map(move |cc| v[rr * n + cc]))
        .fold(0., f32::max)
}

/// How much of a creek each sea texel is (0 to 1) by its channel's half-width: the largest
/// shore distance within [`CREEK_HALF_WIDTH_M`]`[1]` of it, less half a texel (a one-texel
/// creek is half a texel either side of its centre).
pub fn narrowness(sea: &[bool], n: usize, step_m: f64) -> Vec<f32> {
    let reach = (CREEK_HALF_WIDTH_M[1] / step_m).ceil() as usize + 1;
    let shore = shore_distance(sea, n);
    let [a, b] = CREEK_HALF_WIDTH_M;
    let half_m = |d: f32| (f64::from(d) - 0.5) * step_m;
    (0..n * n)
        .map(|i| {
            // Only water this near its shore can lie in a creek; the window is then cheap.
            if !sea[i] || half_m(shore[i]) >= b {
                return 0.;
            }
            (1. - smoothstep(a, b, half_m(window_max(&shore, n, reach, i)))) as f32
        })
        .collect()
}

#[derive(PartialEq)]
struct Visit(f32, usize);
impl Eq for Visit {}
impl Ord for Visit {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}
impl PartialOrd for Visit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The eight neighbours of texel `i` inside the field, with their step lengths (texels).
fn neighbours(i: usize, n: usize) -> impl Iterator<Item = (usize, f32)> {
    let (r, c) = ((i / n) as isize, (i % n) as isize);
    (-1isize..=1)
        .flat_map(move |dr| (-1isize..=1).map(move |dc| (dr, dc)))
        .filter(|&d| d != (0, 0))
        .filter_map(move |(dr, dc)| {
            let (rr, cc) = (r + dr, c + dc);
            let inside = (0..n as isize).contains(&rr) && (0..n as isize).contains(&cc);
            let w = if dr != 0 && dc != 0 {
                std::f32::consts::SQRT_2
            } else {
                1.
            };
            inside.then_some(((rr * n as isize + cc) as usize, w))
        })
}

/// Each creek texel's distance (texels) along the creeks to the open water (sea that is no
/// creek, at 0): `f32::INFINITY` where no creek leads there, and on land.
pub fn distance_to_open(sea: &[bool], narrow: &[f32], n: usize) -> Vec<f32> {
    let mut dist = vec![f32::INFINITY; n * n];
    let mut heap = BinaryHeap::new();
    for i in 0..n * n {
        if sea[i] && narrow[i] == 0. {
            dist[i] = 0.;
            // Only open water beside a creek starts a path.
            if neighbours(i, n).any(|(j, _)| narrow[j] > 0.) {
                heap.push(Visit(0., i));
            }
        }
    }
    while let Some(Visit(d, i)) = heap.pop() {
        if d > dist[i] {
            continue;
        }
        for (j, w) in neighbours(i, n) {
            if narrow[j] > 0. && d + w < dist[j] {
                dist[j] = d + w;
                heap.push(Visit(d + w, j));
            }
        }
    }
    dist
}

/// The downhill direction of `dist` at texel `i` (toward the open water), by central
/// differences over the texels with a distance (one-sided at the others); None where flat.
fn downhill(dist: &[f32], n: usize, i: usize) -> Option<[f64; 2]> {
    let (r, c) = (i / n, i % n);
    let at = |rr: usize, cc: usize| Some(dist[rr * n + cc]).filter(|d| d.is_finite());
    let slope = |lo: Option<f32>, hi: Option<f32>, mid: f32| match (lo, hi) {
        (Some(a), Some(b)) => f64::from(b - a) / 2.,
        (Some(a), None) => f64::from(mid - a),
        (None, Some(b)) => f64::from(b - mid),
        (None, None) => 0.,
    };
    let mid = dist[i];
    let gx = slope(
        (c > 0).then(|| at(r, c - 1)).flatten(),
        (c + 1 < n).then(|| at(r, c + 1)).flatten(),
        mid,
    );
    let gz = slope(
        (r > 0).then(|| at(r - 1, c)).flatten(),
        (r + 1 < n).then(|| at(r + 1, c)).flatten(),
        mid,
    );
    let len = gx.hypot(gz);
    (len > 1e-6).then(|| [-gx / len, -gz / len])
}

/// Each creek texel's tide: (texel index, current 0 to 1, unit direction toward the open
/// water, region +x, +z). Its current is its narrowness, eased in over [`CREEK_SHELTER_M`]
/// from the open water; none in creeks that never reach open water inside the field.
pub fn creek_tides(field: &Field) -> Vec<(usize, f64, [f64; 2])> {
    let step = field.spacing_m();
    if step > CREEK_MAX_TEXEL_M {
        return Vec::new();
    }
    let n = field.res() as usize;
    let sea = sea_mask(field);
    let narrow = narrowness(&sea, n, step);
    let dist = distance_to_open(&sea, &narrow, n);
    let [a, b] = CREEK_SHELTER_M;
    (0..n * n)
        .filter(|&i| narrow[i] > 0. && dist[i].is_finite())
        .filter_map(|i| {
            let current = f64::from(narrow[i]) * smoothstep(a, b, f64::from(dist[i]) * step);
            let dir = downhill(&dist, n, i)?;
            (current > 0.).then_some((i, current, dir))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field `n` texels square of `step` m: sea (−10 m, at the sea's level) where `wet`, land
    /// (+5 m) elsewhere.
    fn field(n: u32, step: f64, wet: impl Fn(usize, usize) -> bool) -> Field {
        let n_us = n as usize;
        let elevation = (0..n_us * n_us)
            .map(|i| if wet(i / n_us, i % n_us) { -10. } else { 5. })
            .collect();
        let mut f = Field::dry(
            n,
            step * f64::from(n - 1),
            elevation,
            vec![[0; 4]; n_us * n_us],
        );
        f.water_level_m_mut().fill(0.);
        f
    }

    #[test]
    fn shore_distance_counts_texels_to_land() {
        // A sea three texels wide between land columns 0 and 4.
        let sea: Vec<bool> = (0..25).map(|i| (1..4).contains(&(i % 5))).collect();
        let d = shore_distance(&sea, 5);
        assert_eq!(&d[10..15], &[0., 1., 2., 1., 0.]);
    }

    /// A creek 300 m wide winding from open sea into the land flows out to the sea along its
    /// length, its current easing in from the sea; the open sea and a wide channel keep their
    /// waves (no tide), and a creek cut off from the sea carries none.
    #[test]
    fn narrow_channels_flow_toward_open_water_and_wide_ones_do_not() {
        let n = 101;
        let step = 100.;
        // Open sea in rows 0–19; a creek 3 texels wide down column 50 from row 20 to 90; a
        // channel 20 texels (2 km) wide down columns 10–29; a cut-off pool at columns 80–82.
        let f = field(n, step, |r, c| {
            r < 20
                || ((49..=51).contains(&c) && r <= 90)
                || ((10..30).contains(&c) && r <= 90)
                || ((80..=82).contains(&c) && (40..=60).contains(&r))
        });
        let tides = creek_tides(&f);
        let at = |r: usize, c: usize| tides.iter().find(|t| t.0 == r * n as usize + c);
        // Deep in the creek: full current, flowing north (−z, toward row 0).
        let (_, current, dir) = at(70, 50).expect("creek flows");
        assert!(*current > 0.99, "{current}");
        assert!(dir[1] < -0.95, "{dir:?}");
        // Near its mouth the swell still runs in: less current.
        let near = at(22, 50).map_or(0., |t| t.1);
        assert!(near < 0.5 * current, "{near}");
        // Open sea, the wide channel and the cut-off pool: none.
        for (r, c) in [(5, 50), (60, 20), (50, 81)] {
            assert!(at(r, c).is_none(), "({r}, {c})");
        }
    }

    #[test]
    fn coarse_fields_draw_no_creeks() {
        let f = field(21, 1000., |_, c| c == 10);
        assert!(creek_tides(&f).is_empty());
    }
}
