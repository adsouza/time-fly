//! Tiny UI marker/resource types shared with `timefly_shell::flight_input` so `timefly_shell`
//! does not depend on `timefly_ui`. Re-exported at their original paths in `timefly_ui`.

use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

pub use crate::scene::MessageFocus;

/// The key that opens and closes the credits.
pub const CREDITS_KEY: KeyCode = KeyCode::Escape;

/// Whether the credits overlay is open.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct CreditsOpen(pub bool);

/// Whether the tally is open.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TallyOpen(pub bool);

/// Whether the pointer is over the UI (or a UI overlay is open), so a drag that starts there
/// steers neither the globe's fly nor the region's.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct PointerOverUi(pub bool);

/// The screens the player opens over the whole game: the credits and the tally. While one is
/// open the keys and the pointer do not fly, and the HUD under it hides.
#[derive(SystemParam)]
pub struct OpenScreens<'w> {
    credits: Option<Res<'w, CreditsOpen>>,
    tally: Option<Res<'w, TallyOpen>>,
}

impl OpenScreens<'_> {
    /// Whether one is open.
    pub fn any(&self) -> bool {
        self.credits.as_ref().is_some_and(|c| c.0) || self.tally.as_ref().is_some_and(|t| t.0)
    }

    /// Whether one may just have opened or closed.
    pub fn changed(&self) -> bool {
        self.credits.as_ref().is_some_and(|c| c.is_changed())
            || self.tally.as_ref().is_some_and(|t| t.is_changed())
    }
}

/// The regional minimap's box on the HUD, which takes no room while the map is hidden. The
/// region's city names show while it does (`crate::globe::political`).
#[derive(Component)]
pub struct Minimap;

/// Marks a UI root that keeps the pointer from the camera while hovered.
#[derive(Component, Default)]
#[require(Hovered)]
pub struct BlocksCamera;
