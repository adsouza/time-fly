//! Railways beside a river whose banks are mapped. The world's rail tiles are generalized: a track
//! along a river's bank is a few chords of a kilometre and more, and where the river bends a chord
//! cuts across the water. Drawn as it is, New Orleans' riverfront railway crossed the Mississippi at
//! the French Quarter on a truss bridge and came back to the same bank (2026-12-30). [`round`]
//! leads such a chord round the bend on its own bank.

use std::sync::OnceLock;

use super::gorges::{self, Gorge};
use super::rings::METRES_PER_DEG;
use super::surveyed_reaches::locate;
use crate::deep_time::YearCe;

/// How far (m) from the water a led track keeps, where its ends leave it room.
const CLEAR_M: f64 = 35.0;
/// An end of a chord may lie this far (m) out in the river and still be on its bank: the tiles'
/// error.
const END_OUT_M: f64 = 70.0;
/// Such an end is brought this far (m) out of the water.
const END_CLEAR_M: f64 = 5.0;
/// How fast a track leaves its end's distance from the water for [`CLEAR_M`] (m per m).
const EASE: f64 = 0.25;
/// The share of the river's half width that a chord along its bank stays within. One that goes
/// farther out crosses the river.
const REACH: f64 = 0.5;
/// The length (m) of a led track's pieces.
const PIECE_M: f64 = 40.0;
/// Rivers narrower than this (m, their half width) are left alone: the tiles' error is as large.
const HALF_WIDTH_MIN_M: f64 = 150.0;

/// A river's line and half widths, and the box (degrees: south, west, north, east) round it.
struct River {
    gorge: &'static Gorge,
    points: Vec<[f64; 2]>,
    bbox: [f64; 4],
}

fn rivers() -> &'static [River] {
    static RIVERS: OnceLock<Vec<River>> = OnceLock::new();
    RIVERS.get_or_init(|| {
        let wide = |g: &&Gorge| {
            g.waters
                .iter()
                .any(|w| w.mapped_banks && w.depth_m.is_some())
                && g.points
                    .iter()
                    .all(|p| p.floor_half_m() >= HALF_WIDTH_MIN_M)
        };
        gorges::shipped()
            .iter()
            .filter(wide)
            .map(River::of)
            .collect()
    })
}

/// Where a point lies by a river.
struct Beside {
    /// The distance (m) from the bank: negative in the water.
    dry_m: f64,
    half_m: f64,
    /// The way out of the river, degrees of latitude and longitude to the metre.
    out: [f64; 2],
    left: bool,
}

impl River {
    fn of(gorge: &'static Gorge) -> Self {
        let points: Vec<[f64; 2]> = gorge.points.iter().map(|p| [p.lat(), p.lon()]).collect();
        let mut bbox = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for p in &points {
            for k in 0..2 {
                bbox[k] = bbox[k].min(p[k] - 0.01);
                bbox[k + 2] = bbox[k + 2].max(p[k] + 0.01);
            }
        }
        Self {
            gorge,
            points,
            bbox,
        }
    }

    fn near(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        (0..2).all(|k| a[k].max(b[k]) >= self.bbox[k] && a[k].min(b[k]) <= self.bbox[k + 2])
    }

    /// `None` past the river's ends.
    fn beside(&self, p: [f64; 2]) -> Option<Beside> {
        let (i, t, off_m) = locate(&self.points, (p[0], p[1]));
        if (i == 0 && t <= 0.0) || (i + 2 == self.points.len() && t >= 1.0) {
            return None;
        }
        let half = |i: usize| self.gorge.points[i].floor_half_m();
        let half_m = half(i) + (half(i + 1) - half(i)) * t;
        let (a, b) = (self.points[i], self.points[i + 1]);
        let k = p[0].to_radians().cos();
        let foot = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let way = [p[0] - foot[0], p[1] - foot[1]];
        let to_m = METRES_PER_DEG * way[0].hypot(way[1] * k);
        let east_north = |d: [f64; 2]| (d[1] * k, d[0]);
        let ((ax, ay), (wx, wy)) = (east_north([b[0] - a[0], b[1] - a[1]]), east_north(way));
        Some(Beside {
            dry_m: off_m - half_m,
            half_m,
            out: way.map(|d| d / to_m.max(1.0)),
            left: ax * wy - ay * wx > 0.0,
        })
    }

    fn round(&self, a: [f64; 2], b: [f64; 2]) -> Option<Vec<[f64; 2]>> {
        let k = (0.5 * (a[0] + b[0])).to_radians().cos();
        let length_m = METRES_PER_DEG * (b[0] - a[0]).hypot((b[1] - a[1]) * k);
        let pieces = (length_m / PIECE_M).ceil().max(1.0) as usize;
        let at = |i: usize| {
            let t = i as f64 / pieces as f64;
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        };
        let beside: Vec<Beside> = (0..=pieces)
            .map(|i| self.beside(at(i)))
            .collect::<Option<_>>()?;
        let ends = [&beside[0], &beside[pieces]];
        let on_one_bank = beside.iter().all(|p| p.left == ends[0].left)
            && ends.iter().all(|e| e.dry_m > -END_OUT_M)
            && beside.iter().all(|p| p.dry_m > -REACH * p.half_m);
        if !on_one_bank || beside.iter().all(|p| p.dry_m >= 0.0) {
            return None;
        }
        // Every track that meets an end moves it alike: by where it lies alone.
        let end_dry_m = ends.map(|e| if e.dry_m < 0.0 { END_CLEAR_M } else { e.dry_m });
        let led = beside.iter().enumerate().map(|(i, p)| {
            let along_m = length_m * i as f64 / pieces as f64;
            let least_m = CLEAR_M
                .min(end_dry_m[0] + EASE * along_m)
                .min(end_dry_m[1] + EASE * (length_m - along_m));
            let out_m = (least_m - p.dry_m).max(0.0);
            let q = at(i);
            [q[0] + p.out[0] * out_m, q[1] + p.out[1] * out_m]
        });
        Some(led.collect())
    }
}

/// The track from `a` to `b` (`[lat, lon]`), led along the bank it lies on where its chord cuts
/// across a mapped river's bend in `year`; `None` where it stays dry, or crosses the river.
pub fn round(a: [f64; 2], b: [f64; 2], year: YearCe) -> Option<Vec<[f64; 2]>> {
    rivers()
        .iter()
        .filter(|r| r.near(a, b) && year >= YearCe(f64::from(r.gorge.from)))
        .find_map(|r| r.round(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: YearCe = YearCe(2026.0);

    fn new_orleans() -> &'static River {
        let mut all = rivers().iter();
        all.find(|r| r.gorge.id == "new-orleans-mississippi")
            .unwrap()
    }

    fn dry_m(p: [f64; 2]) -> f64 {
        new_orleans().beside(p).unwrap().dry_m
    }

    #[test]
    fn the_french_quarters_railway_keeps_to_its_bank() {
        // Two of the tiles' chords, which meet at the Bywater's end.
        let (a, b, c) = (
            [29.95306, -90.06319],
            [29.96146, -90.05551],
            [29.96109, -90.04073],
        );
        for (from, to) in [(a, b), (b, c), (b, a)] {
            let middle = [0.5 * (from[0] + to[0]), 0.5 * (from[1] + to[1])];
            assert!(dry_m(middle) < -40.0);
            let led = round(from, to, NOW).unwrap();
            assert_eq!([led[0], led[led.len() - 1]], [from, to]);
            assert!(led.iter().all(|&p| dry_m(p) > 20.0));
            for w in led.windows(2) {
                let k = 29.95_f64.to_radians().cos();
                let step = METRES_PER_DEG * (w[1][0] - w[0][0]).hypot((w[1][1] - w[0][1]) * k);
                assert!((5.0..90.0).contains(&step), "{step}");
            }
        }
    }

    #[test]
    fn an_end_in_the_water_comes_out_where_every_track_finds_it() {
        let end = [29.95778, -90.03107];
        let one = round([29.95833, -90.03317], end, NOW).unwrap();
        let other = round(end, [29.95789, -90.03133], NOW).unwrap();
        let (p, q) = (one[one.len() - 1], other[0]);
        assert!((p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9);
        assert!((dry_m(p) - END_CLEAR_M).abs() < 3.0, "{}", dry_m(p));
    }

    #[test]
    fn bridges_and_tracks_ashore_are_left_alone() {
        // Straight over the river, from its bank to the middle, and well inland.
        for (a, b) in [
            ([29.9440, -90.0660], [29.9440, -90.0500]),
            ([29.9440, -90.0660], [29.9440, -90.0585]),
            ([29.9600, -90.0750], [29.9700, -90.0700]),
        ] {
            assert_eq!(round(a, b, NOW), None, "{a:?} {b:?}");
        }
    }

    #[test]
    fn before_its_river_a_track_is_left_alone() {
        let (a, b) = ([29.95306, -90.06319], [29.96146, -90.05551]);
        assert_eq!(round(a, b, YearCe(900.0)), None);
    }
}
