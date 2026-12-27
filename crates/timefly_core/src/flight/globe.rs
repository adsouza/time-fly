//! Flight over the whole sphere: a pure f64 step on the unit sphere in the render frame.

use bevy_math::DVec3;

use super::altitudes::{
    DIVE_ALTITUDE_KM, GLOBE_MAX_ALTITUDE_KM, GLOBE_MAX_TURN_DEG_PER_S, GLOBE_START_ALTITUDE_KM,
};
use super::speed::cap_vertical_speed_while_cruising;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::globe::EARTH_RADIUS_KM;

/// Speed in altitudes per second, as in the regions (`SPEED_PER_M_AGL`).
pub const SPEED_PER_ALTITUDE: f64 = 0.8;
/// The flight floor at the terrain handoff.
pub const GLOBE_MIN_ALTITUDE_KM: f64 = DIVE_ALTITUDE_KM;

/// The fly over the globe. `dir` is a unit position and `heading` a unit tangent at it, both in
/// the render frame.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct GlobeFlight {
    pub dir: DVec3,
    pub heading: DVec3,
    pub altitude_km: f64,
}

impl GlobeFlight {
    /// At a latitude and longitude in degrees, at the start altitude, heading north.
    pub fn start(lat_deg: f64, lon_deg: f64) -> Self {
        let dir = geo_to_render(latlon_to_geo(lat_deg, lon_deg)).0.normalize();
        // North is +Y projected onto the tangent plane; at a pole fall back to longitude 0.
        let mut north = DVec3::Y - dir * dir.y;
        if north.length() < 1e-9 {
            north = DVec3::Z - dir * dir.z;
        }
        GlobeFlight {
            dir,
            heading: north.normalize(),
            altitude_km: GLOBE_START_ALTITUDE_KM,
        }
    }

    /// Position from the planet's centre, in kilometres.
    pub fn position_km(&self) -> DVec3 {
        self.dir * (EARTH_RADIUS_KM + self.altitude_km)
    }

    /// Local up: the unit direction away from the centre.
    pub fn up(&self) -> DVec3 {
        self.dir
    }
}

/// One frame of input. `forward`, `strafe` and `climb` are multiples of [`globe_speed_km_s`]'s
/// plain (1x) speed: the horizontal speed is the larger of `|forward|` and `|strafe|` along the
/// normalised direction, and the vertical speed is `climb`, independent of it. `turn_rad`
/// already includes drag and is positive to the left, as `yaw` is in the regions.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct GlobeInput {
    pub forward: f64,
    pub strafe: f64,
    pub turn_rad: f64,
    pub climb: f64,
    /// Discrete scroll wheel climb burst (separate from continuous `climb` so wheel ticks are
    /// never capped by cruising speed).
    pub scroll_climb: f64,
    pub dt_s: f64,
}

/// Rotates `v` about the unit `axis` by `angle` (Rodrigues).
fn rotate(v: DVec3, axis: DVec3, angle: f64) -> DVec3 {
    let (s, c) = angle.sin_cos();
    v * c + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - c))
}

/// The globe's flight speed (km/s) at `altitude_km` at `multiple` times the plain speed:
/// [`SPEED_PER_ALTITUDE`] × the altitude × `multiple`, with the ground track's angular speed
/// capped at `GLOBE_MAX_TURN_DEG_PER_S`.
pub fn globe_speed_km_s(altitude_km: f64, multiple: f64) -> f64 {
    let speed = SPEED_PER_ALTITUDE * altitude_km * multiple;
    speed.min(GLOBE_MAX_TURN_DEG_PER_S.to_radians() * (EARTH_RADIUS_KM + altitude_km))
}

/// The largest cruise multiple the ground track's angular cap lets through at `altitude_km`:
/// the cap over the plain speed. Above it a higher multiple flies no faster.
pub fn globe_max_cruise_multiple(altitude_km: f64) -> f64 {
    GLOBE_MAX_TURN_DEG_PER_S.to_radians() * (EARTH_RADIUS_KM + altitude_km)
        / (SPEED_PER_ALTITUDE * altitude_km)
}

/// The globe's vertical speed (km/s) at `altitude_km` for `forward`, `strafe`, and `climb`
/// multiples. Pure vertical motion stays uncapped; while cruising (`forward != 0.0`), vertical
/// speed is capped at half the horizontal cruise speed.
pub fn globe_climb_km_s(altitude_km: f64, forward: f64, strafe: f64, climb: f64) -> f64 {
    let raw = climb * globe_speed_km_s(altitude_km, 1.0);
    if forward != 0.0 {
        let cruise = globe_speed_km_s(altitude_km, forward.abs().max(strafe.abs()));
        cap_vertical_speed_while_cruising(raw, cruise, forward.abs())
    } else {
        raw
    }
}

/// Advances the fly one frame: turn about up, then travel along the great circle toward the
/// input direction, carrying the heading with it and re-orthonormalising it.
pub fn globe_fly_step(state: GlobeFlight, input: GlobeInput) -> GlobeFlight {
    let dir = state.dir.normalize();
    let up = dir;
    let turned = rotate(state.heading, up, input.turn_rad);
    let heading = (turned - up * up.dot(turned)).normalize();
    let right = heading.cross(up);

    let radius = EARTH_RADIUS_KM + state.altitude_km;

    // The ground speed is the larger of the two horizontal multiples, along their direction.
    let wish = heading * input.forward + right * input.strafe;
    let multiple = input.forward.abs().max(input.strafe.abs());
    let speed = globe_speed_km_s(state.altitude_km, multiple);
    let mut out = GlobeFlight {
        dir,
        heading,
        altitude_km: state.altitude_km,
    };
    let amount = wish.length();
    if amount > 1e-12 && input.dt_s > 0.0 {
        let along = wish / amount;
        let angle = speed * input.dt_s / radius;
        let axis = dir.cross(along).normalize();
        let new_dir = rotate(dir, axis, angle).normalize();
        let carried = rotate(heading, axis, angle);
        let new_heading = carried - new_dir * new_dir.dot(carried);
        out.dir = new_dir;
        out.heading = new_heading.normalize();
    }
    let scroll_climb = if input.scroll_climb.is_finite() {
        input.scroll_climb
    } else {
        0.0
    };
    let climb_speed = globe_climb_km_s(state.altitude_km, input.forward, input.strafe, input.climb)
        + scroll_climb * globe_speed_km_s(state.altitude_km, 1.0);
    out.altitude_km = (state.altitude_km + climb_speed * input.dt_s)
        .clamp(GLOBE_MIN_ALTITUDE_KM, GLOBE_MAX_ALTITUDE_KM);
    out
}

/// Where a fly holding these speed multiples (`forward`, `strafe`, `climb`, as in
/// [`GlobeInput`]; no turn) reaches [`DIVE_ALTITUDE_KM`], and in how many seconds, or `None`
/// unless it descends and gets there within `within_s`.
/// Steps [`globe_fly_step`] itself, so the speeds, the ground track's cap and the floor are the
/// flight's own. Both speeds scale with the altitude, so the ground covered is the horizontal
/// over the vertical multiple times the height still to lose, whatever the frame rate.
pub fn predicted_dive_point(
    state: GlobeFlight,
    forward: f64,
    strafe: f64,
    climb: f64,
    within_s: f64,
) -> Option<(DVec3, f64)> {
    const DT_S: f64 = 1.0 / 120.0;
    if climb.is_nan() || climb >= 0.0 || !forward.is_finite() || !strafe.is_finite() {
        return None;
    }
    let mut s = state;
    let mut t_s = 0.0;
    while t_s <= within_s {
        let above = s.altitude_km - DIVE_ALTITUDE_KM;
        if above <= 0.0 {
            return Some((s.dir, t_s));
        }
        // The last step stops at the dive altitude rather than flying a whole step past it.
        let sink_km_s = -globe_climb_km_s(s.altitude_km, forward, strafe, climb);
        let dt_s = DT_S.min(above / sink_km_s);
        let input = GlobeInput {
            forward,
            strafe,
            turn_rad: 0.0,
            climb,
            scroll_climb: 0.0,
            dt_s,
        };
        s = globe_fly_step(s, input);
        if dt_s < DT_S {
            s.altitude_km = DIVE_ALTITUDE_KM;
        }
        t_s += dt_s;
    }
    None
}

/// The region `yaw` of a heading at `dir`: 0 faces north, positive turns west.
pub fn heading_to_region_yaw(dir: DVec3, heading: DVec3, north: DVec3, east: DVec3) -> f32 {
    let h = heading - dir * dir.dot(heading);
    (-h.dot(east)).atan2(h.dot(north)) as f32
}

/// The tangent heading for a region `yaw`; the inverse of [`heading_to_region_yaw`].
pub fn region_yaw_to_heading(yaw: f32, north: DVec3, east: DVec3) -> DVec3 {
    let yaw = f64::from(yaw);
    (north * yaw.cos() - east * yaw.sin()).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
    use crate::region::frame::RegionFrame;
    use proptest::prelude::*;

    const DT: f64 = 1.0 / 60.0;

    fn lat(s: &GlobeFlight) -> f64 {
        geo_to_latlon(render_to_geo(RenderDir(s.dir))).0
    }

    fn fwd(dt_s: f64, multiple: f64) -> GlobeInput {
        GlobeInput {
            forward: multiple,
            strafe: 0.0,
            turn_rad: 0.0,
            climb: 0.0,
            scroll_climb: 0.0,
            dt_s,
        }
    }

    #[test]
    fn the_predicted_dive_point_is_where_the_flight_reaches_the_dive() {
        let mut s = GlobeFlight::start(45.0, 7.0);
        s.altitude_km = 800.0;
        // Straight down: right below.
        let (below, t) = predicted_dive_point(s, 0.0, 0.0, -1.0, 4.0).unwrap();
        assert!(below.dot(s.dir) > 1.0 - 1e-12);
        // The altitude falls by 0.8 of itself a second: ln(800 / dive) / 0.8 s.
        let want_s = (800.0f64 / DIVE_ALTITUDE_KM).ln() / SPEED_PER_ALTITUDE;
        assert!((t - want_s).abs() < 0.02, "{t} s vs {want_s}");
        // No descent, no dive.
        assert_eq!(predicted_dive_point(s, 1.0, 0.0, 0.0, 4.0), None);
        assert_eq!(predicted_dive_point(s, 1.0, 0.0, 0.5, 4.0), None);
        // Forward at 2x while descending at -1x (uncapped since 1 <= 0.5 * 2): the ground track
        // is twice the height to lose seen from the centre.
        let (ahead, _) = predicted_dive_point(s, 2.0, 0.0, -1.0, 4.0).unwrap();
        let angle = ahead.dot(s.dir).clamp(-1.0, 1.0).acos();
        let want = 2.0 * ((EARTH_RADIUS_KM + 800.0) / (EARTH_RADIUS_KM + DIVE_ALTITUDE_KM)).ln();
        assert!((angle - want).abs() < 0.01 * want, "{angle} vs {want}");
        assert!((ahead - s.dir).dot(s.heading) > 0.0, "along the heading");
        // A frame-by-frame flight with the same input lands where it predicts, within the one
        // frame it flies past the dive altitude before the floor holds it.
        let mut f = s;
        let input = GlobeInput {
            forward: 2.0,
            strafe: 0.0,
            turn_rad: 0.0,
            climb: -0.5,
            scroll_climb: 0.0,
            dt_s: 1.0 / 60.0,
        };
        while f.altitude_km > DIVE_ALTITUDE_KM {
            f = globe_fly_step(f, input);
        }
        let (p, _) = predicted_dive_point(s, 2.0, 0.0, -0.5, 4.0).unwrap();
        let km = p.dot(f.dir).clamp(-1.0, 1.0).acos() * EARTH_RADIUS_KM;
        let frame_km = SPEED_PER_ALTITUDE * DIVE_ALTITUDE_KM * 2.0 / 60.0;
        assert!(km < frame_km, "{km} km off");
        // A descent too slow to get there in time has no dive point: the last of a scroll's coast
        // at cruise would reach the dive half the world away.
        assert_eq!(predicted_dive_point(s, 1.0, 0.0, -0.005, 4.0), None);
        assert_eq!(predicted_dive_point(s, 0.0, 0.0, -1.0, want_s - 0.1), None);
    }

    #[test]
    fn crosses_the_pole_without_a_flip() {
        let mut s = GlobeFlight::start(89.0, 10.0);
        let mut max_lat = lat(&s);
        let mut prev = s.heading;
        for _ in 0..200 {
            s = globe_fly_step(s, fwd(DT, 1.0));
            assert!(s.heading.dot(prev) > 0.99, "heading flipped");
            assert!((s.dir.length() - 1.0).abs() < 1e-9);
            assert!(s.heading.dot(s.dir).abs() < 1e-9);
            prev = s.heading;
            max_lat = max_lat.max(lat(&s));
        }
        // Sampling every ~0.43 degrees, the peak is within half a step of the pole.
        assert!(max_lat > 89.5, "never reached the pole: {max_lat}");
        assert!(lat(&s) < max_lat - 1.0, "did not descend after the pole");
    }

    #[test]
    fn forward_moves_along_the_heading_and_keeps_altitude() {
        let s0 = GlobeFlight::start(10.0, 20.0);
        let s1 = globe_fly_step(s0, fwd(DT, 1.0));
        let step = s1.dir - s0.dir;
        assert!(step.length() > 0.0);
        assert!(step.normalize().dot(s0.heading) > 0.999);
        assert_eq!(s1.altitude_km, s0.altitude_km);
        assert!(lat(&s1) > lat(&s0), "north heading gains latitude");
    }

    #[test]
    fn the_ground_track_turns_at_most_thirty_degrees_a_second() {
        let mut s = GlobeFlight::start(0.0, 0.0);
        s.altitude_km = GLOBE_MAX_ALTITUDE_KM;
        let start = s.dir;
        for _ in 0..60 {
            s = globe_fly_step(s, fwd(DT, 4.0));
        }
        let angle = start.dot(s.dir).clamp(-1.0, 1.0).acos().to_degrees();
        assert!(angle <= 30.0 + 1e-6, "{angle}");
        assert!(angle > 29.9, "the cap should bind here: {angle}");
    }

    #[test]
    fn altitude_speed_scales_with_altitude() {
        let travelled = |alt: f64| {
            let mut s = GlobeFlight::start(0.0, 0.0);
            s.altitude_km = alt;
            let s1 = globe_fly_step(s, fwd(0.01, 1.0));
            s1.dir.dot(s.dir).acos() * (EARTH_RADIUS_KM + alt)
        };
        let (lo, hi) = (2_000.0, 4_000.0);
        assert!((travelled(lo) - 0.8 * lo * 0.01).abs() < 1e-6);
        assert!((travelled(hi) / travelled(lo) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn globe_speed_takes_a_multiple_under_the_cap() {
        assert_eq!(globe_speed_km_s(2000.0, 1.0), 1600.0);
        let cap = 30.0_f64.to_radians() * (EARTH_RADIUS_KM + 2000.0);
        assert!((cap - 4383.3).abs() < 0.5, "{cap}");
        assert_eq!(globe_speed_km_s(2000.0, 4.0), cap);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
        assert!(near(globe_max_cruise_multiple(2000.0), 2.7394));
        let top_cap =
            GLOBE_MAX_TURN_DEG_PER_S.to_radians() * (EARTH_RADIUS_KM + GLOBE_MAX_ALTITUDE_KM);
        assert!(near(
            globe_max_cruise_multiple(GLOBE_MAX_ALTITUDE_KM),
            top_cap / (SPEED_PER_ALTITUDE * GLOBE_MAX_ALTITUDE_KM),
        ));
        // Past the multiple the cap allows, a higher one flies no faster.
        let m = globe_max_cruise_multiple(2000.0);
        assert!(near(globe_speed_km_s(2000.0, m), cap));
        assert!(near(globe_speed_km_s(2000.0, m + 1.0), cap));
    }

    #[test]
    fn globe_climb_is_its_multiple_of_the_plain_speed() {
        // Pure descent (-4x) stays uncapped; cruising caps vertical speed at half the cruise speed.
        for alt in [3_000.0, GLOBE_MAX_ALTITUDE_KM] {
            let mut s = GlobeFlight::start(0.0, 0.0);
            s.altitude_km = alt;
            let drop = |forward: f64| {
                let input = GlobeInput {
                    forward,
                    strafe: 0.0,
                    turn_rad: 0.0,
                    climb: -4.0,
                    scroll_climb: 0.0,
                    dt_s: 0.01,
                };
                alt - globe_fly_step(s, input).altitude_km
            };
            let pure = 4.0 * globe_speed_km_s(alt, 1.0) * 0.01;
            assert!((drop(0.0) - pure).abs() < 1e-9, "{alt} km, pure");
            for forward in [1.0_f64, 4.0, -1.0] {
                let cruise = globe_speed_km_s(alt, forward.abs());
                let want = pure.min(0.5 * cruise * 0.01);
                assert!((drop(forward) - want).abs() < 1e-9, "{alt} km, {forward}");
            }
        }
    }

    #[test]
    fn strafe_with_forward_is_no_faster_than_the_larger() {
        let s = GlobeFlight::start(0.0, 0.0);
        let travelled = |forward: f64, strafe: f64| {
            let input = GlobeInput {
                forward,
                strafe,
                turn_rad: 0.0,
                climb: 0.0,
                scroll_climb: 0.0,
                dt_s: 0.01,
            };
            let t = globe_fly_step(s, input);
            s.dir.dot(t.dir).clamp(-1.0, 1.0).acos() * (EARTH_RADIUS_KM + s.altitude_km)
        };
        let one = travelled(1.0, 0.0);
        assert!((travelled(1.0, 1.0) - one).abs() < 1e-9);
        assert!((travelled(4.0, 1.0) - travelled(4.0, 0.0)).abs() < 1e-9);
        assert!((travelled(0.5, 1.0) - one).abs() < 1e-9);
    }

    #[test]
    fn altitude_is_clamped() {
        let mut s = GlobeFlight::start(0.0, 0.0);
        let up = GlobeInput {
            forward: 0.0,
            strafe: 0.0,
            turn_rad: 0.0,
            climb: 1.0,
            scroll_climb: 0.0,
            dt_s: 1.0,
        };
        assert_eq!(globe_fly_step(s, up).altitude_km, GLOBE_MAX_ALTITUDE_KM);
        s.altitude_km = GLOBE_MIN_ALTITUDE_KM + 1.0;
        let down = GlobeInput { climb: -1.0, ..up };
        assert_eq!(globe_fly_step(s, down).altitude_km, GLOBE_MIN_ALTITUDE_KM);
    }

    #[test]
    fn turning_left_turns_west() {
        let s = GlobeFlight::start(0.0, 0.0);
        let input = GlobeInput {
            forward: 0.0,
            strafe: 0.0,
            turn_rad: 0.1,
            climb: 0.0,
            scroll_climb: 0.0,
            dt_s: DT,
        };
        let t = globe_fly_step(s, input);
        let east = RegionFrame {
            center: RenderDir(s.dir),
        }
        .basis()
        .east;
        assert!(t.heading.dot(east) < 0.0);
    }

    proptest! {
        #[test]
        fn heading_and_yaw_round_trip(
            seeds in proptest::collection::vec((-1.0f64..1.0, -1.0f64..1.0, -1.0f64..1.0, -3.1f64..3.1), 32)
        ) {
            for (x, y, z, a) in seeds {
                let v = DVec3::new(x, y, z);
                prop_assume!(v.length() > 0.1);
                let dir = v.normalize();
                let basis = RegionFrame { center: RenderDir(dir) }.basis();
                // A random tangent heading.
                let heading = (basis.north * a.cos() - basis.east * a.sin()).normalize();
                let yaw = heading_to_region_yaw(dir, heading, basis.north, basis.east);
                let back = region_yaw_to_heading(yaw, basis.north, basis.east);
                prop_assert!(back.angle_between(heading) < 1e-6);
            }
        }
    }
}
