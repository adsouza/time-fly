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
//! - **Looks** ([`mark_alpha`], [`mark_radius_m`]): a constant size on screen (an
//!   [`MARK_ANGULAR_RADIUS_DEG`] ring seen from the eye), faint ([`MARK_MAX_ALPHA`]) at every
//!   height above the treetops, fading out below them (gone at [`MARK_GONE_AGL_M`]), where the
//!   ground is close enough to judge by eye (owner's ruling, 2026-12-08).
//!
//! The chase camera now faces the descent path directly, so no separate camera pullback rig is
//! needed to keep the ring in frame.

use bevy_math::{DVec2, DVec3};

use super::speed::vertical_speed_multiple;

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
/// `fly_wish`), `speed` the 1× speed it was reckoned at, and `agl_m` the height above ground
/// (metres). A descending velocity is kept as it is; a level one keeps its horizontal part and
/// descends at [`ASSUMED_DESCENT`] scaled by [`vertical_speed_multiple`] at `agl_m`. `None`
/// while it climbs (no ring then), and when it would not descend (a speed that is zero or not
/// finite).
pub fn descent_direction(velocity: DVec3, speed: f64, agl_m: f64) -> Option<DVec3> {
    if !velocity.is_finite() || !speed.is_finite() || speed <= 0.0 || velocity.y > 0.0 {
        return None;
    }
    let y = if velocity.y < 0.0 {
        velocity.y
    } else {
        -ASSUMED_DESCENT * vertical_speed_multiple(agl_m) * speed
    };
    if velocity.x == 0.0 && velocity.z == 0.0 {
        return (y < 0.0).then_some(DVec3::NEG_Y);
    }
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
        let d = descent_direction(v, speed, 100.0).unwrap();
        assert!((d - DVec3::new(0.0, -0.5, -2.0).normalize()).length() < 1e-12);
        // Level flight at various heights: assumed descent follows vertical_speed_multiple(agl).
        for (agl, cruise) in [(0.0, 1.0), (100.0, 1.0), (10_000.0, 2.0), (200_000.0, 1.0)] {
            let v = DVec3::new(0.0, 0.0, -cruise * speed);
            let d = descent_direction(v, speed, agl).unwrap();
            let r = vertical_speed_multiple(agl);
            let want = DVec3::new(0.0, -ASSUMED_DESCENT * r, -cruise).normalize();
            assert!(
                (d - want).length() < 1e-12,
                "{agl} m, {cruise}x: {d} vs {want}"
            );
        }
        // Climbing: no ring.
        let up = DVec3::new(0.0, 0.25 * speed, -2.0 * speed);
        assert_eq!(descent_direction(up, speed, 100.0), None);
        // Hovering: straight down.
        assert_eq!(
            descent_direction(DVec3::ZERO, speed, 100.0),
            Some(DVec3::NEG_Y)
        );
        // No speed, or a bad one: nothing.
        assert_eq!(descent_direction(DVec3::ZERO, 0.0, 100.0), None);
        assert_eq!(descent_direction(DVec3::NAN, speed, 100.0), None);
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
