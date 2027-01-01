//! Kids on kick scooters riding sidewalks around city blocks in both directions: where they ride
//! ([`Sidewalks`]) and how they move ([`Riders`]). The settlement tiles collect sidewalk stretches
//! ([`Walk`]) as streets, footways and generated blocks are laid out; how a kid and scooter look
//! is `timefly_settlement::scooters`.
use std::collections::{HashMap, VecDeque};

use bevy_math::{DVec2, DVec3, IVec2, Vec3Swizzles};

use crate::deep_time::YearCe;

/// The year (CE) from which children ride kick scooters on city sidewalks: wooden and steel
/// scooters became common toys in the 1920s, followed by folding aluminium ones from 2000.
pub const SCOOTERS_FROM_CE: YearCe = YearCe(1920.0);

/// Whether kids ride kick scooters on sidewalks in calendar `year`.
pub fn ridden(year: YearCe) -> bool {
    year >= SCOOTERS_FROM_CE
}

/// The narrowest sidewalk (m) that carries kids on scooters in both directions.
pub const MIN_WALK_M: f64 = 1.4;

/// Distance (m) from the kerb to the middle of a sidewalk's clear walking strip, keeping clear of
/// kerb-side poles/trees/racks and building walls.
pub fn clear_mid_m(walk_m: f64) -> f64 {
    (walk_m * 0.65).clamp(0.7, (walk_m - 0.55).max(0.5))
}

/// Half the lateral separation (m) between opposing scooter tracks on a sidewalk of width `walk_m`.
pub fn clear_half_sep_m(walk_m: f64) -> f64 {
    (walk_m * 0.125).clamp(0.24, 0.40)
}

/// What surface a sidewalk track sits on.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Over {
    /// A raised sidewalk slab (`Piece::Slab`): look up drawn slab top, falling back to
    /// `paved_m + KERB_M` when `paved`, or `ground + fallback_rise` otherwise.
    Slab { fallback_rise: f32, paved: bool },
    /// A separately mapped footway drawn in `chunk.roads`.
    Path,
}

/// One stretch of sidewalk carrying opposing scooter tracks around its block.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Walk {
    /// Endpoints (m, region-local) along the middle of the sidewalk's clear walking strip.
    pub ends: [DVec2; 2],
    /// Unit vector from the kerb toward the building wall, or `DVec2::ZERO` if unknown.
    pub out: DVec2,
    /// Half the lateral offset (m) between the two opposing tracks.
    pub half_sep: f32,
    pub over: Over,
    /// Whether traffic keeps left (determines which direction takes the kerb vs wall side).
    pub left_hand: bool,
}

/// A single directed scooter track expanded from a [`Walk`].
#[derive(Copy, Clone, Debug, PartialEq)]
struct Track {
    ends: [DVec2; 2],
    /// Unit vector toward the building wall, or `DVec2::ZERO` if unknown.
    out: DVec2,
    /// Whether this track runs on the wall side of the clear strip (vs kerb side).
    on_wall: bool,
    over: Over,
}

impl Track {
    fn way(&self) -> DVec2 {
        (self.ends[1] - self.ends[0]).normalize_or_zero()
    }

    fn length_m(&self) -> f64 {
        self.ends[0].distance(self.ends[1])
    }

    fn holds(&self) -> f64 {
        self.length_m() / APART_M
    }
}

/// Average spacing (m) between kids riding one way along a track.
const APART_M: f64 = 95.0;
/// Shortest track length (m) retained during expansion and corner trimming.
const MIN_TRACK_M: f64 = 0.5;
/// Tracks longer than this (m) are not merged across tile seams.
const MAX_MERGE_M: f64 = 120.0;
/// Collinear end-to-start tolerance (m) for merging adjacent pieces across tile boundaries.
const MERGE_GAP_M: f64 = 0.05;
/// Endpoints within this distance (m) are treated as joined.
const JOINED_M: f64 = 1.5;
/// Maximum straight gap (m) bridged across a T-junction far-side trim.
const STRAIGHT_GAP_M: f64 = 12.0;
/// Maximum distance (m) to look for an opposite-direction track for a dead-end U-turn.
const BACK_M: f64 = 3.0;
/// Cell size (m) for spatial lookup of track starts.
const CELL_M: f64 = 16.0;
/// Corner ray-intersection trim bounds (m): `u` shifts the incoming end, `v` shifts the outgoing start.
const TRIM_U_MIN: f64 = -4.5;
const TRIM_U_MAX: f64 = 3.0;
const TRIM_V_MIN: f64 = -3.0;
const TRIM_V_MAX: f64 = 4.5;
/// Maximum endpoint distance (m) when corner-snapping tracks without a wall normal.
const NO_WALL_CORNER_M: f64 = 2.5;

/// Directed sidewalk tracks connected around blocks, across T-junctions, and at dead ends.
#[derive(Clone, Debug, Default)]
pub struct Sidewalks {
    tracks: Vec<Track>,
    onward: Vec<Vec<u32>>,
}

struct Starts<'a> {
    tracks: &'a [Track],
    cells: HashMap<IVec2, Vec<u32>>,
}

impl<'a> Starts<'a> {
    fn cell(p: DVec2) -> IVec2 {
        (p / CELL_M).floor().as_ivec2()
    }

    fn of(tracks: &'a [Track]) -> Self {
        let mut cells: HashMap<IVec2, Vec<u32>> = HashMap::new();
        for (k, track) in tracks.iter().enumerate() {
            cells
                .entry(Self::cell(track.ends[0]))
                .or_default()
                .push(k as u32);
        }
        Starts { tracks, cells }
    }

    /// Track indices starting within `reach` (at most [`CELL_M`]) of `p`.
    fn near(&self, p: DVec2, reach: f64) -> impl Iterator<Item = u32> + '_ {
        let home = Self::cell(p);
        (-1..=1)
            .flat_map(move |x| (-1..=1).map(move |y| home + IVec2::new(x, y)))
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .copied()
            .filter(move |&k| self.tracks[k as usize].ends[0].distance(p) < reach)
    }
}

fn same_wall_side(a: &Track, b: &Track) -> bool {
    if a.out != DVec2::ZERO && b.out != DVec2::ZERO {
        a.on_wall == b.on_wall
    } else {
        true
    }
}

fn expand_tracks(walks: &[Walk]) -> Vec<Track> {
    let mut tracks = Vec::with_capacity(walks.len() * 2);
    for w in walks {
        let [a, b] = w.ends;
        let (way, len) = (b - a).normalize_and_length();
        if len < MIN_TRACK_M {
            continue;
        }
        let keep = if w.left_hand { -1.0 } else { 1.0 };
        let shift = way.perp() * (keep * f64::from(w.half_sep));
        let out = w.out.normalize_or_zero();
        tracks.push(Track {
            ends: [a + shift, b + shift],
            out,
            on_wall: shift.dot(out) > 0.0,
            over: w.over,
        });
        tracks.push(Track {
            ends: [b - shift, a - shift],
            out,
            on_wall: (-shift).dot(out) > 0.0,
            over: w.over,
        });
    }
    tracks
}

/// Merges touching collinear tracks (such as chunks split across tile seams) when the match is
/// unique at both ends.
fn merge_collinear(mut tracks: Vec<Track>) -> Vec<Track> {
    loop {
        let starts = Starts::of(&tracks);
        let mut next_of: Vec<Option<usize>> = vec![None; tracks.len()];
        let mut prev_count: Vec<usize> = vec![0; tracks.len()];
        let mut next_count: Vec<usize> = vec![0; tracks.len()];
        for (i, ti) in tracks.iter().enumerate() {
            let di = ti.way();
            let mut found = None;
            let mut hits = 0usize;
            for j in starts.near(ti.ends[1], MERGE_GAP_M) {
                let j = j as usize;
                if j == i {
                    continue;
                }
                let tj = &tracks[j];
                let walls_ok = ti.out == DVec2::ZERO
                    || tj.out == DVec2::ZERO
                    || (ti.on_wall == tj.on_wall && ti.out.dot(tj.out) > 0.99);
                if ti.over == tj.over
                    && walls_ok
                    && di.dot(tj.way()) > 0.999
                    && ti.length_m() + tj.length_m() < MAX_MERGE_M
                {
                    found = Some(j);
                    hits += 1;
                }
            }
            if hits == 1
                && let Some(j) = found
            {
                next_of[i] = Some(j);
                next_count[i] += 1;
                prev_count[j] += 1;
            }
        }
        let mut merged_into = vec![false; tracks.len()];
        let mut dead = vec![false; tracks.len()];
        let mut changed = false;
        for i in 0..tracks.len() {
            let Some(j) = next_of[i] else { continue };
            if dead[i] || dead[j] || merged_into[i] || prev_count[j] != 1 || next_count[i] != 1 {
                continue;
            }
            if next_of[j] == Some(i) {
                continue;
            }
            tracks[i].ends[1] = tracks[j].ends[1];
            if tracks[i].out == DVec2::ZERO && tracks[j].out != DVec2::ZERO {
                tracks[i].out = tracks[j].out;
                tracks[i].on_wall = tracks[j].on_wall;
            }
            dead[j] = true;
            merged_into[i] = true;
            changed = true;
        }
        if !changed {
            return tracks;
        }
        let mut keep = dead.into_iter();
        tracks.retain(|_| !keep.next().unwrap_or(false));
    }
}

/// Computes mutual 1-to-1 corner intersections between perpendicular/angled sidewalk tracks around
/// blocks and snaps their endpoints to the shared corner point.
fn snap_corners(tracks: &mut [Track]) -> Vec<Option<usize>> {
    let starts = Starts::of(tracks);
    let n = tracks.len();
    let mut best_out: Vec<Option<(usize, f64, f64, f64)>> = vec![None; n];
    let mut best_in: Vec<Option<(usize, f64)>> = vec![None; n];
    for i in 0..n {
        let ti = tracks[i];
        let di = ti.way();
        for j in starts.near(ti.ends[1], CELL_M) {
            let j = j as usize;
            if j == i {
                continue;
            }
            let tj = tracks[j];
            let dj = tj.way();
            let det = di.perp_dot(dj);
            if det.abs() <= 0.25 {
                continue;
            }
            let has_walls = ti.out != DVec2::ZERO && tj.out != DVec2::ZERO;
            if has_walls {
                // Must stay on the same side of the clear strip and bend around the block (toward
                // the building wall, never across a carriageway).
                if ti.on_wall != tj.on_wall || dj.dot(ti.out) <= 0.25 || (-di).dot(tj.out) <= 0.25 {
                    continue;
                }
            } else if ti.ends[1].distance(tj.ends[0]) >= NO_WALL_CORNER_M {
                continue;
            }
            let delta = tj.ends[0] - ti.ends[1];
            let u = delta.perp_dot(dj) / det;
            let v = delta.perp_dot(di) / det;
            if !(TRIM_U_MIN..=TRIM_U_MAX).contains(&u) || !(TRIM_V_MIN..=TRIM_V_MAX).contains(&v) {
                continue;
            }
            let score = u.abs() + v.abs();
            if best_out[i].is_none_or(|b| score < b.3) {
                best_out[i] = Some((j, u, v, score));
            }
            if best_in[j].is_none_or(|b| score < b.1) {
                best_in[j] = Some((i, score));
            }
        }
    }
    let mut trim_end = vec![0.0_f64; n];
    let mut trim_start = vec![0.0_f64; n];
    let mut candidate_next = vec![None; n];
    for i in 0..n {
        if let Some((j, u, v, _)) = best_out[i]
            && best_in[j].is_some_and(|(owner, _)| owner == i)
        {
            trim_end[i] = u;
            trim_start[j] = v;
            candidate_next[i] = Some(j);
        }
    }
    let orig = tracks.to_vec();
    let mut applied_start = vec![false; n];
    let mut applied_end = vec![false; n];
    for i in 0..n {
        let len = orig[i].length_m();
        if len + trim_end[i] - trim_start[i] >= MIN_TRACK_M {
            let d = orig[i].way();
            tracks[i].ends[0] = orig[i].ends[0] + d * trim_start[i];
            tracks[i].ends[1] = orig[i].ends[1] + d * trim_end[i];
            applied_start[i] = true;
            applied_end[i] = true;
        }
    }
    let mut corner_next = vec![None; n];
    for i in 0..n {
        if let Some(j) = candidate_next[i]
            && applied_end[i]
            && applied_start[j]
        {
            let p = tracks[i].ends[1];
            tracks[j].ends[0] = p;
            corner_next[i] = Some(j);
        }
    }
    corner_next
}

fn build_onward(tracks: &[Track], corner_next: &[Option<usize>]) -> Vec<Vec<u32>> {
    let starts = Starts::of(tracks);
    let mut onward = Vec::with_capacity(tracks.len());
    for (i, ti) in tracks.iter().enumerate() {
        let (end, di) = (ti.ends[1], ti.way());
        let mut on: Vec<u32> = Vec::new();
        if let Some(j) = corner_next[i] {
            on.push(j as u32);
        }
        // Same-sidewalk continuation or gentle bend.
        for j in starts.near(end, JOINED_M) {
            let ju = j as usize;
            if ju == i || on.contains(&j) {
                continue;
            }
            let tj = &tracks[ju];
            if di.dot(tj.way()) > 0.3 && same_wall_side(ti, tj) {
                on.push(j);
            }
        }
        // Straight continuation across a T-junction far-side trim gap.
        if on.is_empty() {
            for j in starts.near(end, STRAIGHT_GAP_M) {
                let ju = j as usize;
                if ju == i {
                    continue;
                }
                let tj = &tracks[ju];
                let (gap_dir, gap_len) = (tj.ends[0] - end).normalize_and_length();
                if gap_len > 0.0
                    && di.dot(tj.way()) > 0.85
                    && gap_dir.dot(di) > 0.85
                    && di.perp_dot(tj.ends[0] - end).abs() < 1.5
                    && same_wall_side(ti, tj)
                {
                    on.push(j);
                }
            }
        }
        // Dead-end U-turn onto the opposite track of the same sidewalk.
        if on.is_empty() {
            for j in starts.near(end, BACK_M) {
                let ju = j as usize;
                if ju == i {
                    continue;
                }
                let tj = &tracks[ju];
                if di.dot(tj.way()) < -0.7 && di.perp_dot(tj.ends[0] - end).abs() < 1.6 {
                    on.push(j);
                }
            }
        }
        onward.push(on);
    }
    onward
}

impl Sidewalks {
    /// Expands `walks` into opposing directed tracks, snaps block corners, links continuations,
    /// and prunes dead ends inside `(centre, known_m)`.
    pub fn joined(walks: &[Walk], (centre, known_m): (DVec2, f64)) -> Sidewalks {
        let mut tracks = merge_collinear(expand_tracks(walks));
        let corner_next = snap_corners(&mut tracks);
        let onward = build_onward(&tracks, &corner_next);
        let mut before: Vec<Vec<u32>> = vec![Vec::new(); tracks.len()];
        let mut left: Vec<usize> = onward.iter().map(Vec::len).collect();
        for (k, on) in onward.iter().enumerate() {
            for &next in on {
                before[next as usize].push(k as u32);
            }
        }
        let open = |k: usize| tracks[k].ends[1].distance(centre) > known_m;
        let mut dead = vec![false; tracks.len()];
        let mut lost: Vec<usize> = (0..tracks.len())
            .filter(|&k| left[k] == 0 && !open(k))
            .collect();
        while let Some(k) = lost.pop() {
            dead[k] = true;
            for &b in &before[k] {
                let b = b as usize;
                left[b] -= 1;
                if left[b] == 0 && !open(b) {
                    lost.push(b);
                }
            }
        }
        let mut number = 0;
        let numbers: Vec<u32> = dead
            .iter()
            .map(|&d| {
                number += u32::from(!d);
                number.wrapping_sub(1)
            })
            .collect();
        let mut out = Sidewalks::default();
        for (k, on) in onward.iter().enumerate().filter(|(k, _)| !dead[*k]) {
            let kept = on
                .iter()
                .filter(|k| !dead[**k as usize])
                .map(|&k| numbers[k as usize])
                .collect();
            out.onward.push(kept);
            out.tracks.push(tracks[k]);
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    fn under(&self, at: DVec2, way: DVec2) -> Option<u32> {
        const WITHIN_M: f64 = 1.6;
        let off = |track: &Track| {
            let along = (at - track.ends[0]).dot(track.way());
            let inside =
                (-1.0..=track.length_m() + 1.0).contains(&along) && track.way().dot(way) > 0.7;
            inside.then(|| track.way().perp_dot(at - track.ends[0]).abs())
        };
        self.tracks
            .iter()
            .enumerate()
            .filter_map(|(k, track)| Some((k as u32, off(track)?)))
            .filter(|(_, off)| *off < WITHIN_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }
}

/// Kids come on between these distances (m) from the fly; during the first [`FIRST_S`] seconds
/// after sidewalks appear they may start anywhere nearer.
const COME_M: [f64; 2] = [65.0, 130.0];
const FIRST_S: f64 = 6.0;
/// Beyond this distance (m) from the fly, riders are removed.
const GONE_M: f64 = 155.0;
/// Minimum spacing (m) from another rider when spawning.
const ROOM_M: f64 = 6.0;
/// Lookahead distance (m) standing still, plus seconds of speed.
const LOOK_M: f64 = 0.65;
const LOOK_S: f64 = 0.16;
/// Tightest turning radius (m).
const TURN_M: f64 = 0.65;
/// Acceleration and braking rates (m/s^2).
const FASTER: f64 = 1.0;
const SLOWER: f64 = 2.8;
/// Following spacing (m) behind another rider going the same direction.
const BEHIND_M: f64 = 1.8;
/// Minimum route length (m) planned ahead.
const PICKED_M: f64 = 25.0;
/// Maximum simulation step (s).
const STEP_S: f64 = 0.05;

/// A kid riding a kick scooter along sidewalks.
#[derive(Clone, Debug)]
pub struct Rider {
    pub id: u32,
    /// Where the scooter wheels touch the sidewalk (m), and the heading direction.
    pub at: DVec3,
    pub ahead: DVec2,
    pub speed: f64,
    /// Total distance travelled (m).
    pub ridden_m: f64,
    /// Lean angle to the right (radians).
    pub lean: f64,
    /// Slope (rise over run) along the heading.
    pub climb: f64,
    /// Preferred cruising speed (m/s).
    likes: f64,
    /// Current track and planned upcoming tracks.
    route: VecDeque<u32>,
    dice: u64,
}

fn roll(dice: &mut u64) -> f64 {
    *dice = dice.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *dice;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

impl Rider {
    fn pick(&mut self, sidewalks: &Sidewalks) {
        let mut ahead: f64 = self
            .route
            .iter()
            .skip(1)
            .map(|&k| sidewalks.tracks[k as usize].length_m())
            .sum();
        while ahead < PICKED_M {
            let Some(&last) = self.route.back() else {
                return;
            };
            let on = &sidewalks.onward[last as usize];
            if on.is_empty() {
                return;
            }
            let choice = (roll(&mut self.dice) * on.len() as f64) as usize;
            let next = on[choice.min(on.len() - 1)];
            self.route.push_back(next);
            ahead += sidewalks.tracks[next as usize].length_m().max(0.1);
        }
    }

    fn aim(&mut self, sidewalks: &Sidewalks) -> Option<DVec2> {
        let at = self.at_ground();
        let along = |k: u32| {
            let track = &sidewalks.tracks[k as usize];
            ((at - track.ends[0]).dot(track.way()), track)
        };
        while let Some(&k) = self.route.front() {
            let (s, track) = along(k);
            if s < track.length_m() {
                break;
            }
            self.route.pop_front();
        }
        self.pick(sidewalks);
        let (s, first) = along(*self.route.front()?);
        let mut reach = s + LOOK_M + LOOK_S * self.speed;
        let mut track = first;
        for &next in self.route.iter().skip(1) {
            let next = &sidewalks.tracks[next as usize];
            let over = reach - track.length_m();
            // Curve smoothly around 90° block corners (dot ~ 0.0), without cutting across 180°
            // dead-end U-turns (dot ~ -1.0).
            if over <= 0.0
                || next.ends[0].distance(track.ends[1]) > JOINED_M
                || next.way().dot(track.way()) <= -0.3
            {
                break;
            }
            (reach, track) = (over, next);
        }
        Some(track.ends[0] + track.way() * reach)
    }

    fn at_ground(&self) -> DVec2 {
        self.at.xz()
    }

    fn ride(&mut self, dt: f64, sidewalks: &Sidewalks, most: f64) -> bool {
        let Some(aim) = self.aim(sidewalks) else {
            return false;
        };
        let to = (aim - self.at_ground()).normalize_or(self.ahead);
        let off = self.ahead.angle_to(to);
        let wish = (self.likes * (1.0 - 0.65 * (off.abs() / 1.2).min(1.0))).min(most);
        let change = (wish - self.speed).clamp(-SLOWER * dt, FASTER * dt);
        self.speed = (self.speed + change).max(0.0);
        let turn = (off * 5.0).clamp(-self.speed / TURN_M, self.speed / TURN_M);
        self.ahead = DVec2::from_angle(turn * dt).rotate(self.ahead).normalize();
        let lean = (self.speed * turn / 9.81).atan().clamp(-0.35, 0.35);
        self.lean += (lean - self.lean) * (dt * 6.0).min(1.0);
        let step = self.speed * dt;
        self.at += DVec3::new(self.ahead.x, 0.0, self.ahead.y) * step;
        self.ridden_m += step;
        true
    }

    fn spot(&self, sidewalks: &Sidewalks) -> Spot {
        let track = self.route.front().copied();
        let along = track.map_or(0.0, |k| {
            let track = &sidewalks.tracks[k as usize];
            (self.at_ground() - track.ends[0]).dot(track.way())
        });
        Spot {
            id: self.id,
            at: self.at_ground(),
            ahead: self.ahead,
            speed: self.speed,
            track,
            along,
        }
    }

    fn gap(&self, own: &Spot, other: &Spot, sidewalks: &Sidewalks) -> Option<f64> {
        let mut before = -own.along;
        for (k, pair) in self
            .route
            .iter()
            .zip(self.route.iter().skip(1).map(Some).chain([None]))
        {
            let track = &sidewalks.tracks[*k as usize];
            let gap = before + other.along;
            if other.track == Some(*k) && (gap > 0.0 || (gap == 0.0 && other.id < self.id)) {
                return Some(gap);
            }
            let over = pair.map_or(0.0, |&n| {
                sidewalks.tracks[n as usize].ends[0].distance(track.ends[1])
            });
            before += track.length_m() + over;
        }
        None
    }

    fn close(&self, other: &Spot) -> Option<f64> {
        let off = other.at - self.at_ground();
        let (on, aside) = (off.dot(self.ahead), off.perp_dot(self.ahead).abs());
        let first = on > 0.4 || (on > -0.4 && other.id < self.id);
        (first && aside < 0.45 && other.ahead.dot(self.ahead) > 0.3).then_some(on)
    }

    fn behind(&self, others: &[Spot], sidewalks: &Sidewalks) -> f64 {
        const SEEN_M: f64 = 8.0;
        let Some(own) = others.iter().find(|o| o.id == self.id) else {
            return f64::INFINITY;
        };
        others
            .iter()
            .filter(|o| o.id != self.id && o.at.distance(own.at) < SEEN_M)
            .filter_map(|o| {
                let gap = [self.gap(own, o, sidewalks), self.close(o)]
                    .into_iter()
                    .flatten()
                    .reduce(f64::min)?;
                Some((o.speed + (gap - BEHIND_M) * 0.9).max(0.0))
            })
            .fold(f64::INFINITY, f64::min)
    }

    fn settle(&mut self, dt: f64, over: Over, heights: &impl Heights) {
        let (at, y) = (self.at_ground(), self.at.y);
        let on = |p: DVec2| heights.height_m(p, self.ahead, over, Some(y));
        let Some(to) = on(at) else { return };
        let climb = on(at + self.ahead * 0.35)
            .zip(on(at - self.ahead * 0.35))
            .map_or(0.0, |(a, b)| ((a - b) / 0.7).clamp(-0.3, 0.3));
        let near = (dt * 10.0).min(1.0);
        self.at.y += if (to - y).abs() > 1.5 {
            to - y
        } else {
            (to - y) * near
        };
        self.climb += (climb - self.climb) * near;
    }
}

struct Spot {
    id: u32,
    at: DVec2,
    ahead: DVec2,
    speed: f64,
    track: Option<u32>,
    along: f64,
}

/// The height (m) of a sidewalk's surface at a place along a heading, near `from` if given.
pub trait Heights {
    fn height_m(&self, at: DVec2, way: DVec2, over: Over, from: Option<f64>) -> Option<f64>;
}

/// The kids riding kick scooters around the fly.
#[derive(Clone, Debug)]
pub struct Riders {
    pub riders: Vec<Rider>,
    most: usize,
    sidewalks: Sidewalks,
    next: u32,
    dice: u64,
    known_s: f64,
}

impl Riders {
    pub fn new(seed: u64, most: usize) -> Riders {
        Riders {
            riders: Vec::new(),
            most,
            sidewalks: Sidewalks::default(),
            next: 0,
            dice: seed,
            known_s: 0.0,
        }
    }

    /// Switches riders onto updated sidewalk tracks, keeping those already aligned with a track.
    pub fn follow(&mut self, sidewalks: Sidewalks) {
        self.riders.retain_mut(|r| {
            let on = sidewalks.under(r.at_ground(), r.ahead);
            r.route = on.into_iter().collect();
            on.is_some()
        });
        self.sidewalks = sidewalks;
    }

    /// Advances all riders for `dt` seconds around `eye`, removing distant ones and spawning new ones.
    pub fn step(&mut self, dt: f64, eye: DVec2, heights: &impl Heights) {
        let steps = (dt / STEP_S).ceil().clamp(1.0, 8.0);
        let dt = dt.min(steps * STEP_S) / steps;
        for _ in 0..steps as usize {
            let sidewalks = &self.sidewalks;
            let all: Vec<Spot> = self.riders.iter().map(|r| r.spot(sidewalks)).collect();
            self.riders.retain_mut(|r| {
                let most = r.behind(&all, sidewalks);
                r.ride(dt, sidewalks, most) && r.at_ground().distance(eye) < GONE_M
            });
        }
        for r in &mut self.riders {
            let over = r
                .route
                .front()
                .map(|&k| self.sidewalks.tracks[k as usize].over);
            let Some(over) = over else { continue };
            r.settle(steps * dt, over, heights);
        }
        if !self.sidewalks.is_empty() {
            self.come_on(eye, heights);
            self.known_s += steps * dt;
        }
    }

    fn come_on(&mut self, eye: DVec2, heights: &impl Heights) {
        let near = |track: &Track| track.ends[0].midpoint(track.ends[1]).distance(eye) < COME_M[1];
        let close: Vec<(u32, f64)> = self
            .sidewalks
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, track)| near(track))
            .map(|(k, track)| (k as u32, track.holds()))
            .collect();
        let share: f64 = close.iter().map(|(_, s)| s).sum();
        let want = (share.round() as usize).min(self.most);
        let tries = if self.known_s < FIRST_S { 4 * want } else { 1 };
        for _ in 0..tries {
            if self.riders.len() >= want {
                break;
            }
            let mut left = roll(&mut self.dice) * share;
            let pick = close.iter().find(|(_, s)| {
                left -= s;
                left <= 0.0
            });
            let Some(&(k, _)) = pick.or(close.last()) else {
                break;
            };
            self.start(k, eye, heights);
        }
    }

    fn start(&mut self, k: u32, eye: DVec2, heights: &impl Heights) {
        let track = self.sidewalks.tracks[k as usize];
        let at = track.ends[0].lerp(track.ends[1], roll(&mut self.dice));
        let least = if self.known_s < FIRST_S {
            0.0
        } else {
            COME_M[0]
        };
        let free = |r: &Rider| r.at_ground().distance(at) > ROOM_M;
        if at.distance(eye) < least || !self.riders.iter().all(free) {
            return;
        }
        let Some(y) = heights.height_m(at, track.way(), track.over, None) else {
            return;
        };
        let likes = 2.2 + 1.4 * roll(&mut self.dice);
        self.riders.push(Rider {
            id: self.next,
            at: DVec3::new(at.x, y, at.y),
            ahead: track.way(),
            speed: likes,
            ridden_m: 6.0 * roll(&mut self.dice),
            lean: 0.0,
            climb: 0.0,
            likes,
            route: VecDeque::from([k]),
            dice: self.dice ^ u64::from(self.next).wrapping_mul(0xD6E8_FEB8_6659_FD93),
        });
        self.next = self.next.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests;
