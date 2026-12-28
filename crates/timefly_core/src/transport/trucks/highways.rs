//! The highways as the settlement tiles draw them, joined into one network of one-way runs.
use std::hash::Hash;
use std::sync::Arc;

use bevy_math::{DVec2, DVec3};

use crate::cell_map::{CellMap, CellSet};

/// The ends of two stretches this near (m) are one place: the street packs cut the highways at
/// their tiles' edges, each simplified on its own.
const JOIN_M: f64 = 0.7;
/// A road this much (m) higher or lower is another one.
const LEVEL_M: f64 = 1.5;
/// The sharpest way on, and the sharpest bend a truck gets round (radians): how far its heading
/// changes from so many metres before a place to as many after it.
const SHARPEST_ON: f64 = 0.6;
const SHARPEST_BEND: f64 = 1.0;
const ABOUT_M: f64 = 8.0;

/// A stretch of highway or slip road as it is drawn, its points in the traffic's direction (one
/// of the two directions, on an undivided road).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stretch {
    /// The middle of the road (m east and south in the region's frame), and the heights (m) of
    /// its right and left edges there.
    pub points: Vec<[f32; 4]>,
    pub half_m: f32,
    pub lanes: u8,
    pub two_way: bool,
    pub ramp: bool,
    /// Carried over a landmark's own deck, whose height the points don't know: no road for the
    /// [`Network`]. The roads drawn there seldom meet the deck anyway.
    pub deck: bool,
}

impl Stretch {
    fn alike(&self, other: &Stretch) -> bool {
        self.half_m == other.half_m
            && (self.lanes, self.two_way, self.ramp, self.deck)
                == (other.lanes, other.two_way, other.ramp, other.deck)
    }
}

fn spot(p: &[f32; 4]) -> (u32, u32) {
    (p[0].to_bits(), p[1].to_bits())
}

/// Strings the pieces of a tile's highways together wherever one leads on to just one other of
/// its kind. The pieces come in any order; the stretches come out in one that depends only on
/// where they are.
pub fn strung(mut pieces: Vec<Stretch>) -> Vec<Stretch> {
    pieces.retain(|s| s.points.len() > 1);
    let ends = |s: &Stretch| (spot(&s.points[0]), spot(&s.points[s.points.len() - 1]));
    pieces.sort_by_key(ends);
    let mut leaving: CellMap<(u32, u32), Vec<usize>> = CellMap::default();
    let mut coming: CellMap<(u32, u32), usize> = CellMap::default();
    for (k, piece) in pieces.iter().enumerate() {
        let (start, end) = ends(piece);
        leaving.entry(start).or_default().push(k);
        *coming.entry(end).or_default() += 1;
    }
    let next = |k: usize| {
        let (_, end) = ends(&pieces[k]);
        match leaving.get(&end).map(Vec::as_slice) {
            Some(&[on]) if coming[&end] == 1 && pieces[k].alike(&pieces[on]) => Some(on),
            _ => None,
        }
    };
    let follow: Vec<Option<usize>> = (0..pieces.len()).map(next).collect();
    let followers: CellSet<usize> = follow.iter().flatten().copied().collect();
    let mut used = vec![false; pieces.len()];
    let mut found = Vec::new();
    // The pieces nothing leads to first; what is left over then are rings.
    let firsts = (0..pieces.len()).filter(|k| !followers.contains(k));
    for first in firsts.chain(0..pieces.len()) {
        if used[first] {
            continue;
        }
        used[first] = true;
        let mut whole = pieces[first].clone();
        let mut at = first;
        while let Some(on) = follow[at].filter(|&on| !used[on]) {
            used[on] = true;
            whole.points.extend_from_slice(&pieces[on].points[1..]);
            at = on;
        }
        found.push(whole);
    }
    found
}

/// Which stretch of which tile a run follows, and whether against its points. It stays the same
/// while the tiles around come and go.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    pub tile: (i64, i64),
    pub stretch: u32,
    pub back: bool,
}

/// A stretch driven one way: its place in the [`Network`] it is of.
pub type Run = usize;

#[derive(Clone, Debug)]
struct Line {
    key: Key,
    stretches: Arc<Vec<Stretch>>,
    length_m: f64,
    onward: Vec<Run>,
    /// The runs that lead to its start.
    feeders: Vec<Run>,
    /// The lowest and highest corners of a box about it.
    bounds: [DVec3; 2],
}

/// The middle of a road at a point: where it is, and how much (m) higher it is for each metre to
/// the right.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Point {
    pub at: DVec3,
    pub tilt: f64,
}

/// Every highway of the tiles about the eye, and which leads on to which.
#[derive(Clone, Debug, Default)]
pub struct Network {
    lines: Vec<Line>,
    places: CellMap<(i64, i64), Run>,
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

impl Line {
    fn stretch(&self) -> &Stretch {
        &self.stretches[self.key.stretch as usize]
    }

    fn len(&self) -> usize {
        self.stretch().points.len()
    }

    fn point(&self, k: usize) -> Point {
        let s = self.stretch();
        let k = if self.key.back { self.len() - 1 - k } else { k };
        let [x, z, right, left] = s.points[k].map(f64::from);
        let tilt = (right - left) / (2.0 * f64::from(s.half_m));
        Point {
            at: DVec3::new(x, (right + left) / 2.0, z),
            tilt: if self.key.back { -tilt } else { tilt },
        }
    }

    /// The way it runs from point `k` over the next [`ABOUT_M`], or over the last to it if `back`.
    fn way(&self, k: usize, back: bool) -> DVec2 {
        let from = flat(self.point(k).at);
        let near = |j: &usize| flat(self.point(*j).at).distance(from) < ABOUT_M;
        let last = self.len() - 1;
        if back {
            let j = (0..k).rev().find(|j| !near(j)).unwrap_or(0);
            from - flat(self.point(j).at)
        } else {
            let j = (k + 1..=last).find(|j| !near(j)).unwrap_or(last);
            flat(self.point(j).at) - from
        }
    }

    /// Whether a truck gets round its bends.
    fn drivable(&self) -> bool {
        (1..self.len() - 1).all(|k| turn(self.way(k, true), self.way(k, false)) < SHARPEST_BEND)
    }
}

/// How far (radians) the heading changes from `a` to `b`.
fn turn(a: DVec2, b: DVec2) -> f64 {
    a.perp_dot(b).atan2(a.dot(b)).abs()
}

impl Network {
    /// Joins the highways of `tiles`. A tile's stretches keep their order from one network to the
    /// next.
    pub fn new(tiles: impl Iterator<Item = ((i64, i64), Arc<Vec<Stretch>>)>) -> Network {
        let mut net = Network::default();
        for (tile, stretches) in tiles {
            net.places.insert(tile, net.lines.len());
            for (k, stretch) in stretches.iter().enumerate() {
                for back in [false, true] {
                    let key = Key {
                        tile,
                        stretch: k as u32,
                        back,
                    };
                    let mut line = Line {
                        key,
                        stretches: stretches.clone(),
                        length_m: 0.0,
                        onward: Vec::new(),
                        feeders: Vec::new(),
                        bounds: [DVec3::MAX, DVec3::MIN],
                    };
                    // A one-way stretch keeps its place here, but nothing drives it back.
                    if !stretch.deck && (!back || stretch.two_way) && line.drivable() {
                        line.length_m = (1..line.len())
                            .map(|k| line.point(k - 1).at.distance(line.point(k).at))
                            .sum();
                        let points = (0..line.len()).map(|k| line.point(k).at);
                        line.bounds =
                            points.fold(line.bounds, |[low, high], p| [low.min(p), high.max(p)]);
                    }
                    net.lines.push(line);
                }
            }
        }
        net.join();
        net
    }

    fn join(&mut self) {
        let cell = |p: DVec3| flat(p).floor().as_ivec2();
        let mut starts: CellMap<(i32, i32), Vec<Run>> = CellMap::default();
        for run in self.runs() {
            let c = cell(self.lines[run].point(0).at);
            starts.entry((c.x, c.y)).or_default().push(run);
        }
        let runs: Vec<Run> = self.runs().collect();
        for run in runs {
            let line = &self.lines[run];
            let last = line.len() - 1;
            let (end, way, key) = (line.point(last).at, line.way(last, true), line.key);
            let c = cell(end);
            let mut onward: Vec<Run> = (-1..=1)
                .flat_map(|x| (-1..=1).map(move |z| (c.x + x, c.y + z)))
                .filter_map(|c| starts.get(&c))
                .flatten()
                .copied()
                .filter(|&next| {
                    let to = &self.lines[next];
                    let start = to.point(0).at;
                    // Not back along the road it came by.
                    let turned = to.key.tile == key.tile && to.key.stretch == key.stretch;
                    !(turned && to.key.back != key.back)
                        && flat(start).distance(flat(end)) < JOIN_M
                        && (start.y - end.y).abs() < LEVEL_M
                        && turn(way, to.way(0, false)) < SHARPEST_ON
                })
                .collect();
            onward.sort_unstable();
            for &next in &onward {
                self.lines[next].feeders.push(run);
            }
            self.lines[run].onward = onward;
        }
    }

    /// Every run there is.
    pub fn runs(&self) -> impl Iterator<Item = Run> {
        let lines = self.lines.iter().enumerate();
        lines.filter(|(_, l)| l.length_m > 0.0).map(|(run, _)| run)
    }

    pub fn is_empty(&self) -> bool {
        self.runs().next().is_none()
    }

    /// How many runs' places it has.
    pub fn size(&self) -> usize {
        self.lines.len()
    }

    pub fn key(&self, run: Run) -> Key {
        self.lines[run].key
    }

    /// The run another network called `key`, if its tile is still here.
    pub fn find(&self, key: Key) -> Option<Run> {
        let first = self.places.get(&key.tile)?;
        let run = first + 2 * key.stretch as usize + usize::from(key.back);
        (self.lines.get(run)?.key == key).then_some(run)
    }

    pub fn onward(&self, run: Run) -> &[Run] {
        &self.lines[run].onward
    }

    /// The runs that lead to this one's start.
    pub fn feeders(&self, run: Run) -> &[Run] {
        &self.lines[run].feeders
    }

    /// Whether several do.
    pub fn merges(&self, run: Run) -> bool {
        self.feeders(run).len() > 1
    }

    /// How far (m) `eye` is from the box about a run.
    pub fn apart_m(&self, run: Run, eye: DVec3) -> f64 {
        let [low, high] = self.lines[run].bounds;
        eye.clamp(low, high).distance(eye)
    }

    pub fn length_m(&self, run: Run) -> f64 {
        self.lines[run].length_m
    }

    pub fn is_ramp(&self, run: Run) -> bool {
        self.lines[run].stretch().ramp
    }

    /// Its points, in the direction it is driven.
    pub fn points(&self, run: Run) -> impl ExactSizeIterator<Item = Point> + '_ {
        let line = &self.lines[run];
        (0..line.len()).map(|k| line.point(k))
    }

    pub fn end(&self, run: Run) -> DVec3 {
        let line = &self.lines[run];
        line.point(line.len() - 1).at
    }

    /// How many lanes its direction has, and how far (m) to the right of the road's middle a
    /// truck drives in lane `lane`, counted from the slow side.
    pub fn lanes(&self, run: Run) -> u8 {
        let s = self.lines[run].stretch();
        if s.two_way {
            (s.lanes / 2).max(1)
        } else {
            s.lanes.max(1)
        }
    }

    pub fn lane_m(&self, run: Run, lane: u8, left: bool) -> f64 {
        let s = self.lines[run].stretch();
        let half = f64::from(s.half_m);
        let width = 2.0 * half / f64::from(s.lanes.max(1));
        let lane = f64::from(lane.min(self.lanes(run) - 1));
        let right = half - width * (lane + 0.5);
        if left { -right } else { right }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(points: &[[f32; 2]], ramp: bool) -> Stretch {
        Stretch {
            points: points.iter().map(|p| [p[0], p[1], 1.0, 2.0]).collect(),
            half_m: if ramp { 3.0 } else { 6.0 },
            lanes: if ramp { 1 } else { 3 },
            two_way: false,
            ramp,
            deck: false,
        }
    }

    fn net(tiles: Vec<Vec<Stretch>>) -> Network {
        let tiles = tiles.into_iter().enumerate();
        Network::new(tiles.map(|(k, t)| ((k as i64, 0), Arc::new(t))))
    }

    #[test]
    fn pieces_string_together_but_not_past_a_fork() {
        let a = piece(&[[0.0, 0.0], [10.0, 0.0]], false);
        let b = piece(&[[10.0, 0.0], [20.0, 0.0]], false);
        let c = piece(&[[20.0, 0.0], [30.0, 0.0]], false);
        let exit = piece(&[[20.0, 0.0], [30.0, 4.0]], true);
        let once = strung(vec![c.clone(), exit.clone(), a.clone(), b.clone()]);
        assert_eq!(once.len(), 3);
        assert_eq!(once[0].points.len(), 3);
        assert_eq!(once, strung(vec![b, a, c, exit]));
        let ring = [[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 0.0]];
        let ring: Vec<_> = ring.windows(2).map(|p| piece(p, false)).collect();
        assert_eq!(strung(ring)[0].points.len(), 4);
    }

    #[test]
    fn stretches_join_across_tiles_and_never_turn_back() {
        let west = piece(&[[0.0, 0.0], [100.0, 0.0]], false);
        let mut both = piece(&[[100.4, 0.2], [200.0, 0.0]], false);
        both.two_way = true;
        both.lanes = 4;
        let over = Stretch {
            points: vec![[100.0, 0.0, 9.0, 9.0], [200.0, 1.0, 9.0, 9.0]],
            ..west.clone()
        };
        let net = net(vec![vec![west], vec![both, over]]);
        assert_eq!(net.runs().collect::<Vec<_>>(), [0, 2, 3, 4]);
        assert_eq!(net.onward(0), [2]);
        assert!(net.onward(2).is_empty() && net.onward(3).is_empty());
        assert!(!net.merges(2));
        for run in net.runs() {
            assert_eq!(net.find(net.key(run)), Some(run));
        }
        let gone = Key {
            tile: (7, 7),
            stretch: 0,
            back: false,
        };
        assert_eq!(net.find(gone), None);
    }

    #[test]
    fn lanes_count_from_the_side_trucks_keep_to() {
        let mut both = piece(&[[0.0, 0.0], [100.0, 0.0]], false);
        both.two_way = true;
        both.lanes = 4;
        let net = net(vec![vec![piece(&[[0.0, 0.0], [100.0, 0.0]], false), both]]);
        assert_eq!([0, 1, 2].map(|l| net.lane_m(0, l, false)), [4.0, 0.0, -4.0]);
        assert_eq!(net.lane_m(0, 0, true), -4.0);
        assert_eq!((net.lanes(2), net.lane_m(2, 0, false)), (2, 4.5));
        // The right edge is the lower one; driven back, it is the left one.
        let tilt = |run| net.points(run).next().unwrap().tilt;
        assert!(tilt(2) < 0.0 && tilt(3) == -tilt(2));
    }
}
