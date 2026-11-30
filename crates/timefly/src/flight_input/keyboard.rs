//! Maps held keys into the same flight axes as other controls.

use bevy::prelude::*;

/// The cruise throttle's range, in multiples of the fly's height-scaled speed: reverse at 1x at
/// most, forward up to 4x (today's boost).
pub const CRUISE_RANGE: (f32, f32) = (-1.0, 4.0);
/// The climb throttle's range: descend up to 4x (F1's fast descent), climb at 1x at most.
pub const CLIMB_RANGE: (f32, f32) = (-4.0, 1.0);

/// Local movement and turning. The movement carries speed multiples, not directions alone.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FlightAxes {
    /// See [`crate::fly_camera::FlyInput::move_local`]: `x` strafe in [-1, 1], `y` the climb
    /// multiple in [`CLIMB_RANGE`], `z` the negated cruise multiple (`-z` forward, so `z` is in
    /// `-CRUISE_RANGE.1..=-CRUISE_RANGE.0`).
    pub move_local: Vec3,
    /// See [`crate::fly_camera::FlyInput::turn`].
    pub turn: f32,
    /// The view pitch's rate in [-1, 1]; carried for the pitch keys, not read yet.
    pub pitch: f32,
}

/// `move_local` limited to the throttle ranges: `x` to ±1, `y` to [`CLIMB_RANGE`], `z` to the
/// negated [`CRUISE_RANGE`].
pub fn clamp_axes(move_local: Vec3) -> Vec3 {
    Vec3::new(
        move_local.x.clamp(-1.0, 1.0),
        move_local.y.clamp(CLIMB_RANGE.0, CLIMB_RANGE.1),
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

/// Whether this build runs in a browser.
pub const WEB: bool = cfg!(target_arch = "wasm32");

/// The modifier keys that descend (with `Q`, everywhere), on a Mac or not, natively or in a
/// browser (`web`):
/// - `Option` on a Mac, the browser too, where `Ctrl+↑` opens Mission Control and `Ctrl+←` /
///   `→` switch Spaces. Not `Cmd`: `⌘Q` quits.
/// - `Ctrl` natively elsewhere.
/// - None in a browser elsewhere (ruling F-1): `Q` alone descends, `Shift+Q` fast. `Ctrl+W`
///   closes the tab and `Ctrl+Shift+W` the window (the fast descent while flying forward), and a
///   page cannot take those keys back; `Alt` alone focuses the browser's menu on Windows and
///   Linux.
pub fn descend_modifiers(mac: bool, web: bool) -> &'static [KeyCode] {
    match (mac, web) {
        (true, _) => &[KeyCode::AltLeft, KeyCode::AltRight],
        (false, false) => &[KeyCode::ControlLeft, KeyCode::ControlRight],
        (false, true) => &[],
    }
}

/// This build's descend modifiers on this machine ([`descend_modifiers`]).
pub fn descend_modifiers_here() -> &'static [KeyCode] {
    descend_modifiers(platform_is_mac(), WEB)
}

/// The held keys as flight input:
/// - `W` / `↑` forward, `S` / `↓` back, `A` / `D` sideways;
/// - `Space` / `E` up, `Q` or the descend modifier ([`descend_modifiers`]: `Option` on a Mac,
///   `Ctrl` natively elsewhere, none in a browser elsewhere) down;
/// - `←` / `→` turn, or fly sideways while `Shift` is held;
/// - `Shift` with forward boosts. With a descend key it boosts the descent alone (the fast
///   descent, F1), so a strafe with the arrows stays unboosted; it boosts nothing else, since
///   with the arrows it means "sideways".
pub fn keys_to_input(keys: &ButtonInput<KeyCode>) -> FlightAxes {
    let held = |codes: &[KeyCode]| keys.any_pressed(codes.iter().copied());
    let axis = |plus: bool, minus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
    let shift = held(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let left = held(&[KeyCode::ArrowLeft]);
    let right = held(&[KeyCode::ArrowRight]);
    let (strafe_left, strafe_right) = if shift { (left, right) } else { (false, false) };
    let unit = Vec3::new(
        axis(
            held(&[KeyCode::KeyD]) || strafe_right,
            held(&[KeyCode::KeyA]) || strafe_left,
        ),
        axis(
            held(&[KeyCode::Space, KeyCode::KeyE]),
            held(descend_modifiers_here()) || held(&[KeyCode::KeyQ]),
        ),
        axis(
            held(&[KeyCode::KeyS, KeyCode::ArrowDown]),
            held(&[KeyCode::KeyW, KeyCode::ArrowUp]),
        ),
    );
    // `Shift` takes forward and descend to the top of their ranges (4x: the old boost and F1's
    // fast descent); the throttles that replace these keys come in a later change.
    let move_local = Vec3::new(
        unit.x,
        if shift && unit.y < 0.0 {
            CLIMB_RANGE.0
        } else {
            unit.y
        },
        if shift && unit.z < 0.0 {
            -CRUISE_RANGE.1
        } else {
            unit.z
        },
    );
    FlightAxes {
        move_local,
        turn: if shift { 0.0 } else { axis(right, left) },
        pitch: 0.0,
    }
}
