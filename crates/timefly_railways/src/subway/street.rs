//! What marks a station on the sidewalk: the granite curb and iron railing round each stair, a
//! globe lamp on a post at either side of the top step, and the station's sign.
//!
//! The globes were milk glass until the early 1980s. Since then a green globe says that the way
//! down is always open, and a red one that it is not, or that it is a way out only; many are only
//! half coloured.
//!
//! Beijing's and Shanghai's stairs go down under flat roofs with the station's name along the front
//! ([`shelter`]), of concrete at first and of glass and metal in this century. Paris's are in
//! [`paris`].

use bevy_math::{Vec2, Vec3, Vec3Swizzles};
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::{City, Design, STAIR_HALF_M, STAIR_WALL_M, Station};

use super::letters::{self, Board};
use super::paint::{ALL, Colour, Paint, STANDING, dim, rgb};
use super::{Era, Plan, RAILING_M, Run, city_hall, paris, seoul};

/// How high (m) a stair's top step lies over the drawn ground: level with the paving.
pub(super) const SIDEWALK_M: f32 = 0.24;
const CURB_M: f32 = 0.14;
const CURB_WIDE_M: f32 = 0.3;
const RAIL_M: f32 = 1.02;
const LAMP_M: f32 = 2.55;
const GLOBE_M: f32 = 0.24;
/// How high (m) over the top step the lamps reach.
pub(super) const LAMPS_M: f32 = LAMP_M + GLOBE_M;
const BALUSTER_EVERY_M: f32 = 0.16;
/// A shelter's roof over a stair in Beijing, Shanghai or Seoul: its height over the top step and its
/// thickness, half its width, and how far it reaches out before that step and past the opening (m).
pub(super) const ROOF_M: f32 = 2.75;
pub(super) const ROOF_THICK_M: f32 = 0.42;
pub(super) const ROOF_HALF_M: f32 = STAIR_HALF_M as f32 + 0.45;
pub(super) const ROOF_REACH_M: [f32; 2] = [0.9, 0.35];

/// The entrances of a station: what daylight falls on, and the lamps' globes.
pub struct Street {
    pub iron: Mesh,
    pub globes: Mesh,
}

/// What is left of a colour on a shelter's side turned away from the sun.
const SHADE: f32 = 0.5;

/// The entrances of `plan`, in the metres of its origin, with the sun toward `sun`.
pub fn street(plan: &Plan, station: &Station, era: Era, sun: Vec3) -> Street {
    let mut iron = Paint::default();
    let mut globes = Paint::default();
    if station.design == Design::CityHall {
        city_hall::park(plan, &mut iron, &mut globes);
        return Street {
            iron: iron.mesh(),
            globes: globes.mesh(),
        };
    }
    for (i, run) in plan.runs.iter().enumerate() {
        let Some(exit) = run.street else {
            continue;
        };
        match plan.city {
            City::Beijing | City::Shanghai => {
                let style = Shelter::of(plan.city, era);
                shelter((&mut iron, &mut globes), run, station, era, &style);
            }
            City::Seoul => seoul::entrance((&mut iron, &mut globes), run, station, era),
            City::Paris => paris::entrance((&mut iron, &mut globes), run, station, era, i),
            City::NewYork => {
                railing(&mut iron, run);
                lamps(&mut iron, &mut globes, run, era, exit, i);
                sign(&mut iron, run, station, era, exit);
            }
        }
    }
    if plan.city != City::NewYork {
        iron.part_from_sun(sun, SHADE, &mut globes);
    }
    Street {
        iron: iron.mesh(),
        globes: globes.mesh(),
    }
}

/// What of a shelter over `run` the fly bumps into, over the stair's own walls: the roof and its
/// posts, each from one end to the other, with its thickness and how high it reaches.
pub(super) fn shelter_boxes(run: &Run) -> impl Iterator<Item = (Vec2, Vec2, f32, [f32; 2])> {
    let wall = STAIR_WALL_M as f32;
    let half = run.half + wall / 2.0;
    let at = |u: f32, v: f32| run.at(u, v, 0.0).xz();
    let [before, past] = ROOF_REACH_M;
    let (top, low) = (run.top.y, run.top.y + ROOF_M);
    let (from, to) = (at(-before, 0.0), at(run.open + past, 0.0));
    let roof = (from, to, 2.0 * ROOF_HALF_M, [low, low + ROOF_THICK_M]);
    let posts = [0.06, run.open + wall]
        .map(|u| [half, -half].map(|v| (at(u - 0.06, v), at(u + 0.06, v), 0.12, [top, low])));
    std::iter::once(roof).chain(posts.into_iter().flatten())
}

/// How a city's shelters look.
pub(super) struct Shelter {
    /// Panes in a slender frame, not walls of concrete.
    pub modern: bool,
    /// The frame's colour, the walls' and the roof's.
    pub parts: [Colour; 3],
    /// The board with the station's name and its letters.
    pub board: [Colour; 2],
    /// What the sides say, and its colour.
    pub word: &'static str,
    pub word_ink: Colour,
    /// A round badge before the name, its letter and its colours; else the line's number.
    pub badge: Option<(&'static str, [Colour; 2])>,
}

impl Shelter {
    /// Beijing's and Shanghai's.
    fn of(city: City, era: Era) -> Self {
        let [blue, white, red] = [0x1d3f7c, 0xf6f6f2, 0xc8202c].map(rgb);
        if city == City::Shanghai {
            return Self {
                modern: true,
                parts: [0x9aa0a4, 0xb4c8cc, 0xe4e6e6].map(rgb),
                board: [white, rgb(0x1c1e20)],
                word: "上海地铁",
                word_ink: red,
                badge: Some(("M", [red, white])),
            };
        }
        let old = Self {
            modern: false,
            parts: [0xb9b2a0, 0xcfc8b6, 0xddd8c8].map(rgb),
            board: [rgb(0xddd8c8), rgb(0xa8281f)],
            word: "地铁",
            word_ink: rgb(0xa8281f),
            badge: None,
        };
        if era.year < CalendarYear(2000) {
            return old;
        }
        Self {
            modern: true,
            parts: [0x8f9599, 0xa9c0c8, 0xd4d7d8].map(rgb),
            board: [blue, white],
            word_ink: blue,
            ..old
        }
    }
}

/// A stair's walls, posts and roof, with the station's name over the way in.
pub(super) fn shelter(
    (iron, globes): (&mut Paint, &mut Paint),
    run: &Run,
    station: &Station,
    era: Era,
    style: &Shelter,
) {
    let modern = style.modern;
    let [frame, wall, roof] = style.parts;
    let line = letters::route(&station.routes[0]).map(rgb);
    let y = run.top.y;
    let along = up(run.along);
    let side = STAIR_HALF_M as f32 + 0.17;
    let far = run.open + 0.17;
    threshold(iron, run);
    // Parapets: solid ones of concrete, or panes in a frame.
    for (a, b) in [
        ((0.0, side), (far, side)),
        ((far, side), (far, -side)),
        ((far, -side), (0.0, -side)),
    ] {
        let (a, b) = (run.at(a.0, a.1, y), run.at(b.0, b.1, y));
        let dir = (b - a).normalize();
        let half = a.distance(b) / 2.0;
        let mut course = |low: f32, high: f32, thick: f32, colour| {
            let middle = (a + b) / 2.0 + Vec3::Y * ((low + high) / 2.0);
            let half = Vec3::new(half + thick, (high - low) / 2.0, thick);
            iron.block(middle, dir, half, colour, ALL);
        };
        // The foot reaches down past the paving's edge, whatever the ground does.
        course(-0.35, 0.22, 0.15, frame);
        course(
            0.22,
            RAILING_M - 0.06,
            if modern { 0.02 } else { 0.1 },
            wall,
        );
        course(RAILING_M - 0.06, RAILING_M, 0.06, frame);
    }
    let edge = side - 0.02;
    for (u, v) in [(0.06, edge), (0.06, -edge), (far, edge), (far, -edge)] {
        let thick = if modern { 0.06 } else { 0.11 };
        iron.block(
            run.at(u, v, y + ROOF_M / 2.0),
            along,
            Vec3::new(thick, ROOF_M / 2.0, thick),
            frame,
            STANDING,
        );
    }
    let [before, past] = ROOF_REACH_M;
    let (from, to) = (-before, run.open + past);
    let middle = run.at((from + to) / 2.0, 0.0, y + ROOF_M + ROOF_THICK_M / 2.0);
    let long = (to - from) / 2.0;
    let half = Vec3::new(long, ROOF_THICK_M / 2.0, ROOF_HALF_M);
    iron.block(middle, along, half, roof, ALL);
    globes.block(
        middle - Vec3::Y * (ROOF_THICK_M / 2.0 + 0.02),
        along,
        Vec3::new(long * 0.7, 0.02, 0.1),
        dim(rgb(0xf6f8f8), 1.15),
        ALL,
    );
    // The name along the front, the line's colour under it, and the word for the subway at the
    // sides.
    let front = Board {
        centre: middle - along * long,
        along: up(run.along.perp()),
        out: -along,
    };
    let [ground, ink] = style.board;
    let wide = ROOF_HALF_M;
    let tall = ROOF_THICK_M / 2.0;
    front.panel(iron, Vec2::ZERO, Vec2::new(wide, tall), 0.006, ground);
    front.panel(
        iron,
        Vec2::Y * (0.035 - tall),
        Vec2::new(wide, 0.035),
        0.01,
        line[0],
    );
    let name = letters::shown(station.sign(era.year), 12);
    let fit = |text: &str, most: f32| most.min(most * wide * 1.3 / letters::width(text, most));
    let under = letters::shown(&station.name, 24);
    let ahead = Board {
        centre: front.centre + front.out * 0.01,
        ..front
    };
    let (badge, colours) = style.badge.unwrap_or((&station.routes[0], line));
    ahead.disc(iron, Vec2::new(0.24 - wide, 0.02), 0.13, badge, colours);
    ahead.write(
        iron,
        &name,
        Vec2::new(0.14, 0.075),
        fit(&name, 0.15),
        0.004,
        ink,
    );
    ahead.write(
        iron,
        &under,
        Vec2::new(0.14, -0.085),
        fit(&under, 0.07),
        0.004,
        ink,
    );
    for s in [1.0, -1.0] {
        let out = up(run.along.perp()) * s;
        let board = Board {
            centre: middle + out * wide,
            along: Vec3::Y.cross(out),
            out,
        };
        board.panel(
            iron,
            Vec2::Y * (0.035 - tall),
            Vec2::new(long, 0.035),
            0.01,
            line[0],
        );
        board.write(iron, style.word, Vec2::ZERO, 0.17, 0.01, style.word_ink);
    }
}

fn railing(iron: &mut Paint, run: &Run) {
    let y = run.top.y;
    let green = rgb(0x1f4a38);
    let stone = rgb(0x9d9a92);
    // Just behind the stair's tiles, which would flicker in one plane with it.
    let mid = STAIR_HALF_M as f32 + CURB_WIDE_M / 2.0 + 0.012;
    let far = run.open + CURB_WIDE_M / 2.0 + 0.012;
    threshold(iron, run);
    let sides = [
        ((0.0, mid), (far, mid)),
        ((far, mid), (far, -mid)),
        ((far, -mid), (0.0, -mid)),
    ];
    for (a, b) in sides {
        let (a, b) = (run.at(a.0, a.1, y), run.at(b.0, b.1, y));
        let dir = (b - a).normalize();
        let half = a.distance(b) / 2.0;
        // The curb reaches down past the paving's edge, whatever the ground does.
        let deep = 0.45;
        iron.block(
            (a + b) / 2.0 + Vec3::Y * ((CURB_M - deep) / 2.0),
            dir,
            Vec3::new(
                half + CURB_WIDE_M / 2.0,
                (CURB_M + deep) / 2.0,
                CURB_WIDE_M / 2.0,
            ),
            stone,
            STANDING,
        );
        let foot = a + Vec3::Y * CURB_M;
        for (h, thick) in [(0.1, 0.016), (RAIL_M - 0.2, 0.014), (RAIL_M, 0.03)] {
            iron.block(
                (a + b) / 2.0 + Vec3::Y * (CURB_M + h),
                dir,
                Vec3::new(half, thick, 0.022),
                green,
                ALL,
            );
        }
        let n = (2.0 * half / BALUSTER_EVERY_M).round() as usize;
        for i in 1..n {
            let p = foot + dir * (2.0 * half * i as f32 / n as f32);
            iron.block(
                p + Vec3::Y * ((RAIL_M - 0.1) / 2.0 + 0.05),
                dir,
                Vec3::new(0.011, (RAIL_M - 0.1) / 2.0, 0.011),
                green,
                STANDING,
            );
        }
        // A newel at each corner, with a ball on it.
        let post = b + Vec3::Y * CURB_M;
        iron.block(
            post + Vec3::Y * 0.56,
            dir,
            Vec3::new(0.05, 0.56, 0.05),
            green,
            STANDING,
        );
        iron.ball(post + Vec3::Y * 1.19, 0.075, green, green);
    }
}

/// What is behind the top step where the street stops short of it or lies lower.
pub(super) fn threshold(iron: &mut Paint, run: &Run) {
    let (deep, back) = (0.5, 0.45);
    iron.block(
        run.at(-back / 2.0, 0.0, run.top.y + 0.012 - deep / 2.0),
        up(run.along.perp()),
        Vec3::new(STAIR_HALF_M as f32, deep / 2.0, back / 2.0),
        rgb(0x9d9a92),
        STANDING,
    );
}

fn lamps(iron: &mut Paint, globes: &mut Paint, run: &Run, era: Era, exit: bool, index: usize) {
    let green = rgb(0x1f4a38);
    let milk = rgb(0xf6f1df);
    // An entrance on the far side of the street from the booth keeps shorter hours.
    let always = !exit && index % 3 != 2;
    let [top, bottom] = if !era.coloured_globes() {
        [milk; 2]
    } else {
        let colour = if always { rgb(0x1fae5a) } else { rgb(0xd8322a) };
        // From the 1990s the lower half was left white to give more light.
        if era.year >= CalendarYear(1995) && index.is_multiple_of(2) {
            [colour, milk]
        } else {
            [colour; 2]
        }
    };
    for v in [1.0, -1.0] {
        let p = run.at(
            0.0,
            v * (STAIR_HALF_M as f32 + CURB_WIDE_M / 2.0),
            run.top.y,
        );
        let at = |y: f32| p + Vec3::Y * y;
        iron.block(
            at(0.2),
            up(run.along),
            Vec3::new(0.16, 0.34, 0.16),
            rgb(0x9d9a92),
            STANDING,
        );
        iron.bar(at(0.5), at(0.78), [0.13, 0.085], 10, green);
        iron.bar(at(0.78), at(LAMP_M - 0.42), [0.06, 0.045], 10, green);
        iron.bar(at(1.42), at(1.5), [0.085, 0.085], 10, green);
        // The cup that holds the globe.
        iron.bar(
            at(LAMP_M - 0.42),
            at(LAMP_M - 0.24),
            [0.05, 0.14],
            10,
            green,
        );
        iron.bar(
            at(LAMP_M - 0.24),
            at(LAMP_M - 0.19),
            [0.15, 0.15],
            10,
            green,
        );
        let glow = 1.15;
        globes.ball(at(LAMP_M), GLOBE_M, dim(top, glow), dim(bottom, glow));
    }
}

fn up(p: Vec2) -> Vec3 {
    Vec3::new(p.x, 0.0, p.y)
}

/// The station's name on the railing over the stair's far end, facing both ways, and its trains.
fn sign(iron: &mut Paint, run: &Run, station: &Station, era: Era, exit: bool) {
    let name = letters::shown(&station.name, 20);
    let black = era.black_signs();
    let (ground, ink) = if black {
        (rgb(0x0f0f0f), rgb(0xf7f7f3))
    } else {
        (rgb(0x16325c), rgb(0xf4f1e6))
    };
    let half = Vec2::new(STAIR_HALF_M as f32 + 0.12, 0.29);
    let across = up(run.along.perp());
    let centre = run.at(run.open + 0.15, 0.0, run.top.y + CURB_M + RAIL_M + 0.36);
    iron.block(
        centre,
        across,
        Vec3::new(half.x, half.y, 0.035),
        ground,
        ALL,
    );
    for e in [-0.85, 0.85] {
        let p = centre + across * (e * half.x);
        iron.bar(
            p - Vec3::Y * 0.4,
            p - Vec3::Y * 0.28,
            [0.02; 2],
            6,
            rgb(0x1f4a38),
        );
    }
    let front = Board {
        centre,
        along: across,
        out: across.cross(Vec3::Y),
    };
    let boards = [
        Board {
            centre: centre + front.out * 0.038,
            ..front
        },
        front.back(0.038),
    ];
    let first = if black {
        name.clone()
    } else {
        "SUBWAY".to_owned()
    };
    let fit =
        |text: &str, most: f32| most.min(most * 2.0 * half.x * 0.92 / letters::width(text, most));
    for board in boards {
        board.write(
            iron,
            &first,
            Vec2::new(0.0, 0.13),
            fit(&first, 0.17),
            0.004,
            ink,
        );
        if black {
            let routes: Vec<_> = station.routes.iter().take(7).collect();
            let gap = 0.27;
            let left = -(routes.len() as f32 - 1.0) / 2.0 * gap;
            if exit {
                board.write(iron, "EXIT ONLY", Vec2::new(0.0, -0.13), 0.13, 0.004, ink);
            } else {
                for (i, r) in routes.iter().enumerate() {
                    let ink = letters::route(r).map(rgb);
                    let at = Vec2::new(left + i as f32 * gap, -0.12);
                    board.disc(iron, at, 0.115, r, ink);
                }
            }
        } else {
            board.write(
                iron,
                &name,
                Vec2::new(0.0, -0.13),
                fit(&name, 0.13),
                0.004,
                ink,
            );
        }
    }
}
