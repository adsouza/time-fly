//! Reports data loading and globe preparation until the first interactive frame, or shows
//! what went wrong if the data fails to load or the renderer cannot start.
//!
//! The lines keep their three dots (not an ellipsis), as they read before the embedded fonts.
//!
//! The message is a copyable message ([`super::copyable`]): the player can select it, and a
//! failure has a Copy button under it. The overlay blocks the camera, so a drag that selects
//! text does not turn the view.
//!
//! On native builds, "Preparing graphics..." shows over the splash image ([`super::splash`]).

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui::UiSystems;

use super::copyable::{CopyableUiPlugin, copy_button, copyable_text, set_copyable_text};
use super::{BlocksCamera, FullScreenOverlay, PANEL_COLOR, TEXT_COLOR};
use crate::data::{GlobeData, GlobeFrameLoadProgress};
use crate::scene::GlobeRenderStatus;

pub const LOADING_TEXT: &str = "Loading Earth's history...";
pub(crate) const BUILDING_PLATES_TEXT: &str = "Building plate meshes...";

/// The loading line with its file count: `Loading Earth's history...` over `3 of 88 globe files loaded`.
pub(crate) fn loading_progress_text(loaded: usize, total: usize) -> String {
    format!("{LOADING_TEXT}\n{loaded} of {total} globe files loaded")
}

const BACKDROP: Color = Color::srgb(0.035, 0.04, 0.07);
const FAILED_COLOR: Color = Color::srgb(1.0, 0.72, 0.62);

/// What the overlay says for a render status; `None` hides it.
pub fn status_message(status: &GlobeRenderStatus) -> Option<String> {
    match status {
        GlobeRenderStatus::LoadingData => Some(LOADING_TEXT.to_string()),
        GlobeRenderStatus::SettingUpScene => Some("Setting up the globe scene...".to_string()),
        GlobeRenderStatus::WaitingForGraphics | GlobeRenderStatus::PreparingGpu => {
            Some("Preparing graphics...".to_string())
        }
        GlobeRenderStatus::Interactive { .. } => None,
        GlobeRenderStatus::Failed(error) => Some(format!(
            "Time Fly could not show the globe.\n\n{error}\n\nThe session log has the details."
        )),
    }
}

/// The overlay's root node.
#[derive(Component)]
pub struct StatusOverlay;

/// The overlay's text.
#[derive(Component)]
pub struct StatusText;

/// The overlay's Copy button, shown under a failure only.
#[derive(Component)]
struct StatusCopyButton;

pub struct StatusUiPlugin;

/// The system that writes the overlay's message and shows or hides it.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct ShowStatus;

impl Plugin for StatusUiPlugin {
    #[tracing::instrument(name = "StatusUiPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        // The failure message is copyable text with a Copy button: it needs the sizing, the
        // label revert and the clipboard.
        if !app.is_plugin_added::<CopyableUiPlugin>() {
            app.add_plugins(CopyableUiPlugin);
        }
        app.init_resource::<GlobeRenderStatus>()
            .add_systems(Startup, spawn_status)
            // Render the new message after the load poll, before scene construction next frame.
            .add_systems(
                PostUpdate,
                show_status.in_set(ShowStatus).before(UiSystems::Prepare),
            );
        #[cfg(not(target_arch = "wasm32"))]
        app.add_plugins(super::splash::SplashPlugin);
    }
}

fn spawn_status(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Status"),
            StatusOverlay,
            FullScreenOverlay,
            BlocksCamera,
            GlobalZIndex(200),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                // A column: the native splash image above the panel.
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(BACKDROP),
        ))
        .with_children(|root| {
            // Under the panel, which is spawned after it.
            #[cfg(not(target_arch = "wasm32"))]
            root.spawn(super::splash::splash_node());
            root.spawn((
                Node {
                    max_width: px(640),
                    margin: UiRect::all(px(16)),
                    padding: UiRect::axes(px(20), px(14)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(16),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(PANEL_COLOR),
            ))
            .with_children(|panel| {
                let text = panel
                    .spawn((
                        StatusText,
                        copyable_text(
                            LOADING_TEXT,
                            TextFont::from_font_size(22.0),
                            TextColor(TEXT_COLOR),
                        ),
                    ))
                    .id();
                panel
                    .spawn((StatusCopyButton, copy_button(text)))
                    .entry::<Node>()
                    .and_modify(|mut node| {
                        node.align_self = AlignSelf::FlexEnd;
                        node.display = Display::None;
                    });
            });
        });
}

fn show_status(
    status: Res<GlobeRenderStatus>,
    data: Option<Res<GlobeData>>,
    progress: Option<Res<GlobeFrameLoadProgress>>,
    mut overlays: Query<&mut Node, With<StatusOverlay>>,
    mut buttons: Query<&mut Node, (With<StatusCopyButton>, Without<StatusOverlay>)>,
    mut texts: Query<(Entity, &mut EditableText, &mut TextColor), With<StatusText>>,
    focus: Option<ResMut<InputFocus>>,
) {
    if !status.is_changed()
        && !data.as_ref().is_some_and(|data| data.is_added())
        && !progress.as_ref().is_some_and(|p| p.is_changed())
    {
        return;
    }
    let loading_progress = progress
        .as_deref()
        .filter(|p| *status == GlobeRenderStatus::LoadingData && data.is_none() && p.total > 0);
    let message = if let Some(p) = loading_progress {
        Some(loading_progress_text(p.loaded, p.total))
    } else if *status == GlobeRenderStatus::LoadingData && data.is_some() {
        Some(BUILDING_PLATES_TEXT.to_string())
    } else {
        status_message(&status)
    };
    #[cfg(target_arch = "wasm32")]
    {
        #[wasm_bindgen::prelude::wasm_bindgen(module = "/src/web_startup.js")]
        extern "C" {
            #[wasm_bindgen::prelude::wasm_bindgen(js_name = updateGlobeStartup)]
            fn update_globe_startup(message: &str, loaded: usize, total: usize);
            #[wasm_bindgen::prelude::wasm_bindgen(js_name = stopStartup)]
            fn stop_startup();
            #[wasm_bindgen::prelude::wasm_bindgen(js_name = showGlobe)]
            fn show_globe();
        }
        match (message.as_deref(), &*status) {
            (_, GlobeRenderStatus::Failed(_)) => stop_startup(),
            (None, _) => show_globe(),
            (Some(text), _) => {
                let (loaded, total) = loading_progress.map_or((0, 0), |p| (p.loaded, p.total));
                update_globe_startup(text, loaded, total);
            }
        }
    }
    let display = if message.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut overlays {
        node.display = display;
    }
    // A text clicked while shown keeps the keyboard (and so the flight keys) until focus
    // moves; a hidden one gives it back.
    if display == Display::None
        && let Some(mut focus) = focus
        && focus.get().is_some_and(|entity| texts.contains(entity))
    {
        focus.clear();
    }
    let failed = matches!(*status, GlobeRenderStatus::Failed(_));
    for mut node in &mut buttons {
        node.display = if failed { Display::Flex } else { Display::None };
    }
    if let Some(message) = message {
        let color = if failed { FAILED_COLOR } else { TEXT_COLOR };
        for (_, mut text, mut text_color) in &mut texts {
            set_copyable_text(&mut text, &message);
            text_color.0 = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::input_focus::InputFocus;

    use super::super::copyable::CopyButton;
    use super::*;
    use crate::scene::CopyableMessage;

    /// The overlay brings the copyable-message systems (sizing, label revert, clipboard) with
    /// it, so an app that adds only the status plugin still has them.
    #[test]
    fn the_status_plugin_adds_the_copyable_plugin() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatusUiPlugin));
        assert!(app.is_plugin_added::<super::super::copyable::CopyableUiPlugin>());
    }

    #[test]
    fn messages_follow_the_render_status() {
        assert_eq!(
            status_message(&GlobeRenderStatus::LoadingData).as_deref(),
            Some(LOADING_TEXT)
        );
        assert_eq!(
            status_message(&GlobeRenderStatus::SettingUpScene).as_deref(),
            Some("Setting up the globe scene...")
        );
        assert_eq!(
            status_message(&GlobeRenderStatus::PreparingGpu).as_deref(),
            Some("Preparing graphics...")
        );
        assert_eq!(
            status_message(&GlobeRenderStatus::Interactive { first_frame: 9 }),
            None
        );
        let failed = status_message(&GlobeRenderStatus::Failed("no adapter".into())).unwrap();
        assert!(failed.contains("could not show the globe") && failed.contains("no adapter"));
    }

    #[test]
    fn overlay_updates_as_globe_files_load() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<GlobeFrameLoadProgress>()
            .add_plugins(StatusUiPlugin);
        let text = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&EditableText, With<StatusText>>()
                .single(app.world())
                .unwrap()
                .value()
                .to_string()
        };

        app.update();
        assert_eq!(text(&mut app), LOADING_TEXT);

        for loaded in [0, 1, 2] {
            *app.world_mut().resource_mut::<GlobeFrameLoadProgress>() =
                GlobeFrameLoadProgress { loaded, total: 3 };
            app.update();
            assert_eq!(
                text(&mut app),
                format!("{LOADING_TEXT}\n{loaded} of 3 globe files loaded")
            );
        }
    }

    /// The failure message is a copyable message with a Copy button; the loading lines have no
    /// button (copying "Loading Earth's history..." is pointless).
    #[test]
    fn the_failure_message_is_copyable() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(StatusUiPlugin);
        let shown = |app: &mut App| {
            let world = app.world_mut();
            let text = world
                .query_filtered::<&EditableText, (With<StatusText>, With<CopyableMessage>)>()
                .single(world)
                .unwrap()
                .value()
                .to_string();
            let button = world
                .query_filtered::<&Node, With<CopyButton>>()
                .single(world)
                .unwrap()
                .display;
            (text, button != Display::None)
        };

        app.update();
        assert_eq!(shown(&mut app), (LOADING_TEXT.to_string(), false));

        let failed = GlobeRenderStatus::Failed("data/globe/manifest.json not found".into());
        let message = status_message(&failed).unwrap();
        *app.world_mut().resource_mut::<GlobeRenderStatus>() = failed;
        app.update();
        assert_eq!(shown(&mut app), (message, true));

        *app.world_mut().resource_mut::<GlobeRenderStatus>() = GlobeRenderStatus::LoadingData;
        app.update();
        assert_eq!(shown(&mut app), (LOADING_TEXT.to_string(), false));
    }

    /// A text clicked during loading has the keyboard; when the overlay hides, the focus goes
    /// back, or the hidden text would keep the flight keys.
    #[test]
    fn hiding_the_overlay_gives_the_focus_back() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatusUiPlugin)
            .init_resource::<InputFocus>();
        app.update();
        let text = app
            .world_mut()
            .query_filtered::<Entity, With<StatusText>>()
            .single(app.world())
            .unwrap();
        app.insert_resource(InputFocus::from_entity(text));
        *app.world_mut().resource_mut::<GlobeRenderStatus>() = GlobeRenderStatus::PreparingGpu;
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(text));
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 3 };
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), None);
    }

    #[test]
    fn overlay_stays_until_the_first_interactive_frame() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(StatusUiPlugin);
        let display = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Node, With<StatusOverlay>>()
                .single(app.world())
                .unwrap()
                .display
        };
        app.update();
        assert_eq!(display(&mut app), Display::Flex);
        *app.world_mut().resource_mut::<GlobeRenderStatus>() = GlobeRenderStatus::PreparingGpu;
        app.update();
        assert_eq!(display(&mut app), Display::Flex);
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 3 };
        app.update();
        assert_eq!(display(&mut app), Display::None);
    }
}
