//! The copyable messages keep the pointer and the keys from flight (copyable-error-text plan,
//! Task 1).

use bevy::ecs::entity::EntityHashMap;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::input_focus::InputFocus;
use bevy::picking::backend::HitData;
use bevy::picking::hover::{HoverMap, update_is_hovered};
use bevy::picking::pointer::PointerId;

use crate::globe::GlobeRenderStatus;
use crate::ui::copyable::CopyableMessage;
use crate::ui::status::{StatusText, StatusUiPlugin};

use super::*;

/// One left-button drag of 30 px with the pointer over `hovered` (or over nothing), then the
/// release. Returns the drag frame's look.
fn drag(app: &mut App, hovered: Option<Entity>) -> Vec2 {
    let camera = app.world_mut().spawn_empty().id();
    let hits: EntityHashMap<HitData> = hovered
        .into_iter()
        .map(|entity| {
            let hit = HitData {
                camera,
                depth: 0.0,
                position: None,
                normal: None,
                extra: None,
            };
            (entity, hit)
        })
        .collect();
    let mut map = HoverMap::default();
    map.insert(PointerId::Mouse, hits);
    app.insert_resource(map);

    let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    mouse.clear();
    mouse.press(MouseButton::Left);
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = Vec2::new(30.0, 0.0);
    app.update();
    let look = app.world().resource::<FlightIntent>().look_delta;

    let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    mouse.clear();
    mouse.release(MouseButton::Left);
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = Vec2::ZERO;
    app.update();
    look
}

/// A drag that starts on the globe failure message selects text; it must not turn the view.
/// The same drag over nothing does turn it (the fixture's drag reaches mouse look).
#[test]
fn a_drag_over_the_message_leaves_the_camera_still() {
    // `globe_app` with the status overlay, added before the first update runs `Startup`.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GlobeFlightPlugin, StatusUiPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .init_resource::<DiagnosticsContext>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PointerOverUi>()
        .add_systems(
            PreUpdate,
            (update_is_hovered, crate::ui::track_pointer_over_ui).chain(),
        );
    spawn_touch_window(&mut app);
    *app.world_mut().resource_mut::<GlobeRenderStatus>() =
        GlobeRenderStatus::Failed("data/globe/manifest.json not found".into());
    app.update();
    let text = app
        .world_mut()
        .query_filtered::<Entity, (With<StatusText>, With<CopyableMessage>)>()
        .single(app.world())
        .unwrap();

    assert_ne!(drag(&mut app, None), Vec2::ZERO, "the fixture's drag looks");
    assert_eq!(drag(&mut app, Some(text)), Vec2::ZERO);
}

/// While a copyable message has keyboard focus its text input takes the arrows (and
/// `Shift+arrows` extend its selection, `Ctrl+↑` is the climb combo off a Mac): the flight
/// keys neither turn nor step the throttles. Once the focus leaves, the held `→` turns.
#[test]
fn arrows_fly_again_once_the_text_loses_focus() {
    let (mut app, _) = globe_app();
    app.init_resource::<ButtonInput<KeyCode>>();
    // The rule keys on the marker (the font coverage scan counts `copyable_text` calls as UI).
    let text = app.world_mut().spawn(CopyableMessage).id();
    app.insert_resource(InputFocus::from_entity(text));
    let turn = |app: &App| app.world().resource::<FlightIntent>().movement.turn;
    let press = |app: &mut App, keys: &[KeyCode]| {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.release_all();
        input.clear();
        for &key in keys {
            input.press(key);
        }
    };

    for combo in [
        [ShiftLeft, ArrowUp],
        [altitude_modifiers_here()[0], ArrowUp],
        [altitude_modifiers_here()[0], ArrowDown],
    ] {
        press(&mut app, &combo);
        app.update();
        assert_eq!(
            *app.world().resource::<Throttles>(),
            Throttles::default(),
            "{combo:?}"
        );
    }

    press(&mut app, &[ArrowRight]);
    app.update();
    assert_eq!(turn(&app), 0.0, "the focused text takes →");
    assert_eq!(
        app.world().resource::<FlightIntent>().look_delta,
        Vec2::ZERO
    );

    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
    assert_ne!(turn(&app), 0.0, "→ turns once the text has lost focus");
}

/// A focused copyable message that is not shown (under a `Display::None` node, as a hidden
/// overlay's) does not hold the flight keys: nothing on screen would explain dead keys.
#[test]
fn a_hidden_focused_message_leaves_the_keys_to_flight() {
    let (mut app, _) = globe_app();
    app.init_resource::<ButtonInput<KeyCode>>();
    let hidden = app
        .world_mut()
        .spawn(Node {
            display: Display::None,
            ..default()
        })
        .id();
    let text = app
        .world_mut()
        .spawn((CopyableMessage, Node::default(), ChildOf(hidden)))
        .id();
    app.insert_resource(InputFocus::from_entity(text));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(ArrowRight);
    app.update();
    assert_ne!(
        app.world().resource::<FlightIntent>().movement.turn,
        0.0,
        "→ turns while the focused message is hidden"
    );
}

/// The status text clicked during loading, then the globe turns interactive and the overlay
/// hides: `→` turns.
#[test]
fn arrows_fly_once_the_focused_status_overlay_hides() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GlobeFlightPlugin, StatusUiPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .init_resource::<DiagnosticsContext>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<InputFocus>();
    spawn_touch_window(&mut app);
    app.update();
    let text = app
        .world_mut()
        .query_filtered::<Entity, With<StatusText>>()
        .single(app.world())
        .unwrap();
    app.insert_resource(InputFocus::from_entity(text));
    *app.world_mut().resource_mut::<GlobeRenderStatus>() =
        GlobeRenderStatus::Interactive { first_frame: 3 };
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(ArrowRight);
    app.update();
    assert_ne!(app.world().resource::<FlightIntent>().movement.turn, 0.0);
}

/// A throttle combo still held when the focus leaves the text (`Shift+↑` extending a selection,
/// then `Esc` or a click away) does not step the throttle: it steps again only once pressed
/// anew.
#[test]
fn a_combo_held_while_the_focus_leaves_does_not_step() {
    let (mut app, _) = globe_app();
    app.init_resource::<ButtonInput<KeyCode>>();
    let text = app.world_mut().spawn(CopyableMessage).id();
    app.insert_resource(InputFocus::from_entity(text));
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(ShiftLeft);
        keys.press(ArrowUp);
    }
    app.update();
    app.update();
    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
    app.update();
    assert_eq!(
        app.world().resource::<Throttles>().cruise(),
        0.0,
        "the held combo is spent when the focus leaves"
    );
    // Released and pressed anew, it steps.
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(ArrowUp);
        keys.clear();
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(ArrowUp);
    app.update();
    assert!(app.world().resource::<Throttles>().cruise() > 0.0);
}
