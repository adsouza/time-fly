//! Maps the keys into the same flight axes as other controls: two throttles (cruise and climb)
//! the keys step, and the arrows' momentary turn, strafe and view pitch.

use bevy::prelude::*;

/// The cruise throttle's range, in multiples of the fly's height-scaled speed: reverse at 1x at
/// most, forward up to 4x (the old boost).
pub const CRUISE_RANGE: (f32, f32) = (-1.0, 4.0);
/// The climb throttle's range: descend up to 4x (F1's fast descent), climb at 1x at most.
pub const CLIMB_RANGE: (f32, f32) = (-4.0, 1.0);
/// The climb axis's range ([`clamp_axes`]): the throttle's fastest descent both ways. The
/// throttle still climbs at 1x at most; the Minecraft keys climb faster high up
/// ([`timefly_core::flight::speed::held_climb_multiple`]).
pub const CLIMB_AXIS_RANGE: (f32, f32) = (CLIMB_RANGE.0, -CLIMB_RANGE.0);

/// Local movement and turning. The movement carries speed multiples, not directions alone.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FlightAxes {
    /// See [`crate::fly_camera::FlyInput::move_local`]: `x` strafe in [-1, 1], `y` the climb
    /// multiple in [`CLIMB_AXIS_RANGE`], `z` the negated cruise multiple (`-z` forward, so `z` is in
    /// `-CRUISE_RANGE.1..=-CRUISE_RANGE.0`).
    pub move_local: Vec3,
    /// See [`crate::fly_camera::FlyInput::turn`].
    pub turn: f32,
    /// The view pitch's rate in [-1, 1] (`↑` / `↓`): `+1` looks up. `gather_intent` turns it
    /// into a vertical look drag of `-pitch` × [`KEY_PITCH_DEG_PER_S`] (dragging down, `+y`,
    /// looks further down), so both worlds' tilt limits apply; the flight models do not read it.
    pub pitch: f32,
}

/// `move_local` limited to the axes' ranges: `x` to ±1, `y` to [`CLIMB_AXIS_RANGE`], `z` to
/// the negated [`CRUISE_RANGE`].
pub fn clamp_axes(move_local: Vec3) -> Vec3 {
    Vec3::new(
        move_local.x.clamp(-1.0, 1.0),
        move_local.y.clamp(CLIMB_AXIS_RANGE.0, CLIMB_AXIS_RANGE.1),
        move_local.z.clamp(-CRUISE_RANGE.1, -CRUISE_RANGE.0),
    )
}

/// Whether `navigator.platform` names a Mac (`"MacIntel"` in every current Mac browser).
pub fn is_mac_platform(platform: &str) -> bool {
    platform.starts_with("Mac")
}

/// Whether the game runs on a Mac: natively by the target, on the web by `navigator.platform`
/// (read once). A Mac browser has the native app's clash (Mission Control is the system's, so a
/// page cannot take the keys back), and elsewhere a browser's `Alt` with the arrows is Back and
/// Forward, so the web follows the machine, not the build.
pub fn platform_is_mac() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        static MAC: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *MAC.get_or_init(|| {
            web_sys::window()
                .and_then(|w| w.navigator().platform().ok())
                .is_some_and(|p| is_mac_platform(&p))
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        cfg!(target_os = "macos")
    }
}

/// One step of either throttle, in multiples of the height-scaled speed. The ranges' ends are
/// whole steps, so a throttle stays on this grid.
pub const THROTTLE_STEP: f32 = 0.25;
/// How long a throttle combo is held before it repeats, timed by the frame clock (never the OS
/// key repeat, which differs by platform and setting).
pub const REPEAT_DELAY_S: f64 = 0.4;
/// How often a held throttle combo repeats after [`REPEAT_DELAY_S`].
pub const REPEAT_EVERY_S: f64 = 0.2;
/// How fast `↑` / `↓` tilt the view.
pub const KEY_PITCH_DEG_PER_S: f32 = 45.0;

/// Float slack for held time landing exactly on a repeat (8 × 0.05 s is 0.4 s held).
const REPEAT_SLACK_S: f64 = 1e-9;

/// The altitude modifier keys, which with `↑` / `↓` step the climb throttle, on a Mac or not,
/// natively or in a browser alike:
/// - `Option` on a Mac, where `Ctrl+↑` opens Mission Control and `Ctrl+←` / `→` switch Spaces
///   (in a browser too: the system takes them first). Not `Cmd`: `⌘Q` quits.
/// - `Ctrl` elsewhere. With only the arrows it reaches no browser shortcut a page cannot take
///   (ruling F-1's trouble was `Ctrl+W`), and `Alt` with the arrows is Back and Forward there.
pub fn altitude_modifiers(mac: bool) -> &'static [KeyCode] {
    if mac {
        &[KeyCode::AltLeft, KeyCode::AltRight]
    } else {
        &[KeyCode::ControlLeft, KeyCode::ControlRight]
    }
}

/// This machine's altitude modifiers ([`altitude_modifiers`], [`platform_is_mac`]).
pub fn altitude_modifiers_here() -> &'static [KeyCode] {
    altitude_modifiers(platform_is_mac())
}

/// One throttle combo's hold.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hold {
    /// Not held.
    #[default]
    Released,
    /// Held (it stepped when it became active); the next repeat comes after this much more
    /// held time.
    Held { next_repeat_s: f64 },
    /// Held through a stop: it steps again only once released and pressed anew.
    Spent,
}

impl Hold {
    /// The steps this frame for a combo `active` this frame, `dt_s` long: one on the frame it
    /// becomes active, then one each time its held time (the activating frame's included)
    /// reaches [`REPEAT_DELAY_S`] + k × [`REPEAT_EVERY_S`].
    fn advance(&mut self, active: bool, dt_s: f64) -> u32 {
        let (mut steps, mut next) = match (*self, active) {
            (_, false) => {
                *self = Hold::Released;
                return 0;
            }
            (Hold::Spent, true) => return 0,
            (Hold::Released, true) => (1, REPEAT_DELAY_S),
            (Hold::Held { next_repeat_s }, true) => (0, next_repeat_s),
        };
        next -= dt_s;
        while next <= REPEAT_SLACK_S {
            steps += 1;
            next += REPEAT_EVERY_S;
        }
        *self = Hold::Held {
            next_repeat_s: next,
        };
        steps
    }

    fn stop(&mut self) {
        if *self != Hold::Released {
            *self = Hold::Spent;
        }
    }
}

/// The four throttle combos' holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Holds {
    cruise_up: Hold,
    cruise_down: Hold,
    climb_up: Hold,
    climb_down: Hold,
}

impl Holds {
    fn each(&mut self) -> [&mut Hold; 4] {
        [
            &mut self.cruise_up,
            &mut self.cruise_down,
            &mut self.climb_up,
            &mut self.climb_down,
        ]
    }
}

/// The cruise and climb throttles: speed multiples the keys set and leave set, in
/// [`CRUISE_RANGE`] and [`CLIMB_RANGE`], with each step combo's hold.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Throttles {
    cruise: f32,
    climb: f32,
    holds: Holds,
}

impl Throttles {
    /// The cruise multiple: forward above zero, backward below.
    pub fn cruise(&self) -> f32 {
        self.cruise
    }

    /// The climb multiple: up above zero, down below.
    pub fn climb(&self) -> f32 {
        self.climb
    }

    /// Sets both throttles, clamped to their ranges (for tests and tools); the holds are kept.
    pub fn set(&mut self, cruise: f32, climb: f32) {
        self.cruise = cruise.clamp(CRUISE_RANGE.0, CRUISE_RANGE.1);
        self.climb = climb.clamp(CLIMB_RANGE.0, CLIMB_RANGE.1);
    }

    /// Marks every combo the `keys` hold as spent: it steps again only once released and
    /// pressed anew (for keys that were held while something else had them).
    pub fn spend_held_combos(&mut self, keys: &ButtonInput<KeyCode>, mac: bool) {
        for (hold, active) in self.holds.each().into_iter().zip(combos(keys, mac)) {
            if active {
                *hold = Hold::Spent;
            }
        }
    }

    /// Keep moving through a region crossing. Cap once even if loading takes many frames.
    pub(crate) fn cross_clouds(&mut self) {
        let cruise = self.cruise.min(3.0);
        self.stop();
        self.cruise = cruise;
    }

    /// Stop cruising after an impact. A held cruise key must be released to restart.
    pub(crate) fn stop_cruise(&mut self) {
        self.cruise = 0.0;
        self.holds.cruise_up.stop();
        self.holds.cruise_down.stop();
    }

    /// Both throttles to zero; a combo held through the stop steps again only once pressed
    /// anew.
    pub fn stop(&mut self) {
        self.cruise = 0.0;
        self.climb = 0.0;
        for hold in self.holds.each() {
            hold.stop();
        }
    }
}

/// What the keys did this frame, beside the axes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyActivity {
    /// A bound key (an arrow, `Shift`, the altitude modifier or `Space`) is held.
    pub any_held: bool,
    /// The climb combo (the altitude modifier with `↑` or `↓`) is held.
    pub climb_combo_held: bool,
}

/// Which throttle combos the keys hold: cruise up, cruise down, climb up, climb down.
fn combos(keys: &ButtonInput<KeyCode>, mac: bool) -> [bool; 4] {
    let modifier = keys.any_pressed(altitude_modifiers(mac).iter().copied());
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let up = keys.pressed(KeyCode::ArrowUp);
    let down = keys.pressed(KeyCode::ArrowDown);
    let cruising = !modifier && shift;
    [
        cruising && up,
        cruising && down,
        modifier && up,
        modifier && down,
    ]
}

/// One frame of the keys (`dt_s` long; `mac` picks the altitude modifier's table,
/// [`altitude_modifiers`]):
/// - the altitude modifier with `↑` / `↓` steps the climb throttle up or down; else `Shift`
///   with `↑` / `↓` steps the cruise throttle; else `↑` / `↓` pitch the view while held. A combo
///   steps by [`THROTTLE_STEP`] on the frame it becomes active, then repeats after
///   [`REPEAT_DELAY_S`] held, every [`REPEAT_EVERY_S`]; the values clamp to their ranges;
/// - `Shift` with `←` / `→` strafes while held (and does not turn); otherwise `←` / `→` turn
///   (`→` is `+1`), with or without the altitude modifier;
/// - `Space` pressed stops both throttles ([`Throttles::stop`]).
///
/// The axes are `move_local = (strafe, climb, -cruise)`, `turn` and `pitch`.
pub fn throttle_step(
    mut throttles: Throttles,
    keys: &ButtonInput<KeyCode>,
    dt_s: f64,
    mac: bool,
) -> (Throttles, FlightAxes, KeyActivity) {
    // A frame time that is no number, infinite or negative counts as no time held.
    let dt_s = if dt_s.is_finite() { dt_s.max(0.0) } else { 0.0 };
    let held = |codes: &[KeyCode]| keys.any_pressed(codes.iter().copied());
    let axis = |plus: bool, minus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
    let shifts = [KeyCode::ShiftLeft, KeyCode::ShiftRight];
    let modifier = held(altitude_modifiers(mac));
    let shift = held(&shifts);
    let up = keys.pressed(KeyCode::ArrowUp);
    let down = keys.pressed(KeyCode::ArrowDown);
    let left = keys.pressed(KeyCode::ArrowLeft);
    let right = keys.pressed(KeyCode::ArrowRight);
    let space = keys.pressed(KeyCode::Space);

    let climbing = modifier;
    let combos = combos(keys, mac);
    if keys.just_pressed(KeyCode::Space) {
        throttles.set(0.0, 0.0);
        // A combo released on the stop frame must be ready for the very next press.
        for (hold, active) in throttles.holds.each().into_iter().zip(combos) {
            *hold = if active { Hold::Spent } else { Hold::Released };
        }
    } else {
        let [cruise_up, cruise_down, climb_up, climb_down] = combos;
        let h = &mut throttles.holds;
        // A tap entirely between updates has a press edge but is no longer held.
        // Only held chords participate in repeat timing.
        let steps = |hold: &mut Hold, active, key, modified: bool| {
            let tapped =
                modified && keys.just_pressed(key) && !keys.pressed(key) && *hold != Hold::Spent;
            hold.advance(active, dt_s) as f32 + f32::from(u8::from(tapped))
        };
        let cruising = shift && !modifier;
        let cruise = steps(&mut h.cruise_up, cruise_up, KeyCode::ArrowUp, cruising)
            - steps(
                &mut h.cruise_down,
                cruise_down,
                KeyCode::ArrowDown,
                cruising,
            );
        let climb = steps(&mut h.climb_up, climb_up, KeyCode::ArrowUp, modifier)
            - steps(&mut h.climb_down, climb_down, KeyCode::ArrowDown, modifier);
        throttles.set(
            throttles.cruise + cruise * THROTTLE_STEP,
            throttles.climb + climb * THROTTLE_STEP,
        );
    }

    let strafe = if shift { axis(right, left) } else { 0.0 };
    let axes = FlightAxes {
        move_local: Vec3::new(strafe, throttles.climb, -throttles.cruise),
        turn: if shift { 0.0 } else { axis(right, left) },
        pitch: if modifier || shift {
            0.0
        } else {
            axis(up, down)
        },
    };
    let activity = KeyActivity {
        any_held: modifier || shift || up || down || left || right || space,
        climb_combo_held: climbing && (up || down),
    };
    (throttles, axes, activity)
}
