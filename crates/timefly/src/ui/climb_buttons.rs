//! The touchscreens' `Ascend` and `Descend` buttons (owner, 2026-12-24), right above and below
//! the `Climb` line in the HUD's column. A quick tap, and the fly goes up or down by itself
//! ([`AutoClimb`]) while that button reads `Stop`; held, it goes for as long as the button is held.
//! Right on the water `Descend` reads `Plunge`, and right under it `Ascend` reads `Surface`.
//!
//! They show with the key strip's gestures: once the last input was a touch, wherever the strip
//! itself shows. A button with nowhere to go (on the ground, over the globe at its farthest, while
//! the clouds hold the fly) fades and does nothing, and so do both on the way to a double-tapped
//! place, where a touch on them ends the flight as one anywhere else does.
use bevy::ecs::system::SystemParam;
use bevy::picking::pointer::{PointerId, PointerPressState};
use bevy::prelude::*;

use super::altitude::HudColumn;
use super::key_strip::{InputKind, KeyStrip, LastInput};
use super::position::spawn_position;
use super::throttle::{Direction, ThrottleKind, ThrottleRow, chevron};
use super::{BlocksCamera, GUTTER_PX, HUD_READOUT_COLOR, TEXT_COLOR};
use crate::application::dive::DiveState;
use crate::flight_input::{AutoClimb, Way};
use crate::scene::fonts::FontRole;
use crate::session::snapshot::ShotRestore;

/// What a button covers of the world (px): no more than its words need, on a small screen (owner,
/// 2026-12-24)...
const PILL_PX: Vec2 = Vec2::new(80.0, PILL_HEIGHT_PX);
pub(super) const PILL_HEIGHT_PX: f32 = 28.0;
/// ...and the room round it that takes a tap, for a thumb. Above and below it reaches over the
/// column's lines, which take none.
pub(super) const REACH_PX: Vec2 = Vec2::new(8.0, 8.0);
const CHEVRON_PX: f32 = 7.0;
/// The least there is between the column and the strip.
const GAP_PX: f32 = 4.0;
/// The square that says stop.
pub(super) const STOP_PX: f32 = 9.0;
const FONT_PX: f32 = 13.0;
/// A button let go within this long (s) was tapped, not held.
const TAP_S: f64 = 0.4;
/// A button fades out and in over this long (s)...
const FADE_S: f32 = 0.3;
/// ...to this opacity.
pub(super) const FADED: f32 = 0.3;

const ASCEND: &str = "Ascend";
const DESCEND: &str = "Descend";
/// Owner, 2026-12-24.
const PLUNGE: &str = "Plunge";
const SURFACE: &str = "Surface";
const STOP: &str = "Stop";
/// Everything a button can read.
#[cfg(test)]
pub(super) const WORDS: [&str; 5] = [ASCEND, DESCEND, PLUNGE, SURFACE, STOP];

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(super) struct ClimbButton {
    pub(super) way: Way,
    /// 1, or less while it has nowhere to go.
    pub(super) opacity: f32,
    /// What holds it down, and since when (s).
    press: Option<(PointerId, f64)>,
}

/// What shows of a button.
#[derive(Component)]
pub(super) struct Pill;

/// A part of the button for `way`, whose colour fades with it from `base`.
#[derive(Component)]
pub(super) struct Part {
    pub(super) way: Way,
    paint: Paint,
    base: Color,
}

/// Which of a node's colours its [`Part`] is.
#[derive(Clone, Copy)]
enum Paint {
    Fill,
    Stroke,
    Text,
}

#[derive(Component)]
pub(super) struct ClimbWord(pub(super) Way);

/// A button's sign, by whether it shows while the fly goes that way.
#[derive(Component)]
struct Sign {
    way: Way,
    going: bool,
}

pub(super) struct ClimbButtonsPlugin;

impl Plugin for ClimbButtonsPlugin {
    #[tracing::instrument(name = "ClimbButtonsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<AutoClimb>()
            .add_systems(Startup, spawn_buttons.after(spawn_position))
            .add_systems(
                Update,
                (
                    let_go,
                    yield_to_restore.run_if(resource_exists::<ShotRestore>),
                ),
            )
            .add_systems(
                PostUpdate,
                (show_buttons, fade_buttons, keep_off_the_strip)
                    .before(bevy::ui::UiSystems::Prepare),
            );
    }
}

fn spawn_buttons(
    mut commands: Commands,
    column: Single<(Entity, &Children), With<HudColumn>>,
    lines: Query<&ThrottleKind, With<ThrottleRow>>,
) {
    let (column, rows) = *column;
    let climb = rows
        .iter()
        .position(|row| lines.get(row) == Ok(&ThrottleKind::Climb))
        .unwrap_or(rows.len());
    let above = spawn_button(&mut commands, Way::Up, "Ascend button");
    let below = spawn_button(&mut commands, Way::Down, "Descend button");
    commands
        .entity(column)
        .insert_child(climb, above)
        .insert_child(climb + 2, below);
}

fn spawn_button(commands: &mut Commands, way: Way, name: &'static str) -> Entity {
    let part = |paint, base| Part { way, paint, base };
    // A chevron is one half of its turned box.
    let (direction, margin) = match way {
        Way::Up => (Direction::Up, UiRect::top(px(CHEVRON_PX * 0.5))),
        Way::Down => (Direction::Down, UiRect::bottom(px(CHEVRON_PX * 0.5))),
    };
    commands
        .spawn((
            Name::new(name),
            ClimbButton {
                way,
                opacity: 1.0,
                press: None,
            },
            BlocksCamera,
            Pickable::default(),
            Node {
                padding: UiRect::axes(px(REACH_PX.x), px(REACH_PX.y)),
                // What shows of the button lines up with the column.
                margin: UiRect::axes(px(-REACH_PX.x), px(-REACH_PX.y)),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|b| {
            b.spawn((
                Pill,
                part(Paint::Fill, HUD_READOUT_COLOR),
                Node {
                    width: px(PILL_PX.x),
                    height: px(PILL_PX.y),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: px(6),
                    border_radius: BorderRadius::all(px(PILL_PX.y / 2.0)),
                    ..default()
                },
                BackgroundColor(HUD_READOUT_COLOR),
                Pickable::IGNORE,
            ))
            .with_children(|b| {
                b.spawn((
                    Sign { way, going: false },
                    Node {
                        margin,
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![(
                        chevron(direction, CHEVRON_PX, TEXT_COLOR),
                        part(Paint::Stroke, TEXT_COLOR)
                    )],
                ));
                b.spawn((
                    Sign { way, going: true },
                    part(Paint::Fill, TEXT_COLOR),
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
                    ClimbWord(way),
                    part(Paint::Text, TEXT_COLOR),
                    Text::new(word(way, false, None)),
                    FontRole::Ui.text_font(FONT_PX),
                    TextColor(TEXT_COLOR),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        })
        .observe(
            |on: On<PointerPress>,
             time: Res<Time<Real>>,
             mut climb: ResMut<AutoClimb>,
             mut buttons: Query<&mut ClimbButton>| {
                if let Ok(mut button) = buttons.get_mut(on.event_target()) {
                    climb.press(button.way);
                    button.press = Some((on.pointer.id, time.elapsed_secs_f64()));
                }
            },
        )
        .id()
}

/// Tells the climb that a button came up, wherever the finger went meanwhile.
fn let_go(
    time: Res<Time<Real>>,
    pointers: Query<(&PointerId, &PointerPressState)>,
    mut climb: ResMut<AutoClimb>,
    mut buttons: Query<&mut ClimbButton>,
) {
    for mut button in &mut buttons {
        let Some((by, since_s)) = button.press else {
            continue;
        };
        if pointers
            .iter()
            .any(|(id, press)| *id == by && press.is_primary_pressed())
        {
            continue;
        }
        button.press = None;
        climb.release(button.way, time.elapsed_secs_f64() - since_s < TAP_S);
    }
}

/// What the button for `way` reads.
fn word(way: Way, going: bool, dive: Option<&DiveState>) -> &'static str {
    match way {
        _ if going => STOP,
        Way::Up if dive.is_some_and(DiveState::near_surface) => SURFACE,
        Way::Up => ASCEND,
        Way::Down if dive.is_some_and(|d| d.on_water) => PLUNGE,
        Way::Down => DESCEND,
    }
}

/// A flight to a saved, shared or own place has a height of its own to arrive at.
fn yield_to_restore(restore: Res<ShotRestore>, mut climb: ResMut<AutoClimb>) {
    if climb.going().is_some() && restore.restoring() {
        climb.stop();
    }
}

pub(super) fn set_display(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

/// Whether the touchscreen's own controls show: with the key strip's gestures.
#[derive(SystemParam)]
pub(super) struct TouchControls<'w, 's> {
    last: Option<Res<'w, LastInput>>,
    restore: Option<Res<'w, ShotRestore>>,
    strip: Query<'w, 's, &'static Node, With<KeyStrip>>,
}

impl TouchControls<'_, '_> {
    pub(super) fn show(&self) -> bool {
        self.last.as_ref().is_some_and(|l| l.0 == InputKind::Touch)
            && self.strip.iter().any(|n| n.display != Display::None)
            && !self.restore.as_ref().is_some_and(|r| r.restoring())
    }
}

type ButtonNode = (With<ClimbButton>, Without<Sign>, Without<KeyStrip>);

fn show_buttons(
    climb: Res<AutoClimb>,
    dive: Option<Res<DiveState>>,
    touch: TouchControls,
    mut buttons: Query<(&mut Node, &mut Pickable), ButtonNode>,
    mut signs: Query<(&Sign, &mut Node), Without<KeyStrip>>,
    mut words: Query<(&ClimbWord, &mut Text)>,
) {
    let shown = touch.show();
    // On the way to a place, a touch on a button is the world's.
    let pickable = if climb.to_place() {
        Pickable::IGNORE
    } else {
        Pickable::default()
    };
    for (mut node, mut picks) in &mut buttons {
        set_display(&mut node, shown);
        picks.set_if_neq(pickable);
    }
    for (sign, mut node) in &mut signs {
        set_display(&mut node, sign.going == climb.runs(sign.way));
    }
    for (&ClimbWord(way), mut text) in &mut words {
        let word = word(way, climb.runs(way), dive.as_deref());
        if text.0 != word {
            text.0 = word.to_string();
        }
    }
}

type ColumnNode = (With<HudColumn>, Without<ClimbButton>, Without<KeyStrip>);

/// With the buttons in it, the column is too tall for a phone held sideways: whatever of it would
/// reach the strip (the compass, first) goes beside it instead.
fn keep_off_the_strip(
    buttons: Query<&Node, With<ClimbButton>>,
    strip: Query<(&Node, &ComputedNode, &UiGlobalTransform), With<KeyStrip>>,
    mut column: Query<&mut Node, ColumnNode>,
) {
    let shown = buttons.iter().any(|n| n.display != Display::None);
    // The strip as last laid out.
    let top_px = strip
        .iter()
        .filter(|(node, laid, _)| shown && node.display != Display::None && laid.size.y > 0.0)
        .map(|(_, laid, at)| (at.translation.y - laid.size.y * 0.5) * laid.inverse_scale_factor)
        .next();
    let max_height = top_px.map_or(auto(), |top| px((top - GUTTER_PX - GAP_PX).max(0.0)));
    for mut node in &mut column {
        if node.max_height != max_height {
            node.max_height = max_height;
        }
    }
}

type PartColors = (
    &'static Part,
    Option<&'static mut BackgroundColor>,
    Option<&'static mut BorderColor>,
    Option<&'static mut TextColor>,
);

/// Fades a button with nowhere to go, and brings it back.
fn fade_buttons(
    climb: Res<AutoClimb>,
    time: Res<Time<Real>>,
    mut buttons: Query<&mut ClimbButton>,
    mut parts: Query<PartColors>,
) {
    let step = (1.0 - FADED) * time.delta_secs() / FADE_S;
    for mut button in &mut buttons {
        let way = button.way;
        let to = if climb.useful(way) { 1.0 } else { FADED };
        let opacity = button.opacity + (to - button.opacity).clamp(-step, step);
        if opacity == button.opacity {
            continue;
        }
        button.opacity = opacity;
        for (part, background, border, text) in &mut parts {
            if part.way != way {
                continue;
            }
            let color = part.base.with_alpha(part.base.alpha() * opacity);
            match (part.paint, background, border, text) {
                (Paint::Fill, Some(mut fill), ..) => fill.0 = color,
                (Paint::Stroke, _, Some(mut stroke), _) => *stroke = BorderColor::all(color),
                (Paint::Text, .., Some(mut text)) => text.0 = color,
                _ => {}
            }
        }
    }
}
