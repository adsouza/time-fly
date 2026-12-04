//! River routes (M5 plan D8, "Routes"): a vessel's reach as a chain of the era's river nodes,
//! and the pure check that the chain can carry its hull.
//!
//! - **The chain** ([`river_route`]): from the river node carrying the most water within
//!   [`START_REACH_M`] of the reach's upstream end, down the river graph's links, to the node
//!   nearest the downstream end (which must come within [`END_REACH_M`] of it) or, for a reach
//!   to the mouth, until the river enters the ocean (whose node ends the route). A river that
//!   ends in a lake, a closed basin or the ice never reaches the sea.
//! - **Validation** ([`validate_chain`]) rejects a chain with a gap (two nodes in a row that are
//!   not lattice neighbours), a node on ice, a node whose channel (from [`hydraulic_geometry`] at
//!   its discharge) is narrower than [`MIN_BEAMS`] beams, or one shallower than the draft plus
//!   [`DEPTH_MARGIN_M`]. A route that fails draws no traffic (the shell logs one `info`).
//! - **The route** ([`Route`]) is the chain's node directions as a polyline (unit vectors, era
//!   frame) with its great-circle length along.

use bevy_math::DVec3;

use super::{Hull, Water};
use crate::geo::{RenderDir, geo_to_render};
use crate::hydrology::{CubeLattice, Down, HydroGraph, RiverGraph, hydraulic_geometry};
use crate::worldgen::frame::EARTH_RADIUS_M;

/// A channel must be at least this many beams wide.
pub const MIN_BEAMS: f64 = 3.0;
/// A channel must be this much deeper than the draft (m).
pub const DEPTH_MARGIN_M: f64 = 0.3;
/// The route starts at the river node carrying the most water within this far (m) of the
/// reach's upstream end.
pub const START_REACH_M: f64 = 25_000.0;
/// A route to a downstream end must pass within this far (m) of it.
pub const END_REACH_M: f64 = 25_000.0;

/// A node of a chain, as validation reads it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ChainNode {
    /// The lattice node.
    pub node: u32,
    pub discharge_m3s: f32,
    pub ice: bool,
}

/// Why a route draws no traffic.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum RouteError {
    /// No river node within [`START_REACH_M`] of the upstream end.
    NoRiver,
    /// Fewer than two nodes.
    Empty,
    /// Two nodes in a row that are not lattice neighbours.
    Gap { from: u32, to: u32 },
    /// A node on ice.
    Ice { node: u32 },
    /// A channel narrower than [`MIN_BEAMS`] beams (its width, m).
    Narrow { node: u32, width_m: f32 },
    /// A channel shallower than the draft plus [`DEPTH_MARGIN_M`] (its depth, m).
    Shallow { node: u32, depth_m: f32 },
    /// The river never came within [`END_REACH_M`] of the downstream end (its nearest, m).
    MissedEnd { nearest_m: f64 },
    /// A reach to the mouth whose river ends in a lake, a closed basin or the ice.
    NotToSea,
    /// The water is not a river (a lake, coast or sea lane: [`super::lanes`]).
    NotARiver,
    /// The water is not a coast or sea lane.
    NotALane,
    /// The water is not a lake.
    NotALake,
    /// A lake's point on none of the era's lakes.
    NoLake,
    /// A lane crossing land for [`LAND_RUN_M`](super::lanes::LAND_RUN_M) or more from this far
    /// along (km), or a waypoint on land.
    OnLand { at_km: f64 },
}

/// Checks that `chain` can carry `hull` (module docs). `adjacent(a, b)` says whether two
/// lattice nodes are neighbours. The checks run node by node in order, so the first fault
/// along the river is the one reported.
pub fn validate_chain(
    chain: &[ChainNode],
    adjacent: impl Fn(u32, u32) -> bool,
    hull: &Hull,
) -> Result<(), RouteError> {
    if chain.len() < 2 {
        return Err(RouteError::Empty);
    }
    for (k, n) in chain.iter().enumerate() {
        if let Some(prev) = k.checked_sub(1).map(|j| chain[j])
            && !adjacent(prev.node, n.node)
        {
            return Err(RouteError::Gap {
                from: prev.node,
                to: n.node,
            });
        }
        if n.ice {
            return Err(RouteError::Ice { node: n.node });
        }
        let (width_m, depth_m) = hydraulic_geometry(n.discharge_m3s);
        if f64::from(width_m) < MIN_BEAMS * hull.beam_m {
            return Err(RouteError::Narrow {
                node: n.node,
                width_m,
            });
        }
        if f64::from(depth_m) < hull.draft_m + DEPTH_MARGIN_M {
            return Err(RouteError::Shallow {
                node: n.node,
                depth_m,
            });
        }
    }
    Ok(())
}

/// The great-circle distance between unit vectors (m).
pub fn arc_m(a: DVec3, b: DVec3) -> f64 {
    2.0 * (0.5 * (a - b).length()).min(1.0).asin() * EARTH_RADIUS_M
}

/// A route: a polyline of unit vectors (era frame), upstream first, with the distance along it
/// at each point.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    points: Vec<DVec3>,
    along_m: Vec<f64>,
    /// Whether its last point is the sea's.
    pub ends_at_sea: bool,
}

impl Route {
    /// A route through `points` (made unit), at least two.
    pub fn new(points: Vec<DVec3>, ends_at_sea: bool) -> Route {
        assert!(points.len() >= 2, "a route needs two points");
        let points: Vec<DVec3> = points.into_iter().map(DVec3::normalize).collect();
        let mut along_m = Vec::with_capacity(points.len());
        let mut s = 0.0;
        along_m.push(0.0);
        for w in points.windows(2) {
            s += arc_m(w[0], w[1]);
            along_m.push(s);
        }
        Route {
            points,
            along_m,
            ends_at_sea,
        }
    }

    pub fn points(&self) -> &[DVec3] {
        &self.points
    }

    /// The distance along it at each point (m).
    pub fn along_m(&self) -> &[f64] {
        &self.along_m
    }

    pub fn length_m(&self) -> f64 {
        *self.along_m.last().expect("two points")
    }

    /// The point `s_m` along it (clamped to its ends), on the chord between its points, made
    /// unit.
    pub fn point_at(&self, s_m: f64) -> DVec3 {
        let s = s_m.clamp(0.0, self.length_m());
        let k = self
            .along_m
            .partition_point(|&a| a <= s)
            .clamp(1, self.points.len() - 1);
        let (a, b) = (self.along_m[k - 1], self.along_m[k]);
        let t = if b > a { (s - a) / (b - a) } else { 0.0 };
        self.points[k - 1].lerp(self.points[k], t).normalize()
    }
}

/// The river node (index into `rivers.nodes()`) carrying the most water within `reach_m` of
/// `at` (ties: the lowest index).
fn largest_near(
    lattice: &CubeLattice,
    rivers: &RiverGraph,
    at: RenderDir,
    reach_m: f64,
) -> Option<u32> {
    let mut near = Vec::new();
    rivers.near(lattice, at, reach_m, &mut near);
    let nodes = rivers.nodes();
    near.into_iter().reduce(|best, k| {
        if nodes[k as usize].discharge_m3s > nodes[best as usize].discharge_m3s {
            k
        } else {
            best
        }
    })
}

/// `water`'s route on the era's rivers for `hull` (module docs): the validated chain as a
/// [`Route`].
pub fn river_route(
    lattice: &CubeLattice,
    rivers: &RiverGraph,
    water: &Water,
    hull: &Hull,
) -> Result<Route, RouteError> {
    let Water::River { from, to, .. } = water else {
        return Err(RouteError::NotARiver);
    };
    let start = largest_near(
        lattice,
        rivers,
        RenderDir(geo_to_render(*from).0),
        START_REACH_M,
    )
    .ok_or(RouteError::NoRiver)?;
    let end = to.map(|t| geo_to_render(t).0.normalize());
    let nodes = rivers.nodes();
    let mut chain: Vec<ChainNode> = Vec::new();
    let mut sea = None;
    let mut k = start;
    // Each link leads downstream and every chain of links ends (the graph's contract), so the
    // walk ends; the bound only guards a malformed graph.
    for _ in 0..nodes.len() {
        let n = nodes[k as usize];
        chain.push(ChainNode {
            node: n.node,
            discharge_m3s: n.discharge_m3s,
            ice: false,
        });
        match n.down {
            Down::River(j) => k = j,
            Down::Ocean(o) => {
                sea = Some(o);
                break;
            }
            Down::Ice(i) => {
                chain.push(ChainNode {
                    node: i,
                    discharge_m3s: n.discharge_m3s,
                    ice: true,
                });
                break;
            }
            Down::Lake(..) | Down::Sink(_) => break,
        }
    }
    if let Some(end) = end {
        // Cut the chain at its node nearest the downstream end.
        let (cut, nearest_m) = chain
            .iter()
            .enumerate()
            .map(|(i, c)| (i, arc_m(lattice.dir(c.node).0.normalize(), end)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("the start node");
        if nearest_m > END_REACH_M {
            return Err(RouteError::MissedEnd { nearest_m });
        }
        if cut + 1 < chain.len() {
            chain.truncate(cut + 1);
            sea = None;
        }
    }
    validate_chain(
        &chain,
        |a, b| lattice.neighbours(a).contains(&Some(b)),
        hull,
    )?;
    if end.is_none() && sea.is_none() {
        return Err(RouteError::NotToSea);
    }
    let mut points: Vec<DVec3> = chain.iter().map(|c| lattice.dir(c.node).0).collect();
    if let Some(o) = sea {
        points.push(lattice.dir(o).0);
    }
    Ok(Route::new(points, sea.is_some()))
}
