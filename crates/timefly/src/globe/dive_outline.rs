//! The dive outline: a bright red square on the globe around the ground under the fly, the
//! region a dive from here would land in, so the player can see from the globe where they will
//! end up (owner's request, 2026-12-04).
//!
//! - **What it marks.** A dive requests the region centred on the fly's direction
//!   (`region::navigate`'s `Request` at the dive altitude), a [`REGION_SIZE_M`] square, north up,
//!   in the azimuthal frame of [`RegionFrame`]. The outline is that square's edge at sea level,
//!   [`RegionFrame::square_outline`], so it moves with the fly.
//! - **When.** While the fly flies over the globe (`NavPhase::Globe`, or emerging over it after
//!   a climb) and the globe camera is active. It fades out as the cloud thickens
//!   (`1 - CloudDensity`), so it is gone by the time the dive commits.
//! - **Depth** ([`dive_outline_points`]): each point is pulled toward the eye along its own
//!   sight line, to [`PULL_SHARE`] of the way from the fly to the ground. It draws where the
//!   sea-level square is on screen, in front of the exaggerated relief (which would otherwise
//!   hide it behind mountains) and behind the fly (which stays in front of it).
//! - **Drawing.** Gizmo lines of their own group ([`DiveOutlineGizmos`]) on the fly's layer,
//!   which only the globe and region cameras draw (the bridge cameras don't, so the bridge's
//!   composite doesn't double it); a constant [`LINE_WIDTH_PX`] wide at any altitude.

use bevy::camera::visibility::RenderLayers;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::geo::RenderDir;
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::frame::RegionFrame;

use crate::cloud::{CloudDensity, CloudSystems};
use crate::globe::EARTH_RADIUS_KM;
use crate::globe_flight::GlobeFlightState;
use crate::region::navigate::{NavPhase, Navigation, World};
use crate::scene::FLY_LAYER;
use crate::scene::GlobeCamera;

/// The outline's colour: bright red, before the cloud's fade.
pub const OUTLINE_COLOR: Srgba = Srgba::new(1.0, 0.08, 0.08, 1.0);
/// The outline's width in pixels.
pub const LINE_WIDTH_PX: f32 = 3.0;
/// Points along each side of the square, so its sides follow the sphere.
pub const POINTS_PER_SIDE: usize = 16;
/// How far each point is pulled from the ground toward the fly along its sight line: this share
/// of the way from the fly to the ground (0 at the fly, 1 on the ground). At the dive altitude
/// that leaves hundreds of kilometres in front of the ground, far more than the exaggerated
/// relief rises, and as much again behind the fly.
pub const PULL_SHARE: f64 = 0.67;
/// Below this alpha the outline draws nothing.
const MIN_ALPHA: f32 = 1.0 / 255.0;

/// The outline's own gizmo group, so its line settings and layer don't touch any other gizmos.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct DiveOutlineGizmos;

/// This frame's outline in globe world kilometres (an open ring the drawing closes), and its
/// opacity. Empty while it is hidden.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct DiveOutline {
    pub points: Vec<Vec3>,
    pub alpha: f32,
}

/// Whether the outline shows in `phase`: while the globe fly is under the player's control, or
/// emerging over the globe from a climb (where the player gets it back).
pub fn outline_shown(phase: &NavPhase) -> bool {
    matches!(
        phase,
        NavPhase::Globe
            | NavPhase::Emerging {
                world: World::Globe,
                ..
            }
    )
}

/// The outline of the region centred on `dir` (the fly's direction, the dive's target), seen
/// from `eye` with the fly at `fly` (globe kilometres): the sea-level square's edge, each point
/// pulled toward the eye along its sight line to [`PULL_SHARE`] of the way from the fly's
/// distance to the nearest ground point's. A point stays on its own sight line, so the outline
/// covers the square's place on screen exactly. Empty when the direction is unusable, or when
/// any of the edge is out of sight over the horizon from `eye`. With the ground no further
/// than the fly (no camera chases that way), the points stay on the ground.
pub fn dive_outline_points(dir: DVec3, eye: DVec3, fly: DVec3) -> Vec<Vec3> {
    let centre = dir.normalize_or_zero();
    if centre == DVec3::ZERO || !centre.is_finite() || !eye.is_finite() || !fly.is_finite() {
        return Vec::new();
    }
    let frame = RegionFrame {
        center: RenderDir(centre),
    };
    let ground: Vec<DVec3> = frame
        .square_outline(REGION_SIZE_M, POINTS_PER_SIDE)
        .into_iter()
        .map(|d| d.0 * EARTH_RADIUS_KM)
        .collect();
    // Out of sight: the eye is not above the ground's horizon at some point.
    if ground.iter().any(|&p| (eye - p).dot(p.normalize()) <= 0.0) {
        return Vec::new();
    }
    let fly_km = (fly - eye).length();
    let nearest_km = ground
        .iter()
        .map(|&p| (p - eye).length())
        .fold(f64::INFINITY, f64::min);
    let target_km = if nearest_km > fly_km {
        fly_km + PULL_SHARE * (nearest_km - fly_km)
    } else {
        f64::INFINITY
    };
    ground
        .into_iter()
        .map(|p| {
            let sight = p - eye;
            let len = sight.length();
            if target_km < len {
                (eye + sight * (target_km / len)).as_vec3()
            } else {
                p.as_vec3()
            }
        })
        .collect()
}

pub struct DiveOutlinePlugin;

impl Plugin for DiveOutlinePlugin {
    #[tracing::instrument(name = "DiveOutlinePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let mut config = GizmoConfig {
            render_layers: RenderLayers::layer(FLY_LAYER),
            ..default()
        };
        config.line.width = LINE_WIDTH_PX;
        config.line.joints = GizmoLineJoint::Round(4);
        app.insert_gizmo_config(DiveOutlineGizmos, config);
        add_dive_outline_systems(app);
        app.add_systems(PostUpdate, draw_dive_outline.after(decide_dive_outline));
    }
}

/// The deciding system without the gizmos, for headless tests.
pub(crate) fn add_dive_outline_systems(app: &mut App) {
    app.init_resource::<DiveOutline>().add_systems(
        PostUpdate,
        // After every transition has raised the cloud (`Update`) and the globe camera has moved.
        decide_dive_outline.after(CloudSystems),
    );
}

/// Gathers the globe fly, the globe camera and the cloud, and writes [`DiveOutline`].
pub(crate) fn decide_dive_outline(
    nav: Option<Res<Navigation>>,
    flight: Res<GlobeFlightState>,
    density: Option<Res<CloudDensity>>,
    cameras: Query<(&Camera, &Transform), With<GlobeCamera>>,
    mut outline: ResMut<DiveOutline>,
) {
    let shown = nav.as_ref().is_none_or(|n| outline_shown(&n.phase));
    let alpha = 1.0 - density.map_or(0.0, |d| d.0);
    let eye = cameras
        .iter()
        .find(|(c, _)| c.is_active)
        .map(|(_, t)| t.translation.as_dvec3());
    let next = match eye {
        Some(eye) if shown && alpha >= MIN_ALPHA => DiveOutline {
            points: dive_outline_points(flight.0.dir, eye, flight.0.position_km()),
            alpha,
        },
        _ => DiveOutline::default(),
    };
    outline.set_if_neq(next);
}

fn draw_dive_outline(outline: Res<DiveOutline>, mut gizmos: Gizmos<DiveOutlineGizmos>) {
    if outline.points.len() < 2 {
        return;
    }
    gizmos.lineloop(
        outline.points.iter().copied(),
        OUTLINE_COLOR.with_alpha(OUTLINE_COLOR.alpha * outline.alpha),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::flight::altitudes::DIVE_ALTITUDE_KM;
    use timefly_core::flight::chase::globe_chase_pose;
    use timefly_core::flight::globe::GlobeFlight;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};

    fn flight_at(lat: f64, lon: f64, altitude_km: f64) -> GlobeFlight {
        GlobeFlight {
            altitude_km,
            ..GlobeFlight::start(lat, lon)
        }
    }

    /// The angle between two directions from `eye`: how far apart they are on screen.
    fn sight_angle(eye: DVec3, a: DVec3, b: DVec3) -> f64 {
        (a - eye).angle_between(b - eye)
    }

    #[test]
    fn the_outline_covers_the_square_under_the_fly_on_screen() {
        for (lat, lon) in [(25.0, 68.0), (-33.9, 18.4), (89.5, 10.0), (0.0, 180.0)] {
            let f = flight_at(lat, lon, DIVE_ALTITUDE_KM);
            let pose = globe_chase_pose(&f, 0.0);
            let points = dive_outline_points(f.dir, pose.eye, f.position_km());
            let frame = RegionFrame {
                center: RenderDir(f.dir),
            };
            let ground = frame.square_outline(REGION_SIZE_M, POINTS_PER_SIDE);
            assert_eq!(points.len(), ground.len(), "{lat},{lon}");
            for (p, g) in points.iter().zip(&ground) {
                let g_km = g.0 * EARTH_RADIUS_KM;
                // On the ground point's sight line, so it draws where the ground point is.
                let off = sight_angle(pose.eye, p.as_dvec3(), g_km);
                assert!(off < 1e-5, "{lat},{lon}: {off} rad off its sight line");
            }
        }
    }

    #[test]
    fn the_outline_sits_in_front_of_the_relief_and_behind_the_fly() {
        for altitude in [DIVE_ALTITUDE_KM, 4_000.0, 12_000.0] {
            let f = flight_at(40.0, -100.0, altitude);
            let pose = globe_chase_pose(&f, 0.0);
            let fly_km = (f.position_km() - pose.eye).length();
            let points = dive_outline_points(f.dir, pose.eye, f.position_km());
            assert!(!points.is_empty(), "{altitude}");
            for p in &points {
                let p = p.as_dvec3();
                let d = (p - pose.eye).length();
                assert!(
                    d > fly_km + 100.0,
                    "{altitude}: {d} km vs the fly's {fly_km}"
                );
                // The highest drawn relief (Everest at the exaggeration the globe draws at this
                // altitude) under the point is still further away along the same sight line.
                let ground_km = (p - pose.eye).normalize();
                let peak = timefly_core::flight::cloud::globe_exaggeration(altitude) * 8.85;
                let ray_to_ground = {
                    // Distance along the sight line to the sphere of radius R + peak.
                    let r = EARTH_RADIUS_KM + peak;
                    let b = pose.eye.dot(ground_km);
                    let c = pose.eye.length_squared() - r * r;
                    -b - (b * b - c).sqrt()
                };
                assert!(
                    d < ray_to_ground,
                    "{altitude}: {d} km vs relief at {ray_to_ground}"
                );
            }
        }
    }

    #[test]
    fn the_outline_moves_with_the_fly() {
        let a = flight_at(10.0, 20.0, 3_000.0);
        let b = flight_at(10.0, 25.0, 3_000.0);
        let centre = |f: &GlobeFlight| {
            let pose = globe_chase_pose(f, 0.0);
            let pts = dive_outline_points(f.dir, pose.eye, f.position_km());
            let sum: DVec3 = pts.iter().map(|p| p.as_dvec3()).sum();
            (sum / pts.len() as f64).normalize()
        };
        assert!(centre(&a).angle_between(a.dir) < 0.02);
        assert!(centre(&b).angle_between(b.dir) < 0.02);
        assert!(centre(&a).angle_between(centre(&b)) > 0.05);
    }

    #[test]
    fn an_edge_over_the_horizon_or_a_bad_direction_draws_nothing() {
        let dir = geo_to_render(latlon_to_geo(0.0, 0.0)).0;
        // An eye on the far side of the planet.
        let eye = -dir * (EARTH_RADIUS_KM + 5_000.0);
        assert!(dive_outline_points(dir, eye, eye).is_empty());
        let eye = dir * (EARTH_RADIUS_KM + 5_000.0);
        assert!(dive_outline_points(DVec3::ZERO, eye, eye).is_empty());
        assert!(dive_outline_points(DVec3::NAN, eye, eye).is_empty());
    }

    #[test]
    fn it_shows_over_the_globe_only() {
        assert!(outline_shown(&NavPhase::Globe));
        assert!(outline_shown(&NavPhase::Emerging {
            world: World::Globe,
            elapsed_s: 0.5,
        }));
        assert!(!outline_shown(&NavPhase::Emerging {
            world: World::Region,
            elapsed_s: 0.5,
        }));
        assert!(!outline_shown(&NavPhase::Flying));
        assert!(!outline_shown(&NavPhase::Diving {
            target: RenderDir(DVec3::Y),
            snapshot: timefly_core::deep_time::YearsBp(0.0),
            since_s: 0.0,
            started: false,
        }));
    }

    fn app_with(phase: NavPhase, density: f32, active: bool) -> App {
        let mut app = App::new();
        let f = flight_at(25.0, 68.0, DIVE_ALTITUDE_KM);
        let pose = globe_chase_pose(&f, 0.0);
        app.insert_resource(GlobeFlightState(f))
            .insert_resource(CloudDensity(density))
            .insert_resource(Navigation { phase, ..default() });
        app.world_mut().spawn((
            GlobeCamera,
            Camera {
                is_active: active,
                ..default()
            },
            Transform::from_translation(pose.eye.as_vec3()),
        ));
        add_dive_outline_systems(&mut app);
        app.update();
        app
    }

    #[test]
    fn the_system_fades_the_outline_with_the_cloud_and_hides_it_off_the_globe() {
        let app = app_with(NavPhase::Globe, 0.0, true);
        let o = app.world().resource::<DiveOutline>();
        assert_eq!(o.points.len(), 4 * POINTS_PER_SIDE);
        assert_eq!(o.alpha, 1.0);

        let app = app_with(NavPhase::Globe, 0.25, true);
        assert_eq!(app.world().resource::<DiveOutline>().alpha, 0.75);

        for app in [
            app_with(NavPhase::Globe, 1.0, true),
            app_with(NavPhase::Globe, 0.0, false),
            app_with(NavPhase::Flying, 0.0, true),
        ] {
            assert_eq!(
                *app.world().resource::<DiveOutline>(),
                DiveOutline::default()
            );
        }
    }
}
