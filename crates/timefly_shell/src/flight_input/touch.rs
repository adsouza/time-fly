//! Recognizes flight gestures in logical window pixels (owner, 2026-12-24): one finger turns and
//! flies forward and back, two tilt the view and fly sideways. A swipe drags what the player sees
//! along: down is forward, to the right turns or flies left (owner, after trying the opposite on a
//! phone), and with two fingers down looks up (owner, 2026-12-27). Two fingers that spread bring
//! the ground closer, as on a map, and that pinch take it away: the fly comes down or goes up
//! exactly as far as they move, or the other way with the camera below it. To go farther there are
//! buttons (`ui::climb_buttons`).

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

pub(super) const TAP_RADIUS_PX: f32 = 10.0;
pub(super) const DOUBLE_TAP_RADIUS_PX: f32 = 30.0;
pub(super) const TAP_MAX_S: f64 = 0.25;
pub(super) const DOUBLE_TAP_MAX_S: f64 = 0.35;
/// A swipe within this slope of level or upright is only that: a finger never moves quite straight,
/// and a swipe forward should not turn the fly.
const STRAIGHT_SLOPE: f32 = 0.3;
/// Two fingers swipe once their middle has gone this far (px), and pinch or spread once the gap
/// between them has changed by [`PINCH_PX`]: whichever comes first, until a finger lifts or lands.
const SWIPE_PX: f32 = 10.0;
const PINCH_PX: f32 = 16.0;
/// Fingers closer than this (px) count as this far apart, so that the last of a pinch is no leap.
const LEAST_GAP_PX: f32 = 30.0;

#[derive(Clone, Copy)]
struct Tap {
    position: Vec2,
    at_s: f64,
}

struct Contact {
    position: Vec2,
    tap: Option<Tap>,
}

impl Contact {
    fn move_to(&mut self, position: Vec2) {
        self.position = position;
        if self
            .tap
            .is_some_and(|tap| position.distance(tap.position) > TAP_RADIUS_PX)
        {
            self.tap = None;
        }
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Single(Vec2),
    /// Two fingers' middle, and the gap between them.
    Pair(Vec2, f32),
}

/// What two fingers turned out to do.
#[derive(Clone, Copy)]
enum Pair {
    Swipe,
    Pinch,
}

#[derive(Default)]
pub(super) struct Gestures {
    contacts: HashMap<u64, Contact>,
    blocked: bool,
    last_tap: Option<Tap>,
    baseline: Option<Shape>,
    pair: Option<Pair>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct TouchIntent {
    /// How far the view turns and tilts (px).
    pub look: Vec2,
    /// How far a swipe flies (px): `x` to the right, `y` back.
    pub travel: Vec2,
    /// How far two fingers spread, or pinched below zero: the logarithm of how many times as far
    /// apart they are.
    pub spread: f32,
    pub double_tap: Option<Vec2>,
    pub started: bool,
    /// A finger tapped the world.
    pub tapped: bool,
    /// A finger is on the world.
    pub down: bool,
}

impl Gestures {
    pub fn cancel_taps(&mut self) {
        self.last_tap = None;
        for contact in self.contacts.values_mut() {
            contact.tap = None;
        }
        self.rebase();
    }

    /// Measures what follows from where the fingers are.
    fn rebase(&mut self) {
        self.baseline = self.shape();
        self.pair = None;
    }

    /// Keep the whole sequence with the UI if any finger starts on it.
    pub fn block(&mut self) {
        self.blocked = !self.contacts.is_empty();
        self.cancel_taps();
        self.baseline = None;
    }

    pub fn read(
        &mut self,
        events: impl Iterator<Item = (TouchInput, bool)>,
        now_s: f64,
    ) -> TouchIntent {
        let mut intent = TouchIntent::default();
        for (event, over_ui) in events {
            let id = event.id;
            let position = event.position;
            if !position.is_finite()
                && matches!(event.phase, TouchPhase::Started | TouchPhase::Moved)
            {
                continue;
            }
            match event.phase {
                TouchPhase::Started => {
                    self.flush(&mut intent);
                    intent.started = true;
                    intent.double_tap = None;
                    let single = self.contacts.is_empty() && !over_ui;
                    if !single {
                        self.cancel_taps();
                    }
                    self.contacts.insert(
                        id,
                        Contact {
                            position,
                            tap: single.then_some(Tap {
                                position,
                                at_s: now_s,
                            }),
                        },
                    );
                    if over_ui {
                        self.block();
                        // UI fingers can arrive in the same frame as scene fingers.
                        intent = TouchIntent {
                            started: true,
                            ..default()
                        };
                    }
                    self.rebase();
                }
                TouchPhase::Moved => {
                    if let Some(contact) = self.contacts.get_mut(&id) {
                        contact.move_to(position);
                    }
                }
                TouchPhase::Ended | TouchPhase::Canceled => {
                    let Some(contact) = self.contacts.get_mut(&id) else {
                        continue;
                    };
                    let ended = event.phase == TouchPhase::Ended && position.is_finite();
                    if ended {
                        contact.move_to(position);
                    }
                    self.flush(&mut intent);
                    let contact = self.contacts.remove(&id).unwrap();
                    let tap = contact.tap.filter(|t| now_s - t.at_s <= TAP_MAX_S);
                    if ended
                        && !self.blocked
                        && let Some(tap) = tap
                    {
                        intent.tapped = true;
                        if self.last_tap.take().is_some_and(|first| {
                            tap.at_s - first.at_s <= DOUBLE_TAP_MAX_S
                                && first.position.distance(position) <= DOUBLE_TAP_RADIUS_PX
                        }) {
                            intent.double_tap = Some(position);
                        } else {
                            self.last_tap = Some(Tap {
                                position,
                                at_s: now_s,
                            });
                        }
                    } else {
                        self.last_tap = None;
                    }
                    if self.contacts.is_empty() {
                        self.blocked = false;
                    }
                    self.rebase();
                }
            }
        }
        self.flush(&mut intent);
        intent.down = !self.blocked && !self.contacts.is_empty();
        intent
    }

    fn shape(&self) -> Option<Shape> {
        if self.blocked {
            return None;
        }
        let mut contacts = self.contacts.values();
        let first = contacts.next()?;
        match contacts.next() {
            None => Some(Shape::Single(
                first.tap.map_or(first.position, |t| t.position),
            )),
            Some(second) if contacts.next().is_none() => {
                let (a, b) = (first.position, second.position);
                Some(Shape::Pair((a + b) * 0.5, a.distance(b).max(LEAST_GAP_PX)))
            }
            _ => None,
        }
    }

    // Rebase at each finger change.
    fn flush(&mut self, intent: &mut TouchIntent) {
        let next = self.shape();
        match (self.baseline, next) {
            (Some(Shape::Single(before)), Some(Shape::Single(after))) => {
                let swipe = straighten(after - before);
                intent.look.x -= swipe.x;
                intent.travel.y -= swipe.y;
            }
            (Some(Shape::Pair(before, gap_before)), Some(Shape::Pair(after, gap))) => {
                let pinched = match self.pair {
                    Some(pair) => matches!(pair, Pair::Pinch),
                    None => {
                        let swiped = before.distance(after) / SWIPE_PX;
                        let pinched = (gap - gap_before).abs() / PINCH_PX;
                        if swiped.max(pinched) < 1.0 {
                            // Too little to tell yet.
                            return;
                        }
                        let pinch = pinched > swiped;
                        self.pair = Some(if pinch { Pair::Pinch } else { Pair::Swipe });
                        pinch
                    }
                };
                if pinched {
                    intent.spread += (gap / gap_before).ln();
                    self.baseline = next;
                    return;
                }
                let swipe = straighten(after - before);
                intent.look.y -= swipe.y;
                intent.travel.x -= swipe.x;
            }
            _ => {}
        }
        self.baseline = next;
    }
}

/// A finger's motion without its drift across the way it mostly goes: none within
/// [`STRAIGHT_SLOPE`], all of it at 45°.
fn straighten(motion: Vec2) -> Vec2 {
    let share = |along: f32, across: f32| {
        let kept = (along.abs() - STRAIGHT_SLOPE * across.abs()) / (1.0 - STRAIGHT_SLOPE);
        kept.clamp(0.0, along.abs()).copysign(along)
    };
    Vec2::new(share(motion.x, motion.y), share(motion.y, motion.x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swipe_drops_its_drift() {
        let v = Vec2::new;
        assert_eq!(straighten(v(4.0, -80.0)), v(0.0, -80.0));
        assert_eq!(straighten(v(-80.0, 20.0)), v(-80.0, 0.0));
        assert!((straighten(v(50.0, 50.0)) - v(50.0, 50.0)).length() < 1e-3);
        let slanted = straighten(v(30.0, 60.0));
        assert!(slanted.y == 60.0 && slanted.x > 0.0 && slanted.x < 30.0);
        assert_eq!(straighten(Vec2::ZERO), Vec2::ZERO);
    }
}
