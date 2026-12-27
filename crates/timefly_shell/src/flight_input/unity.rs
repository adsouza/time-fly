//! The Unity-inspired default controls (`--controls=unity`, web `?controls=unity`, or `C` from
//! Minecraft's): held keys move the fly directly, as in Unity's Scene view flythrough, without
//! requiring the right mouse button to be held first.
//!
//! - `W` / `S` (or `↑` / `↓`) fly forward and back, `A` / `D` (or `←` / `→`) fly sideways while
//!   held. Let go to stop. Holding `Alt` (`Option` on a Mac) with `←` / `→` turns left or right
//!   and with `↑` / `↓` tilts the view up or down, matching the Minecraft controls.
//! - `E` climbs and `Q` descends while held, scaled with height above the surface
//!   ([`speed_up_climb`]: 0.3× near the ground, ~1× at 10 km, approaching 4× high up, so landing
//!   stays gentle and long climbs and descents are quick). Holding `Q` while hovering on water
//!   dives underwater.
//! - `Shift` held with any movement key boosts speed ([`UNITY_BOOST_MULTIPLE`]).
//!
//! Mouse navigation (no pointer lock, so the cursor stays free for the time slider):
//! - Left-drag or Middle-drag pans horizontally across the globe or terrain;
//! - Right-drag looks around (turns the dragonfly and tilts the view), combining with `WASD`/`QE`;
//! - `Alt` (`Option` on a Mac) + Left-drag orbits around the point under the centre of the view;
//! - Scroll wheel dollies forward or back along the camera's look direction;
//! - Double-click flies to the clicked spot.

use bevy::prelude::*;
use timefly_core::flight::speed::vertical_speed_multiple;

use super::{CLIMB_AXIS_RANGE, CRUISE_RANGE, FlightAxes, KeyActivity};

/// The movement speed multiple while `Shift` is held. Within [`CRUISE_RANGE`].
pub const UNITY_BOOST_MULTIPLE: f32 = 3.0;
const _: () = assert!(UNITY_BOOST_MULTIPLE <= CRUISE_RANGE.1);

/// The boost keys (`Shift`).
pub const BOOST_KEYS: [KeyCode; 2] = [KeyCode::ShiftLeft, KeyCode::ShiftRight];

/// The modifier that turns Left-drag into orbit (`Option` on a Mac).
pub const ORBIT_MODIFIERS: [KeyCode; 2] = [KeyCode::AltLeft, KeyCode::AltRight];

/// One frame of the Unity keys: `move_local = (strafe, climb, -cruise)` as speed multiples,
/// `turn` and `pitch` (set when `Alt`/`Option` is held with the arrow keys, otherwise 0), and
/// what was held.
pub fn unity_step(keys: &ButtonInput<KeyCode>) -> (FlightAxes, KeyActivity) {
    let axis = |plus: bool, minus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
    let alt = keys.any_pressed(ORBIT_MODIFIERS);
    let arrow_up = keys.pressed(KeyCode::ArrowUp);
    let arrow_down = keys.pressed(KeyCode::ArrowDown);
    let arrow_left = keys.pressed(KeyCode::ArrowLeft);
    let arrow_right = keys.pressed(KeyCode::ArrowRight);
    let forward = keys.pressed(KeyCode::KeyW) || (!alt && arrow_up);
    let back = keys.pressed(KeyCode::KeyS) || (!alt && arrow_down);
    let left = keys.pressed(KeyCode::KeyA) || (!alt && arrow_left);
    let right = keys.pressed(KeyCode::KeyD) || (!alt && arrow_right);
    let up = keys.pressed(KeyCode::KeyE);
    let down = keys.pressed(KeyCode::KeyQ);
    let boost = keys.any_pressed(BOOST_KEYS);

    let scale = if boost { UNITY_BOOST_MULTIPLE } else { 1.0 };
    let strafe = axis(right, left) * scale;
    let cruise = axis(forward, back) * scale;
    let climb = axis(up, down) * scale;
    let (turn, pitch) = if alt {
        (axis(arrow_right, arrow_left), axis(arrow_up, arrow_down))
    } else {
        (0.0, 0.0)
    };
    let looking = alt && (arrow_up || arrow_down || arrow_left || arrow_right);

    let axes = FlightAxes {
        move_local: Vec3::new(strafe, climb, -cruise),
        turn,
        pitch,
    };
    let activity = KeyActivity {
        any_held: forward || back || left || right || up || down || boost || looking,
        climb_combo_held: up || down,
        climb: axis(up, down),
    };
    (axes, activity)
}

/// Limits horizontal movement (`x` and `z`) to `[-max_cruise, max_cruise]`, respecting the
/// globe's angular speed cap while preserving boosted strafe and reverse.
pub fn limit_horizontal(axes: &mut FlightAxes, max_cruise: f32) {
    let cap = max_cruise.max(0.0);
    if !cap.is_finite() {
        return;
    }
    axes.move_local.x = axes.move_local.x.max(-cap).min(cap);
    axes.move_local.z = axes.move_local.z.max(-cap).min(cap);
}

/// Scales held vertical movement (`E` / `Q`) with height above the surface via
/// [`vertical_speed_multiple`], clamped to [`CLIMB_AXIS_RANGE`].
pub fn speed_up_climb(axes: &mut FlightAxes, agl_m: f32) {
    let y = axes.move_local.y * vertical_speed_multiple(f64::from(agl_m)) as f32;
    axes.move_local.y = y.clamp(CLIMB_AXIS_RANGE.0, CLIMB_AXIS_RANGE.1);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(held: &[KeyCode]) -> ButtonInput<KeyCode> {
        let mut keys = ButtonInput::default();
        for &k in held {
            keys.press(k);
        }
        keys
    }

    #[test]
    fn wasd_arrows_and_eq_move_while_held() {
        for (held, expected) in [
            (vec![KeyCode::KeyW], Vec3::new(0.0, 0.0, -1.0)),
            (vec![KeyCode::KeyS], Vec3::new(0.0, 0.0, 1.0)),
            (vec![KeyCode::KeyA], Vec3::new(-1.0, 0.0, 0.0)),
            (vec![KeyCode::KeyD], Vec3::new(1.0, 0.0, 0.0)),
            (vec![KeyCode::ArrowUp], Vec3::new(0.0, 0.0, -1.0)),
            (vec![KeyCode::ArrowDown], Vec3::new(0.0, 0.0, 1.0)),
            (vec![KeyCode::ArrowLeft], Vec3::new(-1.0, 0.0, 0.0)),
            (vec![KeyCode::ArrowRight], Vec3::new(1.0, 0.0, 0.0)),
            (vec![KeyCode::KeyE], Vec3::new(0.0, 1.0, 0.0)),
            (vec![KeyCode::KeyQ], Vec3::new(0.0, -1.0, 0.0)),
            (
                vec![KeyCode::KeyW, KeyCode::KeyD, KeyCode::KeyE],
                Vec3::new(1.0, 1.0, -1.0),
            ),
            (vec![KeyCode::KeyW, KeyCode::KeyS], Vec3::ZERO),
            (vec![KeyCode::KeyE, KeyCode::KeyQ], Vec3::ZERO),
            (vec![], Vec3::ZERO),
        ] {
            let (axes, _) = unity_step(&keys(&held));
            assert_eq!(axes.move_local, expected, "{held:?}");
            assert_eq!((axes.turn, axes.pitch), (0.0, 0.0), "{held:?}");
        }
    }

    #[test]
    fn shift_boosts_all_axes() {
        for shift in BOOST_KEYS {
            let (axes, activity) = unity_step(&keys(&[shift, KeyCode::KeyW, KeyCode::KeyA]));
            assert_eq!(
                axes.move_local,
                Vec3::new(-UNITY_BOOST_MULTIPLE, 0.0, -UNITY_BOOST_MULTIPLE)
            );
            assert!(activity.any_held);

            let (axes, activity) = unity_step(&keys(&[shift, KeyCode::KeyQ]));
            assert_eq!(axes.move_local, Vec3::new(0.0, -UNITY_BOOST_MULTIPLE, 0.0));
            assert!(activity.climb_combo_held);
            assert_eq!(activity.climb, -1.0);

            // Shift alone moves nothing.
            let (axes, activity) = unity_step(&keys(&[shift]));
            assert_eq!(axes.move_local, Vec3::ZERO);
            assert!(activity.any_held && !activity.climb_combo_held);
        }
    }

    #[test]
    fn climb_scales_with_height_and_clamps() {
        let climb = |y: f32, agl_m: f32| {
            let mut axes = FlightAxes {
                move_local: Vec3::new(0.0, y, 0.0),
                ..default()
            };
            speed_up_climb(&mut axes, agl_m);
            axes.move_local.y
        };
        let low = vertical_speed_multiple(50.0) as f32;
        let mid = vertical_speed_multiple(10_000.0) as f32;
        let high = vertical_speed_multiple(2_000_000.0) as f32;
        assert_eq!(climb(1.0, 50.0), low);
        assert_eq!(climb(-1.0, 50.0), -low);
        assert!((low - 0.3).abs() < 0.01, "{low}");
        assert_eq!(climb(1.0, 10_000.0), mid);
        assert_eq!(climb(-1.0, 10_000.0), -mid);
        assert!((mid - 1.0).abs() < 0.01, "{mid}");
        assert_eq!(climb(1.0, 2_000_000.0), high);
        assert!(high > 3.5 && high < 4.0, "{high}");
        // Shift boost scales with the curve low down and clamps to CLIMB_AXIS_RANGE high up.
        assert_eq!(
            climb(UNITY_BOOST_MULTIPLE, 50.0),
            UNITY_BOOST_MULTIPLE * low
        );
        assert_eq!(climb(UNITY_BOOST_MULTIPLE, 200_000.0), CLIMB_AXIS_RANGE.1);
        assert_eq!(climb(-UNITY_BOOST_MULTIPLE, 200_000.0), CLIMB_AXIS_RANGE.0);
    }

    #[test]
    fn horizontal_limit_caps_all_horizontal_directions() {
        let mut axes = FlightAxes {
            move_local: Vec3::new(3.0, 2.0, -3.0),
            ..default()
        };
        limit_horizontal(&mut axes, 1.5);
        assert_eq!(axes.move_local, Vec3::new(1.5, 2.0, -1.5));

        let mut back = FlightAxes {
            move_local: Vec3::new(-3.0, 0.0, 3.0),
            ..default()
        };
        limit_horizontal(&mut back, 1.25);
        assert_eq!(back.move_local, Vec3::new(-1.25, 0.0, 1.25));
    }

    #[test]
    fn alt_with_arrows_turns_and_tilts_while_wasd_still_moves() {
        for alt in ORBIT_MODIFIERS {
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
                let mut held = vec![alt];
                held.extend(arrows);
                let (axes, activity) = unity_step(&keys(&held));
                assert_eq!(axes.move_local, Vec3::ZERO, "{held:?}");
                assert_eq!(
                    (axes.turn, axes.pitch),
                    (expected_turn, expected_pitch),
                    "{held:?}"
                );
                assert!(activity.any_held && !activity.climb_combo_held, "{held:?}");
            }

            // `Alt` alone does not move, turn, tilt, or count as a held movement key.
            let (axes, activity) = unity_step(&keys(&[alt]));
            assert_eq!(axes, FlightAxes::default());
            assert!(!activity.any_held);

            // `WASD` (with or without `Shift` boost) still flies while turning/tilting with
            // `Alt` + arrows.
            let (axes, _) = unity_step(&keys(&[
                KeyCode::KeyW,
                KeyCode::ShiftLeft,
                alt,
                KeyCode::ArrowLeft,
                KeyCode::ArrowUp,
            ]));
            assert_eq!(axes.move_local, Vec3::new(0.0, 0.0, -UNITY_BOOST_MULTIPLE));
            assert_eq!((axes.turn, axes.pitch), (-1.0, 1.0));
        }
    }
}
