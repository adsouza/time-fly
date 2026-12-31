//! The ways down to Paris's metro. The first company's, of 1900 to 1913, are Hector Guimard's:
//! cast iron that grows like a plant, two stalks with red lamps, and METROPOLITAIN between them.
//! Most went in the decades after the war; those that are monuments still stand ([`Station`]'s
//! `listed`). Everywhere else is a low wall of stone with a lamp post, and since the 1970s a mast
//! with a yellow M. A few of Guimard's had a glass roof ([`has_kiosk`]).
//!
//! The shapes and colours are after photographs; the measures are rounded from the surviving ones.

use bevy_math::{Vec2, Vec3};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::{STAIR_HALF_M, Station};

use super::letters::{self, Board};
use super::paint::{ALL, Colour, Paint, STANDING, dim, rgb};
use super::street::{self, ROOF_HALF_M, ROOF_M, ROOF_REACH_M};
use super::{Era, RAILING_M, Run};

/// How high (m) over the top step the lamps and masts reach.
pub(super) const HIGH_M: f32 = 4.05;
/// The middle of the railing's bars, from the stair's middle.
pub(super) const SIDE_M: f32 = STAIR_HALF_M as f32 + 0.17;
/// The greyish green that the iron has been painted since the first years.
const IRON: u32 = 0x4f7a63;
const STONE: u32 = 0xcfc8b4;

/// How a station's ways in look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Guimard,
    /// A stone wall and a lamp post with METRO on it.
    Stone,
    /// A stone wall and a mast with an M.
    Mast,
}

/// The style of the stair number `index` of a station in `year`.
fn style(station: &Station, year: CalendarYear, index: usize) -> Style {
    let opened = station.opened();
    let is_second = |r: &String| r.starts_with("PA12") || r.starts_with("PA13");
    let first_company = !station.routes.iter().any(is_second);
    let kept = station.listed && index < 2;
    match () {
        _ if has_kiosk(station, year) && index == 0 => Style::Guimard,
        _ if first_company
            && opened <= CalendarYear(1913)
            && (year <= CalendarYear(1960) || kept) =>
        {
            Style::Guimard
        }
        _ if opened <= CalendarYear(1970) => Style::Stone,
        _ => Style::Mast,
    }
}

/// Whether the station's first stair has a glass roof of Guimard's in `year`: Porte Dauphine's
/// always stood there; Abbesses's came from the Hôtel de Ville in 1974, and Châtelet's is a copy
/// of 2000.
pub(super) fn has_kiosk(station: &Station, year: CalendarYear) -> bool {
    match station.stop.as_str() {
        "PA2-01" => true,
        "PA12-09" => year >= CalendarYear(1974),
        "PA4-13" => year >= CalendarYear(2000),
        _ => false,
    }
}

/// The way in down `run`, the station's stair number `index`: `iron` has what daylight falls on
/// and `lamps` what shines by itself.
pub(super) fn entrance(
    (iron, lamps): (&mut Paint, &mut Paint),
    run: &Run,
    station: &Station,
    era: Era,
    index: usize,
) {
    street::threshold(iron, run);
    let style = style(station, era.year, index);
    if style == Style::Guimard {
        balustrade(iron, run);
        if run.roofed {
            kiosk(iron, lamps, run);
        } else {
            stalks(iron, lamps, run);
        }
        metropolitain(iron, run);
    } else {
        parapet(iron, run, rgb(STONE));
        post(iron, lamps, run, style);
    }
    plate(iron, run, station, era);
}

pub(super) fn up(p: Vec2) -> Vec3 {
    Vec3::new(p.x, 0.0, p.y)
}

/// The railing's three sides, each from and to along the stair and across it.
fn sides(run: &Run) -> [[Vec3; 2]; 3] {
    let far = run.open + 0.17;
    let at = |u: f32, v: f32| run.at(u, v, run.top.y);
    [
        [at(0.0, SIDE_M), at(far, SIDE_M)],
        [at(far, SIDE_M), at(far, -SIDE_M)],
        [at(far, -SIDE_M), at(0.0, -SIDE_M)],
    ]
}

/// A course of a wall from `a` to `b` between two heights over them.
fn course(paint: &mut Paint, [a, b]: [Vec3; 2], [low, high]: [f32; 2], thick: f32, c: Colour) {
    let middle = (a + b) / 2.0 + Vec3::Y * ((low + high) / 2.0);
    let half = Vec3::new(a.distance(b) / 2.0 + thick, (high - low) / 2.0, thick);
    paint.block(middle, (b - a).normalize(), half, c, ALL);
}

/// A bent bar through `points`, thinner toward its end.
fn stem(paint: &mut Paint, points: &[Vec3], [from, to]: [f32; 2], sides: usize, colour: Colour) {
    let n = points.len() - 1;
    let thick = |i: usize| from + (to - from) * i as f32 / n as f32;
    for (i, pair) in points.array_windows::<2>().enumerate() {
        paint.bar(pair[0], pair[1], [thick(i), thick(i + 1)], sides, colour);
    }
}

/// Guimard's railing: a stone kerb, and shields of iron between its posts.
fn balustrade(iron: &mut Paint, run: &Run) {
    const PANEL_M: f32 = 0.98;
    // The outline of a shield and the stalk in it, across and up.
    const SHIELD: [(f32, f32); 9] = [
        (-0.30, 1.04),
        (-0.40, 0.86),
        (-0.36, 0.52),
        (-0.22, 0.30),
        (0.0, 0.2),
        (0.22, 0.30),
        (0.36, 0.52),
        (0.40, 0.86),
        (0.30, 1.04),
    ];
    const LEAF: [(f32, f32); 4] = [(0.0, 0.2), (0.05, 0.5), (0.13, 0.75), (0.02, 0.9)];
    let green = rgb(IRON);
    for [a, b] in sides(run) {
        course(iron, [a, b], [-0.35, 0.16], 0.14, rgb(STONE));
        let dir = (b - a).normalize();
        let long = a.distance(b);
        let count = (long / PANEL_M).round().max(1.0);
        let wide = long / count;
        for i in 0..count as usize {
            let middle = a + dir * (wide * (i as f32 + 0.5));
            let at = |&(x, y): &(f32, f32)| middle + dir * (x * wide) + Vec3::Y * y;
            let shield: Vec<_> = SHIELD.iter().map(at).collect();
            stem(iron, &shield, [0.022; 2], 5, green);
            for way in [1.0, -1.0] {
                let leaf: Vec<_> = LEAF.iter().map(|&(x, y)| at(&(x * way, y))).collect();
                stem(iron, &leaf, [0.02, 0.012], 4, green);
            }
            iron.block(
                at(&(0.0, 0.62)),
                dir,
                Vec3::new(0.09, 0.07, 0.02),
                dim(green, 1.15),
                ALL,
            );
            let post = [(-0.5, 0.1), (-0.5, 0.7), (-0.49, 1.13)];
            stem(iron, &post.map(|p| at(&p)), [0.04, 0.028], 6, green);
            // The rail over it rises and falls.
            let rail = [
                (-0.5, 1.1),
                (-0.25, 1.05),
                (0.0, 1.08),
                (0.25, 1.05),
                (0.5, 1.1),
            ];
            stem(iron, &rail.map(|p| at(&p)), [0.03; 2], 5, green);
        }
    }
}

/// The two stalks at the top step, which lean over it with a lamp like a bud at the end.
fn stalks(iron: &mut Paint, lamps: &mut Paint, run: &Run) {
    // Out from the stair and up.
    const STALK: [(f32, f32); 8] = [
        (0.0, 0.0),
        (0.0, 1.1),
        (0.05, 1.9),
        (0.12, 2.6),
        (0.1, 3.2),
        (-0.06, 3.62),
        (-0.28, 3.8),
        (-0.46, 3.78),
    ];
    let green = rgb(IRON);
    for way in [1.0, -1.0] {
        let at = |&(out, y): &(f32, f32)| run.at(0.0, way * (SIDE_M + out), run.top.y + y);
        let stalk: Vec<_> = STALK.iter().map(at).collect();
        stem(iron, &stalk, [0.1, 0.035], 8, green);
        // The root, and leaves where the stalk bends.
        iron.bar(at(&(0.0, 0.0)), at(&(0.0, 0.5)), [0.19, 0.1], 8, green);
        iron.bar(at(&(0.1, 3.1)), at(&(0.28, 3.62)), [0.06, 0.02], 6, green);
        iron.bar(at(&(0.06, 2.9)), at(&(-0.22, 3.2)), [0.05, 0.015], 6, green);
        let tip = at(&(-0.46, 3.78));
        iron.bar(tip, tip - Vec3::Y * 0.1, [0.05, 0.11], 8, green);
        let [lit, deep] = [0xf0662c, 0xc8341c].map(|c| dim(rgb(c), 1.2));
        lamps.ball(tip - Vec3::Y * 0.2, 0.135, lit, deep);
        lamps.bar(
            tip - Vec3::Y * 0.26,
            tip - Vec3::Y * 0.42,
            [0.11, 0.02],
            8,
            deep,
        );
    }
}

/// The sign between the stalks, green on yellow, to be read from both sides.
fn metropolitain(iron: &mut Paint, run: &Run) {
    let half = Vec2::new(SIDE_M - 0.02, 0.2);
    let y = if run.roofed { ROOF_M - 0.28 } else { 2.85 };
    let front = Board {
        centre: run.at(0.0, 0.0, run.top.y + y),
        along: up(run.along.perp()),
        out: -up(run.along),
    };
    let frame = Vec3::new(half.x + 0.03, half.y + 0.03, 0.03);
    iron.block(front.centre, front.along, frame, rgb(IRON), ALL);
    let text = "METROPOLITAIN";
    let height = letters::fit(text, 0.24, 2.0 * half.x - 0.16);
    for board in [front, front.back(0.0)] {
        board.panel(iron, Vec2::ZERO, half, 0.034, rgb(0xe3c765));
        board.write(iron, text, Vec2::ZERO, height, 0.04, rgb(0x1f5a3c));
    }
}

/// A glass roof whose two sides rise outward from the middle, on iron posts, with panels of
/// glazed lava round the stair.
fn kiosk(iron: &mut Paint, lamps: &mut Paint, run: &Run) {
    let green = rgb(IRON);
    let y = run.top.y;
    let [before, past] = ROOF_REACH_M;
    let (from, to) = (-before, run.open + past);
    for (u, v) in [0.06, run.open + 0.15]
        .into_iter()
        .flat_map(|u| [(u, SIDE_M), (u, -SIDE_M)])
    {
        iron.bar(
            run.at(u, v, y),
            run.at(u, v, y + ROOF_M),
            [0.075, 0.05],
            8,
            green,
        );
        let head = run.at(u, v * 1.15, y + ROOF_M + 0.3);
        iron.bar(run.at(u, v, y + ROOF_M - 0.5), head, [0.05, 0.02], 6, green);
    }
    for [a, b] in sides(run) {
        course(iron, [a, b], [RAILING_M, 1.75], 0.02, rgb(0xd98a4e));
        course(iron, [a, b], [1.75, 1.8], 0.03, green);
        course(iron, [a, b], [1.8, ROOF_M - 0.12], 0.012, rgb(0xc9cda0));
    }
    let glass = rgb(0xd6d9ad);
    let ribs = 6;
    for way in [1.0, -1.0] {
        // Higher at its outer edge, and toward the front.
        let at = |u: f32, out: f32| {
            let front = 1.0 - (u - from) / (to - from);
            let high = ROOF_M + 0.03 + 0.3 * out + 0.12 * front;
            run.at(u, way * out * ROOF_HALF_M, y + high)
        };
        let pane = [at(from, 0.0), at(to, 0.0), at(to, 1.0), at(from, 1.0)];
        iron.quad(pane, glass, Vec3::Y);
        // What comes through it.
        lamps.quad(
            pane.map(|p| p - Vec3::Y * 0.01),
            dim(glass, 0.8),
            Vec3::NEG_Y,
        );
        for i in 0..=ribs {
            let u = from + (to - from) * i as f32 / ribs as f32;
            iron.bar(at(u, 0.0), at(u, 1.0), [0.03, 0.022], 5, green);
        }
        iron.bar(at(from, 1.0), at(to, 1.0), [0.035; 2], 6, green);
        iron.bar(at(from, 0.0), at(to, 0.0), [0.05; 2], 6, green);
    }
}

/// A low wall of dressed stone with a coping.
pub(super) fn parapet(iron: &mut Paint, run: &Run, stone: Colour) {
    for side in sides(run) {
        course(iron, side, [-0.35, 0.18], 0.16, dim(stone, 0.86));
        course(iron, side, [0.18, RAILING_M - 0.13], 0.12, stone);
        course(
            iron,
            side,
            [RAILING_M - 0.13, RAILING_M],
            0.17,
            dim(stone, 1.06),
        );
    }
    for v in [SIDE_M, -SIDE_M] {
        iron.block(
            run.at(0.0, v, run.top.y + RAILING_M / 2.0),
            up(run.along),
            Vec3::new(0.19, RAILING_M / 2.0 + 0.04, 0.19),
            dim(stone, 0.95),
            STANDING,
        );
    }
}

/// What tells from afar that the metro is here: a lamp post with its name, or a mast with an M.
fn post(iron: &mut Paint, lamps: &mut Paint, run: &Run, style: Style) {
    let at = |y: f32| run.at(0.0, SIDE_M, run.top.y + y);
    let front = |y: f32| Board {
        centre: at(y),
        along: up(run.along.perp()),
        out: -up(run.along),
    };
    if style == Style::Mast {
        let steel = rgb(0x8d9498);
        iron.bar(at(RAILING_M), at(HIGH_M - 0.75), [0.05, 0.05], 8, steel);
        for board in [front(HIGH_M - 0.4), front(HIGH_M - 0.4).back(0.0)] {
            let ring = [rgb(0x8d9498), rgb(0x8d9498)];
            board.disc(iron, Vec2::ZERO, 0.38, "", ring);
            let face = Board {
                centre: board.centre + board.out * 0.03,
                ..board
            };
            face.disc(lamps, Vec2::ZERO, 0.34, "", [rgb(0x1c3f86); 2]);
            face.write(lamps, "M", Vec2::ZERO, 0.42, 0.03, dim(rgb(0xffd21f), 1.15));
        }
        return;
    }
    let bronze = rgb(0x3f5a4c);
    iron.bar(at(RAILING_M), at(RAILING_M + 0.35), [0.13, 0.07], 8, bronze);
    iron.bar(at(RAILING_M + 0.35), at(3.5), [0.06, 0.05], 8, bronze);
    iron.bar(at(3.5), at(3.62), [0.06, 0.15], 8, bronze);
    let milk = dim(rgb(0xf8f3e2), 1.15);
    lamps.ball(at(3.82), 0.22, milk, milk);
    let board = front(3.05);
    let half = Vec2::new(0.44, 0.14);
    let case = Vec3::new(half.x + 0.04, half.y + 0.04, 0.07);
    iron.block(board.centre, board.along, case, bronze, ALL);
    for face in [board, board.back(0.0)] {
        face.panel(lamps, Vec2::ZERO, half, 0.075, dim(rgb(0xb7261d), 1.1));
        face.write(lamps, "METRO", Vec2::ZERO, 0.19, 0.08, milk);
    }
}

/// The station's name and its lines, on blue enamel over the far end of the stair.
fn plate(iron: &mut Paint, run: &Run, station: &Station, era: Era) {
    let half = Vec2::new(SIDE_M, 0.17);
    let across = up(run.along.perp());
    let centre = run.at(run.open + 0.17, 0.0, run.top.y + 1.42);
    iron.block(
        centre,
        across,
        Vec3::new(half.x, half.y, 0.025),
        rgb(0x17387f),
        ALL,
    );
    for e in [-0.85, 0.85] {
        let p = centre + across * (e * half.x);
        iron.bar(
            p - Vec3::Y * 0.36,
            p - Vec3::Y * 0.16,
            [0.02; 2],
            6,
            rgb(IRON),
        );
    }
    // The numbers have had their colours since the maps got theirs.
    let lines = letters::lines(&station.routes);
    let discs = if era.black_signs() { lines.len() } else { 0 };
    let name = letters::shown(station.sign(era.year), 40);
    let taken = 0.28 * discs as f32;
    let height = letters::fit(&name, 0.15, 2.0 * half.x - 0.14 - taken);
    let front = Board {
        centre,
        along: across,
        out: across.cross(Vec3::Y),
    };
    for board in [front, front.back(0.0)] {
        for (i, route) in lines.iter().take(discs).enumerate() {
            let at = Vec2::new(0.17 + 0.28 * i as f32 - half.x, 0.0);
            board.disc(iron, at, 0.115, route, letters::route(route).map(rgb));
        }
        let at = Vec2::new(taken / 2.0, 0.0);
        board.write(iron, &name, at, height, 0.03, rgb(0xf6f6f0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::transport::subway::stations;

    fn styles(stop: &str, year: i32) -> [Style; 4] {
        let station = stations().iter().find(|s| s.stop == stop).expect(stop);
        [0, 1, 2, 3].map(|i| style(station, CalendarYear(year), i))
    }

    #[test]
    fn guimards_entrances_came_first_and_the_monuments_stayed() {
        use Style::{Guimard, Mast, Stone};
        // Porte Dauphine, listed.
        assert_eq!(styles("PA2-01", 1900), [Guimard; 4]);
        assert_eq!(styles("PA2-01", 2026), [Guimard, Guimard, Stone, Stone]);
        // Marcadet on the second company's line had none; Abbesses was given one.
        assert_eq!(styles("PA12-09", 1950), [Stone; 4]);
        assert_eq!(styles("PA12-09", 1991)[..2], [Guimard, Stone]);
        assert_eq!(styles("PA14-09", 2026), [Mast; 4]);
    }

    #[test]
    fn the_roofed_ones_are_where_they_should_be() {
        let named = |year| -> Vec<&str> {
            let all = stations().iter();
            let roofed = all.filter(|s| has_kiosk(s, CalendarYear(year)));
            roofed.map(|s| s.name.as_str()).collect()
        };
        assert_eq!(named(1950), ["Porte Dauphine"]);
        assert_eq!(named(2026).len(), 3);
        assert!(named(2026).contains(&"Abbesses") && named(2026).contains(&"Châtelet"));
    }
}
