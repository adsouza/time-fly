//! The touchscreens' `Descend` button (owner, 2026-12-24), at the middle of the right edge, under
//! the thumb: one tap and the fly goes down by itself to about 50 m above the ground
//! ([`AutoDescent`]). While it does, the button reads `Stop`.
//!
//! It shows with the key strip's gestures: once the last input was a touch, wherever the strip
//! itself shows, and while there is a descent to offer or to stop.
use bevy::prelude::*;

use super::key_strip::{InputKind, KeyStrip, LastInput};
use super::throttle::{Direction, chevron};
use super::{BlocksCamera, GUTTER_PX, PANEL_COLOR, TEXT_COLOR};
use crate::flight_input::AutoDescent;
use crate::scene::fonts::FontRole;
use crate::session::snapshot::ShotRestore;

/// The button's size (px): room for a thumb, and for either word.
const BUTTON_PX: Vec2 = Vec2::new(104.0, 48.0);
const CHEVRON_PX: f32 = 9.0;
/// The square that says stop.
const STOP_PX: f32 = 11.0;
const FONT_PX: f32 = 16.0;

pub(super) const DESCEND_TEXT: &str = "Descend";
pub(super) const STOP_TEXT: &str = "Stop";

#[derive(Component)]
pub(super) struct DescendButton;

#[derive(Component)]
pub(super) struct DescendWord;

/// The button's sign, by whether it shows while the fly descends.
#[derive(Component)]
struct Sign {
    descending: bool,
}

pub(super) struct DescendPlugin;

impl Plugin for DescendPlugin {
    #[tracing::instrument(name = "DescendPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<AutoDescent>()
            .add_systems(Startup, spawn_button)
            .add_systems(
                Update,
                yield_to_restore.run_if(resource_exists::<ShotRestore>),
            )
            .add_systems(PostUpdate, show_button.before(bevy::ui::UiSystems::Prepare));
    }
}

fn spawn_button(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Descend button"),
            DescendButton,
            BlocksCamera,
            Node {
                position_type: PositionType::Absolute,
                right: px(GUTTER_PX),
                top: percent(50),
                margin: UiRect::top(px(-BUTTON_PX.y / 2.0)),
                width: px(BUTTON_PX.x),
                height: px(BUTTON_PX.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(8),
                border_radius: BorderRadius::all(px(BUTTON_PX.y / 2.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
        ))
        .with_children(|b| {
            b.spawn((
                Sign { descending: false },
                Node {
                    // The chevron is the lower half of its turned box.
                    margin: UiRect::bottom(px(CHEVRON_PX * 0.5)),
                    ..default()
                },
                Pickable::IGNORE,
                children![chevron(Direction::Down, CHEVRON_PX, TEXT_COLOR)],
            ));
            b.spawn((
                Sign { descending: true },
                Node {
                    width: px(STOP_PX),
                    height: px(STOP_PX),
                    border_radius: BorderRadius::all(px(2)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(TEXT_COLOR),
                Pickable::IGNORE,
            ));
            b.spawn((
                DescendWord,
                Text::new(DESCEND_TEXT),
                FontRole::Ui.text_font(FONT_PX),
                TextColor(TEXT_COLOR),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        })
        .observe(|_: On<PointerClick>, mut descent: ResMut<AutoDescent>| descent.toggle());
}

/// A flight to a saved, shared or own place has a height of its own to arrive at.
fn yield_to_restore(restore: Res<ShotRestore>, mut descent: ResMut<AutoDescent>) {
    if descent.on() && restore.restoring() {
        descent.stop();
    }
}

fn set_display(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

type ButtonNode = (With<DescendButton>, Without<Sign>, Without<KeyStrip>);

fn show_button(
    descent: Res<AutoDescent>,
    last: Option<Res<LastInput>>,
    restore: Option<Res<ShotRestore>>,
    strip: Query<&Node, With<KeyStrip>>,
    mut button: Single<&mut Node, ButtonNode>,
    mut signs: Query<(&Sign, &mut Node), Without<KeyStrip>>,
    mut word: Single<&mut Text, With<DescendWord>>,
) {
    let touch = last.is_some_and(|l| l.0 == InputKind::Touch);
    let strip_shows = strip.iter().any(|n| n.display != Display::None);
    let restoring = restore.is_some_and(|r| r.restoring());
    let on = descent.on();
    let shown = touch && strip_shows && !restoring && (on || descent.offered());
    set_display(&mut button, shown);
    for (sign, mut node) in &mut signs {
        set_display(&mut node, sign.descending == on);
    }
    let text = if on { STOP_TEXT } else { DESCEND_TEXT };
    if word.0 != text {
        word.0 = text.to_string();
    }
}
