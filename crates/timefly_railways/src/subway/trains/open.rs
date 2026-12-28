//! Where the cars of a train on an elevated line are.

use bevy_math::{DVec3, Vec3};
use timefly_core::transport::subway::trains::{FLOOR_M, Stock};

use super::Pose;
use crate::elevated::Waypoint;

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

    fn length_m(&self) -> f64 {
        self.0[self.0.len() - 1].along_m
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
