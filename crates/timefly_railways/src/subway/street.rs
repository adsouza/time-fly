//! What marks a station on the sidewalk: the granite curb and iron railing round each stair, a
//! globe lamp on a post at either side of the top step, and the station's sign.
//!
//! The globes were milk glass until the early 1980s. Since then a green globe says that the way
//! down is always open, and a red one that it is not, or that it is a way out only; many are only
//! half coloured.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::transport::subway::{Design, STAIR_HALF_M, Station};

use super::letters::{self, Board};
use super::paint::{ALL, Paint, STANDING, dim, rgb};
use super::{Era, Plan, Run, city_hall};

/// How high (m) a stair's top step lies over the drawn ground: level with the paving.
pub(super) const SIDEWALK_M: f32 = 0.24;
const CURB_M: f32 = 0.14;
const CURB_WIDE_M: f32 = 0.3;
const RAIL_M: f32 = 1.02;
const LAMP_M: f32 = 2.55;
const GLOBE_M: f32 = 0.24;
const BALUSTER_EVERY_M: f32 = 0.16;

/// The entrances of a station: what daylight falls on, and the lamps' globes.
pub struct Street {
    pub iron: Mesh,
    pub globes: Mesh,
}

/// The entrances of `plan`, in the metres of its origin.
pub fn street(plan: &Plan, station: &Station, era: Era) -> Street {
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
        railing(&mut iron, run);
        lamps(&mut iron, &mut globes, run, era, exit, i);
        sign(&mut iron, run, station, era, exit);
    }
    Street {
        iron: iron.mesh(),
        globes: globes.mesh(),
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
        if era.year >= 1995 && index.is_multiple_of(2) {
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
