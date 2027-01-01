//! The platforms: their floors, screens, canopies, lamps and signs.

use bevy_math::{Vec2, Vec3};
use timefly_core::transport::elevated::Station;

use super::super::clocks::{self, PlatformClocks};
use super::super::letters;
use super::super::paint::{ALL, STANDING, dim, rgb};
use super::super::posters::facing;
use super::super::waiters::Bench;
use super::works::{Works, corners, strips};
use super::{Level, Platform, Raised, TOP_M, left, up};

const THICK_M: f32 = 0.28;
/// The least height (m) of a canopy over its platform, and how much its ridge is higher.
const CANOPY_M: f32 = 3.05;
const RIDGE_M: f32 = 0.3;
const RAILING_M: f32 = 1.15;
/// How high (m) the screens at a platform's back reach, and their panes begin.
const SCREEN_M: f32 = 2.3;
const SILL_M: f32 = 1.15;
/// How far apart (m) the canopy's posts stand.
const BAY_M: f32 = 4.6;
/// How much of a platform's length has a canopy.
const COVERED: f32 = 0.58;

/// The level number `index` of the station, with another over it if `roofed`.
/// Returns benches placed under its roofs (empty when `!works.near`).
pub(super) fn level(
    works: &mut Works,
    level: &Level,
    station: &Station,
    roofed: bool,
) -> Vec<Bench> {
    let covered = covered(level, roofed);
    let mut benches = Vec::new();
    for platform in &level.platforms {
        let build = Build {
            level,
            platform,
            top: level.rails + TOP_M,
            covered,
            roofed,
        };
        build.floor(works);
        build.back(works);
        build.wells(works);
        if roofed {
            build.lamps_below(works);
        } else {
            build.canopy(works);
            build.open_lamps(works);
        }
        build.names(works, station);
        build.benches(works, &mut benches);
    }
    benches
}

/// How far along the level its platforms have a roof.
fn covered(level: &Level, roofed: bool) -> [f32; 2] {
    let length = level.axis.length();
    if roofed {
        [0.0, length]
    } else {
        [
            length * (1.0 - COVERED) / 2.0,
            length * (1.0 + COVERED) / 2.0,
        ]
    }
}

/// The countdown clocks under the roofs, between the signs with the station's name.
pub(super) fn clocks(raised: &Raised) -> Vec<PlatformClocks> {
    const DOWN_M: f32 = 0.42;
    /// Clear of the post there.
    const PAST_M: f32 = 1.0;
    let mut all = Vec::new();
    for (h, level) in raised.levels.iter().enumerate() {
        let roofed = h + 1 < raised.levels.len();
        let axis = &level.axis;
        let [from, to] = covered(level, roofed);
        let stops = axis.stops(from, to, 3.0 * BAY_M);
        for (p, platform) in level.platforms.iter().enumerate() {
            let build = Build {
                level,
                platform,
                top: level.rails + TOP_M,
                covered: [from, to],
                roofed,
            };
            let mut clocks = PlatformClocks::new([h, p]);
            let t = platform.middle();
            for s in stops[1..stops.len() - 1].iter().step_by(2) {
                let s = s + PAST_M;
                if !build.in_well(s, t, clocks::HALF.x + 0.1) {
                    let along = up(axis.dir(s), 0.0);
                    let from = build.top + CANOPY_M;
                    clocks.hang(build.at(s, t, CANOPY_M - DOWN_M), along, from);
                }
            }
            if !clocks.is_empty() {
                all.push(clocks);
            }
        }
    }
    all
}

struct Build<'a> {
    level: &'a Level,
    platform: &'a Platform,
    top: f32,
    covered: [f32; 2],
    roofed: bool,
}

impl Build<'_> {
    fn at(&self, s: f32, t: f32, y: f32) -> Vec3 {
        up(self.level.axis.at(s, t), self.top + y)
    }

    /// Whether a stair's opening is at `s` along and `t` across, or within `room` of there; at its
    /// open end the way out is kept clear too.
    fn in_well(&self, s: f32, t: f32, room: f32) -> bool {
        const OUT_M: f32 = 1.8;
        self.platform.wells.iter().any(|w| {
            let (before, after) = if w.forward {
                (room, OUT_M)
            } else {
                (OUT_M, room)
            };
            (w.from - before..w.to + after).contains(&s)
                && (w.low - room..w.high + room).contains(&t)
        })
    }

    fn floor(&self, works: &mut Works) {
        let (axis, p) = (&self.level.axis, self.platform);
        let length = axis.length();
        let boards = works.look.boards;
        let under = dim(works.look.iron, 0.6);
        for piece in strips(axis, [0.0, length], [p.low, p.high], &p.wells, 14.0) {
            let [from, to, low, high] = piece;
            let ends = [from < 0.01, to > length - 0.01];
            let rim = [low - p.low < 0.01, ends[1], p.high - high < 0.01, ends[0]];
            works.plate(
                corners(axis, piece, self.top),
                THICK_M,
                [boards, under],
                rim,
            );
        }
        let (line, wide) = works.look.edge;
        for (i, edge) in [p.low, p.high].into_iter().enumerate() {
            let inward = if i == 0 { 1.0 } else { -1.0 };
            // The girder under the edge, and the brackets that carry the floor out to it.
            for &[a, b] in axis.stops(0.0, length, 14.0).array_windows() {
                let t = edge + inward * 0.14;
                let (a, b) = (self.at(a, t, -THICK_M - 0.2), self.at(b, t, -THICK_M - 0.2));
                let half = Vec3::new(a.distance(b) / 2.0, 0.2, 0.08);
                works.block((a + b) / 2.0, b - a, half, works.look.iron, ALL);
            }
            if p.trains[i] {
                let (t0, t1) = (edge, edge + inward * wide);
                for &[a, b] in axis.stops(0.0, length, 14.0).array_windows() {
                    let ends = [(a, t0), (b, t0), (b, t1), (a, t1)];
                    let c = ends.map(|(s, t)| self.at(s, t, 0.008));
                    works.body.quad(c, line, Vec3::Y);
                }
            }
        }
        for &[a, _] in axis.stops(1.0, length - 1.0, BAY_M).array_windows() {
            let (from, to) = (self.at(a, p.low, 0.0), self.at(a, p.high, 0.0));
            let half = Vec3::new(from.distance(to) / 2.0, 0.16, 0.07);
            let centre = (from + to) / 2.0 - Vec3::Y * (THICK_M + 0.16);
            // Where a stair comes up there is no beam across it.
            if self.crosses_well(a) {
                continue;
            }
            works.detail(centre, to - from, half, works.look.iron);
            // A knee under the overhang, from the girders beside the track.
            if let (Some((_, out)), true) = (p.back(), works.near) {
                let (inner, far) = if out > 0.0 {
                    (p.low, p.high)
                } else {
                    (p.high, p.low)
                };
                let knee = self.at(a, inner + out * 0.5, -1.7);
                let tip = self.at(a, inner + (far - inner) * 0.8, -THICK_M - 0.25);
                works.body.bar(knee, tip, [0.08, 0.06], 5, works.look.iron);
            }
        }
        // The rails across its ends, where no train is.
        for (s, inset) in [(0.0, 0.06), (length, -0.06)] {
            let (a, b) = (p.low + 0.1, p.high - 0.1);
            works.railing(
                self.at(s + inset, a, 0.0),
                self.at(s + inset, b, 0.0),
                RAILING_M,
            );
        }
    }

    fn crosses_well(&self, s: f32) -> bool {
        let mut wells = self.platform.wells.iter();
        wells.any(|w| (w.from - 0.2..w.to + 0.2).contains(&s))
    }

    /// The screens and the railings along the side that no trains stop at.
    fn back(&self, works: &mut Works) {
        let Some((edge, out)) = self.platform.back() else {
            return;
        };
        let (axis, length) = (&self.level.axis, self.level.axis.length());
        let t = edge - out * 0.08;
        let [from, to] = self.covered;
        for [a, b] in [[0.0, from], [to, length]] {
            if b - a > 0.2 {
                for &[a, b] in axis.stops(a, b, 14.0).array_windows() {
                    works.railing(self.at(a, t, 0.0), self.at(b, t, 0.0), RAILING_M);
                }
            }
        }
        let look = works.look;
        for &[a, b] in axis.stops(from, to, BAY_M).array_windows() {
            let ends = [axis.at(a, t), axis.at(b, t)];
            let height = |y: f32| self.top + y;
            works.wall(ends, 0.08, [height(0.0), height(SILL_M)], look.wall);
            works.wall(ends, 0.04, [height(SILL_M), height(SCREEN_M)], look.pane);
            for y in [0.12, SILL_M, SCREEN_M] {
                let mid = up((ends[0] + ends[1]) / 2.0, height(y));
                let along = up(ends[1] - ends[0], 0.0);
                let half = Vec3::new(along.length() / 2.0, 0.05, 0.06);
                works.detail(mid, along, half, look.band);
            }
            // The panes' bars.
            for i in 1..4 {
                let p = ends[0].lerp(ends[1], i as f32 / 4.0);
                let mid = up(p, height((SILL_M + SCREEN_M) / 2.0));
                let along = up(ends[1] - ends[0], 0.0);
                let half = Vec3::new(0.025, (SCREEN_M - SILL_M) / 2.0, 0.035);
                works.detail(mid, along, half, look.band);
            }
        }
    }

    /// The railings round the stairs' openings, open where people come up.
    fn wells(&self, works: &mut Works) {
        for w in &self.platform.wells {
            let closed = if w.forward { w.from } else { w.to };
            let shut = [self.at(closed, w.low, 0.0), self.at(closed, w.high, 0.0)];
            works.railing(shut[0], shut[1], RAILING_M);
            for t in [w.low, w.high] {
                works.railing(self.at(w.from, t, 0.0), self.at(w.to, t, 0.0), RAILING_M);
            }
        }
    }

    /// Where a canopy's posts stand across the platform.
    fn posts(&self) -> Vec<f32> {
        match self.platform.back() {
            Some((edge, out)) => vec![edge - out * 0.2],
            None if self.platform.high - self.platform.low > 6.0 => {
                vec![self.platform.low + 1.9, self.platform.high - 1.9]
            }
            None => vec![self.platform.middle()],
        }
    }

    fn canopy(&self, works: &mut Works) {
        let (axis, p) = (&self.level.axis, self.platform);
        let [from, to] = self.covered;
        let look = works.look;
        // The roof falls from its ridge to the edges, a side platform's from its back.
        let (low, high) = (p.low + 0.12, p.high - 0.12);
        let ridge = match p.back() {
            Some((edge, _)) if edge == p.low => p.low - 0.15,
            Some(_) => p.high + 0.15,
            None => p.middle(),
        };
        let y = |t: f32| {
            let widest = (ridge - low).abs().max((ridge - high).abs());
            CANOPY_M + RIDGE_M * (1.0 - (t - ridge).abs() / widest)
        };
        let sides = [[low.min(ridge), ridge], [ridge, high.max(ridge)]];
        let stops = axis.stops(from, to, BAY_M);
        for [a, b] in sides.into_iter().filter(|[a, b]| b - a > 0.3) {
            for &[s, e] in axis.stops(from, to, 14.0).array_windows() {
                let c = [(s, a), (e, a), (e, b), (s, b)].map(|(s, t)| self.at(s, t, y(t)));
                let ends = [s <= from + 0.01, e >= to - 0.01];
                let rim = [a != ridge, ends[1], b != ridge, ends[0]];
                works.plate(c, 0.1, [look.roof, dim(look.wall, 0.8)], rim);
            }
        }
        for &s in &stops {
            for t in self.posts() {
                // A post in the way of a stair is carried by the ones beside it.
                if self.in_well(s, t, 0.15) && p.back().is_none() {
                    continue;
                }
                let foot = self.at(s, t, 0.0);
                works.post(foot, self.top + y(t) - 0.1, 0.075, axis.dir(s), look.iron);
                for end in [low, high] {
                    let (a, b) = (self.at(s, t, y(t) - 0.55), self.at(s, end, y(end) - 0.14));
                    if (end - t).abs() > 0.6 && works.near {
                        works.body.bar(a, b, [0.05, 0.03], 5, look.iron);
                    }
                }
            }
        }
        for (i, &[a, b]) in stops.array_windows().enumerate() {
            if i % 2 == 0 {
                let t = (low + high) / 2.0;
                let at = self.at((a + b) / 2.0, t, y(t) - 0.2);
                works.lamp(at, axis.dir((a + b) / 2.0));
            }
        }
    }

    /// The lamps under another level's tracks.
    fn lamps_below(&self, works: &mut Works) {
        let axis = &self.level.axis;
        for &[a, b] in axis.stops(2.0, axis.length() - 2.0, 9.0).array_windows() {
            let s = (a + b) / 2.0;
            let p = self.at(s, self.platform.middle(), CANOPY_M);
            works.lamp(p, axis.dir(s));
        }
    }

    /// The lamps on posts past the canopy.
    fn open_lamps(&self, works: &mut Works) {
        let (axis, length) = (&self.level.axis, self.level.axis.length());
        let t = match self.platform.back() {
            Some((edge, out)) => edge - out * 0.18,
            None => self.platform.middle(),
        };
        let [from, to] = self.covered;
        for [a, b] in [[0.0, from], [to, length]] {
            for &[a, b] in axis.stops(a, b, 13.0).array_windows() {
                let s = (a + b) / 2.0;
                if self.in_well(s, t, 0.2) {
                    continue;
                }
                let iron = works.look.iron;
                works.post(self.at(s, t, 0.0), self.top + 3.4, 0.05, axis.dir(s), iron);
                // Its arm reaches over the platform.
                let over = (self.platform.middle() - t).clamp(-0.9, 0.9);
                let across = up(left(axis.dir(s)), 0.0);
                let head = self.at(s, t, 3.4) + across * over;
                if over.abs() > 0.1 {
                    let middle = self.at(s, t, 3.4) + across * (over / 2.0);
                    let half = Vec3::new(over.abs() / 2.0, 0.03, 0.03);
                    works.detail(middle, across, half, iron);
                }
                works.lamp(head - Vec3::Y * 0.06, axis.dir(s));
            }
        }
    }

    /// The station's name along the platform.
    fn names(&self, works: &mut Works, station: &Station) {
        let name = letters::shown(&station.name, 24);
        let half = Vec2::new(
            (letters::width(&name, 0.24) / 2.0 + 0.2).clamp(0.9, 2.0),
            0.21,
        );
        let axis = &self.level.axis;
        let [from, to] = self.covered;
        let stops = axis.stops(from, to, 3.0 * BAY_M);
        if let Some((edge, out)) = self.platform.back() {
            // Posters on the screen, halfway between the names.
            for &s in &stops[1..stops.len() - 1] {
                let centre = self.at(s, edge - out * 0.17, 1.55);
                let towards = up(left(axis.dir(s)), 0.0) * -out;
                works.poster(&facing(centre, up(axis.dir(s), 0.0), towards));
            }
        }
        for &[a, b] in stops.array_windows() {
            let s = (a + b) / 2.0;
            let along = up(axis.dir(s), 0.0);
            let across = up(left(axis.dir(s)), 0.0);
            match self.platform.back() {
                // On the screen, for the train to read.
                Some((edge, out)) => {
                    let out = -out;
                    let centre = self.at(s, edge + out * 0.17, 1.72);
                    let towards = across * out;
                    works.board(facing(centre, along, towards), half, &name);
                }
                // Under the canopy, to either side.
                None if !self.in_well(s, self.platform.middle(), 0.6) => {
                    let y = if self.roofed { 2.7 } else { CANOPY_M - 0.35 };
                    let centre = self.at(s, self.platform.middle(), y);
                    for side in [1.0, -1.0] {
                        let towards = across * side;
                        let centre = centre + towards * 0.04;
                        works.board(facing(centre, along, towards), half, &name);
                    }
                }
                None => {}
            }
        }
    }

    /// Wooden benches placed in spaced canopy bays, clear of stair openings and platform ends.
    fn benches(&self, works: &mut Works, out: &mut Vec<Bench>) {
        if !works.near {
            return;
        }
        let axis = &self.level.axis;
        let length = axis.length();
        let [from, to] = self.covered;
        let stops = axis.stops(from, to, BAY_M);
        let bays = stops.len().saturating_sub(1);
        let wood = rgb(0x7a5230);
        for (i, &[a, b]) in stops.array_windows().enumerate() {
            let pick = i % 3 == 1 || (bays < 3 && i == bays / 2);
            if !pick || b - a < 2.6 {
                continue;
            }
            let s = (a + b) / 2.0;
            if s < 1.2 || s > length - 1.2 {
                continue;
            }
            let dir = axis.dir(s);
            let (t, face, backrest) = match self.platform.back() {
                Some((edge, side)) => {
                    let t = edge - side * 0.46;
                    let track_edge = if side > 0.0 {
                        self.platform.low
                    } else {
                        self.platform.high
                    };
                    if (t - track_edge).abs() < 1.80 {
                        continue;
                    }
                    (t, Some(left(dir) * -side), Some(side))
                }
                None => {
                    if self.platform.high - self.platform.low < 2.8 {
                        continue;
                    }
                    (self.platform.middle(), None, None)
                }
            };
            if self.in_well(s, t, 1.35) {
                continue;
            }
            let along = up(dir, 0.0);
            works.block(
                self.at(s, t, 0.43),
                along,
                Vec3::new(0.95, 0.03, 0.24),
                wood,
                STANDING,
            );
            for e in [-0.8, 0.8] {
                works.block(
                    self.at(s + e, t, 0.2),
                    along,
                    Vec3::new(0.03, 0.2, 0.22),
                    wood,
                    STANDING,
                );
            }
            if let Some(side) = backrest {
                works.block(
                    self.at(s, t + side * 0.20, 0.72),
                    along,
                    Vec3::new(0.95, 0.18, 0.03),
                    wood,
                    STANDING,
                );
            }
            out.push(Bench {
                at: self.at(s, t, 0.46),
                along: dir,
                half_len: 0.95,
                face,
            });
        }
    }
}
