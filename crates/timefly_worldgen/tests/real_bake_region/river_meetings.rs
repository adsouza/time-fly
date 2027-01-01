//! Rivers that meet, drawn as one water (`timefly_core::region::river_joins`). From the texels
//! alone a tributary stopped some 200 m short of its river (Tony, 2027-01-01).

use std::collections::VecDeque;

use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_water;

/// The places looked at lie this far (m) apart...
const STEP_M: f64 = 6.0;
/// ...in a square this many of them wide.
const SIDE: usize = 900;
/// How far (m) from a place given on a river its drawn water may lie.
const NEAR_M: f64 = 250.0;

/// A meeting: the region's centre (°), the square's middle and a place on each of its three arms,
/// in km east and south of the centre, and how long ago.
struct Meeting {
    name: &'static str,
    region: [f64; 2],
    middle_km: [f64; 2],
    arms_km: [[f64; 2]; 3],
    years: f64,
}

const MEETINGS: [Meeting; 9] = [
    Meeting {
        name: "Þjórsá and Tungnaá",
        region: [64.1835, -19.505],
        middle_km: [0.0, 0.0],
        arms_km: [[2.1, -2.5], [-1.17, -0.63], [2.0, -0.17]],
        years: 0.0,
    },
    // Another centre, whose texels lie elsewhere.
    Meeting {
        name: "Þjórsá and Tungnaá",
        region: [64.178, -19.515],
        middle_km: [0.0, 0.0],
        arms_km: [[2.1, -2.4], [-0.6, -1.25], [2.2, -0.8]],
        years: 0.0,
    },
    Meeting {
        name: "Hudson and Mohawk",
        region: [42.784, -73.68],
        middle_km: [0.0, 0.0],
        arms_km: [[-1.04, -2.39], [-0.89, 0.8], [-0.33, 2.37]],
        years: 0.0,
    },
    Meeting {
        name: "Hudson and Mohawk, 1700",
        region: [42.784, -73.68],
        middle_km: [0.0, 0.0],
        arms_km: [[-1.04, -2.39], [-0.89, 0.8], [-0.33, 2.37]],
        years: 324.0,
    },
    Meeting {
        name: "Green and Colorado",
        region: [38.19, -109.885],
        middle_km: [3.5, -1.0],
        arms_km: [[1.1, -2.7], [4.75, -3.45], [1.75, -0.63]],
        years: 0.0,
    },
    Meeting {
        name: "Missouri and Yellowstone",
        region: [47.98, -103.98],
        middle_km: [2.5, 0.0],
        arms_km: [[0.5, 0.35], [4.8, -0.25], [3.3, 2.2]],
        years: 0.0,
    },
    Meeting {
        name: "Allegheny and Monongahela",
        region: [40.44, -80.01],
        middle_km: [0.0, 0.0],
        arms_km: [[2.37, -2.03], [-2.42, -2.39], [2.0, 0.76]],
        years: 0.0,
    },
    // A stream of the town's map runs past the Lahn's mouth.
    Meeting {
        name: "Rhine and Lahn",
        region: [50.36, 7.6],
        middle_km: [0.44, -0.01],
        arms_km: [[-0.17, -1.28], [-0.17, 0.76], [1.83, -0.55]],
        years: 0.0,
    },
    // Where the Amazon begins, over a kilometre of dry land lay between them.
    Meeting {
        name: "Marañón and Ucayali",
        region: [-4.5, -73.5],
        middle_km: [6.0, -7.5],
        arms_km: [[7.9, -10.0], [3.5, -5.6], [6.3, -5.0]],
        years: 0.0,
    },
];

/// The three arms of each meeting are one water.
pub fn check(region_ago: impl Fn([f64; 3], f64) -> (RegionGrid, RegionFrame) + Sync) {
    let broken: usize = std::thread::scope(|scope| {
        let runs: Vec<_> = MEETINGS
            .iter()
            .map(|m| {
                let region_ago = &region_ago;
                scope.spawn(move || {
                    let [lat, lon] = m.region;
                    let centre = geo_to_render(latlon_to_geo(lat, lon)).0.to_array();
                    let (mut grid, _) = region_ago(centre, m.years);
                    assert!(joined(&grid, m), "{}: its rivers do not meet", m.name);
                    grid.inner.set_river_joins(Default::default());
                    usize::from(!joined(&grid, m))
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).sum()
    });
    assert!(broken >= 4, "only {broken} break off from the texels alone");
}

/// Whether the water drawn on the three arms of `m` is one.
fn joined(grid: &RegionGrid, m: &Meeting) -> bool {
    let half = STEP_M * SIDE as f64 / 2.0;
    let at = |k: usize, axis: usize| m.middle_km[axis] * 1e3 - half + STEP_M * k as f64;
    let wet: Vec<bool> = (0..SIDE * SIDE)
        .map(|i| {
            let w = blended_water(grid, at(i % SIDE, 0), at(i / SIDE, 1));
            w.ribbon_m >= 0.0 && w.thickness_m > 0.0 && w.half_width_m < 500.0
        })
        .collect();
    let on = m.arms_km.map(|arm| {
        let away =
            |i: usize| (at(i % SIDE, 0) - arm[0] * 1e3).hypot(at(i / SIDE, 1) - arm[1] * 1e3);
        let (i, far) = (0..SIDE * SIDE)
            .filter(|&i| wet[i])
            .map(|i| (i, away(i)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((0, f64::INFINITY));
        assert!(far < NEAR_M, "{}: no water {far} m round {arm:?}", m.name);
        i
    });
    let mut seen = vec![false; wet.len()];
    let mut next = VecDeque::from([on[0]]);
    while let Some(i) = next.pop_front() {
        if std::mem::replace(&mut seen[i], true) {
            continue;
        }
        let (r, c) = (i / SIDE, i % SIDE);
        let beside = [
            (r > 0).then(|| i - SIDE),
            (r + 1 < SIDE).then_some(i + SIDE),
            (c > 0).then(|| i - 1),
            (c + 1 < SIDE).then_some(i + 1),
        ];
        next.extend(beside.into_iter().flatten().filter(|&j| wet[j] && !seen[j]));
    }
    on.iter().all(|&i| seen[i])
}
