//! The rivers' own courses where they meet ([`RiverJoins`]).
//!
//! A texel keeps the river it lies nearest to, so between two rivers that meet the texels' water
//! is neither's ([`timefly_core::region::river_joins`]). Round each meeting the cells whose water
//! the texels draw wrong are found by drawing it both ways, spreading from the meeting to the
//! cells beside a wrong one, and list the sub-segments that run through them.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy_math::DVec3;
use timefly_core::region::BLEND_APRON_TEXELS;
use timefly_core::region::frame::EARTH_RADIUS_M;
use timefly_core::region::grid::{Field, decode_river};
use timefly_core::region::river_joins::{JoinCell, JoinPiece, RiverJoins};
use timefly_core::terrain::{TapTexel, water_from_taps};

use super::{
    RegionRivers, RiverSeg, SubPoint, arc_distance, chord_point, ends, plane_distance,
    tangent_toward,
};

/// The cells looked at first reach this many from a meeting's own...
const START_CELLS: i64 = 2;
/// ...and the last of those beside a wrongly drawn one this many.
const LAST_CELLS: i64 = 12;
/// The texels' water is right where its edge lies within this share of the river's half-width of
/// the river's own...
const RIGHT_SHARE: f64 = 0.5;
/// ...at least and at most this (m).
const RIGHT_M: [f64; 2] = [8.0, 30.0];
/// The water is compared at the middles of this many squares to a side of a cell...
const SAMPLES: u32 = 8;
/// ...and told apart where either draws it within about a square (m).
const NEAR_WATER_M: f64 = 26.0;
/// How near (m) a piece's water must come to a cell to be listed there.
const PIECE_SLACK_M: f64 = 10.0;

/// A straight piece of a river in the region's local metres.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    from: [f64; 2],
    to: [f64; 2],
    half_width_m: [f64; 2],
}

impl Piece {
    /// How far (m) inside the piece's water `p` lies, and its half-width there.
    fn ribbon_m(&self, p: [f64; 2]) -> [f64; 2] {
        let at = along(p, self.from, self.to);
        let [w0, w1] = self.half_width_m;
        let half = w0 + (w1 - w0) * at;
        [half - plane_distance(p, self.from, self.to), half]
    }
}

/// The share of the way from `a` to `b` of the nearest point to `p`.
fn along(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dz * dz;
    if l2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The half-width (m) at a sub-segment's far end: its own river's, not the one it runs into.
fn end_half_width_m(a: &SubPoint, b: &SubPoint) -> f64 {
    f64::from(if a.river == b.river {
        b.half_width_m
    } else {
        a.half_width_m
    })
}

/// How far (m) a tributary that stops early may be led to a river `half_width_m` to a side.
fn lead_m(subpoint_m: f64, half_width_m: f64) -> f64 {
    subpoint_m + 8.0 * half_width_m
}

/// The widest loop (m between its two sides, on average) cut off a river that only crosses itself:
/// those that run out to the node and back beside themselves are up to 350 m wide.
const OWN_LOOP_M: f64 = 500.0;

/// How far apart (m, on average) the two sides of the loop through `points` (unit directions) lie.
fn loop_width_m(points: impl Iterator<Item = DVec3>) -> f64 {
    let points: Vec<DVec3> = points.collect();
    let Some(&close) = points.first() else {
        return 0.0;
    };
    let (mut area, mut around) = (DVec3::ZERO, 0.0);
    for (k, &p) in points.iter().enumerate() {
        let q = points[(k + 1) % points.len()];
        area += (p - close).cross(q - close) / 2.0;
        around += p.distance(q);
    }
    EARTH_RADIUS_M * 2.0 * area.length() / around.max(f64::EPSILON)
}

/// Where the arcs `a`–`b` and `c`–`d` cross: the share of the way from `c` to `d`.
fn crossing([a, b]: [DVec3; 2], [c, d]: [DVec3; 2]) -> Option<f64> {
    let (n, m) = (a.cross(b), c.cross(d));
    let [nc, nd, ma, mb] = [n.dot(c), n.dot(d), m.dot(a), m.dot(b)];
    // The last: the arcs themselves, not one and the other's far side of the globe.
    (nc * nd < 0.0 && ma * mb < 0.0 && a.dot(c) > 0.0).then(|| nc / (nc - nd))
}

/// Ends each river where it first crosses the one it runs into ([`super`], Loops), and starts that
/// one where the first of its tributaries then comes in. A river that nothing else joins at the
/// node only crosses itself: a loop over [`OWN_LOOP_M`] wide is left to it, as its way past a town
/// may be (the Mississippi's old course by New Iberia).
pub(super) fn cut_loops(subpoints: &mut [SubPoint], segs: &mut [RiverSeg]) {
    // By river, its segment that others run into: not its headwater's.
    let of: HashMap<u32, usize> = segs
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.next.is_some_and(|n| n.river == s.river))
        .map(|(i, s)| (s.river, i))
        .collect();
    let arc = |points: &[SubPoint], s: &RiverSeg, j: u32| {
        let (a, b) = ends(points, s, j);
        [a.dir, b.dir]
    };
    let mut come: HashMap<usize, u32> = HashMap::new();
    for down in segs.iter().filter_map(|s| of.get(&s.next?.river)) {
        *come.entry(*down).or_default() += 1;
    }
    // Each crossed river's segment: where its tributaries come in, as a sub-segment and the share
    // of the way along it.
    let mut comes_in: BTreeMap<usize, (u32, f64)> = BTreeMap::new();
    for i in 0..segs.len() {
        let seg = &segs[i];
        let Some(&down) = seg.next.and_then(|n| of.get(&n.river)) else {
            continue;
        };
        let onto = &segs[down];
        let crossed = (0..seg.drawn.min(seg.count - 1)).find_map(|j| {
            let own = arc(subpoints, seg, j);
            (1..onto.drawn)
                .find_map(|k| Some((k, crossing(own, arc(subpoints, onto, k))?)))
                .map(|at| (j, at))
        });
        let crossed = crossed.filter(|&(j, (k, _))| {
            let loops = [
                seg.first + j..seg.first + seg.count,
                onto.first..onto.first + k,
            ];
            let round = loops.into_iter().flatten();
            come[&down] > 1 || loop_width_m(round.map(|i| subpoints[i as usize].dir)) <= OWN_LOOP_M
        });
        if let Some((j, at)) = crossed {
            segs[i].drawn = j;
            segs[i].early = true;
            let first = comes_in.entry(down).or_insert(at);
            if at < *first {
                *first = at;
            }
        }
    }
    for (down, (k, t)) in comes_in {
        let river = segs[down].river;
        let above = |s: &RiverSeg| {
            let into = s.next.is_some_and(|n| n.river == river && n.k <= k);
            into && s.drawn == s.count
        };
        if segs.iter().any(above) {
            continue;
        }
        let (a, b) = ends(subpoints, &segs[down], k);
        let to = |from: f32, to: f32| from + (to - from) * t as f32;
        let start = SubPoint {
            dir: chord_point(a.dir, b.dir, t),
            bed_m: to(a.bed_m, b.bed_m),
            level_m: to(a.level_m, b.level_m),
            ..*a
        };
        subpoints[(segs[down].first + k) as usize] = start;
        segs[down].from = k;
    }
}

/// Leads each tributary that stops being drawn short of a larger river ([`super`], Early join) on
/// to the nearest point of that river, as a segment of its own.
pub(super) fn lead_on(subpoints: &mut Vec<SubPoint>, segs: &mut Vec<RiverSeg>, subpoint_m: f64) {
    let mut leads = Vec::new();
    let points: &[SubPoint] = subpoints;
    for seg in segs.iter().filter(|s| s.early) {
        let end = points[(seg.first + seg.drawn) as usize];
        let Some(down) = seg.next.map(|n| n.river) else {
            continue;
        };
        let runs_into = |s: &RiverSeg, river: u32| s.next.is_some_and(|n| n.river == river);
        // Water comes to its end: its own, or what runs into its start.
        let wet = match seg.drawn.checked_sub(1).filter(|&last| last >= seg.from) {
            Some(last) => !seg.channel.contains(&last),
            None => segs
                .iter()
                .any(|s| s.drawn == s.count && runs_into(s, seg.river)),
        };
        if !wet {
            continue;
        }
        let nearest = segs
            .iter()
            .filter(|o| o.river == down || (o.river != seg.river && runs_into(o, down)))
            .flat_map(|o| o.drawn_pairs().map(move |j| ends(points, o, j)))
            .filter(|(a, _)| a.half_width_m >= end.half_width_m)
            .map(|(a, b)| (arc_distance(end.dir, a.dir, b.dir), a, b))
            .min_by(|x, y| x.0.0.total_cmp(&y.0.0));
        let Some(((away_m, t, _), a, b)) = nearest else {
            continue;
        };
        if away_m > lead_m(subpoint_m, f64::from(a.half_width_m)) {
            continue;
        }
        let dir = chord_point(a.dir, b.dir, t);
        let Some(tangent) = tangent_toward(end.dir, dir) else {
            continue;
        };
        let to = |from: f32, to: f32| from + (to - from) * t as f32;
        let next = SubPoint {
            dir,
            bed_m: to(a.bed_m, b.bed_m),
            level_m: to(a.level_m, b.level_m),
            tangent,
            ..*a
        };
        leads.push((end, next, seg.end_level_m, seg.end_lake));
    }
    for (end, next, end_level_m, end_lake) in leads {
        let first = subpoints.len() as u32;
        subpoints.push(end);
        segs.push(RiverSeg {
            river: end.river,
            first,
            count: 1,
            next: Some(next),
            drawn: 1,
            from: 0,
            early: true,
            multi_join: false,
            channel: 0..0,
            end_dir: next.dir,
            end_level_m,
            end_lake,
        });
    }
    for seg in segs.iter_mut() {
        seg.early &= seg.count == 1 && seg.drawn == 1;
    }
}

impl RegionRivers {
    /// The cells of `field`, drawn from these rivers, that list them ([`RiverJoins`]).
    pub fn joins(&self, field: &Field, apron_texel_m: f64) -> RiverJoins {
        let meetings = self.meetings();
        let work = Joining {
            rivers: self,
            field,
            edge_m: field.size_m / 2.0 - BLEND_APRON_TEXELS * apron_texel_m,
        };
        let mut wrong = BTreeSet::new();
        for at in &meetings {
            work.spread(*at, &mut wrong);
        }
        RiverJoins::new(&work.listed(&wrong))
    }

    /// Where rivers meet: where two run into one, where one runs into another's side, and where one
    /// has been led on to another ([`lead_on`]).
    fn meetings(&self) -> Vec<[f64; 2]> {
        let mut into: HashMap<(u32, u32), u32> = HashMap::new();
        for next in self.segs.iter().filter_map(|s| s.next.as_ref()) {
            *into.entry((next.river, next.k)).or_default() += 1;
        }
        self.subsegs
            .iter()
            .filter(|ss| {
                let seg = &self.segs[ss.seg as usize];
                let last = ss.j + 1 == seg.count && !ss.channel;
                let meets = |n: &SubPoint| seg.early || n.k > 0 || into[&(n.river, n.k)] > 1;
                last && seg.next.as_ref().is_some_and(meets)
            })
            .map(|ss| ss.b)
            .collect()
    }

    /// The sub-segments whose reach touches the index cell `p` lies in, in order.
    fn items_at(&self, p: [f64; 2]) -> impl Iterator<Item = u32> + '_ {
        let cell = [0, 1].map(|k| ((p[k] - self.origin[k]) / self.cell_m).floor());
        let inside = cell[0] >= 0.0
            && cell[1] >= 0.0
            && cell[0] < f64::from(self.nx)
            && cell[1] < f64::from(self.nz);
        let c = inside.then(|| (cell[1] as u32 * self.nx + cell[0] as u32) as usize);
        c.map_or(&[][..], |c| {
            &self.items[self.start[c] as usize..self.start[c + 1] as usize]
        })
        .iter()
        .copied()
    }
}

/// A cell by its north-west texel's `(row, column)`.
type Cell = (i64, i64);

struct Joining<'a> {
    rivers: &'a RegionRivers,
    field: &'a Field,
    /// Cells lie inside this (m) either way, where the inner field draws alone.
    edge_m: f64,
}

impl Joining<'_> {
    /// Its texels, where the texels are all a river's and the inner field draws it alone.
    fn taps(&self, (row, col): Cell) -> Option<[TapTexel; 4]> {
        let f = self.field;
        let n = i64::from(f.res());
        if !(0..n - 1).contains(&row) || !(0..n - 1).contains(&col) {
            return None;
        }
        let [x, z] = self.corner((row, col));
        let far = f.spacing_m();
        if x.abs()
            .max((x + far).abs())
            .max(z.abs())
            .max((z + far).abs())
            >= self.edge_m
        {
            return None;
        }
        let i = (row * n + col) as usize;
        let n = n as usize;
        let idx = [i, i + 1, i + n, i + n + 1];
        idx.iter().all(|&i| f.is_river(i)).then(|| {
            idx.map(|i| TapTexel {
                h_m: f.elevation_m()[i],
                level_m: f.water_level_m()[i],
                river: decode_river(f.sampled_river(i)),
                is_river: true,
            })
        })
    }

    /// Its north-west texel in the region's local metres.
    fn corner(&self, (row, col): Cell) -> [f64; 2] {
        let (x, z) = self.field.local_of(row as u32, col as u32);
        [x, z]
    }

    /// The pieces that can draw water in a cell.
    fn pieces(&self, cell: Cell) -> Vec<Piece> {
        let (step, [x, z]) = (self.field.spacing_m(), self.corner(cell));
        let corners = [[x, z], [x + step, z], [x, z + step], [x + step, z + step]];
        let ids: BTreeSet<u32> = corners
            .iter()
            .flat_map(|&p| self.rivers.items_at(p))
            .collect();
        ids.into_iter()
            .map(|id| &self.rivers.subsegs[id as usize])
            .filter(|ss| !ss.channel)
            .map(|ss| {
                let (a, b) = self.rivers.pair(ss.seg as usize, ss.j);
                Piece {
                    from: ss.a,
                    to: ss.b,
                    half_width_m: [f64::from(a.half_width_m), end_half_width_m(a, b)],
                }
            })
            .filter(|p| {
                // Far pieces can't be the nearest river of a texel here.
                let mid = [x + 0.5 * step, z + 0.5 * step];
                plane_distance(mid, p.from, p.to) < 4.0 * step + p.half_width_m[0]
            })
            .collect()
    }

    /// Whether the texels draw the cell's water wrong: `None` where the rivers can't be listed.
    fn is_wrong(&self, cell: Cell) -> Option<bool> {
        let taps = self.taps(cell)?;
        let (pieces, [x, z]) = (self.pieces(cell), self.corner(cell));
        let step = self.field.spacing_m();
        let at = |k: u32| (f64::from(k) + 0.5) / f64::from(SAMPLES);
        Some((0..SAMPLES * SAMPLES).any(|k| {
            let (u, v) = (at(k % SAMPLES), at(k / SAMPLES));
            let drawn = water_from_taps(&taps, u as f32, v as f32, step).ribbon_m;
            let drawn = f64::from(drawn);
            let p = [x + u * step, z + v * step];
            let [own, half] = deepest(&pieces, p).map_or([f64::MIN, 0.0], |(_, r)| r);
            let right = (RIGHT_SHARE * half).clamp(RIGHT_M[0], RIGHT_M[1]);
            own.max(drawn) > -NEAR_WATER_M && (own - drawn).abs() > right
        }))
    }

    /// Adds the cells round the meeting at `at` whose water the texels draw wrong.
    fn spread(&self, at: [f64; 2], wrong: &mut BTreeSet<Cell>) {
        let half = self.field.size_m / 2.0;
        let [col, row] = at.map(|m| ((m + half) / self.field.spacing_m()).floor() as i64);
        let first = -START_CELLS..=START_CELLS;
        let mut next: Vec<Cell> = first
            .clone()
            .flat_map(|r| first.clone().map(move |c| (row + r, col + c)))
            .collect();
        let mut seen: BTreeSet<Cell> = next.iter().copied().collect();
        while let Some(cell) = next.pop() {
            if !wrong.contains(&cell) && self.is_wrong(cell) != Some(true) {
                continue;
            }
            wrong.insert(cell);
            for (r, c) in (-1..=1).flat_map(|r| (-1..=1).map(move |c| (cell.0 + r, cell.1 + c))) {
                if (r - row).abs().max((c - col).abs()) <= LAST_CELLS && seen.insert((r, c)) {
                    next.push((r, c));
                }
            }
        }
    }

    /// What the cells list: the `wrong` ones, and those round them, across which the texels take
    /// over.
    fn listed(&self, wrong: &BTreeSet<Cell>) -> BTreeMap<(u32, u32), JoinCell> {
        let round =
            |(row, col): Cell| [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(r, c)| (row + r, col + c));
        // The texels at a wrong cell's corners, all of whose cells can list the rivers.
        let full: BTreeSet<Cell> = wrong
            .iter()
            .flat_map(|&cell| round(cell))
            .filter(|&(r, c)| {
                round((r - 1, c - 1))
                    .iter()
                    .all(|&q| self.taps(q).is_some())
            })
            .collect();
        let cells: BTreeSet<Cell> = full
            .iter()
            .flat_map(|&(r, c)| round((r - 1, c - 1)))
            .collect();
        cells
            .into_iter()
            .map(|cell| {
                let key = (cell.0 as u32, cell.1 as u32);
                let corners = round(cell).map(|texel| full.contains(&texel));
                let pieces = self.listed_pieces(cell);
                (key, JoinCell { corners, pieces })
            })
            .collect()
    }

    /// The pieces that draw a cell's water: those deepest anywhere in it, and those whose water
    /// comes into it.
    fn listed_pieces(&self, cell: Cell) -> Vec<JoinPiece> {
        let (pieces, [x, z]) = (self.pieces(cell), self.corner(cell));
        let step = self.field.spacing_m();
        let mut kept = BTreeSet::new();
        for k in 0..(SAMPLES + 1) * (SAMPLES + 1) {
            let at = |k: u32| f64::from(k) / f64::from(SAMPLES) * step;
            let p = [x + at(k % (SAMPLES + 1)), z + at(k / (SAMPLES + 1))];
            kept.extend(deepest(&pieces, p).map(|(n, _)| n));
            let near = PIECE_SLACK_M + NEAR_WATER_M;
            kept.extend((0..pieces.len()).filter(|&n| pieces[n].ribbon_m(p)[0] > -near));
        }
        let own = |p: [f64; 2]| [(p[0] - x) / step, (p[1] - z) / step].map(|v| v as f32);
        kept.into_iter()
            .map(|n| JoinPiece {
                from: own(pieces[n].from),
                to: own(pieces[n].to),
                half_width_m: pieces[n].half_width_m.map(|w| w as f32),
            })
            .collect()
    }
}

/// The piece `p` lies deepest in the water of, and [`Piece::ribbon_m`] there.
fn deepest(pieces: &[Piece], p: [f64; 2]) -> Option<(usize, [f64; 2])> {
    pieces
        .iter()
        .map(|piece| piece.ribbon_m(p))
        .enumerate()
        .max_by(|(i, a), (j, b)| a[0].total_cmp(&b[0]).then(j.cmp(i)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::region::grid::encode_river;
    use timefly_core::terrain::{TapTexel, water_from_taps};

    const RES: u32 = 129;
    const TEXEL_M: f64 = 293.0;
    const SIZE_M: f64 = TEXEL_M * (RES - 1) as f64;
    /// A river runs east through the middle; its tributaries reach it from the north, the third
    /// stopping 230 m short of it.
    const MAIN_HALF_M: f32 = 40.0;
    const SIDE_HALF_M: f32 = 9.0;

    struct Country {
        rivers: RegionRivers,
        field: Field,
        /// Every river's course, the gap closed.
        lines: Vec<Vec<[f64; 2]>>,
    }

    /// A river from a node east of where it meets its tributary: back west beside the `other` that
    /// also comes to the node, over the tributary's way there, and on.
    fn past_the_point(other: bool) -> RegionRivers {
        let centre = geo_to_render(latlon_to_geo(40.44, -80.01));
        let basis = RegionFrame { center: centre }.basis();
        let point = |at: [f64; 2], river: u32, k: usize, half: f32| SubPoint {
            dir: basis.local_to_dir(at[0], at[1]).0,
            coarse_m: 12.0,
            bed_m: 8.0,
            level_m: 10.0 - 0.1 * k as f32,
            half_width_m: half,
            depth_m: 2.0,
            speed_mps: 1.0,
            rapid: 0.0,
            tangent: DVec3::X,
            river,
            k: k as u32,
        };
        let node = [1_300.0, 800.0];
        let onward = [
            node,
            [1_240.0, 100.0],
            [1_160.0, -560.0],
            [0.0, -1_250.0],
            [-2_000.0, -2_000.0],
        ];
        let mut lines = vec![
            onward.to_vec(),
            vec![
                [2_500.0, -2_000.0],
                [1_500.0, -1_200.0],
                [800.0, -600.0],
                [800.0, 0.0],
                [1_000.0, 400.0],
            ],
        ];
        if other {
            lines.push(vec![[3_500.0, 900.0], [2_400.0, 800.0]]);
        }
        let (mut subpoints, mut segs) = (Vec::new(), Vec::new());
        for (n, line) in lines.iter().enumerate() {
            let river = n as u32;
            let half = if n == 0 { 60.0 } else { 50.0 };
            let first = subpoints.len() as u32;
            subpoints.extend(
                line.iter()
                    .enumerate()
                    .map(|(k, &at)| point(at, river, k, half)),
            );
            let count = line.len() as u32;
            segs.push(RiverSeg {
                river,
                first,
                count,
                next: (n > 0).then(|| point(node, 0, 0, 60.0)),
                drawn: if n > 0 { count } else { count - 1 },
                from: 0,
                early: false,
                multi_join: false,
                channel: 0..0,
                end_dir: basis.local_to_dir(node[0], node[1]).0,
                end_level_m: 9.0,
                end_lake: false,
            });
        }
        RegionRivers::new(basis, 500.0, subpoints, segs)
    }

    #[test]
    fn a_river_ends_where_it_crosses_the_one_it_joins() {
        for other in [false, true] {
            let rivers = past_the_point(other);
            let pairs: Vec<_> = rivers.sub_segments().collect();
            for (i, a) in pairs.iter().enumerate() {
                for b in &pairs[..i] {
                    let across = crossing([a.0.dir, a.1.dir], [b.0.dir, b.1.dir]);
                    assert!(
                        across.is_none_or(|t| !(0.001..0.999).contains(&t)),
                        "{other}"
                    );
                }
            }
            // The tributary's last piece ends on the river.
            let (_, end) = pairs.iter().rfind(|(a, _)| a.river == 1).unwrap();
            let onto = |(a, b): &&(&SubPoint, &SubPoint)| {
                a.river == 0 && arc_distance(end.dir, a.dir, b.dir).0 < 1.0
            };
            assert!(pairs.iter().any(|p| onto(&p)), "{other}");
            // The river starts there, unless another comes to its node.
            let start = pairs.iter().find(|(a, _)| a.river == 0).unwrap().0;
            assert_eq!(start.k == 0, other);
            if !other {
                assert!(start.dir.distance(end.dir) * EARTH_RADIUS_M < 1.0);
                assert!((9.7..9.9).contains(&start.level_m), "{}", start.level_m);
            }
        }
    }

    #[test]
    fn a_loop_is_as_wide_as_its_sides_lie_apart() {
        let centre = geo_to_render(latlon_to_geo(40.0, -90.0));
        let basis = RegionFrame { center: centre }.basis();
        let width = |w: f64| {
            let round = [[0.0, 0.0], [4_000.0, 0.0], [4_000.0, w], [0.0, w]];
            loop_width_m(round.iter().map(|p| basis.local_to_dir(p[0], p[1]).0))
        };
        // Out and back along one line, then the sides of a long strip.
        assert!(width(0.0) < 1.0);
        assert!((width(400.0) - 2.0 * 4_000.0 * 400.0 / 8_800.0).abs() < 1.0);
        assert!(width(400.0) < OWN_LOOP_M && width(700.0) > OWN_LOOP_M);
        assert_eq!(loop_width_m(std::iter::empty()), 0.0);
    }

    fn country(channel: bool) -> Country {
        let centre = geo_to_render(latlon_to_geo(40.0, -90.0));
        let basis = RegionFrame { center: centre }.basis();
        let dir = |[x, z]: [f64; 2]| basis.local_to_dir(x, z).0;
        let point = |at: [f64; 2], to: [f64; 2], river: u32, k: u32, half: f32| SubPoint {
            dir: dir(at),
            coarse_m: 12.0,
            bed_m: 8.0,
            level_m: 10.0,
            half_width_m: half,
            depth_m: 2.0,
            speed_mps: 1.0,
            rapid: 0.0,
            tangent: (dir(to) - dir(at)).normalize_or(DVec3::X),
            river,
            k,
        };
        // (river, its course, half-width, the river and index it runs into).
        let bend = |k: i32| {
            [
                -6_000.0 + 500.0 * f64::from(k),
                130.0 * (0.7 * f64::from(k)).sin(),
            ]
        };
        let main: Vec<[f64; 2]> = (0..=24).map(bend).collect();
        let meet = main[12];
        let lines = vec![
            main[..=12].to_vec(),
            main[12..].to_vec(),
            (0..=6)
                .map(|k| {
                    [
                        meet[0] - 180.0 * f64::from(6 - k),
                        meet[1] - 430.0 * f64::from(6 - k),
                    ]
                })
                .collect(),
            (0..=5)
                .map(|k| {
                    [
                        3_100.0 + 60.0 * f64::from(5 - k),
                        -260.0 - 480.0 * f64::from(5 - k),
                    ]
                })
                .collect(),
        ];
        let (mut subpoints, mut segs) = (Vec::new(), Vec::new());
        for (n, line) in lines.iter().enumerate() {
            let river = n as u32;
            let (half, early) = (if n < 2 { MAIN_HALF_M } else { SIDE_HALF_M }, n == 3);
            let into = (n != 1).then(|| point(line[line.len() - 1], main[13], 1, 0, MAIN_HALF_M));
            let count = line.len() - usize::from(into.is_some() && !early);
            let first = subpoints.len() as u32;
            subpoints.extend((0..count).map(|k| {
                let to = line[(k + 1).min(line.len() - 1)];
                point(line[k], to, river, k as u32, half)
            }));
            segs.push(RiverSeg {
                river,
                first,
                count: count as u32,
                next: into,
                drawn: line.len() as u32 - 1,
                from: 0,
                early,
                multi_join: false,
                channel: if channel && n >= 2 {
                    0..line.len() as u32
                } else {
                    0..0
                },
                end_dir: dir(line[line.len() - 1]),
                end_level_m: 10.0,
                end_lake: false,
            });
        }
        let rivers = RegionRivers::new(basis, 500.0, subpoints, segs);
        let n = (RES * RES) as usize;
        let mut field = Field::dry(RES, SIZE_M, vec![14.0; n], vec![[0; 4]; n]);
        for i in 0..n {
            let (x, z) = field.local_of(i as u32 / RES, i as u32 % RES);
            let t = rivers.texel(RenderDir(dir([x, z])), 14.0, TEXEL_M);
            field.elevation_m_mut()[i] = t.h_m as f32;
            if let Some(hit) = t.hit.filter(|r| r.fade > 0.0) {
                field.water_level_m_mut()[i] = hit.level_m;
                field.river_mut()[i] = encode_river(
                    hit.ribbon_m,
                    hit.flow_east_mps,
                    hit.flow_north_mps,
                    hit.offset_m,
                );
            }
        }
        let mut lines = lines;
        // The river at x = 3,100 m, halfway along its 19th piece or so.
        let on = along([3_100.0, -260.0], main[18], main[19]);
        lines[3].push([0, 1].map(|k| main[18][k] + (main[19][k] - main[18][k]) * on));
        Country {
            rivers,
            field,
            lines,
        }
    }

    /// The water drawn at `p`, `[how far inside its edge, how deep]` (m), with the field's joins.
    fn drawn(field: &Field, p: [f64; 2]) -> [f32; 2] {
        let wet = timefly_core::terrain::drawn::field_wet(field, p.into());
        let (idx, fu, fv) = timefly_core::terrain::taps(field, p[0], p[1]);
        let t = idx.map(|i| {
            TapTexel::new(
                field.elevation_m()[i],
                field.water_level_m()[i],
                field.river()[i],
            )
        });
        let w = water_from_taps(&t, fu, fv, field.spacing_m());
        [w.ribbon_m, f32::from(u8::from(wet))]
    }

    /// The share of points along the rivers' middles near a meeting that are drawn under water.
    fn wet_share(c: &Country, line: usize, within_m: f64) -> f64 {
        let line = &c.lines[line];
        let end = line[line.len() - 1];
        let (mut wet, mut all) = (0.0, 0.0);
        for pair in line.windows(2) {
            for k in 0..50 {
                let t = f64::from(k) / 50.0;
                let p = [0, 1].map(|a| pair[0][a] + (pair[1][a] - pair[0][a]) * t);
                if (p[0] - end[0]).hypot(p[1] - end[1]) < within_m {
                    all += 1.0;
                    wet += f64::from(drawn(&c.field, p)[1]);
                }
            }
        }
        wet / all
    }

    #[test]
    fn a_tributary_reaches_the_river_it_joins() {
        let mut c = country(false);
        let before = [2, 3].map(|n| wet_share(&c, n, 1_500.0));
        assert!(
            before.iter().any(|&s| s < 0.9),
            "the texels alone: {before:?}"
        );
        let joins = c.rivers.joins(&c.field, 0.0);
        assert!(!joins.is_empty());
        c.field.set_river_joins(joins);
        for n in [0, 2, 3] {
            assert_eq!(wet_share(&c, n, 1_500.0), 1.0, "river {n}");
        }
    }

    #[test]
    fn no_water_is_drawn_between_two_rivers() {
        let mut c = country(false);
        let joins = c.rivers.joins(&c.field, 0.0);
        let cells: Vec<_> = joins.cells().collect();
        c.field.set_river_joins(joins);
        for (col, row) in cells {
            let (x, z) = c.field.local_of(row, col);
            for k in 0..100 {
                let p = [
                    x + TEXEL_M * (0.05 + 0.1 * f64::from(k % 10)),
                    z + TEXEL_M * (0.05 + 0.1 * f64::from(k / 10)),
                ];
                let away = c
                    .lines
                    .iter()
                    .flat_map(|l| l.windows(2))
                    .map(|s| plane_distance(p, s[0], s[1]))
                    .fold(f64::INFINITY, f64::min);
                let off = f64::from(MAIN_HALF_M) + RIGHT_M[1];
                assert!(
                    away < off || drawn(&c.field, p)[1] == 0.0,
                    "{away} m off at {p:?}"
                );
            }
        }
    }

    #[test]
    fn only_the_cells_round_a_meeting_are_listed() {
        let c = country(false);
        let joins = c.rivers.joins(&c.field, 0.0);
        let meets = [2, 3].map(|n: usize| *c.lines[n].last().unwrap());
        for (col, row) in joins.cells() {
            let (x, z) = c.field.local_of(row, col);
            let far = meets
                .iter()
                .map(|m| (x - m[0]).abs().max((z - m[1]).abs()))
                .fold(f64::INFINITY, f64::min);
            assert!(
                far < (LAST_CELLS + 2) as f64 * TEXEL_M,
                "{far} m from a meeting"
            );
        }
        assert!(joins.cells().count() < 120, "{}", joins.cells().count());
        // A mapped channel draws its own water.
        let c = country(true);
        assert!(c.rivers.joins(&c.field, 0.0).is_empty());
    }

    #[test]
    fn a_texel_drawn_again_keeps_its_own_water() {
        let mut c = country(false);
        c.field.set_river_joins(c.rivers.joins(&c.field, 0.0));
        let at = c.lines[2].last().unwrap();
        let (idx, ..) = timefly_core::terrain::taps(&c.field, at[0], at[1]);
        let i = idx[0];
        let (x, z) = c.field.local_of(i as u32 / RES, i as u32 % RES);
        let read = |f: &Field| {
            let n = f.res();
            f.river_joins()
                .read(i as u32 % n, i as u32 / n, [0.0; 2], TEXEL_M as f32)
        };
        assert_eq!(read(&c.field).unwrap().weight, 1.0);
        c.field.redraw_river(i, encode_river(5.0, 0.5, 0.0, 0.0));
        assert_eq!(read(&c.field).unwrap().weight, 0.0);
        assert_eq!(drawn(&c.field, [x, z])[1], 1.0);
    }
}
