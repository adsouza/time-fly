//! What a swipe that flies leaves behind (owner, 2026-12-24: "the speed & extent of the swipes
//! should influence how fast the fly moves"). While the finger pulls, the fly moves with it; once
//! it lifts, the fly glides on the same way, faster after a quicker or a longer swipe, and slows to
//! a hover in a few seconds. A swipe the same way adds to the glide, one against it or a tap ends
//! it, and a finger held still brakes. The glide is one of the [`super::Throttles`], so whatever
//! stops those stops it.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::touch::TouchIntent;

/// How far a swipe as long as the screen's shorter side flies (s of cruise).
pub(super) const SCREEN_S: f32 = 1.5;
/// A swipe that long glides on at this many times its own pace, a short one at hardly more than it.
const LONG_BOOST: f32 = 3.0;
/// A swipe's pace is its last one over this long (s): a finger that stopped before it lifted was
/// placing the fly, not sending it off.
const RECENT_S: f32 = 0.1;
/// The glide fades by 1/e in this long (s)...
const FADE_S: f32 = 1.2;
/// ...or this under a finger held still...
const BRAKE_S: f32 = 0.15;
/// ...for longer than this (s).
const STILL_S: f32 = 0.1;
/// A slower glide (a multiple of the cruise) is a hover.
const STOPPED_BELOW: f32 = 0.05;

/// The swipe under way, between frames. Travel is in lengths of the screen's shorter side, `x` to
/// the right and `y` back, as the glide is in multiples of the cruise.
#[derive(Default)]
pub(super) struct Swipe {
    /// Its last travel, with how long each took (s).
    recent: VecDeque<(Vec2, f32)>,
    /// How far it has gone since it began or turned back.
    pull: Vec2,
    still_s: f32,
}

impl Swipe {
    /// The `glide` after a frame of `dt_s`, no faster than the cruise may go here (`max_cruise`).
    pub fn step(
        &mut self,
        mut glide: Vec2,
        touch: &TouchIntent,
        short_side: f32,
        dt_s: f32,
        max_cruise: f32,
    ) -> Vec2 {
        if touch.tapped {
            *self = Swipe::default();
            return Vec2::ZERO;
        }
        if dt_s <= 0.0 {
            return glide;
        }
        let travel = touch.travel / short_side;
        self.pull(travel, dt_s);
        if travel.dot(glide) < 0.0 {
            glide = Vec2::ZERO;
        }
        let held_still =
            touch.down && travel == Vec2::ZERO && touch.look == Vec2::ZERO && touch.spread == 0.0;
        self.still_s = if held_still { self.still_s + dt_s } else { 0.0 };
        let fade_s = if self.still_s > STILL_S {
            BRAKE_S
        } else {
            FADE_S
        };
        glide *= (-dt_s / fade_s).exp();
        if !touch.down {
            glide += std::mem::take(self).sends_off();
        }
        if glide.length() < STOPPED_BELOW {
            return Vec2::ZERO;
        }
        // The cruise's limits: sideways and back, 1x at most.
        let slow = max_cruise.min(1.0);
        Vec2::new(
            glide.x.max(-slow).min(slow),
            glide.y.max(-max_cruise).min(slow),
        )
    }

    fn pull(&mut self, travel: Vec2, dt_s: f32) {
        if self.recent.is_empty() && travel == Vec2::ZERO {
            return;
        }
        if self.pull.dot(travel) < 0.0 {
            self.pull = Vec2::ZERO;
            self.recent.clear();
        }
        self.pull += travel;
        self.recent.push_back((travel, dt_s));
        let mut span_s: f32 = self.recent.iter().map(|(_, s)| s).sum();
        while let Some(&(_, first_s)) = self.recent.front()
            && span_s - first_s >= RECENT_S
        {
            span_s -= first_s;
            self.recent.pop_front();
        }
    }

    /// The glide this swipe starts as its finger lifts.
    fn sends_off(mut self) -> Vec2 {
        // The finger often lifts in a frame of its own, in which it no longer moves.
        if self.recent.len() > 1 && self.recent.back().is_some_and(|(t, _)| *t == Vec2::ZERO) {
            self.recent.pop_back();
        }
        let (travel, span_s) = self
            .recent
            .iter()
            .fold((Vec2::ZERO, 0.0), |(t, s), (dt, ds)| (t + dt, s + ds));
        if span_s <= 0.0 {
            return Vec2::ZERO;
        }
        let boost = 1.0 + (LONG_BOOST - 1.0) * self.pull.length().min(1.0);
        travel / span_s * SCREEN_S * boost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const SIDE: f32 = 400.0;

    fn frame(travel: Vec2, down: bool) -> TouchIntent {
        TouchIntent {
            travel: travel * SIDE,
            down,
            ..default()
        }
    }

    /// The glide after a swipe of `screens` in `s`, begun at `glide`, whose finger lifts in a frame
    /// of its own.
    fn swiped(glide: Vec2, screens: Vec2, s: f32, max_cruise: f32) -> Vec2 {
        let mut swipe = Swipe::default();
        let frames = (s / DT).round();
        let moves = (0..frames as usize).map(|_| frame(screens / frames, true));
        moves
            .chain([frame(Vec2::ZERO, false)])
            .fold(glide, |g, f| swipe.step(g, &f, SIDE, DT, max_cruise))
    }

    fn ahead(screens: f32) -> Vec2 {
        Vec2::new(0.0, -screens)
    }

    #[test]
    fn a_quicker_or_a_longer_swipe_glides_faster() {
        let speed = |screens, s| {
            let glide = swiped(Vec2::ZERO, ahead(screens), s, 4.0);
            assert_eq!(glide.x, 0.0);
            -glide.y
        };
        let slow = speed(0.3, 0.6);
        assert!(slow > 0.8 && slow < 1.5, "{slow}");
        assert!(speed(0.3, 0.3) > 1.8 * slow);
        // As quick, but twice as long.
        assert!(speed(0.6, 1.2) > 1.3 * slow);
        assert_eq!(speed(0.6, 0.1), 4.0);
    }

    #[test]
    fn it_keeps_to_the_cruise_s_limits() {
        assert_eq!(swiped(Vec2::ZERO, ahead(0.8), 0.1, 1.5), ahead(1.5));
        assert_eq!(swiped(Vec2::ZERO, ahead(-0.8), 0.1, 4.0), ahead(-1.0));
        assert_eq!(swiped(Vec2::ZERO, Vec2::X * -0.8, 0.1, 4.0), Vec2::NEG_X);
    }

    #[test]
    fn a_glide_fades_to_a_hover() {
        let mut swipe = Swipe::default();
        let mut glide = ahead(4.0);
        let mut last = glide;
        let mut s = 0.0;
        while glide != Vec2::ZERO {
            glide = swipe.step(glide, &frame(Vec2::ZERO, false), SIDE, DT, 4.0);
            assert!(glide.length() < last.length());
            last = glide;
            s += DT;
        }
        assert!(s > 3.0 && s < 6.0, "{s}");
    }

    #[test]
    fn a_finger_that_stops_before_it_lifts_sends_nothing_off() {
        let mut swipe = Swipe::default();
        let moves = [frame(ahead(0.05), true); 6];
        let rests = [frame(Vec2::ZERO, true); 9];
        let mut glide = Vec2::ZERO;
        for f in moves
            .iter()
            .chain(&rests)
            .chain(&[frame(Vec2::ZERO, false)])
        {
            glide = swipe.step(glide, f, SIDE, DT, 4.0);
        }
        assert_eq!(glide, Vec2::ZERO);
    }

    #[test]
    fn the_next_swipe_adds_to_it_or_ends_it() {
        let once = swiped(Vec2::ZERO, ahead(0.3), 0.6, 4.0);
        let twice = swiped(once, ahead(0.3), 0.6, 4.0);
        assert!(twice.y < 1.3 * once.y, "{twice} after {once}");
        let mut swipe = Swipe::default();
        let against = frame(ahead(-0.01), true);
        assert_eq!(swipe.step(once, &against, SIDE, DT, 4.0), Vec2::ZERO);
    }

    #[test]
    fn a_tap_ends_it_and_a_held_finger_brakes_it() {
        let tap = TouchIntent {
            tapped: true,
            ..default()
        };
        let mut swipe = Swipe::default();
        assert_eq!(swipe.step(ahead(4.0), &tap, SIDE, DT, 4.0), Vec2::ZERO);
        let after = |f: TouchIntent| {
            let mut swipe = Swipe::default();
            (0..45).fold(ahead(4.0), |g, _| swipe.step(g, &f, SIDE, DT, 4.0))
        };
        assert!(after(frame(Vec2::ZERO, true)).length() < 0.2);
        // One that turns the fly does not.
        let turning = TouchIntent {
            look: Vec2::X,
            ..frame(Vec2::ZERO, true)
        };
        assert!(after(turning).length() > 2.0);
    }
}
