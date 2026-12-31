//! How a bus gets by the people on bicycles at its kerb: it moves out to pass them where nothing
//! comes the other way, and else stays behind; and it waits for one who crosses before it.
use bevy_math::{DVec2, DVec3};

use super::track::kerb;
use super::{Bus, OnGround, Pose};
use crate::transport::bikes::Vehicle;

/// How far (m) out of its lane a bus moves to pass one, and at most for each metre it drives.
const PASS_M: f64 = 1.1;
const PASS_RATE: f64 = 0.15;
/// How far (m) ahead it sees one at its kerb, and one who crosses.
const SEEN_M: f64 = 26.0;
const CROSSING_M: f64 = 14.0;
/// How far (m) from the line it drives one is in its way, at the kerb and crossing.
const IN_WAY_M: [f64; 2] = [2.4, 1.6];
/// The gap (m) it leaves to one.
const GAP_M: f64 = 2.2;
/// It moves out only where nothing comes toward it so near (m).
const ONCOMING_M: f64 = 60.0;
/// After standing for so long (s) it drives on regardless of one who crosses, and of any.
const WAITS_S: [f64; 2] = [6.0, 20.0];

/// What the bicycles about a bus have it do.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Way {
    /// How far (m) it may drive.
    pub gap_m: f64,
    /// Whether it should be out of its lane.
    pub out: bool,
}

impl Bus {
    /// The place `m` metres along its track, moved out as far as it is.
    pub(super) fn on(&self, m: f64) -> DVec3 {
        let (at, way) = self.track.point_and_way(m);
        let out = kerb(way, self.track.side()) * -self.out_m;
        at + DVec3::new(out.x, 0.0, out.y)
    }

    /// It and how fast it goes, for those on bicycles.
    pub fn vehicle(&self) -> Vehicle {
        let Pose {
            at,
            ahead,
            length_m,
        } = self.pose();
        Vehicle {
            at: at.truncate_height(),
            ahead: ahead.truncate_height().normalize_or(DVec2::X),
            half: DVec2::new(length_m / 2.0, self.kind.half_width_m()),
            speed: self.speed,
        }
    }

    /// Where along its track (m) `at` is, how far off, and the way the track runs there: between
    /// its back and as far ahead as it sees.
    fn beside(&self, at: DVec2) -> (f64, f64, DVec2) {
        let back = self.front_m - self.build.length_m - 1.0;
        let steps = (self.build.length_m + 1.0 + SEEN_M) as u32;
        (0..=steps)
            .map(|k| {
                let m = back + f64::from(k);
                let (p, way) = self.track.point_and_way(m);
                (m, p.truncate_height().distance(at), way)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((back, f64::MAX, DVec2::X))
    }

    /// Whether any of `others` comes toward it.
    fn is_met(&self, others: &[Pose]) -> bool {
        let (front, way) = self.track.point_and_way(self.front_m);
        others.iter().any(|o| {
            let off = (o.at - front).truncate_height();
            o.ahead.truncate_height().dot(way) < -0.5
                && (-o.length_m..ONCOMING_M).contains(&off.dot(way))
                && off.perp_dot(way).abs() < 5.5
        })
    }

    /// What `riders` have it do among the `others` on the road.
    pub(super) fn among(&self, riders: &[Vehicle], others: &[Pose]) -> Way {
        let mut way = Way {
            gap_m: f64::MAX,
            out: false,
        };
        let front = self.track.point(self.front_m).truncate_height();
        let near = |r: &&Vehicle| r.at.distance(front) < SEEN_M + self.build.length_m;
        for rider in riders.iter().filter(near) {
            let (m, off, along) = self.beside(rider.at);
            let left = m - self.front_m;
            let with = rider.ahead.dot(along) > 0.3;
            if off > IN_WAY_M[usize::from(!with)] {
                continue;
            }
            let waits = self.idle < WAITS_S[usize::from(with)];
            if with {
                let passes = !self.is_met(others);
                way.out |= passes;
                if left > 0.0 && waits && !(passes && self.out_m > 0.8 * PASS_M) {
                    way.gap_m = way.gap_m.min((left - GAP_M).max(0.0));
                }
            } else if (0.0..CROSSING_M).contains(&left) && waits {
                way.gap_m = way.gap_m.min((left - GAP_M).max(0.0));
            }
        }
        way
    }

    /// Moves it out of its lane, or back, as it drives on for `driven` metres.
    pub(super) fn move_out(&mut self, out: bool, driven: f64) {
        let to = if out { PASS_M } else { 0.0 };
        let most = PASS_RATE * driven;
        self.out_m += (to - self.out_m).clamp(-most, most);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Unlit;
    use super::super::{Fleet, World};
    use crate::region::frame::RegionFrame;
    use crate::transport::bikes::{Heights, Lane, Lanes, Over, Riders};
    use crate::transport::buses::Network;
    use crate::transport::buses::cars::Car;
    use crate::transport::buses::carts::Cart;
    use crate::transport::buses::kinds::{Kind, Mix};
    use crate::transport::buses::laid::Way;
    use bevy_math::DVec2;

    struct Flat;

    impl Heights for Flat {
        fn height_m(&self, _: DVec2, _: DVec2, _: Over, _: Option<f64>) -> Option<f64> {
            Some(0.0)
        }
    }

    /// The streets of a few square blocks, and where people ride by their kerbs.
    fn blocks(half_m: f64) -> (Vec<Way>, Vec<Lane>) {
        const BLOCK_M: f64 = 110.0;
        let at = |i: i32, j: i32| DVec2::new(f64::from(i), f64::from(j)) * BLOCK_M;
        let mut streets = Vec::new();
        for i in -2..=2 {
            for j in -2..2 {
                streets.push([at(i, j), at(i, j + 1)]);
                streets.push([at(j, i), at(j + 1, i)]);
            }
        }
        let ways = streets.iter().map(|&ends| Way {
            ends,
            half_m: half_m as f32,
            one_way: false,
            painted: false,
        });
        let kerbs = streets.iter().flat_map(|&[a, b]| {
            let way = (b - a).normalize();
            let (from, to) = (a + way * half_m, b - way * half_m);
            let off = way.perp() * (half_m - 0.75);
            [[from + off, to + off], [to - off, from - off]].map(|ends| Lane {
                ends,
                over: Over::Road(0.0),
                busy: 2,
                street: true,
            })
        });
        (ways.collect(), kerbs.collect())
    }

    /// Lets `mix` and people on bicycles share the streets for some minutes. Gives how many
    /// metres each of the two got on in a second, the share of the time that a rider was in
    /// something, and how far out of its lane anything went.
    fn shared(half_m: f64, mix: Mix) -> ([f64; 2], f64, f64) {
        const DT: f64 = 0.05;
        let basis = RegionFrame::at(48.0, 11.0).basis();
        let (ways, kerbs) = blocks(half_m);
        let net = Network::laid(&ways, &basis, (DVec2::ZERO, 1e4), false);
        let world = World {
            net: &net,
            basis: &basis,
            roads: &Unlit,
        };
        let mut fleet = Fleet::new(5, mix, 8);
        let mut riders = Riders::new(9, 24);
        riders.follow(Lanes::joined(&kerbs, (DVec2::ZERO, 1e4)));
        let (mut driven, mut buses, mut ridden, mut bikes) = (0.0, 0.0, 0.0, 0.0);
        let (mut inside, mut out) = (0.0, 0.0_f64);
        for _ in 0..(240.0 / DT) as usize {
            fleet.riders = riders.riders.iter().map(|r| r.vehicle()).collect();
            fleet.step(DT, DVec2::ZERO, &world);
            riders.traffic = fleet.buses.iter().map(|b| b.vehicle()).collect();
            riders.step(DT, DVec2::ZERO, &Flat);
            for bus in &riders.traffic {
                driven += bus.speed;
                buses += 1.0;
            }
            for rider in &riders.riders {
                ridden += rider.speed;
                bikes += 1.0;
                let hit = riders
                    .traffic
                    .iter()
                    .any(|v| v.holds(rider.vehicle().at, 0.1));
                inside += f64::from(u8::from(hit));
            }
            out = fleet.buses.iter().map(|b| b.out_m).fold(out, f64::max);
        }
        assert!(buses > 1e4 && bikes > 1e4, "{buses} {bikes}");
        ([driven / buses, ridden / bikes], inside / bikes, out)
    }

    #[test]
    fn buses_cars_and_carts_share_the_streets_with_bicycles() {
        const BUSES: Mix = &[(Kind::Rt, 0.5), (Kind::Car(Car::CheckerA4), 0.5)];
        const CARTS: Mix = &[(Kind::Cart(Cart::Hansom), 1.0)];
        for (half_m, mix, least) in [(5.0, BUSES, 2.5), (3.2, BUSES, 1.8), (5.0, CARTS, 1.0)] {
            let ([driven, ridden], inside, out) = shared(half_m, mix);
            let what = format!("{half_m} {mix:?}: {driven} {ridden} {inside} {out}");
            assert!(driven > least && ridden > 2.5, "{what}");
            assert!(inside < 0.004, "{what}");
            assert!(out > 1.0, "{what}");
        }
    }
}
