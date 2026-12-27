//! The descent that flies itself (owner's ask, 2026-12-24, after playing on a phone: "allow some
//! kind of 'automatic' descent (to around 50m off the ground) on touchscreen devices"): how fast
//! it goes at each height, and where it ends. It goes down through the clouds into a region as
//! any descent over the globe does.

use super::speed::{fly_speed, vertical_speed_multiple};

/// The descent ends at this height (m) above the ground or the water, or above a roof or a tree
/// under the fly.
pub const DESCENT_END_M: f32 = 50.0;
/// It counts as there within this (m).
const END_SLACK_M: f32 = 1.0;
/// It eases to its end: the height left falls to a third in this long (s)...
const EASE_S: f32 = 0.6;
/// ...plus this pace (m/s), so the last metres don't drag on.
const EASE_FLOOR_MPS: f32 = 3.0;
/// The multiple of the globe's speed it descends and climbs at there *(call)*: about 2 s from the
/// opening view to the clouds, long enough to see where it is going and to turn.
pub const GLOBE_CLIMB_MULTIPLE: f32 = 1.5;
/// The multiple of the nymph's speed it sinks and rises at under the water *(call)*.
pub const SWIM_CLIMB_MULTIPLE: f32 = 2.0;

/// Whether a descent has anywhere to go from `drop_m` above what is under the fly.
pub fn can_descend(drop_m: f32) -> bool {
    drop_m > DESCENT_END_M + END_SLACK_M
}

/// The climb multiple (negative) of [`fly_speed`] a region's descent asks for over a frame of
/// `dt_s`, from `drop_m` above the ground: as fast as [`vertical_speed_multiple`],
/// then easing to [`DESCENT_END_M`], which no frame passes. `None` once it is there.
pub fn descent_multiple(drop_m: f32, dt_s: f32) -> Option<f32> {
    if !can_descend(drop_m) {
        return None;
    }
    let left = drop_m - DESCENT_END_M;
    let speed = fly_speed(drop_m);
    let mut mps = (vertical_speed_multiple(f64::from(drop_m)) as f32 * speed)
        .min(left / EASE_S + EASE_FLOOR_MPS);
    if dt_s > 0.0 {
        mps = mps.min(left / dt_s);
    }
    Some(-mps / speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flies the descent from `from_m` over flat ground in frames of `dt_s`: the seconds it takes
    /// and the height it ends at.
    fn fly(from_m: f32, dt_s: f32) -> (f32, f32) {
        let (mut h, mut t) = (from_m, 0.0);
        while let Some(m) = descent_multiple(h, dt_s) {
            assert!((-4.0..0.0).contains(&m), "{h}: {m}");
            h += m * fly_speed(h) * dt_s;
            t += dt_s;
            assert!(t < 60.0, "still at {h}");
        }
        (t, h)
    }

    #[test]
    fn it_ends_near_fifty_metres_at_any_frame_rate() {
        for dt_s in [1.0 / 120.0, 1.0 / 60.0, 1.0 / 14.0, 0.1, 0.5] {
            for from in [60.0, 500.0, 8_000.0, 230_000.0] {
                let (_, h) = fly(from, dt_s);
                assert!((49.9..=51.0).contains(&h), "{from} m at {dt_s} s: {h}");
            }
        }
    }

    /// From where the clouds let go of the fly (230 km), on the phone's 14 frames a second.
    #[test]
    fn it_is_down_from_the_clouds_in_a_few_dozen_seconds() {
        let (t, _) = fly(230_000.0, 1.0 / 14.0);
        assert!((15.0..30.0).contains(&t), "{t} s");
    }

    #[test]
    fn it_slows_before_its_end() {
        let at = |h: f32| -descent_multiple(h, 1.0 / 60.0).unwrap() * fly_speed(h);
        assert!(at(55.0) < 0.3 * fly_speed(55.0), "{} m/s", at(55.0));
    }

    #[test]
    fn there_is_no_descent_at_its_end_or_below() {
        for h in [f32::NAN, -3.0, 0.0, 30.0, 50.0, 51.0] {
            assert_eq!(descent_multiple(h, 0.02), None, "{h}");
        }
        assert!(can_descend(60.0));
    }
}
