//! Reports data loading and globe preparation until the first interactive frame, or shows
//! what went wrong if the data fails to load or the renderer cannot start.
//!
//! The lines keep their three dots (not an ellipsis), as they read before the embedded fonts.

use bevy::prelude::*;
use bevy::ui::UiSystems;

use super::{PANEL_COLOR, TEXT_COLOR};
use crate::data::{GlobeData, GlobeFrameLoadProgress};
use crate::globe::GlobeRenderStatus;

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

pub struct StatusUiPlugin;

impl Plugin for StatusUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GlobeRenderStatus>()
            .add_systems(Startup, spawn_status)
            // Render the new message after the load poll, before scene construction next frame.
            .add_systems(PostUpdate, show_status.before(UiSystems::Prepare));
    }
}

fn spawn_status(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Status"),
            StatusOverlay,
            GlobalZIndex(200),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(BACKDROP),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    max_width: px(640),
                    margin: UiRect::all(px(16)),
                    padding: UiRect::axes(px(20), px(14)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(PANEL_COLOR),
            ))
            .with_children(|panel| {
                panel.spawn((
                    StatusText,
                    Text::new(LOADING_TEXT),
                    TextFont::from_font_size(22.0),
                    TextColor(TEXT_COLOR),
                ));
            });
        });
}

fn show_status(
    status: Res<GlobeRenderStatus>,
    data: Option<Res<GlobeData>>,
    progress: Option<Res<GlobeFrameLoadProgress>>,
    mut overlays: Query<&mut Node, With<StatusOverlay>>,
    mut texts: Query<(&mut Text, &mut TextColor), With<StatusText>>,
) {
    if !status.is_changed()
        && !data.as_ref().is_some_and(|data| data.is_added())
        && !progress.as_ref().is_some_and(|p| p.is_changed())
    {
        return;
    }
    let message = match (&*status, data.is_some(), progress.as_deref()) {
        (GlobeRenderStatus::LoadingData, true, _) => Some(BUILDING_PLATES_TEXT.to_string()),
        (GlobeRenderStatus::LoadingData, false, Some(p)) if p.total > 0 => {
            Some(loading_progress_text(p.loaded, p.total))
        }
        _ => status_message(&status),
    };
    let display = if message.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut overlays {
        node.display = display;
    }
    if let Some(message) = message {
        let color = if matches!(*status, GlobeRenderStatus::Failed(_)) {
            FAILED_COLOR
        } else {
            TEXT_COLOR
        };
        for (mut text, mut text_color) in &mut texts {
            text.0.clone_from(&message);
            text_color.0 = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                .query_filtered::<&Text, With<StatusText>>()
                .single(app.world())
                .unwrap()
                .0
                .clone()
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
