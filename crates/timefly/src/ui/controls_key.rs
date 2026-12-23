//! `C` switches between the classic controls and Minecraft's ([`ControlScheme`]) in play, and
//! remembers the choice in the player's settings (`crate::settings`).
//!
//! The flight stops at a switch (`crate::flight_input`): a throttle left running would fly on
//! under keys that cannot slow it. A mouse the Minecraft controls grabbed is freed.

use bevy::ecs::system::SystemParam;
use bevy::input::InputSystems;
use bevy::input::keyboard::Key;
use bevy::prelude::*;

use super::OpenScreens;
use super::share_link::SharePage;
use crate::flight_input::{ControlScheme, FlightInputSystems};
use crate::scene::MessageFocus;
use crate::settings::{Settings, SettingsStore};

/// The key that switches the controls, as typed.
pub const SWITCH_KEY: &str = "c";

/// With one of these a key is the browser's or the system's (`Ctrl+C` copies).
const MODIFIERS: [KeyCode; 6] = [
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::AltLeft,
    KeyCode::AltRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
];

pub(crate) struct ControlsKeyPlugin;

impl Plugin for ControlsKeyPlugin {
    #[tracing::instrument(name = "ControlsKeyPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<ControlScheme>().add_systems(
            PreUpdate,
            switch_controls
                .after(InputSystems)
                .before(FlightInputSystems::GrabMouse),
        );
    }
}

/// Where the choice is remembered.
#[derive(SystemParam)]
struct Remembered<'w> {
    settings: Option<ResMut<'w, Settings>>,
    store: Option<Res<'w, SettingsStore>>,
    page: Option<ResMut<'w, SharePage>>,
}

impl Remembered<'_> {
    fn keep(&mut self, scheme: ControlScheme) {
        // A reload reads the page's `?controls=` again, over what is saved.
        if let Some(page) = &mut self.page {
            page.forget("controls");
        }
        let Some(settings) = &mut self.settings else {
            return;
        };
        settings.set_control_scheme(scheme);
        if let Some(store) = &self.store
            && let Err(e) = store.save(settings)
        {
            warn!(settings = %store.describe(), error = %e, "controls: the choice was not saved");
        }
    }
}

/// `C` alone, with no message focused and no screen (the credits, the tally) over the world.
fn switch_controls(
    typed: Option<Res<ButtonInput<Key>>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    focus: MessageFocus,
    screens: OpenScreens,
    mut scheme: ResMut<ControlScheme>,
    mut remembered: Remembered,
) {
    let pressed = typed.is_some_and(|typed| {
        typed
            .get_just_pressed()
            .any(|key| matches!(key, Key::Character(c) if c.eq_ignore_ascii_case(SWITCH_KEY)))
    });
    let modified = keys.is_some_and(|k| k.any_pressed(MODIFIERS));
    if !pressed || modified || screens.any() || focus.shown_message_has_focus() {
        return;
    }
    *scheme = scheme.other();
    info!(controls = scheme.name(), "controls switched");
    remembered.keep(*scheme);
}
