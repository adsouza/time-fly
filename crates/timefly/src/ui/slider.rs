//! The time slider along the bottom of the window, with the age label in it, clear of the thumb, or
//! above it where the thumb leaves no room (owner, 2026-12-25).
//!
//! Time runs left to right: the left end is 540 Ma and the right end is the present. The core's
//! slider position `s` (0 = present) is mirrored at this UI edge: `widget value = 1 - s`. The last
//! 12,000 years, which hold most of the stops, fill the right 70%
//! ([`SLIDER_RECENT_SHARE`](timefly_core::deep_time::SLIDER_RECENT_SHARE)).
//!
//! The slider UI fades to [`IDLE_OPACITY`] after [`IDLE_FADE_END_SECS`] without input and comes
//! back at once on hover, drag, scroll or a key press.
//!
//! On the globe the slider is continuous. While a region is generating or shown it snaps (parent
//! spec §6.2): a drag moves the thumb and previews the stop it will land on in the label, and
//! on release the time changes once, to the stop nearest in slider position (a snapshot or a
//! cultural stop, M5 D4). Region navigation then regenerates the region for it.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_widgets::{
    Slider, SliderDragState, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick,
    ValueChange,
};
use timefly_core::deep_time::{YearsBp, format_years_bp, slider_to_years, years_to_slider};
use timefly_core::flight::years_here::YearsHere;

use super::OpenScreens;
use super::{BlocksCamera, GUTTER_PX, PANEL_COLOR, TEXT_COLOR};
use crate::application::view::OpenYears;
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::navigation::{TimeSelectionRequested, TimeSelectionSystems, slider_snaps};
use crate::region::RegionState;
use crate::scene::fonts::FontRole;
use crate::time::{GlobeTime, TimeChangeCause, nearest_stop};

/// Opacity of the idle UI.
pub const IDLE_OPACITY: f32 = 0.3;
/// Idle seconds when the fade starts.
pub const IDLE_FADE_START_SECS: f32 = 2.5;
/// Idle seconds when the UI reaches [`IDLE_OPACITY`].
pub const IDLE_FADE_END_SECS: f32 = 3.0;

const TRACK_HEIGHT_PX: f32 = 28.0;
const THUMB_WIDTH_PX: f32 = 14.0;
const TRACK_COLOR: Color = Color::srgba(0.75, 0.8, 0.9, 0.35);
const CLOSED_COLOR: Color = Color::srgba(0.05, 0.06, 0.08, 0.72);
const THUMB_COLOR: Color = Color::srgb(0.97, 0.85, 0.55);

/// The slider's widget value (0 = 540 Ma at the left, 1 = present at the right) for an age.
pub fn widget_value_for(years: YearsBp) -> f64 {
    1.0 - years_to_slider(years)
}

/// The age at a widget value; the inverse of [`widget_value_for`].
pub fn years_for(widget_value: f64) -> YearsBp {
    slider_to_years(1.0 - widget_value)
}

/// The slider's scale: the whole of time, or in a nymph's river, lake or canal the years its
/// stops cover, over the same length.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Scale(Option<YearsBp>);

impl Scale {
    fn of(open: Option<&OpenYears>) -> Scale {
        Scale(open.and_then(|o| o.0.oldest_shown()))
    }

    /// The share of the whole slider it covers.
    fn share(self) -> f64 {
        self.0.map_or(1.0, years_to_slider)
    }

    /// As [`widget_value_for`].
    fn value(self, years: YearsBp) -> f64 {
        1.0 - (years_to_slider(years) / self.share()).min(1.0)
    }

    /// As [`years_for`].
    fn years(self, value: f64) -> YearsBp {
        slider_to_years((1.0 - value) * self.share())
    }
}

/// The stretches of the track, from and to a widget value, round the stops closed to the nymph,
/// the youngest first: each stop has the track to halfway to its neighbours.
fn closed_stretches(years: &YearsHere) -> Vec<(f64, f64)> {
    let places = match years {
        YearsHere::Every => return Vec::new(),
        YearsHere::Shut => return vec![(0.0, 1.0)],
        YearsHere::Only(places) => places,
    };
    let scale = Scale(years.oldest_shown());
    let value = |k: usize| scale.value(places[k].0);
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (k, _) in places.iter().enumerate().filter(|(_, p)| p.1.is_none()) {
        let to = if k == 0 {
            1.0
        } else {
            f64::midpoint(value(k), value(k - 1))
        };
        let from = if k + 1 == places.len() {
            0.0
        } else {
            f64::midpoint(value(k), value(k + 1))
        };
        match out.last_mut() {
            Some(last) if last.0 == to => last.0 = from,
            _ => out.push((from, to)),
        }
    }
    out
}

/// UI opacity after `idle_secs` without input: 1 until [`IDLE_FADE_START_SECS`], then a linear
/// fade to [`IDLE_OPACITY`] at [`IDLE_FADE_END_SECS`].
pub fn ui_opacity(idle_secs: f32) -> f32 {
    let t = ((idle_secs - IDLE_FADE_START_SECS) / (IDLE_FADE_END_SECS - IDLE_FADE_START_SECS))
        .clamp(0.0, 1.0);
    1.0 + (IDLE_OPACITY - 1.0) * t
}

/// Seconds since the last UI-relevant input.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct UiIdle {
    pub idle_secs: f32,
}

/// The slider UI's current opacity (from [`ui_opacity`]).
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct UiOpacity(pub f32);

impl Default for UiOpacity {
    fn default() -> Self {
        UiOpacity(1.0)
    }
}

/// The slider UI's root (label, track and captions).
#[derive(Component)]
pub struct SliderRoot;

/// The slider widget.
#[derive(Component)]
pub struct TimeSlider;

/// The age label in or above the slider.
#[derive(Component)]
pub struct AgeLabel;

/// The row the label's panel is in.
#[derive(Component)]
struct LabelRow;

/// The label's panel.
#[derive(Component)]
struct LabelPanel;

const LABEL_PAD_PX: f32 = 12.0;
/// The least there is between the label and the thumb or the track's ends.
const LABEL_CLEAR_PX: f32 = 8.0;

#[derive(Component)]
struct CalendarLabel;

type Labels<'w, 's> = (
    Query<'w, 's, &'static mut Text, With<AgeLabel>>,
    Query<'w, 's, &'static mut TextSpan, With<CalendarLabel>>,
);

/// The era title's and the year's font sizes (px).
const LABEL_FONTS_PX: [f32; 2] = [20.0, 14.0];
/// The same in a window under [`NARROW_PX`] wide, where the longest would take two lines.
const NARROW_LABEL_FONTS_PX: [f32; 2] = [16.0, 12.0];
const NARROW_PX: f32 = 340.0;

pub(super) fn slider_labels(age: YearsBp) -> (String, String) {
    let mut title = format_years_bp(age);
    if let Some(initial) = title.get_mut(..1) {
        initial.make_ascii_uppercase();
    }
    let year = if age.0 <= 1000. {
        let ce = age.calendar_year();
        let year = ce.floor() as i32;
        if ce.fract() == 0. {
            format!("{year} CE")
        } else {
            let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let days = if leap { 366.0 } else { 365.0 };
            // Compare the same representable fractional-year endpoints as the survey.
            let mut day = (ce.fract() * days).round() as i32;
            if f64::from(year) + f64::from(day) / days > ce {
                day -= 1;
            }
            let months = [
                31,
                if leap { 29 } else { 28 },
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ];
            let mut m = 0;
            while day >= months[m] {
                day -= months[m];
                m += 1;
            }
            format!("{year}-{:02}-{:02} CE", m + 1, day + 1)
        }
    } else {
        String::new()
    };
    (title, year)
}

fn update_labels(labels: &mut Labels, age: YearsBp) {
    let (title, year) = slider_labels(age);
    for mut text in &mut labels.0 {
        text.set_if_neq(Text(title.clone()));
    }
    for mut span in &mut labels.1 {
        let year = year_after_title(&year);
        if span.0 != year {
            span.0 = year;
        }
    }
}

/// The year as it follows the era's title on their one line: `Present (2026 CE)`.
pub(super) fn year_after_title(year: &str) -> String {
    if year.is_empty() {
        String::new()
    } else {
        format!(" ({year})")
    }
}

fn size_labels(
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    mut fonts: Query<(&mut TextFont, Has<CalendarLabel>), LabelText>,
) {
    let scale = super::hud_scale::ui_scale_factor(scale.as_deref());
    let narrow = window.single().is_ok_and(|w| w.width() / scale < NARROW_PX);
    let [title, year] = if narrow {
        NARROW_LABEL_FONTS_PX
    } else {
        LABEL_FONTS_PX
    };
    for (mut font, calendar) in &mut fonts {
        let size = FontSize::Px(if calendar { year } else { title });
        if font.font_size != size {
            font.font_size = size;
        }
    }
}

type LabelText = Or<(With<AgeLabel>, With<CalendarLabel>)>;

/// The node that moves along the track.
#[derive(Component)]
struct ThumbNode;

/// The node the thumb travels along.
#[derive(Component)]
struct ThumbTravel;

/// A stretch of the track greyed out: the nymph's water isn't there in those years.
#[derive(Component)]
struct ClosedStretch;

/// The caption under the slider's oldest end.
#[derive(Component)]
struct OldestCaption;

/// The note under the age where no other year is open.
#[derive(Component)]
struct ShutNote;

/// A UI colour that follows [`UiOpacity`]; `base` is the colour at full opacity, applied to the
/// text colour or the background (text nodes also carry a transparent background).
#[derive(Component, Copy, Clone)]
struct Faded {
    base: Color,
    text: bool,
}

/// The caption under the slider's oldest end.
pub const OLDEST_CAPTION: &str = "540 Ma";
/// The note when the nymph has to surface before the year can change.
pub const SHUT_NOTE: &str = "Surface to change the year";
/// The caption under the slider's newest end.
pub const PRESENT_CAPTION: &str = "Present";

pub struct SliderUiPlugin;

impl Plugin for SliderUiPlugin {
    #[tracing::instrument(name = "SliderUiPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<UiIdle>()
            .init_resource::<UiOpacity>()
            .init_resource::<SliderDrag>()
            .add_domain_event::<SliderDragged>()
            // Navigation handles the picks; the slider only sends them.
            .add_message::<TimeSelectionRequested>()
            .add_systems(Startup, spawn_slider)
            .add_observer(on_slider_change)
            .add_systems(
                Update,
                (
                    track_idle,
                    hide_under_screens,
                    size_labels,
                    (
                        track_slider_drags,
                        apply_snapped_slider.before(TimeSelectionSystems),
                    )
                        .chain(),
                ),
            )
            .add_systems(
                PostUpdate,
                (
                    show_open_years,
                    sync_slider_to_time,
                    position_thumb,
                    place_label,
                    apply_opacity,
                )
                    .chain()
                    .before(UiSystems::Prepare),
            );
    }
}

fn spawn_slider(mut commands: Commands, time: Option<Res<GlobeTime>>) {
    let years = time.map_or(YearsBp(0.0), |t| t.years());
    let value = widget_value_for(years) as f32;
    let faded = |base: Color| Faded { base, text: false };
    let faded_text = |base: Color| Faded { base, text: true };
    let caption = |text: &str| {
        (
            Text::new(text),
            TextFont::from_font_size(13.0),
            TextColor(TEXT_COLOR),
            faded_text(TEXT_COLOR),
        )
    };
    commands
        .spawn((
            Name::new("Time slider UI"),
            SliderRoot,
            BlocksCamera,
            // Only the visible parts (label panel, track, captions) take the pointer; the
            // transparent rows around them leave drags and scrolls to the globe.
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(GUTTER_PX),
                right: px(GUTTER_PX),
                bottom: px(GUTTER_PX),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: px(6),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                LabelRow,
                Node {
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    top: px(0),
                    ..default()
                },
                // Over the track.
                ZIndex(1),
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    LabelPanel,
                    Pickable::default(),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(LABEL_PAD_PX), px(4)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    BackgroundColor(PANEL_COLOR),
                    faded(PANEL_COLOR),
                ))
                .with_children(|panel| {
                    let (title, year) = slider_labels(years);
                    panel.spawn((
                        AgeLabel,
                        Pickable::IGNORE,
                        Text::new(title),
                        FontRole::Narrative.text_font(LABEL_FONTS_PX[0]),
                        TextColor(TEXT_COLOR),
                        faded_text(TEXT_COLOR),
                        children![(
                            CalendarLabel,
                            TextSpan::new(year_after_title(&year)),
                            FontRole::Ui.text_font(LABEL_FONTS_PX[1]),
                            TextColor(TEXT_COLOR),
                            faded_text(TEXT_COLOR),
                        )],
                    ));
                    panel.spawn((
                        ShutNote,
                        Text::new(SHUT_NOTE),
                        FontRole::Ui.text_font(14.0),
                        TextColor(TEXT_COLOR),
                        faded_text(TEXT_COLOR),
                        Node {
                            display: Display::None,
                            ..default()
                        },
                    ));
                });
            });
            root.spawn((
                Name::new("Time slider"),
                TimeSlider,
                Slider {
                    track_click: TrackClick::Snap,
                    ..default()
                },
                SliderValue(value),
                SliderRange::new(0.0, 1.0),
                SliderStep(0.01),
                Hovered::default(),
                Node {
                    height: px(TRACK_HEIGHT_PX),
                    border_radius: BorderRadius::all(px(TRACK_HEIGHT_PX / 2.0)),
                    ..default()
                },
                BackgroundColor(TRACK_COLOR),
                faded(TRACK_COLOR),
            ))
            .with_children(|track| {
                // The thumb travels the track width minus its own, as the widget assumes.
                track
                    .spawn((
                        ThumbTravel,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            right: px(THUMB_WIDTH_PX),
                            top: px(0),
                            bottom: px(0),
                            ..default()
                        },
                    ))
                    .with_children(|travel| {
                        travel.spawn((
                            ThumbNode,
                            SliderThumb,
                            Node {
                                position_type: PositionType::Absolute,
                                left: percent(value * 100.0),
                                width: px(THUMB_WIDTH_PX),
                                top: px(0),
                                bottom: px(0),
                                border_radius: BorderRadius::all(px(THUMB_WIDTH_PX / 2.0)),
                                ..default()
                            },
                            // Over the closed stretches.
                            ZIndex(1),
                            BackgroundColor(THUMB_COLOR),
                            faded(THUMB_COLOR),
                        ));
                    });
            });
            root.spawn((
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::horizontal(px(4)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((OldestCaption, caption(OLDEST_CAPTION)));
                super::wider_names::spawn_wider_names(row);
                row.spawn(caption(PRESENT_CAPTION));
            });
        });
}

/// The age when the current slider drag started, if one is in progress, and (while the slider
/// snaps) the widget value waiting for the pointer's release.
#[derive(Resource, Default)]
struct SliderDrag {
    started: Option<YearsBp>,
    pending: Option<f32>,
}

/// Whether the slider snaps to stops: while a region is generating or shown.
fn snapping(region: Option<&State<RegionState>>) -> bool {
    slider_snaps(region.map(|s| (*s.get()).into()))
}

/// Domain event: a slider drag started or ended. `TimeChanged` logs each drag frame at
/// `debug`, so the drag's ends are their own event, logged at `info` by its registration.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub enum SliderDragged {
    Started { from: YearsBp },
    Ended { from: YearsBp, to: YearsBp },
}

/// The drag in progress and the line to log, given whether the slider is dragging now and the
/// age shown.
fn drag_transition(
    started: Option<YearsBp>,
    dragging: bool,
    now: YearsBp,
) -> (Option<YearsBp>, Option<SliderDragged>) {
    match (started, dragging) {
        (None, true) => (Some(now), Some(SliderDragged::Started { from: now })),
        (Some(from), false) => (None, Some(SliderDragged::Ended { from, to: now })),
        (started, _) => (started, None),
    }
}

fn track_slider_drags(
    sliders: Query<&SliderDragState, With<TimeSlider>>,
    time: Res<GlobeTime>,
    mut drag: ResMut<SliderDrag>,
    mut drags: MessageWriter<SliderDragged>,
) {
    let dragging = sliders.iter().any(|d| d.dragging);
    let (started, log) = drag_transition(drag.started, dragging, time.years());
    if drag.started != started {
        drag.started = started;
    }
    if let Some(event) = log {
        drags.write(event);
    }
}

/// Dragging (or clicking) the slider picks a time for navigation to apply
/// ([`TimeSelectionRequested`]); while it snaps, it only previews.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn on_slider_change(
    change: On<ValueChange<f32>>,
    sliders: Query<&SliderDragState, With<TimeSlider>>,
    mut drag: ResMut<SliderDrag>,
    region: Option<Res<State<RegionState>>>,
    open: Option<Res<OpenYears>>,
    mut labels: Labels,
    mut commands: Commands,
    time: Res<GlobeTime>,
    mut picks: MessageWriter<TimeSelectionRequested>,
) {
    let Ok(state) = sliders.get(change.source) else {
        return;
    };
    let value = change.value.clamp(0.0, 1.0);
    let snapped = snapping(region.as_deref());
    let stop = snapped.then(|| open_stop(open.as_deref(), value));
    if stop == Some(None) {
        // No other year is open: the thumb stays.
        return;
    }
    commands.entity(change.source).insert(SliderValue(value));
    if let Some(Some(stop)) = stop {
        drag.pending = Some(value);
        update_labels(&mut labels, stop);
        return;
    }
    let from = time.years();
    // The widget stores f32 positions. Returning to the held thumb position must
    // recover the exact held age, even when the inverse mapping loses precision.
    let to = if value == widget_value_for(from) as f32 {
        from
    } else {
        let raw = years_for(f64::from(value));
        let whole = YearsBp(raw.0.round());
        if raw.0 < 1001. && widget_value_for(whole) as f32 == value {
            whole
        } else {
            raw
        }
    };
    // A click on the track or a key on the focused slider is one change, logged at `info`
    // by its cause. (A drag's final value arrives after the widget clears `dragging`, while
    // the drag is still recorded as in progress.)
    let cause = if !state.dragging && drag.started.is_none() {
        TimeChangeCause::SliderClick
    } else {
        TimeChangeCause::Slider
    };
    picks.write(TimeSelectionRequested { to, cause });
}

/// The stop the slider snaps to at the widget `value`; `None` when no year is open.
fn open_stop(open: Option<&OpenYears>, value: f32) -> Option<YearsBp> {
    let age = Scale::of(open).years(f64::from(value));
    match open {
        Some(OpenYears(years)) => years.nearest(age),
        None => Some(nearest_stop(age)),
    }
}

/// While the slider snaps: once the pointer is released (no drag, no button held, no finger down), picks the
/// stop nearest the pending value. If that is the stop already shown, navigation puts the
/// thumb and label back.
fn apply_snapped_slider(
    mut drag: ResMut<SliderDrag>,
    region: Option<Res<State<RegionState>>>,
    open: Option<Res<OpenYears>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    touches: Option<Res<Touches>>,
    sliders: Query<&SliderDragState, With<TimeSlider>>,
    mut picks: MessageWriter<TimeSelectionRequested>,
) {
    let Some(value) = drag.pending else {
        return;
    };
    if !snapping(region.as_deref()) {
        drag.pending = None;
        return;
    }
    // A press on the track moves the thumb before any drag starts, and a finger never presses
    // the mouse button.
    let held = sliders.iter().any(|d| d.dragging)
        || mouse.is_some_and(|m| m.pressed(MouseButton::Left))
        || touching(touches.as_deref());
    if held {
        return;
    }
    drag.pending = None;
    if let Some(to) = open_stop(open.as_deref(), value) {
        picks.write(TimeSelectionRequested {
            to,
            cause: TimeChangeCause::SliderSnap,
        });
    }
}

/// Whether a finger is on the screen.
fn touching(touches: Option<&Touches>) -> bool {
    touches.is_some_and(|t| t.iter().next().is_some())
}

/// Greys out the stretches of the track whose years are closed to the nymph, and names the
/// oldest end of the slider's scale.
fn show_open_years(
    open: Option<Res<OpenYears>>,
    mut commands: Commands,
    travel: Query<Entity, With<ThumbTravel>>,
    stretches: Query<Entity, With<ClosedStretch>>,
    mut oldest: Query<&mut Text, With<OldestCaption>>,
    mut notes: Query<&mut Node, With<ShutNote>>,
) {
    let Some(open) = open.filter(|o| o.is_changed()) else {
        return;
    };
    for stretch in &stretches {
        commands.entity(stretch).despawn();
    }
    for travel in &travel {
        commands.entity(travel).with_children(|track| {
            for (from, to) in closed_stretches(&open.0) {
                // The thumb's middle marks the year, so the stretch lies half a thumb along.
                track.spawn((
                    ClosedStretch,
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(from * 100.0),
                        width: percent((to - from) * 100.0),
                        margin: UiRect::left(px(THUMB_WIDTH_PX / 2.0)),
                        top: px(0),
                        bottom: px(0),
                        ..default()
                    },
                    BackgroundColor(CLOSED_COLOR),
                    Faded {
                        base: CLOSED_COLOR,
                        text: false,
                    },
                ));
            }
        });
    }
    let caption = match Scale::of(Some(&open)) {
        Scale(Some(age)) => slider_labels(age).0,
        Scale(None) => OLDEST_CAPTION.to_owned(),
    };
    for mut text in &mut oldest {
        if text.0 != caption {
            text.0.clone_from(&caption);
        }
    }
    let display = if open.0 == YearsHere::Shut {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut notes {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Moves the thumb and the label when the time changes from elsewhere (keys, the bench), or the
/// scale does.
fn sync_slider_to_time(
    open: Option<Res<OpenYears>>,
    time: Res<GlobeTime>,
    mut commands: Commands,
    sliders: Query<(Entity, &SliderValue), With<TimeSlider>>,
    mut labels: Labels,
) {
    if !time.is_changed() && !open.as_ref().is_some_and(|o| o.is_changed()) {
        return;
    }
    let value = Scale::of(open.as_deref()).value(time.years()) as f32;
    for (entity, current) in &sliders {
        // A drag already wrote its own value; don't round-trip it through the age.
        if (current.0 - value).abs() > 1e-6 {
            commands.entity(entity).insert(SliderValue(value));
        }
    }
    update_labels(&mut labels, time.years());
}

fn position_thumb(
    sliders: Query<&SliderValue, (With<TimeSlider>, Changed<SliderValue>)>,
    mut thumbs: Query<&mut Node, With<ThumbNode>>,
) {
    let Some(value) = sliders.iter().next() else {
        return;
    };
    for mut node in &mut thumbs {
        node.left = percent(value.0.clamp(0.0, 1.0) * 100.0);
    }
}

/// Where a label `label` wide goes in a track `track` wide with the thumb's middle at `thumb` (px):
/// in the middle, or just far enough to the side to be clear of the thumb. `None` where that leaves
/// no room for it.
fn label_in_track(label: f32, track: f32, thumb: f32) -> Option<(Val, Val)> {
    let clear = THUMB_WIDTH_PX * 0.5 + LABEL_CLEAR_PX;
    let middle = track * 0.5;
    if (thumb - middle).abs() >= clear + label * 0.5 {
        return Some((px(0), px(0)));
    }
    // The wider side is the one nearer the middle.
    let side = if thumb < middle { track - thumb } else { thumb };
    let end = px(track - side + clear - LABEL_PAD_PX);
    (side - clear - LABEL_CLEAR_PX >= label).then_some(if thumb < middle {
        (end, auto())
    } else {
        (auto(), end)
    })
}

type RowNode = (With<LabelRow>, Without<ShutNote>);

/// Puts the age in the track, or above it.
fn place_label(
    slider: Query<(&ComputedNode, &SliderValue), With<TimeSlider>>,
    label: Query<&ComputedNode, With<AgeLabel>>,
    notes: Query<&Node, With<ShutNote>>,
    mut rows: Query<&mut Node, RowNode>,
    mut panels: Query<(&mut Faded, &mut Pickable), With<LabelPanel>>,
) {
    let (Ok((track, value)), Ok(label)) = (slider.single(), label.single()) else {
        return;
    };
    let width = |laid: &ComputedNode| laid.size.x * laid.inverse_scale_factor;
    let (track, label) = (width(track), width(label));
    // The note under the age needs a panel of its own.
    let noted = notes.iter().any(|note| note.display != Display::None);
    let at = THUMB_WIDTH_PX * 0.5 + value.0 * (track - THUMB_WIDTH_PX);
    let inside = label_in_track(label, track, at).filter(|_| !noted && label > 0.0);
    let place = match inside {
        Some((left, right)) => (PositionType::Absolute, left, right, px(TRACK_HEIGHT_PX)),
        None => (PositionType::Relative, auto(), auto(), auto()),
    };
    for mut row in &mut rows {
        if (row.position_type, row.left, row.right, row.height) != place {
            (row.position_type, row.left, row.right, row.height) = place;
        }
    }
    // In the track it has no panel, and what goes for the slider goes through it.
    let (color, pickable) = if inside.is_some() {
        (Color::NONE, Pickable::IGNORE)
    } else {
        (PANEL_COLOR, Pickable::default())
    };
    for (mut faded, mut pick) in &mut panels {
        if faded.base != color {
            faded.base = color;
        }
        pick.set_if_neq(pickable);
    }
}

/// Gathers input, advances the idle clock and decides the opacity.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn track_idle(
    time: Res<Time>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    scroll: Option<Res<AccumulatedMouseScroll>>,
    touches: Option<Res<Touches>>,
    sliders: Query<&SliderDragState, With<TimeSlider>>,
    roots: Query<&Hovered, With<SliderRoot>>,
    mut idle: ResMut<UiIdle>,
    mut opacity: ResMut<UiOpacity>,
) {
    // The bug-shot key does not wake the UI: the shot shows the screen as the player had it.
    let key = keys.is_some_and(|k| {
        k.get_just_pressed()
            .any(|&c| c != super::bug_shot::SHOT_KEY)
    });
    let button = mouse.is_some_and(|m| m.get_pressed().next().is_some());
    let scrolled = scroll.is_some_and(|s| s.delta != Vec2::ZERO);
    // The root's `Hovered` covers the label, track and captions (it includes descendants).
    let slider = sliders.iter().any(|drag| drag.dragging) || roots.iter().any(Hovered::get);
    let next = if key || button || scrolled || slider || touching(touches.as_deref()) {
        0.0
    } else {
        idle.idle_secs + time.delta_secs()
    };
    if idle.idle_secs != next {
        idle.idle_secs = next;
    }
    let value = ui_opacity(next);
    if opacity.0 != value {
        opacity.0 = value;
    }
}

/// Hides the slider UI while the credits or the tally is open, so it doesn't show through.
fn hide_under_screens(screens: OpenScreens, mut roots: Query<&mut Node, With<SliderRoot>>) {
    if !screens.changed() {
        return;
    }
    let display = if screens.any() {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in &mut roots {
        if node.display != display {
            node.display = display;
        }
    }
}

fn apply_opacity(
    opacity: Res<UiOpacity>,
    mut nodes: Query<(
        Ref<Faded>,
        Option<&mut BackgroundColor>,
        Option<&mut TextColor>,
    )>,
) {
    for (faded, background, text) in &mut nodes {
        if !opacity.is_changed() && !faded.is_changed() {
            continue;
        }
        let color = faded.base.with_alpha(faded.base.alpha() * opacity.0);
        match (faded.text, background, text) {
            (true, _, Some(mut text)) => text.0 = color,
            (false, Some(mut background), _) => background.0 = color,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::time::TimeChanged;
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::navigation::{Navigation, TimeSelectionPlugin};
    use crate::time::{TimePlugin, nearest_stop};

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins((TimePlugin, SliderUiPlugin, TimeSelectionPlugin));
        app.update();
        app
    }

    fn slider(app: &mut App) -> Entity {
        app.world_mut()
            .query_filtered::<Entity, With<TimeSlider>>()
            .single(app.world())
            .unwrap()
    }

    fn widget_value(app: &mut App) -> f32 {
        let entity = slider(app);
        app.world().get::<SliderValue>(entity).unwrap().0
    }

    fn years(app: &App) -> f64 {
        app.world().resource::<GlobeTime>().years().0
    }

    /// What the widget does on a drag: emit a value change for the slider.
    fn drag_to(app: &mut App, value: f32) {
        let source = slider(app);
        app.world_mut().trigger(ValueChange {
            source,
            value,
            is_final: false,
        });
        app.update();
    }

    /// Owner, 2026-12-25: the year goes in the slider where the handle leaves room for it to "fit
    /// without being obscured by it".
    #[test]
    fn the_age_is_in_the_track_clear_of_the_thumb() {
        // In the middle with the thumb at either end.
        for thumb in [7.0, 100.0, 280.0, 373.0] {
            assert_eq!(label_in_track(140.0, 380.0, thumb), Some((px(0), px(0))));
        }
        // Beside it near the middle, on the side with more room: its text starts 15 px away.
        assert_eq!(label_in_track(140.0, 380.0, 150.0), Some((px(153), auto())));
        assert_eq!(label_in_track(140.0, 380.0, 230.0), Some((auto(), px(153))));
        // Above where that is too narrow.
        assert_eq!(label_in_track(180.0, 380.0, 190.0), None);
        assert!(label_in_track(180.0, 380.0, 7.0).is_some());
    }

    #[test]
    fn the_era_title_is_narrative_and_the_captions_are_the_ui_font() {
        use crate::scene::fonts::{FontRole, font_of};
        let mut app = app();
        let world = app.world_mut();
        let title: Vec<FontSource> = world
            .query_filtered::<&TextFont, With<AgeLabel>>()
            .iter(world)
            .map(|f| f.font.clone())
            .collect();
        assert_eq!(
            title,
            vec![FontSource::Handle(FontRole::Narrative.handle())]
        );
        assert_eq!(
            font_of(&mut app, OLDEST_CAPTION),
            FontSource::Handle(FontRole::Ui.handle())
        );
    }

    #[test]
    fn fractional_historic_dates_agree_with_the_map() {
        assert_eq!(
            slider_labels(YearsBp(2026. - (1990. + 275. / 365.))).1,
            "1990-10-03 CE"
        );
        assert_eq!(
            slider_labels(YearsBp(2026. - (2000. + 59. / 366.))).1,
            "2000-02-29 CE"
        );
    }

    #[test]
    fn recent_labels_follow_the_actual_slider_position() {
        let mut app = app();
        for (age, title, year) in [
            (35., "A few decades ago", "1991 CE"),
            (52., "About 50 years ago", "1974 CE"),
            (76., "About 75 years ago", "1950 CE"),
            (97., "About a century ago", "1929 CE"),
            (126., "About 125 years ago", "1900 CE"),
            (169., "About 170 years ago", "1857 CE"),
            (206., "About 200 years ago", "1820 CE"),
            (250., "250 years ago", "1776 CE"),
            (298., "About 300 years ago", "1728 CE"),
            (500., "500 years ago", "1526 CE"),
            (371., "About 375 years ago", "1655 CE"),
            (426., "About 425 years ago", "1600 CE"),
            (576., "About 575 years ago", "1450 CE"),
            (826., "About 825 years ago", "1200 CE"),
            (1000., "1,000 years ago", "1026 CE"),
            (21000., "21 thousand years ago", ""),
            (300_000., "300 thousand years ago", ""),
            (0., "Present", "2026 CE"),
        ] {
            drag_to(&mut app, widget_value_for(YearsBp(age)) as f32);
            let world = app.world_mut();
            assert_eq!(
                world
                    .query_filtered::<&Text, With<AgeLabel>>()
                    .single(world)
                    .unwrap()
                    .0,
                title
            );
            assert_eq!(
                world
                    .query_filtered::<&TextSpan, With<CalendarLabel>>()
                    .single(world)
                    .unwrap()
                    .0,
                year_after_title(year)
            );
        }
    }

    #[test]
    fn drags_log_their_start_and_end_once() {
        let (a, b) = (YearsBp(100.0), YearsBp(66.0e6));
        // Not dragging, no drag in progress: nothing.
        assert_eq!(drag_transition(None, false, a), (None, None));
        // The drag starts: remember where from.
        assert_eq!(
            drag_transition(None, true, a),
            (Some(a), Some(SliderDragged::Started { from: a }))
        );
        // Mid-drag frames: nothing new.
        assert_eq!(drag_transition(Some(a), true, b), (Some(a), None));
        // The drag ends: one line with both ends.
        assert_eq!(
            drag_transition(Some(a), false, b),
            (None, Some(SliderDragged::Ended { from: a, to: b }))
        );
    }

    #[test]
    fn mapping_is_mirrored() {
        assert_eq!(widget_value_for(YearsBp(0.0)), 1.0);
        assert!(widget_value_for(YearsBp(540.0e6)).abs() < 1e-12);
        for v in [0.0, 0.0589, 0.2844, 0.5, 1.0] {
            assert!((widget_value_for(years_for(v)) - v).abs() < 1e-9, "{v}");
        }
        // The last 12,000 years fill the right 70%.
        let recent = 1.0 - widget_value_for(YearsBp(12_000.0));
        assert!((recent - 0.7).abs() < 1e-9, "{recent}");
    }

    #[test]
    fn slider_drag_sets_time() {
        let mut app = app();
        drag_to(&mut app, 0.5);
        assert!((years(&app) - 2_464.26).abs() < 0.01, "{}", years(&app));
        let events: Vec<TimeChanged> = app
            .world()
            .resource::<Messages<TimeChanged>>()
            .iter_current_update_messages()
            .copied()
            .collect();
        assert_eq!(events.len(), 1);
        // No drag recorded: one discrete change.
        assert_eq!(events[0].cause, TimeChangeCause::SliderClick);
        assert_eq!(widget_value(&mut app), 0.5);

        drag_to(&mut app, 1.0);
        assert_eq!(years(&app), 0.0, "present at the right");
        drag_to(&mut app, 0.0);
        assert!((years(&app) - 540.0e6).abs() < 1.0, "{}", years(&app));
    }

    /// Inside a region the slider snaps (parent spec §6.2): a drag only previews the stop it
    /// will land on, and the time changes once, to that stop, on release.
    #[test]
    fn slider_snaps_on_release_inside_a_region() {
        use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};
        use bevy::state::app::StatesPlugin;

        use crate::region::RegionState;
        #[derive(Resource, Default)]
        struct Seen(Vec<TimeChanged>);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<RegionState>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Seen>()
            .init_resource::<Touches>()
            .add_message::<TouchInput>()
            .add_systems(PreUpdate, touch_screen_input_system)
            .add_plugins((TimePlugin, SliderUiPlugin, TimeSelectionPlugin))
            .add_systems(
                Last,
                |mut seen: ResMut<Seen>, mut r: MessageReader<TimeChanged>| {
                    seen.0.extend(r.read().copied());
                },
            );
        app.update();
        app.world_mut()
            .resource_mut::<NextState<RegionState>>()
            .set(RegionState::InRegion);
        app.update();
        let entity = slider(&mut app);
        let label = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Text, With<AgeLabel>>()
                .single(app.world())
                .unwrap()
                .0
                .clone()
        };
        let changes = |app: &mut App| std::mem::take(&mut app.world_mut().resource_mut::<Seen>().0);

        // Mid-drag: the thumb follows, the label previews, the time holds.
        app.world_mut()
            .get_mut::<SliderDragState>(entity)
            .unwrap()
            .dragging = true;
        drag_to(&mut app, 0.25);
        drag_to(&mut app, 0.24);
        assert_eq!(years(&app), 0.0);
        assert!(changes(&mut app).is_empty());
        assert_eq!(widget_value(&mut app), 0.24);
        let target = nearest_stop(years_for(0.24));
        assert_eq!(target, YearsBp(100e3));
        assert_eq!(label(&mut app), format_years_bp(target));

        // Release: one change, straight to the stop; the thumb sits on it.
        app.world_mut()
            .get_mut::<SliderDragState>(entity)
            .unwrap()
            .dragging = false;
        app.update();
        assert_eq!(years(&app), 100e3);
        assert_eq!(
            changes(&mut app),
            vec![TimeChanged {
                from: YearsBp(0.0),
                to: YearsBp(100e3),
                cause: TimeChangeCause::SliderSnap,
            }]
        );
        app.update();
        let v = widget_value(&mut app);
        assert!(
            (f64::from(v) - widget_value_for(YearsBp(100e3))).abs() < 1e-6,
            "{v}"
        );

        // A click (no drag) that snaps back to the same stop changes nothing and puts the
        // thumb and label back.
        drag_to(&mut app, widget_value_for(YearsBp(120e3)) as f32);
        app.update();
        assert_eq!(years(&app), 100e3);
        assert!(changes(&mut app).is_empty());
        assert_eq!(label(&mut app), format_years_bp(YearsBp(100e3)));
        let v = widget_value(&mut app);
        assert!(
            (f64::from(v) - widget_value_for(YearsBp(100e3))).abs() < 1e-6,
            "{v}"
        );

        // A finger pressed on the track moves the thumb before a drag begins: the time waits for
        // it to lift.
        let finger = |app: &mut App, phase| {
            app.world_mut().write_message(TouchInput {
                phase,
                position: Vec2::ZERO,
                window: Entity::PLACEHOLDER,
                force: None,
                id: 1,
            });
        };
        finger(&mut app, TouchPhase::Started);
        drag_to(&mut app, 0.7);
        app.update();
        assert_eq!(years(&app), 100e3);
        assert!(changes(&mut app).is_empty());
        finger(&mut app, TouchPhase::Ended);
        app.update();
        let landed = nearest_stop(years_for(0.7));
        assert_eq!(years(&app), landed.0);
        assert_eq!(changes(&mut app).len(), 1);

        // Back on the globe the slider is continuous again.
        app.world_mut()
            .resource_mut::<NextState<RegionState>>()
            .set(RegionState::Globe);
        app.update();
        drag_to(&mut app, 0.5);
        assert!((years(&app) - 2_464.26).abs() < 0.01, "{}", years(&app));
    }

    #[test]
    fn explicitly_reselecting_the_held_era_cancels_the_queue() {
        for state in [RegionState::Globe, RegionState::InRegion] {
            let mut app = app();
            let held = YearsBp(21_000.0);
            app.insert_resource(State::new(state));
            app.insert_resource(GlobeTime::at(held));
            let mut nav = Navigation::default();
            nav.slider.held = Some(held);
            app.insert_resource(nav);
            let mut cursor = app
                .world()
                .resource::<Messages<TimeChanged>>()
                .get_cursor_current();
            drag_to(&mut app, widget_value_for(YearsBp(66e6)) as f32);
            app.update();
            assert!(app.world().resource::<Navigation>().queued_time().is_some());
            drag_to(&mut app, widget_value_for(held) as f32);
            assert_eq!(app.world().resource::<Navigation>().queued_time(), None);
            assert_eq!(
                cursor
                    .read(app.world().resource::<Messages<TimeChanged>>())
                    .count(),
                0
            );
            assert_eq!(app.world().resource::<GlobeTime>().years(), held);
        }
    }

    #[test]
    fn external_time_moves_thumb() {
        let mut app = app();
        app.insert_resource(GlobeTime::at(YearsBp(66.0e6)));
        app.update();
        let v = widget_value(&mut app);
        assert!((v - 0.0589).abs() < 1e-4, "{v}");
        let label = app
            .world_mut()
            .query_filtered::<&Text, With<AgeLabel>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(label, format_years_bp(YearsBp(66.0e6)));

        app.insert_resource(GlobeTime::at(YearsBp(21.0e3)));
        app.update();
        let v = widget_value(&mut app);
        assert!((v - 0.2844).abs() < 1e-4, "{v}");
    }

    #[test]
    fn hidden_while_credits_are_open() {
        use crate::ui::credits::CreditsOpen;
        let mut app = app();
        app.init_resource::<CreditsOpen>();
        let display = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Node, With<SliderRoot>>()
                .single(app.world())
                .unwrap()
                .display
        };
        app.update();
        assert_eq!(display(&mut app), Display::Flex);
        app.world_mut().resource_mut::<CreditsOpen>().0 = true;
        app.update();
        assert_eq!(display(&mut app), Display::None);
        app.world_mut().resource_mut::<CreditsOpen>().0 = false;
        app.update();
        assert_eq!(display(&mut app), Display::Flex);
    }

    /// Only nodes that draw something take the pointer: every node without a visible
    /// background or text ignores picking, except the slider widget's own subtree.
    #[test]
    fn transparent_rows_let_the_pointer_through() {
        let mut app = app();
        let root = app
            .world_mut()
            .query_filtered::<Entity, With<SliderRoot>>()
            .single(app.world())
            .unwrap();
        let slider = slider(&mut app);
        let world = app.world();
        let mut stack = vec![root];
        let mut transparent = 0;
        while let Some(entity) = stack.pop() {
            if entity == slider {
                continue; // the track and its thumb are the widget
            }
            let visible_background = world
                .get::<BackgroundColor>(entity)
                .is_some_and(|b| b.0.alpha() > 0.0);
            let text =
                world.get::<Text>(entity).is_some() || world.get::<TextSpan>(entity).is_some();
            if !visible_background && !text {
                transparent += 1;
                let pickable = world.get::<Pickable>(entity);
                assert!(
                    pickable.is_some_and(|p| !p.is_hoverable && !p.should_block_lower),
                    "{entity} is transparent but takes the pointer"
                );
            }
            if let Some(children) = world.get::<Children>(entity) {
                stack.extend(children.iter());
            }
        }
        assert_eq!(
            transparent, 5,
            "root, label row, caption row, the local name's room and its tap target"
        );
    }

    #[test]
    fn ui_fades_when_idle() {
        assert_eq!(ui_opacity(0.0), 1.0);
        assert_eq!(ui_opacity(2.4), 1.0);
        assert_eq!(ui_opacity(3.0), IDLE_OPACITY);
        assert_eq!(ui_opacity(100.0), IDLE_OPACITY);

        let mut app = app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(app.world().resource::<UiOpacity>().0, 1.0, "still active");
        for _ in 0..21 {
            app.update();
        }
        let idle = app.world().resource::<UiIdle>().idle_secs;
        assert!((idle - 3.1).abs() < 1e-3, "{idle}");
        assert_eq!(app.world().resource::<UiOpacity>().0, IDLE_OPACITY);

        // A bug shot (F12) pictures the screen as it was: the faded UI stays faded.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(super::super::bug_shot::SHOT_KEY);
        app.update();
        assert_eq!(app.world().resource::<UiOpacity>().0, IDLE_OPACITY);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyA);
        app.update();
        assert_eq!(app.world().resource::<UiOpacity>().0, 1.0);
        // The colours follow.
        let thumb = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<ThumbNode>>()
            .single(app.world())
            .unwrap()
            .0;
        assert_eq!(thumb.alpha(), 1.0);
        // Text fades its glyphs, never its (transparent) background.
        let (label, background) = app
            .world_mut()
            .query_filtered::<(&TextColor, Option<&BackgroundColor>), With<AgeLabel>>()
            .single(app.world())
            .map(|(t, b)| (t.0, b.map(|b| b.0)))
            .unwrap();
        assert_eq!(label, TEXT_COLOR);
        assert!(
            background.is_none_or(|b| b.alpha() == 0.0),
            "{background:?}"
        );
    }

    const HERE: Option<timefly_core::geo::RenderDir> =
        Some(timefly_core::geo::RenderDir(bevy::math::DVec3::X));

    #[test]
    fn a_rivers_years_take_up_the_whole_slider_and_its_closed_ones_are_grey() {
        let years = YearsHere::only(vec![
            (YearsBp(0.0), HERE),
            (YearsBp(97.0), None),
            (YearsBp(1e3), None),
            (YearsBp(1e4), HERE),
            (YearsBp(1e5), None),
        ]);
        let open = OpenYears(years.clone());
        let scale = Scale::of(Some(&open));
        assert_eq!(scale.value(YearsBp(0.0)), 1.0);
        assert!(scale.value(YearsBp(1e5)).abs() < 1e-12);
        for v in [0.1, 0.5, 0.9] {
            assert!((scale.value(scale.years(v)) - v).abs() < 1e-9);
        }
        let grey = closed_stretches(&years);
        assert_eq!(grey.len(), 2, "{grey:?}");
        for (age, closed) in [
            (0.0, false),
            (97.0, true),
            (1e3, true),
            (1e4, false),
            (1e5, true),
        ] {
            let at = scale.value(YearsBp(age));
            let within = grey.iter().any(|(from, to)| (*from..=*to).contains(&at));
            assert_eq!(within, closed, "{age}");
        }
        assert_eq!(closed_stretches(&YearsHere::Every), []);
        assert_eq!(closed_stretches(&YearsHere::Shut), [(0.0, 1.0)]);
    }

    #[test]
    fn under_the_water_the_slider_offers_the_open_years_alone() {
        let mut app = app();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .insert_state(RegionState::InRegion)
            .insert_resource(OpenYears(YearsHere::only(vec![
                (YearsBp(0.0), HERE),
                (YearsBp(97.0), None),
                (YearsBp(1e3), HERE),
                (YearsBp(1e5), None),
            ])));
        app.update();
        let shown = |app: &mut App, text: &str| {
            let mut texts = app.world_mut().query::<&Text>();
            texts.iter(app.world()).any(|t| t.0 == text)
        };
        assert!(shown(&mut app, &slider_labels(YearsBp(1e5)).0));
        assert!(!shown(&mut app, OLDEST_CAPTION));
        // Let go at the closed oldest end: the nearest open year.
        drag_to(&mut app, 0.0);
        app.update();
        app.update();
        assert_eq!(years(&app), 1e3);

        *app.world_mut().resource_mut::<OpenYears>() = OpenYears(YearsHere::Shut);
        app.update();
        assert!(shown(&mut app, OLDEST_CAPTION));
        let note = |app: &mut App| {
            let mut notes = app.world_mut().query_filtered::<&Node, With<ShutNote>>();
            notes.single(app.world()).unwrap().display
        };
        assert_eq!(note(&mut app), Display::Flex);
        let was = widget_value(&mut app);
        drag_to(&mut app, 0.1);
        app.update();
        app.update();
        assert_eq!((years(&app), widget_value(&mut app)), (1e3, was));
        *app.world_mut().resource_mut::<OpenYears>() = OpenYears::default();
        app.update();
        assert_eq!(note(&mut app), Display::None);
    }
}
