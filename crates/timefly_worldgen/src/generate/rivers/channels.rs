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

use std::sync::OnceLock;

use bevy_math::DVec3;
use timefly_core::deep_time::{CalendarYear, YearCe, YearsBp};
use timefly_core::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::hydrology::surveyed_reaches::{self, HOLD_M, locate};
use timefly_core::region::frame::EARTH_RADIUS_M;
use timefly_core::works::gorges::{Gorge, Point, Water, shipped};

use super::{Phase, RiverBuilder, SubPoint};

/// How far apart (m) a river's points lie on a course that runs into a channel: under half an
/// inner texel, so the drawn river meets the channel's end.
const CHANNEL_SUBPOINT_M: f64 = 125.0;
/// How far (m) into a channel the region's river runs on: its last texels fade out, and without
/// this it stopped about 85 m short of the channel.
const OVERLAP_M: f64 = 75.0;
/// Over how far (m) from the end of a channel's water the river's level eases to the channel's.
const LEVEL_EASE_M: f64 = 1_000.0;

/// A stretch of river drawn from its mapped banks.
#[derive(Clone, Debug)]
struct Channel {
    /// Its centreline, `[lat, lon]` degrees, upstream first.
    points: Vec<[f64; 2]>,
    /// The water's level (m) at its first and last point.
    levels_m: [f64; 2],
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
        if !water.mapped_banks || !surveyed_reaches::shipped().iter().any(surveyed) {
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
            levels_m: [level(first), level(last)],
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
        year >= f64::from(self.from) && self.water.stands_at(year)
    }

    /// Whether the river at render direction `d` is this channel's: within [`HOLD_M`] of its
    /// centreline, between its ends.
    fn holds(&self, d: DVec3) -> bool {
        if !self.near(d) {
            return false;
        }
        let (segment, t, distance_m) =
            locate(&self.points, geo_to_latlon(render_to_geo(RenderDir(d))));
        let before = segment == 0 && t <= 0.0;
        let past = segment + 2 == self.points.len() && t >= 1.0;
        distance_m <= HOLD_M && !before && !past
    }

    /// Whether the river at `d` is left to this channel: it [holds](Self::holds) it, and `d`
    /// lies more than [`OVERLAP_M`] from its ends.
    fn draws(&self, d: DVec3) -> bool {
        self.holds(d) && self.ends().iter().all(|e| metres(*e, d) > OVERLAP_M)
    }

    /// The level (m) of the river at `d` that stands at `level_m` away from here: this
    /// channel's along it and to the end of its water, easing back over [`LEVEL_EASE_M`].
    fn level_m(&self, d: DVec3, level_m: f64) -> f64 {
        if !self.near(d) {
            return level_m;
        }
        let away = self.ends().map(|e| metres(e, d));
        let nearest = usize::from(away[1] < away[0]);
        let t = if self.holds(d) {
            0.0
        } else {
            ((away[nearest] - self.half_widths_m[nearest]) / LEVEL_EASE_M).clamp(0.0, 1.0)
        };
        let eased = t * t * (3.0 - 2.0 * t);
        self.levels_m[nearest] + (level_m - self.levels_m[nearest]) * eased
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
/// [`CHANNEL_SUBPOINT_M`] where it runs into a channel.
pub(super) fn course_step_m(path: &[DVec3], subpoint_m: f64, age: YearsBp) -> f64 {
    let meets = |c: &&Channel| path.iter().any(|&p| c.holds(p));
    if standing(age.date()).iter().any(meets) {
        subpoint_m.min(CHANNEL_SUBPOINT_M)
    } else {
        subpoint_m
    }
}

/// Eases `p`'s water to the level of each channel nearby, its bed with it.
fn ease(p: &mut SubPoint, channels: &[&Channel]) {
    for c in channels {
        let level = c.level_m(p.dir, f64::from(p.level_m)) as f32;
        p.bed_m += level - p.level_m;
        p.level_m = level;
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
