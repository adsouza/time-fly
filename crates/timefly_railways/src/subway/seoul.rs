//! The ways down to Seoul's subway: a wall of granite round the stair and a pole beside it, with the
//! line's number and the station's name on yellow since the 2000s. Of today's, every other stair has
//! a roof on glass walls.
//!
//! The shapes and colours are after photographs; the measures are our own.

use bevy_math::{Vec2, Vec3};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::Station;

use super::letters::{self, Board};
use super::paint::{ALL, Paint, dim, rgb};
use super::paris::{SIDE_M, parapet, up};
use super::street::{self, Shelter};
use super::{Era, RAILING_M, Run};

/// How high (m) over the top step the poles reach.
pub(super) const HIGH_M: f32 = 3.5;

/// Whether the stair number `index` of a station has a roof in `year`.
pub(super) fn has_canopy(year: CalendarYear, index: usize) -> bool {
    year >= CalendarYear(2000) && index.is_multiple_of(2)
}

/// The way in down `run`: `iron` has what daylight falls on and `lamps` what shines by itself.
pub(super) fn entrance(
    (iron, lamps): (&mut Paint, &mut Paint),
    run: &Run,
    station: &Station,
    era: Era,
) {
    if run.roofed {
        let style = Shelter {
            modern: true,
            parts: [0x7f868b, 0xb0c6cc, 0xb9bfc2].map(rgb),
            board: [0x33383d, 0xf6f6f2].map(rgb),
            word: "지하철",
            word_ink: rgb(0x33383d),
            badge: None,
        };
        street::shelter((iron, lamps), run, station, era, &style);
    } else {
        street::threshold(iron, run);
        parapet(iron, run, rgb(0xb5b2aa));
        pole(iron, lamps, run, station, era);
    }
}

/// The pole at the top step: a lit box on it with the line's number over the station's name, to be
/// read from both sides.
fn pole(iron: &mut Paint, lamps: &mut Paint, run: &Run, station: &Station, era: Era) {
    let at = |y: f32| run.at(0.0, SIDE_M, run.top.y + y);
    let steel = rgb(0x7f868b);
    let half = Vec2::new(0.36, 0.5);
    let middle = HIGH_M - half.y - 0.04;
    iron.bar(at(RAILING_M), at(middle - half.y), [0.055, 0.055], 8, steel);
    let front = Board {
        centre: at(middle),
        along: up(run.along.perp()),
        out: -up(run.along),
    };
    let case = Vec3::new(half.x + 0.03, half.y + 0.03, 0.08);
    iron.block(front.centre, front.along, case, steel, ALL);
    // Yellow since the 2000s, white before.
    let ground = if era.year >= CalendarYear(2000) {
        0xf4c414
    } else {
        0xf1efe6
    };
    let ink = rgb(0x17181a);
    let route = &station.routes[0];
    let name = letters::shown(station.sign(era.year), 12);
    let under = letters::shown(station.name_in(era.year), 16);
    let wide = 2.0 * half.x - 0.08;
    for board in [front, front.back(0.0)] {
        board.panel(lamps, Vec2::ZERO, half, 0.085, dim(rgb(ground), 1.05));
        let ahead = Board {
            centre: board.centre + board.out * 0.085,
            ..board
        };
        let colours = letters::route(route).map(rgb);
        ahead.disc(lamps, Vec2::Y * 0.22, 0.17, route, colours);
        let mut write = |text: &str, y: f32, most: f32| {
            let height = letters::fit(text, most, wide);
            ahead.write(lamps, text, Vec2::Y * y, height, 0.006, ink);
        };
        write(&name, -0.12, 0.17);
        write(&under, -0.32, 0.07);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roofs_came_with_the_new_century() {
        assert!((0..4).all(|i| !has_canopy(CalendarYear(1991), i)));
        let now = [0, 1, 2, 3].map(|i| has_canopy(CalendarYear::PRESENT, i));
        assert_eq!(now, [true, false, true, false]);
    }
}
