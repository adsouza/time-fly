//! `Esc` or `Backspace` calls off a flight to a saved, shared or own place while its region
//! still loads: the fly stops over the globe where it has got to.

use bevy::input::InputSystems;
use bevy::input_focus::InputFocusSystems;
use bevy::prelude::*;

use super::copyable::{EscapeTaken, record_escape_taken};
use super::credits::{CREDITS_KEY, CreditsOpen};
use crate::flight_input::LEAVE_KEY;
use crate::scene::MessageFocus;
use crate::session::snapshot::ShotRestore;

pub struct CancelFlightPlugin;

impl Plugin for CancelFlightPlugin {
    #[tracing::instrument(name = "CancelFlightPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<EscapeTaken>().add_systems(
            PreUpdate,
            cancel_flight
                .run_if(resource_exists::<ShotRestore>)
                .after(InputSystems)
                .after(record_escape_taken)
                .before(InputFocusSystems::Dispatch),
        );
    }
}

/// The keys yield to open credits (which `Esc` closes) and to a focused message, as the flight
/// keys do.
fn cancel_flight(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    credits: Option<Res<CreditsOpen>>,
    focus: MessageFocus,
    mut restore: ResMut<ShotRestore>,
    mut escape: ResMut<EscapeTaken>,
) {
    let Some(keys) = keys else {
        return;
    };
    let by_escape = keys.just_pressed(CREDITS_KEY);
    if !(by_escape || keys.just_pressed(LEAVE_KEY))
        || !restore.can_cancel()
        || credits.is_some_and(|c| c.0)
        || focus.shown_message_has_focus()
    {
        return;
    }
    restore.cancel();
    if by_escape {
        escape.0 = true;
    }
}

#[cfg(test)]
#[path = "tests/cancel_flight.rs"]
mod tests;
