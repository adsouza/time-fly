//! Streets put together as they are drawn, for the carts and carriages of any town
//! ([`super::carts`]): no table says where these drive. Dead ends are left out, as the bake of the
//! buses' tables leaves them out.
use std::collections::HashMap;

use bevy_math::{DVec2, IVec2};

use super::{DEGREE_M, Network, Run, Street, step_m};
use crate::geo::{geo_to_latlon, render_to_geo};
use crate::region::frame::FrameBasis;

/// Ends this near (m) each other are one junction.
const JOINED_M: f64 = 0.8;
/// Two stretches of one street are taken together where their half widths differ by no more (m).
const ALIKE_M: f64 = 0.3;

/// A straight stretch of a street, in the region's frame.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Way {
    pub ends: [DVec2; 2],
    /// Half its width (m).
    pub half_m: f32,
    /// Whether one may only drive from its first end to its last.
    pub one_way: bool,
    /// Whether it is only painted on the ground: no road is drawn there.
    pub painted: bool,
}

/// The ends of the ways, those that meet as one.
#[derive(Default)]
struct Nodes {
    at: Vec<DVec2>,
    cells: HashMap<IVec2, Vec<u32>>,
}

impl Nodes {
    fn cell(p: DVec2) -> IVec2 {
        p.floor().as_ivec2()
    }

    fn of(&mut self, p: DVec2) -> u32 {
        let home = Self::cell(p);
        for x in -1..=1 {
            for y in -1..=1 {
                let held = self.cells.get(&(home + IVec2::new(x, y)));
                let near = |n: &&u32| self.at[**n as usize].distance(p) < JOINED_M;
                if let Some(n) = held.into_iter().flatten().find(near) {
                    return *n;
                }
            }
        }
        let n = self.at.len() as u32;
        self.at.push(p);
        self.cells.entry(home).or_default().push(n);
        n
    }
}

/// Some stretches in a row with no junction between them: the nodes along them.
struct Chain {
    nodes: Vec<u32>,
    half_m: f32,
    one_way: bool,
}

/// Joins the stretches (their ends' nodes) that follow one another with no junction between.
fn chains(ways: &[([u32; 2], &Way)], nodes: usize) -> Vec<Chain> {
    let mut meeting: Vec<Vec<usize>> = vec![Vec::new(); nodes];
    for (k, (ends, _)) in ways.iter().enumerate() {
        for end in ends {
            meeting[*end as usize].push(k);
        }
    }
    let mut used = vec![false; ways.len()];
    // The stretch that alone goes on from stretch `k` at node `at`, and its far end.
    let on = |k: usize, at: u32, forward: bool| {
        let [a, b] = meeting[at as usize][..] else {
            return None;
        };
        let next = if a == k { b } else { a };
        let (ends, way) = ways[next];
        let old = ways[k].1;
        let along = ends[usize::from(!forward)] == at;
        let alike = (way.half_m - old.half_m).abs() < ALIKE_M as f32 && way.one_way == old.one_way;
        let far = if ends[0] == at { ends[1] } else { ends[0] };
        (alike && (!way.one_way || along)).then_some((next, far))
    };
    let mut out = Vec::new();
    for k in 0..ways.len() {
        if std::mem::replace(&mut used[k], true) {
            continue;
        }
        let ([a, b], way) = ways[k];
        let mut row = std::collections::VecDeque::from([a, b]);
        for forward in [true, false] {
            let (mut last, mut at) = (k, if forward { b } else { a });
            while let Some((next, far)) = on(last, at, forward) {
                if std::mem::replace(&mut used[next], true) {
                    break;
                }
                if forward {
                    row.push_back(far);
                } else {
                    row.push_front(far);
                }
                (last, at) = (next, far);
            }
        }
        out.push(Chain {
            nodes: row.into(),
            half_m: way.half_m,
            one_way: way.one_way,
        });
    }
    out
}

/// Longitude and latitude (1e-7 degrees) of a place in the region.
fn lonlat(p: DVec2, basis: &FrameBasis) -> [i32; 2] {
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)));
    [lon, lat].map(|v| (v * 1e7).round() as i32)
}

impl Network {
    /// The network of `ways`, each once, less those that only lead to a dead end. An end more
    /// than `known_m` from `centre` is none: more streets lie beyond.
    pub fn laid(
        ways: &[Way],
        basis: &FrameBasis,
        (centre, known_m): (DVec2, f64),
        keeps_left: bool,
    ) -> Network {
        let mut nodes = Nodes::default();
        let ends = |w: &Way| w.ends.map(|p| nodes.of(p));
        let mut seen = std::collections::HashSet::new();
        let ends: Vec<[u32; 2]> = ways.iter().map(ends).collect();
        let once: Vec<([u32; 2], &Way)> = ends
            .into_iter()
            .zip(ways)
            .filter(|([a, b], _)| a != b && seen.insert([*a.min(b), *a.max(b)]))
            .collect();
        let places: Vec<[i32; 2]> = nodes.at.iter().map(|&p| lonlat(p, basis)).collect();
        let streets = chains(&once, nodes.at.len()).into_iter().map(|c| {
            let points: Vec<[i32; 2]> = c.nodes.iter().map(|&n| places[n as usize]).collect();
            Street {
                ends: [c.nodes[0], c.nodes[c.nodes.len() - 1]],
                half_m: f64::from(c.half_m),
                both_ways: !c.one_way,
                length_m: points.windows(2).map(|p| step_m(p[0], p[1]).length()).sum(),
                points,
                stops: Vec::new(),
                lights: Vec::new(),
            }
        });
        let open: Vec<bool> = nodes
            .at
            .iter()
            .map(|p| p.distance(centre) > known_m)
            .collect();
        let whole = Network::new(streets.collect());
        let net = whole.leading_on(&open);
        if keeps_left { net } else { net.on_the_right() }
    }

    /// The network without the streets that come to a dead end sooner or later, either way that
    /// they may be driven, but for the ends that are `open`.
    fn leading_on(self, open: &[bool]) -> Network {
        let at = |run: Run| run.street as usize * 2 + usize::from(run.back);
        let mut dead = vec![false; self.streets.len() * 2];
        let runs: Vec<Run> = self.leaving.iter().flatten().copied().collect();
        // How many ways on each run still has, and the runs that lead to each.
        let mut left = vec![0u32; dead.len()];
        let mut before: Vec<Vec<Run>> = vec![Vec::new(); dead.len()];
        for &run in &runs {
            for (next, _) in self.onward(run) {
                left[at(run)] += 1;
                before[at(next)].push(run);
            }
        }
        let stuck = |left: &[u32], run: Run| left[at(run)] == 0 && !open[self.end(run) as usize];
        let mut lost: Vec<Run> = runs.into_iter().filter(|r| stuck(&left, *r)).collect();
        while let Some(run) = lost.pop() {
            if std::mem::replace(&mut dead[at(run)], true) {
                continue;
            }
            // What drives in must be able to drive out.
            lost.extend(self.turned(run));
            for &from in &before[at(run)] {
                left[at(from)] -= 1;
                if stuck(&left, from) {
                    lost.push(from);
                }
            }
        }
        let kept = self.streets.into_iter().zip(dead.chunks(2));
        Network::new(kept.filter(|(_, d)| !d[0]).map(|(s, _)| s).collect())
    }

    /// The run that goes along `[from, to]`, two points in a row of a street of another network of
    /// the same place, and its own path from `from` on.
    pub(super) fn same_way(
        &self,
        [from, to]: [DVec2; 2],
        basis: &FrameBasis,
    ) -> Option<(Run, Vec<DVec2>)> {
        const SAME_M: f64 = 0.2;
        let [lon, lat] = lonlat(from, basis).map(|v| f64::from(v) * 1e-7);
        let near = self.near(lat, lon, DEGREE_M * 1e-5);
        let runs = near.into_iter().flat_map(|r| [Some(r), self.turned(r)]);
        runs.flatten().find_map(|run| {
            let path = self.path(run, basis)?;
            let same = |p: &[DVec2]| p[0].distance(from) < SAME_M && p[1].distance(to) < SAME_M;
            let k = path.windows(2).position(same)?;
            Some((run, path[k..].to_vec()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;

    fn way(a: [f64; 2], b: [f64; 2]) -> Way {
        Way {
            ends: [a.into(), b.into()],
            half_m: 4.0,
            one_way: false,
            painted: false,
        }
    }

    /// A square block, 200 m a side, with a street across its middle.
    fn square() -> Vec<Way> {
        vec![
            way([0.0, 0.0], [100.0, 0.0]),
            way([200.0, 0.0], [100.1, 0.0]),
            way([200.0, 0.0], [200.0, 200.0]),
            way([200.0, 200.0], [100.0, 200.0]),
            way([100.0, 200.0], [0.0, 200.0]),
            way([0.0, 200.0], [0.0, 0.0]),
            way([100.0, 0.0], [100.0, 200.0]),
        ]
    }

    fn laid(ways: &[Way], known_m: f64) -> Network {
        Network::laid(
            ways,
            &RegionFrame::at(48.85, 2.35).basis(),
            (DVec2::ZERO, known_m),
            true,
        )
    }

    #[test]
    fn stretches_in_a_row_are_one_street() {
        let net = laid(&square(), 1e4);
        let mut points: Vec<usize> = net.streets.iter().map(|s| s.points.len()).collect();
        points.sort_unstable();
        // Round either half, and the one across.
        assert_eq!(points, [2, 4, 4]);
        for street in &net.streets {
            let long = if street.points.len() == 2 {
                200.0
            } else {
                400.0
            };
            assert!((street.length_m - long).abs() < 2.0, "{}", street.length_m);
        }
    }

    #[test]
    fn a_dead_end_is_left_out_unless_more_may_lie_beyond() {
        let mut ways = square();
        ways.push(way([200.0, 200.0], [400.0, 260.0]));
        ways.push(way([400.0, 260.0], [600.0, 300.0]));
        ways.push(way([400.0, 260.0], [420.0, 500.0]));
        // The block's own, now in two where the new one meets it.
        assert_eq!(laid(&ways, 1e4).streets.len(), 4);
        // The end 671 m away is open, the one at 653 m is not.
        assert_eq!(laid(&ways, 660.0).streets.len(), 6);
    }

    #[test]
    fn a_street_drawn_in_two_tiles_counts_once() {
        let mut ways = square();
        ways.extend(square());
        ways.push(way([200.0, 200.0], [200.0, 0.0]));
        assert_eq!(laid(&ways, 1e4).streets.len(), 3);
    }

    #[test]
    fn one_way_streets_lead_only_one_way() {
        // Both halves are driven round from the street across, and back to it.
        let mut ways = square();
        for w in &mut ways {
            w.one_way = true;
        }
        ways[2].ends.reverse();
        ways[3].ends.reverse();
        let net = laid(&ways, 1e4);
        for run in net.leaving.iter().flatten() {
            assert!(net.turned(*run).is_none());
            assert!(net.onward(*run).next().is_some());
        }
    }

    #[test]
    fn a_way_is_found_again_when_more_streets_are_known() {
        let basis = RegionFrame::at(48.85, 2.35).basis();
        let whole = laid(&square(), 1e4);
        let mut ways = square();
        // Without the street across, the block is one long way round.
        ways.pop();
        ways.push(way([0.0, 0.0], [-300.0, 0.0]));
        ways.push(way([200.0, 200.0], [500.0, 200.0]));
        let before = laid(&ways, 250.0);
        let mut found = 0;
        for run in before.leaving.iter().flatten() {
            let path = before.path(*run, &basis).unwrap();
            let Some((_, on)) = whole.same_way([path[0], path[1]], &basis) else {
                continue;
            };
            found += 1;
            assert!(on[0].distance(path[0]) < 0.1 && on[1].distance(path[1]) < 0.1);
        }
        assert_eq!(found, 4);
    }
}
