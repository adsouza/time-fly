//! Where people look: at a fly that comes near, as far as their necks turn.
use bevy_math::prelude::*;

/// How far a head is turned from straight ahead (radians): to the right, and up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gaze {
    pub right: f32,
    pub up: f32,
}

/// The furthest a neck turns to a side, and down and up (radians).
pub const MOST_RIGHT: f32 = 1.35;
pub const MOST_UP: [f32; 2] = [-0.6, 0.85];
/// Past this from straight ahead (radians) a fly is out of sight, and they look back again.
const BEHIND: f32 = 2.45;
/// Heads turn this fast at most (radians a second), and close this share of what is left in one.
const FASTEST: f32 = 4.5;
const EASE: f32 = 5.0;

/// Someone's own way of minding a fly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mind {
    /// How they hold their head when there is none.
    pub rest: Gaze,
    /// How near (m) it comes before they look; 0 for the few who don't care.
    pub notices_m: f32,
}

impl Mind {
    /// How the person of `seed` minds a fly, who rests as `rest`.
    pub fn new(seed: u64, rest: Gaze) -> Self {
        let roll = |salt| super::look::roll(seed, salt);
        let notices_m = if roll(71) < 0.1 {
            0.0
        } else {
            5.0 + 7.0 * roll(72)
        };
        Mind { rest, notices_m }
    }

    /// Where they look with a fly at `fly` from the foot of their neck (ahead `x`, up `y`, right
    /// `z`), if they `watched` it already: they follow it a little further than they'd notice it.
    pub fn wants(&self, fly: Vec3, watched: bool) -> Option<Gaze> {
        let reach = self.notices_m * if watched { 1.25 } else { 1.0 };
        // From the eyes.
        let to = fly - Vec3::Y * 0.2;
        let right = to.z.atan2(to.x);
        if to.length() > reach || right.abs() > BEHIND {
            return None;
        }
        let up = to.y.atan2(to.xz().length());
        Some(Gaze {
            right: right.clamp(-MOST_RIGHT, MOST_RIGHT),
            up: up.clamp(MOST_UP[0], MOST_UP[1]),
        })
    }
}

impl Gaze {
    /// The head's turn about the foot of its neck.
    pub fn turn(self) -> Quat {
        Quat::from_rotation_y(-self.right) * Quat::from_rotation_z(self.up)
    }

    /// `dt` seconds on, turning toward `to`.
    pub fn toward(self, to: Gaze, dt: f32) -> Gaze {
        let step = |from: f32, to: f32| {
            let most = FASTEST * dt;
            let left = to - from;
            from + (left * (1.0 - (-EASE * dt).exp())).clamp(-most, most)
        };
        Gaze {
            right: step(self.right, to.right),
            up: step(self.up, to.up),
        }
    }

    /// Whether it is as good as at `other`.
    pub fn near(self, other: Gaze) -> bool {
        (self.right - other.right).abs() + (self.up - other.up).abs() < 2e-3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keen() -> Mind {
        Mind {
            rest: Gaze::default(),
            notices_m: 8.0,
        }
    }

    #[test]
    fn a_head_points_at_a_fly_that_is_near_and_in_reach() {
        for at in [
            Vec3::new(3.0, 0.4, 0.0),
            Vec3::new(2.0, 1.5, 2.0),
            Vec3::new(1.0, 0.0, -3.0),
        ] {
            let gaze = keen().wants(at, false).unwrap();
            let looks = gaze.turn() * Vec3::X;
            let to = (at - Vec3::Y * 0.2).normalize();
            assert!(looks.dot(to) > 0.999, "{at}: {looks}");
        }
    }

    #[test]
    fn no_neck_is_wrung() {
        for k in 0..64 {
            let (s, c) = (k as f32 / 64.0 * std::f32::consts::TAU).sin_cos();
            for up in [-3.0, 0.2, 6.0] {
                let Some(gaze) = keen().wants(Vec3::new(3.0 * c, up, 3.0 * s), false) else {
                    continue;
                };
                assert!(gaze.right.abs() <= MOST_RIGHT);
                assert!((MOST_UP[0]..=MOST_UP[1]).contains(&gaze.up));
            }
        }
        assert_eq!(keen().wants(Vec3::new(-3.0, 0.5, 0.1), false), None);
    }

    #[test]
    fn a_far_fly_is_let_be_but_a_watched_one_is_followed_a_little_further() {
        let at = Vec3::new(9.0, 0.2, 0.0);
        assert_eq!(keen().wants(at, false), None);
        assert!(keen().wants(at, true).is_some());
        let careless = Mind {
            notices_m: 0.0,
            ..keen()
        };
        assert_eq!(careless.wants(Vec3::X, true), None);
    }

    #[test]
    fn most_people_notice_a_fly() {
        let minds = (0..400).map(|seed| Mind::new(seed, Gaze::default()));
        let keen = minds.filter(|m| m.notices_m > 0.0).count();
        assert!((320..400).contains(&keen), "{keen}");
    }

    #[test]
    fn a_head_turns_smoothly_and_gets_there() {
        let to = Gaze {
            right: 1.2,
            up: 0.4,
        };
        let mut gaze = Gaze::default();
        for _ in 0..120 {
            let next = gaze.toward(to, 1.0 / 60.0);
            assert!((next.right - gaze.right).abs() <= FASTEST / 60.0 + 1e-6);
            assert!(next.right >= gaze.right && next.right <= to.right);
            gaze = next;
        }
        assert!(gaze.near(to), "{gaze:?}");
        // However long a frame takes, it doesn't swing past.
        assert!(Gaze::default().toward(to, 3.0).right <= to.right);
    }
}
