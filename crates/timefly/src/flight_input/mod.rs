//! Translates device input into one flight intent, consumed by both flight models and navigation.

mod clicks;
mod keyboard;
mod target;
mod throttle_rules;
mod touch;

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::input_focus::InputFocus;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, UiGlobalTransform};
use bevy::window::{PrimaryWindow, WindowFocused};

use crate::fly_camera::{FlySystems, LOOK_RADIANS_PER_PX, MAX_STEP_S};
use crate::globe_flight::{GlobeFlightSystems, PIXELS_PER_LINE};
use crate::region::RegionState;
use crate::region::navigate::{LEAVE_KEY, NavPhase, Navigation, NavigationSystems};
use crate::ui::copyable::CopyableMessage;
use crate::ui::{BlocksCamera, PointerOverUi, credits::CreditsOpen};

pub use self::keyboard::{
    CLIMB_RANGE, CRUISE_RANGE, FlightAxes, KEY_PITCH_DEG_PER_S, KeyActivity, REPEAT_DELAY_S,
    REPEAT_EVERY_S, THROTTLE_STEP, Throttles, altitude_modifiers, altitude_modifiers_here,
    clamp_axes, is_mac_platform, platform_is_mac, throttle_step,
};

use self::clicks::Clicks;
use self::target::{Destination, TargetWorld};
pub(crate) use self::throttle_rules::ThrottleLimits;
use self::throttle_rules::{apply_limits, controls_handed_over};
use self::touch::Gestures;

/// Time constant for the part of a scroll gesture that continues after the event.
const SCROLL_COAST_S: f64 = 0.12;
const MAX_SCROLL_COAST_LINES: f64 = 4.0;
const SCROLL_STOP_LINES: f64 = 0.005;

/// Motion for the current frame, in the same local axes as the keyboard. The duration is
/// normally the frame time. For a fast gesture it can be longer, so motion tracks finger
/// displacement even when the frame time is short.
#[derive(Resource, Default)]
pub struct FlightIntent {
    pub movement: FlightAxes,
    pub dt_s: f64,
    pub look_delta: Vec2,
    pub scroll_lines: f64,
    pub leave: bool,
}

impl FlightIntent {
    pub(crate) fn scroll_climb(&self) -> f32 {
        let dt = self.dt_s.min(f64::from(MAX_STEP_S));
        if dt > 0.0 && self.scroll_lines.is_finite() {
            (-self.scroll_lines * SCROLL_CLIMB_S_PER_LINE / dt) as f32
        } else {
            0.0
        }
    }
}

/// The flight input systems. Tools that script flight (the benches, the region tour) write
/// [`FlightIntent`] after [`Self::Gather`] and before navigation and the fly steps read it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlightInputSystems {
    /// Gathers the devices into [`FlightIntent`].
    Gather,
}

/// Seconds of full climb (or descent) one scroll line asks for, in either world: at the keys'
/// 0.8 × altitude a second, a line moves the fly 10 % of its altitude, as a line of M1's zoom
/// moved the camera.
pub const SCROLL_CLIMB_S_PER_LINE: f64 = 0.125;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum FlightView {
    #[default]
    Uncontrolled,
    Globe,
    Region,
}

fn flight_view(state: Option<&State<RegionState>>, phase: NavPhase) -> FlightView {
    if phase.fly_controls().is_some() {
        FlightView::Region
    } else if matches!(phase, NavPhase::Diving { .. })
        || (phase == NavPhase::Globe && state.is_none_or(|s| *s.get() == RegionState::Globe))
    {
        FlightView::Globe
    } else {
        FlightView::Uncontrolled
    }
}

pub(crate) struct FlightInputPlugin;

impl Plugin for FlightInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<TouchInput>()
            .add_message::<WindowFocused>()
            .init_resource::<FlightIntent>()
            .init_resource::<Throttles>()
            .init_resource::<ThrottleLimits>()
            .add_systems(
                Update,
                gather_intent
                    .in_set(FlightInputSystems::Gather)
                    .before(NavigationSystems)
                    .before(FlySystems::Step)
                    .before(GlobeFlightSystems::Step),
            );
    }
}

pub(crate) fn add_flight_input(app: &mut App) {
    if !app.is_plugin_added::<FlightInputPlugin>() {
        app.add_plugins(FlightInputPlugin);
    }
}

#[derive(SystemParam)]
struct Devices<'w, 's> {
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    motion: Option<Res<'w, AccumulatedMouseMotion>>,
    scroll: Option<Res<'w, AccumulatedMouseScroll>>,
    touch: MessageReader<'w, 's, TouchInput>,
    focus: MessageReader<'w, 's, WindowFocused>,
    input_focus: Option<Res<'w, InputFocus>>,
    copyable: Query<'w, 's, (), With<CopyableMessage>>,
    nodes: Query<'w, 's, (&'static Node, Option<&'static ChildOf>)>,
}

impl Devices<'_, '_> {
    /// Whether a copyable message (`ui::copyable`) has keyboard focus. Its text input takes the
    /// arrows (`Shift+arrows` extend its selection) and `Cmd/Ctrl+C`; it stops their
    /// `FocusedInput` from bubbling, but `ButtonInput<KeyCode>` still sees every key, so the
    /// flight keys are ignored here until the focus leaves (a click elsewhere, `Esc`), while
    /// the message is shown: a hidden one (a node at `Display::None` from it up to its root;
    /// `Visibility::Hidden` is not checked) never holds them, with nothing on screen to explain
    /// dead keys.
    fn keys_go_to_text(&self) -> bool {
        self.input_focus
            .as_ref()
            .and_then(|focus| focus.get())
            .is_some_and(|entity| self.copyable.contains(entity) && self.shown(entity))
    }

    /// Whether no node from `entity` up to its root is `Display::None`.
    fn shown(&self, entity: Entity) -> bool {
        let mut next = Some(entity);
        while let Some(entity) = next {
            let Ok((node, parent)) = self.nodes.get(entity) else {
                return true;
            };
            if node.display == Display::None {
                return false;
            }
            next = parent.map(ChildOf::parent);
        }
        true
    }
}

type TouchUiNode = (
    Entity,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
    Option<&'static Pickable>,
    Option<&'static CalculatedClip>,
);

#[derive(SystemParam)]
struct TouchUi<'w, 's> {
    window: Query<'w, 's, (Entity, &'static Window), With<PrimaryWindow>>,
    nodes: Query<'w, 's, TouchUiNode>,
    parents: Query<'w, 's, &'static ChildOf>,
    blockers: Query<'w, 's, (), With<BlocksCamera>>,
    pointer_over_ui: Option<Res<'w, PointerOverUi>>,
    credits: Option<Res<'w, CreditsOpen>>,
}

impl TouchUi<'_, '_> {
    fn at(&self, position: Vec2, scale: f32) -> bool {
        let physical = position * scale;
        // BlocksCamera can be on a transparent parent, as with the time slider. Check the
        // visible pickable parts at the press position, even if the finger has already moved.
        self.nodes
            .iter()
            .any(|(entity, node, transform, visibility, pickable, clip)| {
                visibility.get()
                    && pickable.is_none_or(|p| p.is_hoverable)
                    && clip.is_none_or(|c| c.contains_point(physical))
                    && node.contains_point(*transform, physical)
                    && (self.blockers.contains(entity)
                        || self
                            .parents
                            .iter_ancestors(entity)
                            .any(|e| self.blockers.contains(e)))
            })
    }
}

#[derive(Default)]
struct InputState {
    view: FlightView,
    /// Last frame's view and navigation phase, for [`controls_handed_over`].
    last: Option<(FlightView, NavPhase)>,
    mouse_look: bool,
    coast_scroll_lines: f64,
    gestures: Gestures,
    clicks: Clicks,
    destination: Option<Destination>,
    /// Whether the flight keys went to a focused copyable message last frame.
    keys_were_in_text: bool,
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn gather_intent(
    mut devices: Devices,
    ui: TouchUi,
    target_world: TargetWorld,
    nav: Option<Res<Navigation>>,
    region_state: Option<Res<State<RegionState>>>,
    time: Res<Time>,
    real: Res<Time<Real>>,
    mut state: Local<InputState>,
    mut throttles: ResMut<Throttles>,
    limits: Res<ThrottleLimits>,
    mut output: ResMut<FlightIntent>,
) {
    let phase = nav.as_ref().map_or(NavPhase::Globe, |n| n.phase);
    let view = flight_view(region_state.as_deref(), phase);
    let handed_over = state
        .last
        .replace((view, phase))
        .is_some_and(|before| controls_handed_over(before, (view, phase)));
    if state.view != view {
        state.view = view;
        state.mouse_look = false;
        state.gestures.cancel_taps();
        state.clicks = Clicks::default();
    }
    let modal = ui.credits.as_ref().is_some_and(|c| c.0);
    let over_ui = ui.pointer_over_ui.as_ref().is_some_and(|o| o.0) || modal;
    let mut mouse_pressed = false;
    if let Some(mouse) = devices.mouse.as_ref() {
        if mouse.just_pressed(MouseButton::Left) {
            state.mouse_look = !over_ui && view != FlightView::Uncontrolled;
        } else if !mouse.pressed(MouseButton::Left) {
            state.mouse_look = false;
        }
        mouse_pressed = mouse.get_just_pressed().next().is_some();
    }
    let mouse_look = devices
        .motion
        .as_ref()
        .filter(|_| state.mouse_look)
        .map_or(Vec2::ZERO, |m| m.delta);
    let raw_scroll_lines = devices
        .scroll
        .as_ref()
        .filter(|_| !over_ui)
        .map_or(0.0, |s| match s.unit {
            MouseScrollUnit::Line => f64::from(s.delta.y),
            MouseScrollUnit::Pixel => f64::from(s.delta.y / PIXELS_PER_LINE),
        });
    let raw_scroll_lines = if raw_scroll_lines.is_finite() {
        raw_scroll_lines
    } else {
        0.0
    };

    let window = ui.window.single().ok();
    let mut lost_focus = false;
    for event in devices.focus.read() {
        if window.is_some_and(|(id, _)| id == event.window && !event.focused) {
            lost_focus = true;
            state.mouse_look = false;
            state.gestures = Gestures::default();
            state.clicks = Clicks::default();
            state.destination = None;
        }
    }
    if modal {
        state.gestures.block();
    }
    let touch = state.gestures.read(
        devices.touch.read().filter_map(|event| {
            let (id, window) = window?;
            if id != event.window {
                return None;
            }
            let blocked = event.phase == TouchPhase::Started
                && (modal || ui.at(event.position, window.scale_factor()));
            Some((*event, blocked))
        }),
        real.elapsed_secs_f64(),
    );

    let double_click = devices.mouse.as_ref().and_then(|mouse| {
        state.clicks.read(
            mouse,
            window.and_then(|(_, w)| w.cursor_position()),
            real.elapsed_secs_f64(),
            over_ui,
        )
    });
    // A press that completes a double-click is setting the destination, not cancelling one.
    let mouse_pressed = mouse_pressed && double_click.is_none();
    // Likewise for the cursor jitter of a click that pressed and released in one frame, where
    // `mouse_look` was set by the press and never cleared by the release.
    let mouse_look = if double_click.is_some() {
        Vec2::ZERO
    } else {
        mouse_look
    };

    let dt_s = time.delta_secs_f64().min(f64::from(MAX_STEP_S));
    // Without a keyboard the throttles still fly as set.
    let no_keys = ButtonInput::<KeyCode>::default();
    let in_text = devices.keys_go_to_text();
    let keys = if in_text {
        &no_keys
    } else {
        devices.keys.as_deref().unwrap_or(&no_keys)
    };
    // The focus just left the text with a combo still held (`Shift+↑` extending a selection,
    // then `Esc` or a click away): that press was the text's, so it does not step the throttle.
    let focus_left_text = std::mem::replace(&mut state.keys_were_in_text, in_text) && !in_text;
    // The game took the controls or the world changed: both throttles stop, before the keys
    // step, so a combo held through it steps again only once pressed anew.
    let mut before = *throttles;
    if handed_over {
        before.stop();
    }
    if focus_left_text {
        before.spend_held_combos(keys, platform_is_mac());
    }
    let (mut next, mut held, keys_active) = throttle_step(before, keys, dt_s, platform_is_mac());
    if view == FlightView::Uncontrolled {
        // The game holds the controls: whatever the keys stepped is dropped, and a combo held
        // now waits for a fresh press once the controls are back.
        next.stop();
    }
    apply_limits(&mut next, *limits);
    let leave = keys.just_pressed(LEAVE_KEY);
    let short_side = window.map_or(1.0, |(_, w)| w.width().min(w.height()).max(1.0));
    // One screen width of panning is 1.5 seconds of cruise. A doubling of finger spacing
    // is about half a second of forward travel, regardless of the initial spacing.
    let pan = touch.pan * (1.5 / short_side);
    let travel_s = Vec3::new(pan.x, -pan.y, -touch.pinch * 0.75);
    // `↑` / `↓` tilt the view as a vertical drag would (dragging down looks further down).
    let key_look_px =
        -held.pitch * KEY_PITCH_DEG_PER_S.to_radians() * dt_s as f32 / LOOK_RADIANS_PER_PX;
    let look_delta = mouse_look + touch.look + Vec2::new(0.0, key_look_px);
    let scroll_lines = if view != FlightView::Uncontrolled
        && !over_ui
        && !lost_focus
        && window.is_none_or(|(_, w)| w.focused)
        && !keys_active.climb_combo_held
        && travel_s.y == 0.0
    {
        step_scroll(&mut state.coast_scroll_lines, raw_scroll_lines, dt_s)
    } else {
        state.coast_scroll_lines = 0.0;
        0.0
    };

    let can_target =
        (phase == NavPhase::Globe || phase.is_flying()) && view != FlightView::Uncontrolled;
    let interrupted = modal
        || mouse_pressed
        || touch.look != Vec2::ZERO
        || travel_s != Vec3::ZERO
        || keys_active.any_held
        || mouse_look != Vec2::ZERO
        || raw_scroll_lines != 0.0
        || scroll_lines != 0.0
        || leave;
    if !can_target || interrupted || touch.started {
        state.destination = None;
    }
    if can_target
        && !interrupted
        && let Some(position) = touch.double_tap.or(double_click)
    {
        state.destination = target_world.pick(view, position);
        if state.destination.is_some() {
            // The destination flight takes the controls. No key is held (it would have
            // interrupted), so the keys stepped nothing this frame: stopping after their step
            // is stopping before it.
            next.stop();
        }
    }
    if *throttles != next {
        *throttles = next;
    }
    // The axes carry the throttles as stopped and limited this frame.
    held.move_local.y = next.climb();
    held.move_local.z = -next.cruise();

    let (movement, dt_s) = combine_movement(held, travel_s, dt_s);
    let mut intent = FlightIntent {
        movement,
        dt_s,
        look_delta,
        scroll_lines,
        leave,
    };
    if let Some(destination) = state.destination
        && !target_world.steer(view, destination, &mut intent)
    {
        state.destination = None;
    }
    *output = intent;
}

/// Apply half the wheel motion right away and release the rest with an exponential decay.
/// Opposite scroll input drops the pending motion so it can reverse direction immediately.
fn step_scroll(pending_lines: &mut f64, lines: f64, dt_s: f64) -> f64 {
    if dt_s <= 0.0 {
        return 0.0;
    }
    if *pending_lines * lines < 0.0 {
        *pending_lines = 0.0;
    }
    let immediate = 0.5 * lines;
    let pending =
        (*pending_lines + immediate).clamp(-MAX_SCROLL_COAST_LINES, MAX_SCROLL_COAST_LINES);
    let remaining = pending * (-dt_s / SCROLL_COAST_S).exp();
    *pending_lines = if remaining.abs() > SCROLL_STOP_LINES {
        remaining
    } else {
        0.0
    };
    immediate + (pending - remaining)
}

fn combine_movement(mut held: FlightAxes, travel_s: Vec3, dt_s: f64) -> (FlightAxes, f64) {
    if travel_s == Vec3::ZERO {
        return (held, dt_s);
    }
    let travel_s = travel_s.clamp_length_max(MAX_STEP_S);
    let duration = dt_s.max(f64::from(travel_s.length()));
    let key_share = (dt_s / duration) as f32;
    held.move_local = clamp_axes(held.move_local * key_share + travel_s / duration as f32);
    held.turn *= key_share;
    (held, duration)
}

#[cfg(test)]
pub(crate) mod tests;
