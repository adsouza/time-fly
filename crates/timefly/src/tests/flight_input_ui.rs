//! Shared fixtures for moved `flight_input` UI tests (`copyable` and `minecraft`).

use std::time::Duration;

use bevy::camera::RenderTargetInfo;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowResolution};

use crate::args::ControlScheme;
use crate::diagnostics::DiagnosticsContext;
use crate::flight_input::{FlightAxes, FlightIntent, KEY_PITCH_DEG_PER_S, MouseGrab, Throttles};
use crate::globe_flight::{GlobeFlightPlugin, GlobeFlightState, GlobeLook};
use crate::scene::GlobeCamera;
use crate::ui::PointerOverUi;

const SIZE: UVec2 = UVec2::new(400, 600);
const STEP: Duration = Duration::from_millis(20);

fn spawn_touch_window(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(SIZE.x, SIZE.y),
                ..default()
            },
            PrimaryWindow,
        ))
        .id()
}

fn prepare_camera(camera: &mut Camera, projection: &Projection) {
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: SIZE,
        scale_factor: 1.0,
    });
    camera.computed.clip_from_view = projection.get_clip_from_view();
}

fn globe_app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GlobeFlightPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .init_resource::<DiagnosticsContext>();
    let window = spawn_touch_window(&mut app);
    app.update();
    (app, window)
}

fn flight(app: &App) -> timefly_core::flight::globe::GlobeFlight {
    app.world().resource::<GlobeFlightState>().0
}

fn camera_over_a_spot_ahead(app: &mut App) -> bevy::math::DVec3 {
    let start = flight(app);
    let radius = timefly_core::globe::EARTH_RADIUS_KM;
    let turn = 0.2_f64;
    let target = start.dir * turn.cos() + start.heading * turn.sin();
    let camera_pose = Transform::from_translation((target * (radius + 2_000.0)).as_vec3())
        .looking_at((target * radius).as_vec3(), Vec3::Y);
    let projection = Projection::Perspective(default());
    let mut camera = Camera::default();
    prepare_camera(&mut camera, &projection);
    app.world_mut().spawn((
        GlobeCamera,
        camera,
        projection,
        camera_pose,
        GlobalTransform::from(camera_pose),
    ));
    target
}

#[path = "flight_input_copyable.rs"]
mod copyable;
#[path = "flight_input_minecraft.rs"]
mod minecraft;
