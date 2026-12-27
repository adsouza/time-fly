//! What the late water's faucet and its fly do, second by second (owner's asks, 2026-12-24 and
//! 25). The tap fills a lake in a block of land, with no fly about. The full lake spills over its
//! lower bank, and the block turns a quarter round to bring that side to the front. A nymph comes
//! up out of the lake, rides the overflow over the edge, becomes a dragonfly in the air as it
//! falls, and flies figures of eight round the two streams for as long as the wait lasts.
//!
//! Places are in the picture's square (x right, y down, side 1), as `faucet.wesl` draws them;
//! `ui::notices::faucet` hands the shader the lake's state and [`super::circle`] flies the fly.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

/// The block and its water, as `faucet.wesl` has them.
const STREAM_X: f32 = 0.6;
const SPOUT_Y: f32 = 0.4;
const LAKE_LOW_Y: f32 = 0.862;
const BANK_X: f32 = 0.82;
const BANK_Y: f32 = 0.712;
const EDGE_X: f32 = 0.9;
const SPILL_DEPTH: f32 = 0.019;
const LAKE_FULL_Y: f32 = BANK_Y - SPILL_DEPTH;
const ABOVE_SIN: f32 = 0.309;
const ABOVE_COS: f32 = 0.951;

/// How long the lake takes to fill, and the block then to turn (s).
pub const FILL_S: f32 = 8.0;
const TURN_S: f32 = 5.0;

/// The nymph comes up through the water from here to here, and is over the edge here.
const RISE_FROM_S: f32 = 8.3;
const SPLASH_S: f32 = 8.6;
const AFLOAT_S: f32 = 9.3;
const OVER_S: f32 = 12.0;
/// So long into its fall it is a dragonfly, whose wings take so long to unfold (s).
const CHANGE_AFTER_S: f32 = 0.7;
const UNFOLD_S: f32 = 0.7;
/// So long into its fall it starts to climb away, and so long after that it is on its eight (s).
const CLIMB_AFTER_S: f32 = 1.0;
const CLIMB_S: f32 = 1.3;
/// Its fall's first speed and half its pull (sides a second, and a second squared).
const DROP_SPEED: f32 = 0.16;
const DROP_PULL: f32 = 0.15;
/// One figure of eight (s).
const EIGHT_S: f32 = 8.0;

/// Where the nymph comes out of the lake: how far along the block from the stream.
const SPLASH_X: f32 = 0.1;

/// The faucet's water and its block of land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Works {
    /// How full the lake is, 0 to 1.
    pub fill: f32,
    /// Seconds the overflow has run.
    pub spilled_s: f32,
    /// How far the block has turned (radians).
    pub turn: f32,
    /// Seconds since the nymph broke the lake's water; long ago before it has.
    pub splashed_s: f32,
}

/// What the picture draws in front of the fly; the rest is behind it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum InFront {
    #[default]
    Nothing,
    /// The tap and its stream, which reaches down to here.
    Tap(f32),
    /// The water it is partly under, from this height down.
    Water(f32),
}

impl InFront {
    /// The two areas of the picture's square it covers (empty where it needs fewer).
    pub fn areas(self) -> [Rect; 2] {
        match self {
            InFront::Nothing => [Rect::default(); 2],
            InFront::Tap(lands_y) => [
                Rect::new(0.1, 0.0, 0.7, SPOUT_Y + 0.005),
                Rect::new(STREAM_X - 0.034, SPOUT_Y + 0.005, STREAM_X + 0.034, lands_y),
            ],
            InFront::Water(y) => [Rect::new(0.0, y, 1.0, y.max(1.05)), Rect::default()],
        }
    }
}

/// The creature over the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// Its middle in the picture's square, and its length over the square's side.
    pub at: Vec2,
    pub length: f32,
    /// A way for it to look (right, up and towards the viewer), and how far it does so rather
    /// than along its path, 0 to 1.
    pub look: Vec3,
    pub look_share: f32,
    pub nymph: bool,
    /// How far the dragonfly's wings are folded away, 0 to 1.
    pub folded: f32,
    pub in_front: InFront,
}

/// From 0 to 1 between `from` and `to`, at rest at both ends.
fn ease(at: f32, from: f32, to: f32) -> f32 {
    let x = ((at - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Works {
    /// The works `elapsed_s` after the tap opened.
    pub fn at(elapsed_s: f32) -> Self {
        Works {
            // The valley widens upward, so an even stream lifts the lake ever slower.
            fill: (elapsed_s / FILL_S).clamp(0.0, 1.0).powf(0.8),
            spilled_s: (elapsed_s - FILL_S).max(0.0),
            turn: FRAC_PI_2 * ease(elapsed_s, FILL_S, FILL_S + TURN_S),
            splashed_s: if elapsed_s < SPLASH_S {
                1e3
            } else {
                elapsed_s - SPLASH_S
            },
        }
    }

    /// How far along the block from the stream the splash was.
    pub fn splash_x(&self) -> f32 {
        SPLASH_X
    }

    fn lake_y(&self) -> f32 {
        LAKE_LOW_Y.lerp(LAKE_FULL_Y, self.fill)
    }

    /// The water's surface `x` along the block from the stream.
    fn water_y(&self, x: f32) -> f32 {
        let past = STREAM_X + x - BANK_X;
        if past > 0.0 {
            BANK_Y + 3.0 * past * past - SPILL_DEPTH
        } else {
            self.lake_y()
        }
    }

    /// Where a point of the block is drawn: `x` along it from the stream, at height `y`, in its
    /// middle.
    fn drawn(&self, x: f32, y: f32) -> Vec2 {
        let (sin, cos) = self.turn.sin_cos();
        Vec2::new(
            STREAM_X + x * cos,
            LAKE_FULL_Y + (y - LAKE_FULL_Y) * ABOVE_COS + x * sin * ABOVE_SIN,
        )
    }

    /// Where the water `x` along the block from the stream is drawn.
    fn afloat(&self, x: f32) -> Vec2 {
        self.drawn(x, self.water_y(x))
    }
}

/// The figure of eight round both streams, `round` radians on from behind the tap's: across and
/// down between the two, and round in front of the falling water.
fn figure_of_eight(round: f32) -> (Vec2, f32) {
    let low = 0.5 - 0.5 * round.cos();
    (
        Vec2::new(
            STREAM_X + 0.35 * (2.0 * round).sin(),
            0.49 + 0.66 * low.powf(1.3),
        ),
        0.3_f32.lerp(0.62, low),
    )
}

/// The creature `elapsed_s` after the tap opened; none until the nymph is on its way up.
pub fn flight(elapsed_s: f32) -> Option<Flight> {
    if elapsed_s < RISE_FROM_S {
        None
    } else if elapsed_s < OVER_S {
        Some(afloat(elapsed_s))
    } else {
        Some(over_the_edge(elapsed_s))
    }
}

/// The nymph comes up through the full lake and lets the overflow carry it to the edge.
fn afloat(elapsed_s: f32) -> Flight {
    let works = Works::at(elapsed_s);
    let carried = (elapsed_s - RISE_FROM_S) / (OVER_S - RISE_FROM_S);
    let x = SPLASH_X.lerp(EDGE_X - STREAM_X, carried * carried);
    let water = works.afloat(x);
    let sunk = 1.0 - ease(elapsed_s, RISE_FROM_S, AFLOAT_S);
    let bob = 0.004 * (elapsed_s * 5.0).sin();
    // At the edge the water no longer hides its legs.
    let clear = 0.12 * ease(x, 0.2, EDGE_X - STREAM_X);
    let (sin, cos) = works.turn.sin_cos();
    Flight {
        at: water + Vec2::new(0.0, 0.24 * sunk - 0.015 + bob),
        length: 0.32_f32.lerp(0.42, carried),
        look: Vec3::new(cos, 1.2 * sunk, sin),
        look_share: 1.0,
        nymph: true,
        folded: 1.0,
        in_front: InFront::Water(water.y + clear),
    }
}

/// The nymph falls with the overflow, is a dragonfly before it is down, and climbs away on to
/// its figure of eight.
fn over_the_edge(elapsed_s: f32) -> Flight {
    let works = Works::at(elapsed_s);
    let falling = elapsed_s - OVER_S;
    let edge = works.afloat(EDGE_X - STREAM_X);
    let fell = (DROP_SPEED + DROP_PULL * falling) * falling;
    let climb = ease(falling, CLIMB_AFTER_S, CLIMB_AFTER_S + CLIMB_S);
    // It joins the eight at its foot, in front of the falling water.
    let on_eight = falling - CLIMB_AFTER_S - CLIMB_S;
    let round = PI + TAU * on_eight / EIGHT_S;
    let (eight, length) = figure_of_eight(round);
    let nymph = falling < CHANGE_AFTER_S;
    let tipped = ease(falling, 0.0, 0.5);
    let (sin, cos) = works.turn.sin_cos();
    Flight {
        at: (edge + Vec2::new(0.0, fell - 0.012)).lerp(eight, climb),
        length: 0.42_f32.lerp(0.52, tipped).lerp(length, climb),
        look: Vec3::new(cos, -1.1 * tipped, sin),
        look_share: 1.0 - climb,
        nymph,
        folded: 1.0 - ease(falling, CHANGE_AFTER_S, CHANGE_AFTER_S + UNFOLD_S),
        in_front: if climb >= 1.0 && round.cos() > 0.55 {
            InFront::Tap(works.drawn(0.0, works.lake_y()).y)
        } else {
            InFront::Nothing
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The creature through its first minute, in fiftieths of a second.
    fn minute() -> impl Iterator<Item = (f32, Flight)> {
        (0..3_000)
            .map(|i| i as f32 / 50.0)
            .filter_map(|s| flight(s).map(|f| (s, f)))
    }

    #[test]
    fn nothing_flies_until_the_nymph_comes_up_out_of_the_overflowing_lake() {
        let (first, nymph) = minute().next().unwrap();
        assert!((RISE_FROM_S..RISE_FROM_S + 0.05).contains(&first));
        assert!(nymph.nymph);
        assert!(Works::at(first).spilled_s > 0.0);
        // It starts wholly under the water, which it breaks with a splash.
        let water = Works::at(first).afloat(SPLASH_X);
        assert_eq!(nymph.in_front, InFront::Water(water.y));
        assert!(nymph.at.y - 0.5 * nymph.length > water.y, "{nymph:?}");
        assert!(Works::at(SPLASH_S - 0.01).splashed_s > 100.0);
        assert!(Works::at(SPLASH_S + 0.01).splashed_s < 0.02);
    }

    #[test]
    fn the_shader_draws_the_block_the_fly_flies_round() {
        let wesl = include_str!("../../../timefly/assets/shaders/faucet.wesl");
        for (name, value) in [
            ("STREAM_X", STREAM_X),
            ("SPOUT_Y", SPOUT_Y),
            ("LAKE_LOW_Y", LAKE_LOW_Y),
            ("BANK_X", BANK_X),
            ("BANK_Y", BANK_Y),
            ("EDGE_X", EDGE_X),
            ("SPILL_DEPTH", SPILL_DEPTH),
            ("ABOVE_SIN", ABOVE_SIN),
            ("ABOVE_COS", ABOVE_COS),
        ] {
            let line = format!("const {name}: f32 = {value};");
            assert!(wesl.contains(&line), "{line}");
        }
    }

    #[test]
    fn the_block_turns_a_quarter_once_the_lake_is_full() {
        assert_eq!(Works::at(FILL_S).turn, 0.0);
        assert_eq!(Works::at(FILL_S + TURN_S).turn, FRAC_PI_2);
        assert_eq!(Works::at(600.0).turn, FRAC_PI_2);
        // The edge the lake spills over starts at the right and ends in front, lower down.
        let edge = |s| Works::at(s).afloat(EDGE_X - STREAM_X);
        assert!((edge(FILL_S).x - EDGE_X).abs() < 1e-6);
        assert!((edge(60.0).x - STREAM_X).abs() < 1e-6);
        assert!(edge(60.0).y > edge(FILL_S).y + 0.05);
    }

    #[test]
    fn the_nymph_becomes_a_dragonfly_in_the_air() {
        let mut flying = minute();
        let mut before = flying.next().unwrap().1;
        let mut changes = Vec::new();
        for (s, now) in flying {
            if now.nymph != before.nymph {
                changes.push(s);
                // The nymph has no wings, so the dragonfly's are folded away as they change.
                assert!(now.folded > 0.9 && before.folded > 0.9, "at {s}");
            }
            before = now;
        }
        let [in_air] = changes[..] else {
            panic!("{changes:?}")
        };
        let edge = Works::at(in_air).afloat(EDGE_X - STREAM_X);
        assert!(flight(in_air).unwrap().at.y > edge.y + 0.1);
        assert_eq!(flight(in_air + 1.0).unwrap().folded, 0.0);
    }

    #[test]
    fn it_never_jumps() {
        let mut flying = minute();
        let mut before = flying.next().unwrap().1;
        for (s, now) in flying {
            let moved = now.at.distance(before.at);
            assert!(moved < 0.03, "{moved} at {s}");
            assert!((now.length - before.length).abs() < 0.01, "at {s}");
            before = now;
        }
    }

    #[test]
    fn its_eight_goes_behind_the_stream_and_before_the_falling_water() {
        let from = OVER_S + CLIMB_AFTER_S + CLIMB_S;
        let mut crossings = Vec::new();
        let mut before = flight(from).unwrap();
        for i in 1..(EIGHT_S * 50.0) as u32 {
            let now = flight(from + i as f32 / 50.0).unwrap();
            // The stream comes between only while the fly is well to one side of it.
            if (now.in_front == InFront::Nothing) != (before.in_front == InFront::Nothing) {
                let aside = (now.at.x - STREAM_X).abs();
                assert!(aside > 0.5 * now.length + 0.04, "{now:?}");
            }
            if (now.at.x - STREAM_X).signum() != (before.at.x - STREAM_X).signum() {
                crossings.push((now.at.y, now.in_front != InFront::Nothing));
            }
            before = now;
        }
        // Down between the two streams, behind the tap's, and down between them again.
        let behind: Vec<bool> = crossings.iter().map(|c| c.1).collect();
        assert_eq!(behind, [false, true, false], "{crossings:?}");
        let edge = Works::at(from).afloat(EDGE_X - STREAM_X).y;
        assert!(crossings[1].0 > SPOUT_Y && crossings[1].0 < crossings[0].0);
        assert!(crossings[0].0 < edge && crossings[2].0 < edge);
        assert!(flight(from).unwrap().at.y > edge + 0.2);
    }
}
