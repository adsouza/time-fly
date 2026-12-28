//! The way a machine drives over its field: up and down in lines a tool's width apart, turning
//! on the headland at either end.
//!
//! A turn swings out, comes round and swings back, as far as the machine's tightest circle needs
//! to end up on the next line. The headlands and the ground beside the outermost lines are done
//! first, as on a real field, so they are cut from the start.
use bevy_math::DVec2;
use std::f64::consts::PI;

/// The lines over one field, in its own frame: metres along and across from its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rounds {
    /// How far (m) the lines are apart, and the tightest circle (its radius).
    width: f64,
    radius: f64,
    lines: usize,
    /// Half the length of a line, and where across the first one is.
    run: f64,
    first: f64,
    /// Whether the machine starts over from the last line, back to the first.
    again: bool,
}

/// Where a machine is, and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: DVec2,
    /// The way ahead (unit).
    pub ahead: DVec2,
    /// Whether it is on a line, its tool down, and not turning.
    pub working: bool,
}

/// What a machine needs of its field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// The width (m) its tool covers.
    pub width: f64,
    /// The radius (m) of its tightest circle.
    pub radius: f64,
    /// How far (m) it or its tool sticks out from the point that follows the line.
    pub around: f64,
}

/// The least a line may be long (m) for the field to be worth it.
const LEAST_RUN_M: f64 = 24.0;

/// The angle by which a turn onto a line `apart` metres away swings out first.
fn swing(apart: f64, radius: f64) -> f64 {
    ((apart + 2. * radius) / (4. * radius))
        .clamp(-1., 1.)
        .acos()
}

/// How long (m) that turn is.
fn turn_m(apart: f64, radius: f64) -> f64 {
    radius * (PI + 4. * swing(apart, radius))
}

/// Where a turn has got to after `s` metres, from the end of a line along +x at the origin to
/// the next one, `apart` metres along +y.
fn turning(s: f64, apart: f64, radius: f64) -> (DVec2, DVec2) {
    let out = swing(apart, radius);
    let (a, whole) = (s / radius, PI + 4. * out);
    if a < out {
        let at = DVec2::new(a.sin(), a.cos() - 1.) * radius;
        return (at, DVec2::new(a.cos(), -a.sin()));
    }
    if a > whole - out {
        // The first part, mirrored.
        let left = (whole - a).max(0.);
        let at = DVec2::new(left.sin(), 1. - left.cos()) * radius + DVec2::Y * apart;
        return (at, DVec2::new(-left.cos(), -left.sin()));
    }
    let heading = a - 2. * out;
    let middle = DVec2::new(2. * radius * out.sin(), apart / 2.);
    let ahead = DVec2::from_angle(heading);
    (middle - ahead.perp() * radius, ahead)
}

impl Rounds {
    /// The lines over a field of half size `half` (m along its rows and across them), or none if
    /// it is too small for the machine. One that goes over its field `again` and again needs
    /// more room beside the outermost lines, to turn round on the spot.
    pub fn new(half: DVec2, reach: Reach, again: bool) -> Option<Rounds> {
        let Reach {
            width,
            radius,
            around,
        } = reach;
        let radius = radius.max(width / 2.);
        let tightest = if again { 0. } else { width };
        let headland = (2. * swing(tightest, radius).sin() + 1.) * radius + around;
        let beside = if again { radius } else { radius - width / 2. } + around;
        let run = half.x - headland;
        let room = 2. * (half.y - beside.max(width / 2.));
        if run * 2. < LEAST_RUN_M || room < width {
            return None;
        }
        let lines = (room / width) as usize + 1;
        Some(Rounds {
            width,
            radius,
            lines,
            run,
            first: -((lines - 1) as f64) * width / 2.,
            again,
        })
    }

    /// The way (m) over the whole field once.
    pub fn length_m(&self) -> f64 {
        let n = self.lines as f64;
        n * self.run * 2. + (n - 1.) * turn_m(self.width, self.radius)
    }

    /// Where the machine is after `s` metres: it stops at the end of the last line, unless it
    /// goes over the field again.
    pub fn at(&self, s: f64) -> Spot {
        let once = self.length_m();
        if !self.again {
            return self.once(s.clamp(0., once));
        }
        let round = turn_m(0., self.radius);
        let s = s.rem_euclid(2. * (once + round));
        let (back, s) = if s < once + round {
            (false, s)
        } else {
            (true, s - once - round)
        };
        let spot = if s < once {
            self.once(s)
        } else {
            let end = self.once(once);
            let (at, ahead) = turning(s - once, 0., self.radius);
            // Out to the field's edge, whichever way it faces.
            Spot {
                at: end.at + DVec2::new(at.x * end.ahead.x, at.y),
                ahead: DVec2::new(ahead.x * end.ahead.x, ahead.y),
                working: false,
            }
        };
        if !back {
            return spot;
        }
        // The same way from the last line back to the first, starting from the end it is at.
        let turned = DVec2::new(if self.lines % 2 == 1 { -1. } else { 1. }, -1.);
        Spot {
            at: spot.at * turned,
            ahead: spot.ahead * turned,
            ..spot
        }
    }

    fn once(&self, s: f64) -> Spot {
        let line_m = self.run * 2.;
        let each = line_m + turn_m(self.width, self.radius);
        let line = ((s / each) as usize).min(self.lines - 1);
        let s = s - line as f64 * each;
        let way = if line.is_multiple_of(2) { 1. } else { -1. };
        let across = self.across(line);
        if s <= line_m || line + 1 == self.lines {
            return Spot {
                at: DVec2::new((s - self.run) * way, across),
                ahead: DVec2::X * way,
                working: true,
            };
        }
        let (at, ahead) = turning(s - line_m, self.width, self.radius);
        Spot {
            at: DVec2::new((self.run + at.x) * way, across + at.y),
            ahead: DVec2::new(ahead.x * way, ahead.y),
            working: false,
        }
    }

    /// Where across the field `line` is (m).
    fn across(&self, line: usize) -> f64 {
        self.first + line as f64 * self.width
    }

    /// Whether the tool, `reach` metres ahead of the machine, has been over `at` (along, across)
    /// once the machine has driven `s` metres. The headlands and the ground beside the outermost
    /// lines were done first.
    pub fn done(&self, at: DVec2, s: f64, reach: f64) -> bool {
        let line = ((at.y - self.first) / self.width + 0.5).floor();
        if at.x.abs() >= self.run || line < 0. || line >= self.lines as f64 {
            return true;
        }
        let each = self.run * 2. + turn_m(self.width, self.radius);
        let line = line as usize;
        let way = if line.is_multiple_of(2) { 1. } else { -1. };
        line as f64 * each + at.x * way + self.run <= s + reach
    }

    /// The stretches of line the machine has finished after `s` metres: where each starts and
    /// ends.
    pub fn finished(&self, s: f64) -> impl Iterator<Item = [DVec2; 2]> + '_ {
        let each = self.run * 2. + turn_m(self.width, self.radius);
        (0..self.lines).map_while(move |line| {
            let done = (s - line as f64 * each).min(self.run * 2.);
            let way = if line.is_multiple_of(2) { 1. } else { -1. };
            (done > 0.)
                .then(|| [0., done].map(|d| DVec2::new((d - self.run) * way, self.across(line))))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REACH: Reach = Reach {
        width: 4.2,
        radius: 5.,
        around: 3.,
    };

    fn field(again: bool) -> Rounds {
        Rounds::new(DVec2::new(60., 33.), REACH, again).unwrap()
    }

    /// Nothing jumps, everything faces the way it goes, and the machine stays on its field.
    fn drives_well(rounds: &Rounds, half: DVec2, length: f64) {
        let step = 0.05;
        let mut last = rounds.at(0.);
        for k in 1..(length / step) as usize {
            let spot = rounds.at(k as f64 * step);
            let moved = spot.at - last.at;
            assert!((moved.length() - step).abs() < step * 0.02, "{k}: {moved}");
            assert!(moved.normalize().dot(spot.ahead) > 0.999, "{k}: {spot:?}");
            assert!((spot.ahead.length() - 1.).abs() < 1e-9);
            let room = half - spot.at.abs();
            assert!(room.min_element() > REACH.around - 1e-6, "{k}: {spot:?}");
            last = spot;
        }
    }

    #[test]
    fn a_combine_goes_over_its_field_once_and_stops() {
        let rounds = field(false);
        drives_well(&rounds, DVec2::new(60., 33.), rounds.length_m());
        let end = rounds.at(rounds.length_m());
        assert_eq!(rounds.at(rounds.length_m() + 500.), end);
        assert!(end.working);
    }

    #[test]
    fn a_tractor_goes_back_the_way_it_came_for_ever() {
        for half in [DVec2::new(60., 33.), DVec2::new(60., 36.)] {
            let rounds = Rounds::new(half, REACH, true).unwrap();
            let whole = 2. * (rounds.length_m() + turn_m(0., REACH.radius));
            drives_well(&rounds, half, whole * 1.2);
            let (a, b) = (rounds.at(12.), rounds.at(12. + whole));
            assert!(a.at.distance(b.at) < 1e-6 && a.ahead.distance(b.ahead) < 1e-6);
        }
    }

    #[test]
    fn a_wide_tool_turns_in_a_half_circle() {
        let wide = Reach {
            width: 14.,
            radius: 5.,
            around: 3.,
        };
        let half = DVec2::new(180., 60.);
        let rounds = Rounds::new(half, wide, false).unwrap();
        drives_well(&rounds, half, rounds.length_m());
        assert!((turn_m(14., 7.) - 7. * PI).abs() < 1e-9);
    }

    #[test]
    fn the_crop_falls_as_the_machine_passes() {
        let rounds = field(false);
        let middle = DVec2::new(3., rounds.across(4) + 0.6);
        let before = |s: f64| rounds.done(middle, s, 0.);
        let there = (0..)
            .map(|k| f64::from(k) * 0.5)
            .find(|s| before(*s))
            .unwrap();
        let spot = rounds.at(there);
        assert!(spot.at.distance(middle) < 1.3 && spot.working, "{spot:?}");
        assert!(rounds.done(middle, there - 3., 3.5));
        // The headlands and the sides are cut first.
        assert!(rounds.done(DVec2::new(58., 0.), 0., 0.));
        assert!(rounds.done(DVec2::new(0., 32.), 0., 0.));
        assert!(!rounds.done(DVec2::new(0., 0.), 0., 0.));
        // All of it in the end.
        assert!(rounds.done(DVec2::new(0., 0.), rounds.length_m(), 0.));
    }

    #[test]
    fn straw_lies_on_the_finished_lines() {
        let rounds = field(false);
        assert_eq!(rounds.finished(0.).count(), 0);
        let half = rounds.finished(rounds.length_m() / 2.).count();
        assert_eq!(half, rounds.lines.div_ceil(2));
        let all: Vec<_> = rounds.finished(rounds.length_m()).collect();
        assert_eq!(all.len(), rounds.lines);
        for [a, b] in all {
            assert!((a.distance(b) - rounds.run * 2.).abs() < 1e-9 && a.y == b.y);
        }
    }

    #[test]
    fn a_small_field_has_no_machine() {
        assert!(Rounds::new(DVec2::new(20., 30.), REACH, false).is_none());
        assert!(Rounds::new(DVec2::new(60., 5.), REACH, false).is_none());
    }
}
