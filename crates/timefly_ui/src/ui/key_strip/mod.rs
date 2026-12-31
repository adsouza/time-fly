//! The key strip (key strip design): a steady, translucent row of key hints centred just above
//! the time slider, so the player can always see the controls. Each hint is one or more keycap
//! chips and a word, from the one table in [`hints`]; arrow keys are drawn chevrons
//! ([`super::throttle::chevron`]), since the UI font has no arrow glyphs.
//!
//! The variant follows the input used last ([`LastInput`]): a key or mouse event shows the keys,
//! a touch the gestures. With the Minecraft controls (`C`, or `--controls=minecraft`) the keys are theirs,
//! and follow whether the mouse is grabbed ([`KeySet`]). A tap's emulated mouse events (which follow it within
//! [`EMULATED_MOUSE_GUARD_S`]) do not flip it back. `Leave` shows only in a region.
//!
//! The strip never takes the pointer (every node is `Pickable::IGNORE` and none blocks the
//! camera), so a drag over it turns the view. It shows only while the HUD's readouts show (the
//! fly's place is known), and hides under the credits, under a full-screen overlay
//! ([`super::FullScreenOverlay`]: the globe's loading or failure overlay, the crash notice) and
//! in the benches ([`NoKeyStrip`]), and while a bug shot is pending ([`ShotPending`]: the
//! scene being reported is captured without it; it returns with the capture).
//!
//! It is one row at 1,400 logical pixels for its longest variant, and at 1,280 on the globe (tests
//! lay every variant out); a narrower window wraps it to a second row.

pub mod hints;
pub mod time_hint;

use bevy::input::InputSystems;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::input::touch::TouchInput;
use bevy::prelude::*;
use bevy::ui::{UiGlobalTransform, UiSystems};
use bevy::window::CursorMoved;

pub use self::hints::{Chip, Hint, InputKind, KeySet, World, hints};
use super::OpenScreens;
use super::bug_shot::ShotPending;
use super::hud_rows::laid_rect;
use super::position::{FlyPlace, ShotWorld};
use super::slider::{IDLE_OPACITY, SliderRoot};
use super::throttle::{Direction, chevron};
use super::{FullScreenOverlay, GUTTER_PX, TEXT_COLOR};
use crate::application::dive::DiveState;
use crate::flight_input::{ControlScheme, MouseGrab};
use crate::scene::fonts::FontRole;

/// Seconds after a touch in which mouse events are a tap's emulated ones, not a mouse.
pub const EMULATED_MOUSE_GUARD_S: f64 = 0.5;

/// The gap (logical px) between the strip and the slider block under it.
pub const STRIP_GAP_PX: f32 = 6.0;
/// The gap between hints in a row, and between rows when the strip wraps.
const HINT_GAP_PX: f32 = 10.0;
const ROW_GAP_PX: f32 = 6.0;
/// The gap between a hint's chips, and before its word.
const CHIP_GAP_PX: f32 = 2.0;
const WORD_GAP_PX: f32 = 5.0;
/// The text size of the chips and the words.
const FONT_PX: f32 = 13.0;
/// A chip's height, and the least width (a square keycap for one arrow).
const CHIP_PX: f32 = 20.0;
const CHIP_PAD_PX: f32 = 5.0;
const CHIP_RADIUS_PX: f32 = 4.0;
/// A drawn arrow's box, and the gap between two in one chip.
const ARROW_PX: f32 = 6.0;
const ARROW_GAP_PX: f32 = 4.0;
/// The steady translucency: the chips' fill at the idle slider's opacity, their outline and the
/// text a little more.
/// (`super::PANEL_COLOR` and `super::TEXT_COLOR` at those alphas; a test keeps them so.)
const CHIP_FILL: Color = Color::srgba(0.07, 0.08, 0.11, IDLE_OPACITY);
const CHIP_OUTLINE: Color = Color::srgba(0.93, 0.93, 0.95, 0.3);
const TEXT_ALPHA: f32 = 0.8;
/// A soft shadow under the text, so it reads over snow and cloud.
const SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// The input used last, which picks the strip's variant.
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq)]
pub struct LastInput(pub InputKind);

/// Whether the strip names a Mac's keys (`Opt`, `Del`): [`crate::flight_input::platform_is_mac`]
/// unless set otherwise.
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq)]
pub struct MacKeys(pub bool);

/// Keeps the strip hidden (the benches).
#[derive(Resource, Copy, Clone, Debug, Default)]
pub struct NoKeyStrip;

/// The strip's root.
#[derive(Component)]
pub struct KeyStrip;

/// How tall the hints are (logical px) with the window's whole width to themselves.
#[derive(Component, Default)]
pub struct FullHeight(pub f32);

/// One hint's node (its chips and word) in the strip.
#[derive(Component)]
pub struct StripHint;

/// The strip's input kind at startup: touch on a device whose primary pointer is coarse and not
/// fine (the web's `pointer` media queries), the keys otherwise.
pub fn initial_kind(coarse: bool, fine: bool) -> InputKind {
    if coarse && !fine {
        InputKind::Touch
    } else {
        InputKind::Keyboard
    }
}

/// This device's [`initial_kind`]: natively always the keys.
fn starting_kind() -> InputKind {
    #[cfg(target_arch = "wasm32")]
    {
        let matches = |query: &str| {
            web_sys::window()
                .and_then(|w| w.match_media(query).ok().flatten())
                .is_some_and(|list| list.matches())
        };
        initial_kind(matches("(pointer: coarse)"), matches("(pointer: fine)"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        InputKind::Keyboard
    }
}

pub struct KeyStripPlugin;

impl Plugin for KeyStripPlugin {
    #[tracing::instrument(name = "KeyStripPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_message::<KeyboardInput>()
            .add_message::<MouseButtonInput>()
            .add_message::<MouseWheel>()
            .add_message::<CursorMoved>()
            .add_message::<TouchInput>()
            .insert_resource(LastInput(starting_kind()))
            .insert_resource(MacKeys(crate::flight_input::platform_is_mac()))
            .add_plugins(time_hint::TimeHintPlugin)
            .add_systems(Startup, spawn_strip)
            .add_systems(PreUpdate, track_last_input.after(InputSystems))
            .add_systems(
                PostUpdate,
                (update_strip, arrange_hints)
                    .chain()
                    .before(UiSystems::Prepare),
            );
    }
}

fn spawn_strip(mut commands: Commands) {
    commands.spawn((
        Name::new("Key strip"),
        KeyStrip,
        FullHeight::default(),
        Node {
            position_type: PositionType::Absolute,
            left: px(GUTTER_PX),
            right: px(GUTTER_PX),
            bottom: px(GUTTER_PX),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(HINT_GAP_PX),
            row_gap: px(ROW_GAP_PX),
            // For [`arrange_hints`]: the right column as wide as its widest hint.
            grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::auto()],
            display: Display::None,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

/// The input kind after this frame's input: a touch picks the gestures, a key the keys, and a
/// mouse event the keys unless it comes within [`EMULATED_MOUSE_GUARD_S`] of a touch (a tap's
/// emulated mouse events).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn track_last_input(
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut wheels: MessageReader<MouseWheel>,
    mut cursors: MessageReader<CursorMoved>,
    mut touches: MessageReader<TouchInput>,
    real: Res<Time<Real>>,
    mut last_touch_s: Local<Option<f64>>,
    mut last: ResMut<LastInput>,
) {
    let now = real.elapsed_secs_f64();
    // Every reader is drained each frame, so no event is read late, past the guard.
    let touched = touches.read().count() > 0;
    let keyed = keys.read().filter(|k| k.state.is_pressed()).count() > 0;
    let moused = buttons.read().count() + wheels.read().count() + cursors.read().count() > 0;
    if touched {
        *last_touch_s = Some(now);
    }
    let emulated = last_touch_s.is_some_and(|t| now - t <= EMULATED_MOUSE_GUARD_S);
    let next = if keyed || (moused && !emulated) {
        InputKind::Keyboard
    } else if touched {
        InputKind::Touch
    } else {
        last.0
    };
    if last.0 != next {
        last.0 = next;
    }
}

/// What the strip shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Variant {
    kind: InputKind,
    world: World,
    mac: bool,
    keys: KeySet,
}

/// The full-screen overlays: not the strip's or the time hint's own nodes.
type OverlayFilter = (
    With<FullScreenOverlay>,
    Without<KeyStrip>,
    Without<time_hint::TimeHint>,
);

/// What `update_strip` reads besides the strip.
#[derive(bevy::ecs::system::SystemParam)]
struct StripInputs<'w, 's> {
    place: Option<Res<'w, FlyPlace>>,
    last: Res<'w, LastInput>,
    mac: Res<'w, MacKeys>,
    hidden: Option<Res<'w, NoKeyStrip>>,
    screens: OpenScreens<'w>,
    overlays: Query<'w, 's, &'static Node, OverlayFilter>,
    slider: Query<'w, 's, &'static ComputedNode, With<SliderRoot>>,
    pending: Option<Res<'w, ShotPending>>,
    real: Option<Res<'w, Time<Real>>>,
    scheme: Option<Res<'w, ControlScheme>>,
    grab: Option<Res<'w, MouseGrab>>,
    dive: Option<Res<'w, DiveState>>,
}

impl StripInputs<'_, '_> {
    /// The variant to show, or `None` to hide the strip: with the HUD's readouts (the fly's
    /// place is known), not under the credits, the tally or a full-screen overlay, not in a bench.
    fn variant(&self) -> Option<Variant> {
        let place = self.place.as_ref()?.0?;
        let covered =
            self.screens.any() || self.overlays.iter().any(|n| n.display != Display::None);
        // Not over the scene a bug shot is about to capture.
        let shooting = match (&self.pending, &self.real) {
            (Some(pending), Some(real)) => pending.active(real.elapsed_secs_f64()),
            _ => false,
        };
        if self.hidden.is_some() || covered || shooting {
            return None;
        }
        let world = match place.world {
            ShotWorld::Globe => World::Globe,
            ShotWorld::Region => match self.dive.as_deref() {
                Some(d) if d.submerged() => World::Underwater,
                Some(d) if d.on_water => World::OnWater,
                _ => World::Region,
            },
        };
        let keys = match self.scheme.as_deref() {
            Some(ControlScheme::Minecraft) => KeySet::Minecraft {
                mouse_grabbed: self.grab.as_ref().is_some_and(|g| g.grabbed),
            },
            Some(ControlScheme::Unity) | None => KeySet::Unity,
        };
        Some(Variant {
            kind: self.last.0,
            world,
            mac: self.mac.0,
            keys,
        })
    }

    /// The strip's distance from the window's bottom: on the slider block (as last laid out),
    /// with a gap.
    fn bottom_px(&self) -> Option<f32> {
        let slider = self.slider.iter().next()?;
        let height = slider.size.y * slider.inverse_scale_factor;
        (height > 0.0).then_some(GUTTER_PX + height + STRIP_GAP_PX)
    }
}

/// Shows or hides the strip, rebuilds its hints when the variant changes and keeps it on the
/// slider.
fn update_strip(
    inputs: StripInputs,
    mut strip: Query<(Entity, &mut Node), With<KeyStrip>>,
    mut shown: Local<Option<Variant>>,
    mut commands: Commands,
) {
    let Ok((root, mut node)) = strip.single_mut() else {
        return;
    };
    let Some(variant) = inputs.variant() else {
        if node.display != Display::None {
            node.display = Display::None;
        }
        return;
    };
    if node.display == Display::None {
        node.display = Display::Flex;
    }
    if let Some(bottom) = inputs.bottom_px().map(px)
        && node.bottom != bottom
    {
        node.bottom = bottom;
    }
    if *shown == Some(variant) {
        return;
    }
    *shown = Some(variant);
    commands
        .entity(root)
        .despawn_children()
        .with_children(|strip| {
            for hint in hints(variant.kind, variant.world, variant.mac, variant.keys) {
                spawn_hint(strip, &hint);
            }
        });
}

/// The rows that hints this wide wrap into in a strip `room` wide.
fn rows(widths: &[f32], room: f32) -> usize {
    let mut rows = 1;
    let mut row = 0.0;
    for &width in widths {
        if row > 0.0 && row + HINT_GAP_PX + width > room {
            rows += 1;
            row = 0.0;
        }
        row += if row > 0.0 { HINT_GAP_PX } else { 0.0 } + width;
    }
    rows
}

/// How wide these hints are on one row.
fn row_width(widths: &[f32]) -> f32 {
    widths.iter().sum::<f32>() + HINT_GAP_PX * widths.len().saturating_sub(1) as f32
}

/// Where hints this wide would wrap into two rows in a strip `room` wide: how many go on the first,
/// for as many on each (owner, 2026-12-25), and the margin at its ends that fills it, so that no
/// more go there.
fn even_split(widths: &[f32], room: f32) -> Option<(usize, f32)> {
    let first = widths.len().div_ceil(2);
    let (above, below) = widths.split_at(first);
    let fit = row_width(above).max(row_width(below)) <= room;
    // Less than it takes to push the last of them down.
    let margin = ((room - row_width(above)) * 0.5 - 0.5).max(0.0);
    (rows(widths, room) == 2 && fit).then_some((first, margin))
}

/// How the right column's hints line up, where hints this wide, wrapped in a strip `room` wide,
/// would take three rows that two columns fill as well (owner, 2026-12-25: centred, three rows look
/// "weird"): by their left sides, or against the right edge where the columns are too wide for that.
fn right_column(widths: &[f32], room: f32) -> Option<JustifySelf> {
    let widest = |side: usize| {
        widths
            .iter()
            .skip(side)
            .step_by(2)
            .copied()
            .fold(0.0, f32::max)
    };
    let mut pairs = widths.chunks(2);
    if rows(widths, room) != 3 || pairs.len() != 3 {
        None
    } else if widest(0) + HINT_GAP_PX + widest(1) <= room {
        Some(JustifySelf::Start)
    } else {
        let fit = pairs.all(|pair| pair.iter().sum::<f32>() + HINT_GAP_PX <= room);
        fit.then_some(JustifySelf::End)
    }
}

type StripParts = (
    &'static mut Node,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static mut FullHeight,
    &'static Children,
);
/// The strip's hints, not the strip.
type HintFilter = (With<StripHint>, Without<KeyStrip>);

/// Sets the strip's rows in the middle, as many hints on each of two, or, where [`right_column`] says so, the hints in two
/// columns, the left one's on the strip's left edge.
fn arrange_hints(
    mut strip: Query<StripParts, With<KeyStrip>>,
    mut hints: Query<(&mut Node, &ComputedNode), HintFilter>,
) {
    let Ok((mut strip, laid, at, mut full, children)) = strip.single_mut() else {
        return;
    };
    // As last laid out: hints new this frame have no width yet.
    let widths: Vec<f32> = children
        .iter()
        .filter_map(|hint| hints.get(hint).ok())
        .map(|(_, laid)| laid.size.x * laid.inverse_scale_factor)
        .collect();
    if strip.display == Display::None || widths.contains(&0.0) {
        return;
    }
    // The HUD's column may have moved its left side in (`super::hud_rows`).
    let strip_at = laid_rect(laid, at);
    let rows = rows(&widths, strip_at.max.x - GUTTER_PX) as f32;
    let height = rows * (CHIP_PX + ROW_GAP_PX) - ROW_GAP_PX;
    if full.0 != height {
        full.0 = height;
    }
    let right = right_column(&widths, strip_at.width());
    let display = right.map_or(Display::Flex, |_| Display::Grid);
    if strip.display != display {
        strip.display = display;
    }
    let split = even_split(&widths, strip_at.width());
    for (i, hint) in children.iter().enumerate() {
        let margin = split.map_or(UiRect::ZERO, |(first, margin)| {
            let at = |end: usize| if i == end { px(margin) } else { px(0) };
            UiRect::new(at(0), at(first - 1), px(0), px(0))
        });
        let side = right.filter(|_| i % 2 == 1).unwrap_or(JustifySelf::Start);
        if let Ok((mut hint, _)) = hints.get_mut(hint)
            && (hint.justify_self, hint.margin) != (side, margin)
        {
            (hint.justify_self, hint.margin) = (side, margin);
        }
    }
}

/// The text of a chip or a word.
fn label(text: &'static str) -> impl Bundle {
    (
        Text::new(text),
        FontRole::Ui.text_font(FONT_PX),
        TextColor(TEXT_COLOR.with_alpha(TEXT_ALPHA)),
        TextShadow {
            offset: Vec2::splat(1.0),
            color: SHADOW,
        },
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    )
}

/// A drawn arrow, nudged so the chevron (the corner half of its turned box) sits in the middle.
fn arrow(direction: Direction) -> impl Bundle {
    let nudge = ARROW_PX * 0.35;
    let (left, top) = match direction {
        Direction::Up => (0.0, nudge),
        Direction::Down => (0.0, -nudge),
        Direction::Left => (nudge, 0.0),
        Direction::Right => (-nudge, 0.0),
    };
    (
        Node {
            width: px(ARROW_PX),
            height: px(ARROW_PX),
            left: px(left),
            top: px(top),
            ..default()
        },
        Pickable::IGNORE,
        children![chevron(
            direction,
            ARROW_PX,
            TEXT_COLOR.with_alpha(TEXT_ALPHA)
        )],
    )
}

fn spawn_hint(strip: &mut ChildSpawnerCommands, hint: &Hint) {
    strip
        .spawn((
            StripHint,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(CHIP_GAP_PX),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            for chip in hint.chips {
                spawn_chip(row, *chip);
            }
            row.spawn((
                label(hint.word),
                Node {
                    margin: UiRect::left(px(WORD_GAP_PX - CHIP_GAP_PX)),
                    ..default()
                },
            ));
        });
}

fn spawn_chip(row: &mut ChildSpawnerCommands, chip: Chip) {
    row.spawn((
        Node {
            min_width: px(CHIP_PX),
            height: px(CHIP_PX),
            padding: UiRect::horizontal(px(CHIP_PAD_PX)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(CHIP_RADIUS_PX)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(ARROW_GAP_PX),
            ..default()
        },
        BackgroundColor(CHIP_FILL),
        BorderColor::all(CHIP_OUTLINE),
        Pickable::IGNORE,
    ))
    .with_children(|chip_node| match chip {
        Chip::Word(word) => {
            chip_node.spawn(label(word));
        }
        Chip::Arrow(direction) => {
            chip_node.spawn(arrow(direction));
        }
        Chip::Arrows(directions) => {
            for &direction in directions {
                chip_node.spawn(arrow(direction));
            }
        }
        Chip::WordArrows(word, [a, b]) => {
            chip_node.spawn(label(word));
            chip_node.spawn(arrow(a));
            chip_node.spawn(arrow(b));
        }
    });
}

#[cfg(test)]
mod tests;
