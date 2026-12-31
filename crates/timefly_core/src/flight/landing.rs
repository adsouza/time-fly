//! The landing mark (owner's request, 2026-12-08): where on the ground the region fly would come
//! down if it descended from where it is now, for a faint ring the region view draws there
//! (pure logic; the shell's `terrain::landing_mark` draws it).
//!
//! - **The path is a straight line.** The fly's horizontal and vertical speeds are both
//!   multiples of the same `fly_speed(agl)` (the cruise and climb throttles,
//!   `crate::flight::speed`), so as the height (and with it the speed) changes the direction of
//!   motion does not: a descent from here follows a ray, whatever the ground below does. The
//!   ring marks where that ray meets the drawn surface ([`landing_spot`]).
//! - **Which descent.** While descending, the ray is the fly's own motion, so the ring marks
//!   where the fly is going to touch down. While hovering stationary it points straight down
//!   under the fly. While cruising horizontally at constant altitude or climbing there is no ring
//!   ([`descent_direction`]).
//! - **Looks** ([`mark_alpha`], [`mark_radius_m`]): a constant size on screen (an
//!   [`MARK_ANGULAR_RADIUS_DEG`] ring seen from the eye), faint ([`MARK_MAX_ALPHA`]) at every
//!   height above the treetops, fading out below them (gone at [`MARK_GONE_AGL_M`]), where the
//!   ground is close enough to judge by eye (owner's ruling, 2026-12-08).
//! - **Room for the ring** ([`landing_rig`]; owner, 2026-12-31): the chase camera's angle goes
//!   with the height alone, so the ring can lie off the screen: under a view looking ahead, or up
//!   the path past the top of one looking straight down. Then the fly moves up or down the screen,
//!   away from the ring; if that is not enough, the eye pulls back; and if the ring lies too far
//!   ahead for that, the view tilts forward. Each only as far as the ring still needs.

use bevy_math::{DVec2, DVec3};

/// The ring's radius as an angle seen from the eye (degrees) *(call)*: the same size on screen
/// at any height.
pub const MARK_ANGULAR_RADIUS_DEG: f64 = 1.5;
/// The ring's opacity at full strength *(call)*: a slight mark, not a target.
pub const MARK_MAX_ALPHA: f32 = 0.45;
/// At and above this height above the surface (m) the ring is at full strength *(call)*: about
/// the top of a tall broadleaf or conifer canopy...
pub const MARK_FULL_AGL_M: f64 = 30.0;
/// ...and at and below this height it is gone, smooth between: below the treetops it fades
/// (owner's ruling, 2026-12-08).
pub const MARK_GONE_AGL_M: f64 = 5.0;
/// The lowest the ring may sit in the view (degrees below its centre) before the camera makes room
/// for it *(call)*: with the region's 60° view, just above the place names over the controls.
pub const RING_LOWEST_DEG: f64 = 13.5;
/// The highest the ring may sit in the view (degrees above its centre) *(call)*: about a seventh
/// of the way down from the top edge.
pub const RING_HIGHEST_DEG: f64 = 22.0;
/// The farthest up or down the screen the fly moves to make room for the ring (degrees off the
/// view's centre) *(call)*.
pub const RING_FLY_OFF_DEG: f64 = 12.0;
/// The farthest the eye pulls back for the ring, in chase distances *(call)*: enough to look
/// ahead at the ground straight under the fly.
pub const RING_MAX_PULL: f64 = 6.0;
/// The farthest it pulls back for a ring ahead before the view tilts forward instead *(call)*.
pub const RING_PULL_BEFORE_TILT: f64 = 3.0;
/// The view tilts forward for the ring no further than this (degrees below the horizontal)
/// *(call)*.
pub const RING_LEAST_LOOK_DEG: f64 = 20.0;
/// The steps (degrees) in which [`landing_rig`] looks for the fly's place and the tilt.
const RIG_STEP_DEG: f64 = 0.25;
/// Halvings of [`landing_rig`]'s search for the pull.
const RIG_PULL_HALVINGS: usize = 24;
/// The march along the ray steps this share of the height still to drop under the ray
/// ([`landing_spot`]), so it slows as it nears the ground. Ground rising more steeply than
/// about `1 / MARCH_SHARE` (2.5 in 1, 68°) across a step could slip between two samples.
const MARCH_SHARE: f64 = 0.4;
/// The march's shortest step (m, along the ray).
const MIN_MARCH_STEP_M: f64 = 1.0;
/// The most surface samples the march takes before giving up.
const MAX_MARCH_SAMPLES: usize = 768;
/// Halvings of the last step once the ray is under the surface.
const REFINE_STEPS: usize = 20;

/// The direction a descent from here takes, in region-local axes (`+y` up): `velocity` is the
/// fly's wished velocity this frame (the step's `fly_wish`). A descending velocity
/// (`velocity.y < 0`) is normalised as-is; a stationary hover (`velocity == DVec3::ZERO`) looks
/// straight down (`DVec3::NEG_Y`). Cruising horizontally at constant altitude (`velocity.y == 0`
/// with non-zero horizontal motion), climbing (`velocity.y > 0`), or non-finite velocities return
/// `None` (no ring).
pub fn descent_direction(velocity: DVec3) -> Option<DVec3> {
    if !velocity.is_finite() || velocity.y > 0.0 {
        return None;
    }
    if velocity.y < 0.0 {
        if velocity.x == 0.0 && velocity.z == 0.0 {
            return Some(DVec3::NEG_Y);
        }
        let dir = velocity.try_normalize()?;
        return (dir.y < 0.0).then_some(dir);
    }
    (velocity.x == 0.0 && velocity.z == 0.0).then_some(DVec3::NEG_Y)
}

/// Where the ray from `from` along `dir` (descending) first meets `surface_m(x, z)` (the drawn
/// surface's height), within `reach_m` of the region's centre on either axis. It marches down
/// the ray in steps of [`MARCH_SHARE`] of the height left to drop (at least
/// [`MIN_MARCH_STEP_M`]), then halves the last step to the crossing. `None` when the ray leaves
/// the reach first, when it does not descend, or after [`MAX_MARCH_SAMPLES`] samples. A start
/// already at or under the surface lands where it is.
pub fn landing_spot(
    from: DVec3,
    dir: DVec3,
    surface_m: impl Fn(f64, f64) -> f64,
    reach_m: f64,
) -> Option<DVec3> {
    let dir = dir.try_normalize()?;
    if dir.y >= 0.0 || !from.is_finite() {
        return None;
    }
    let inside = |q: DVec3| q.x.abs() <= reach_m && q.z.abs() <= reach_m;
    if !inside(from) {
        return None;
    }
    let gap = |q: DVec3| q.y - surface_m(q.x, q.z);
    let mut left = gap(from);
    if !left.is_finite() {
        return None;
    }
    if left <= 0.0 {
        return Some(DVec3::new(from.x, from.y - left, from.z));
    }
    let mut t = 0.0;
    for _ in 0..MAX_MARCH_SAMPLES {
        let next = t + (left * MARCH_SHARE).max(MIN_MARCH_STEP_M);
        let q = from + dir * next;
        if !inside(q) {
            return None;
        }
        let g = gap(q);
        if !g.is_finite() {
            return None;
        }
        if g <= 0.0 {
            // The crossing is between `t` (above) and `next` (under).
            let (mut above, mut under) = (t, next);
            for _ in 0..REFINE_STEPS {
                let mid = 0.5 * (above + under);
                if gap(from + dir * mid) > 0.0 {
                    above = mid;
                } else {
                    under = mid;
                }
            }
            let p = from + dir * under;
            return Some(DVec3::new(p.x, surface_m(p.x, p.z), p.z));
        }
        t = next;
        left = g;
    }
    None
}

/// Where the chase eye sits and looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandingRig {
    /// The eye's elevation above the fly's horizon (degrees).
    pub elevation_deg: f64,
    /// How far below the horizontal the view looks (degrees).
    pub look_deg: f64,
    /// The eye's distance from the fly, in chase distances.
    pub pull: f64,
}

/// The fly and its landing spot, as the chase camera frames them.
#[derive(Clone, Copy, Debug)]
pub struct LandingView {
    pub fly: DVec3,
    pub spot: DVec3,
    /// The fly's heading (`+y` up; its level part counts).
    pub forward: DVec3,
    /// The chase distance (m).
    pub chase_m: f64,
    /// The farthest to the side the ring may sit, as the tangent of its angle off the view's
    /// middle.
    pub side_tan: f64,
    /// Whether the view may tilt forward (not while the player holds a tilt of their own).
    pub may_tilt: bool,
}

impl LandingView {
    /// How far below the view's centre (degrees) `rig` shows the spot, and how far to the side (a
    /// tangent, infinite behind the eye). `None` without a heading or with anything not finite.
    fn seen(&self, rig: LandingRig) -> Option<(f64, f64)> {
        let fwd = self.forward.with_y(0.0).try_normalize()?;
        let (up, over) = rig.elevation_deg.to_radians().sin_cos();
        let to = self.spot - self.fly + (fwd * over - DVec3::Y * up) * (self.chase_m * rig.pull);
        let level = to.dot(fwd);
        let below = (-to.y).atan2(level).to_degrees() - rig.look_deg;
        let depth = level.hypot(to.y) * below.to_radians().cos();
        let side = if depth > 0.0 {
            to.dot(fwd.cross(DVec3::Y)).abs() / depth
        } else {
            f64::INFINITY
        };
        (below.is_finite() && !side.is_nan()).then_some((below, side))
    }
}

/// `own`, the chase's own rig, changed as little as keeps `view`'s landing spot on the screen,
/// between [`RING_HIGHEST_DEG`] above the view's centre and [`RING_LOWEST_DEG`] below it:
///
/// 1. the fly moves away from the ring, up or down the screen by up to [`RING_FLY_OFF_DEG`] (the
///    eye goes round it, looking the same way);
/// 2. the eye pulls back, up to [`RING_MAX_PULL`], or to [`RING_PULL_BEFORE_TILT`] for a ring too
///    high in a view that may tilt;
/// 3. that view then tilts forward, down to [`RING_LEAST_LOOK_DEG`], the fly keeping its place.
///
/// A ring too far to the side is only pulled back from. What still does not fit after all of it is
/// left off the screen.
pub fn landing_rig(view: &LandingView, own: LandingRig) -> LandingRig {
    let Some((below, _)) = view.seen(own) else {
        return own;
    };
    let high = below < -RING_HIGHEST_DEG;
    let fits = |rig: LandingRig| {
        view.seen(rig).is_some_and(|(below, _)| {
            if high {
                below >= -RING_HIGHEST_DEG
            } else {
                below <= RING_LOWEST_DEG
            }
        })
    };
    let steps = |to_deg: f64| {
        (0..=(to_deg / RIG_STEP_DEG).ceil().max(0.0) as usize)
            .map(move |i| (i as f64 * RIG_STEP_DEG).min(to_deg))
    };
    // The first of `rigs` that fits, or the last.
    let first = |rigs: &mut dyn Iterator<Item = LandingRig>| {
        let mut last = own;
        for rig in rigs {
            last = rig;
            if fits(rig) {
                break;
            }
        }
        last
    };
    let off = own.elevation_deg - own.look_deg;
    let rig = if high {
        first(&mut steps(RING_FLY_OFF_DEG - off).map(|by| LandingRig {
            elevation_deg: own.elevation_deg + by,
            ..own
        }))
    } else {
        // Never further under the fly than for a level view.
        let most = RING_FLY_OFF_DEG + off.min(own.elevation_deg);
        first(&mut steps(most).map(|by| LandingRig {
            elevation_deg: own.elevation_deg - by,
            ..own
        }))
    };
    let tilts = high && view.may_tilt;
    let most = if tilts {
        RING_PULL_BEFORE_TILT
    } else {
        RING_MAX_PULL
    };
    let mut rig = pulled_until(rig, most, fits);
    if tilts {
        rig = first(
            &mut steps(rig.look_deg - RING_LEAST_LOOK_DEG).map(|by| LandingRig {
                elevation_deg: rig.elevation_deg - by,
                look_deg: rig.look_deg - by,
                ..rig
            }),
        );
    }
    pulled_until(rig, RING_MAX_PULL, |rig| {
        view.seen(rig)
            .is_some_and(|(_, side)| side <= view.side_tan)
    })
}

/// `rig` pulled back until it `fits`, or by `most` if it does not by then.
fn pulled_until(rig: LandingRig, most: f64, fits: impl Fn(LandingRig) -> bool) -> LandingRig {
    let at = |pull: f64| LandingRig { pull, ..rig };
    if fits(rig) {
        return rig;
    }
    if !fits(at(most)) {
        return at(most);
    }
    let (mut near, mut far) = (rig.pull, most);
    for _ in 0..RIG_PULL_HALVINGS {
        let mid = 0.5 * (near + far);
        if fits(at(mid)) {
            far = mid;
        } else {
            near = mid;
        }
    }
    at(far)
}

/// The ring's opacity with the fly `agl_m` above the surface: [`MARK_MAX_ALPHA`] at and above
/// [`MARK_FULL_AGL_M`], nothing at and below [`MARK_GONE_AGL_M`], a smoothstep between.
pub fn mark_alpha(agl_m: f64) -> f32 {
    if !agl_m.is_finite() {
        return 0.0;
    }
    let x = ((agl_m - MARK_GONE_AGL_M) / (MARK_FULL_AGL_M - MARK_GONE_AGL_M)).clamp(0.0, 1.0);
    (x * x * (3.0 - 2.0 * x)) as f32 * MARK_MAX_ALPHA
}

/// The ring's radius (m) seen from `view_distance_m` away: [`MARK_ANGULAR_RADIUS_DEG`] of the
/// view.
pub fn mark_radius_m(view_distance_m: f64) -> f64 {
    view_distance_m.max(0.0) * MARK_ANGULAR_RADIUS_DEG.to_radians().tan()
}

/// `points` points of a ring of `radius_m` around `centre` (region-local), each set on
/// `surface_m` and lifted `lift_m` above it, so the ring lies on the ground's relief.
pub fn draped_ring(
    centre: DVec3,
    radius_m: f64,
    lift_m: f64,
    points: usize,
    surface_m: impl Fn(f64, f64) -> f64,
) -> Vec<DVec3> {
    (0..points)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / points as f64;
            let at = DVec2::new(centre.x, centre.z) + DVec2::from_angle(a) * radius_m;
            DVec3::new(at.x, surface_m(at.x, at.y) + lift_m, at.y)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::chase::{chase_distance_m, height_look_pitch_deg};
    use crate::flight::speed::{fly_speed, vertical_speed_multiple};

    const REACH: f64 = 150_000.0;
    const WIDE: f64 = 0.8;

    /// The chase's own rig at `agl_m`, and the view of a fly there coming down as fast as the
    /// controls take it while it flies `cruise` times its speed ahead and `aside` to the right.
    fn coming_down(agl_m: f64, cruise: f64, aside: f64) -> (LandingRig, LandingView) {
        let look_deg = height_look_pitch_deg(agl_m);
        let own = LandingRig {
            elevation_deg: look_deg,
            look_deg,
            pull: 1.0,
        };
        let reach = agl_m / vertical_speed_multiple(agl_m);
        let view = LandingView {
            fly: DVec3::Y * agl_m,
            spot: DVec3::new(aside, 0.0, -cruise) * reach,
            forward: DVec3::NEG_Z,
            chase_m: chase_distance_m(agl_m),
            side_tan: WIDE,
            may_tilt: true,
        };
        (own, view)
    }

    /// Heights from 15 m to 20 km, 0.05% apart.
    fn heights() -> impl Iterator<Item = f64> {
        (0..)
            .map(|i| 15.0 * 1.000_5_f64.powi(i))
            .take_while(|h| *h < 20_000.0)
    }

    #[test]
    fn the_camera_keeps_the_ring_on_the_screen_at_every_height_and_speed() {
        for cruise in [0.0, 1.0, 2.0, 4.0] {
            let mut last: Option<LandingRig> = None;
            for agl in heights() {
                let (own, view) = coming_down(agl, cruise, 0.0);
                let rig = landing_rig(&view, own);
                let what = format!("{agl:.0} m, cruise {cruise}: {rig:?}");
                let (below, side) = view.seen(rig).unwrap();
                assert!(
                    (-RING_HIGHEST_DEG - 1e-6..=RING_LOWEST_DEG + 1e-6).contains(&below),
                    "{what}: ring {below}° below the centre"
                );
                assert!(side < 1e-9, "{what}");
                let off = (rig.elevation_deg - rig.look_deg).abs();
                assert!(off <= RING_FLY_OFF_DEG + 1e-9, "{what}: fly {off}° off");
                assert!((1.0..=RING_MAX_PULL).contains(&rig.pull), "{what}");
                assert!(rig.look_deg <= own.look_deg, "{what}");
                // Coming down, nothing jumps (over 5 cm in 100 m).
                if let Some(last) = last {
                    assert!(
                        (rig.elevation_deg - last.elevation_deg).abs() < 1.5,
                        "{what}"
                    );
                    assert!((rig.look_deg - last.look_deg).abs() < 1.0, "{what}");
                    assert!((rig.pull - last.pull).abs() < 0.05, "{what} from {last:?}");
                }
                last = Some(rig);
            }
        }
    }

    #[test]
    fn a_ring_on_the_screen_moves_nothing_and_one_off_it_no_more_than_needed() {
        // Straight down from overhead, and nearly so: the ring is on the screen as it is.
        for cruise in [0.0, 0.1] {
            let (own, view) = coming_down(1_000.0, cruise, 0.0);
            assert_eq!(landing_rig(&view, own), own, "{cruise}");
        }
        // Looking ahead, straight down: the fly goes up the screen, then the eye pulls back.
        let (own, view) = coming_down(60.0, 0.0, 0.0);
        let rig = landing_rig(&view, own);
        assert_eq!((rig.look_deg, rig.elevation_deg), (0.0, -RING_FLY_OFF_DEG));
        assert!(rig.pull > 4.0 && rig.pull < 5.0, "{rig:?}");
        assert!((view.seen(rig).unwrap().0 - RING_LOWEST_DEG).abs() < 1e-3);
        // From overhead a ring a little up the path: the fly goes down the screen, and that will do.
        let (own, view) = coming_down(1_000.0, 0.25, 0.0);
        let rig = landing_rig(&view, own);
        assert_eq!((rig.look_deg, rig.pull), (90.0, 1.0));
        assert!(rig.elevation_deg > 90.0, "{rig:?}");
        // Further up the path the eye pulls back too, and then the view tilts.
        let (own, view) = coming_down(6_000.0, 1.0, 0.0);
        let rig = landing_rig(&view, own);
        assert_eq!((rig.look_deg, rig.elevation_deg), (90.0, 102.0));
        assert!(rig.pull > 2.0 && rig.pull < 3.0, "{rig:?}");
        let (own, view) = coming_down(800.0, 1.0, 0.0);
        let rig = landing_rig(&view, own);
        assert_eq!(rig.pull, RING_PULL_BEFORE_TILT);
        assert!((50.0..70.0).contains(&rig.look_deg), "{rig:?}");
        // A tilt of the player's own is kept: the eye only pulls back.
        let held = LandingView {
            may_tilt: false,
            ..view
        };
        let rig = landing_rig(&held, own);
        assert_eq!((rig.look_deg, rig.pull), (90.0, RING_MAX_PULL));
    }

    #[test]
    fn a_ring_far_to_the_side_pulls_the_eye_back() {
        let (own, view) = coming_down(1_000.0, 0.0, 0.5);
        let rig = landing_rig(&view, own);
        assert!(rig.pull > 1.0 && rig.pull < RING_MAX_PULL, "{rig:?}");
        assert!(view.seen(rig).unwrap().1 <= WIDE);
        assert_eq!((rig.look_deg, rig.elevation_deg), (90.0, 90.0));
    }

    #[test]
    fn a_view_that_cannot_be_reckoned_keeps_its_rig() {
        let (own, view) = coming_down(500.0, 1.0, 0.0);
        for bad in [
            LandingView {
                forward: DVec3::Y,
                ..view
            },
            LandingView {
                spot: DVec3::NAN,
                ..view
            },
        ] {
            assert_eq!(landing_rig(&bad, own), own);
        }
    }

    fn flat(h: f64) -> impl Fn(f64, f64) -> f64 {
        move |_, _| h
    }

    #[test]
    fn a_descent_keeps_its_own_slope_while_level_cruise_and_climb_have_none() {
        // Cruising north (−z) at 2× and descending at 0.5×: the descent's own direction.
        let speed = 100.0;
        let v = DVec3::new(0.0, -0.5 * speed, -2.0 * speed);
        let d = descent_direction(v).unwrap();
        assert!((d - DVec3::new(0.0, -0.5, -2.0).normalize()).length() < 1e-12);
        // Pure vertical descent: straight down.
        assert_eq!(
            descent_direction(DVec3::new(0.0, -speed, 0.0)),
            Some(DVec3::NEG_Y)
        );
        // Cruising horizontally at constant altitude (forward, back, or strafe): no ring.
        for level in [
            DVec3::new(0.0, 0.0, -speed),
            DVec3::new(0.0, 0.0, speed),
            DVec3::new(speed, 0.0, 0.0),
            DVec3::new(speed, 0.0, -2.0 * speed),
        ] {
            assert_eq!(descent_direction(level), None, "{level}");
        }
        // Climbing: no ring.
        let up = DVec3::new(0.0, 0.25 * speed, -2.0 * speed);
        assert_eq!(descent_direction(up), None);
        // Hovering stationary: straight down.
        assert_eq!(descent_direction(DVec3::ZERO), Some(DVec3::NEG_Y));
        // Non-finite velocity: nothing.
        assert_eq!(descent_direction(DVec3::NAN), None);
    }

    #[test]
    fn over_flat_ground_the_spot_is_the_height_times_cruise_over_descent_ahead() {
        let surface = flat(100.0);
        for (agl, cruise, descent) in [
            (8_000.0, 4.0, 1.0),
            (8_000.0, 1.0, 4.0),
            (500.0, 2.0, 0.25),
            (40.0, 0.5, 1.0),
        ] {
            let from = DVec3::new(1_000.0, 100.0 + agl, -2_000.0);
            let dir = DVec3::new(0.0, -descent, -cruise);
            let spot = landing_spot(from, dir, &surface, REACH).unwrap();
            let ahead = agl * cruise / descent;
            assert!((spot.y - 100.0).abs() < 1e-9, "{spot}");
            assert!((spot.x - 1_000.0).abs() < 1e-6, "{spot}");
            assert!(
                (spot.z - (-2_000.0 - ahead)).abs() < 1e-3 * ahead.max(1.0),
                "{agl},{cruise},{descent}: {spot} vs {ahead} m ahead"
            );
        }
        // Straight down lands under the fly.
        let from = DVec3::new(5.0, 3_000.0, 7.0);
        let spot = landing_spot(from, DVec3::NEG_Y, &surface, REACH).unwrap();
        assert!(
            (spot - DVec3::new(5.0, 100.0, 7.0)).length() < 1e-6,
            "{spot}"
        );
    }

    #[test]
    fn the_path_follows_the_fly_steps_own_direction_as_its_speed_changes() {
        // Integrate the fly's motion (both speeds multiples of `fly_speed(agl)`) down to the
        // ground over hills, and compare with the ray's spot.
        let surface = |x: f64, z: f64| 400.0 + 300.0 * (x / 3_000.0).sin() * (z / 5_000.0).cos();
        let (cruise, climb) = (3.0, -0.75);
        let heading = DVec2::new(0.6, -0.8);
        let mut p = DVec3::new(0.0, 6_000.0, 0.0);
        let dt = 0.01;
        while p.y - surface(p.x, p.z) > 0.0 {
            let agl = (p.y - surface(p.x, p.z)) as f32;
            let s = f64::from(fly_speed(agl));
            let v = DVec3::new(heading.x * cruise, climb, heading.y * cruise) * s;
            p += v * dt;
        }
        let dir = DVec3::new(heading.x * cruise, climb, heading.y * cruise);
        let spot = landing_spot(DVec3::new(0.0, 6_000.0, 0.0), dir, surface, REACH).unwrap();
        let off = DVec2::new(spot.x - p.x, spot.z - p.z).length();
        assert!(off < 5.0, "{spot} vs flown {p}: {off} m");
    }

    #[test]
    fn the_first_hill_in_the_way_is_where_it_lands() {
        // A ridge 1.5 km tall 3.5 km ahead, its flanks rising 2 in 1, stops a shallow descent
        // from 2 km before the plain does (8 km ahead).
        let ridge = |z: f64| (1_500.0 - 2.0 * (z + 3_500.0).abs()).max(0.0);
        let surface = |_x: f64, z: f64| ridge(z);
        let from = DVec3::new(0.0, 2_000.0, 0.0);
        let spot = landing_spot(from, DVec3::new(0.0, -1.0, -4.0), surface, REACH).unwrap();
        assert!((-3_500.0..=-2_750.0).contains(&spot.z), "{spot}");
        assert!(
            spot.y > 500.0 && (spot.y - ridge(spot.z)).abs() < 1e-9,
            "{spot}"
        );
    }

    #[test]
    fn a_ray_that_leaves_the_field_or_never_descends_lands_nowhere() {
        let surface = flat(0.0);
        let from = DVec3::new(0.0, 8_000.0, -140_000.0);
        // 32 km ahead: past the edge.
        assert_eq!(
            landing_spot(from, DVec3::new(0.0, -1.0, -4.0), &surface, REACH),
            None
        );
        assert_eq!(
            landing_spot(from, DVec3::new(0.0, 0.0, -1.0), &surface, REACH),
            None
        );
        assert_eq!(landing_spot(from, DVec3::Y, &surface, REACH), None);
        assert_eq!(landing_spot(from, DVec3::ZERO, &surface, REACH), None);
        let outside = DVec3::new(0.0, 8_000.0, -160_000.0);
        assert_eq!(landing_spot(outside, DVec3::NEG_Y, &surface, REACH), None);
        // A start under the surface lands where it is.
        let under = DVec3::new(10.0, -2.0, 20.0);
        assert_eq!(
            landing_spot(under, DVec3::NEG_Y, &surface, REACH),
            Some(DVec3::new(10.0, 0.0, 20.0))
        );
    }

    #[test]
    fn the_shallowest_descent_still_finds_the_ground_within_its_samples() {
        // 0.25× down at 4× forward from the cloud base: the flattest ray the throttles make.
        let from = DVec3::new(0.0, 12_000.0, 0.0);
        let spot = landing_spot(from, DVec3::new(0.0, -0.25, -4.0), flat(0.0), 1.0e6).unwrap();
        assert!((spot.z + 192_000.0).abs() < 1.0, "{spot}");
    }

    #[test]
    fn the_mark_fades_out_near_the_ground_and_keeps_its_size_on_screen() {
        assert_eq!(mark_alpha(10_000.0), MARK_MAX_ALPHA);
        assert_eq!(mark_alpha(MARK_FULL_AGL_M), MARK_MAX_ALPHA);
        assert_eq!(mark_alpha(MARK_GONE_AGL_M), 0.0);
        assert_eq!(mark_alpha(1.0), 0.0);
        assert_eq!(mark_alpha(f64::NAN), 0.0);
        let mid = mark_alpha(0.5 * (MARK_GONE_AGL_M + MARK_FULL_AGL_M));
        assert!((mid - 0.5 * MARK_MAX_ALPHA).abs() < 1e-6);
        let mut last = 0.0;
        for h in (0..400).map(f64::from) {
            let a = mark_alpha(h);
            assert!(a >= last, "{h}");
            last = a;
        }
        let r = mark_radius_m(10_000.0);
        assert!((r / 10_000.0 - MARK_ANGULAR_RADIUS_DEG.to_radians().tan()).abs() < 1e-12);
        assert_eq!(mark_radius_m(-1.0), 0.0);
    }

    #[test]
    fn the_ring_lies_on_the_relief_around_its_centre() {
        let surface = |x: f64, z: f64| 0.01 * x + 0.02 * z;
        let centre = DVec3::new(100.0, 3.0, 50.0);
        let ring = draped_ring(centre, 20.0, 0.5, 32, surface);
        assert_eq!(ring.len(), 32);
        for p in &ring {
            let r = DVec2::new(p.x - centre.x, p.z - centre.z).length();
            assert!((r - 20.0).abs() < 1e-9);
            assert!((p.y - surface(p.x, p.z) - 0.5).abs() < 1e-12);
        }
    }
}
