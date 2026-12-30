//! Central Park's hills and bare rocks, from the lasers' survey of the city
//! (`tools/bakers/bake_park_ground.py`): how high its ground stands over the level the park is laid
//! on. The region lays the hills over the park's pad ([`patch`]); the park's model draws the rocks.
//!
//! Everything is in the park's model space, in metres: `+x` uptown and `+z` toward Fifth Avenue,
//! from its middle.

use super::{Area, Placed};
use crate::region::falls_ground::FallsPatch;
use bevy_math::{DVec2, Vec3};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The park's entry in the landmark table.
pub const PARK: &str = "central-park";

static FILE: &[u8] = include_bytes!("../../../../data/landmarks/central_park_ground.bin");
/// The hills' lattice about the park's middle: its columns uptown and rows across, and its step.
const COLUMNS: usize = 513;
const ROWS: usize = 105;
const STEP_M: f32 = 8.0;
/// The rocks' lattice: its step and its first corner.
pub const ROCK_STEP_M: f32 = 2.0;
const ROCK_FROM_M: [f32; 2] = [-2048.0, -416.0];

/// The bare rocks, as cells of their lattice.
pub struct Rocks {
    /// The height (m) over the level park of each corner of a rock's cell, and whether the cell
    /// uptown and east of it is rock.
    corners: BTreeMap<[u16; 2], (f32, bool)>,
}

pub static ROCKS: LazyLock<Rocks> = LazyLock::new(|| Rocks {
    corners: FILE[COLUMNS * ROWS..]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|&[a, b, c, d, e, f, g, _]| {
            let at = [[a, b], [c, d]].map(u16::from_le_bytes);
            let height = f32::from(i16::from_le_bytes([e, f])) / 100.0;
            (at, (height, g == 1))
        })
        .collect(),
});

impl Rocks {
    /// Every cell of rock, by its first corner.
    pub fn cells(&self) -> impl Iterator<Item = [u16; 2]> {
        let rock = self.corners.iter().filter(|(_, (_, rock))| *rock);
        rock.map(|(&at, _)| at)
    }

    pub fn is_rock(&self, at: [u16; 2]) -> bool {
        self.corners.get(&at).is_some_and(|c| c.1)
    }

    /// The four corners of a cell of rock, in turn round it.
    pub fn quad(&self, [i, j]: [u16; 2]) -> Option<[Vec3; 4]> {
        let corner = |[i, j]: [u16; 2]| {
            let [x, z] = [
                ROCK_FROM_M[0] + ROCK_STEP_M * f32::from(i),
                ROCK_FROM_M[1] + ROCK_STEP_M * f32::from(j),
            ];
            self.corners.get(&[i, j]).map(|c| Vec3::new(x, c.0, z))
        };
        Some([
            corner([i, j])?,
            corner([i + 1, j])?,
            corner([i + 1, j + 1])?,
            corner([i, j + 1])?,
        ])
    }

    /// Whether bare rock lies at a point of the park.
    pub fn at(&self, [x, z]: [f32; 2]) -> bool {
        let [i, j] = [x - ROCK_FROM_M[0], z - ROCK_FROM_M[1]].map(|v| (v / ROCK_STEP_M).floor());
        i >= 0.0 && j >= 0.0 && self.is_rock([i as u16, j as u16])
    }
}

/// Where a sight's level ground is cut into the hill under a rock beside it, as corners of the park:
/// Heckscher Playground, the Blockhouse, the Conservatory Garden and the Loeb Boathouse.
const CUT: [[[f32; 2]; 2]; 4] = [
    [[-1946.5, -230.5], [-1713.5, -9.5]],
    [[1903.5, -226.5], [1996.5, -133.5]],
    [[1479.5, 259.5], [1770.5, 416.5]],
    [[-900.5, 103.5], [-753.5, 216.5]],
];
/// How far (m) the rocks go down there.
const CUT_M: f32 = 6.0;

/// How far (m) the sides of a rock go down from the hill at a point of the park, so that none hangs
/// over the ground of a sight.
pub fn sides_m([x, z]: [f32; 2]) -> f32 {
    let cut = CUT
        .iter()
        .any(|[a, b]| (a[0]..b[0]).contains(&x) && (a[1]..b[1]).contains(&z));
    if cut { CUT_M } else { 0.0 }
}

fn node_m(i: usize, j: usize) -> f32 {
    f32::from(FILE[i * ROWS + j]) / 10.0
}

/// How far (m) the hills stand over the level park at a point of it; 0 past its edge.
pub fn hill_m([x, z]: [f32; 2]) -> f32 {
    let (u, v) = (
        x / STEP_M + (COLUMNS / 2) as f32,
        z / STEP_M + (ROWS / 2) as f32,
    );
    if !(0.0..(COLUMNS - 1) as f32).contains(&u) || !(0.0..(ROWS - 1) as f32).contains(&v) {
        return 0.0;
    }
    let (i, j) = (u as usize, v as usize);
    let (fu, fv) = (u.fract(), v.fract());
    let near = node_m(i, j) + (node_m(i + 1, j) - node_m(i, j)) * fu;
    let far = node_m(i, j + 1) + (node_m(i + 1, j + 1) - node_m(i, j + 1)) * fu;
    near + (far - near) * fv
}

/// Whether a point of the region lies in the park.
pub fn holds(park: &Placed, p: DVec2) -> bool {
    let ground = Area {
        centre: park.centre,
        axis: park.axis,
        half: park.half,
    };
    ground.contains(p)
}

/// How far (m) the hills stand over the level `park` at a point of the region.
pub fn over(park: &Placed, p: DVec2) -> f32 {
    let d = p - park.centre;
    hill_m([d.dot(park.axis), d.dot(park.axis.perp())].map(|m| m as f32))
}

/// How far (m) the hills lift the ground of a landmark that stands in the park: the mean over its
/// footprint about `centre`, `half` its length and width along and across `axis`.
pub fn under(park: &Placed, centre: DVec2, axis: DVec2, half: DVec2) -> f64 {
    let steps = [-1.0, -0.5, 0.0, 0.5, 1.0];
    let at = |u: f64, v: f64| {
        over(
            park,
            centre + axis * (u * half.x) + axis.perp() * (v * half.y),
        )
    };
    let all = steps.into_iter().flat_map(|u| steps.map(|v| at(u, v)));
    all.map(f64::from).sum::<f64>() / 25.0
}

/// The hills as a land patch over the park's ground, which is `level_m` high at a point of the
/// region where they are not.
pub fn patch(park: &Placed, level_m: impl Fn(DVec2) -> f32) -> FallsPatch {
    let mut nodes = Vec::with_capacity(COLUMNS * ROWS);
    for j in 0..ROWS {
        for i in 0..COLUMNS {
            let along = |k: usize, n: usize| f64::from(STEP_M) * (k as f64 - (n / 2) as f64);
            let level = level_m(park.point(along(i, COLUMNS), along(j, ROWS)));
            nodes.push([level + node_m(i, j), 1.0]);
        }
    }
    FallsPatch {
        centre: park.centre.as_vec2().to_array(),
        yaw_rad: park.axis.y.atan2(park.axis.x) as f32,
        step_m: STEP_M,
        shoulder_m: STEP_M,
        base_m: 0.0,
        columns: COLUMNS as u32,
        rows: ROWS as u32,
        land: true,
        nodes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::params::Params;
    use crate::landmarks::{table::shipped, vista_rock};

    #[test]
    fn the_file_holds_the_hills_and_whole_cells_of_rock() {
        assert_eq!((FILE.len() - COLUMNS * ROWS) % 8, 0);
        assert!(ROCKS.cells().count() > 10_000);
        assert!(ROCKS.cells().all(|at| ROCKS.quad(at).is_some()));
    }

    #[test]
    fn the_north_woods_and_the_ramble_are_hilly_and_the_edge_is_level() {
        // The Blockhouse's hill, the Great Hill, Summit Rock and Umpire Rock.
        for (at, least) in [
            ([1951.0, -180.0], 15.0),
            ([1676.0, -279.0], 8.0),
            ([-122.0, -345.0], 4.0),
            ([-1799.0, -176.0], 4.0),
        ] {
            assert!(hill_m(at) > least, "{at:?}: {}", hill_m(at));
        }
        for x in -205..=205 {
            assert_eq!(hill_m([x as f32 * 10.0, 414.0]), 0.0);
            assert_eq!(hill_m([x as f32 * 10.0, -414.0]), 0.0);
        }
        assert_eq!(hill_m([5000.0, 0.0]), 0.0);
    }

    #[test]
    fn no_hill_stands_in_a_water_or_under_the_castles_rock() {
        let park = shipped().entries.iter().find(|e| e.id == PARK).unwrap();
        for stage in &park.stages {
            let Params::Park(params) = &stage.params else {
                panic!("a park");
            };
            for o in &params.water_outlines {
                for &at in &o.ring {
                    assert!(hill_m(at) < 0.6, "{:?} at {at:?}: {}", o.name, hill_m(at));
                }
            }
        }
        for x in 0..40 {
            for z in 0..40 {
                let at = [-510.0 + 3.0 * x as f32, -136.0 + 3.0 * z as f32];
                assert!(vista_rock::lift_m(at) == 0.0 || hill_m(at) == 0.0, "{at:?}");
            }
        }
    }

    #[test]
    fn rocks_stand_out_of_the_hills() {
        let over = |at| {
            let quad: [Vec3; 4] = ROCKS.quad(at).unwrap();
            let mid = quad.iter().sum::<Vec3>() / 4.0;
            mid.y - hill_m([mid.x, mid.z])
        };
        let all: Vec<f32> = ROCKS.cells().map(over).collect();
        let shown = all.iter().filter(|&&m| m > 0.0).count();
        assert!(shown * 10 > all.len() * 9, "{shown} of {}", all.len());
        assert!(all.iter().all(|&m| m < 12.0));
    }
}
