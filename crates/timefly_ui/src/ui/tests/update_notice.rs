use bevy::camera::NormalizedRenderTarget;
use bevy::picking::backend::HitData;
use bevy::picking::events::Pointer;
use bevy::picking::pointer::{Location, PointerId};

use super::*;

const OFFER: UpdateStage = UpdateStage::Offered { bytes: 194_030_600 };

/// A game whose update has got to `stage`, or that can have none.
fn game(stage: Option<UpdateStage>) -> App {
    let mut app = App::new();
    if let Some(stage) = stage {
        app.insert_resource(AppUpdate::stand_in(stage));
    }
    app.add_plugins((MinimalPlugins, UpdateNoticePlugin));
    app.update();
    app
}

fn the<T: Component>(app: &mut App) -> Entity {
    let world = app.world_mut();
    let mut query = world.query_filtered::<Entity, With<T>>();
    query.single(world).unwrap()
}

fn shown<T: Component>(app: &mut App) -> bool {
    let entity = the::<T>(app);
    app.world().get::<Node>(entity).unwrap().display != Display::None
}

fn click<T: Component>(app: &mut App) {
    let entity = the::<T>(app);
    let location = Location {
        target: NormalizedRenderTarget::None {
            width: 1,
            height: 1,
        },
        position: Vec2::ZERO,
    };
    app.world_mut().trigger(PointerClick {
        entity,
        pointer: Pointer::new(PointerId::Mouse, location),
        button: PointerButton::Primary,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        duration: std::time::Duration::ZERO,
        count: 1,
    });
    app.update();
}

#[test]
fn a_game_that_cannot_be_updated_has_no_notice() {
    let mut app = game(None);
    let world = app.world_mut();
    let notices = world.query::<&UpdateNotice>().iter(world).count();
    assert_eq!(notices, 0);
}

#[test]
fn the_notice_follows_the_update() {
    for (stage, says, open) in [
        (UpdateStage::None, "", false),
        (OFFER, "New version: download and install (195 MB)", true),
        (
            UpdateStage::Downloading(40),
            "Downloading the new version: 40%",
            false,
        ),
        (
            UpdateStage::Unpacking,
            "Installing the new version\u{2026}",
            false,
        ),
        (
            UpdateStage::Ready,
            "The new version is ready: restart to use it",
            true,
        ),
        (UpdateStage::Restarting, "Restarting\u{2026}", false),
        (
            UpdateStage::Failed,
            "The update did not work: try again",
            true,
        ),
    ] {
        let mut app = game(Some(stage));
        assert_eq!(shown::<UpdateNotice>(&mut app), !says.is_empty(), "{says}");
        let button = the::<UpdateButton>(&mut app);
        assert_eq!(app.world().get::<Text>(button).unwrap().0, says);
        if !says.is_empty() {
            assert_eq!(shown::<LaterButton>(&mut app), open, "{says}");
        }
    }
}

#[test]
fn a_click_takes_the_update_up() {
    let mut app = game(Some(OFFER));
    click::<UpdateButton>(&mut app);
    let stage = app.world().resource::<AppUpdate>().stage();
    assert_eq!(stage, UpdateStage::Downloading(0));
    assert!(!shown::<LaterButton>(&mut app));
}

#[test]
fn a_click_on_the_reminder_restarts() {
    let mut app = game(Some(UpdateStage::Ready));
    click::<UpdateButton>(&mut app);
    let stage = app.world().resource::<AppUpdate>().stage();
    assert_eq!(stage, UpdateStage::Restarting);
    assert!(!shown::<LaterButton>(&mut app));
}

#[test]
fn later_hides_the_offer_and_the_reminder() {
    for stage in [OFFER, UpdateStage::Ready] {
        let mut app = game(Some(stage));
        click::<LaterButton>(&mut app);
        assert!(!shown::<UpdateNotice>(&mut app));
    }
}
