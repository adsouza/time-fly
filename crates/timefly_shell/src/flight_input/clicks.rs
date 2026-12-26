//! Recognizes a double-click of the left mouse button, by the same tap rules as touch.

use bevy::prelude::*;

use super::touch::{DOUBLE_TAP_MAX_S, DOUBLE_TAP_RADIUS_PX, TAP_MAX_S, TAP_RADIUS_PX};

/// The button is down, started away from the UI, and has stayed within the tap radius.
#[derive(Clone, Copy)]
struct Press {
    start: Vec2,
    at_s: f64,
    still: bool,
}

#[derive(Default)]
pub(super) struct Clicks {
    press: Option<Press>,
    /// Where and when the last click ended.
    last: Option<(Vec2, f64)>,
}

impl Clicks {
    /// Feed one frame of the left button. Returns the cursor position of a double-click that
    /// completed this frame: a click is a press and release within the tap time and radius,
    /// started away from the UI, and the second follows the first closely.
    pub fn read(
        &mut self,
        left: &ButtonInput<MouseButton>,
        cursor: Option<Vec2>,
        now_s: f64,
        over_ui: bool,
    ) -> Option<Vec2> {
        let cursor = cursor.filter(|c| c.is_finite());
        if left.just_pressed(MouseButton::Left) {
            self.press = cursor.filter(|_| !over_ui).map(|start| Press {
                start,
                at_s: now_s,
                still: true,
            });
            if self.press.is_none() {
                self.last = None;
            }
        }
        if let Some(press) = &mut self.press
            && cursor.is_none_or(|c| c.distance(press.start) > TAP_RADIUS_PX)
        {
            press.still = false;
        }
        if !left.just_released(MouseButton::Left) {
            return None;
        }
        let press = self.press.take()?;
        let position = cursor?;
        if !press.still || now_s - press.at_s > TAP_MAX_S {
            self.last = None;
            return None;
        }
        let first = self.last.take();
        if first.is_some_and(|(at, ended_s)| {
            press.at_s - ended_s <= DOUBLE_TAP_MAX_S
                && at.distance(position) <= DOUBLE_TAP_RADIUS_PX
        }) {
            return Some(position);
        }
        self.last = Some((position, now_s));
        None
    }
}
