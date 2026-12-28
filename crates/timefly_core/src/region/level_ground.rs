//! The small level grounds laid into sloping land, thousands to a region: today, the mapped courts
//! ([`crate::settlement::city::level_courts`]).
//!
//! They are [`GroundFeature`]s, but kept apart from the grid's others, which every reading of the
//! ground walks whole: here a table of cells finds the few near a point.

use super::ground_feature::GroundFeature;

/// The side (m) of the table's cells.
const CELL_M: f64 = 64.0;

/// Level grounds and the cells their reach touches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelGround {
    pads: Vec<GroundFeature>,
    /// `(cell, index into pads)`, sorted.
    cells: Vec<([i32; 2], u32)>,
}

fn cell(m: f64) -> i32 {
    (m / CELL_M).floor() as i32
}

impl LevelGround {
    pub fn new(pads: Vec<GroundFeature>) -> LevelGround {
        let mut cells = Vec::new();
        for (k, pad) in pads.iter().enumerate() {
            let reach = f64::from(pad.reach());
            let [x, z] = pad.centre.map(f64::from);
            for row in cell(z - reach)..=cell(z + reach) {
                for col in cell(x - reach)..=cell(x + reach) {
                    cells.push(([row, col], k as u32));
                }
            }
        }
        cells.sort_unstable();
        LevelGround { pads, cells }
    }

    pub fn pads(&self) -> &[GroundFeature] {
        &self.pads
    }

    /// The grounds whose reach may touch region-local `(x, z)`, in their own order.
    pub fn near(&self, x: f64, z: f64) -> impl Iterator<Item = &GroundFeature> {
        let at = [cell(z), cell(x)];
        let from = self.cells.partition_point(|(c, _)| *c < at);
        self.cells[from..]
            .iter()
            .take_while(move |(c, _)| *c == at)
            .map(|&(_, k)| &self.pads[k as usize])
    }

    /// The grounds whose reach may touch the square `radius` round `(x, z)`; one may come twice.
    pub fn within(&self, x: f64, z: f64, radius: f64) -> impl Iterator<Item = &GroundFeature> {
        (cell(z - radius)..=cell(z + radius)).flat_map(move |row| {
            let (first, last) = ([row, cell(x - radius)], [row, cell(x + radius)]);
            let from = self.cells.partition_point(|(c, _)| *c < first);
            self.cells[from..]
                .iter()
                .take_while(move |(c, _)| *c <= last)
                .map(|&(_, k)| &self.pads[k as usize])
        })
    }

    /// The share of the terrain's detail relief left at `(x, z)`: none on a level ground, all of
    /// it past its shoulder. Mirrored by `level_relief` in `terrain_cdlod.wesl`.
    pub fn relief_share(&self, x: f64, z: f64) -> f32 {
        self.near(x, z)
            .map(|pad| pad.height(x as f32, z as f32, pad.elevation_m + 1.0) - pad.elevation_m)
            .fold(1.0, f32::min)
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(&self.pads[..]) + std::mem::size_of_val(&self.cells[..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table finds every ground that touches a point, and few others.
    #[test]
    fn the_cells_find_what_a_walk_of_all_finds() {
        let pads: Vec<_> = (0..3_000)
            .map(|k| {
                let k = k as f32;
                let at = [(k * 137.7) % 8_000. - 4_000., (k * 311.3) % 8_000. - 4_000.];
                GroundFeature::level(at, [18., 17.], k * 0.1, k % 40., 1. + k % 9.)
            })
            .collect();
        let level = LevelGround::new(pads.clone());
        let mut on_one = 0;
        for k in 0..4_000 {
            let k = f64::from(k);
            let (x, z) = ((k * 53.9) % 8_000. - 4_000., (k * 97.1) % 8_000. - 4_000.);
            let fold = |h, p: &GroundFeature| p.height(x as f32, z as f32, h);
            let all = pads.iter().fold(500., fold);
            assert_eq!(level.near(x, z).fold(500., fold), all, "{x} {z}");
            assert!(level.near(x, z).count() < 20);
            on_one += usize::from(all != 500.);
            let there = pads.iter().filter(|p| p.near(x, z, 100.)).count();
            assert!(level.within(x, z, 100.).count() >= there);
            assert_eq!(level.relief_share(x, z) < 1., all != 500.);
        }
        assert!(on_one > 100, "{on_one}");
        assert_eq!(LevelGround::default().near(0., 0.).count(), 0);
    }
}
