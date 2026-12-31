//! Translates device input into one flight intent, consumed by both flight models and navigation.

mod auto_climb;
mod clicks;
mod keyboard;
pub mod minecraft;
mod own_tilt;
mod swipe;
mod target;
mod throttle_rules;
mod tilt;
mod touch;
pub mod unity;

use bevy::ecs::system::SystemParam;
use bevy::input::InputSystems;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::math::DVec3;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, UiGlobalTransform};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowFocused};

use timefly_core::flight::altitudes::TOUCH_LOW_AGL_M;

use crate::application::dive::DiveState;
use crate::application::flight::{LOOK_RADIANS_PER_PX, MAX_STEP_S};
use crate::application::navigation::{NavPhase, Navigation};
use crate::application::schedule::{FlySystems, GlobeFlightSystems, NavigationSystems};
use crate::device_tilt::{Reading, TiltSensor, is_sideways};
use crate::region::RegionState;
use crate::ui_bridge::{BlocksCamera, CREDITS_KEY, MessageFocus, OpenScreens, PointerOverUi};

pub use crate::application::flight::{
    CLIMB_AXIS_RANGE, CLIMB_RANGE, CRUISE_RANGE, FlightAxes, clamp_axes,
};

pub use self::auto_climb::{AutoClimb, Way};
pub use self::keyboard::{
    KEY_PITCH_DEG_PER_S, KeyActivity, REPEAT_DELAY_S, REPEAT_EVERY_S, THROTTLE_STEP, Throttles,
    altitude_modifiers, altitude_modifiers_here, is_mac_platform, platform_is_mac, throttle_step,
};

use self::auto_climb::{Around, Climbing};
use self::clicks::Clicks;
use self::minecraft::{MinecraftKeys, limit_cruise, speed_up_climb};
use self::own_tilt::OwnTilt;
use self::swipe::{SCREEN_S, Swipe};
use self::target::{Destination, TargetWorld};
pub use self::throttle_rules::ThrottleLimits;
use self::throttle_rules::{apply_limits, controls_handed_over};
use self::tilt::Tipped;
use self::touch::{Gestures, TouchIntent};
use self::unity::{ORBIT_MODIFIERS, limit_horizontal, unity_step};

/// The writer of [`Throttles`] for everything but the keys (which this module steps itself):
/// navigation stops them for a placement and caps them through a crossing, and the region fly
/// stops cruising after an impact. Every write goes through here, as time's do through
/// `GlobeTimeWriter`, so the throttles have one owner.
#[derive(SystemParam)]
pub struct ThrottleControl<'w> {
    throttles: ResMut<'w, Throttles>,
}

impl ThrottleControl<'_> {
    /// The cruise multiple, with a swipe's glide: forward above zero, backward below.
    pub fn cruise(&self) -> f32 {
        self.throttles.cruise() - self.throttles.glide().y
    }

    /// Both throttles to zero ([`Throttles::stop`]).
    pub fn stop(&mut self) {
        self.throttles.stop();
    }

    /// Stops cruising after an impact ([`Throttles::stop_cruise`]).
    pub(crate) fn stop_cruise(&mut self) {
        self.throttles.stop_cruise();
    }

    /// Caps the cruise through a crossing ([`Throttles::cross_clouds`]).
    pub(crate) fn cross_clouds(&mut self) {
        self.throttles.cross_clouds();
    }
}

pub use crate::args::ControlScheme;

/// Whether the Minecraft controls hold the mouse: hidden and locked to the window, each motion
/// a look. A click on the world grabs it; `Esc`, the window losing the focus or (on the web)
/// the browser ending the pointer lock frees it. Always free in the classic scheme.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct MouseGrab {
    pub grabbed: bool,
}

/// `Backspace` climbs out of a region (or out of a dive).
pub const LEAVE_KEY: KeyCode = KeyCode::Backspace;
/// Trackpad pixels per scroll line.
pub const PIXELS_PER_LINE: f32 = 24.0;
/// Fingers spread to e times as far apart take the fly as far as this long (s) of the 1x climb: by
/// 0.8 of its height, or near the ground by 2 m.
const SPREAD_S: f32 = 1.0;
/// Time constant for the part of a scroll gesture that continues after the event.
const SCROLL_COAST_S: f64 = 0.12;
const MAX_SCROLL_COAST_LINES: f64 = 4.0;
const SCROLL_STOP_LINES: f64 = 0.005;

/// Where an orbit drag pivots: a unit direction on the globe, or a region-local point in metres.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum OrbitPivot {
    Globe(DVec3),
    Region(DVec3),
}

/// One frame of true orbit (`Alt`/`Option` + Left-drag in Unity controls).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct OrbitStep {
    pub pivot: OrbitPivot,
    /// Pointer movement while orbiting, in logical pixels (y down).
    pub delta: Vec2,
}

/// Motion for the current frame, in the same local axes as the keyboard. The duration is
/// normally the frame time. For a fast gesture it can be longer, so motion tracks finger
/// displacement even when the frame time is short.
#[derive(Resource, Default)]
pub struct FlightIntent {
    pub movement: FlightAxes,
    pub dt_s: f64,
    pub look_delta: Vec2,
    pub scroll_lines: f64,
    /// Whether scrolling dollies along the camera's look direction (Unity controls) rather than
    /// climbing/descending vertically (Minecraft controls and scripted inputs).
    pub scroll_dolly: bool,
    /// Active true orbit around a focus pivot, if orbiting this frame.
    pub orbit: Option<OrbitStep>,
    pub leave: bool,
    /// Which way the climb is being asked for right now, by any control: 1 up, −1 down, 0 not.
    /// Unlike the climb itself, which a throttle keeps after its keys are let go and a floor
    /// stops while they are still held.
    pub climb_held: f32,
    /// The view stays as the player tilted it ([`own_tilt`]), whichever way the fly moves.
    pub keep_tilt: bool,
}

impl FlightIntent {
    /// Whether the wheel's dolly alone moves the fly. It goes where the view looks, so the view keeps
    /// its angle: turned by height, it would look ahead by 100 m and the wheel could go no lower.
    fn only_zooms(&self) -> bool {
        self.scroll_dolly && self.scroll_lines != 0.0 && self.movement.move_local == Vec3::ZERO
    }

    /// `(scroll_forward, scroll_climb)` in multiples of the current height-scaled speed for a view
    /// looking `look_down_deg` below the horizontal (negative looks up). When [`Self::scroll_dolly`]
    /// is set, scrolling up moves forward along the look ray (`+cos` horizontal, `−sin` vertical);
    /// otherwise scrolling moves purely vertically ([`Self::scroll_climb`]).
    pub(crate) fn scroll_move_at(&self, look_down_deg: f64) -> (f32, f32) {
        let dt = self.dt_s.min(f64::from(MAX_STEP_S));
        if dt <= 0.0 || !self.scroll_lines.is_finite() || self.scroll_lines == 0.0 {
            return (0.0, 0.0);
        }
        if !self.scroll_dolly {
            return (
                0.0,
                (-self.scroll_lines * SCROLL_CLIMB_S_PER_LINE / dt) as f32,
            );
        }
        let dolly = self.scroll_lines * SCROLL_CLIMB_S_PER_LINE / dt;
        let rad = look_down_deg.to_radians();
        ((dolly * rad.cos()) as f32, (-dolly * rad.sin()) as f32)
    }
}

/// The flight input systems. Tools that script flight (the benches, the region tour) write
/// [`FlightIntent`] after [`Self::Gather`] and before navigation and the fly steps read it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlightInputSystems {
    /// Grabs and frees the mouse for the Minecraft controls.
    GrabMouse,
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

pub struct FlightInputPlugin;

impl Plugin for FlightInputPlugin {
    #[tracing::instrument(name = "FlightInputPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_message::<TouchInput>()
            .add_message::<WindowFocused>()
            .init_resource::<FlightIntent>()
            .init_resource::<Throttles>()
            .init_resource::<ThrottleLimits>()
            .init_resource::<AutoClimb>()
            .init_resource::<ControlScheme>()
            .init_resource::<MouseGrab>()
            .add_systems(
                PreUpdate,
                grab_mouse
                    .in_set(FlightInputSystems::GrabMouse)
                    .after(InputSystems)
                    // Also once after a switch to the classic controls, to free a grabbed mouse.
                    .run_if(
                        resource_equals(ControlScheme::Minecraft)
                            .or_else(|grab: Res<MouseGrab>| grab.grabbed),
                    ),
            )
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
    tilt: Option<Res<'w, TiltSensor>>,
    message_focus: MessageFocus<'w, 's>,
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
    screens: OpenScreens<'w>,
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

/// Which mouse drag is active in Unity controls.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
enum MouseDrag {
    #[default]
    None,
    /// Left-drag (without Alt/Opt) or Middle-drag: pans across the world.
    Pan(MouseButton),
    /// Right-drag: turns the dragonfly and tilts the view.
    Look,
    /// Alt/Opt + Left-drag: orbits around the focus pivot.
    Orbit,
}

#[derive(Default)]
struct InputState {
    view: FlightView,
    /// Last frame's view and navigation phase, for [`controls_handed_over`].
    last: Option<(FlightView, NavPhase)>,
    /// Whether last frame flew with the Minecraft controls.
    last_minecraft: Option<bool>,
    /// Left-drag look in Minecraft controls when the mouse is free.
    mouse_look: bool,
    /// Active mouse drag in Unity controls.
    mouse_drag: MouseDrag,
    /// Focus pivot locked at the start of an orbit drag.
    orbit_pivot: Option<OrbitPivot>,
    coast_scroll_lines: f64,
    gestures: Gestures,
    swipe: Swipe,
    tipped: Tipped,
    clicks: Clicks,
    destination: Option<Destination>,
    /// Whether the camera was below the fly as this pinch began.
    pinched_from_below: Option<bool>,
    /// The climb that flies itself, between frames.
    climbing: Climbing,
    /// How long the player's own tilt lasts.
    own_tilt: OwnTilt,
    /// Whether the flight keys went to a focused copyable message last frame.
    keys_were_in_text: bool,
    /// The Minecraft keys' sprint and double tap.
    minecraft: MinecraftKeys,
}

impl InputState {
    /// Whether `window` lost the focus this frame. The held state and any flight to a place go
    /// with it: their releases reach another window.
    fn read_focus<'e>(
        &mut self,
        events: impl Iterator<Item = &'e WindowFocused>,
        window: Option<Entity>,
    ) -> bool {
        let mut lost = false;
        for event in events {
            if window == Some(event.window) && !event.focused {
                lost = true;
                self.mouse_look = false;
                self.mouse_drag = MouseDrag::None;
                self.orbit_pivot = None;
                self.gestures = Gestures::default();
                self.clicks = Clicks::default();
                self.destination = None;
                self.minecraft.reset();
            }
        }
        lost
    }
}

/// One frame's reading of the input devices and the game's state, for [`decide_intent`].
struct Frame<'k> {
    view: FlightView,
    phase: NavPhase,
    /// The game took the controls or the world changed since last frame.
    handed_over: bool,
    /// The player switched the controls since last frame.
    switched: bool,
    minecraft: bool,
    grabbed: bool,
    /// A modal (the credits) covers the world.
    modal: bool,
    over_ui: bool,
    /// A mouse button went down that is not part of a double-click (or the right-click).
    mouse_pressed: bool,
    mouse_look: Vec2,
    /// Mouse pan delta in logical pixels (y down), while Left-dragging (no Alt) or Middle-dragging
    /// in Unity controls.
    mouse_pan: Vec2,
    /// Mouse orbit delta in logical pixels (y down), while `Alt`/`Option` + Left-dragging in Unity
    /// controls.
    mouse_orbit: Vec2,
    /// Whether an orbit drag is active this frame.
    orbiting: bool,
    /// Whether an orbit drag started on this frame (pick a fresh pivot).
    orbit_started: bool,
    raw_scroll_lines: f64,
    lost_focus: bool,
    window_focused: bool,
    /// The window's shorter side (px).
    short_side: f32,
    touch: TouchIntent,
    /// How the phone is held, while it steers.
    tilt: Option<Reading>,
    /// Where a double-click (or the Minecraft right-click) asks to fly.
    double_click: Option<Vec2>,
    dt_s: f64,
    now_s: f64,
    /// The keys, or none while a copyable message holds the focus.
    keys: &'k ButtonInput<KeyCode>,
    /// The focus just left a copyable message with a combo still held.
    focus_left_text: bool,
    mac: bool,
}

/// What a frame's input asks for, before any flight to a place is picked.
#[derive(Debug, PartialEq)]
struct Asked {
    throttles: Throttles,
    held: FlightAxes,
    travel_s: Vec3,
    look_delta: Vec2,
    scroll_lines: f64,
    leave: bool,
    /// [`FlightIntent::climb_held`].
    climb_held: f32,
    /// Where to pick a flight to a place, if anywhere.
    pick_at: Option<Vec2>,
    /// The multiple of the climb that flies itself ([`AutoClimb`]), over the keys'.
    climb: Option<f32>,
}

/// What decides which keys and drags steer, and whether a nymph is steered.
type Steering<'w> = (
    Option<Res<'w, ControlScheme>>,
    Option<Res<'w, MouseGrab>>,
    Option<Res<'w, DiveState>>,
);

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
    (scheme, grab, dive): Steering,
    (mut auto_climb, mut output): (ResMut<AutoClimb>, ResMut<FlightIntent>),
) {
    let no_keys = ButtonInput::<KeyCode>::default();
    let mut frame = read_frame(
        &mut devices,
        &ui,
        nav.as_ref().map_or(NavPhase::Globe, |n| n.phase),
        region_state.as_deref(),
        (&time, &real),
        &mut state,
        (scheme.as_deref(), grab.as_deref()),
        &no_keys,
    );
    let in_water = dive.as_ref().is_some_and(|d| d.holds_navigation());
    if !in_water && low(&frame, *limits) {
        // The camera looks ahead from behind the fly there (owner, 2026-12-27).
        frame.touch.spread = 0.0;
    }
    let mut asked = decide_intent(&mut state, &frame, *throttles, *limits);
    if !frame.touch.down || frame.touch.started {
        state.pinched_from_below = None;
    }
    if frame.touch.spread != 0.0 {
        // Spreading brings what is seen past the fly closer, as on a map (owner, 2026-12-24): the
        // ground, or from under the fly what is above it.
        let below = || target_world.camera_below_fly(frame.view);
        if *state.pinched_from_below.get_or_insert_with(below) {
            asked.travel_s.y = -asked.travel_s.y;
        }
    }
    let mut climb = *auto_climb;
    if state.climbing.redirected(climb) {
        // `Stop`, or a turn the other way, ends the flight to a place as well.
        state.destination = None;
    }
    // Under the water there is no flight to a place: what is on screen lies in the murk.
    if in_water {
        state.destination = None;
        asked.pick_at = None;
    }
    if let Some(position) = asked.pick_at {
        state.destination = target_world.pick(frame.view, position);
        if state.destination.is_some() {
            // The destination flight takes the controls. No key is held (it would have
            // interrupted), so the keys stepped nothing this frame: stopping after their step
            // is stopping before it.
            asked.throttles.stop();
            if frame.touch.double_tap.is_some() {
                climb = state.climbing.begin_for_place(climb);
            }
        }
    }
    let around = Around {
        drop_m: target_world.drop_m(frame.view).filter(|_| !in_water),
        water: dive.map_or_else(DiveState::default, |d| *d),
        limits: *limits,
    };
    let to_place = state.destination.is_some();
    let climb = state
        .climbing
        .step(climb, &frame, &mut asked, &around, to_place);
    auto_climb.set_if_neq(climb);
    tip(&mut state.tipped, &frame, to_place, &mut asked);
    let (next, mut intent) = finish_intent(asked, &frame, to_place, *limits);
    if !frame.minecraft && intent.scroll_lines != 0.0 && intent.climb_held == 0.0 {
        let look_down = target_world.look_down_deg(frame.view);
        let (_, vertical) = intent.scroll_move_at(look_down);
        if vertical != 0.0 {
            intent.climb_held = vertical.signum();
        }
    }
    if frame.orbiting {
        if frame.orbit_started || state.orbit_pivot.is_none() {
            state.orbit_pivot = target_world.pick_orbit_pivot(frame.view, in_water);
        }
        if let Some(pivot) = state.orbit_pivot
            && frame.mouse_orbit != Vec2::ZERO
        {
            intent.orbit = Some(OrbitStep {
                pivot,
                delta: frame.mouse_orbit,
            });
        }
    } else {
        state.orbit_pivot = None;
    }
    if *throttles != next {
        *throttles = next;
    }
    if let Some(destination) = state.destination
        && !target_world.steer(frame.view, destination, &mut intent)
    {
        state.destination = None;
        state.climbing.arrived();
    }
    intent.keep_tilt = state.own_tilt.step(&frame, &intent, *limits) || intent.only_zooms();
    *output = intent;
}

/// Whether the fly is so low over a region that pinching and spreading do nothing and a tilt made
/// by touch ends.
fn low(f: &Frame, limits: ThrottleLimits) -> bool {
    f.view == FlightView::Region && f64::from(limits.agl_m) < TOUCH_LOW_AGL_M
}

/// Mouse drag and motion readings extracted by [`read_mouse_drag`].
struct MouseReading {
    pressed: bool,
    look: Vec2,
    pan: Vec2,
    orbit: Vec2,
    orbiting: bool,
    orbit_started: bool,
}

/// Updates the active mouse drag state for one frame and returns the resulting look, pan and
/// orbit deltas.
#[expect(clippy::too_many_arguments, reason = "mouse drag state update")]
fn read_mouse_drag(
    state: &mut InputState,
    mouse: Option<&ButtonInput<MouseButton>>,
    motion: Vec2,
    minecraft: bool,
    grabbed: bool,
    view: FlightView,
    modal: bool,
    over_ui: bool,
    alt_held: bool,
) -> MouseReading {
    let controllable = view != FlightView::Uncontrolled;
    let mut pressed = false;
    let mut orbit_started = false;
    if let Some(mouse) = mouse {
        if minecraft {
            state.mouse_drag = MouseDrag::None;
            state.orbit_pivot = None;
            if mouse.just_pressed(MouseButton::Left) {
                state.mouse_look = !over_ui && controllable;
            } else if !mouse.pressed(MouseButton::Left) {
                state.mouse_look = false;
            }
        } else {
            state.mouse_look = false;
            orbit_started = update_unity_drag(state, mouse, controllable, modal, over_ui, alt_held);
        }
        pressed = mouse.get_just_pressed().next().is_some();
    }
    let look_active = controllable
        && ((minecraft && (state.mouse_look || grabbed))
            || (!minecraft && state.mouse_drag == MouseDrag::Look));
    let pan_active = controllable && !minecraft && matches!(state.mouse_drag, MouseDrag::Pan(_));
    let orbiting = controllable && !minecraft && state.mouse_drag == MouseDrag::Orbit;
    MouseReading {
        pressed,
        look: if look_active { motion } else { Vec2::ZERO },
        pan: if pan_active { motion } else { Vec2::ZERO },
        orbit: if orbiting { motion } else { Vec2::ZERO },
        orbiting,
        orbit_started,
    }
}

/// Updates [`InputState::mouse_drag`] for Unity controls and returns whether a new orbit drag
/// began this frame.
fn update_unity_drag(
    state: &mut InputState,
    mouse: &ButtonInput<MouseButton>,
    controllable: bool,
    modal: bool,
    over_ui: bool,
    alt_held: bool,
) -> bool {
    let still_down = match state.mouse_drag {
        MouseDrag::None => false,
        MouseDrag::Pan(button) => mouse.pressed(button),
        MouseDrag::Look => mouse.pressed(MouseButton::Right),
        MouseDrag::Orbit => mouse.pressed(MouseButton::Left),
    };
    if !still_down || !controllable || modal {
        state.mouse_drag = MouseDrag::None;
        state.orbit_pivot = None;
    }
    if over_ui || !controllable {
        return false;
    }
    if mouse.just_pressed(MouseButton::Right) {
        state.mouse_drag = MouseDrag::Look;
        state.orbit_pivot = None;
    } else if mouse.just_pressed(MouseButton::Middle) {
        state.mouse_drag = MouseDrag::Pan(MouseButton::Middle);
        state.orbit_pivot = None;
    } else if mouse.just_pressed(MouseButton::Left) {
        state.orbit_pivot = None;
        if alt_held {
            state.mouse_drag = MouseDrag::Orbit;
            return true;
        }
        state.mouse_drag = MouseDrag::Pan(MouseButton::Left);
    }
    false
}

/// Reads the scroll wheel delta in scroll lines, zero when over the UI or non-finite.
fn read_scroll_lines(scroll: Option<&AccumulatedMouseScroll>, over_ui: bool) -> f64 {
    let lines = scroll.filter(|_| !over_ui).map_or(0.0, |s| match s.unit {
        MouseScrollUnit::Line => f64::from(s.delta.y),
        MouseScrollUnit::Pixel => f64::from(s.delta.y / PIXELS_PER_LINE),
    });
    if lines.is_finite() { lines } else { 0.0 }
}

/// Reads the fly-to click for the active scheme: right-click in Minecraft controls, plain Left
/// double-click (without `Alt`/`Option`) in Unity controls.
fn read_fly_to_click(
    clicks: &mut Clicks,
    mouse: Option<&ButtonInput<MouseButton>>,
    window: Option<&Window>,
    (minecraft, grabbed): (bool, bool),
    over_ui: bool,
    alt_held: bool,
    now_s: f64,
) -> Option<Vec2> {
    let mouse = mouse?;
    if minecraft {
        let w = window?;
        let at = if grabbed {
            Some(w.size() * 0.5)
        } else {
            w.cursor_position().filter(|_| !over_ui)
        };
        return at.filter(|_| mouse.just_pressed(MouseButton::Right));
    }
    clicks.read(
        mouse,
        window.and_then(Window::cursor_position),
        now_s,
        over_ui || alt_held,
    )
}

/// Reads the devices for one frame: the button, motion, scroll, focus and touch events, and
/// the gestures and clicks they complete. Resets the held state when the view changes or the
/// window loses the focus.
#[expect(
    clippy::too_many_arguments,
    reason = "the gather step of a Bevy system"
)]
fn read_frame<'k>(
    devices: &'k mut Devices,
    ui: &TouchUi,
    phase: NavPhase,
    region_state: Option<&State<RegionState>>,
    (time, real): (&Time, &Time<Real>),
    state: &mut InputState,
    (scheme, grab): (Option<&ControlScheme>, Option<&MouseGrab>),
    no_keys: &'k ButtonInput<KeyCode>,
) -> Frame<'k> {
    let minecraft = scheme.is_some_and(|s| *s == ControlScheme::Minecraft);
    let grabbed = minecraft && grab.is_some_and(|g| g.grabbed);
    let view = flight_view(region_state, phase);
    let handed_over = state
        .last
        .replace((view, phase))
        .is_some_and(|before| controls_handed_over(before, (view, phase)));
    let switched = state
        .last_minecraft
        .replace(minecraft)
        .is_some_and(|before| before != minecraft);
    if switched || state.view != view {
        if state.view != view {
            state.view = view;
            state.gestures.cancel_taps();
        }
        state.mouse_look = false;
        state.mouse_drag = MouseDrag::None;
        state.orbit_pivot = None;
        state.clicks = Clicks::default();
        state.minecraft.reset();
    }
    let modal = ui.screens.any();
    // A grabbed mouse has no pointer: whatever its hidden cursor is over, it flies.
    let over_ui = (!grabbed && ui.pointer_over_ui.as_ref().is_some_and(|o| o.0)) || modal;
    let in_text = devices.message_focus.shown_message_has_focus();
    let keys = if in_text {
        no_keys
    } else {
        devices.keys.as_deref().unwrap_or(no_keys)
    };
    let focus_left_text = std::mem::replace(&mut state.keys_were_in_text, in_text) && !in_text;
    let alt_held = keys.any_pressed(ORBIT_MODIFIERS);
    let motion = devices.motion.as_ref().map_or(Vec2::ZERO, |m| m.delta);
    let mouse_in = read_mouse_drag(
        state,
        devices.mouse.as_deref(),
        motion,
        minecraft,
        grabbed,
        view,
        modal,
        over_ui,
        alt_held,
    );
    let raw_scroll_lines = read_scroll_lines(devices.scroll.as_deref(), over_ui);

    let window = ui.window.single().ok();
    let lost_focus = state.read_focus(devices.focus.read(), window.map(|(id, _)| id));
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

    let double_click = read_fly_to_click(
        &mut state.clicks,
        devices.mouse.as_deref(),
        window.map(|(_, w)| w),
        (minecraft, grabbed),
        over_ui,
        alt_held,
        real.elapsed_secs_f64(),
    );
    let mouse_pressed = mouse_in.pressed && double_click.is_none();
    let (mouse_look, mouse_pan) = if double_click.is_some() {
        (Vec2::ZERO, Vec2::ZERO)
    } else {
        (mouse_in.look, mouse_in.pan)
    };
    Frame {
        view,
        phase,
        handed_over,
        switched,
        minecraft,
        grabbed,
        modal,
        over_ui,
        mouse_pressed,
        mouse_look,
        mouse_pan,
        mouse_orbit: mouse_in.orbit,
        orbiting: mouse_in.orbiting,
        orbit_started: mouse_in.orbit_started,
        raw_scroll_lines,
        lost_focus,
        window_focused: window.is_none_or(|(_, w)| w.focused),
        short_side: window.map_or(1.0, |(_, w)| w.width().min(w.height()).max(1.0)),
        touch,
        tilt: devices
            .tilt
            .as_ref()
            .filter(|_| window.is_some_and(|(_, w)| is_sideways(w)))
            .and_then(|t| t.reading()),
        double_click,
        dt_s: time.delta_secs_f64().min(f64::from(MAX_STEP_S)),
        now_s: real.elapsed_secs_f64(),
        keys,
        focus_left_text,
        mac: platform_is_mac(),
    }
}

/// Steps the glide that the fly's last swipe left it with.
fn step_glide(swipe: &mut Swipe, f: &Frame, throttles: &mut Throttles, max_cruise: f32) {
    if f.handed_over || f.modal || f.lost_focus || f.view == FlightView::Uncontrolled {
        // No swipe goes on through these; the glide goes with the throttles.
        *swipe = Swipe::default();
        return;
    }
    let dt_s = f.dt_s as f32;
    let glide = swipe.step(throttles.glide(), &f.touch, f.short_side, dt_s, max_cruise);
    throttles.set_glide(glide);
}

/// Updates the throttles for scheme switches, world handovers, and text-focus transitions before
/// this frame's keys run.
fn throttles_before(mut throttles: Throttles, f: &Frame) -> Throttles {
    if f.switched {
        throttles.stop();
    } else if f.handed_over
        && f.view == FlightView::Region
        && matches!(f.phase, NavPhase::Hopping { .. })
    {
        throttles.cross_clouds();
    } else if f.handed_over {
        throttles.stop();
    }
    if f.focus_left_text {
        throttles.spend_held_combos(f.keys, f.mac);
    }
    throttles
}

/// Whether this frame's input interrupts an active flight to a place.
fn destination_interrupted(
    f: &Frame,
    travel_s: Vec3,
    keys_active: KeyActivity,
    scroll_lines: f64,
    leave: bool,
) -> bool {
    f.modal
        || f.mouse_pressed
        || f.touch.look != Vec2::ZERO
        || travel_s != Vec3::ZERO
        || keys_active.any_held
        || (f.mouse_look != Vec2::ZERO && !f.grabbed)
        || f.mouse_orbit != Vec2::ZERO
        || f.orbiting
        || f.raw_scroll_lines != 0.0
        || scroll_lines != 0.0
        || leave
}

/// What the frame's input asks for: the throttles stepped by the keys and limited, the held
/// axes, touch travel, look, coasting scroll and whether to leave, and where to pick a flight
/// to a place. Clears a flight to a place that any input interrupts.
fn decide_intent(
    state: &mut InputState,
    f: &Frame,
    throttles: Throttles,
    limits: ThrottleLimits,
) -> Asked {
    let (view, phase, keys, dt_s) = (f.view, f.phase, f.keys, f.dt_s);
    let mut next = throttles_before(throttles, f);
    let (held, keys_active) = if f.minecraft {
        state.minecraft.step(keys, f.now_s)
    } else {
        unity_step(keys)
    };
    step_glide(&mut state.swipe, f, &mut next, limits.max_cruise);
    if view == FlightView::Uncontrolled {
        next.stop();
    }
    apply_limits(&mut next, limits);
    let leave = keys.just_pressed(LEAVE_KEY);
    let pan_travel = Vec2::new(-f.mouse_pan.x, -f.mouse_pan.y);
    let travel = (f.touch.travel + pan_travel) * (SCREEN_S / f.short_side);
    let travel_s = Vec3::new(travel.x, -f.touch.spread * SPREAD_S, travel.y);
    let key_look_px =
        -held.pitch * KEY_PITCH_DEG_PER_S.to_radians() * dt_s as f32 / LOOK_RADIANS_PER_PX;
    let look_delta = f.mouse_look + f.touch.look + Vec2::new(0.0, key_look_px);
    let scroll_lines = if view != FlightView::Uncontrolled
        && !f.over_ui
        && !f.lost_focus
        && f.window_focused
        && !keys_active.climb_combo_held
    {
        step_scroll(&mut state.coast_scroll_lines, f.raw_scroll_lines, dt_s)
    } else {
        state.coast_scroll_lines = 0.0;
        0.0
    };

    let can_target =
        (phase == NavPhase::Globe || phase.is_flying()) && view != FlightView::Uncontrolled;
    let interrupted = destination_interrupted(f, travel_s, keys_active, scroll_lines, leave);
    if !can_target || interrupted || f.touch.started {
        state.destination = None;
    }
    let scroll_climb_sign = if f.minecraft {
        -scroll_lines as f32
    } else {
        0.0
    };
    Asked {
        throttles: next,
        held,
        travel_s,
        look_delta,
        scroll_lines,
        leave,
        climb_held: [keys_active.climb, scroll_climb_sign]
            .into_iter()
            .find(|c| *c != 0.0)
            .map_or(0.0, f32::signum),
        pick_at: (can_target && !interrupted)
            .then(|| f.touch.double_tap.or(f.double_click))
            .flatten(),
        climb: None,
    }
}

/// Adds what tipping the phone asks for. A flight to a place turns the fly by itself, but the view
/// still tilts.
fn tip(tipped: &mut Tipped, f: &Frame, to_place: bool, asked: &mut Asked) {
    let steer = tipped.step(f.tilt, f.dt_s as f32);
    if f.modal || f.view == FlightView::Uncontrolled {
        return;
    }
    asked.look_delta.y -= steer.look_up / LOOK_RADIANS_PER_PX;
    if !to_place {
        asked.held.turn = (asked.held.turn + steer.turn).clamp(-1.0, 1.0);
    }
}

/// The throttles to keep and the frame's flight intent, once any flight to a place is known.
fn finish_intent(
    asked: Asked,
    f: &Frame,
    to_place: bool,
    limits: ThrottleLimits,
) -> (Throttles, FlightIntent) {
    let Asked {
        throttles: next,
        mut held,
        travel_s,
        look_delta,
        scroll_lines,
        leave,
        mut climb_held,
        climb,
        ..
    } = asked;
    if f.view == FlightView::Uncontrolled || to_place {
        held.move_local = Vec3::ZERO;
    } else if f.minecraft {
        limit_cruise(&mut held, limits.max_cruise);
        speed_up_climb(&mut held, limits.agl_m);
    } else {
        // Unity controls: held keys capped by the globe's speed cap and scaled vertically with
        // height. Any programmatic throttles (used by legacy tests/tools) also apply if non-zero.
        if next.cruise() != 0.0 {
            held.move_local.z = -next.cruise();
        }
        if next.climb() != 0.0 {
            held.move_local.y = next.climb();
        } else {
            unity::speed_up_climb(&mut held, limits.agl_m);
        }
        limit_horizontal(&mut held, limits.max_cruise);
    }
    let glide = next.glide();
    if glide != Vec2::ZERO {
        held.move_local.x = (held.move_local.x + glide.x).clamp(-1.0, 1.0);
        held.move_local.z += glide.y;
        limit_cruise(&mut held, limits.max_cruise);
    }
    if let Some(multiple) = climb {
        held.move_local.y = multiple;
        climb_held = multiple.signum();
    }
    let (movement, dt_s) = combine_movement(held, travel_s, f.dt_s);
    (
        next,
        FlightIntent {
            movement,
            dt_s,
            look_delta,
            scroll_lines,
            scroll_dolly: !f.minecraft,
            orbit: None,
            leave,
            climb_held,
            keep_tilt: false,
        },
    )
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

/// Grabs and frees the mouse for the Minecraft controls ([`MouseGrab`]): a left click on the
/// world (not on the HUD, not under the credits or the tally) grabs it; `Esc` frees it, and is then spent,
/// so it does not open the credits too (Minecraft's `Esc` frees the mouse first). Losing the
/// window's focus frees it, as do switching to the classic controls and the browser ending its
/// pointer lock (its own `Esc`).
/// While grabbed the cursor is hidden and locked; where the platform can only confine it
/// (Windows, X11), it is put back at the centre each frame, so it never reaches the HUD.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn grab_mouse(
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    keys: Option<ResMut<ButtonInput<KeyCode>>>,
    mut focus: MessageReader<WindowFocused>,
    pointer_over_ui: Option<Res<PointerOverUi>>,
    screens: OpenScreens,
    scheme: Res<ControlScheme>,
    mut windows: Query<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
    real: Res<Time<Real>>,
    mut grab: ResMut<MouseGrab>,
    mut lock: Local<web_lock::PointerLock>,
) {
    let Ok((mut window, mut cursor)) = windows.single_mut() else {
        return;
    };
    let lost_focus = focus.read().any(|e| !e.focused) || !window.focused;
    let screen_open = screens.any();
    let mut next = grab.grabbed;
    if grab.grabbed {
        let escape = keys.as_ref().is_some_and(|k| k.just_pressed(CREDITS_KEY));
        if escape || lock.lost(real.elapsed_secs_f64()) {
            if let Some(mut keys) = keys {
                // The `Esc` that freed the mouse is spent.
                keys.clear_just_pressed(CREDITS_KEY);
            }
            next = false;
        }
        if lost_focus || screen_open || *scheme != ControlScheme::Minecraft {
            next = false;
        }
    } else {
        let over_ui = pointer_over_ui.is_some_and(|o| o.0);
        let clicked = mouse
            .as_ref()
            .is_some_and(|m| m.just_pressed(MouseButton::Left));
        next = clicked && !over_ui && !screen_open && !lost_focus;
    }
    if next != grab.grabbed {
        grab.grabbed = next;
        lock.requested(next, real.elapsed_secs_f64());
        let (grab_mode, visible) = if next {
            (CursorGrabMode::Locked, false)
        } else {
            (CursorGrabMode::None, true)
        };
        cursor.grab_mode = grab_mode;
        cursor.visible = visible;
        info!(grabbed = next, "mouse grab");
    }
    // Locked falls back to confined where the platform cannot lock (Windows, X11).
    if next && cfg!(not(any(target_os = "macos", target_arch = "wasm32"))) {
        let centre = window.size() * 0.5;
        if window.cursor_position() != Some(centre) {
            window.set_cursor_position(Some(centre));
        }
    }
}

/// The browser's pointer lock, which the page asks for and the browser can end on its own
/// (its `Esc`, or a refused request). Natively the window keeps the grab until told.
mod web_lock {
    /// How long a requested lock may take to show before it counts as refused.
    #[cfg(target_arch = "wasm32")]
    const GRANT_WAIT_S: f64 = 1.0;

    #[derive(Default)]
    pub(super) struct PointerLock {
        /// When the lock was asked for, while it has not shown yet.
        #[cfg(target_arch = "wasm32")]
        asked_s: Option<f64>,
        /// The lock has shown since it was asked for.
        #[cfg(target_arch = "wasm32")]
        seen: bool,
    }

    #[cfg(target_arch = "wasm32")]
    impl PointerLock {
        /// The grab was asked for (`true`) or freed at `now_s`.
        pub(super) fn requested(&mut self, grab: bool, now_s: f64) {
            self.asked_s = grab.then_some(now_s);
            self.seen = false;
        }

        /// Whether the browser ended the lock (or never granted it) while the game holds the
        /// mouse grabbed.
        pub(super) fn lost(&mut self, now_s: f64) -> bool {
            let locked = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.pointer_lock_element())
                .is_some();
            if locked {
                self.seen = true;
                self.asked_s = None;
                return false;
            }
            self.seen || self.asked_s.is_some_and(|at| now_s - at > GRANT_WAIT_S)
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    impl PointerLock {
        pub(super) fn requested(&mut self, _grab: bool, _now_s: f64) {}

        /// Never: natively nothing but the game frees the grab.
        pub(super) fn lost(&mut self, _now_s: f64) -> bool {
            false
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
