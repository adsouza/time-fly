//! Names for a tile's streets. A street keeps its name through every crossing it runs straight
//! over, its neighbours in the same direction take the next ones, and the streets across them
//! take the other halves of the same pairs, so matched pairs meet about every eighth crossing.

use bevy_math::DVec2;
use timefly_core::cell_map::CellMap;
use timefly_core::settlement::city::street_signs::{PAIRS, name_cell};

use crate::street_detail::Street;

/// How many of the pairs one tile's streets use; its neighbours use the others.
const TILE_PAIRS: usize = PAIRS / 2;
/// The cosine of the sharpest turn (some 32°) a street takes at a crossing and keeps its name.
const ONWARD: f64 = -0.85;
/// The two carriageways of a divided street lie no farther apart than this (m).
const DIVIDED_M: f64 = 28.0;
/// The edges of blocks along one street line up this closely (m).
const LINED_UP_M: f64 = 8.0;

/// The names (cells of the street signs' atlas) of a tile's streets.
pub struct Names {
    cells: Vec<u8>,
    ends: CellMap<(i64, i64), Vec<(usize, DVec2)>>,
}

fn node(p: DVec2) -> (i64, i64) {
    let k = (p * 1000.0).round().as_i64vec2();
    (k.x, k.y)
}

/// The lines of one street: their length, their directions doubled (so opposite ones agree)
/// and their ends, weighted by length.
#[derive(Copy, Clone, Default)]
struct Chain {
    len: f64,
    doubled: DVec2,
    middle: DVec2,
    ends: [DVec2; 2],
    one_way: bool,
}

/// `d` turned `k` times as far from the x axis.
fn wound(d: DVec2, k: f64) -> DVec2 {
    DVec2::from_angle(d.to_angle() * k)
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

impl Names {
    /// Names streets that meet at their ends. `turn` (0 or 1) picks the half of the pairs.
    pub fn of_network(streets: &[Street], turn: usize) -> Self {
        let mut ends: CellMap<(i64, i64), Vec<(usize, DVec2)>> = CellMap::default();
        for (i, s) in streets.iter().enumerate() {
            let Some(dir) = (s.b - s.a).try_normalize() else {
                continue;
            };
            ends.entry(node(s.a)).or_default().push((i, dir));
            ends.entry(node(s.b)).or_default().push((i, -dir));
        }
        let mut parent: Vec<usize> = (0..streets.len()).collect();
        for at in ends.values() {
            join_onward(at, &mut parent);
        }
        let carriageways = |a: &Chain, b: &Chain, gap: f64, axis: DVec2| {
            let span = |c: &Chain| {
                let [p, q] = c.ends.map(|e| e.dot(axis));
                (p.min(q), p.max(q))
            };
            let (a_span, b_span) = (span(a), span(b));
            let shared = a_span.1.min(b_span.1) - a_span.0.max(b_span.0);
            a.one_way && b.one_way && gap < DIVIDED_M && shared > 0.5 * a.len.min(b.len)
        };
        let cells = number(streets, &mut parent, turn, carriageways);
        Self { cells, ends }
    }

    /// Names the streets that run along blocks' edges, which stop short of each other.
    pub fn of_blocks(streets: &[Street], turn: usize) -> Vec<u8> {
        let mut parent: Vec<usize> = (0..streets.len()).collect();
        number(streets, &mut parent, turn, |_, _, gap, _| gap < LINED_UP_M)
    }

    /// The street that leaves the crossing `at` along `dir`: its index and its name.
    pub fn leaving(&self, at: DVec2, dir: DVec2) -> Option<(usize, u8)> {
        let ends = self.ends.get(&node(at))?;
        let (i, along) = ends
            .iter()
            .max_by(|a, b| a.1.dot(dir).total_cmp(&b.1.dot(dir)))?;
        (along.dot(dir) > 0.99).then(|| (*i, self.cells[*i]))
    }
}

/// Joins the streets at one crossing that run on into each other, the straightest first.
fn join_onward(at: &[(usize, DVec2)], parent: &mut [usize]) {
    let mut pairs = Vec::new();
    for (k, (i, d)) in at.iter().enumerate() {
        for (j, e) in &at[k + 1..] {
            if d.dot(*e) < ONWARD {
                pairs.push((d.dot(*e), *i, *j));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut joined = Vec::new();
    for (_, i, j) in pairs {
        if joined.contains(&i) || joined.contains(&j) {
            continue;
        }
        joined.extend([i, j]);
        let (a, b) = (root(parent, i), root(parent, j));
        parent[a.max(b)] = a.min(b);
    }
}

/// Each street's name: the streets of each direction in order across the tile. `same` tells
/// whether two neighbours, their `gap` (m) and direction, are one street.
fn number(
    streets: &[Street],
    parent: &mut [usize],
    turn: usize,
    same: impl Fn(&Chain, &Chain, f64, DVec2) -> bool,
) -> Vec<u8> {
    let roots: Vec<usize> = (0..streets.len()).map(|i| root(parent, i)).collect();
    let mut chains: CellMap<usize, Chain> = CellMap::default();
    let mut grid = DVec2::ZERO;
    for (s, &r) in streets.iter().zip(&roots) {
        let d = s.b - s.a;
        let len = d.length();
        if len < 1e-6 {
            continue;
        }
        grid += wound(d, 4.0) * len;
        let c = chains.entry(r).or_insert_with(|| Chain {
            ends: [s.a, s.b],
            one_way: true,
            ..Default::default()
        });
        c.doubled += wound(d, 2.0) * len;
        c.middle += (s.a + s.b) * 0.5 * len;
        c.len += len;
        c.one_way &= s.one_way;
        let axis = c.ends[1] - c.ends[0];
        for p in [s.a, s.b] {
            if (p - c.ends[1]).dot(axis) > 0.0 {
                c.ends[1] = p;
            } else if (p - c.ends[0]).dot(axis) < 0.0 {
                c.ends[0] = p;
            }
        }
    }
    let grid = wound(grid.normalize_or(DVec2::X), 0.25);
    let mut lanes: [Vec<(f64, usize)>; 2] = Default::default();
    for (&r, c) in &chains {
        let along = wound(c.doubled.normalize_or(DVec2::X), 0.5);
        let across = along.dot(grid).abs() < std::f64::consts::FRAC_1_SQRT_2;
        let side = if across { grid } else { grid.perp() };
        lanes[usize::from(across)].push(((c.middle / c.len).dot(side), r));
    }
    let mut named: CellMap<usize, u8> = CellMap::default();
    for (across, lane) in lanes.iter_mut().enumerate() {
        let axis = if across == 1 { grid.perp() } else { grid };
        lane.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut k = 0;
        for i in 0..lane.len() {
            let (off, r) = lane[i];
            if i > 0 {
                let (before, q) = lane[i - 1];
                if !same(&chains[&q], &chains[&r], off - before, axis) {
                    k += 1;
                }
            }
            let pair = turn % 2 * TILE_PAIRS + k % TILE_PAIRS;
            named.insert(r, name_cell(pair, across == 1));
        }
    }
    roots
        .iter()
        .map(|r| named.get(r).copied().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street_detail::Kerbs;
    use timefly_core::settlement::city::street_detail::Cycle;

    fn street(a: DVec2, b: DVec2, one_way: bool) -> Street {
        Street {
            a,
            b,
            half: 5.0,
            kerbs: Kerbs {
                sidewalk_m: [3.0; 2],
                walked: true,
                cycle: [Cycle::None; 2],
                cycle_path: false,
                surface: None,
                crossing: None,
                paving: crate::paving::CONCRETE,
                guessed: [false; 2],
            },
            one_way,
        }
    }

    /// A grid of `n` by `n` streets 100 m apart, turned by `angle`.
    fn grid(n: usize, angle: f64) -> Vec<Street> {
        let at = |x: usize, y: usize| {
            DVec2::from_angle(angle).rotate(DVec2::new(x as f64, y as f64) * 100.0)
        };
        let mut streets = Vec::new();
        for k in 0..n {
            for i in 0..n - 1 {
                streets.push(street(at(i, k), at(i + 1, k), false));
                streets.push(street(at(k, i + 1), at(k, i), false));
            }
        }
        streets
    }

    #[test]
    fn a_street_keeps_its_name_and_every_eighth_crossing_matches() {
        for angle in [0.0, 0.5, 1.2] {
            let streets = grid(9, angle);
            let names = Names::of_network(&streets, 0);
            let turned = |v: DVec2| DVec2::from_angle(angle).rotate(v);
            let mut matched = 0;
            for x in 1..8 {
                for y in 1..8 {
                    let at = turned(DVec2::new(x as f64, y as f64) * 100.0);
                    let name = |d: DVec2| names.leaving(at, turned(d)).expect("a street").1;
                    let (along, across) = (name(DVec2::X), name(DVec2::Y));
                    assert_eq!(along, name(-DVec2::X));
                    assert_eq!(across, name(-DVec2::Y));
                    assert_ne!(along % 2, across % 2, "one half of a pair each way");
                    matched += usize::from(along / 2 == across / 2);
                }
            }
            assert!((6..=8).contains(&matched), "{matched} at {angle}");
        }
    }

    #[test]
    fn neighbouring_tiles_use_different_names() {
        let streets = grid(9, 0.3);
        let names = |turn| {
            let mut cells = Names::of_network(&streets, turn).cells;
            cells.sort_unstable();
            cells.dedup();
            cells
        };
        assert_eq!(names(0).len(), PAIRS);
        assert!(names(0).iter().all(|c| !names(1).contains(c)));
    }

    #[test]
    fn a_divided_street_has_one_name() {
        let line = |y: f64, one_way| street(DVec2::new(0.0, y), DVec2::new(300.0, y), one_way);
        let streets = [line(0.0, true), line(18.0, true), line(120.0, false)];
        let cells = Names::of_network(&streets, 0).cells;
        assert_eq!(cells[0], cells[1]);
        assert_ne!(cells[1], cells[2]);
        let streets = [line(0.0, false), line(18.0, false)];
        let cells = Names::of_network(&streets, 0).cells;
        assert_ne!(cells[0], cells[1], "two narrow streets close together");
    }

    #[test]
    fn blocks_in_line_share_a_street() {
        let edge = |x: f64, y: f64| street(DVec2::new(x, y), DVec2::new(x + 80.0, y), false);
        let cells = Names::of_blocks(&[edge(0.0, 0.0), edge(100.0, 1.0), edge(0.0, 90.0)], 0);
        assert_eq!(cells[0], cells[1]);
        assert_ne!(cells[0], cells[2]);
    }
}
