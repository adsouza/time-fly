//! How high the elevated lines run.
//!
//! The map has a deck so far over the ground at each point of it. A line doesn't follow every
//! dip and bank below: from its highest points it falls no steeper than [`GRADE`], so it strides
//! over a valley as the real ones do. It comes down to the tracks on the ground, and to the
//! tunnels, by ramps of at most [`RAMP`], and lies level along the platforms.

use std::collections::HashMap;
use std::sync::LazyLock;

use bevy_math::DVec2;

use super::{EAST_M, NORTH_M, ORIGIN, TABLE, Track, point, stations};
use crate::deep_time::CalendarYear;
use crate::region::frame::FrameBasis;

/// How steeply a deck comes down from its high points, and a ramp to the ground at most.
const GRADE: f64 = 0.02;
const RAMP: f64 = 0.045;
/// How far off (m) its place in a station a track's point may lie.
const OFF_M: f64 = 0.12;

/// The table's tracks as a net of joints.
struct Net {
    /// From the origin (m, east and north).
    joints: Vec<DVec2>,
    /// How far over the ground the map has each: 0 on the ground.
    rises: Vec<f64>,
    /// Each track's joints.
    tracks: Vec<Vec<u32>>,
    /// The joints beside each hall's platforms.
    halls: Vec<Vec<Vec<u32>>>,
    near: Vec<Vec<(u32, f64)>>,
    /// The number of each track's first piece; its others follow it.
    firsts: Vec<u32>,
    /// Whether a piece needs a handrail on its left and on its right: there is no platform or
    /// other track there.
    rails: Vec<[bool; 2]>,
    bents: Vec<Crossbeam>,
}

/// A bent of the net: between two joints of a track.
struct Crossbeam {
    track: u32,
    joint: u32,
    /// How far on to the next joint, from 0 to 1.
    share: f64,
    reach: [f64; 2],
}

/// How far apart (m) the bents stand, and the least that two may.
const BENT_M: f64 = 15.0;
const CLOSE_M: f64 = 9.0;
/// Tracks nearer to each other than this (m) share a deck.
const SHARED_M: f64 = 7.5;

static NET: LazyLock<Net> = LazyLock::new(|| Net::new(&TABLE.tracks));

impl Net {
    fn new(table: &[Track]) -> Self {
        let mut known = HashMap::new();
        let (mut joints, mut rises) = (Vec::new(), Vec::new());
        let mut tracks = Vec::with_capacity(table.len());
        for track in table {
            let mut at = [0i32; 2];
            let mut own = Vec::with_capacity(track.at.len() / 2);
            for step in track.at.as_chunks::<2>().0 {
                at = [at[0] + step[0], at[1] + step[1]];
                let joint = *known.entry(at).or_insert_with(|| {
                    joints.push(DVec2::from(at.map(f64::from)) / 100.0);
                    rises.push(f64::INFINITY);
                    joints.len() as u32 - 1
                });
                let rise = &mut rises[joint as usize];
                *rise = rise.min(track.rise);
                own.push(joint);
            }
            tracks.push(own);
        }
        let mut near = vec![Vec::new(); joints.len()];
        for track in &tracks {
            for &[a, b] in track.array_windows() {
                let away = joints[a as usize].distance(joints[b as usize]);
                near[a as usize].push((b, away));
                near[b as usize].push((a, away));
            }
        }
        let mut net = Self {
            joints,
            rises,
            tracks,
            halls: Vec::new(),
            near,
            firsts: Vec::new(),
            rails: Vec::new(),
            bents: Vec::new(),
        };
        net.halls = stations().iter().map(|s| net.beside(s)).collect();
        net.furnish(table);
        net
    }

    /// Finds where the decks have handrails, and stands them on their bents.
    fn furnish(&mut self, table: &[Track]) {
        let mut pieces = Vec::new();
        for (number, joints) in self.tracks.iter().enumerate() {
            self.firsts.push(pieces.len() as u32);
            pieces.extend(joints.array_windows().map(|&[a, b]| (number, a, b)));
        }
        const BIN_M: f64 = 40.0;
        let bin = |p: DVec2| (p / BIN_M).floor().as_ivec2();
        let mut bins: HashMap<_, Vec<usize>> = HashMap::new();
        for (i, &(_, a, b)) in pieces.iter().enumerate() {
            let middle = self.joints[a as usize].midpoint(self.joints[b as usize]);
            bins.entry(bin(middle)).or_default().push(i);
        }
        // The tracks on one deck with a piece: how far each lies to the left of `p`, and where on
        // it (its piece, and the share of that).
        let beside = |piece: usize, p: DVec2| {
            let (track, a, b) = pieces[piece];
            let way = (self.joints[b as usize] - self.joints[a as usize]).normalize();
            let here = bin(p);
            let near =
                (-1..=1).flat_map(|x| (-1..=1).map(move |y| here + bevy_math::IVec2::new(x, y)));
            let mut found: Vec<(f64, usize, f64)> = near
                .filter_map(|k| bins.get(&k))
                .flatten()
                .filter_map(|&i| {
                    let (other, c, d) = pieces[i];
                    let (from, to) = (self.joints[c as usize], self.joints[d as usize]);
                    let (s, t) = ((from - p).dot(way), (to - p).dot(way));
                    let level = |t: usize| (table[t].rise, table[t].since);
                    let across = s * t <= 0.0 && (t - s).abs() > 0.9 * from.distance(to);
                    if !across || level(other) != level(track) {
                        return None;
                    }
                    let share = s / (s - t);
                    Some(((from.lerp(to, share) - p).dot(way.perp()), i, share))
                })
                .collect();
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            let on = found.iter().position(|f| f.1 == piece)?;
            let gap = |i: usize| found[i + 1].0 - found[i].0 > SHARED_M;
            let low = (0..on).rev().find(|&i| gap(i)).map_or(0, |i| i + 1);
            let high = (on..found.len() - 1)
                .find(|&i| gap(i))
                .unwrap_or(found.len() - 1);
            Some(found[low..=high].to_vec())
        };
        let platforms: Vec<u32> = self.halls.iter().flatten().flatten().copied().collect();
        let mut stops = vec![false; self.joints.len()];
        platforms.iter().for_each(|&i| stops[i as usize] = true);
        let mut marks: Vec<Vec<f64>> = vec![Vec::new(); self.tracks.len()];
        let mut starts = Vec::with_capacity(pieces.len());
        let mut along = 0.0;
        for (i, &(track, a, b)) in pieces.iter().enumerate() {
            if self.firsts[track] as usize == i {
                along = 0.0;
            }
            starts.push(along);
            along += self.joints[a as usize].distance(self.joints[b as usize]);
        }
        for (i, &(track, a, b)) in pieces.iter().enumerate() {
            let raised = table[track].rise > 0.0 && !table[track].under;
            let (from, to) = (self.joints[a as usize], self.joints[b as usize]);
            let own = raised.then(|| beside(i, from.midpoint(to))).flatten();
            let Some(own) = own else {
                self.rails.push([false; 2]);
                continue;
            };
            let platform = stops[a as usize] || stops[b as usize];
            let outer = [own[own.len() - 1].0 < 1.0, own[0].0 > -1.0];
            self.rails.push(outer.map(|o| o && !platform));
            let length = from.distance(to);
            let mut at = ((starts[i] / BENT_M - 0.5).ceil() + 0.5) * BENT_M - starts[i];
            while at < length {
                let place = starts[i] + at;
                if marks[track].iter().all(|m| (m - place).abs() > CLOSE_M)
                    && let Some(deck) = beside(i, from.lerp(to, at / length))
                {
                    for &(_, piece, share) in &deck {
                        let (other, c, d) = pieces[piece];
                        let long = self.joints[c as usize].distance(self.joints[d as usize]);
                        marks[other].push(starts[piece] + share * long);
                    }
                    self.bents.push(Crossbeam {
                        track: track as u32,
                        joint: i as u32 - self.firsts[track],
                        share: at / length,
                        reach: [deck[0].0, deck[deck.len() - 1].0],
                    });
                }
                at += BENT_M;
            }
        }
    }

    /// The joints beside the platforms of each of a station's halls.
    fn beside(&self, station: &super::Station) -> Vec<Vec<u32>> {
        let anchor = station.measured(DVec2::ZERO);
        let near: Vec<u32> = (0..self.joints.len() as u32)
            .filter(|&i| self.joints[i as usize].distance_squared(anchor) < 200.0 * 200.0)
            .collect();
        // Two decks over each other: the map has the second a story higher.
        let stacked = station.halls.len() > 1;
        let halls = station.halls.iter().enumerate();
        halls
            .map(|(number, hall)| {
                let own = |&i: &u32| {
                    let rise = self.rises[i as usize];
                    let upper = rise > 10.0;
                    if rise == 0.0 || (stacked && upper != (number > 0)) {
                        return false;
                    }
                    let p = self.joints[i as usize] - anchor;
                    hall.axis.array_windows().any(|&[a, b]| {
                        let (a, b) = (DVec2::from(a), DVec2::from(b));
                        let d = (b - a).normalize();
                        let (s, t) = ((p - a).dot(d), (p - a).dot(d.perp()));
                        (-0.5..a.distance(b) + 0.5).contains(&s)
                            && hall.tracks.iter().any(|k| (k - t).abs() < OFF_M)
                    })
                };
                near.iter().copied().filter(own).collect()
            })
            .collect()
    }

    /// Passes heights on along the tracks: whatever `better` of two there is, `fall` less (or more)
    /// for each metre on.
    fn spread(
        &self,
        heights: &mut [f64],
        mut queue: Vec<u32>,
        fall: f64,
        better: fn(f64, f64) -> bool,
    ) {
        while let Some(i) = queue.pop() {
            for &(next, away) in &self.near[i as usize] {
                let n = next as usize;
                let passed = heights[i as usize] - fall * away;
                if self.rises[n] > 0.0 && better(passed, heights[n]) {
                    heights[n] = passed;
                    queue.push(next);
                }
            }
        }
    }

    fn heights(&self, ground: &[f64]) -> Vec<f64> {
        let mut heights: Vec<f64> = ground.iter().zip(&self.rises).map(|(g, r)| g + r).collect();
        let raised = |net: &Self| -> Vec<u32> {
            (0..net.joints.len() as u32)
                .filter(|&i| net.rises[i as usize] > 0.0)
                .collect()
        };
        let halls = || self.halls.iter().flatten().filter(|h| !h.is_empty());
        let mut queue = raised(self);
        for _ in 0..4 {
            self.spread(&mut heights, queue, GRADE, |a, b| a > b + 1e-3);
            queue = Vec::new();
            for hall in halls() {
                let high = hall.iter().map(|&i| heights[i as usize]);
                let high = high.fold(f64::NEG_INFINITY, f64::max);
                for &i in hall {
                    if heights[i as usize] < high - 1e-3 {
                        heights[i as usize] = high;
                        queue.push(i);
                    }
                }
            }
        }
        // Down to the ground's own tracks.
        let mut queue: Vec<u32> = (0..self.joints.len() as u32)
            .filter(|&i| self.rises[i as usize] == 0.0)
            .collect();
        for _ in 0..4 {
            self.spread(&mut heights, queue, -RAMP, |a, b| a < b - 1e-3);
            queue = Vec::new();
            for hall in halls() {
                let low = hall.iter().map(|&i| heights[i as usize]);
                let low = low.fold(f64::INFINITY, f64::min);
                for &i in hall {
                    if heights[i as usize] > low + 1e-3 {
                        heights[i as usize] = low;
                        queue.push(i);
                    }
                }
            }
        }
        heights
    }
}

/// A piece of track to be drawn.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub number: u32,
    /// Its ends in the region (m).
    pub a: DVec2,
    pub b: DVec2,
    /// The deck's heights there (m), where it isn't on the ground.
    pub deck: Option<[f64; 2]>,
    /// Whether it has a handrail on its left and on its right.
    pub rails: [bool; 2],
}

/// A row of columns under a deck, and the beam over them.
#[derive(Clone, Copy, Debug)]
pub struct Bent {
    /// The deck there: its place on one of the tracks, the way that runs, and its height (m).
    pub at: DVec2,
    pub way: DVec2,
    pub height: f64,
    /// How far (m) to the right of that track the leftmost and the rightmost lie.
    pub reach: [f64; 2],
}

/// A part of a train's way: a piece of track.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub piece: Piece,
    /// Whether the train runs from its end to its start.
    pub back: bool,
    /// Whether it is under something.
    pub hidden: bool,
    /// Its length (m) in the table's own measure, which the calls are given in.
    pub length_m: f64,
}

/// The lines laid out in a region.
pub struct Decks {
    pub year: CalendarYear,
    at: Vec<DVec2>,
    heights: Vec<f64>,
}

impl Decks {
    /// Lays them over the region of `basis`, whose `ground` (or water) is so high (m). `None`
    /// where there are none.
    pub fn new(
        basis: &FrameBasis,
        year: CalendarYear,
        ground: impl Fn(DVec2) -> f64,
    ) -> Option<Self> {
        if year < super::FIRST_STATIONS || !super::in_new_york(basis) {
            return None;
        }
        let at: Vec<DVec2> = NET
            .joints
            .iter()
            .map(|p| point(basis, ORIGIN[0] + p.y / NORTH_M, ORIGIN[1] + p.x / *EAST_M))
            .collect::<Option<_>>()?;
        let ground: Vec<f64> = at.iter().map(|&p| ground(p)).collect();
        Some(Self {
            year,
            heights: NET.heights(&ground),
            at,
        })
    }

    fn piece(&self, track: usize, joint: usize) -> Piece {
        let [a, b] = [0, 1].map(|i| NET.tracks[track][joint + i] as usize);
        let number = NET.firsts[track] + joint as u32;
        Piece {
            number,
            a: self.at[a],
            b: self.at[b],
            deck: (TABLE.tracks[track].rise > 0.0).then(|| [a, b].map(|i| self.heights[i])),
            rails: NET.rails[number as usize],
        }
    }

    fn runs(&self, track: usize) -> bool {
        let track = &TABLE.tracks[track];
        self.year >= CalendarYear(i32::from(track.since)) && !track.under
    }

    /// The pieces of track there are this year, but for those that are under something.
    pub fn pieces(&self) -> impl Iterator<Item = Piece> + '_ {
        let open = (0..NET.tracks.len()).filter(|&t| self.runs(t));
        open.flat_map(move |t| (1..NET.tracks[t].len()).map(move |j| self.piece(t, j - 1)))
    }

    /// The bents the decks stand on this year.
    pub fn bents(&self) -> impl Iterator<Item = Bent> + '_ {
        let open = NET.bents.iter().filter(|b| self.runs(b.track as usize));
        open.map(|bent| {
            let piece = self.piece(bent.track as usize, bent.joint as usize);
            let [low, high] = piece.deck.expect("bents stand under decks only");
            Bent {
                at: piece.a.lerp(piece.b, bent.share),
                way: (piece.b - piece.a).normalize(),
                height: low + (high - low) * bent.share,
                // The table's north is up, and the region's is down.
                reach: [-bent.reach[1], -bent.reach[0]],
            }
        })
    }

    /// Where trains come out of the ground: the mouths, and the way in.
    pub fn mouths(&self) -> Vec<(DVec2, DVec2)> {
        let mut found: Vec<(DVec2, DVec2)> = Vec::new();
        let running = TABLE
            .trips
            .iter()
            .filter(|t| self.year >= CalendarYear(i32::from(t.since)));
        for leg in running.flat_map(|t| &t.legs) {
            let way = self.way(leg);
            let ends = [way.first(), way.last()].map(|s| s.expect("a leg has tracks"));
            for (inward, step) in ends.into_iter().enumerate() {
                if !leg.tunnels[inward] || step.hidden {
                    continue;
                }
                let into = inward == 1;
                let forward = into != step.back;
                let Piece { a, b, .. } = step.piece;
                let (from, at) = if forward { (a, b) } else { (b, a) };
                if found.iter().all(|m| m.0 != at) {
                    found.push((at, (at - from).normalize()));
                }
            }
        }
        found
    }

    /// How high (m) the rails lie along a station's hall.
    pub fn rails(&self, station: usize, hall: usize) -> f64 {
        let joints = &NET.halls[station][hall];
        self.heights[joints[0] as usize]
    }

    /// The way over the tracks of one of a trip's legs.
    pub fn way(&self, leg: &super::trips::Leg) -> Vec<Step> {
        let mut way = Vec::new();
        for &signed in &leg.tracks {
            let track = signed.unsigned_abs() as usize - 1;
            let joints = &NET.tracks[track];
            let step = |joint: usize| {
                let [a, b] = [0, 1].map(|i| NET.joints[joints[joint + i] as usize]);
                Step {
                    piece: self.piece(track, joint),
                    back: signed < 0,
                    hidden: TABLE.tracks[track].under,
                    length_m: a.distance(b),
                }
            };
            let pieces = 0..joints.len() - 1;
            if signed > 0 {
                way.extend(pieces.map(step));
            } else {
                way.extend(pieces.rev().map(step));
            }
        }
        way
    }
}

/// How long (m) a leg's way is in the table's own measure, which its calls are given in.
pub(super) fn length_m(tracks: &[i32]) -> f64 {
    let joints = |t: &i32| &NET.tracks[t.unsigned_abs() as usize - 1];
    let long = |t: &i32| {
        let steps = joints(t).array_windows();
        steps
            .map(|&[a, b]| NET.joints[a as usize].distance(NET.joints[b as usize]))
            .sum::<f64>()
    };
    tracks.iter().map(long).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grade(net: &Net, heights: &[f64]) -> f64 {
        let mut most = 0.0f64;
        for (i, others) in net.near.iter().enumerate() {
            for &(j, away) in others {
                let raised = net.rises[i] > 0.0 && net.rises[j as usize] > 0.0;
                if raised && away > 1.0 {
                    most = most.max((heights[i] - heights[j as usize]).abs() / away);
                }
            }
        }
        most
    }

    #[test]
    fn every_track_is_one_net() {
        let net = &*NET;
        assert!(net.joints.len() > 10_000);
        // No track of a trip ends but where the trip does.
        for leg in TABLE.trips.iter().flat_map(|t| &t.legs) {
            let ends = leg.tracks.iter().map(|&signed: &i32| {
                let own = &net.tracks[signed.unsigned_abs() as usize - 1];
                let [first, last] = [own[0], own[own.len() - 1]];
                if signed > 0 {
                    [first, last]
                } else {
                    [last, first]
                }
            });
            let ends: Vec<_> = ends.collect();
            assert!(ends.array_windows().all(|[a, b]| a[1] == b[0]));
        }
        for (station, halls) in stations().iter().zip(&net.halls) {
            for (hall, joints) in station.halls.iter().zip(halls) {
                let least = 2 * hall.tracks.len().min(2);
                assert!(joints.len() >= least, "{} {}", station.name, joints.len());
            }
        }
    }

    #[test]
    fn decks_stride_over_valleys_and_lie_level_at_the_platforms() {
        let net = &*NET;
        // Hills 14 m high, 700 m apart.
        let hill = |p: &DVec2| 10.0 + 7.0 * (p.x / 110.0).sin() * (p.y / 130.0).cos();
        let ground: Vec<f64> = net.joints.iter().map(hill).collect();
        let heights = net.heights(&ground);
        assert!(grade(net, &heights) < RAMP + 1e-3);
        for halls in &net.halls {
            for joints in halls {
                let at = |i: &u32| heights[*i as usize];
                let first = at(&joints[0]);
                assert!(joints.iter().all(|i| (at(i) - first).abs() < 0.02));
            }
        }
        // Over most of its length a deck is as high as the map has it, or higher.
        let raised = || (0..heights.len()).filter(|&i| net.rises[i] > 0.0);
        let low = raised().filter(|&i| heights[i] < ground[i] + net.rises[i] - 0.01);
        assert!(low.count() * 8 < raised().count());
        for i in 0..heights.len() {
            if net.rises[i] == 0.0 {
                assert_eq!(heights[i], ground[i]);
            }
        }
    }

    #[test]
    fn decks_stand_on_bents() {
        let net = &*NET;
        let raised = |t: usize| TABLE.tracks[t].rise > 0.0 && !TABLE.tracks[t].under;
        let long: f64 = (0..net.tracks.len())
            .filter(|&t| raised(t))
            .map(|t| length_m(&[t as i32 + 1]))
            .sum();
        // Most decks carry two or three tracks.
        let under = net.bents.len() as f64 * BENT_M;
        assert!((0.3..0.7).contains(&(under / long)), "{under} {long}");
        for bent in &net.bents {
            assert!(raised(bent.track as usize));
            let [left, right] = bent.reach;
            assert!(
                left < 1e-6 && right > -1e-6 && right - left < 45.0,
                "{left} {right}"
            );
        }
        // A deck of its own has two handrails, one of three tracks one on each side.
        let count = |n: usize| {
            let own = net
                .rails
                .iter()
                .filter(|r| r.iter().filter(|r| **r).count() == n);
            own.count()
        };
        let counts = [0, 1, 2].map(count);
        assert!(
            counts[1] * 4 > net.rails.len() && counts[2] > 100,
            "{counts:?}"
        );
    }

    #[test]
    fn mouths_lead_into_the_tunnels() {
        let dir = crate::geo::geo_to_render(crate::geo::latlon_to_geo(40.75, -73.9));
        let time = crate::deep_time::YearsBp::of_year(1950);
        let spec = crate::region::grid::RegionSpec::new(dir, time, 1);
        let basis = spec.frame().basis();
        let decks = |year| Decks::new(&basis, CalendarYear(year), |_| 5.0);
        assert!(decks(1900).is_none());
        let decks = decks(2026).unwrap();
        let mouths = decks.mouths();
        assert!((20..70).contains(&mouths.len()), "{}", mouths.len());
        let pieces: Vec<Piece> = decks.pieces().collect();
        assert!(pieces.len() > 10_000);
        for (at, way) in mouths {
            let last = pieces.iter().find(|p| p.a == at || p.b == at).unwrap();
            let middle = last.a.midpoint(last.b);
            assert!((at - middle).dot(way) > 0.0);
        }
    }
}
