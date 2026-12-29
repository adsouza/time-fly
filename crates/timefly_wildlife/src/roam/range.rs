//! The ground an animal keeps to: one shrub tile, less its trunks and rocks, its water, its
//! cleared ground and its steep places.

use bevy_math::DVec2;

/// The side of the squares the ground is looked at in (m).
const CELL_M: f64 = 2.0;
/// The steepest ground it takes (m per m), and the steepest bank one that wades does.
const STEEPEST: f64 = 0.24;
const STEEPEST_BANK: f64 = 0.45;
/// Trunks and rocks as thin as this (m) are brushed aside.
const TWIG_M: f64 = 0.05;

#[derive(Clone, Debug)]
pub struct Range {
    centre: DVec2,
    half: f64,
    /// What stands on it: each thing's place and radius (m).
    solids: Vec<(DVec2, f64)>,
    side: usize,
    /// Which squares can be walked on, row by row.
    open: Vec<bool>,
}

impl Range {
    /// The square of `half` its side about `centre`, with `solids` on it, `ground` the height of
    /// a place (m) and `barred` where nothing walks.
    pub fn new(
        centre: DVec2,
        half: f64,
        solids: Vec<(DVec2, f64)>,
        ground: impl Fn(DVec2) -> f64,
        barred: impl Fn(DVec2) -> bool,
    ) -> Self {
        Self::up_to(
            STEEPEST,
            [centre, DVec2::splat(half)],
            solids,
            ground,
            barred,
        )
    }

    /// The same for one that goes up and down the banks of a river or a lake.
    pub fn along_water(
        centre: DVec2,
        half: f64,
        solids: Vec<(DVec2, f64)>,
        ground: impl Fn(DVec2) -> f64,
        barred: impl Fn(DVec2) -> bool,
    ) -> Self {
        Self::up_to(
            STEEPEST_BANK,
            [centre, DVec2::splat(half)],
            solids,
            ground,
            barred,
        )
    }

    fn up_to(
        steepest: f64,
        [centre, half]: [DVec2; 2],
        solids: Vec<(DVec2, f64)>,
        ground: impl Fn(DVec2) -> f64,
        barred: impl Fn(DVec2) -> bool,
    ) -> Self {
        let half = half.x;
        let side = (2. * half / CELL_M).ceil() as usize;
        let corner = centre - DVec2::splat(half);
        let at = |i: usize, j: usize| corner + DVec2::new(i as f64, j as f64) * CELL_M;
        let heights: Vec<f64> = (0..=side)
            .flat_map(|j| (0..=side).map(move |i| (i, j)))
            .map(|(i, j)| ground(at(i, j)))
            .collect();
        let height = |i: usize, j: usize| heights[j * (side + 1) + i];
        let open = (0..side)
            .flat_map(|j| (0..side).map(move |i| (i, j)))
            .map(|(i, j)| {
                let four = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
                let (low, high) = four
                    .iter()
                    .map(|&(i, j)| height(i, j))
                    .fold((f64::MAX, f64::MIN), |(a, b), h| (a.min(h), b.max(h)));
                high - low <= steepest * CELL_M && !barred(at(i, j) + 0.5 * CELL_M)
            })
            .collect();
        let mut range = Self {
            centre,
            half,
            solids: Vec::new(),
            side,
            open,
        };
        range.stand(solids);
        range
    }

    /// Has only `solids` stand on it from now on.
    pub fn stand(&mut self, solids: Vec<(DVec2, f64)>) {
        let (centre, half) = (self.centre, self.half);
        self.solids = solids
            .into_iter()
            .filter(|(p, r)| *r > TWIG_M && (*p - centre).abs().max_element() < half + r)
            .collect();
    }

    pub fn centre(&self) -> DVec2 {
        self.centre
    }

    pub fn half(&self) -> f64 {
        self.half
    }

    fn open(&self, p: DVec2) -> bool {
        let q = (p - self.centre + self.half) / CELL_M;
        let inside = |v: f64| (0. ..self.side as f64).contains(&v);
        inside(q.x) && inside(q.y) && self.open[q.y as usize * self.side + q.x as usize]
    }

    /// How far (m) `p` is from the nearest thing to run into, `others` among them; below 0 inside
    /// one, or on ground it doesn't take.
    pub fn gap(&self, p: DVec2, others: &[(DVec2, f64)]) -> f64 {
        if !self.open(p) {
            return -1.;
        }
        let edge = self.half - (p - self.centre).abs().max_element();
        self.solids
            .iter()
            .chain(others)
            .map(|(s, r)| p.distance(*s) - r)
            .fold(edge, f64::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trunks_water_slopes_and_the_edge_bound_it() {
        let trunk = (DVec2::new(4., 0.), 0.5);
        let r = Range::new(
            DVec2::ZERO,
            20.,
            vec![trunk, (DVec2::new(0., 5.), 0.01)],
            |p| if p.x < -10. { -(p.x + 10.) } else { 0. },
            |p| p.y > 12.,
        );
        assert!((r.gap(DVec2::new(2., 0.), &[]) - 1.5).abs() < 1e-9);
        assert!(r.gap(DVec2::new(4., 0.2), &[]) < 0.);
        assert!(r.gap(DVec2::new(0., 5.), &[]) > 1., "a twig is no trunk");
        assert!(r.gap(DVec2::new(-14., 0.), &[]) < 0., "too steep");
        assert!(r.gap(DVec2::new(0., 14.), &[]) < 0., "water");
        assert!((r.gap(DVec2::new(18., -10.), &[]) - 2.).abs() < 1e-9);
        assert!(r.gap(DVec2::new(30., 0.), &[]) < 0.);
        let other = [(DVec2::new(0., -8.), 2.)];
        assert!(r.gap(DVec2::new(0., -9.), &other) < 0.);
    }
}
