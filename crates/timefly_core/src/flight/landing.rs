//! The landing mark (owner's request, 2026-12-08): where on the ground the region fly would come
//! down if it descended from where it is now, for a faint ring the region view draws there
//! (pure logic; the shell's `terrain::landing_mark` draws it).
//!
//! - **The path is a straight line.** The fly's horizontal and vertical speeds are both
//!   multiples of the same `fly_speed(agl)` (the cruise and climb throttles,
//!   `crate::flight::speed`), so as the height (and with it the speed) changes the direction of
//!   motion does not: a descent from here follows a ray, whatever the ground below does. The
//!   ring marks where that ray meets the drawn surface ([`landing_spot`]).
//! - **Which descent.** While the climb throttle descends, the ray is the fly's own motion, so
//!   the ring marks where the fly is going to touch down. While it is level (say, cruising), it
//!   marks where a descent at [`ASSUMED_DESCENT`] would land, keeping the current cruise
//!   ([`descent_direction`]). With no cruise that is straight down. While it climbs there is no
//!   ring (owner's ruling, 2026-12-08).
//! - **Making room for it** ([`landing_rig`], owner's requests, 2026-12-08): while the spot
//!   would sit low in the view (under the HUD's caption and controls), the chase eye drops
//!   lower relative to the fly (down to [`LANDING_FLY_HIGH_DEG`] of the fly above the view's
//!   centre), then pulls further back (up to [`MAX_LANDING_PULL`] times the chase distance),
//!   just far enough to bring the spot [`LANDING_VIEW_LOW_DEG`] below the view's centre. The
//!   player's view pitch is never touched, so tilting the view up is never fought: a lower,
//!   farther eye shows the ground under the fly at a shallower angle.
//! - **Looks** ([`mark_alpha`], [`mark_radius_m`]): a constant size on screen (an
//!   [`MARK_ANGULAR_RADIUS_DEG`] ring seen from the eye), faint ([`MARK_MAX_ALPHA`]) at every
//!   height above the treetops, fading out below them (gone at [`MARK_GONE_AGL_M`]), where the
//!   ground is close enough to judge by eye (owner's ruling, 2026-12-08).

use bevy_math::{DVec2, DVec3};

/// The descent (a multiple of the fly speed, as the climb throttle counts it) the mark assumes
/// while the fly is not descending *(call)*: 1×, the climb's own top speed and four presses of
/// the descent key.
pub const ASSUMED_DESCENT: f64 = 1.0;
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
/// The lowest the spot may sit in the view (degrees below its centre) before the chase camera
/// makes room for it ([`landing_rig`]) *(call)*: with the region's 60° view, about a fifth of
/// the way up from the bottom edge, above the HUD's era caption and controls.
pub const LANDING_VIEW_LOW_DEG: f64 = 16.0;
/// The eye drops no lower than puts the fly this far above the view's centre (degrees)
/// *(call)*: a third of the way up from the centre to the top edge.
pub const LANDING_FLY_HIGH_DEG: f64 = 10.0;
/// The lowest the eye goes (degrees above the fly's horizon): outdoors it stays a little above
/// the fly (owner, 2026-12-23), so with the view tilted far up the spot may sit lower than
/// [`LANDING_VIEW_LOW_DEG`], still inside the view.
pub const LANDING_MIN_ELEVATION_DEG: f64 = super::chase::CHASE_LOWEST_ELEVATION_DEG;
/// The farthest the eye pulls back, as a multiple of the chase distance *(call)*: 3 heights
/// behind the fly high up, enough to frame the ground straight under it looking at the horizon.
pub const MAX_LANDING_PULL: f64 = 6.0;
/// The search's elevation step (degrees).
const ELEVATION_STEP_DEG: f64 = 0.25;
/// Halvings of the pull's search.
const PULL_HALVINGS: usize = 24;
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

/// The direction a descent from here takes, in region-local axes (`+y` up), as speed
/// multiples: `velocity` is the fly's wished velocity this frame (any m/s scale: the step's
/// `fly_wish`), and `speed` the 1× speed it was reckoned at. A descending velocity is kept as
/// it is; a level one keeps its horizontal part and descends at [`ASSUMED_DESCENT`]. `None`
/// while it climbs (no ring then), and when it would not descend (a speed that is zero or not
/// finite).
pub fn descent_direction(velocity: DVec3, speed: f64) -> Option<DVec3> {
    if !velocity.is_finite() || !speed.is_finite() || speed <= 0.0 || velocity.y > 0.0 {
        return None;
    }
    let y = if velocity.y < 0.0 {
        velocity.y
    } else {
        -ASSUMED_DESCENT * speed
    };
    let dir = DVec3::new(velocity.x, y, velocity.z).try_normalize()?;
    (dir.y < 0.0).then_some(dir)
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

/// Where the chase eye sits to make room for the landing spot: its elevation above the fly's
/// horizon (degrees) and its distance from the fly as a multiple of the chase distance.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LandingRig {
    pub elevation_deg: f64,
    pub pull: f64,
}

/// The chase rig ([`LandingRig`]) that brings `spot` no lower than [`LANDING_VIEW_LOW_DEG`]
/// below the view's centre, with the view's look left at `look_deg` below the horizontal. The
/// chase eye normally sits `chase_m` behind the fly at `fly` along its heading `forward`
/// (horizontal, `+y` up) at `elevation_deg` above its horizon
/// ([`crate::flight::chase::chase_pose_at`]'s rig, before any smoothing or lift). If the spot is
/// already high enough that rig is kept (pull 1). Otherwise the eye first drops, in
/// [`ELEVATION_STEP_DEG`] steps, to the first elevation that brings the spot up, no lower than
/// puts the fly [`LANDING_FLY_HIGH_DEG`] above the view's centre (nor than
/// [`LANDING_MIN_ELEVATION_DEG`], still above the fly); if that is not enough it pulls back along that elevation to
/// the least pull that is, up to [`MAX_LANDING_PULL`]. A spot behind the eye counts as far
/// below the view.
pub fn landing_rig(
    fly: DVec3,
    spot: DVec3,
    forward: DVec3,
    chase_m: f64,
    elevation_deg: f64,
    look_deg: f64,
) -> LandingRig {
    let kept = LandingRig {
        elevation_deg,
        pull: 1.0,
    };
    let fwd = DVec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    if fwd == DVec3::ZERO || !fly.is_finite() || !spot.is_finite() || !chase_m.is_finite() {
        return kept;
    }
    // The spot's angle below the view's centre with the eye at `e` degrees and `pull` times
    // the chase distance.
    let below = |e: f64, pull: f64| {
        let r = e.to_radians();
        let d = chase_m * pull;
        let eye = fly - fwd * (d * r.cos()) + DVec3::Y * (d * r.sin());
        let to = spot - eye;
        (-to.y).atan2(to.dot(fwd)).to_degrees() - look_deg
    };
    let fits = |e: f64, pull: f64| below(e, pull) <= LANDING_VIEW_LOW_DEG;
    if fits(elevation_deg, 1.0) {
        return kept;
    }
    let lowest = (look_deg - LANDING_FLY_HIGH_DEG)
        .max(LANDING_MIN_ELEVATION_DEG)
        .min(elevation_deg);
    let steps = ((elevation_deg - lowest) / ELEVATION_STEP_DEG).ceil() as usize;
    let dropped = (1..=steps)
        .map(|i| (elevation_deg - i as f64 * ELEVATION_STEP_DEG).max(lowest))
        .find(|&e| fits(e, 1.0));
    if let Some(e) = dropped {
        return LandingRig {
            elevation_deg: e,
            pull: 1.0,
        };
    }
    if !fits(lowest, MAX_LANDING_PULL) {
        return LandingRig {
            elevation_deg: lowest,
            pull: MAX_LANDING_PULL,
        };
    }
    let (mut near, mut far) = (1.0, MAX_LANDING_PULL);
    for _ in 0..PULL_HALVINGS {
        let mid = 0.5 * (near + far);
        if fits(lowest, mid) {
            far = mid;
        } else {
            near = mid;
        }
    }
    LandingRig {
        elevation_deg: lowest,
        pull: far,
    }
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
    use crate::flight::speed::fly_speed;

    const REACH: f64 = 150_000.0;

    fn flat(h: f64) -> impl Fn(f64, f64) -> f64 {
        move |_, _| h
    }

    #[test]
    fn a_descent_keeps_its_own_slope_a_level_flight_assumes_one_and_a_climb_has_none() {
        // Cruising north (−z) at 2× and descending at 0.5×: the descent's own direction.
        let speed = 100.0;
        let v = DVec3::new(0.0, -0.5 * speed, -2.0 * speed);
        let d = descent_direction(v, speed).unwrap();
        assert!((d - DVec3::new(0.0, -0.5, -2.0).normalize()).length() < 1e-12);
        // Level at 2×: the assumed descent's.
        let v = DVec3::new(0.0, 0.0, -2.0 * speed);
        let d = descent_direction(v, speed).unwrap();
        let want = DVec3::new(0.0, -ASSUMED_DESCENT, -2.0).normalize();
        assert!((d - want).length() < 1e-12);
        // Climbing: no ring.
        let up = DVec3::new(0.0, 0.25 * speed, -2.0 * speed);
        assert_eq!(descent_direction(up, speed), None);
        // Hovering: straight down.
        assert_eq!(descent_direction(DVec3::ZERO, speed), Some(DVec3::NEG_Y));
        // No speed, or a bad one: nothing.
        assert_eq!(descent_direction(DVec3::ZERO, 0.0), None);
        assert_eq!(descent_direction(DVec3::NAN, speed), None);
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

    /// The spot's and the fly's angles below the view's centre for `rig` (chase distance `d`,
    /// looking `look` down, heading north).
    fn seen(fly: DVec3, spot: DVec3, d: f64, rig: LandingRig, look: f64) -> (f64, f64) {
        let r = rig.elevation_deg.to_radians();
        let dd = d * rig.pull;
        let eye = fly + DVec3::new(0.0, dd * r.sin(), dd * r.cos());
        let angle = |p: DVec3| {
            let to = p - eye;
            (-to.y).atan2(-to.z).to_degrees() - look
        };
        (angle(spot), angle(fly))
    }

    #[test]
    fn the_eye_drops_then_pulls_back_just_enough_and_never_moves_the_look() {
        let fly = DVec3::new(0.0, 3_000.0, 0.0);
        let north = DVec3::NEG_Z;
        let (d, e, look) = (1_500.0, 20.0, 15.0);
        let kept = LandingRig {
            elevation_deg: e,
            pull: 1.0,
        };
        // Far ahead (fast cruise): already high in the view, nothing moves.
        let far = DVec3::new(0.0, 0.0, -12_000.0);
        assert_eq!(landing_rig(fly, far, north, d, e, look), kept);
        // One height ahead (1x cruise): the eye drops a little and then pulls back a little.
        let ahead = DVec3::new(0.0, 0.0, -3_000.0);
        let rig = landing_rig(fly, ahead, north, d, e, look);
        assert_eq!(rig.elevation_deg, look - LANDING_FLY_HIGH_DEG, "{rig:?}");
        assert!(rig.pull > 1.0 && rig.pull < 2.0, "{rig:?}");
        let (spot, fly_at) = seen(fly, ahead, d, rig, look);
        assert!((spot - LANDING_VIEW_LOW_DEG).abs() < 1e-3, "{spot}");
        assert!(fly_at >= -LANDING_FLY_HIGH_DEG - 1e-9, "{fly_at}");
        // 1.35 heights ahead: dropping alone is enough.
        let two = DVec3::new(0.0, 0.0, -4_050.0);
        let rig = landing_rig(fly, two, north, d, e, look);
        assert_eq!(rig.pull, 1.0, "{rig:?}");
        assert!(rig.elevation_deg < e && rig.elevation_deg > look - LANDING_FLY_HIGH_DEG);
        assert!(seen(fly, two, d, rig, look).0 <= LANDING_VIEW_LOW_DEG);
        // Straight down (hovering), at the start look: a low eye well back frames both, within
        // the cap.
        let under = DVec3::new(0.0, 0.0, 0.0);
        let rig = landing_rig(fly, under, north, d, e, look);
        assert!(rig.pull > 2.0 && rig.pull < MAX_LANDING_PULL, "{rig:?}");
        let (spot, fly_at) = seen(fly, under, d, rig, look);
        assert!((spot - LANDING_VIEW_LOW_DEG).abs() < 1e-3, "{spot}");
        assert!((fly_at + LANDING_FLY_HIGH_DEG).abs() < 1e-9, "{fly_at}");
        // Looking at the horizon and past it the eye stays above the fly: the spot sits lower,
        // still inside the region's 60° view, and the fly near the centre.
        for look in [0.0, -5.0] {
            let rig = landing_rig(fly, under, north, d, e, look);
            assert_eq!(rig.elevation_deg, LANDING_MIN_ELEVATION_DEG, "{look}");
            assert_eq!(rig.pull, MAX_LANDING_PULL, "{look}");
            let (spot, fly_at) = seen(fly, under, d, rig, look);
            assert!(spot < 29.0, "{look}: {spot}");
            assert!(
                fly_at.abs() <= LANDING_FLY_HIGH_DEG + 1e-9,
                "{look}: {fly_at}"
            );
        }
        // Already looking down far enough: nothing moves.
        assert_eq!(landing_rig(fly, ahead, north, d, e, 40.0), kept);
        // Behind the eye (cruising backward): as far as it goes.
        let behind = DVec3::new(0.0, 0.0, 8_000.0);
        let rig = landing_rig(fly, behind, north, d, e, look);
        assert_eq!(rig.pull, MAX_LANDING_PULL);
        // No heading: nothing moves.
        assert_eq!(landing_rig(fly, under, DVec3::Y, d, e, look), kept);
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

    /// The rig reads only where things lie from the fly, so moving both together changes nothing.
    #[test]
    fn the_landing_rig_is_the_same_wherever_the_fly_is() {
        let (d, e, look) = (1_500.0, 20.0, 15.0);
        let spot = DVec3::new(0.0, 0.0, -3_000.0);
        let fly = DVec3::new(0.0, 3_000.0, 0.0);
        let near = landing_rig(fly, spot, DVec3::NEG_Z, d, e, look);
        let turned = |p: DVec3| DVec3::new(-p.z, p.y, p.x) + DVec3::new(4_000.0, 500.0, -9_000.0);
        let far = landing_rig(turned(fly), turned(spot), DVec3::X, d, e, look);
        assert!((near.elevation_deg - far.elevation_deg).abs() < 1e-9);
        assert!((near.pull - far.pull).abs() < 1e-6, "{near:?} {far:?}");
    }
}
