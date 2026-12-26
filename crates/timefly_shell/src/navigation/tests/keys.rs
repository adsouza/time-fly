//! `[` and `]`: a stop a press, during a transition too.

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;

use super::super::{Navigation, SliderHold, TimeSelectionPlugin};
use crate::time::{GlobeTime, OLDER_KEY, TimeChangeCause, TimeChanged, TimePlugin, YOUNGER_KEY};

fn app() -> App {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_plugins((TimePlugin, TimeSelectionPlugin));
    app.update();
    app
}

fn years(app: &App) -> f64 {
    app.world().resource::<GlobeTime>().years().0
}

/// Presses `key` for one update and returns the `TimeChanged` events of that update.
fn tap(app: &mut App, key: KeyCode) -> Vec<TimeChanged> {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.release(key);
    input.clear();
    app.world()
        .resource::<Messages<TimeChanged>>()
        .iter_current_update_messages()
        .copied()
        .collect()
}

#[test]
fn keys_step_globe_time() {
    let mut app = app();
    assert_eq!(years(&app), 0.0);

    let events = tap(&mut app, OLDER_KEY);
    assert_eq!(years(&app), 35.0);
    assert_eq!(
        events,
        vec![TimeChanged {
            from: YearsBp(0.0),
            to: YearsBp(35.0),
            cause: TimeChangeCause::Key,
        }]
    );

    tap(&mut app, OLDER_KEY);
    assert_eq!(years(&app), 52.0);

    let events = tap(&mut app, YOUNGER_KEY);
    assert_eq!(years(&app), 35.0);
    assert_eq!(events[0].from, YearsBp(52.0));

    tap(&mut app, YOUNGER_KEY);
    assert_eq!(years(&app), 0.0);
    // At the present, `]` changes nothing and emits nothing.
    assert!(tap(&mut app, YOUNGER_KEY).is_empty());
    assert_eq!(years(&app), 0.0);
}

/// While a transition holds the time shown, each press steps on from the change waiting for
/// its end; back at the time shown, none waits.
#[test]
fn presses_during_a_transition_add_up() {
    let mut app = app();
    let held = SliderHold {
        held: Some(YearsBp(0.0)),
        queued: None,
    };
    app.insert_resource(Navigation {
        slider: held,
        ..default()
    });
    let queued = |app: &App| app.world().resource::<Navigation>().queued_time();
    for stop in [35.0, 52.0] {
        assert!(tap(&mut app, OLDER_KEY).is_empty());
        assert_eq!(queued(&app), Some(YearsBp(stop)));
    }
    tap(&mut app, YOUNGER_KEY);
    assert_eq!(queued(&app), Some(YearsBp(35.0)));
    tap(&mut app, YOUNGER_KEY);
    assert_eq!(queued(&app), None);
    assert_eq!(years(&app), 0.0);
}
