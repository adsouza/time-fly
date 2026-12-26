//! Cross-plugin HUD speed readout tests moved from `timefly_shell::fly_camera::tests`.

use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use bevy::time::TimeUpdateStrategy;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::terrain::LodSettings;

use crate::application::flight::FlightAxes;
use crate::application::navigation::Navigation;
use crate::application::schedule::FlySystems;
use crate::flight_input::{FlightInputSystems, FlightIntent, Throttles};
use crate::fly_camera::{FlyCameraPlugin, FlyState, LandingSpot, flight_surface_m};
use crate::navigation::NavPhase;
use crate::region::ActiveRegion;
use crate::terrain::add_terrain_systems;
use crate::terrain::material::TerrainMaterial;
use crate::ui::measured_speed::MeasuredSpeeds;
use crate::ui::throttle::{ThrottleKind, ThrottleOverlayPlugin, ThrottleText};

mod test_hud {
    use super::*;
    use crate::ui::altitude::AltitudeOverlayPlugin;
    use crate::ui::position::PositionOverlayPlugin;

    pub fn add_hud(app: &mut App) {
        app.add_plugins((
            AltitudeOverlayPlugin,
            PositionOverlayPlugin,
            ThrottleOverlayPlugin,
            crate::ui::measured_speed::MeasuredSpeedPlugin,
        ))
        .init_resource::<crate::fly_camera::FlyState>()
        .init_resource::<crate::globe_flight::GlobeFlightState>()
        .init_resource::<crate::globe_flight::GlobeLook>()
        .init_resource::<crate::time::GlobeTime>();
    }

    pub fn hud_line(app: &mut App, kind: ThrottleKind) -> String {
        let world = app.world_mut();
        world
            .query_filtered::<(&ThrottleKind, &Text), With<ThrottleText>>()
            .iter(world)
            .find(|(k, _)| **k == kind)
            .map(|(_, t)| t.0.clone())
            .expect("the line")
    }
}

const STEP: Duration = Duration::from_micros(16_667);

fn field(res: u32, size_m: f64, height: impl Fn(f64, f64) -> f32) -> Field {
    let spacing = size_m / f64::from(res - 1);
    let mut elevation_m = Vec::new();
    for row in 0..res {
        for col in 0..res {
            let x = -size_m / 2.0 + f64::from(col) * spacing;
            let z = -size_m / 2.0 + f64::from(row) * spacing;
            elevation_m.push(height(x, z));
        }
    }
    Field::dry(
        res,
        size_m,
        elevation_m,
        vec![[0, 0, 0, 0]; (res * res) as usize],
    )
}

fn grid(height: impl Fn(f64, f64) -> f32 + Copy) -> Arc<RegionGrid> {
    let center = geo_to_render(latlon_to_geo(46.5, 10.0));
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 257,
            ..RegionSpec::new(center, YearsBp(0.0), 1)
        },
        inner: field(257, REGION_SIZE_M, height),
        apron: field(257, APRON_SIZE_M, height),
        boulders: Vec::new(),
    })
}

fn hud_app(grid: &Arc<RegionGrid>, fly: FlyState) -> App {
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
        .insert_resource(fly);
    app.add_systems(
        Update,
        (|mut landing: ResMut<LandingSpot>| {
            landing.set_if_neq(LandingSpot::default());
        })
        .after(FlySystems::Step)
        .before(FlySystems::Apply),
    );
    test_hud::add_hud(&mut app);
    app.init_resource::<Navigation>();
    app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
    app
}

fn script(app: &mut App, axes: FlightAxes, throttles: Option<(f32, f32)>) {
    app.add_systems(
        Update,
        (move |mut intent: ResMut<FlightIntent>, mut t: ResMut<Throttles>| {
            intent.movement = axes;
            if let Some((cruise, climb)) = throttles {
                t.set(cruise, climb);
            }
        })
        .after(FlightInputSystems::Gather)
        .before(FlySystems::Step),
    );
}

fn measured(app: &App) -> MeasuredSpeeds {
    *app.world().resource::<MeasuredSpeeds>()
}

/// The anti-goal: a fly resting on the floor with the descent still set (throttle and
/// intent) reads `Climb stopped`, after reading its descent on the way down.
#[test]
fn a_descent_held_on_the_floor_reads_stopped() {
    let grid = grid(|_, _| 0.0);
    let mut start = FlyState::start(&grid);
    start.pos_m.y = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + 30.0;
    let mut app = hud_app(&grid, start);
    let descend = FlightAxes {
        move_local: Vec3::new(0.0, -1.0, 0.0),
        ..default()
    };
    script(&mut app, descend, Some((0.0, -1.0)));
    let mut descending = false;
    for _ in 0..360 {
        app.update();
        descending |= measured(&app).climb_mps < -1.0;
    }
    let rested = app.world().resource::<FlyState>().pos_m;
    app.update();
    assert_eq!(
        app.world().resource::<FlyState>().pos_m,
        rested,
        "on the floor"
    );
    assert_eq!(app.world().resource::<Throttles>().climb(), -1.0);
    assert_eq!(
        test_hud::hud_line(&mut app, ThrottleKind::Climb),
        "Climb stopped"
    );
    assert_eq!(
        test_hud::hud_line(&mut app, ThrottleKind::Cruise),
        "Cruise stopped"
    );
    assert!(descending, "the descent read on the way down");
}

/// A bench's script writes the flight intent directly, never the throttles: the HUD
/// shows the speed it flies.
#[test]
fn a_bench_driven_move_shows_its_speed() {
    let grid = grid(|_, _| 0.0);
    let mut start = FlyState::start(&grid);
    start.pos_m.y = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + 100.0;
    let mut app = hud_app(&grid, start);
    let forward = FlightAxes {
        move_local: Vec3::new(0.0, 0.0, -1.0),
        ..default()
    };
    script(&mut app, forward, None);
    for _ in 0..120 {
        app.update();
    }
    let from = app.world().resource::<FlyState>().pos_m;
    for _ in 0..60 {
        app.update();
    }
    let to = app.world().resource::<FlyState>().pos_m;
    let true_mps = (to - from).length() / (60.0 * STEP.as_secs_f64());
    let got = measured(&app);
    assert!(true_mps > 10.0, "{true_mps}");
    assert!(
        (got.cruise_mps - true_mps).abs() <= 0.01 * true_mps,
        "{got:?} vs {true_mps}"
    );
    assert_ne!(
        test_hud::hud_line(&mut app, ThrottleKind::Cruise),
        "Cruise stopped"
    );
    assert_eq!(
        test_hud::hud_line(&mut app, ThrottleKind::Climb),
        "Climb stopped"
    );
}

/// Scrolling down climbs, with every throttle stopped: the HUD shows the climb.
#[test]
fn a_scroll_climb_shows_its_speed() {
    use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};

    let grid = grid(|_, _| 0.0);
    let mut start = FlyState::start(&grid);
    start.pos_m.y = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + 100.0;
    let mut app = hud_app(&grid, start);
    app.insert_resource(AccumulatedMouseScroll {
        unit: MouseScrollUnit::Line,
        delta: Vec2::new(0.0, -1.0 / 12.0),
    });
    let mut last = app.world().resource::<FlyState>().pos_m.y;
    let mut true_mps = 0.0;
    for _ in 0..60 {
        app.update();
        let y = app.world().resource::<FlyState>().pos_m.y;
        true_mps = (y - last) / STEP.as_secs_f64();
        last = y;
    }
    let got = measured(&app);
    assert_eq!(app.world().resource::<Throttles>().climb(), 0.0);
    assert!(true_mps > 1.0, "{true_mps}");
    assert!(
        got.climb_mps > 0.8 * true_mps && got.climb_mps <= true_mps,
        "{got:?} vs {true_mps}"
    );
    assert_ne!(
        test_hud::hud_line(&mut app, ThrottleKind::Climb),
        "Climb stopped"
    );
}
