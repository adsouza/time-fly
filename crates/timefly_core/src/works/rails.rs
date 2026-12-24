//! The ground a railway takes in a region: its track and the airfields' strips that cut it.
//! Trees whose crowns would reach the track, and buildings on a surveyed track, are not placed.
use crate::aviation::Strip;
use crate::cell_map::CellMap;
use crate::lookup::examined;
use bevy_math::{DVec2, DVec3, Vec3Swizzles};

/// The widest a drawn track bed reaches either side of its centreline (m).
pub const MAX_HALF_WIDTH: f64 = 5.;
/// The share of a tree's height its crown spreads sideways, for keeping crowns off the track.
pub const CROWN_SHARE: f64 = 0.75;
/// The side of a clearance bin (m).
pub const BIN: f64 = 128.;

/// The region's track as short segments in bins, and the airfield strips that cut it.
#[derive(Default)]
pub struct RailClearance {
    /// The region's airfield strips: no track is laid and nothing is placed on them.
    pub airfields: Vec<Strip>,
    bins: CellMap<(i32, i32), Vec<RailSegment>>,
    has_survey: bool,
}

struct RailSegment {
    a: DVec2,
    b: DVec2,
    surveyed: bool,
}

impl RailClearance {
    /// The bins a box from `lo` to `hi` touches.
    pub fn bins_for(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
        let lo = (lo / BIN).floor().as_ivec2();
        let hi = (hi / BIN).floor().as_ivec2();
        (lo.y..=hi.y).flat_map(move |z| (lo.x..=hi.x).map(move |x| (x, z)))
    }

    /// Reserves the track from `a` to `b`. A `surveyed` track also keeps buildings off it.
    pub fn add(&mut self, a: DVec2, b: DVec2, surveyed: bool) {
        self.has_survey |= surveyed;
        // Short spans keep a diagonal line from filling a square of bins.
        let n = (a.distance(b) / BIN).ceil().max(1.) as usize;
        let mut from = a;
        for i in 1..=n {
            let to = a.lerp(b, i as f64 / n as f64);
            for key in Self::bins_for(from.min(to), from.max(to)) {
                self.bins.entry(key).or_default().push(RailSegment {
                    a: from,
                    b: to,
                    surveyed,
                });
            }
            from = to;
        }
    }

    /// The surveyed tracks' segments that come into the box from `lo` to `hi`, each once.
    pub fn surveyed_in(&self, lo: DVec2, hi: DVec2) -> Vec<[DVec2; 2]> {
        let first_in_box =
            |s: &RailSegment| Self::bins_for(s.a.min(s.b).max(lo), s.a.max(s.b).min(hi)).next();
        Self::bins_for(lo, hi)
            .filter_map(|key| Some((key, self.bins.get(&key)?)))
            .flat_map(|(key, segments)| {
                segments
                    .iter()
                    // A segment lies in every bin its box touches: take it from the first.
                    .filter(move |s| s.surveyed && first_in_box(s) == Some(key))
                    .map(|s| [s.a, s.b])
            })
            .collect()
    }

    /// The clearance buildings read, from [`Self::surveyed_in`]'s segments.
    pub fn of_surveyed(tracks: &[[DVec2; 2]]) -> RailClearance {
        let mut rails = RailClearance::default();
        for &[a, b] in tracks {
            rails.add(a, b, true);
        }
        rails
    }

    /// Whether a building footprint (`centre`, `half` sizes, `yaw` radians) comes within 3 m of
    /// a surveyed track.
    pub fn overlaps_footprint(&self, centre: [f64; 2], half: [f64; 2], yaw: f64) -> bool {
        if !self.has_survey {
            return false;
        }
        let centre = DVec2::from(centre);
        let half = DVec2::from(half);
        let radius = (half + 3.).length();
        let axis = DVec2::new(yaw.cos(), -yaw.sin());
        examined("rail under a building", self.segments_round(centre, radius)).any(|edge| {
            edge.surveyed && super::segment_meets_rect(edge.a, edge.b, (centre, axis, half), 3.)
        })
    }

    /// Whether a tree of `height` (m) at `position` keeps its crown off the track and stands
    /// off the airfields.
    pub fn allows(&self, position: DVec3, height: f32) -> bool {
        if self.airfields.iter().any(|r| r.reserve(position.xz())) {
            return false;
        }
        if self.bins.is_empty() {
            return true;
        }
        let p = position.xz();
        let radius = MAX_HALF_WIDTH + CROWN_SHARE * f64::from(height);
        !examined("rail by a tree", self.segments_round(p, radius)).any(
            |&RailSegment { a, b, .. }| {
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
                p.distance_squared(a + t * d) <= radius * radius
            },
        )
    }

    /// The track in the bins within `radius` of `p`, a segment in several bins as often.
    fn segments_round(&self, p: DVec2, radius: f64) -> impl Iterator<Item = &RailSegment> {
        Self::bins_for(p - radius, p + radius)
            .filter_map(|key| self.bins.get(&key))
            .flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn railway_clearance_covers_endpoints_crowns_and_cross_bin_diagonals() {
        let mut field = RailClearance::default();
        let at = |x, z| DVec3::new(x, 100., z);
        assert!(field.allows(at(0., 0.), 20.));
        field.add(DVec2::splat(-512.), DVec2::splat(128.), true);
        assert!(field.overlaps_footprint([0., 0.], [20., 5.], 0.3));
        assert!(!field.overlaps_footprint([40., 0.], [20., 5.], 0.3));
        assert!(!field.allows(at(-256., -256.), 10.));
        assert!(!field.allows(at(128., 148.), 20.));
        assert!(field.allows(at(128., 148.1), 20.));
        assert!(!field.allows(at(0., 20.), 20.));
        assert!(field.allows(at(0., 20.), 5.));
    }
}
