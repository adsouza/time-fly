//! The time-key hint (key strip design): `[ [ ] Older   [ ] ] Newer`, flashed above the
//! screen's centre while the player drags the time slider, so the keys that step between
//! stops are learned at the moment they are needed.
//!
//! It fades in over [`HINT_FADE_IN_S`] when a drag starts, holds while dragging and for
//! [`HINT_HOLD_S`] after the release, then fades out over [`HINT_FADE_OUT_S`] ([`hint_alpha`]).
//! It never shows in the touch variant, nor once `[` or `]` has been pressed
//! ([`TimeKeysLearned`]), and hides wherever the strip does (the HUD hidden, the credits, a
//! full-screen overlay, the benches). It sits above the window's vertical centre, so it never
//! overlaps the centred "Reconstructing the world" line a snapshot change can bring (40 % down).
//! Like the strip it takes no pointer input.

use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_widgets::SliderDragState;

use super::hints::{Chip, Hint, InputKind};
use super::{HINT_GAP_PX, StripInputs, spawn_hint};
use crate::time::{OLDER_KEY, YOUNGER_KEY};
use crate::ui::slider::TimeSlider;

/// Seconds the hint takes to fade in when a drag starts.
pub const HINT_FADE_IN_S: f32 = 0.2;
/// Seconds the hint holds after the release.
pub const HINT_HOLD_S: f32 = 2.0;
/// Seconds the hint takes to fade out.
pub const HINT_FADE_OUT_S: f32 = 0.5;

/// How far down the window (percent) the hint's top sits: well above the centre, and above the
/// reconstruct line's 40 %.
const TOP_PERCENT: f32 = 25.0;

/// The hint's two entries: the key's chip and its word.
pub const TIME_HINTS: [Hint; 2] = [
    Hint {
        chips: &[Chip::Word("[")],
        word: "Older",
    },
    Hint {
        chips: &[Chip::Word("]")],
        word: "Newer",
    },
];

/// Whether the player has pressed `[` or `]` this session: the hint is not shown again.
#[derive(Resource, Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct TimeKeysLearned(pub bool);

/// The hint's root.
#[derive(Component)]
pub struct TimeHint;

/// The colours a hint node may carry, as spawned.
type Colours = (
    Option<&'static BackgroundColor>,
    Option<&'static BorderColor>,
    Option<&'static TextColor>,
    Option<&'static TextShadow>,
);

/// The same, to be faded from [`HintBase`].
type FadedColours = (
    &'static HintBase,
    Option<&'static mut BackgroundColor>,
    Option<&'static mut BorderColor>,
    Option<&'static mut TextColor>,
    Option<&'static mut TextShadow>,
);

/// A hint node's colours at full opacity; the fade scales their alpha.
#[derive(Component, Copy, Clone)]
struct HintBase {
    background: Option<Color>,
    border: Option<BorderColor>,
    text: Option<Color>,
    shadow: Option<Color>,
}

/// The hint's opacity from the seconds since the drag began and since it ended (`None` while
/// it has not, or is not over): 0 → 1 over the fade-in, 1 while dragging and for
/// [`HINT_HOLD_S`] after the release, then 1 → 0 over the fade-out.
pub fn hint_alpha(since_drag_start_s: Option<f32>, since_release_s: Option<f32>) -> f32 {
    let Some(start) = since_drag_start_s else {
        return 0.0;
    };
    let fade_in = (start / HINT_FADE_IN_S).clamp(0.0, 1.0);
    let fade_out = since_release_s.map_or(1.0, |release| {
        (1.0 - (release - HINT_HOLD_S) / HINT_FADE_OUT_S).clamp(0.0, 1.0)
    });
    fade_in.min(fade_out)
}

pub(super) struct TimeHintPlugin;

impl Plugin for TimeHintPlugin {
    #[tracing::instrument(name = "TimeHintPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<TimeKeysLearned>()
            .add_systems(Startup, (spawn_time_hint, capture_bases).chain())
            .add_systems(PreUpdate, learn_time_keys.after(InputSystems))
            .add_systems(PostUpdate, update_time_hint.before(UiSystems::Prepare));
    }
}

fn spawn_time_hint(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Time key hint"),
            TimeHint,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(TOP_PERCENT),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(HINT_GAP_PX * 1.5),
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            for hint in &TIME_HINTS {
                spawn_hint(root, hint);
            }
        });
}

/// Records every colour the hint was spawned with, to scale by its fade.
fn capture_bases(
    root: Query<Entity, With<TimeHint>>,
    children: Query<&Children>,
    colours: Query<Colours>,
    mut commands: Commands,
) {
    for root in &root {
        for entity in children.iter_descendants(root) {
            let Ok((background, border, text, shadow)) = colours.get(entity) else {
                continue;
            };
            commands.entity(entity).insert(HintBase {
                background: background.map(|b| b.0),
                border: border.copied(),
                text: text.map(|t| t.0),
                shadow: shadow.map(|s| s.color),
            });
        }
    }
}

/// Sets `learned` when either time key is pressed.
fn learn_time_keys(keys: Option<Res<ButtonInput<KeyCode>>>, mut learned: ResMut<TimeKeysLearned>) {
    let pressed = keys.is_some_and(|k| k.just_pressed(OLDER_KEY) || k.just_pressed(YOUNGER_KEY));
    if pressed && !learned.0 {
        learned.0 = true;
    }
}

/// When the current drag began and the last one ended, in real seconds.
#[derive(Default)]
struct DragClock {
    started: Option<f64>,
    released: Option<f64>,
    dragging: bool,
}

/// Fades the hint with the slider drag, and hides it where the strip hides.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn update_time_hint(
    inputs: StripInputs,
    learned: Res<TimeKeysLearned>,
    real: Res<Time<Real>>,
    sliders: Query<&SliderDragState, With<TimeSlider>>,
    mut hint: Query<(Entity, &mut Node), With<TimeHint>>,
    children: Query<&Children>,
    mut colours: Query<FadedColours>,
    mut clock: Local<DragClock>,
    mut shown_alpha: Local<f32>,
) {
    let Ok((root, mut node)) = hint.single_mut() else {
        return;
    };
    let now = real.elapsed_secs_f64();
    let dragging = sliders.iter().any(|d| d.dragging);
    let age = |since: Option<f64>| since.map(|t| (now - t) as f32);
    if dragging != clock.dragging {
        clock.dragging = dragging;
        if dragging {
            // Resume the fade-in from the opacity reached by the previous drag.
            let alpha = hint_alpha(age(clock.started), age(clock.released));
            clock.started = Some(now - f64::from(alpha * HINT_FADE_IN_S));
            clock.released = None;
        } else {
            clock.released = Some(now);
        }
    }
    let wanted = !learned.0
        && inputs
            .variant()
            .is_some_and(|v| v.kind == InputKind::Keyboard);
    let alpha = if wanted {
        hint_alpha(age(clock.started), age(clock.released))
    } else {
        0.0
    };
    let display = if alpha > 0.0 {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
    if alpha == *shown_alpha {
        return;
    }
    *shown_alpha = alpha;
    for entity in children.iter_descendants(root) {
        let Ok((base, background, border, text, shadow)) = colours.get_mut(entity) else {
            continue;
        };
        let scale = |c: Color| c.with_alpha(c.alpha() * alpha);
        if let (Some(base), Some(mut background)) = (base.background, background) {
            background.0 = scale(base);
        }
        if let (Some(base), Some(mut border)) = (base.border, border) {
            *border = BorderColor {
                top: scale(base.top),
                right: scale(base.right),
                bottom: scale(base.bottom),
                left: scale(base.left),
            };
        }
        if let (Some(base), Some(mut text)) = (base.text, text) {
            text.0 = scale(base);
        }
        if let (Some(base), Some(mut shadow)) = (base.shadow, shadow) {
            shadow.color = scale(base);
        }
    }
}
