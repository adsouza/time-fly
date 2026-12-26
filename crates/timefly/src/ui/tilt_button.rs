//! `Enable tilt to steer` (owner, 2026-12-24): the phones' button, at the top centre while the
//! screen is wider than tall, that lets tipping the phone steer the fly (`crate::flight_input`).
//! Off until it is tapped, and a second tap stops it. However the phone is held as it starts is
//! level. Held upright the phone steers nothing, until it is turned back.
//!
//! It shows with the other touch controls, where the browser may know how the phone is held. A
//! toast says why nothing happened if the browser refuses, or if the device never says.
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::altitude::HudColumn;
use super::bug_shot::ShotToast;
use super::climb_buttons::{PILL_HEIGHT_PX, REACH_PX, TouchControls, set_display};
use super::hud_rows::{HudRow, PLACE_WIDTH_PX, laid_rect};
use super::key_strip::KeyStrip;
use super::sound_panel::{self, TOP_PX};
use super::{BlocksCamera, HUD_READOUT_COLOR, TEXT_COLOR};
use crate::device_tilt::{Tilt, TiltSensor, is_sideways};
use crate::scene::fonts::FontRole;

/// As wide as either of its texts needs.
pub(super) const WIDTH_PX: f32 = 150.0;
const FONT_PX: f32 = 13.0;
/// The least there is between the button and the HUD's column.
const GAP_PX: f32 = 4.0;
/// A device that has said nothing for this long (s) has no such sensor.
const SILENT_S: f64 = 2.0;

/// Owner, 2026-12-24.
const ENABLE: &str = "Enable tilt to steer";
const DISABLE: &str = "Disable tilt to steer";
const DENIED_TEXT: &str =
    "The browser did not allow it: allow motion sensors for this site, then try again";
pub(super) const MISSING_TEXT: &str = "Your device does not say how it is held";
/// Everything the button and its toasts can read.
#[cfg(test)]
pub(super) const WORDS: [&str; 4] = [ENABLE, DISABLE, DENIED_TEXT, MISSING_TEXT];

#[derive(Component)]
pub(super) struct TiltButton;

#[derive(Component)]
pub(super) struct TiltWord;

/// The button, where the browser may know how the phone is held.
pub(super) struct TiltButtonPlugin {
    pub(super) button: bool,
}

impl Plugin for TiltButtonPlugin {
    #[tracing::instrument(name = "TiltButtonPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if !self.button {
            return;
        }
        app.init_resource::<TiltSensor>()
            .add_systems(Startup, spawn_button)
            .add_systems(Update, give_up)
            .add_systems(
                PostUpdate,
                (show_button, place_button).before(bevy::ui::UiSystems::Prepare),
            );
    }
}

fn spawn_button(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Tilt button"),
            TiltButton,
            BlocksCamera,
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP_PX - REACH_PX.y),
                padding: UiRect::axes(px(REACH_PX.x), px(REACH_PX.y)),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(10),
        ))
        .with_children(|b| {
            b.spawn((
                Node {
                    width: px(WIDTH_PX),
                    height: px(PILL_HEIGHT_PX),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(PILL_HEIGHT_PX / 2.0)),
                    ..default()
                },
                BackgroundColor(HUD_READOUT_COLOR),
                Pickable::IGNORE,
            ))
            .with_children(|b| {
                b.spawn((
                    TiltWord,
                    Text::new(ENABLE),
                    FontRole::Ui.text_font(FONT_PX),
                    TextColor(TEXT_COLOR),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        })
        .observe(|_: On<PointerClick>, mut sensor: ResMut<TiltSensor>| {
            if sensor.tilt().is_some() {
                sensor.stop();
            } else {
                sensor.start();
            }
        });
}

/// Switches off, and says why, once it is clear that nothing will come.
fn give_up(
    mut sensor: ResMut<TiltSensor>,
    mut toast: ResMut<ShotToast>,
    mut silent_since: Local<Option<f64>>,
    time: Res<Time<Real>>,
) {
    let now_s = time.elapsed_secs_f64();
    let text = match sensor.tilt() {
        Some(Tilt::Denied) => DENIED_TEXT,
        Some(Tilt::Listening(None)) if now_s - *silent_since.get_or_insert(now_s) >= SILENT_S => {
            MISSING_TEXT
        }
        Some(Tilt::Listening(None)) => return,
        _ => {
            *silent_since = None;
            return;
        }
    };
    *silent_since = None;
    warn!("not steering by tilt: {text}");
    sensor.stop();
    toast.show(text.to_string(), now_s);
}

type ButtonNode = (With<TiltButton>, Without<HudColumn>, Without<KeyStrip>);

/// Shows the button with the other touch controls, and for as long as the phone steers, but only
/// while it is held sideways.
fn show_button(
    touch: TouchControls,
    window: Query<&Window, With<PrimaryWindow>>,
    sensor: Res<TiltSensor>,
    mut button: Single<&mut Node, ButtonNode>,
    mut word: Single<&mut Text, With<TiltWord>>,
) {
    let on = sensor.tilt().is_some();
    let sideways = window.single().is_ok_and(is_sideways);
    set_display(&mut button, sideways && (touch.show() || on));
    let reads = if on { DISABLE } else { ENABLE };
    if word.0 != reads {
        word.0 = reads.to_string();
    }
}

/// At the top centre, or beside the column where that reaches this button or the loudspeaker under
/// the middle of it (`super::sound_panel`).
fn place_button(
    window: Query<&Window, With<PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    column: Query<&Children, With<HudColumn>>,
    lines: Query<(&ComputedNode, &UiGlobalTransform, Option<&HudRow>)>,
    mut button: Single<&mut Node, ButtonNode>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let width = window.width() / super::hud_scale::ui_scale_factor(scale.as_deref());
    let ends = TOP_PX + PILL_HEIGHT_PX;
    let sound = ends + sound_panel::GAP_PX;
    let sound = sound..sound + PILL_HEIGHT_PX;
    // The lines as last laid out.
    let least = column
        .iter()
        .flatten()
        .filter_map(|line| lines.get(*line).ok())
        .map(|(laid, at, row)| {
            let mut line = laid_rect(laid, at);
            // As wide as it gets, or the button would move as the fly does.
            if row == Some(&HudRow::Place) {
                line.max.x = line.max.x.max(line.min.x + PLACE_WIDTH_PX);
            }
            line
        })
        .filter(|line| !line.is_empty())
        .map(|line| {
            if line.min.y < ends {
                line.max.x + GAP_PX
            } else if line.min.y < sound.end && line.max.y > sound.start {
                line.max.x + GAP_PX - (WIDTH_PX - sound_panel::BUTTON_WIDTH_PX) * 0.5
            } else {
                0.0
            }
        })
        .fold(0.0, f32::max);
    let pill = ((width - WIDTH_PX) * 0.5).max(least);
    let left = px(pill - REACH_PX.x);
    if button.left != left {
        button.left = left;
    }
}
