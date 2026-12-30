//! Vista Rock in Central Park, the outcrop under Belvedere Castle: how high its ground stands over
//! the level park, which the castle's model draws and the park's trees stand on, and where the 79th
//! Street road goes through it.
//!
//! The castle's own frame, in metres: `+x` uptown along the park and `+z` toward Fifth Avenue, from
//! the middle of its terrace; heights over the pond beside it.

use super::surveyed_mound::Grid;
use std::sync::LazyLock;

/// The lasers' survey of the city (USGS, 2013 to 2014), with the buildings taken off it.
pub static GROUND: LazyLock<Grid> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/vista-rock.json"
    ))
    .expect("Vista Rock's surveyed ground")
});

/// The castle's own origin in the park's model.
pub const IN_PARK_M: [f32; 2] = [-441.96, -81.72];
/// The road's two sides, and the two mouths of its tunnel.
pub const ROAD_X_M: [f32; 2] = [-34., -22.];
pub const TUNNEL_Z_M: [f32; 2] = [-14., 26.];

/// The castle, its terrace, its steps and the bare rock under them: `[x, z]` from and to.
const BARE_M: [[[f32; 2]; 2]; 4] = [
    [[-10.5, -17.], [13., 25.5]],
    [[-22., -4.], [-8., 8.]],
    [[13., -13.], [21., 20.]],
    [[-3., 16.], [12., 32.]],
];

/// The heights of the corners of the grid's cell `i`, `j`, in turn round it. At a mouth of the tunnel
/// the road's cut goes on level to the wall that stands there.
pub fn cell(i: usize, j: usize) -> [f32; 4] {
    let g = &*GROUND;
    let near = g.point(i, j);
    let road = |i: usize| {
        let x = g.point(i, j).x;
        (ROAD_X_M[0]..=ROAD_X_M[1]).contains(&x)
    };
    let outside = if near.z + g.step_m == TUNNEL_Z_M[0] {
        Some(j)
    } else if near.z == TUNNEL_Z_M[1] {
        Some(j + 1)
    } else {
        None
    };
    let at = |i: usize, k: usize| g.at(i, outside.filter(|_| road(i)).unwrap_or(k));
    [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
}

fn from_castle([x, z]: [f32; 2]) -> [f32; 2] {
    [x - IN_PARK_M[0], z - IN_PARK_M[1]]
}

/// How far the rock lifts the ground at a point of the park.
pub fn lift_m(in_park: [f32; 2]) -> f32 {
    let [x, z] = from_castle(in_park);
    GROUND.surface(x, z).unwrap_or(0.)
}

/// Whether no tree can stand at a point of the park, for the castle or the road beside it.
pub fn bare(in_park: [f32; 2]) -> bool {
    let [x, z] = from_castle(in_park);
    let road = (ROAD_X_M[0] - 2. ..ROAD_X_M[1] + 2.).contains(&x)
        && !(TUNNEL_Z_M[0] + 3. ..TUNNEL_Z_M[1] - 3.).contains(&z)
        && lift_m([in_park[0] - 6., in_park[1]]) > 0.;
    road || BARE_M
        .iter()
        .any(|[a, b]| (a[0]..b[0]).contains(&x) && (a[1]..b[1]).contains(&z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::park_trees::TreeMap;

    fn park([x, z]: [f32; 2]) -> [f32; 2] {
        [x + IN_PARK_M[0], z + IN_PARK_M[1]]
    }

    #[test]
    fn the_rock_stands_over_the_road_and_the_pond_and_ends_level_with_the_park() {
        assert!((11. ..14.).contains(&lift_m(park([-6., -4.]))));
        assert_eq!(lift_m(park([-28., -30.])), 0., "the road");
        assert!(lift_m(park([-28., 6.])) > 8., "over the tunnel");
        assert_eq!(lift_m(park([24., 12.])), 0., "the pond");
        let g = &*GROUND;
        for i in 0..g.cols {
            assert_eq!([g.at(i, 0), g.at(i, g.rows - 1)], [0., 0.]);
        }
        for j in 0..g.rows {
            assert_eq!([g.at(0, j), g.at(g.cols - 1, j)], [0., 0.]);
        }
    }

    #[test]
    fn the_road_runs_level_up_to_both_mouths_of_its_tunnel() {
        let g = &*GROUND;
        for j in 0..g.rows - 1 {
            for i in 0..g.cols - 1 {
                let p = g.point(i, j);
                let on_road = p.x >= ROAD_X_M[0] && p.x < ROAD_X_M[1];
                let outside = p.z < TUNNEL_Z_M[0] || p.z >= TUNNEL_Z_M[1];
                if on_road {
                    let low = cell(i, j).into_iter().fold(f32::MAX, f32::min);
                    assert_eq!(low == 0., outside, "{p}");
                }
            }
        }
    }

    #[test]
    fn trees_grow_on_the_rock_but_not_in_the_castle_or_the_road() {
        let lifted = TreeMap::CentralPark
            .trees()
            .filter(|&t| lift_m(t) > 1.)
            .count();
        assert!((60..130).contains(&lifted), "{lifted}");
        assert!(TreeMap::CentralPark.trees().all(|t| !bare(t)));
    }
}
