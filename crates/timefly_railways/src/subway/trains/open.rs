//! Where the cars of a train on an elevated line are.

use bevy_math::{DVec3, Vec3, Vec3Swizzles as _};
use timefly_core::transport::subway::trains::{FLOOR_M, Stock};

use super::Pose;
use crate::elevated::Waypoint;

/// How far (m) apart the points of a stretch of track are.
const STEP_M: f64 = 8.0;
/// How far (m) into a tunnel's mouth a train is still drawn.
const MOUTH_M: f64 = 45.0;

/// The way of a train over one leg of its trip.
#[derive(Clone, Debug)]
pub struct OpenWay(Vec<Waypoint>);

impl OpenWay {
    /// `None` without so much as a piece of track.
    pub fn new(points: Vec<Waypoint>) -> Option<Self> {
        (points.len() > 1).then_some(Self(points))
    }

    pub fn length_m(&self) -> f64 {
        self.0[self.0.len() - 1].along_m
    }

    /// The top of the rails from `from` to `to` metres along, straight on past the ends, every
    /// few metres.
    pub fn stretch(&self, from: f64, to: f64) -> Vec<DVec3> {
        let steps = ((to - from) / STEP_M).ceil().max(1.0);
        (0..=steps as usize)
            .map(|i| self.point(from + (to - from) * i as f64 / steps).0)
            .collect()
    }

    /// The top of the rails `s` metres along, straight on past the ends, and whether it is under
    /// something there.
    pub fn point(&self, s: f64) -> (DVec3, bool) {
        let last = self.0.len() - 2;
        let i = self.0[1..=last].partition_point(|p| p.along_m < s);
        let (a, b) = (&self.0[i], &self.0[i + 1]);
        let share = (s - a.along_m) / (b.along_m - a.along_m);
        let at = a.at + (b.at - a.at) * share;
        let height = a.height + (b.height - a.height) * share;
        (DVec3::new(at.x, height, at.y), b.hidden)
    }

    /// Whether any of it from `from` to `to` metres along is under something.
    pub fn is_covered(&self, from: f64, to: f64) -> bool {
        self.0
            .windows(2)
            .any(|w| w[1].hidden && w[0].along_m < to && w[1].along_m > from)
    }

    /// Each car of a train of `cars` with its front `nose_m` along, from the first, in the metres
    /// round `origin`.
    pub fn cars(
        &self,
        stock: Stock,
        cars: usize,
        nose_m: f64,
        origin: DVec3,
    ) -> impl Iterator<Item = Pose> + '_ {
        let long = stock.length_m();
        let end = self.length_m();
        (0..cars).map(move |i| {
            let s = nose_m - (i as f64 + 0.5) * long;
            let ((front, _), (back, _)) =
                (self.point(s + long * 0.33), self.point(s - long * 0.33));
            let dir = (front - back).as_vec3();
            let turned = i + 1 == cars;
            let turn = if turned { std::f32::consts::PI } else { 0.0 };
            let pitch = dir.y.atan2(dir.x.hypot(dir.z));
            Pose {
                at: ((front + back) / 2.0 - origin).as_vec3() + Vec3::Y * FLOOR_M as f32,
                yaw: (-dir.z).atan2(dir.x) + turn,
                // Its own front is at the other end.
                pitch: if turned { -pitch } else { pitch },
                turned,
                lit: 1.0,
                shown: !self.point(s).1 && (-MOUTH_M..end + MOUTH_M).contains(&s),
            }
        })
    }
}

/// The track at one end of a run from station to station, in the direction the train goes.
#[derive(Clone, Debug)]
pub struct TrackEnd {
    /// The top of its rails in the region.
    pub points: Vec<DVec3>,
    /// How far (m) along those the middle of the train is as it sets off, or comes to its place.
    pub middle_m: f64,
    /// So much (m) of it, on the tunnel's side, may be left out for a gentler bend.
    pub spare_m: f64,
    /// So much (m) of it, on the tunnel's side, is under something.
    pub covered_m: f64,
}

impl TrackEnd {
    /// Leaves out its first points until the way there from `a`, heading `ahead`, is long enough
    /// to bend in.
    fn cut(&mut self, a: DVec3, ahead: DVec3) {
        /// How far (m) that is.
        const BEND_M: f64 = 110.0;
        let mut gone = 0.0;
        let mut first = 0;
        while first + 2 < self.points.len() && (self.points[first] - a).dot(ahead) < BEND_M {
            let next = gone + self.points[first].distance(self.points[first + 1]);
            if next > self.spare_m {
                break;
            }
            (gone, first) = (next, first + 1);
        }
        self.points.drain(..first);
        self.middle_m -= gone;
        self.spare_m -= gone;
        self.covered_m = (self.covered_m - gone).max(0.0);
    }

    fn length_m(&self) -> f64 {
        self.points.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// As it is for a train that goes the other way.
    fn back(mut self) -> Self {
        self.middle_m = self.length_m() - self.middle_m;
        self.points.reverse();
        self
    }
}

/// The way from the end of one station's tracks to the beginning of another's, through a tunnel
/// that is nobody's but the rider's: where the real one runs is not in the table.
#[derive(Clone, Debug)]
pub struct Joined {
    pub way: OpenWay,
    /// How far (m) along the train's middle is at first, and at last.
    pub middles: [f64; 2],
    /// Between these (m) it is in the tunnel.
    pub tunnel: [f64; 2],
}

impl Joined {
    /// The tunnel sinks by `sag` metres on its way.
    pub fn new(from: TrackEnd, to: TrackEnd, sag: f64) -> Self {
        let (mut from, mut to) = (from, to);
        let last = from.points.len() - 1;
        let out = (from.points[last] - from.points[last - 1]).normalize_or_zero();
        let into = (to.points[1] - to.points[0]).normalize_or_zero();
        // Where it goes back there is a loop between them.
        if out.dot(into) >= -0.2 {
            to.cut(from.points[last], out);
            let mut back = from.back();
            back.cut(to.points[0], -into);
            from = back.back();
        }
        let n = from.points.len();
        let (a, b) = (from.points[n - 1], to.points[0]);
        let out = (a - from.points[n - 2]).normalize_or_zero();
        let into = (to.points[1] - b).normalize_or_zero();
        let mut nodes = vec![(a, out)];
        if out.dot(into) < -0.2 || out.dot(b - a) < 0.0 {
            nodes.extend(round_and_back(a, out, b));
        }
        nodes.push((b, into));
        let bend: Vec<DVec3> = nodes.windows(2).flat_map(|w| curve(w[0], w[1])).collect();
        let steps = bend.len() as f64;
        let bend = bend.into_iter().enumerate().map(|(i, p)| {
            let t = (i + 1) as f64 / steps;
            p - DVec3::Y * sag * (std::f64::consts::PI * t).sin().powi(2)
        });
        // The last of them is where the other tracks begin.
        let bend = bend.take(steps as usize - 1);
        let all: Vec<DVec3> = from
            .points
            .iter()
            .copied()
            .chain(bend)
            .chain(to.points.iter().copied())
            .collect();
        let mut way: Vec<Waypoint> = Vec::with_capacity(all.len());
        let mut tunnel = [0.0; 2];
        let mut along_m = 0.0;
        for (i, p) in all.iter().enumerate() {
            along_m += all[i.saturating_sub(1)].distance(*p);
            if i + 1 == n {
                tunnel[0] = along_m;
            }
            if i + to.points.len() == all.len() {
                tunnel[1] = along_m;
            }
            if way.last().is_none_or(|l| along_m > l.along_m + 0.01) {
                way.push(Waypoint {
                    along_m,
                    at: p.xz(),
                    height: p.y,
                    hidden: false,
                });
            }
        }
        Self {
            way: OpenWay(way),
            middles: [from.middle_m, tunnel[1] + to.middle_m],
            tunnel: [tunnel[0] - from.covered_m, tunnel[1] + to.covered_m],
        }
    }
}

/// The places on a loop that takes a train heading `out` from `a` back to `b`, each with the way
/// it goes there.
fn round_and_back(a: DVec3, out: DVec3, b: DVec3) -> [(DVec3, DVec3); 3] {
    /// The loop's half width (m), and how far off its middle is.
    const LOOP_M: f64 = 60.0;
    const OFF_M: f64 = 130.0;
    let ahead = DVec3::new(out.x, 0.0, out.z).normalize_or(DVec3::X);
    let aside = DVec3::new(-ahead.z, 0.0, ahead.x);
    // It ends on the side that `b` is on.
    let aside = if aside.dot(b - a) > 0.0 {
        -aside
    } else {
        aside
    };
    let middle = a + ahead * OFF_M;
    let lower = |p: DVec3, share: f64| p + DVec3::Y * (b.y - a.y) * share;
    [
        (lower(middle + aside * LOOP_M, 0.25), ahead),
        (lower(middle + ahead * LOOP_M, 0.5), -aside),
        (lower(middle - aside * LOOP_M, 0.75), -ahead),
    ]
}

/// Points along a smooth curve from after one place to the other, each with its direction.
fn curve((a, out): (DVec3, DVec3), (b, into): (DVec3, DVec3)) -> impl Iterator<Item = DVec3> {
    // So a quarter turn is all but round.
    let pull = a.distance(b) * 1.17;
    let steps = (pull / STEP_M).ceil() as usize;
    (1..=steps).map(move |i| {
        let t = i as f64 / steps as f64;
        let (t2, t3) = (t * t, t * t * t);
        a * (2.0 * t3 - 3.0 * t2 + 1.0)
            + out * pull * (t3 - 2.0 * t2 + t)
            + b * (3.0 * t2 - 2.0 * t3)
            + into * pull * (t3 - t2)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::{DVec2, Quat};

    fn way() -> OpenWay {
        let point = |along_m: f64, x, height, hidden| Waypoint {
            along_m,
            at: DVec2::new(x, 5.0),
            height,
            hidden,
        };
        // Up a ramp, along, and under a street.
        OpenWay::new(vec![
            point(0.0, 0.0, 0.0, false),
            point(200.0, 200.0, 8.0, false),
            point(400.0, 400.0, 8.0, false),
            point(500.0, 500.0, 8.0, true),
        ])
        .unwrap()
    }

    #[test]
    fn a_train_climbs_with_its_track() {
        let (way, stock) = (way(), Stock::R36);
        let long = stock.length_m() as f32;
        let cars: Vec<_> = way.cars(stock, 5, 150.0, DVec3::ZERO).collect();
        for pair in cars.windows(2) {
            assert!((pair[0].at.distance(pair[1].at) - long).abs() < 0.02);
        }
        for car in &cars {
            // A car's nose points up the ramp, and a last car's down it.
            let turn = Quat::from_rotation_y(car.yaw) * Quat::from_rotation_z(car.pitch);
            let ahead = turn * Vec3::X;
            let up = if car.turned { -1.0 } else { 1.0 };
            assert!((ahead.x * up - 1.0).abs() < 0.01, "{ahead}");
            assert!((ahead.y * up - 0.04).abs() < 0.001, "{ahead}");
        }
    }

    #[test]
    fn a_tunnel_joins_two_tracks_smoothly() {
        let east = |x: f64, y, z| TrackEnd {
            points: vec![DVec3::new(x, y, z), DVec3::new(x + 160.0, y, z)],
            middle_m: 80.0,
            spare_m: 0.0,
            covered_m: 0.0,
        };
        // On to the next station, and round and back to the one before.
        let back = TrackEnd {
            points: vec![
                DVec3::new(-300.0, -12.0, 4.0),
                DVec3::new(-460.0, -12.0, 4.0),
            ],
            middle_m: 80.0,
            spare_m: 0.0,
            covered_m: 0.0,
        };
        for (to, sag) in [(east(700.0, -20.0, 150.0), 0.0), (back, 9.0)] {
            let joined = Joined::new(east(0.0, -12.0, 0.0), to.clone(), sag);
            let [from_m, to_m] = joined.middles;
            let at = |s| joined.way.point(s).0;
            assert!(at(from_m).distance(DVec3::new(80.0, -12.0, 0.0)) < 0.01);
            assert!(at(to_m).distance((to.points[0] + to.points[1]) / 2.0) < 0.01);
            let [mouth, end] = joined.tunnel;
            assert!((mouth - 160.0).abs() < 0.01 && (to_m - end - 80.0).abs() < 0.01);
            let mut last = (at(from_m + 1.0) - at(from_m)).normalize();
            let mut s = from_m + 1.0;
            while s < to_m {
                let dir = (at(s + 5.0) - at(s)).normalize();
                assert!(dir.dot(last) > 0.96, "{s}: {dir} after {last}");
                last = dir;
                s += 5.0;
            }
        }
    }

    #[test]
    fn a_line_that_begins_beside_the_station_is_joined_farther_on() {
        let hall = TrackEnd {
            points: vec![DVec3::ZERO, DVec3::X * 160.0],
            middle_m: 80.0,
            spare_m: 0.0,
            covered_m: 0.0,
        };
        // It lies beside the hall's end, and comes up from under the street at 300 m.
        let line = TrackEnd {
            points: (0..=70)
                .map(|i| DVec3::new(100.0 + 8.0 * f64::from(i), 1.0, 5.0))
                .collect(),
            middle_m: 480.0,
            spare_m: 400.0,
            covered_m: 200.0,
        };
        let joined = Joined::new(hall.clone(), line.clone(), 0.0);
        let [from_m, to_m] = joined.middles;
        assert!((to_m - from_m - 500.0).abs() < 1.0);
        assert!(
            joined
                .way
                .point(to_m)
                .0
                .distance(DVec3::new(580.0, 1.0, 5.0))
                < 0.01
        );
        assert!((joined.tunnel[1] - 300.0).abs() < 1.0 && joined.tunnel[0] == 160.0);
        // And back the other way.
        let (line, hall) = (line.back(), hall.back());
        let joined = Joined::new(line, hall, 0.0);
        assert!((joined.middles[1] - joined.middles[0] - 500.0).abs() < 1.0);
        assert!(
            joined
                .way
                .point(joined.middles[1])
                .0
                .distance(DVec3::X * 80.0)
                < 0.01
        );
    }

    #[test]
    fn it_is_gone_in_the_dark() {
        let shown = |nose| {
            let way = way();
            let cars = way.cars(Stock::R36, 5, nose, DVec3::ZERO);
            cars.filter(|c| c.shown).count()
        };
        assert_eq!([shown(-60.0), shown(200.0)], [0, 5]);
        assert!((1..5).contains(&shown(450.0)));
        assert!(OpenWay::new(Vec::new()).is_none());
    }
}
