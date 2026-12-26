//! The game's UI: the time slider and the key strip above it, the loading/failure status, the
//! credits overlay, the tally of what the fly has seen ([`tally`], `T`), the altitude and frame-rate readouts, the position readout and compass rose,
//! the measured speed lines, the regional minimap ([`minimap`], `?`), the chronology's captions ([`caption`]),
//! bug shots, and the copyable messages of [`copyable`], set in the embedded fonts of [`crate::scene::fonts`].
//!
//! Each plugin keeps its decisions in pure functions (unit-tested directly); the systems only
//! gather input, call them and apply the result.

pub mod altitude;
pub mod bug_shot;
pub mod cancel_flight;
pub mod caption;
mod climb_buttons;
pub(crate) mod controls_key;
pub mod copyable;
pub mod crash_notice;
pub mod credits;
pub mod crosshair;
pub mod fps;
mod hints_tab;
mod hud_rows;
pub mod hud_scale;
pub mod key_strip;
pub mod measured_speed;
pub mod minimap;
pub mod notices;
mod own_place;
mod polygons;
pub mod position;
pub mod share_link;
pub mod slider;
mod sound_level;
mod sound_panel;
#[cfg(not(target_arch = "wasm32"))]
pub mod splash;
pub mod status;
mod swim_note;
pub mod tally;
pub mod throttle;
mod tilt_button;
mod wider_names;

use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

pub use caption::CaptionUiPlugin;
pub use credits::CreditsPlugin;

pub use fps::FpsOverlayPlugin;
pub use slider::SliderUiPlugin;
pub use status::StatusUiPlugin;

/// Space between the UI and the window edges.
pub const GUTTER_PX: f32 = 16.0;
/// The bug-shot button's size (px), in the window's top-right corner (Task 11c fix round 2).
pub const CORNER_BUTTON_PX: Vec2 = Vec2::new(26.0, 20.0);
/// The gap (px) between the button and the frame-rate readout just left of it, on its row.
pub const CORNER_GAP_PX: f32 = 6.0;
/// UI text.
pub const TEXT_COLOR: Color = Color::srgb(0.93, 0.93, 0.95);
/// Panels behind text.
pub const PANEL_COLOR: Color = Color::srgba(0.07, 0.08, 0.11, 0.82);

/// Translucent background for the HUD readouts over the scene.
const HUD_READOUT_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);

fn hud_readout_node() -> Node {
    Node {
        padding: UiRect::axes(px(8), px(1.5)),
        border_radius: BorderRadius::all(px(6)),
        ..default()
    }
}

/// Whether the pointer is over the UI (or a UI overlay is open), so a drag that starts there
/// steers neither the globe's fly nor the region's.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct PointerOverUi(pub bool);

/// Marks the root of an overlay that covers the whole window while it shows (its node is not
/// `Display::None`): the globe's loading or failure overlay and the crash notice. The key strip
/// hides under one.
#[derive(Component, Default)]
pub struct FullScreenOverlay;

/// The screens the player opens over the whole game: the credits and the tally. While one is
/// open the keys and the pointer do not fly, and the HUD under it hides.
#[derive(SystemParam)]
pub struct OpenScreens<'w> {
    credits: Option<Res<'w, credits::CreditsOpen>>,
    tally: Option<Res<'w, tally::TallyOpen>>,
}

impl OpenScreens<'_> {
    /// Whether one is open.
    pub fn any(&self) -> bool {
        self.credits.as_ref().is_some_and(|c| c.0) || self.tally.as_ref().is_some_and(|t| t.0)
    }

    /// Whether one may just have opened or closed.
    fn changed(&self) -> bool {
        self.credits.as_ref().is_some_and(|c| c.is_changed())
            || self.tally.as_ref().is_some_and(|t| t.is_changed())
    }
}

/// Marks a UI root that keeps the pointer from the camera while hovered.
#[derive(Component, Default)]
#[require(Hovered)]
pub struct BlocksCamera;

/// Plugins: slider, key strip, status, credits, the readouts, bug shots and copyable messages, plus the
/// pointer-over-UI tracking they share. (The `--from-shot` repro,
/// [`bug_shot::ShotRestorePlugin`], is added by `crate::app`.)
pub struct GameUiPlugins;

impl Plugin for GameUiPlugins {
    #[tracing::instrument(name = "GameUiPlugins::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        // Also added by `StatusUiPlugin` and the in-game notice when absent: every adder checks.
        if !app.is_plugin_added::<copyable::CopyableUiPlugin>() {
            app.add_plugins(copyable::CopyableUiPlugin);
        }
        app.add_plugins((
            crate::scene::fonts::UiFontsPlugin,
            SliderUiPlugin,
            StatusUiPlugin,
            CreditsPlugin,
            FpsOverlayPlugin,
            altitude::AltitudeOverlayPlugin,
            position::PositionOverlayPlugin,
            throttle::ThrottleOverlayPlugin,
            measured_speed::MeasuredSpeedPlugin,
            minimap::MinimapPlugin,
            key_strip::KeyStripPlugin,
            bug_shot::BugShotPlugin,
            CaptionUiPlugin,
            notices::NavNoticeUiPlugin,
            sound_level::SoundLevelPlugin,
        ))
        .add_plugins(cancel_flight::CancelFlightPlugin)
        .add_plugins(swim_note::SwimNotePlugin)
        .add_plugins((
            controls_key::ControlsKeyPlugin,
            crosshair::CrosshairPlugin,
            tally::TallyPlugin,
            hud_scale::HudScalePlugin,
        ))
        .add_plugins(share_link::ShareLinkPlugin {
            button: cfg!(target_arch = "wasm32"),
        })
        .add_plugins(own_place::OwnPlacePlugin {
            button: cfg!(target_arch = "wasm32"),
        })
        .add_plugins(climb_buttons::ClimbButtonsPlugin)
        .add_plugins(hints_tab::HintsTabPlugin)
        .add_plugins(tilt_button::TiltButtonPlugin {
            button: crate::device_tilt::offered(),
        })
        .add_plugins(sound_panel::SoundPanelPlugin)
        .init_resource::<PointerOverUi>()
        .add_systems(PreUpdate, track_pointer_over_ui);
    }
}

pub(crate) fn track_pointer_over_ui(
    roots: Query<&Hovered, With<BlocksCamera>>,
    screens: OpenScreens,
    mut over: ResMut<PointerOverUi>,
) {
    let next = roots.iter().any(Hovered::get) || screens.any();
    if over.0 != next {
        over.0 = next;
    }
}

#[cfg(test)]
#[path = "tests/fonts.rs"]
mod fonts_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::notice::PendingNotice;
    use crate::ui::crash_notice::add_in_game_notice;

    fn pending() -> PendingNotice {
        PendingNotice {
            session_id: "0123abcd".into(),
            platform_summary: String::new(),
            text: String::new(),
            previous_dir: Default::default(),
            log_path: Default::default(),
        }
    }

    /// What the UI plugins' `build`s read: assets and text.
    fn base_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::text::TextPlugin,
        ));
        app
    }

    /// Every adder of `CopyableUiPlugin` is guarded, so the real app (the game's UI plugins and
    /// the in-game notice, in either order) builds without a `DuplicatePlugin` panic.
    /// (Not the full app: `MinimalPlugins` with assets and text, the least `build` needs.)
    #[test]
    fn the_game_ui_and_the_notice_build_together_in_either_order() {
        let mut ui_first = base_app();
        ui_first.add_plugins(GameUiPlugins);
        add_in_game_notice(&mut ui_first, pending());
        assert!(ui_first.is_plugin_added::<copyable::CopyableUiPlugin>());

        let mut notice_first = base_app();
        add_in_game_notice(&mut notice_first, pending());
        notice_first.add_plugins(GameUiPlugins);
        assert!(notice_first.is_plugin_added::<copyable::CopyableUiPlugin>());
    }
}
