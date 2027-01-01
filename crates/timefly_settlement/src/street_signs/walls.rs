//! The outer walls of a tile's buildings, for what hangs on them: street names at the corners
//! and awnings over the doors.

use bevy_math::DVec2;
use timefly_core::cell_map::{CellMap, CellSet};
use timefly_core::lookup::examined;
use timefly_core::settlement::architecture::Design;

use crate::survey_types::Chunk;
use crate::tile_types::{BUILDING_EMBED_M, Band, PlacedBuilding, city_landmark};

/// One building's outline at the ground, its ground's height and its own (m).
pub struct Outline<'a> {
    pub ring: &'a [DVec2],
    pub base_y: f32,
    pub height: f32,
}

/// One straight wall of a building, `out` pointing away from it.
#[derive(Copy, Clone, Debug)]
pub struct Wall {
    pub a: DVec2,
    pub b: DVec2,
    pub out: DVec2,
    pub base_y: f32,
    pub height: f32,
}

impl Outline<'_> {
    pub fn walls(&self) -> impl Iterator<Item = Wall> + '_ {
        let n = self.ring.len();
        let edge = move |i: usize| (self.ring[i], self.ring[(i + 1) % n]);
        let area: f64 = (0..n).map(|i| edge(i).0.perp_dot(edge(i).1)).sum();
        (0..n).filter_map(move |i| {
            let (a, b) = edge(i);
            let axis = (b - a).try_normalize()?;
            Some(Wall {
                a,
                b,
                out: -axis.perp() * area.signum(),
                base_y: self.base_y,
                height: self.height,
            })
        })
    }
}

/// Calls `see` with the outline of each surveyed and generated city building.
pub fn each_outline(
    chunks: &CellMap<(i32, i32), Chunk>,
    placed: &[PlacedBuilding],
    mut see: impl FnMut(Outline),
) {
    for solid in chunks.values().flat_map(|c| &c.buildings) {
        if let Some((ring, base_y, height)) = solid.streetfront_outline() {
            see(Outline {
                ring,
                base_y,
                height,
            });
        }
    }
    for p in placed {
        let city = matches!(
            p.band,
            Band::CityHouse | Band::BesideWall | Band::StreetRow | Band::Mapped
        );
        // A row house's stoop and railings stand where a plate or an awning would.
        let row = Design::from_form(p.building.form).is_some_and(Design::is_rowhouse);
        if city && !row && p.building.height_m >= 4.0 && !city_landmark(&p.building) {
            see(Outline {
                ring: &p.building.footprint.corners().map(DVec2::from),
                base_y: p.ground_m + BUILDING_EMBED_M,
                height: p.building.height_m,
            });
        }
    }
}

const CELL_M: f64 = 8.0;

fn cell(p: DVec2) -> (i32, i32) {
    let c = (p / CELL_M).floor().as_ivec2();
    (c.x, c.y)
}

fn cells_round(p: DVec2, reach_m: f64) -> impl Iterator<Item = (i32, i32)> {
    let ((x0, z0), (x1, z1)) = (cell(p - reach_m), cell(p + reach_m));
    (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
}

/// The end of a wall at a building's corner, `along` leading away from it.
#[derive(Copy, Clone, Debug)]
pub struct WallEnd {
    pub at: DVec2,
    pub along: DVec2,
    pub wall: Wall,
}

/// The ends of the walls near some spots.
pub struct WallEnds {
    reach_m: f64,
    wanted: CellSet<(i32, i32)>,
    cells: CellMap<(i32, i32), Vec<WallEnd>>,
}

impl WallEnds {
    /// Keeps the walls that end within `reach_m` of `spots`.
    pub fn near(spots: impl Iterator<Item = DVec2>, reach_m: f64) -> Self {
        Self {
            reach_m,
            wanted: spots.flat_map(|p| cells_round(p, reach_m)).collect(),
            cells: CellMap::default(),
        }
    }

    pub fn add(&mut self, outline: &Outline) {
        for wall in outline.walls() {
            let axis = (wall.b - wall.a).normalize();
            for (at, along) in [(wall.a, axis), (wall.b, -axis)] {
                let key = cell(at);
                if self.wanted.contains(&key) {
                    let ends = self.cells.entry(key).or_default();
                    ends.push(WallEnd { at, along, wall });
                }
            }
        }
    }

    /// The wall ends within reach of `spot`, one of those given.
    pub fn round(&self, spot: DVec2) -> impl Iterator<Item = &WallEnd> {
        cells_round(spot, self.reach_m)
            .filter_map(|key| self.cells.get(&key))
            .flat_map(|ends| examined("wall ends", ends))
            .filter(move |end| end.at.distance(spot) <= self.reach_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_face_out_whichever_way_the_ring_runs() {
        let mut ring = [[0.0, 0.0], [10.0, 0.0], [10.0, 6.0], [0.0, 6.0]].map(DVec2::from);
        for _ in 0..2 {
            let outline = Outline {
                ring: &ring,
                base_y: 1.0,
                height: 9.0,
            };
            let walls: Vec<_> = outline.walls().collect();
            assert_eq!(walls.len(), 4);
            for w in walls {
                let middle = (w.a + w.b) * 0.5;
                assert!(w.out.dot(middle - DVec2::new(5.0, 3.0)) > 0.0, "{w:?}");
            }
            ring.reverse();
        }
    }

    #[test]
    fn a_spot_finds_the_corners_within_reach() {
        let ring = [[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [0.0, 30.0]].map(DVec2::from);
        let spot = DVec2::new(-3.0, -3.0);
        let mut ends = WallEnds::near([spot].into_iter(), 10.0);
        ends.add(&Outline {
            ring: &ring,
            base_y: 0.0,
            height: 9.0,
        });
        let found: Vec<_> = ends.round(spot).collect();
        assert_eq!(found.len(), 2, "both walls of the near corner");
        assert!(found.iter().all(|e| e.at == DVec2::ZERO));
        assert!(found.iter().all(|e| e.along.min_element() >= 0.0));
    }
}
