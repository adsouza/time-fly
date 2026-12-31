//! River channels drawn from their mapped banks (2026-12-23, the owner: Berlin's Spree was drawn
//! twice, a turquoise river weaving across a grey one).
//!
//! **Why.** A gorge whose water keeps to its mapped banks ([`Water::mapped_banks`]) along a
//! surveyed reach ([`timefly_core::hydrology::surveyed_reaches`]) is the river itself: the
//! Spree round Berlin's government quarter, the Mississippi past the Gateway Arch. The region's
//! own river runs there too, from points 500 m apart on 293 m texels, so it cut straight across
//! bends the banks go round. In a dam's canyon the walls hide most of it; between low banks
//! both showed.
//!
//! **The rule.** Along a channel the region draws no water of its own ([`Channel::draws`]): its
//! river stops just inside one end and starts again at the other. Its bed and valley stay. (Far
//! off the ground's triangles are wider than the channel, and over uncut ground they hid most of
//! the Spree.) The river's course is followed there in steps of [`CHANNEL_SUBPOINT_M`], so that
//! it arrives at the channel's ends, and over the last [`LEVEL_EASE_M`] its level eases to the
//! channel's ([`Channel::level_m`]).
//!
//! **A dam's canyon.** Its river is the region's own too: the mapped course follows the canyon's
//! line ([`surveyed_reaches::gorge_reaches`]). The canyon is cut on its own, and the region cuts no
//! bed along it: its bed is some two texels wide, and the canyon's water, or the reservoir's from
//! above the dam, spread out over it. Only over the last [`FOOT_M`] does it come down to the
//! canyon's water, so that the river goes on from there at the canyon's level.

use std::sync::OnceLock;

use bevy_math::DVec3;
use timefly_core::deep_time::{CalendarYear, YearCe, YearsBp};
use timefly_core::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::hydrology::gorges::{Gorge, Point, Water, shipped};
use timefly_core::hydrology::surveyed_reaches::{self, HOLD_M, locate};
use timefly_core::region::frame::EARTH_RADIUS_M;

use super::{Phase, RiverBuilder, SubPoint, angle};

/// How far apart (m) a river's points lie on a course that runs into a channel: under half an
/// inner texel, so the drawn river meets the channel's end.
const CHANNEL_SUBPOINT_M: f64 = 125.0;
/// How long (m) a course line may be to take those steps; a longer one's steps are longer in
/// proportion. The shipped lattice's nodes lie some 10 km apart; on a test's coarse one a course
/// runs to over a thousand kilometres, and the work to draw it grows with the square of its points.
const CHANNEL_COURSE_M: f64 = 125_000.0;
/// How far (m) into a channel the region's river runs on: its last texels fade out, and without
/// this it stopped about 85 m short of the channel.
const OVERLAP_M: f64 = 75.0;
/// Over how far (m) from the end of a channel's water the river's level eases to the channel's.
const LEVEL_EASE_M: f64 = 1_000.0;

/// How far (m) the region's bed stands over the water of a dam's canyon, at least.
const TERRACE_M: f64 = 1.0;
/// Over how far (m) from the foot of a dam's canyon the region's bed comes down to its water: it
/// stands on that over the nearer half, some texels wide, and rises to the ground over the other.
const FOOT_M: f64 = 600.0;

/// A stretch of river drawn from its mapped banks, or from a dam's canyon.
#[derive(Clone, Debug)]
struct Channel {
    /// Its centreline, `[lat, lon]` degrees, upstream first.
    points: Vec<[f64; 2]>,
    /// The water's level (m) at each point.
    levels_m: Vec<f64>,
    /// Whether it is a dam's canyon, not a river between a city's banks.
    canyon: bool,
    /// Its half width (m) at its first and last point: its water ends in a half circle there.
    half_widths_m: [f64; 2],
    from: CalendarYear,
    water: Water,
    /// A ball round the channel and its easing: its centre, and its radius on the unit sphere.
    centre: DVec3,
    radius: f64,
}

impl Channel {
    /// `gorge`'s `water`, where it is a river's own channel.
    fn of(gorge: &Gorge, water: &Water) -> Option<Self> {
        let run = &gorge.points[water.first..=water.last];
        let surveyed =
            |r: &surveyed_reaches::Reach| run.iter().all(|p| r.near_line(p.lat(), p.lon(), HOLD_M));
        let runs = water.depth_m.is_some() && (water.mapped_banks || gorge.at_dam());
        if !runs || !surveyed_reaches::all().any(surveyed) {
            return None;
        }
        let (first, last) = (&run[0], &run[run.len() - 1]);
        let level = |p: &Point| water.level_at(p.floor_m());
        let half_widths_m = [first, last].map(Point::floor_half_m);
        let dirs: Vec<DVec3> = run.iter().map(|p| dir([p.lat(), p.lon()])).collect();
        let centre = dirs[dirs.len() / 2];
        let far = dirs.iter().map(|d| d.distance(centre)).fold(0.0, f64::max);
        Some(Self {
            points: run.iter().map(|p| [p.lat(), p.lon()]).collect(),
            levels_m: run.iter().map(level).collect(),
            canyon: gorge.at_dam(),
            half_widths_m,
            from: gorge.from,
            water: water.clone(),
            centre,
            radius: far + (half_widths_m[0].max(half_widths_m[1]) + LEVEL_EASE_M) / EARTH_RADIUS_M,
        })
    }

    fn near(&self, d: DVec3) -> bool {
        d.distance(self.centre) <= self.radius
    }

    fn stands_at(&self, year: YearCe) -> bool {
        year >= YearCe(f64::from(self.from)) && self.water.stands_at(year)
    }

    /// The channel's level (m) at render direction `d`, where the river there is this channel's:
    /// within [`HOLD_M`] of its centreline, between its ends.
    fn held_level_m(&self, d: DVec3) -> Option<f64> {
        if !self.near(d) {
            return None;
        }
        let (segment, t, distance_m) =
            locate(&self.points, geo_to_latlon(render_to_geo(RenderDir(d))));
        let before = segment == 0 && t <= 0.0;
        let past = segment + 2 == self.points.len() && t >= 1.0;
        let (a, b) = (self.levels_m[segment], self.levels_m[segment + 1]);
        (distance_m <= HOLD_M && !before && !past).then_some(a + (b - a) * t)
    }

    /// Whether the river at `d` is this channel's ([`Self::held_level_m`]).
    fn holds(&self, d: DVec3) -> bool {
        self.held_level_m(d).is_some()
    }

    /// Whether the river at `d` is left to this channel: it [holds](Self::holds) it, and `d`
    /// lies more than [`OVERLAP_M`] from its ends.
    fn draws(&self, d: DVec3) -> bool {
        self.holds(d) && self.ends().iter().all(|e| metres(*e, d) > OVERLAP_M)
    }

    /// The level (m) of the river at `d` that stands at `level_m` away from here: this
    /// channel's along it and to the end of its water, easing back over [`LEVEL_EASE_M`].
    fn level_m(&self, d: DVec3, level_m: f64) -> f64 {
        if let Some(held) = self.held_level_m(d) {
            return held;
        }
        let (end, past_m) = self.past_end_m(d);
        let t = (past_m / LEVEL_EASE_M).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        let end_m = self.levels_m[end * (self.levels_m.len() - 1)];
        end_m + (level_m - end_m) * eased
    }

    /// The channel's end nearest to `d` (0 its first point's, 1 its last's), and how far (m) `d`
    /// lies past the end of its water.
    fn past_end_m(&self, d: DVec3) -> (usize, f64) {
        let away = self.ends().map(|e| metres(e, d));
        let end = usize::from(away[1] < away[0]);
        (end, away[end] - self.half_widths_m[end])
    }

    /// The render directions of its first and last point.
    fn ends(&self) -> [DVec3; 2] {
        [self.points[0], self.points[self.points.len() - 1]].map(dir)
    }
}

fn metres(a: DVec3, b: DVec3) -> f64 {
    a.distance(b) * EARTH_RADIUS_M
}

fn dir([lat, lon]: [f64; 2]) -> DVec3 {
    geo_to_render(latlon_to_geo(lat, lon)).0
}

/// The channels standing in `year`.
fn standing(year: YearCe) -> Vec<&'static Channel> {
    static CHANNELS: OnceLock<Vec<Channel>> = OnceLock::new();
    CHANNELS
        .get_or_init(|| {
            shipped()
                .iter()
                .flat_map(|g| g.waters.iter().filter_map(|w| Channel::of(g, w)))
                .collect()
        })
        .iter()
        .filter(|c| c.stands_at(year))
        .collect()
}

/// How far apart (m) the points of the course line `path` lie at `age`: `subpoint_m`, or at most
/// [`CHANNEL_SUBPOINT_M`] where it runs into a channel (more on one over [`CHANNEL_COURSE_M`]).
pub(super) fn course_step_m(path: &[DVec3], subpoint_m: f64, age: YearsBp) -> f64 {
    let meets = |c: &&Channel| path.iter().any(|&p| c.holds(p));
    if standing(age.date()).iter().any(meets) {
        let steps = path.windows(2).map(|w| angle(w[0], w[1]) * EARTH_RADIUS_M);
        let longer = (steps.sum::<f64>() / CHANNEL_COURSE_M).max(1.0);
        subpoint_m.min(CHANNEL_SUBPOINT_M * longer)
    } else {
        subpoint_m
    }
}

/// Sets `p`'s water to the level of the channel it lies in, or else eases it to the nearest
/// one's, its bed with it.
fn ease(p: &mut SubPoint, channels: &[&Channel]) {
    let near = channels.iter().filter(|c| c.near(p.dir));
    let past_m = |c: &&&Channel| {
        if c.holds(p.dir) {
            f64::NEG_INFINITY
        } else {
            c.past_end_m(p.dir).1
        }
    };
    let Some(c) = near.min_by(|a, b| past_m(a).total_cmp(&past_m(b))) else {
        return;
    };
    let level = c.level_m(p.dir, f64::from(p.level_m)) as f32;
    p.bed_m += level - p.level_m;
    p.level_m = level;
    if c.canyon && c.holds(p.dir) {
        let low = f64::from(p.level_m) + TERRACE_M;
        let up = (2.0 * metres(c.ends()[1], p.dir) / FOOT_M - 1.0).clamp(0.0, 1.0);
        p.bed_m = (low + (p.coarse_m - low).max(0.0) * up) as f32;
        p.level_m = p.bed_m;
        p.depth_m = 0.0;
    }
}

impl RiverBuilder<'_> {
    /// Draws no water along the channels standing at the era: each river stops where a channel
    /// starts, at the channel's level, and goes on from its other end. Only for the field that
    /// draws the channels, the inner one. Call once the rivers are done; a pure function of the
    /// era's rivers, so every region of an era agrees.
    pub fn yield_to_channels(&mut self) {
        debug_assert!(self.phase == Phase::Done, "the rivers are not finished");
        let channels = standing(self.hydro.age.date());
        if channels.is_empty() {
            return;
        }
        for p in &mut self.subpoints {
            ease(p, &channels);
        }
        for seg in &mut self.out {
            let first = seg.first as usize;
            if let Some(next) = &mut seg.next {
                ease(next, &channels);
            }
            let points = self.subpoints[first..first + seg.count as usize]
                .iter()
                .chain(&seg.next);
            let left: Vec<bool> = points
                .map(|p| channels.iter().any(|c| c.draws(p.dir)))
                .collect();
            let mut inside = left.windows(2).enumerate().filter(|(_, w)| w[0] && w[1]);
            if let Some((start, _)) = inside.next() {
                let last = inside.next_back().map_or(start, |(j, _)| j);
                seg.channel = start as u32..last as u32 + 1;
            }
        }
    }
}

#[cfg(test)]
#[path = "channels_tests.rs"]
mod tests;
