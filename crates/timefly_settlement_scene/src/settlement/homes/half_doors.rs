//! The half doors of a saloon: two leaves on spring hinges, which the fly pushes open as it goes
//! through and which swing back and forth behind it until they hang still.

use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_homes::saloon::{LEAF_M, LEAF_Y, Leaf};

use super::Stand;
use crate::application::flight::FlyEye;

/// How strongly the hinges pull a leaf back to its place (1/s², about 0.8 swings a second), and
/// how soon the swinging dies down (1/s).
const PULL: f32 = 26.0;
const DRAG: f32 = 1.1;
/// The farthest a leaf opens, either way (radians).
const WIDEST: f32 = 1.75;
/// The fly's half width with its wings, to a door (m).
const FLY_M: f32 = 0.14;
/// How fast a leaf may be flung (radians/s).
const FLUNG: f32 = 9.0;
/// How fast the wind of a fly passing just over or under a leaf sets it swinging (radians/s), and
/// within how far of the leaf (m).
const WIND: f32 = 1.6;
const WIND_M: f32 = 0.9;
/// The fly's way in a frame is followed in steps this long (m); past [`LEAP_M`] in one it was put
/// there, and did not fly.
const STEP_M: f32 = 0.03;
const LEAP_M: f32 = 12.0;
/// The leaf and the fly move by turns of at most this long (s).
const TURN_S: f32 = 1.0 / 60.0;
/// A leaf this near its place and this slow has come to rest (radians, radians/s).
const STILL: f32 = 0.002;

/// One leaf, about its hinge.
#[derive(Component, Clone, Debug)]
pub(super) struct HalfDoor {
    stand: Stand,
    hinge: Vec3,
    towards: f32,
    swing: Swing,
    /// Where the fly was, seen from the hinge ([`HalfDoor::seen`]).
    fly: Option<Vec3>,
}

/// How far a leaf is open, towards the street, and how fast it is opening.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Swing {
    angle: f32,
    speed: f32,
}

impl HalfDoor {
    pub(super) fn new(stand: Stand, leaf: &Leaf) -> Self {
        Self {
            stand,
            hinge: leaf.hinge,
            towards: leaf.towards,
            swing: Swing::default(),
            fly: None,
        }
    }

    /// `p` of the region seen from the hinge: along the shut leaf, up from its foot, and towards
    /// the street.
    fn seen(&self, p: DVec3) -> Vec3 {
        let own = self.stand.own(p) - self.hinge;
        Vec3::new(own.x * self.towards, own.y, own.z)
    }

    fn turn(&self) -> Quat {
        // Towards the street is a turn from x to z, which is the other way about y.
        Quat::from_rotation_y(-self.swing.angle * self.towards)
    }
}

impl Swing {
    /// Swings for `dt` (s) while the fly goes from one place to another. In a slow frame it does
    /// both by turns, or the leaf would swing through a fly that holds it open.
    fn step(&mut self, fly: Option<[Vec3; 2]>, dt: f32) {
        let Some([from, to]) = fly.filter(|[from, to]| from.distance(*to) <= LEAP_M) else {
            return self.free(dt);
        };
        let turns = (dt / TURN_S).ceil().clamp(1.0, 50.0);
        let mut last = from;
        for k in 1..=turns as u32 {
            let at = from.lerp(to, k as f32 / turns);
            self.free(dt / turns);
            self.pushed(last, at, dt / turns);
            last = at;
        }
    }

    /// Lets it swing for `dt` (s).
    fn free(&mut self, dt: f32) {
        // Short enough for the springs, however long the frame.
        let steps = (dt / 0.01).ceil().clamp(1.0, 50.0);
        let step = dt.min(0.5) / steps;
        for _ in 0..steps as u32 {
            self.speed -= (PULL * self.angle + DRAG * self.speed) * step;
            self.angle = (self.angle + self.speed * step).clamp(-WIDEST, WIDEST);
        }
        if self.angle.abs() < STILL && self.speed.abs() < STILL * 5.0 {
            *self = Self::default();
        }
    }

    /// The fly goes `from` here `to` there in `dt` (s), as [`HalfDoor::seen`]: it pushes the leaf
    /// before it.
    fn pushed(&mut self, from: Vec3, to: Vec3, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let steps = (from.distance(to) / STEP_M).ceil().max(1.0);
        let mut last = from;
        for k in 1..=steps as u32 {
            let at = from.lerp(to, k as f32 / steps);
            self.met(last, at, dt / steps);
            last = at;
        }
    }

    fn met(&mut self, last: Vec3, at: Vec3, dt: f32) {
        let reach = at.xz().length();
        if at.x <= 0.0 || !(0.02..LEAF_M[0] + FLY_M).contains(&reach) {
            return;
        }
        let way = |p: Vec3| p.z.atan2(p.x);
        let over = (at.y - (LEAF_Y[1] - LEAF_Y[0])).max(-at.y);
        // The side of the leaf that the fly was on.
        let side = if way(last) >= self.angle { 1.0 } else { -1.0 };
        if over > FLY_M {
            if over < WIND_M && (way(at) - self.angle) * side < 0.0 {
                self.speed = (self.speed - side * WIND).clamp(-FLUNG, FLUNG);
            }
            return;
        }
        let room = (FLY_M / reach).min(1.0).asin();
        let clear = way(at) - side * room;
        if (clear - self.angle) * side < 0.0 {
            let to = clear.clamp(-WIDEST, WIDEST);
            self.speed = ((to - self.angle) / dt.max(1e-4)).clamp(-FLUNG, FLUNG);
            self.angle = to;
        }
    }
}

/// Swings the doors of the open saloons.
pub(super) fn swing(
    time: Res<Time>,
    fly: FlyEye,
    mut doors: Query<(&mut HalfDoor, &mut Transform)>,
) {
    let (dt, fly) = (time.delta_secs(), fly.spot().map(|s| s.pos_m));
    for (mut door, mut at) in &mut doors {
        let now = fly.map(|p| door.seen(p));
        let last = std::mem::replace(&mut door.fly, now);
        let before = door.swing;
        door.swing.step(last.zip(now).map(|(a, b)| [a, b]), dt);
        if door.swing != before {
            at.rotation = door.turn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// The leaf's swing each frame as the fly goes through at `speed` (m/s), `y` over its foot,
    /// from the street in (`way` -1) or out (1), and the frames after.
    fn through(speed: f32, y: f32, way: f32) -> Vec<Swing> {
        let mut leaf = Swing::default();
        let mut at = Vec3::new(0.5, y, -way);
        (0..1_200)
            .map(|_| {
                let to = at + Vec3::Z * way * speed * DT;
                leaf.step(Some([at, to]), DT);
                at = to;
                leaf
            })
            .collect()
    }

    fn widest(swings: &[Swing], way: f32) -> f32 {
        swings.iter().map(|s| s.angle * way).fold(0.0, f32::max)
    }

    #[test]
    fn a_leaf_opens_before_the_fly_and_swings_back_past_its_place() {
        for way in [-1.0, 1.0] {
            for speed in [0.5, 3.0, 20.0, 150.0] {
                let all = through(speed, 0.5, way);
                assert!(widest(&all, way) > 0.5, "{speed}: {}", widest(&all, way));
                assert!(widest(&all, -way) > 0.2, "{speed} swings back");
                assert!(all.iter().all(|s| s.angle.abs() <= WIDEST));
                assert_eq!(all.last(), Some(&Swing::default()), "{speed} hangs still");
            }
        }
    }

    /// A slow fly never has the leaf across it.
    #[test]
    fn the_leaf_keeps_clear_of_the_fly() {
        let (mut leaf, mut at) = (Swing::default(), Vec3::new(0.5, 0.5, 0.6));
        for _ in 0..120 {
            let to = at - Vec3::Z * DT;
            leaf.step(Some([at, to]), DT);
            at = to;
            let along = Vec2::from_angle(leaf.angle);
            let off = at.xz().perp_dot(along).abs();
            if at.xz().dot(along) > 0.0 && at.xz().length() < LEAF_M[0] {
                assert!(off > FLY_M - 0.02, "{at} {leaf:?}");
            }
        }
    }

    #[test]
    fn a_fly_over_the_doors_only_stirs_them() {
        let all = through(4.0, 1.5, -1.0);
        assert!(
            (0.05..0.5).contains(&widest(&all, -1.0)),
            "{}",
            widest(&all, -1.0)
        );
        assert_eq!(widest(&through(4.0, 3.0, -1.0), -1.0), 0.0);
        let mut leaf = Swing::default();
        let leapt = [Vec3::new(0.5, 0.5, 90.0), Vec3::new(0.5, 0.5, -90.0)];
        leaf.step(Some(leapt), DT);
        assert_eq!(leaf, Swing::default(), "it was put there");
    }

    #[test]
    fn a_fly_in_the_doorway_holds_the_leaf_open_however_slow_the_frames() {
        for dt in [DT, 0.1, 0.25, 0.5] {
            let (street, within) = (Vec3::new(0.7, 0.6, 1.5), Vec3::new(0.7, 0.6, -0.3));
            let mut leaf = Swing::default();
            leaf.step(Some([street, within]), dt);
            // Flung wide at first, it falls back against the fly.
            for _ in 0..(6.0 / dt) as u32 {
                leaf.step(Some([within; 2]), dt);
                assert!(leaf.angle < -0.5, "{dt}: {leaf:?}");
            }
            assert!(leaf.angle > -0.75, "{dt}: {leaf:?}");
        }
    }

    #[test]
    fn both_leaves_open_the_same_way() {
        let stand = Stand {
            foot: DVec3::new(100.0, 40.0, -20.0),
            yaw: 0.7,
        };
        for towards in [1.0, -1.0] {
            let leaf = Leaf {
                hinge: Vec3::new(-0.8 * towards, 1.0, 6.3),
                towards,
                mesh: Cuboid::default().into(),
            };
            let mut door = HalfDoor::new(stand, &leaf);
            let free = stand.region(leaf.hinge + Vec3::X * towards * 0.8);
            assert!((door.seen(free) - Vec3::X * 0.8).length() < 1e-3);
            door.swing.angle = 0.5;
            let edge = door.turn() * (Vec3::X * towards);
            assert!(edge.z > 0.4 && edge.x * towards > 0.8, "{edge}");
        }
    }
}
