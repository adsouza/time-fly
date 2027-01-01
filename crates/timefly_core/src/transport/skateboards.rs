//! Adults skateboarding along sidewalks across city intersections: where they ride
//! ([`Sidewalks`]) and how they move ([`Riders`]), stopping at intersection kerbs only when motor
//! vehicles are crossing their path.
//!
//! Sidewalk stretches ([`Walk`]) come from `timefly_settlement` (shared with
//! [`super::scooters`]). Unlike scooters, skateboards also bridge collinear sidewalk ends across
//! streets as [`Surface::Crossing`] segments and yield predictively before entering them.
use std::collections::{HashMap, VecDeque};

use bevy_math::{DVec2, DVec3, IVec2, Vec3Swizzles};

use super::bikes::Vehicle;
use super::scooters::{Over as WalkOver, Walk};
use crate::deep_time::YearCe;

/// The year (CE) from which adults skateboard along city sidewalks (early sidewalk surfers).
pub const SKATEBOARDS_FROM_CE: YearCe = YearCe(1960.0);

/// Whether adults skateboard on sidewalks in calendar `year`.
pub fn ridden(year: YearCe) -> bool {
    year >= SKATEBOARDS_FROM_CE
}

/// What surface a directed skateboard track runs over.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Surface {
    /// A raised sidewalk slab or mapped footway from [`Walk`].
    Sidewalk(WalkOver),
    /// A straight bridge crossing a street between opposing kerbs.
    Crossing,
}

/// A single directed track expanded from [`Walk`] or synthesized across a street.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Track {
    ends: [DVec2; 2],
    out: DVec2,
    on_wall: bool,
    surface: Surface,
}

impl Track {
    fn way(&self) -> DVec2 {
        (self.ends[1] - self.ends[0]).normalize_or_zero()
    }

    fn length_m(&self) -> f64 {
        self.ends[0].distance(self.ends[1])
    }

    fn is_crossing(&self) -> bool {
        matches!(self.surface, Surface::Crossing)
    }

    fn holds(&self) -> f64 {
        if self.is_crossing() {
            0.0
        } else {
            self.length_m() / APART_M
        }
    }
}

/// Average spacing (m) between skateboarders travelling one way along a sidewalk.
const APART_M: f64 = 130.0;
const MIN_TRACK_M: f64 = 0.5;
const MAX_MERGE_M: f64 = 120.0;
const MERGE_GAP_M: f64 = 0.05;
const JOINED_M: f64 = 1.5;
const BACK_M: f64 = 3.0;
const CELL_M: f64 = 16.0;
const CROSS_CELL_M: f64 = 30.0;
const MIN_CROSS_M: f64 = 3.5;
const MAX_CROSS_M: f64 = 28.0;
const MAX_CROSS_OFFSET_M: f64 = 2.5;
const TRIM_U_MIN: f64 = -4.5;
const TRIM_U_MAX: f64 = 3.0;
const TRIM_V_MIN: f64 = -3.0;
const TRIM_V_MAX: f64 = 4.5;
const NO_WALL_CORNER_M: f64 = 2.5;

/// Directed sidewalk and street-crossing tracks for skateboarders.
#[derive(Clone, Debug, Default)]
pub struct Sidewalks {
    tracks: Vec<Track>,
    onward: Vec<Vec<u32>>,
}

struct Starts<'a> {
    tracks: &'a [Track],
    cell_m: f64,
    cells: HashMap<IVec2, Vec<u32>>,
}

impl<'a> Starts<'a> {
    fn cell_at(p: DVec2, cell_m: f64) -> IVec2 {
        (p / cell_m).floor().as_ivec2()
    }

    fn of(tracks: &'a [Track], cell_m: f64) -> Self {
        let mut cells: HashMap<IVec2, Vec<u32>> = HashMap::new();
        for (k, track) in tracks.iter().enumerate() {
            cells
                .entry(Self::cell_at(track.ends[0], cell_m))
                .or_default()
                .push(k as u32);
        }
        Starts {
            tracks,
            cell_m,
            cells,
        }
    }

    fn near(&self, p: DVec2, reach: f64) -> impl Iterator<Item = u32> + '_ {
        let home = Self::cell_at(p, self.cell_m);
        (-1..=1)
            .flat_map(move |x| (-1..=1).map(move |y| home + IVec2::new(x, y)))
            .filter_map(|c| self.cells.get(&c))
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

fn walls_aligned(a: &Track, b: &Track, min_dot: f64) -> bool {
    if a.out == DVec2::ZERO || b.out == DVec2::ZERO {
        return true;
    }
    a.on_wall == b.on_wall && a.out.dot(b.out) > min_dot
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
        let surface = Surface::Sidewalk(w.over);
        tracks.push(Track {
            ends: [a + shift, b + shift],
            out,
            on_wall: shift.dot(out) > 0.0,
            surface,
        });
        tracks.push(Track {
            ends: [b - shift, a - shift],
            out,
            on_wall: (-shift).dot(out) > 0.0,
            surface,
        });
    }
    tracks
}

fn unique_collinear_next(tracks: &[Track], starts: &Starts<'_>, i: usize) -> Option<usize> {
    let ti = &tracks[i];
    let di = ti.way();
    let mut found = None;
    for j in starts.near(ti.ends[1], MERGE_GAP_M) {
        let j = j as usize;
        let tj = &tracks[j];
        let mergeable = j != i
            && ti.surface == tj.surface
            && walls_aligned(ti, tj, 0.99)
            && di.dot(tj.way()) > 0.999
            && ti.length_m() + tj.length_m() < MAX_MERGE_M;
        if !mergeable {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(j);
    }
    found
}

fn merge_collinear(mut tracks: Vec<Track>) -> Vec<Track> {
    loop {
        let starts = Starts::of(&tracks, CELL_M);
        let mut next_of: Vec<Option<usize>> = vec![None; tracks.len()];
        let mut prev_count = vec![0usize; tracks.len()];
        for (i, slot) in next_of.iter_mut().enumerate() {
            if let Some(j) = unique_collinear_next(&tracks, &starts, i) {
                *slot = Some(j);
                prev_count[j] += 1;
            }
        }
        let mut merged_into = vec![false; tracks.len()];
        let mut dead = vec![false; tracks.len()];
        let mut changed = false;
        for i in 0..tracks.len() {
            let Some(j) = next_of[i] else { continue };
            if dead[i] || dead[j] || merged_into[i] || prev_count[j] != 1 || next_of[j] == Some(i) {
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

fn corner_match(ti: &Track, tj: &Track) -> Option<(f64, f64, f64)> {
    let (di, dj) = (ti.way(), tj.way());
    let det = di.perp_dot(dj);
    if det.abs() <= 0.25 {
        return None;
    }
    if ti.out != DVec2::ZERO && tj.out != DVec2::ZERO {
        if ti.on_wall != tj.on_wall || dj.dot(ti.out) <= 0.25 || (-di).dot(tj.out) <= 0.25 {
            return None;
        }
    } else if ti.ends[1].distance(tj.ends[0]) >= NO_WALL_CORNER_M {
        return None;
    }
    let delta = tj.ends[0] - ti.ends[1];
    let u = delta.perp_dot(dj) / det;
    let v = delta.perp_dot(di) / det;
    let in_bounds =
        (TRIM_U_MIN..=TRIM_U_MAX).contains(&u) && (TRIM_V_MIN..=TRIM_V_MAX).contains(&v);
    in_bounds.then(|| (u, v, u.abs() + v.abs()))
}

fn snap_corners(tracks: &mut [Track]) -> Vec<Option<usize>> {
    let starts = Starts::of(tracks, CELL_M);
    let n = tracks.len();
    let mut best_out: Vec<Option<(usize, f64, f64, f64)>> = vec![None; n];
    let mut best_in: Vec<Option<(usize, f64)>> = vec![None; n];
    for i in 0..n {
        for j in starts.near(tracks[i].ends[1], CELL_M) {
            let j = j as usize;
            if j == i {
                continue;
            }
            let Some((u, v, score)) = corner_match(&tracks[i], &tracks[j]) else {
                continue;
            };
            if best_out[i].is_none_or(|b| score < b.3) {
                best_out[i] = Some((j, u, v, score));
            }
            if best_in[j].is_none_or(|b| score < b.1) {
                best_in[j] = Some((i, score));
            }
        }
    }
    apply_corner_snaps(tracks, &best_out, &best_in)
}

fn apply_corner_snaps(
    tracks: &mut [Track],
    best_out: &[Option<(usize, f64, f64, f64)>],
    best_in: &[Option<(usize, f64)>],
) -> Vec<Option<usize>> {
    let n = tracks.len();
    let mut trim_end = vec![0.0_f64; n];
    let mut trim_start = vec![0.0_f64; n];
    let mut candidate = vec![None; n];
    for i in 0..n {
        if let Some((j, u, v, _)) = best_out[i]
            && best_in[j].is_some_and(|(owner, _)| owner == i)
        {
            trim_end[i] = u;
            trim_start[j] = v;
            candidate[i] = Some(j);
        }
    }
    let orig = tracks.to_vec();
    let mut applied = vec![false; n];
    for i in 0..n {
        if orig[i].length_m() + trim_end[i] - trim_start[i] >= MIN_TRACK_M {
            let d = orig[i].way();
            tracks[i].ends[0] = orig[i].ends[0] + d * trim_start[i];
            tracks[i].ends[1] = orig[i].ends[1] + d * trim_end[i];
            applied[i] = true;
        }
    }
    let mut corner_next = vec![None; n];
    for i in 0..n {
        if let Some(j) = candidate[i]
            && applied[i]
            && applied[j]
        {
            tracks[j].ends[0] = tracks[i].ends[1];
            corner_next[i] = Some(j);
        }
    }
    corner_next
}

fn best_crossing_target(
    tracks: &[Track],
    starts: &Starts<'_>,
    i: usize,
    crosses_street: &impl Fn(DVec2, DVec2, WalkOver) -> bool,
) -> Option<usize> {
    let ti = &tracks[i];
    let Surface::Sidewalk(over) = ti.surface else {
        return None;
    };
    let (end, di) = (ti.ends[1], ti.way());
    let mut best: Option<(usize, f64)> = None;
    for j in starts.near(end, MAX_CROSS_M) {
        let j = j as usize;
        if j == i || tracks[j].is_crossing() {
            continue;
        }
        let tj = &tracks[j];
        let gap = tj.ends[0] - end;
        let along = gap.dot(di);
        if !(MIN_CROSS_M..=MAX_CROSS_M).contains(&along)
            || di.perp_dot(gap).abs() > MAX_CROSS_OFFSET_M
            || di.dot(tj.way()) <= 0.85
            || !walls_aligned(ti, tj, 0.7)
        {
            continue;
        }
        let gap_dir = gap.normalize_or_zero();
        if gap_dir.dot(di) <= 0.85 {
            continue;
        }
        if best.is_some_and(|(_, d)| along >= d) {
            continue;
        }
        if crosses_street(end.midpoint(tj.ends[0]), gap_dir, over) {
            best = Some((j, along));
        }
    }
    best.map(|(j, _)| j)
}

fn add_crossings(
    tracks: &mut Vec<Track>,
    crosses_street: impl Fn(DVec2, DVec2, WalkOver) -> bool,
) -> Vec<Option<(usize, usize)>> {
    let orig_len = tracks.len();
    let starts = Starts::of(tracks, CROSS_CELL_M);
    let targets: Vec<Option<usize>> = (0..orig_len)
        .map(|i| best_crossing_target(tracks, &starts, i, &crosses_street))
        .collect();
    let mut crossing_of = vec![None; orig_len];
    for (i, target) in targets.into_iter().enumerate() {
        let Some(j) = target else { continue };
        let ti = tracks[i];
        let tj = tracks[j];
        let cross_idx = tracks.len();
        tracks.push(Track {
            ends: [ti.ends[1], tj.ends[0]],
            out: ti.out,
            on_wall: ti.on_wall,
            surface: Surface::Crossing,
        });
        crossing_of[i] = Some((cross_idx, j));
    }
    crossing_of
}

fn build_onward(
    tracks: &[Track],
    corner_next: &[Option<usize>],
    crossing_of: &[Option<(usize, usize)>],
) -> Vec<Vec<u32>> {
    let starts = Starts::of(tracks, CELL_M);
    let mut onward = vec![Vec::new(); tracks.len()];
    let orig_len = corner_next.len();
    for (i, entry) in crossing_of.iter().enumerate() {
        if let Some((cross_idx, target)) = *entry {
            onward[i].push(cross_idx as u32);
            onward[cross_idx].push(target as u32);
            if let Some(j) = corner_next[i] {
                onward[i].push(j as u32);
            }
        }
    }
    for i in 0..orig_len {
        let ti = &tracks[i];
        let (end, di) = (ti.ends[1], ti.way());
        if crossing_of[i].is_none()
            && let Some(j) = corner_next[i]
        {
            onward[i].push(j as u32);
        }
        for j in starts.near(end, JOINED_M) {
            let ju = j as usize;
            if ju == i || ju >= orig_len || onward[i].contains(&j) {
                continue;
            }
            let tj = &tracks[ju];
            if di.dot(tj.way()) > 0.3 && same_wall_side(ti, tj) {
                onward[i].push(j);
            }
        }
        if onward[i].is_empty() {
            for j in starts.near(end, BACK_M) {
                let ju = j as usize;
                if ju == i || ju >= orig_len {
                    continue;
                }
                let tj = &tracks[ju];
                if di.dot(tj.way()) < -0.7 && di.perp_dot(tj.ends[0] - end).abs() < 1.6 {
                    onward[i].push(j);
                }
            }
        }
    }
    onward
}

impl Sidewalks {
    /// Expands `walks` into opposing directed tracks, snaps block corners, bridges collinear ends
    /// across streets (verified by `crosses_street`), and prunes dead ends inside
    /// `(centre, known_m)`.
    pub fn joined(
        walks: &[Walk],
        (centre, known_m): (DVec2, f64),
        crosses_street: impl Fn(DVec2, DVec2, WalkOver) -> bool,
    ) -> Sidewalks {
        let mut tracks = merge_collinear(expand_tracks(walks));
        let corner_next = snap_corners(&mut tracks);
        let crossing_of = add_crossings(&mut tracks, crosses_street);
        let onward = build_onward(&tracks, &corner_next, &crossing_of);
        prune_dead_ends(tracks, onward, centre, known_m)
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

fn prune_dead_ends(
    tracks: Vec<Track>,
    onward: Vec<Vec<u32>>,
    centre: DVec2,
    known_m: f64,
) -> Sidewalks {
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

/// Spawning and motion tuning.
const COME_M: [f64; 2] = [70.0, 140.0];
const FIRST_S: f64 = 6.0;
const GONE_M: f64 = 165.0;
const ROOM_M: f64 = 7.0;
const LOOK_M: f64 = 0.75;
const LOOK_S: f64 = 0.18;
const TURN_M: f64 = 0.85;
const FASTER: f64 = 1.3;
const SLOWER: f64 = 3.6;
const BEHIND_M: f64 = 2.4;
const PICKED_M: f64 = 35.0;
const STEP_S: f64 = 0.05;
const STOP_BEFORE_KERB_M: f64 = 1.0;
const LOOK_CROSS_M: f64 = 16.0;

/// An adult riding a skateboard along sidewalks and straight across intersections.
#[derive(Clone, Debug)]
pub struct Rider {
    pub id: u32,
    pub at: DVec3,
    pub ahead: DVec2,
    pub speed: f64,
    pub ridden_m: f64,
    pub lean: f64,
    pub climb: f64,
    /// True while riding on a street-crossing segment between kerbs.
    pub crossing: bool,
    /// True while stopped at a kerb waiting for crossing motor vehicles to clear.
    pub waiting: bool,
    likes: f64,
    route: VecDeque<u32>,
    dice: u64,
}

impl Rider {
    /// Exposes this skater as a [`Vehicle`] so street traffic yields if they are mid-crossing.
    pub fn vehicle(&self) -> Vehicle {
        Vehicle {
            at: self.at_ground(),
            ahead: self.ahead,
            half: DVec2::new(0.55, 0.28),
            speed: self.speed,
        }
    }

    fn at_ground(&self) -> DVec2 {
        self.at.xz()
    }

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
            let weight = |k: u32| {
                if sidewalks.tracks[k as usize].is_crossing() {
                    4.0
                } else {
                    1.0
                }
            };
            let total: f64 = on.iter().map(|&k| weight(k)).sum();
            let mut left = roll(&mut self.dice) * total;
            let picked = on.iter().copied().find(|&k| {
                left -= weight(k);
                left <= 0.0
            });
            let next = picked.unwrap_or(on[on.len() - 1]);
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

    fn ride(&mut self, dt: f64, sidewalks: &Sidewalks, most: f64, waiting: bool) -> bool {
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
        self.crossing = self
            .route
            .front()
            .is_some_and(|&k| sidewalks.tracks[k as usize].is_crossing());
        self.waiting = waiting;
        true
    }

    fn crossing_limit(&self, sidewalks: &Sidewalks, traffic: &[Vehicle]) -> (f64, bool) {
        if traffic.is_empty() {
            return (f64::INFINITY, false);
        }
        let Some(&first_k) = self.route.front() else {
            return (f64::INFINITY, false);
        };
        let first = &sidewalks.tracks[first_k as usize];
        if first.is_crossing() {
            return (in_front_limit(self.at_ground(), self.ahead, traffic), false);
        }
        let Some((dist_to_kerb, cross)) = self.next_crossing(sidewalks) else {
            return (f64::INFINITY, false);
        };
        let t_clear = if dist_to_kerb < 1.8 && self.speed < 0.5 {
            cross.length_m() / self.likes + 1.4
        } else {
            dist_to_kerb / self.speed.max(self.likes * 0.5) + cross.length_m() / self.likes + 0.8
        };
        let blocked = traffic
            .iter()
            .any(|v| vehicle_conflicts_crossing(v, cross.ends[0], cross.ends[1], t_clear));
        if !blocked {
            return (f64::INFINITY, false);
        }
        let stop_dist = (dist_to_kerb - STOP_BEFORE_KERB_M).max(0.0);
        let limit = (1.6 * SLOWER * stop_dist).sqrt();
        let waiting = stop_dist < 0.8 && self.speed < 0.35;
        (limit, waiting)
    }

    fn next_crossing<'a>(&self, sidewalks: &'a Sidewalks) -> Option<(f64, &'a Track)> {
        let first_k = *self.route.front()?;
        let first = &sidewalks.tracks[first_k as usize];
        let along = (self.at_ground() - first.ends[0]).dot(first.way());
        let mut dist = (first.length_m() - along).max(0.0);
        for &k in self.route.iter().skip(1) {
            if dist > LOOK_CROSS_M {
                return None;
            }
            let track = &sidewalks.tracks[k as usize];
            if track.is_crossing() {
                return Some((dist, track));
            }
            dist += track.length_m();
        }
        None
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
        let first = on > 0.5 || (on > -0.5 && other.id < self.id);
        (first && aside < 0.55 && other.ahead.dot(self.ahead) > 0.3).then_some(on)
    }

    fn behind(&self, others: &[Spot], sidewalks: &Sidewalks) -> f64 {
        const SEEN_M: f64 = 10.0;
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

    fn settle(&mut self, dt: f64, surface: Surface, heights: &impl Heights) {
        let (at, y) = (self.at_ground(), self.at.y);
        let on = |p: DVec2| heights.height_m(p, self.ahead, surface, Some(y));
        let Some(to) = on(at) else { return };
        let climb = on(at + self.ahead * 0.35)
            .zip(on(at - self.ahead * 0.35))
            .map_or(0.0, |(a, b)| ((a - b) / 0.7).clamp(-0.3, 0.3));
        let near = (dt * 12.0).min(1.0);
        self.at.y += if (to - y).abs() > 1.5 {
            to - y
        } else {
            (to - y) * near
        };
        self.climb += (climb - self.climb) * near;
    }
}

fn in_front_limit(at: DVec2, ahead: DVec2, traffic: &[Vehicle]) -> f64 {
    let mut best = f64::INFINITY;
    for v in traffic {
        for k in 0..=10 {
            let m = f64::from(k) * 0.5;
            let p = at + ahead * m;
            let off = p - v.at;
            let local = DVec2::new(off.dot(v.ahead), off.perp_dot(v.ahead)).abs();
            if local.cmple(v.half + DVec2::splat(0.4)).all() {
                best = best.min((1.6 * SLOWER * (m - 0.8).max(0.0)).sqrt());
                break;
            }
        }
    }
    best
}

fn vehicle_conflicts_crossing(v: &Vehicle, a: DVec2, b: DVec2, t_clear: f64) -> bool {
    let (cross_dir, len) = (b - a).normalize_and_length();
    if len < 1e-3 {
        return false;
    }
    let trim = if len > 2.0 { 0.5 } else { 0.0 };
    let (a_in, b_in) = (a + cross_dir * trim, b - cross_dir * trim);
    let mid = a.midpoint(b);
    let speed = v.speed.max(0.0);
    if v.at.distance(mid) > len * 0.5 + v.half.x + speed * t_clear + 4.0 {
        return false;
    }
    // Check if the vehicle is already physically blocking the crosswalk right now.
    if segment_hits_box(a_in, b_in, v.at, v.ahead, v.half + DVec2::new(0.5, 0.4)) {
        return true;
    }
    // Only project vehicles crossing or turning across the skater's path.
    if v.ahead.dot(cross_dir).abs() >= 0.75 {
        return false;
    }
    let pad_half = v.half + DVec2::new(1.5, 0.9);
    let steps = (t_clear / 0.25).ceil().max(1.0) as u32;
    (1..=steps).any(|k| {
        let t = (f64::from(k) * 0.25).min(t_clear);
        let centre = v.at + v.ahead * (speed * t);
        segment_hits_box(a_in, b_in, centre, v.ahead, pad_half)
    })
}

fn segment_hits_box(a: DVec2, b: DVec2, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
    let local = |p: DVec2| {
        let off = p - centre;
        DVec2::new(off.dot(axis), off.perp_dot(axis))
    };
    let (p0, p1) = (local(a), local(b));
    let d = p1 - p0;
    let mut t_min = 0.0_f64;
    let mut t_max = 1.0_f64;
    for (o, dir, h) in [(p0.x, d.x, half.x), (p0.y, d.y, half.y)] {
        if dir.abs() < 1e-9 {
            if o < -h || o > h {
                return false;
            }
        } else {
            let t0 = (-h - o) / dir;
            let t1 = (h - o) / dir;
            t_min = t_min.max(t0.min(t1));
            t_max = t_max.min(t0.max(t1));
            if t_min > t_max {
                return false;
            }
        }
    }
    true
}

struct Spot {
    id: u32,
    at: DVec2,
    ahead: DVec2,
    speed: f64,
    track: Option<u32>,
    along: f64,
}

fn roll(dice: &mut u64) -> f64 {
    *dice = dice.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *dice;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Height lookup (m) for skateboard surfaces near `from` if provided.
pub trait Heights {
    fn height_m(&self, at: DVec2, way: DVec2, surface: Surface, from: Option<f64>) -> Option<f64>;
}

/// The adults skateboarding around the fly.
#[derive(Clone, Debug)]
pub struct Riders {
    pub riders: Vec<Rider>,
    /// Active motor vehicles crossing or travelling on nearby streets.
    pub traffic: Vec<Vehicle>,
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
            traffic: Vec::new(),
            most,
            sidewalks: Sidewalks::default(),
            next: 0,
            dice: seed,
            known_s: 0.0,
        }
    }

    /// Switches skaters onto refreshed sidewalk tracks, retaining aligned skaters.
    pub fn follow(&mut self, sidewalks: Sidewalks) {
        self.riders.retain_mut(|r| {
            let on = sidewalks.under(r.at_ground(), r.ahead);
            r.route = on.into_iter().collect();
            r.crossing = on.is_some_and(|k| sidewalks.tracks[k as usize].is_crossing());
            on.is_some()
        });
        self.sidewalks = sidewalks;
    }

    /// Advances all skaters for `dt` seconds around `eye`.
    pub fn step(&mut self, dt: f64, eye: DVec2, heights: &impl Heights) {
        let steps = (dt / STEP_S).ceil().clamp(1.0, 8.0);
        let dt = dt.min(steps * STEP_S) / steps;
        for _ in 0..steps as usize {
            let sidewalks = &self.sidewalks;
            let all: Vec<Spot> = self.riders.iter().map(|r| r.spot(sidewalks)).collect();
            let traffic = &self.traffic;
            self.riders.retain_mut(|r| {
                let (cross_limit, waiting) = r.crossing_limit(sidewalks, traffic);
                let most = r.behind(&all, sidewalks).min(cross_limit);
                r.ride(dt, sidewalks, most, waiting) && r.at_ground().distance(eye) < GONE_M
            });
        }
        for r in &mut self.riders {
            let surface = r
                .route
                .front()
                .map(|&k| self.sidewalks.tracks[k as usize].surface);
            let Some(surface) = surface else { continue };
            r.settle(steps * dt, surface, heights);
        }
        if !self.sidewalks.is_empty() {
            self.come_on(eye, heights);
            self.known_s += steps * dt;
        }
    }

    fn come_on(&mut self, eye: DVec2, heights: &impl Heights) {
        let near = |track: &Track| {
            !track.is_crossing() && track.ends[0].midpoint(track.ends[1]).distance(eye) < COME_M[1]
        };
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
        if track.is_crossing() {
            return;
        }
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
        let Some(y) = heights.height_m(at, track.way(), track.surface, None) else {
            return;
        };
        let likes = 3.4 + 1.6 * roll(&mut self.dice);
        self.riders.push(Rider {
            id: self.next,
            at: DVec3::new(at.x, y, at.y),
            ahead: track.way(),
            speed: likes,
            ridden_m: 8.0 * roll(&mut self.dice),
            lean: 0.0,
            climb: 0.0,
            crossing: false,
            waiting: false,
            likes,
            route: VecDeque::from([k]),
            dice: self.dice ^ u64::from(self.next).wrapping_mul(0xD6E8_FEB8_6659_FD93),
        });
        self.next = self.next.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests;
