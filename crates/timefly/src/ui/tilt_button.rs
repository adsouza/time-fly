//! `Tilt to steer` (owner, 2026-12-24): the phones' button, under the readouts at the top right,
//! that lets tipping the phone steer the fly (`crate::flight_input`). Off until it is tapped, and
//! a second tap stops it. However the phone is held as it starts is level.
//!
//! It shows with the other touch controls, where the browser may know how the phone is held. A
//! toast says why nothing happened if the browser refuses, or if the device never says.
use bevy::prelude::*;

use super::bug_shot::ShotToast;
use super::climb_buttons::{PILL_HEIGHT_PX, REACH_PX, STOP_PX, TouchControls, set_display};
use super::fps::{READOUTS_END_PX, STATUS_TOP_PX, STATUS_WIDTH_PX};
use super::key_strip::KeyStrip;
use super::{BlocksCamera, GUTTER_PX, HUD_READOUT_COLOR, TEXT_COLOR};
use crate::device_tilt::{Tilt, TiltSensor};
use crate::scene::fonts::FontRole;

/// As wide as either of its words needs.
const WIDTH_PX: f32 = 112.0;
const FONT_PX: f32 = 13.0;
/// The least there is between the button and what is next to it.
const GAP_PX: f32 = 4.0;
/// A device that has said nothing for this long (s) has no such sensor.
const SILENT_S: f64 = 2.0;

const START: &str = "Tilt to steer";
const STOP: &str = "Stop tilting";
const DENIED_TEXT: &str =
    "The browser did not allow it: allow motion sensors for this site, then try again";
pub(super) const MISSING_TEXT: &str = "Your device does not say how it is held";
/// Everything the button and its toasts can read.
#[cfg(test)]
pub(super) const WORDS: [&str; 4] = [START, STOP, DENIED_TEXT, MISSING_TEXT];

#[derive(Component)]
pub(super) struct TiltButton;

#[derive(Component)]
pub(super) struct TiltWord;

/// The square that shows while the phone steers.
#[derive(Component)]
struct StopSign;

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
                (show_button, keep_off_the_strip).before(bevy::ui::UiSystems::Prepare),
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
                    column_gap: px(6),
                    border_radius: BorderRadius::all(px(PILL_HEIGHT_PX / 2.0)),
                    ..default()
                },
                BackgroundColor(HUD_READOUT_COLOR),
                Pickable::IGNORE,
            ))
            .with_children(|b| {
                b.spawn((
                    StopSign,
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
                    TiltWord,
                    Text::new(START),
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

type ButtonNode = (With<TiltButton>, Without<StopSign>, Without<KeyStrip>);

/// Shows the button with the other touch controls, and for as long as the phone steers.
fn show_button(
    touch: TouchControls,
    sensor: Res<TiltSensor>,
    mut button: Single<&mut Node, ButtonNode>,
    mut sign: Single<&mut Node, (With<StopSign>, Without<KeyStrip>)>,
    mut word: Single<&mut Text, With<TiltWord>>,
) {
    let on = sensor.tilt().is_some();
    set_display(&mut button, touch.show() || on);
    set_display(&mut sign, on);
    let reads = if on { STOP } else { START };
    if word.0 != reads {
        word.0 = reads.to_string();
    }
}

/// On a screen too short for it between the readouts and the strip, the button goes beside the
/// readouts instead.
fn keep_off_the_strip(
    strip: Query<(&Node, &ComputedNode, &UiGlobalTransform), With<KeyStrip>>,
    mut button: Single<&mut Node, ButtonNode>,
) {
    // The strip as last laid out.
    let blocked = strip.iter().any(|(node, laid, at)| {
        let top = (at.translation.y - laid.size.y * 0.5) * laid.inverse_scale_factor;
        node.display != Display::None
            && laid.size.y > 0.0
            && top < READOUTS_END_PX + PILL_HEIGHT_PX + GAP_PX
    });
    let (top, right) = if blocked {
        (STATUS_TOP_PX, GUTTER_PX + STATUS_WIDTH_PX + GAP_PX)
    } else {
        (READOUTS_END_PX, GUTTER_PX)
    };
    let at = (px(top - REACH_PX.y), px(right - REACH_PX.x));
    if (button.top, button.right) != at {
        (button.top, button.right) = at;
    }
}
