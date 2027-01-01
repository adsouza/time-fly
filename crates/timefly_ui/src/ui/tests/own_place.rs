use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::flight::locate::ARRIVAL_MIN_AGL_M;

use super::*;
use crate::application::flight::GlobeFlightState;
use crate::application::flight::{FlyState, GlobeLook};
use crate::application::placement::Arrival;
use crate::flight_input::Throttles;
use crate::navigation::{NavPhase, Navigation};
use crate::region::RegionState;
use crate::scene::GlobeRenderStatus;
use crate::time::GlobeTime;
use crate::ui::altitude::AltitudeOverlayPlugin;
use crate::ui::bug_shot::ShotToast;
use crate::ui::position::PositionOverlayPlugin;

/// The HUD's column over the interactive globe, the button in it.
fn game() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_state::<RegionState>()
        .init_resource::<Navigation>()
        .init_resource::<GlobeTime>()
        .init_resource::<GlobeFlightState>()
        .init_resource::<GlobeLook>()
        .init_resource::<FlyState>()
        .init_resource::<Throttles>()
        .init_resource::<ShotToast>()
        .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
        .add_plugins((
            AltitudeOverlayPlugin,
            PositionOverlayPlugin,
            OwnPlacePlugin { button: true },
        ));
    app.update();
    app
}

fn button(app: &mut App) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<OwnPlaceButton>>()
        .single(world)
        .unwrap()
}

fn shown(app: &mut App) -> bool {
    app.update();
    let button = button(app);
    app.world().get::<Node>(button).unwrap().display != Display::None
}

fn at(app: &mut App, years: f64) {
    app.insert_resource(GlobeTime::at(YearsBp(years)));
}

/// The device answers `answer` to a question the button's press asked.
fn located(app: &mut App, answer: Result<Fix, LocationError>) {
    let mut geolocator = app.world_mut().resource_mut::<Geolocator>();
    geolocator.ask();
    app.update();
    assert!(app.world().resource::<Geolocator>().asking());
    app.world().resource::<Geolocator>().reply(answer);
    app.update();
    assert!(!app.world().resource::<Geolocator>().asking());
}

fn toast(app: &App) -> String {
    app.world().resource::<ShotToast>().text().to_string()
}

fn sydney(accuracy_m: f64) -> Fix {
    Fix::new(-33.87, 151.21, accuracy_m).unwrap()
}

#[test]
fn the_button_shows_over_the_globe_while_the_continents_are_near_today() {
    let mut app = game();
    assert!(shown(&mut app));
    for (years, offered) in [(500.0, true), (5.0e6, true), (1.0e7, false), (6.6e7, false)] {
        at(&mut app, years);
        assert_eq!(shown(&mut app), offered, "{years}");
    }
    at(&mut app, 0.0);
    app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
    assert!(!shown(&mut app), "in a region");
    app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Globe;
    assert!(shown(&mut app));
    app.insert_resource(GlobeRenderStatus::LoadingData);
    assert!(!shown(&mut app), "before there is a globe");
}

#[test]
fn a_known_place_sets_the_fly_off_to_it() {
    let mut app = game();
    app.world_mut().resource_mut::<Throttles>().set(4.0, -1.0);
    at(&mut app, 520.0);
    located(&mut app, Ok(sydney(12.0)));
    let restore = app.world().resource::<ShotRestore>();
    assert_eq!(restore.kind, RestoreKind::OwnPlace);
    assert!(restore.restoring());
    // At the stop a dive would take from this date.
    assert_eq!(restore.pose.era, YearsBp(500.0));
    let (spec, arrival) = restore.pose.region.unwrap();
    assert_eq!(spec.snapshot, YearsBp(500.0));
    let there = GlobeFlight::start(-33.87, 151.21).dir;
    assert!(spec.center.0.angle_between(there) < 1e-7);
    assert_eq!(
        arrival,
        Arrival::OverCentre {
            agl_m: ARRIVAL_MIN_AGL_M
        }
    );
    // At rest, with nothing to explain, and no second flight to offer on the way.
    let throttles = app.world().resource::<Throttles>();
    assert_eq!((throttles.cruise(), throttles.climb()), (0.0, 0.0));
    assert_eq!(toast(&app), "");
    assert!(!shown(&mut app));
}

#[test]
fn a_rough_place_is_seen_from_higher_up_and_the_player_told_why() {
    let mut app = game();
    located(&mut app, Ok(sydney(12_400.0)));
    let (_, arrival) = app.world().resource::<ShotRestore>().pose.region.unwrap();
    assert_eq!(arrival, Arrival::OverCentre { agl_m: 37_200.0 });
    assert_eq!(
        toast(&app),
        "Your device only knows where you are to within about 12 km"
    );
}

#[test]
fn a_refusal_is_explained_and_goes_nowhere() {
    for (error, text) in [
        (LocationError::Denied, DENIED_TEXT),
        (LocationError::Unavailable, UNAVAILABLE_TEXT),
        (LocationError::TimedOut, TIMED_OUT_TEXT),
    ] {
        let mut app = game();
        located(&mut app, Err(error));
        assert_eq!(toast(&app), text);
        assert!(app.world().get_resource::<ShotRestore>().is_none());
        assert!(shown(&mut app), "it can be tried again");
    }
}

#[test]
fn a_player_who_has_moved_on_is_not_taken_back() {
    let mut app = game();
    app.world_mut().resource_mut::<Geolocator>().ask();
    at(&mut app, 6.6e7);
    app.world()
        .resource::<Geolocator>()
        .reply(Ok(sydney(50_000.0)));
    app.update();
    assert!(app.world().get_resource::<ShotRestore>().is_none());
    assert_eq!(toast(&app), "");
}

#[test]
fn the_player_is_told_when_the_land_would_not_load() {
    let mut app = game();
    located(&mut app, Ok(sydney(12.0)));
    app.world_mut().resource_mut::<ShotRestore>().stage = RestoreStage::GaveUp;
    app.update();
    assert_eq!(toast(&app), FAILED_TEXT);
    assert!(shown(&mut app));
}

/// The target turns blue while the device looks for itself.
#[test]
fn the_target_shows_that_the_device_is_looking() {
    let mut app = game();
    let blue = |app: &mut App| {
        app.update();
        let world = app.world_mut();
        world
            .query::<(&TargetPart, &BorderColor, &BackgroundColor)>()
            .iter(world)
            .filter(|(part, border, fill)| match part {
                TargetPart::Outline => **border == BorderColor::all(ASKING_COLOR),
                TargetPart::Fill => fill.0 == ASKING_COLOR,
            })
            .count()
    };
    assert_eq!(blue(&mut app), 0);
    app.world_mut().resource_mut::<Geolocator>().ask();
    assert_eq!(blue(&mut app), 6);
    app.world()
        .resource::<Geolocator>()
        .reply(Err(LocationError::Denied));
    app.update();
    assert_eq!(blue(&mut app), 0);
}
