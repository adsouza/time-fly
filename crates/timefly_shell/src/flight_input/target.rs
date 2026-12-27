//! Resolves a screen tap or double-click to a destination and steers at the boosted speed.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use timefly_core::flight::chase::{chase_distance_m, globe_view_pitches_deg};
use timefly_core::flight::globe::SPEED_PER_ALTITUDE;
use timefly_core::flight::obstacles::sweep_share;
use timefly_core::globe::EARTH_RADIUS_KM;
use timefly_core::terrain::LodSettings;

use crate::application::flight::{
    EDGE_M, FLY_RADIUS_M, FlyState, GlobeFlightState, GlobeLook, LOOK_RADIANS_PER_PX,
    chase_look_pitch_deg, flight_surface_m, fly_speed,
};
use crate::application::view::GlobeCamera;
use crate::application::view::NearObstacles;
use crate::application::view::RegionCamera;
use crate::application::view::Underground;
use crate::application::view::window_to_view;
use crate::region::ActiveRegion;
use crate::render_origin::RenderOrigin;

use super::{CRUISE_RANGE, FlightIntent, FlightView, OrbitPivot};

const TARGET_TURN_RAD_S: f64 = std::f64::consts::PI * 4.0 / 3.0;
const SURFACE_SAMPLE_M: f32 = 250.0;
/// How far below the fly (m) a roof or a treetop is looked for: farther than the descent ends
/// above one, within what [`NearObstacles`] holds.
const ROOF_SAMPLE_M: f64 = 60.0;

#[derive(Clone, Copy)]
pub(super) enum Destination {
    Globe(DVec3),
    Region(Vec2),
}

#[derive(SystemParam)]
pub(super) struct TargetWorld<'w, 's> {
    globe: Option<Res<'w, GlobeFlightState>>,
    globe_look: Option<Res<'w, GlobeLook>>,
    fly: Option<Res<'w, FlyState>>,
    region: Option<Res<'w, ActiveRegion>>,
    underground: Option<Res<'w, Underground>>,
    near: Option<Res<'w, NearObstacles>>,
    /// The region camera draws in render space (M4 Task 1): its rays are taken back to
    /// region-local metres through the origin.
    origin: Option<Res<'w, RenderOrigin>>,
    globe_camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<GlobeCamera>>,
    region_camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<RegionCamera>>,
    /// Taps come in the window's logical pixels; the region camera may draw a scaled image
    /// (M4 Task 13d), so positions are mapped into its viewport.
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

impl TargetWorld<'_, '_> {
    pub fn pick(&self, view: FlightView, position: Vec2) -> Option<Destination> {
        let window = self.window.single().ok().map(Window::size);
        match view {
            FlightView::Globe => {
                let ray = viewport_ray(self.globe_camera.single().ok()?, position, window)?;
                globe_target(ray).map(Destination::Globe)
            }
            FlightView::Region => {
                let ray = viewport_ray(self.region_camera.single().ok()?, position, window)?;
                let origin = self.origin.as_deref().copied().unwrap_or_default();
                let ray = Ray3d {
                    origin: origin.to_local(ray.origin).as_vec3(),
                    direction: ray.direction,
                };
                let grid = &self.region.as_ref()?.grid;
                let settings = LodSettings::region();
                // The drawn surface the fly flies over (M4 Task 11).
                region_target(ray, |x, z| {
                    flight_surface_m(grid, &settings, x.into(), z.into()) as f32
                })
                .map(Destination::Region)
            }
            FlightView::Uncontrolled => None,
        }
    }

    /// How far below the horizontal the active world's camera is looking (degrees; negative looks
    /// up). Used to determine the vertical sign of a scroll dolly.
    pub fn look_down_deg(&self, view: FlightView) -> f64 {
        match view {
            FlightView::Globe => self.globe.as_ref().map_or(0.0, |g| {
                let offset = self.globe_look.as_ref().map_or(0.0, |l| l.offset_deg);
                globe_view_pitches_deg(g.0.altitude_km, offset).1
            }),
            FlightView::Region => self
                .fly
                .as_ref()
                .map_or(0.0, |f| chase_look_pitch_deg(f.pitch)),
            FlightView::Uncontrolled => 0.0,
        }
    }

    /// Picks the focus pivot for an orbit drag (`Alt`/`Option` + Left-drag) from the centre of the
    /// viewport, falling back to a comfortable distance ahead along the view direction when the
    /// centre ray misses the surface (sky, underwater, or headless tests).
    pub fn pick_orbit_pivot(&self, view: FlightView, in_water: bool) -> Option<OrbitPivot> {
        let window = self.window.single().ok().map(Window::size);
        let centre = window.map(|s| s * 0.5);
        match view {
            FlightView::Globe => {
                if let Some(centre) = centre
                    && let Ok(cam) = self.globe_camera.single()
                    && let Some(ray) = viewport_ray(cam, centre, window)
                    && let Some(dir) = globe_target(ray)
                {
                    return Some(OrbitPivot::Globe(dir));
                }
                self.globe.as_ref().map(|g| OrbitPivot::Globe(g.0.dir))
            }
            FlightView::Region => {
                let fly = self.fly.as_ref()?;
                let p = fly.pos_m;
                let look_dir = || {
                    if let Some(centre) = centre
                        && let Ok(cam) = self.region_camera.single()
                        && let Some(ray) = viewport_ray(cam, centre, window)
                    {
                        return ray.direction.as_dvec3().normalize();
                    }
                    let look_rad = chase_look_pitch_deg(fly.pitch).to_radians() as f32;
                    (Quat::from_rotation_y(fly.yaw)
                        * Quat::from_rotation_x(-look_rad)
                        * Vec3::NEG_Z)
                        .as_dvec3()
                        .normalize()
                };
                if in_water {
                    return Some(OrbitPivot::Region(p + look_dir() * 3.0));
                }
                let agl = self.drop_m(view).map_or(100.0, |d| f64::from(d).max(0.0));
                let min_r = 1.5_f64;
                let max_r = (agl * 12.0).clamp(50.0, 40_000.0);
                if let Some(centre) = centre
                    && let Ok(cam) = self.region_camera.single()
                    && let Some(ray) = viewport_ray(cam, centre, window)
                    && let Some(region) = self.region.as_ref()
                {
                    let origin = self.origin.as_deref().copied().unwrap_or_default();
                    let local_ray = Ray3d {
                        origin: origin.to_local(ray.origin).as_vec3(),
                        direction: ray.direction,
                    };
                    let settings = LodSettings::region();
                    if let Some(hit_xz) = region_target(local_ray, |x, z| {
                        flight_surface_m(&region.grid, &settings, x.into(), z.into()) as f32
                    }) {
                        let y = flight_surface_m(
                            &region.grid,
                            &settings,
                            f64::from(hit_xz.x),
                            f64::from(hit_xz.y),
                        );
                        let hit = DVec3::new(f64::from(hit_xz.x), y, f64::from(hit_xz.y));
                        let off = hit - p;
                        let dist = off.length();
                        if dist >= min_r && dist <= max_r {
                            return Some(OrbitPivot::Region(hit));
                        }
                        if dist > max_r {
                            return Some(OrbitPivot::Region(p + (off / dist) * max_r));
                        }
                    }
                }
                let fallback_r = (2.0 * chase_distance_m(agl)).max(10.0);
                Some(OrbitPivot::Region(p + look_dir() * fallback_r))
            }
            FlightView::Uncontrolled => None,
        }
    }

    /// Whether the player sees the fly from below, as when looking up in a region.
    pub fn camera_below_fly(&self, view: FlightView) -> bool {
        let (FlightView::Region, Some(fly)) = (view, self.fly.as_ref()) else {
            return false;
        };
        let origin = self.origin.as_deref().copied().unwrap_or_default();
        self.region_camera
            .single()
            .is_ok_and(|(_, eye)| origin.to_local(eye.translation()).y < fly.pos_m.y)
    }

    /// How far (m) the fly is above what is under it: the ground or the water, or a roof or a
    /// treetop not far down; over the globe, sea level.
    pub fn drop_m(&self, view: FlightView) -> Option<f32> {
        match view {
            FlightView::Globe => Some((self.globe.as_ref()?.0.altitude_km * 1000.0) as f32),
            FlightView::Region => {
                let (p, grid) = (self.fly.as_ref()?.pos_m, &self.region.as_ref()?.grid);
                let ground = Underground::floor_from(self.underground.as_deref(), p, |x, z| {
                    flight_surface_m(grid, &LodSettings::region(), x, z)
                })(p.x, p.z);
                let near = self.near.as_deref().map_or(&[][..], |n| &n.0);
                let below = p - DVec3::Y * ROOF_SAMPLE_M;
                let share = sweep_share(p, below, f64::from(FLY_RADIUS_M), near);
                let roof = if share < 1.0 {
                    share * ROOF_SAMPLE_M
                } else {
                    f64::INFINITY
                };
                Some((p.y - ground).min(roof) as f32)
            }
            FlightView::Uncontrolled => None,
        }
    }

    /// Returns whether there is still a route to follow.
    pub fn steer(
        &self,
        view: FlightView,
        destination: Destination,
        intent: &mut FlightIntent,
    ) -> bool {
        match (view, destination) {
            (FlightView::Region, Destination::Region(target)) => {
                let (Some(fly), Some(region)) = (&self.fly, &self.region) else {
                    return false;
                };
                let p = fly.pos_m;
                let offset = (target.as_dvec2() - p.xz()).as_vec2();
                let distance = offset.length();
                if distance <= 2.0 {
                    return false;
                }
                let heading = Vec2::from_angle(fly.yaw);
                let desired = Vec2::new(-offset.y, -offset.x);
                let turn = f64::from(heading.perp_dot(desired).atan2(heading.dot(desired)));
                let ground = Underground::floor_from(self.underground.as_deref(), p, |x, z| {
                    flight_surface_m(&region.grid, &LodSettings::region(), x, z)
                })(p.x, p.z);
                let speed = fly_speed((p.y - ground) as f32);
                steer(intent, turn, f64::from(distance), f64::from(speed));
                true
            }
            (FlightView::Globe, Destination::Globe(target)) => {
                let Some(flight) = self.globe.as_ref().map(|f| f.0) else {
                    return false;
                };
                let axis = flight.dir.cross(target);
                let radius = EARTH_RADIUS_KM + flight.altitude_km;
                let distance = axis.length().atan2(flight.dir.dot(target)) * radius;
                if distance <= 0.01 {
                    return false;
                }
                let direction = axis.cross(flight.dir);
                let turn = flight
                    .dir
                    .dot(flight.heading.cross(direction))
                    .atan2(flight.heading.dot(direction));
                // Use the uncapped linear base speed so sub-cap steps land on target without
                // overshooting when `SPEED_PER_ALTITUDE * altitude_km` exceeds the angular turn cap.
                let speed = SPEED_PER_ALTITUDE * flight.altitude_km;
                steer(intent, turn, distance, speed);
                true
            }
            _ => false,
        }
    }
}

/// Steers the intent by `turn` (radians) and, once facing the target, flies the `distance` in
/// one frame at most: `base_speed` is the 1x speed, and the cruise multiple tops out at
/// [`CRUISE_RANGE`]'s 4x.
fn steer(intent: &mut FlightIntent, turn: f64, distance: f64, base_speed: f64) {
    let limit = TARGET_TURN_RAD_S * intent.dt_s;
    let applied = turn.clamp(-limit, limit);
    intent.look_delta.x = (-applied / f64::from(LOOK_RADIANS_PER_PX)) as f32;
    if turn == applied && intent.dt_s > 0.0 {
        let multiple = distance / (base_speed * intent.dt_s);
        intent.movement.move_local.z = -multiple.min(f64::from(CRUISE_RANGE.1)) as f32;
    }
}

/// The ray under a window position (logical pixels): mapped into the camera's viewport, which
/// is smaller than the window while the region draws at a reduced render scale.
pub(super) fn viewport_ray(
    (camera, transform): (&Camera, &GlobalTransform),
    position: Vec2,
    window_logical: Option<Vec2>,
) -> Option<Ray3d> {
    let rect = camera.logical_viewport_rect()?;
    let position = window_logical.map_or(position, |w| window_to_view(position, w, rect.size()));
    if !camera.is_active || !rect.contains(position) {
        return None;
    }
    camera.viewport_to_world(transform, position).ok()
}

fn globe_target(ray: Ray3d) -> Option<DVec3> {
    let origin = ray.origin.as_dvec3();
    let direction = ray.direction.as_dvec3().normalize();
    let along = -origin.dot(direction);
    let cross = origin + along * direction;
    let chord_squared = EARTH_RADIUS_KM.powi(2) - cross.length_squared();
    if chord_squared < 0.0 {
        return None;
    }
    let near = along - chord_squared.sqrt();
    (near >= 0.0).then(|| (origin + near * direction).normalize())
}

/// Finds the first terrain or water intersection within the flyable part of this region.
fn region_target(ray: Ray3d, surface_m: impl Fn(f32, f32) -> f32) -> Option<Vec2> {
    let mut start: f32 = 0.0;
    let mut end = 4.0 * EDGE_M;
    for (origin, direction) in [
        (ray.origin.x, ray.direction.x),
        (ray.origin.z, ray.direction.z),
    ] {
        if direction.abs() < f32::EPSILON {
            if origin.abs() > EDGE_M {
                return None;
            }
            continue;
        }
        let a = (-EDGE_M - origin) / direction;
        let b = (EDGE_M - origin) / direction;
        start = start.max(a.min(b));
        end = end.min(a.max(b));
    }
    let above = |t| {
        let p = ray.get_point(t);
        p.y > surface_m(p.x, p.z)
    };
    if start >= end || !above(start) {
        return None;
    }
    while start < end {
        let next = (start + SURFACE_SAMPLE_M).min(end);
        if !above(next) {
            let (mut lo, mut hi) = (start, next);
            for _ in 0..10 {
                let mid = (lo + hi) * 0.5;
                if above(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let hit = ray.get_point(hi);
            return Some(Vec2::new(hit.x, hit.z));
        }
        start = next;
    }
    None
}
