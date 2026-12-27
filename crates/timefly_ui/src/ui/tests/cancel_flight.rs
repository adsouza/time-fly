use bevy::input::InputPlugin;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::globe::GlobeFlight;
use timefly_flow::RestoreStage;

use super::*;
use crate::region::REGION_SEED;
use crate::ui::credits::{CreditsOpen, CreditsPlugin};
use timefly_core::geo::RenderDir;
use timefly_core::region::grid::RegionSpec;

/// The credits and the keys, with a flight to the player's own place on its way.
fn underway() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        InputPlugin,
        CreditsPlugin,
        CancelFlightPlugin,
    ));
    let from = GlobeFlight::start(0.0, 0.0);
    let spec = RegionSpec {
        center: RenderDir(from.dir),
        snapshot: YearsBp(0.0),
        seed: REGION_SEED,
        inner_res: 16,
        apron_res: 16,
        sea_level_anomaly_m: 0.0,
    };
    let mut restore = ShotRestore::to_own_place(spec, 200.0, from);
    restore.stage = RestoreStage::Requested;
    app.insert_resource(restore);
    app.update();
    app
}

/// Presses `key` for one frame. Whether the flight was called off, and whether the credits show.
fn press(app: &mut App, key: KeyCode) -> (bool, bool) {
    app.world_mut()
        .write_message(bevy::input::keyboard::KeyboardInput {
            key_code: key,
            logical_key: bevy::input::keyboard::Key::Unidentified(
                bevy::input::keyboard::NativeKey::Unidentified,
            ),
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    app.update();
    (
        app.world().resource::<ShotRestore>().cancel_asked(),
        app.world().resource::<CreditsOpen>().0,
    )
}

#[test]
fn escape_and_backspace_call_the_flight_off() {
    for key in [KeyCode::Escape, KeyCode::Backspace] {
        assert_eq!(press(&mut underway(), key), (true, false), "{key:?}");
    }
    assert_eq!(press(&mut underway(), KeyCode::KeyB), (false, false));
}

#[test]
fn escape_opens_the_credits_when_there_is_no_flight_to_call_off() {
    for stage in [
        RestoreStage::WaitGlobe,
        RestoreStage::Placed,
        RestoreStage::GaveUp,
        RestoreStage::Cancelled,
    ] {
        let mut app = underway();
        app.world_mut().resource_mut::<ShotRestore>().stage = stage;
        assert_eq!(press(&mut app, KeyCode::Escape), (false, true), "{stage:?}");
    }
    // Nor once the region is in, under the cloud.
    let mut app = underway();
    app.world_mut().resource_mut::<ShotRestore>().pending.shown = true;
    assert_eq!(press(&mut app, KeyCode::Escape), (false, true));
}

/// `Esc` closes credits that are open; the flight goes on.
#[test]
fn open_credits_take_the_keys() {
    let mut app = underway();
    app.world_mut().resource_mut::<CreditsOpen>().0 = true;
    assert_eq!(press(&mut app, KeyCode::Escape), (false, false));
    app.world_mut().resource_mut::<CreditsOpen>().0 = true;
    assert_eq!(press(&mut app, KeyCode::Backspace), (false, true));
}
