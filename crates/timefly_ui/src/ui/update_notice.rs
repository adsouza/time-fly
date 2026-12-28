//! The offer of a new version (owner, 2026-12-28) in the Mac app ([`timefly_shell::updates`]): a line in
//! the HUD's column with what a click does and how big the download is, and `Later`, which hides it
//! until the next launch. Once taken up it says how far the update is, until the game restarts.
use bevy::prelude::*;

use super::altitude::{HudColumn, spawn_altitude};
use super::position::spawn_position;
use super::{BlocksCamera, PANEL_COLOR, TEXT_COLOR};
use crate::scene::fonts::FontRole;
use timefly_shell::updates::{AppUpdate, UpdateStage};

const FONT_PX: f32 = 14.0;
const LATER: &str = "Later";
/// Behind what can be clicked.
const BUTTON_COLOR: Color = Color::srgba(0.24, 0.36, 0.52, 0.9);

/// What the notice says at `stage`, if it shows then.
pub fn text(stage: UpdateStage) -> Option<String> {
    Some(match stage {
        UpdateStage::None => return None,
        UpdateStage::Offered { bytes } => {
            let mb = bytes.div_ceil(1_000_000);
            format!("New version: update and restart ({mb} MB)")
        }
        UpdateStage::Downloading(percent) => format!("Downloading the new version: {percent}%"),
        UpdateStage::Unpacking => "Unpacking the new version\u{2026}".into(),
        UpdateStage::Ready => "Restarting\u{2026}".into(),
        UpdateStage::Failed => "The update did not work: try again".into(),
    })
}

/// Everything the notice can read, but for its numbers.
pub fn words() -> impl Iterator<Item = String> {
    [
        UpdateStage::Offered { bytes: 1 },
        UpdateStage::Downloading(100),
        UpdateStage::Unpacking,
        UpdateStage::Ready,
        UpdateStage::Failed,
    ]
    .into_iter()
    .filter_map(text)
    .chain([LATER.into()])
}

#[derive(Component)]
struct UpdateNotice;

#[derive(Component)]
struct UpdateButton;

#[derive(Component)]
struct LaterButton;

/// The notice, in a game that can be updated.
pub(super) struct UpdateNoticePlugin;

impl Plugin for UpdateNoticePlugin {
    #[tracing::instrument(name = "UpdateNoticePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            spawn_notice
                .after(spawn_altitude)
                .after(spawn_position)
                .before(super::minimap::spawn_minimap)
                .run_if(resource_exists::<AppUpdate>),
        )
        .add_systems(Update, show_notice.run_if(resource_exists::<AppUpdate>));
    }
}

fn spawn_notice(mut commands: Commands, column: Single<Entity, With<HudColumn>>) {
    let button = |text: &str| {
        (
            Text::new(text),
            FontRole::Ui.text_font(FONT_PX),
            TextColor(TEXT_COLOR),
            TextLayout::no_wrap(),
            Node {
                padding: UiRect::axes(px(8), px(3)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
        )
    };
    let notice = commands
        .spawn((
            Name::new("Update notice"),
            UpdateNotice,
            BlocksCamera,
            Node {
                display: Display::None,
                padding: UiRect::all(px(4)),
                column_gap: px(4),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
        ))
        .with_children(|notice| {
            notice
                .spawn((UpdateButton, button(""), BackgroundColor(BUTTON_COLOR)))
                .observe(|_: On<PointerClick>, update: Res<AppUpdate>| update.accept());
            notice
                .spawn((LaterButton, button(LATER)))
                .observe(|_: On<PointerClick>, update: Res<AppUpdate>| update.later());
        })
        .id();
    commands.entity(*column).add_child(notice);
}

type Only<T, A, B> = (With<T>, Without<A>, Without<B>);

fn show_notice(
    update: Res<AppUpdate>,
    mut shown: Local<UpdateStage>,
    mut notice: Single<&mut Node, Only<UpdateNotice, UpdateButton, LaterButton>>,
    mut button: Single<(&mut Text, &mut BackgroundColor), With<UpdateButton>>,
    mut later: Single<&mut Node, Only<LaterButton, UpdateNotice, UpdateButton>>,
) {
    let stage = update.stage();
    if *shown == stage {
        return;
    }
    *shown = stage;
    let display = |on: bool| if on { Display::Flex } else { Display::None };
    let says = text(stage);
    notice.display = display(says.is_some());
    later.display = display(stage.is_open());
    let (text, color) = &mut *button;
    text.0 = says.unwrap_or_default();
    color.0 = if stage.is_open() {
        BUTTON_COLOR
    } else {
        Color::NONE
    };
}

#[cfg(test)]
#[path = "tests/update_notice.rs"]
mod tests;
