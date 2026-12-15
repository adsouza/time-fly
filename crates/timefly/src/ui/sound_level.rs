//! The sound level, shown for a moment at the top centre after `M`, `-` or `=` (sound plan D6):
//! "Sound 70%" or "Sound off"; after `N`, "Ambient sound off" or "Ambient sound on". Nothing
//! shows when the launch makes no sound.
use bevy::prelude::*;

use super::{PANEL_COLOR, TEXT_COLOR};
use crate::audio::SoundSettings;

/// How long the level shows after a key (real seconds).
const SHOWN_S: f64 = 1.6;

/// Top of the level's panel (logical pixels).
const TOP_PX: f32 = 54.0;

#[derive(Component)]
struct SoundLevelRoot;

#[derive(Component)]
struct SoundLevelText;

/// When the level was last changed by a key (real seconds).
#[derive(Resource, Default)]
struct ShownAt(Option<f64>);

pub(super) struct SoundLevelPlugin;

impl Plugin for SoundLevelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShownAt>()
            .add_systems(Startup, spawn)
            .add_systems(PostUpdate, show);
    }
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Name::new("Sound level"),
        SoundLevelRoot,
        GlobalZIndex(1),
        Node {
            position_type: PositionType::Absolute,
            top: px(TOP_PX),
            left: px(0),
            right: px(0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        children![(
            SoundLevelText,
            Text::default(),
            TextFont::from_font_size(13.0),
            TextColor(TEXT_COLOR),
            Node {
                padding: UiRect::axes(px(10), px(5)),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
            Pickable::IGNORE,
        )],
    ));
}

fn show(
    settings: Option<Res<SoundSettings>>,
    time: Res<Time<Real>>,
    mut before: Local<Option<SoundSettings>>,
    mut shown_at: ResMut<ShownAt>,
    mut text: Query<&mut Text, With<SoundLevelText>>,
    mut root: Query<&mut Visibility, With<SoundLevelRoot>>,
) {
    let now = time.elapsed_secs_f64();
    if let Some(settings) = &settings
        && settings.is_changed()
        && !settings.is_added()
    {
        shown_at.0 = Some(now);
        for mut text in &mut text {
            text.0 = settings.change_label(*before);
        }
    }
    *before = settings.map(|s| *s);
    let visible = shown_at.0.is_some_and(|at| now - at < SHOWN_S);
    for mut visibility in &mut root {
        visibility.set_if_neq(if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}
