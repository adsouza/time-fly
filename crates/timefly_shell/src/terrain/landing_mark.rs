//! The landing mark: a faint red ring on the ground where the region fly would come down if it
//! descended from where it is now, so high up (and cruising) the player can see what patch of
//! ground they are heading for (owner's request, 2026-12-08). The rules are the core's
//! [`timefly_core::flight::landing`]; this module gathers the fly and draws.
//!
//! - **Where and when.** At the fly's [`LandingSpot`] (`crate::fly_camera`'s), with its strength,
//!   while the region camera is active.
//! - **Drawing.** A gizmo line loop of its own group ([`LandingMarkGizmos`]) on the terrain's
//!   layer, so only the region camera draws it: [`RING_POINTS`] points of an
//!   [`mark_radius_m`] ring (a constant size on screen) draped on the drawn surface, lifted
//!   [`RING_LIFT_SHARE`] of its radius and drawn with a slight [`RING_DEPTH_BIAS`], so the
//!   coarser far terrain LODs don't swallow it.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use timefly_core::flight::landing::{draped_ring, mark_radius_m};

use super::TerrainScene;
use crate::fly_camera::{FlySystems, LandingSpot, flight_surface_m};
use crate::render_origin::RenderOrigin;
use crate::scene::TERRAIN_LAYER;

/// The ring's colour: red, before [`mark_alpha`]'s faintness.
pub const RING_COLOR: Srgba = Srgba::new(1.0, 0.1, 0.1, 1.0);
/// The ring's width in pixels.
pub const RING_WIDTH_PX: f32 = 2.0;
/// Points around the ring, so it follows the relief.
pub const RING_POINTS: usize = 48;
/// The ring sits this share of its radius above the drawn surface...
pub const RING_LIFT_SHARE: f64 = 0.05;
/// ...and draws this far toward the eye in depth (Bevy's gizmo depth bias, −1 in front of
/// everything), so far terrain drawn coarser than LOD 0 doesn't hide it.
pub const RING_DEPTH_BIAS: f32 = -0.05;
/// Below this alpha the ring draws nothing.
const MIN_ALPHA: f32 = 1.0 / 255.0;

/// The ring's own gizmo group, so its line settings and layer don't touch any other gizmos.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct LandingMarkGizmos;

/// This frame's ring in render space (an open ring the drawing closes) and its opacity. Empty
/// while it is hidden.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct LandingMark {
    pub points: Vec<Vec3>,
    pub alpha: f32,
}

pub struct LandingMarkPlugin;

impl Plugin for LandingMarkPlugin {
    #[tracing::instrument(name = "LandingMarkPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let mut config = GizmoConfig {
            render_layers: RenderLayers::layer(TERRAIN_LAYER),
            depth_bias: RING_DEPTH_BIAS,
            ..default()
        };
        config.line.width = RING_WIDTH_PX;
        config.line.joints = GizmoLineJoint::Round(4);
        app.insert_gizmo_config(LandingMarkGizmos, config);
        add_landing_mark_systems(app);
        app.add_systems(PostUpdate, draw_landing_mark);
    }
}

/// The deciding system without the gizmos, for headless tests.
pub(crate) fn add_landing_mark_systems(app: &mut App) {
    app.init_resource::<LandingMark>().add_systems(
        Update,
        // After the chase camera has moved and recentred the render origin on its eye.
        decide_landing_mark.after(FlySystems::Apply),
    );
}

/// Gathers the landing spot and the region camera, and writes [`LandingMark`].
pub(crate) fn decide_landing_mark(
    landing: Option<Res<LandingSpot>>,
    scene: Option<Res<TerrainScene>>,
    origin: Res<RenderOrigin>,
    cameras: Query<(&Camera, &Transform)>,
    mut mark: ResMut<LandingMark>,
) {
    let next = (|| {
        let landing = landing.as_deref()?;
        let spot = landing.spot?;
        if landing.alpha < MIN_ALPHA {
            return None;
        }
        let scene = scene.as_ref()?;
        let (camera, eye) = cameras.get(scene.camera).ok()?;
        if !camera.is_active {
            return None;
        }
        let (grid, settings) = (&scene.grid, scene.settings);
        let ground = |x: f64, z: f64| flight_surface_m(grid, &settings, x, z);
        let eye_m = origin.to_local(eye.translation);
        let radius = mark_radius_m(eye_m.distance(spot));
        let ring = draped_ring(spot, radius, RING_LIFT_SHARE * radius, RING_POINTS, ground);
        Some(LandingMark {
            points: ring.into_iter().map(|p| origin.to_render(p)).collect(),
            alpha: landing.alpha,
        })
    })()
    .unwrap_or_default();
    mark.set_if_neq(next);
}

fn draw_landing_mark(mark: Res<LandingMark>, mut gizmos: Gizmos<LandingMarkGizmos>) {
    if mark.points.len() < 2 {
        return;
    }
    gizmos.lineloop(
        mark.points.iter().copied(),
        RING_COLOR.with_alpha(RING_COLOR.alpha * mark.alpha),
    );
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::asset::AssetPlugin;
    use bevy::math::DVec3;
    use bevy::render::storage::ShaderBuffer;
    use bevy::time::TimeUpdateStrategy;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::flight::chase::{
        chase_distance_m, height_fly_above_centre_deg, height_look_pitch_deg,
    };
    use timefly_core::flight::landing::MARK_MAX_ALPHA;
    use timefly_core::flight::speed::vertical_speed_multiple;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
    use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
    use timefly_core::terrain::LodSettings;

    use super::*;
    use crate::flight_input::{FlightAxes, FlightInputSystems, FlightIntent, Throttles};
    use crate::fly_camera::{FlyCameraPlugin, FlyState, MIN_PITCH_DEG};
    use crate::navigation::NavPhase;
    use crate::navigation::Navigation;
    use crate::region::ActiveRegion;
    use crate::scene::RegionCamera;
    use crate::terrain::add_terrain_systems;
    use crate::terrain::material::TerrainMaterial;

    const STEP: std::time::Duration = std::time::Duration::from_micros(16_667);
    const GROUND_M: f32 = 100.0;

    fn field(res: u32, size_m: f64) -> Field {
        let n = (res * res) as usize;
        Field::dry(res, size_m, vec![GROUND_M; n], vec![[0, 0, 0, 0]; n])
    }

    /// Flat ground at [`GROUND_M`].
    fn grid() -> Arc<RegionGrid> {
        let center = geo_to_render(latlon_to_geo(46.5, 10.0));
        Arc::new(RegionGrid {
            spec: RegionSpec {
                inner_res: 129,
                apron_res: 129,
                ..RegionSpec::new(center, YearsBp(0.0), 1)
            },
            inner: field(129, REGION_SIZE_M),
            apron: field(129, APRON_SIZE_M),
            boulders: Vec::new(),
        })
    }

    /// The region app with the fly `agl_m` over `(x, z)`, flying with `throttles` (cruise,
    /// climb), and the mark's deciding system.
    fn app(agl_m: f64, at: (f64, f64), throttles: (f32, f32)) -> App {
        let grid = grid();
        let ground = flight_surface_m(&grid, &LodSettings::region(), at.0, at.1);
        let fly = FlyState {
            pos_m: DVec3::new(at.0, ground + agl_m, at.1),
            ..FlyState::start(&grid)
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ShaderBuffer>()
            .init_asset::<TerrainMaterial>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(STEP));
        add_terrain_systems(&mut app);
        app.add_plugins(FlyCameraPlugin)
            .insert_resource(ActiveRegion {
                grid: grid.clone(),
                frame: RegionFrame {
                    center: grid.spec.center,
                },
            })
            .insert_resource(fly)
            .init_resource::<Navigation>();
        app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
        let (cruise, climb) = throttles;
        app.insert_resource(Drive(cruise, climb)).add_systems(
            Update,
            (|drive: Res<Drive>, mut intent: ResMut<FlightIntent>, mut t: ResMut<Throttles>| {
                intent.movement = FlightAxes {
                    move_local: Vec3::new(0.0, drive.1, -drive.0),
                    ..default()
                };
                t.set(drive.0, drive.1);
            })
            .after(FlightInputSystems::Gather)
            .before(FlySystems::Step),
        );
        add_landing_mark_systems(&mut app);
        app
    }

    #[derive(Resource, Copy, Clone)]
    struct Drive(f32, f32);

    /// Runs a few frames with the region camera active, and returns the mark in region-local
    /// metres, its alpha and the fly's position then.
    fn run(app: &mut App) -> (Vec<DVec3>, f32, DVec3) {
        for _ in 0..3 {
            app.update();
            let world = app.world_mut();
            let mut q = world.query_filtered::<&mut Camera, With<RegionCamera>>();
            for mut camera in q.iter_mut(world) {
                camera.is_active = true;
            }
        }
        app.update();
        let origin = *app.world().resource::<RenderOrigin>();
        let mark = app.world().resource::<LandingMark>().clone();
        let fly = app.world().resource::<FlyState>().pos_m;
        let points = mark.points.iter().map(|&p| origin.to_local(p)).collect();
        (points, mark.alpha, fly)
    }

    fn centre(points: &[DVec3]) -> DVec3 {
        points.iter().copied().sum::<DVec3>() / points.len() as f64
    }

    #[test]
    fn hovering_high_up_the_ring_lies_under_the_fly() {
        let (points, alpha, fly) = run(&mut app(8_000.0, (0.0, 0.0), (0.0, 0.0)));
        assert_eq!(points.len(), RING_POINTS);
        assert_eq!(alpha, MARK_MAX_ALPHA);
        let c = centre(&points);
        assert!(
            (c.x - fly.x).abs() < 1.0 && (c.z - fly.z).abs() < 1.0,
            "{c} vs {fly}"
        );
        let radius = (points[0] - c).with_y(0.0).length();
        assert!(radius > 50.0, "{radius} m: too small to see from 8 km");
        for p in &points {
            let lift = p.y - f64::from(GROUND_M);
            assert!(
                lift > 0.0 && lift < 0.2 * radius,
                "{p}: {lift} m above the ground"
            );
        }
    }

    #[test]
    fn cruising_level_hides_the_ring_and_descending_marks_its_path() {
        // Cruising horizontally at constant altitude: no ring.
        let (points, alpha, _) = run(&mut app(4_000.0, (0.0, 30_000.0), (2.0, 0.0)));
        assert!(points.is_empty());
        assert_eq!(alpha, 0.0);

        // Descending at -4x while cruising at 2x: landing lies 2/4 = 0.5x the height ahead.
        let (points, _, fly) = run(&mut app(4_000.0, (0.0, 30_000.0), (2.0, -4.0)));
        let agl = fly.y - f64::from(GROUND_M);
        let ahead = fly.z - centre(&points).z;
        let want = agl * 0.5;
        assert!(
            (ahead - want).abs() < 0.01 * agl,
            "{ahead} m ahead vs {want}"
        );
    }

    #[test]
    fn indoors_there_is_no_ring() {
        use crate::application::view::{LandmarkRooms, NearObstacles, Underground};
        use timefly_core::flight::obstacles::Obstacle;
        use timefly_core::flight::underground::{Cavity, Room};
        let mut app = app(60.0, (0.0, 0.0), (0.0, 0.0));
        assert!(!run(&mut app).0.is_empty());
        let fly = app.world().resource::<FlyState>().pos_m;
        let slab = |over_m: f64| Obstacle::OrientedBox {
            centre_m: fly + DVec3::Y * over_m,
            half_m: Vec3::new(20.0, 0.5, 7.0),
            yaw: 0.0,
        };
        app.insert_resource(NearObstacles(vec![slab(-20.0)]));
        assert!(!run(&mut app).0.is_empty(), "over a roof");
        app.insert_resource(NearObstacles(vec![slab(-5.0), slab(15.0)]));
        assert!(run(&mut app).0.is_empty(), "in a hall");
        // A dome without boxes of its own, over a lit room.
        app.insert_resource(NearObstacles::default());
        app.insert_resource(LandmarkRooms(vec![slab(-50.0)]));
        assert!(!run(&mut app).0.is_empty(), "over the room");
        app.insert_resource(LandmarkRooms(vec![slab(0.0)]));
        assert!(run(&mut app).0.is_empty(), "in the room");
        // A mine's hall, higher than its lamps' rooms, with nothing near overhead.
        app.insert_resource(LandmarkRooms::default());
        let hall = |aside_m: f64| {
            let floor = fly + DVec3::new(aside_m, -50.0, 0.0);
            Underground {
                mines: Cavity(vec![Room {
                    ends: [floor - DVec3::X * 40.0, floor + DVec3::X * 40.0],
                    half_width_m: 30.0,
                    height_m: 100.0,
                }]),
                ..Default::default()
            }
        };
        app.insert_resource(hall(500.0));
        assert!(!run(&mut app).0.is_empty(), "beside the mine");
        app.insert_resource(hall(0.0));
        assert!(run(&mut app).0.is_empty(), "in the mine");
    }

    /// Runs `frames` frames with the region camera active and returns how far below the view's
    /// centre (degrees, in the view's vertical plane) the ring's centre and the fly are seen,
    /// and how far below the horizontal the view looks.
    fn seen_after(app: &mut App, frames: usize) -> (f64, f64, f64) {
        run(app);
        for _ in 0..frames {
            app.update();
        }
        let origin = *app.world().resource::<RenderOrigin>();
        let world = app.world_mut();
        let cam = *world
            .query_filtered::<&Transform, With<RegionCamera>>()
            .single(world)
            .unwrap();
        let mark = app.world().resource::<LandingMark>().clone();
        let fly = app.world().resource::<FlyState>().pos_m;
        let eye = origin.to_local(cam.translation);
        let (fwd, up) = (cam.forward().as_dvec3(), cam.up().as_dvec3());
        let below = |p: DVec3| {
            let to = p - eye;
            (-to.dot(up)).atan2(to.dot(fwd)).to_degrees()
        };
        let ring: Vec<DVec3> = mark.points.iter().map(|&p| origin.to_local(p)).collect();
        assert!(!ring.is_empty());
        let look = (-fwd.y).clamp(-1.0, 1.0).asin().to_degrees();
        (below(centre(&ring)), below(fly), look)
    }

    /// Returns `(agl_m, eye_distance_m, fly_below_centre_deg, look_down_deg)`.
    fn camera_metrics(app: &mut App) -> (f64, f64, f64, f64) {
        let origin = *app.world().resource::<RenderOrigin>();
        let world = app.world_mut();
        let cam = *world
            .query_filtered::<&Transform, With<RegionCamera>>()
            .single(world)
            .unwrap();
        let fly = world.resource::<FlyState>().pos_m;
        let eye = origin.to_local(cam.translation);
        let (fwd, up) = (cam.forward().as_dvec3(), cam.up().as_dvec3());
        let to_fly = fly - eye;
        let fly_below = (-to_fly.dot(up)).atan2(to_fly.dot(fwd)).to_degrees();
        let look = (-fwd.y).clamp(-1.0, 1.0).asin().to_degrees();
        (
            fly.y - f64::from(GROUND_M),
            to_fly.length(),
            fly_below,
            look,
        )
    }

    #[test]
    fn high_up_a_descent_is_seen_from_overhead_with_the_ring_where_it_leads() {
        for (cruise, climb) in [(0.0, -1.0), (2.0, -2.0), (2.0, -0.5)] {
            let mut a = app(20_000.0, (0.0, 30_000.0), (cruise, climb));
            // As a dive from the globe leaves it.
            a.world_mut().resource_mut::<FlyState>().pitch = MIN_PITCH_DEG.to_radians();
            let (ring, fly, look) = seen_after(&mut a, 60);
            let agl = a.world().resource::<FlyState>().pos_m.y;
            let what = format!("cruise {cruise}, climb {climb}, at {agl} m");
            assert!((look - 90.0).abs() < 0.5, "{what}: looks {look}°");
            assert!(fly.abs() < 0.5, "{what}: fly {fly}° off centre");
            if cruise == 0.0 {
                assert!(ring.abs() < 0.5, "{what}: ring {ring}° off centre");
            } else {
                assert!(ring < -10.0, "{what}: ring {ring}°, not up the view");
            }
        }
    }

    #[test]
    fn camera_position_and_angle_depend_only_on_height_regardless_of_motion() {
        /// Builds an identical app with `LandingSpot` cleared before `FlySystems::Apply`, so we
        /// can prove the real app's camera matches it regardless of whether the landing ring is
        /// visible.
        fn app_without_spot(start_agl: f64, drive: (f32, f32)) -> App {
            let mut a = app(start_agl, (0.0, 30_000.0), drive);
            a.world_mut().resource_mut::<FlyState>().pitch =
                -(height_look_pitch_deg(start_agl).to_radians() as f32);
            a.add_systems(
                Update,
                (|mut landing: ResMut<LandingSpot>| {
                    landing.set_if_neq(LandingSpot::default());
                })
                .after(FlySystems::Step)
                .before(FlySystems::Apply),
            );
            a
        }

        fn activate(a: &mut App) {
            for _ in 0..3 {
                a.update();
                let world = a.world_mut();
                let mut q = world.query_filtered::<&mut Camera, With<RegionCamera>>();
                for mut camera in q.iter_mut(world) {
                    camera.is_active = true;
                }
            }
        }

        for start_agl in [30.0, 50.0, 100.0, 800.0] {
            let climb = vertical_speed_multiple(start_agl) as f32;
            let modes = [
                ("hover", 0.0, 0.0),
                ("cruise", 2.0, 0.0),
                ("ascend", 0.0, climb),
                ("descend", 0.0, -climb),
                ("cruise+descend", 2.0, -climb),
            ];
            for (name, cruise, vy) in modes {
                let mut a = app(start_agl, (0.0, 30_000.0), (cruise, vy));
                a.world_mut().resource_mut::<FlyState>().pitch =
                    -(height_look_pitch_deg(start_agl).to_radians() as f32);
                let mut baseline = app_without_spot(start_agl, (cruise, vy));
                activate(&mut a);
                activate(&mut baseline);
                for _ in 0..15 {
                    a.update();
                    baseline.update();
                }
                let (agl, dist, fly_below, look) = camera_metrics(&mut a);
                let (_, base_dist, base_fly_below, base_look) = camera_metrics(&mut baseline);
                let what = format!(
                    "{start_agl} m {name} (now {agl:.1} m): dist {dist:.3} vs {base_dist:.3}, \
                     look {look:.3}° vs {base_look:.3}°, fly {fly_below:.3}°"
                );
                assert!(
                    (dist - base_dist).abs() < 1e-9,
                    "{what} (distance differed)"
                );
                assert!(
                    (look - base_look).abs() < 1e-9,
                    "{what} (look angle differed)"
                );
                assert!(
                    (fly_below - base_fly_below).abs() < 1e-9,
                    "{what} (fly shifted off screen centre)"
                );
                if vy == 0.0 {
                    let want_dist = chase_distance_m(agl);
                    let want_look = height_look_pitch_deg(agl);
                    let want_fly_below = -height_fly_above_centre_deg(agl);
                    assert!(
                        (dist / want_dist - 1.0).abs() <= 0.01,
                        "{what}: expected dist {want_dist:.3}"
                    );
                    assert!(
                        (look - want_look).abs() <= 0.5,
                        "{what}: expected look {want_look:.3}°"
                    );
                    assert!(
                        (fly_below - want_fly_below).abs() <= 0.5,
                        "{what}: expected fly_below {want_fly_below:.3}°"
                    );
                }
            }
        }

        // Continuous transitions in a single app: starting/stopping ascent and descent flips
        // `LandingSpot` on and off, and must match the spot-less baseline on every frame.
        for start_agl in [30.0, 100.0] {
            let mut a = app(start_agl, (0.0, 30_000.0), (0.0, 0.0));
            a.world_mut().resource_mut::<FlyState>().pitch =
                -(height_look_pitch_deg(start_agl).to_radians() as f32);
            let mut baseline = app_without_spot(start_agl, (0.0, 0.0));
            activate(&mut a);
            activate(&mut baseline);
            let climb = vertical_speed_multiple(start_agl) as f32;
            let phases = [
                ("hover", 0.0, 0.0, true),
                ("descend", 0.0, -climb, true),
                ("hover2", 0.0, 0.0, true),
                ("ascend", 0.0, climb, false),
                ("hover3", 0.0, 0.0, true),
                ("cruise", 2.0, 0.0, false),
                ("cruise+descend", 2.0, -climb, true),
                ("cruise2", 2.0, 0.0, false),
            ];
            for (phase, cruise, vy, expect_spot) in phases {
                *a.world_mut().resource_mut::<Drive>() = Drive(cruise, vy);
                *baseline.world_mut().resource_mut::<Drive>() = Drive(cruise, vy);
                for frame in 0..10 {
                    a.update();
                    baseline.update();
                    if frame == 0 {
                        let has_spot = a.world().resource::<LandingSpot>().spot.is_some();
                        assert_eq!(
                            has_spot, expect_spot,
                            "{start_agl} m {phase}: LandingSpot presence mismatch"
                        );
                    }
                    let (agl, dist, fly_below, look) = camera_metrics(&mut a);
                    let (_, base_dist, base_fly_below, base_look) = camera_metrics(&mut baseline);
                    let what = format!(
                        "{start_agl} m {phase} frame {frame} (agl {agl:.1} m): \
                         dist {dist:.3} vs {base_dist:.3}, look {look:.3}° vs {base_look:.3}°, \
                         fly {fly_below:.3}°"
                    );
                    assert!((dist - base_dist).abs() < 1e-9, "{what} (distance jumped)");
                    assert!(
                        (look - base_look).abs() < 1e-9,
                        "{what} (look angle jumped)"
                    );
                    assert!(
                        (fly_below - base_fly_below).abs() < 1e-9,
                        "{what} (fly shifted off centre)"
                    );
                }
            }
        }
    }

    #[test]
    fn the_hover_and_vertical_descent_ring_stays_in_view_at_full_strength_heights() {
        for agl in [30.0, 40.0, 50.0, 100.0, 800.0, 2_000.0] {
            let mut a = app(agl, (0.0, 30_000.0), (0.0, 0.0));
            a.world_mut().resource_mut::<FlyState>().pitch =
                -(height_look_pitch_deg(agl).to_radians() as f32);
            let (ring, fly, look) = seen_after(&mut a, 60);
            let what = format!("{agl} m hover: ring {ring:.2}°, fly {fly:.2}°, look {look:.2}°");
            assert!((-28.0..=29.0).contains(&ring), "{what}");
            if agl >= 50.0 {
                assert!(ring < 13.5, "{what}: behind bottom HUD");
            }
            if agl >= 100.0 {
                assert!(ring.abs() < 0.5 && fly.abs() < 0.5 && look > 89.5, "{what}");
            }
        }
    }

    #[test]
    fn near_the_ground_past_the_edge_level_cruise_climbing_or_off_the_flight_it_is_hidden() {
        // Low down, below the treetops' fade: gone.
        let (points, alpha, _) = run(&mut app(3.0, (0.0, 0.0), (0.0, 0.0)));
        assert!(points.is_empty());
        assert_eq!(alpha, 0.0);
        // Landing past the inner field's edge while descending: nothing.
        let (points, _, _) = run(&mut app(8_000.0, (0.0, -140_000.0), (4.0, -1.0)));
        assert!(points.is_empty());
        // Cruising at constant altitude: nothing.
        let (points, alpha, _) = run(&mut app(3_000.0, (0.0, 60_000.0), (4.0, 0.0)));
        assert!(points.is_empty());
        assert_eq!(alpha, 0.0);
        // Faded past seeing (7 m, under a tenth of full): nothing.
        let mut low = app(7.0, (0.0, 0.0), (0.0, 0.0));
        let (points, _, _) = run(&mut low);
        assert!(points.is_empty());
        assert_eq!(low.world().resource::<LandingSpot>().spot, None);
        // Climbing: nothing.
        let (points, _, _) = run(&mut app(8_000.0, (0.0, 0.0), (1.0, 0.5)));
        assert!(points.is_empty());
        // During a transition: nothing.
        let mut globe = app(8_000.0, (0.0, 0.0), (0.0, 0.0));
        globe.world_mut().resource_mut::<Navigation>().phase = NavPhase::Globe;
        let (points, _, _) = run(&mut globe);
        assert!(points.is_empty());
    }
}
