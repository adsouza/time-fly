//! The Minecraft-style keys (`C`, `--controls=minecraft`, web `?controls=minecraft`): held keys move
//! the fly while held, as in Minecraft's creative flight, instead of stepping the throttles.
//!
//! - `W` / `S` fly forward and back, `A` / `D` sideways, and the arrows do the same (`↑` / `↓`
//!   as `W` / `S`, `←` / `→` as `A` / `D`; owner's pick, 2026-12-14). Holding `Alt` (`Option` on
//!   a Mac) with `←` / `→` turns left or right and with `↑` / `↓` tilts the view up or down;
//! - `Space` climbs and `Shift` descends, scaled with height above the surface
//!   ([`speed_up_climb`]: 0.3× near the ground, ~1× at 10 km, approaching 4× high up);
//! - `Ctrl` or `E` with `W` (or `↑`), or `W` tapped twice (held on the second tap), sprints at
//!   [`SPRINT_MULTIPLE`] until forward is released (Minecraft's `E` opens an inventory, which the
//!   game has none of).
//!
//! The mouse looks while it is grabbed (a click on the world grabs it, `Esc` frees it), and a
//! right-click flies to the place under the crosshair; `gather_intent` and `grab_mouse` own
//! those. Pure, so the unit tests below cover every key.

use bevy::prelude::*;
use timefly_core::flight::speed::vertical_speed_multiple;

use super::{CRUISE_RANGE, FlightAxes, KeyActivity};

/// The cruise multiple while sprinting: Minecraft's flight sprint is about twice its flying
/// speed. Within [`CRUISE_RANGE`].
pub const SPRINT_MULTIPLE: f32 = 2.0;
const _: () = assert!(SPRINT_MULTIPLE <= CRUISE_RANGE.1);

/// The most time between two presses of `W` that sprint (Minecraft's 7 ticks).
pub const DOUBLE_TAP_W_S: f64 = 0.35;

/// The sprint keys: `Ctrl` (Minecraft's) and `E` (owner's pick, 2026-12-14).
pub const SPRINT_KEYS: [KeyCode; 3] = [KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::KeyE];

/// The modifier that turns the arrow keys into turn and tilt (`Option` on a Mac).
pub const ALT_KEYS: [KeyCode; 2] = [KeyCode::AltLeft, KeyCode::AltRight];

/// What the keys remember between frames: whether the fly sprints, and the last forward press.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MinecraftKeys {
    sprinting: bool,
    last_forward_press_s: Option<f64>,
}

impl MinecraftKeys {
    /// Whether the fly sprints.
    pub fn sprinting(&self) -> bool {
        self.sprinting
    }

    /// One frame of the keys at `now_s` (real seconds): the axes
    /// `move_local = (strafe, climb, -cruise)` as speed multiples, `turn` and `pitch` (set when
    /// `Alt` is held with the arrows, otherwise 0), and what was held.
    pub fn step(&mut self, keys: &ButtonInput<KeyCode>, now_s: f64) -> (FlightAxes, KeyActivity) {
        let axis = |plus: bool, minus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        let alt = keys.any_pressed(ALT_KEYS);
        let arrow_up = keys.pressed(KeyCode::ArrowUp);
        let arrow_down = keys.pressed(KeyCode::ArrowDown);
        let arrow_left = keys.pressed(KeyCode::ArrowLeft);
        let arrow_right = keys.pressed(KeyCode::ArrowRight);
        let forward = keys.pressed(KeyCode::KeyW) || (!alt && arrow_up);
        let back = keys.pressed(KeyCode::KeyS) || (!alt && arrow_down);
        let left = keys.pressed(KeyCode::KeyA) || (!alt && arrow_left);
        let right = keys.pressed(KeyCode::KeyD) || (!alt && arrow_right);
        let up = keys.pressed(KeyCode::Space);
        let down = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let sprint = keys.any_pressed(SPRINT_KEYS);

        let forward_just_pressed =
            keys.just_pressed(KeyCode::KeyW) || (!alt && keys.just_pressed(KeyCode::ArrowUp));
        if forward_just_pressed {
            let double = self
                .last_forward_press_s
                .is_some_and(|before| (0.0..=DOUBLE_TAP_W_S).contains(&(now_s - before)));
            if double {
                self.sprinting = true;
            }
            // A double tap's second press does not start another.
            self.last_forward_press_s = (!double).then_some(now_s);
        }
        if forward && sprint {
            self.sprinting = true;
        }
        // Sprinting lasts while forward is held, as in Minecraft: `Ctrl` can be let go.
        if !forward {
            self.sprinting = false;
        }

        let cruise = if forward && !back && self.sprinting {
            SPRINT_MULTIPLE
        } else {
            axis(forward, back)
        };
        let (turn, pitch) = if alt {
            (axis(arrow_right, arrow_left), axis(arrow_up, arrow_down))
        } else {
            (0.0, 0.0)
        };
        let axes = FlightAxes {
            move_local: Vec3::new(axis(right, left), axis(up, down), -cruise),
            turn,
            pitch,
        };
        let activity = KeyActivity {
            any_held: forward || back || left || right || up || down || sprint || alt,
            // Climbing on the keys: the wheel waits, as for the throttle keys' climb combo.
            climb_combo_held: up || down,
            climb: axis(up, down),
        };
        (axes, activity)
    }

    /// Forgets the sprint and a pending double tap (the window lost the focus, or the game took
    /// the controls).
    pub fn reset(&mut self) {
        *self = MinecraftKeys::default();
    }
}

/// The keys' movement within the throttles' limits: the cruise to
/// `[-min(max_cruise, 1), max_cruise]`, as the throttles are (the globe's speed cap).
pub fn limit_cruise(axes: &mut FlightAxes, max_cruise: f32) {
    // `max` / `min` rather than `clamp`, which panics on a NaN cap.
    let cruise = (-axes.move_local.z)
        .max(-max_cruise.min(1.0))
        .min(max_cruise);
    axes.move_local.z = -cruise;
}

/// The held climb or descent at `agl_m` above the surface: `Space` / `Shift`'s 1× times
/// [`vertical_speed_multiple`], so near the ground stays gentle (0.3×) and climbing/descending
/// high up approaches 4×. Within the climb axis's range, as [`super::clamp_axes`] would leave it.
pub fn speed_up_climb(axes: &mut FlightAxes, agl_m: f32) {
    let y = axes.move_local.y * vertical_speed_multiple(f64::from(agl_m)) as f32;
    axes.move_local.y = y.clamp(super::CLIMB_AXIS_RANGE.0, super::CLIMB_AXIS_RANGE.1);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(held: &[KeyCode]) -> ButtonInput<KeyCode> {
        let mut keys = ButtonInput::default();
        for k in held {
            keys.press(*k);
        }
        keys
    }

    fn step(state: &mut MinecraftKeys, keys: &ButtonInput<KeyCode>, now_s: f64) -> FlightAxes {
        state.step(keys, now_s).0
    }

    #[test]
    fn wasd_space_and_shift_move_while_held() {
        let mut s = MinecraftKeys::default();
        for (held, expected) in [
            (vec![KeyCode::KeyW], Vec3::new(0.0, 0.0, -1.0)),
            (vec![KeyCode::KeyS], Vec3::new(0.0, 0.0, 1.0)),
            (vec![KeyCode::KeyA], Vec3::new(-1.0, 0.0, 0.0)),
            (vec![KeyCode::KeyD], Vec3::new(1.0, 0.0, 0.0)),
            (vec![KeyCode::Space], Vec3::new(0.0, 1.0, 0.0)),
            (vec![KeyCode::ShiftLeft], Vec3::new(0.0, -1.0, 0.0)),
            (vec![KeyCode::ShiftRight], Vec3::new(0.0, -1.0, 0.0)),
            (
                vec![KeyCode::KeyW, KeyCode::KeyD, KeyCode::Space],
                Vec3::new(1.0, 1.0, -1.0),
            ),
            (vec![KeyCode::KeyW, KeyCode::KeyS], Vec3::ZERO),
            (vec![KeyCode::Space, KeyCode::ShiftLeft], Vec3::ZERO),
            (vec![], Vec3::ZERO),
        ] {
            s.reset();
            let axes = step(&mut s, &keys(&held), 0.0);
            assert_eq!(axes.move_local, expected, "{held:?}");
            assert_eq!((axes.turn, axes.pitch), (0.0, 0.0), "{held:?}");
        }
    }

    #[test]
    fn letting_go_stops_at_once() {
        let mut s = MinecraftKeys::default();
        let mut k = keys(&[KeyCode::KeyW, KeyCode::Space]);
        assert_ne!(step(&mut s, &k, 0.0).move_local, Vec3::ZERO);
        k.clear();
        k.release_all();
        assert_eq!(step(&mut s, &k, 0.1).move_local, Vec3::ZERO);
    }

    #[test]
    fn ctrl_sprints_until_w_is_released() {
        let mut s = MinecraftKeys::default();
        let mut k = keys(&[KeyCode::KeyW]);
        assert_eq!(step(&mut s, &k, 0.0).move_local.z, -1.0);
        k.clear();
        k.press(KeyCode::ControlLeft);
        assert_eq!(step(&mut s, &k, 0.1).move_local.z, -SPRINT_MULTIPLE);
        // Ctrl let go: still sprinting while W is held.
        k.clear();
        k.release(KeyCode::ControlLeft);
        assert_eq!(step(&mut s, &k, 0.2).move_local.z, -SPRINT_MULTIPLE);
        assert!(s.sprinting());
        // W let go ends it; W again walks.
        k.clear();
        k.release(KeyCode::KeyW);
        assert_eq!(step(&mut s, &k, 0.3).move_local.z, 0.0);
        assert!(!s.sprinting());
        k.clear();
        k.press(KeyCode::KeyW);
        assert_eq!(step(&mut s, &k, 2.0).move_local.z, -1.0);
    }

    #[test]
    fn e_sprints_like_ctrl() {
        let mut s = MinecraftKeys::default();
        let mut k = keys(&[KeyCode::KeyW]);
        step(&mut s, &k, 0.0);
        k.clear();
        k.press(KeyCode::KeyE);
        assert_eq!(step(&mut s, &k, 0.1).move_local.z, -SPRINT_MULTIPLE);
        k.clear();
        k.release(KeyCode::KeyE);
        assert_eq!(step(&mut s, &k, 0.2).move_local.z, -SPRINT_MULTIPLE);
        let mut s = MinecraftKeys::default();
        let (axes, activity) = s.step(&keys(&[KeyCode::KeyE]), 0.0);
        assert_eq!(axes.move_local, Vec3::ZERO, "E alone does not move");
        assert!(activity.any_held);
    }

    #[test]
    fn ctrl_held_before_w_sprints_too() {
        let mut s = MinecraftKeys::default();
        let k = keys(&[KeyCode::ControlRight, KeyCode::KeyW]);
        assert_eq!(step(&mut s, &k, 0.0).move_local.z, -SPRINT_MULTIPLE);
    }

    #[test]
    fn ctrl_alone_or_backward_does_not_sprint() {
        let mut s = MinecraftKeys::default();
        assert_eq!(
            step(&mut s, &keys(&[KeyCode::ControlLeft]), 0.0).move_local,
            Vec3::ZERO
        );
        let back = step(&mut s, &keys(&[KeyCode::ControlLeft, KeyCode::KeyS]), 0.1);
        assert_eq!(back.move_local.z, 1.0);
        let sideways = step(&mut s, &keys(&[KeyCode::ControlLeft, KeyCode::KeyD]), 0.2);
        assert_eq!(sideways.move_local, Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn w_tapped_twice_sprints() {
        let mut s = MinecraftKeys::default();
        let mut k = keys(&[KeyCode::KeyW]);
        assert_eq!(step(&mut s, &k, 0.0).move_local.z, -1.0);
        k.clear();
        k.release(KeyCode::KeyW);
        step(&mut s, &k, 0.1);
        k.clear();
        k.press(KeyCode::KeyW);
        assert_eq!(step(&mut s, &k, 0.2).move_local.z, -SPRINT_MULTIPLE);
        k.clear();
        assert_eq!(step(&mut s, &k, 5.0).move_local.z, -SPRINT_MULTIPLE);
    }

    #[test]
    fn the_up_arrow_sprints_like_w() {
        // `Ctrl` with `↑`.
        let mut s = MinecraftKeys::default();
        let k = keys(&[KeyCode::ControlLeft, KeyCode::ArrowUp]);
        assert_eq!(step(&mut s, &k, 0.0).move_local.z, -SPRINT_MULTIPLE);
        // `↑` tapped twice.
        let mut s = MinecraftKeys::default();
        let mut k = keys(&[KeyCode::ArrowUp]);
        assert_eq!(step(&mut s, &k, 0.0).move_local.z, -1.0);
        k.clear();
        k.release(KeyCode::ArrowUp);
        step(&mut s, &k, 0.1);
        k.clear();
        k.press(KeyCode::ArrowUp);
        assert_eq!(step(&mut s, &k, 0.2).move_local.z, -SPRINT_MULTIPLE);
        // Let go of `↑`: the sprint ends.
        k.clear();
        k.release(KeyCode::ArrowUp);
        assert_eq!(step(&mut s, &k, 0.3).move_local.z, 0.0);
        assert!(!s.sprinting());
    }

    #[test]
    fn w_tapped_slowly_walks() {
        let mut s = MinecraftKeys::default();
        let mut k = keys(&[KeyCode::KeyW]);
        step(&mut s, &k, 0.0);
        k.clear();
        k.release(KeyCode::KeyW);
        step(&mut s, &k, 0.1);
        k.clear();
        k.press(KeyCode::KeyW);
        assert_eq!(
            step(&mut s, &k, 0.0 + DOUBLE_TAP_W_S + 0.05).move_local.z,
            -1.0
        );
        // A third tap soon after a double tap's second does not count as another double.
        let mut s = MinecraftKeys::default();
        for (i, now) in [0.0, 0.1, 0.2].into_iter().enumerate() {
            let mut k = ButtonInput::default();
            k.press(KeyCode::KeyW);
            let z = step(&mut s, &k, now).move_local.z;
            let expected = if i == 1 { -SPRINT_MULTIPLE } else { -1.0 };
            assert_eq!(z, expected, "tap {i}");
            k.release(KeyCode::KeyW);
            k.clear();
            step(&mut s, &k, now + 0.01);
        }
        assert!(!s.sprinting());
    }

    #[test]
    fn the_arrows_move_like_wasd() {
        let mut s = MinecraftKeys::default();
        let axes = step(&mut s, &keys(&[KeyCode::ArrowRight, KeyCode::ArrowUp]), 0.0);
        assert_eq!(axes.move_local, Vec3::new(1.0, 0.0, -1.0));
        assert_eq!((axes.turn, axes.pitch), (0.0, 0.0));
        let axes = step(
            &mut s,
            &keys(&[KeyCode::ArrowLeft, KeyCode::ArrowDown]),
            0.1,
        );
        assert_eq!(axes.move_local, Vec3::new(-1.0, 0.0, 1.0));
        assert_eq!((axes.turn, axes.pitch), (0.0, 0.0));
        // `↑` with `W`, one forward speed; `↑` against `S`, none. (A fresh state: each `keys`
        // presses anew, which two frames apart would be a double tap.)
        let mut s = MinecraftKeys::default();
        assert_eq!(
            step(&mut s, &keys(&[KeyCode::ArrowUp, KeyCode::KeyW]), 0.15)
                .move_local
                .z,
            -1.0
        );
        assert_eq!(
            step(&mut s, &keys(&[KeyCode::ArrowUp, KeyCode::KeyS]), 0.17)
                .move_local
                .z,
            0.0
        );
        // With `A` / `D` they make one sideways speed, and cancel against each other.
        let both = step(&mut s, &keys(&[KeyCode::ArrowLeft, KeyCode::KeyA]), 0.2);
        assert_eq!(both.move_local.x, -1.0);
        let opposed = step(&mut s, &keys(&[KeyCode::ArrowLeft, KeyCode::KeyD]), 0.3);
        assert_eq!(opposed.move_local.x, 0.0);
        // Without `Alt`, no key turns or tilts.
        for key in [
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::KeyA,
            KeyCode::KeyD,
        ] {
            let axes = step(&mut s, &keys(&[key]), 0.4);
            assert_eq!((axes.turn, axes.pitch), (0.0, 0.0), "{key:?}");
        }
    }

    #[test]
    fn activity_names_the_held_keys() {
        let mut s = MinecraftKeys::default();
        let (_, idle) = s.step(&keys(&[]), 0.0);
        assert_eq!(idle, KeyActivity::default());
        for key in [
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::ControlLeft,
            KeyCode::ArrowLeft,
            KeyCode::AltLeft,
            KeyCode::AltRight,
        ] {
            let (_, a) = s.step(&keys(&[key]), 0.0);
            assert!(a.any_held && !a.climb_combo_held, "{key:?}");
        }
        for key in [KeyCode::Space, KeyCode::ShiftLeft] {
            let (_, a) = s.step(&keys(&[key]), 0.0);
            assert!(a.any_held && a.climb_combo_held, "{key:?}");
        }
    }

    #[test]
    fn alt_with_arrows_turns_and_tilts_in_all_four_directions() {
        let mut s = MinecraftKeys::default();
        for alt in [KeyCode::AltLeft, KeyCode::AltRight] {
            for (arrows, expected_turn, expected_pitch) in [
                (vec![KeyCode::ArrowLeft], -1.0, 0.0),
                (vec![KeyCode::ArrowRight], 1.0, 0.0),
                (vec![KeyCode::ArrowUp], 0.0, 1.0),
                (vec![KeyCode::ArrowDown], 0.0, -1.0),
                (vec![KeyCode::ArrowRight, KeyCode::ArrowUp], 1.0, 1.0),
                (vec![KeyCode::ArrowLeft, KeyCode::ArrowDown], -1.0, -1.0),
                (vec![KeyCode::ArrowLeft, KeyCode::ArrowRight], 0.0, 0.0),
                (vec![KeyCode::ArrowUp, KeyCode::ArrowDown], 0.0, 0.0),
            ] {
                s.reset();
                let mut held = vec![alt];
                held.extend(arrows);
                let axes = step(&mut s, &keys(&held), 0.0);
                assert_eq!(axes.move_local, Vec3::ZERO, "{held:?}");
                assert_eq!(
                    (axes.turn, axes.pitch),
                    (expected_turn, expected_pitch),
                    "{held:?}"
                );
            }
        }

        // `Alt` alone does not move, turn, or tilt, and still counts as held.
        s.reset();
        let (axes, activity) = s.step(&keys(&[KeyCode::AltLeft]), 0.0);
        assert_eq!(axes, FlightAxes::default());
        assert!(activity.any_held && !activity.climb_combo_held);

        // `WASD` and sprint still fly while turning with `Alt` + arrows.
        s.reset();
        let axes = step(
            &mut s,
            &keys(&[KeyCode::KeyW, KeyCode::AltLeft, KeyCode::ArrowLeft]),
            0.0,
        );
        assert_eq!(axes.move_local, Vec3::new(0.0, 0.0, -1.0));
        assert_eq!((axes.turn, axes.pitch), (-1.0, 0.0));
        let axes = step(
            &mut s,
            &keys(&[
                KeyCode::KeyW,
                KeyCode::ControlLeft,
                KeyCode::AltLeft,
                KeyCode::ArrowRight,
            ]),
            0.1,
        );
        assert_eq!(axes.move_local, Vec3::new(0.0, 0.0, -SPRINT_MULTIPLE));
        assert_eq!((axes.turn, axes.pitch), (1.0, 0.0));

        // Tapping `Alt + ↑` twice neither sprints nor primes a double tap.
        s.reset();
        let mut k = keys(&[KeyCode::AltLeft, KeyCode::ArrowUp]);
        let axes = step(&mut s, &k, 0.0);
        assert_eq!(axes.move_local, Vec3::ZERO);
        assert_eq!(axes.pitch, 1.0);
        k.clear();
        k.release(KeyCode::ArrowUp);
        step(&mut s, &k, 0.1);
        k.clear();
        k.press(KeyCode::ArrowUp);
        let axes = step(&mut s, &k, 0.2);
        assert_eq!(axes.move_local, Vec3::ZERO);
        assert_eq!(axes.pitch, 1.0);
        assert!(!s.sprinting());
        // Releasing `Alt` while `↑` is still held walks forward instead of sprinting.
        k.clear();
        k.release(KeyCode::AltLeft);
        let axes = step(&mut s, &k, 0.25);
        assert_eq!(axes.move_local, Vec3::new(0.0, 0.0, -1.0));
        assert_eq!((axes.turn, axes.pitch), (0.0, 0.0));
        assert!(!s.sprinting());

        // Holding `Alt` while sprinting on `↑` ends the sprint and switches to pitching up.
        s.reset();
        let mut k = keys(&[KeyCode::ControlLeft, KeyCode::ArrowUp]);
        let axes = step(&mut s, &k, 0.0);
        assert_eq!(axes.move_local.z, -SPRINT_MULTIPLE);
        assert!(s.sprinting());
        k.clear();
        k.press(KeyCode::AltRight);
        let axes = step(&mut s, &k, 0.1);
        assert_eq!(axes.move_local, Vec3::ZERO);
        assert_eq!(axes.pitch, 1.0);
        assert!(!s.sprinting());
    }

    #[test]
    fn the_climb_and_descent_speed_up_with_the_height() {
        let held = |y: f32, agl_m: f32| {
            let mut axes = FlightAxes {
                move_local: Vec3::new(1.0, y, -SPRINT_MULTIPLE),
                ..default()
            };
            speed_up_climb(&mut axes, agl_m);
            axes.move_local
        };
        // At ground level or NaN: R_min = 0.3x.
        for agl in [-10.0, 0.0, f32::NAN] {
            assert_eq!(held(1.0, agl).y, 0.3, "{agl}");
            assert_eq!(held(-1.0, agl).y, -0.3, "{agl}");
        }
        // High up, approaches 4x both ways; the axes across stay as they were.
        for agl in [10_000.0, 300_000.0, 7.5e6] {
            let expected = vertical_speed_multiple(f64::from(agl)) as f32;
            assert_eq!(
                held(1.0, agl),
                Vec3::new(1.0, expected, -SPRINT_MULTIPLE),
                "{agl}"
            );
            assert_eq!(held(-1.0, agl).y, -expected, "{agl}");
        }
        // Between ground and orbit, climb and descent match and rise monotonically; zero stays zero.
        let (up, down) = (held(1.0, 10_000.0).y, held(-1.0, 10_000.0).y);
        assert!((up - 1.0).abs() < 0.01 && down == -up, "{up} {down}");
        assert!(held(1.0, 300_000.0).y > up);
        assert_eq!(held(0.0, 7.5e6).y, 0.0);
    }

    #[test]
    fn the_cruise_meets_the_globe_cap() {
        let mut sprint = FlightAxes {
            move_local: Vec3::new(1.0, 1.0, -SPRINT_MULTIPLE),
            ..default()
        };
        limit_cruise(&mut sprint, 1.5);
        assert_eq!(sprint.move_local, Vec3::new(1.0, 1.0, -1.5));
        let mut back = FlightAxes {
            move_local: Vec3::new(0.0, 0.0, 1.0),
            ..default()
        };
        limit_cruise(&mut back, 0.5);
        assert_eq!(back.move_local.z, 0.5);
        let mut nan = FlightAxes {
            move_local: Vec3::new(0.0, 0.0, -1.0),
            ..default()
        };
        limit_cruise(&mut nan, f32::NAN);
        assert!(nan.move_local.z.is_finite());
    }
}
