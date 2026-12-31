//! What a raised station is put together from: pieces that are drawn and that the fly meets.

use bevy_math::{DVec3, Vec2, Vec3};
use timefly_core::deep_time::CalendarYear;
use timefly_core::flight::obstacles::{Obstacle, SlabBottom};

use super::super::Era;
use super::super::paint::{ALL, Colour, Faces, Paint, dim, rgb};
use super::super::posters;
use super::{Axis, Flight, Well, up};

/// How a station of its year is painted.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub iron: Colour,
    /// The walls of the station house and the screens, and the band under their windows.
    pub wall: Colour,
    pub band: Colour,
    pub pane: Colour,
    pub roof: Colour,
    pub boards: Colour,
    /// The line along a platform's edge, and its width (m).
    pub edge: (Colour, f32),
    pub sign: [Colour; 2],
}

impl Look {
    pub fn of(era: Era) -> Self {
        let year = era.year;
        let [iron, wall, band] = if year < CalendarYear(1950) {
            [0x37_44_35, 0x8c_86_6c, 0x3f_4d_3c]
        } else if year < CalendarYear(1988) {
            [0x3f_5a_4a, 0xb9_b4_96, 0x4d_6b_57]
        } else {
            [0x4a_5a_52, 0xc9_c4_b2, 0x5d_70_66]
        };
        Self {
            iron: rgb(iron),
            wall: rgb(wall),
            band: rgb(band),
            pane: rgb(0x6d_7a_7c),
            roof: rgb(if year < CalendarYear(1988) {
                0x5b_4a_40
            } else {
                0x7b_7d_78
            }),
            // Planks, until the platforms were laid in concrete.
            boards: rgb(if year < CalendarYear(1965) {
                0x7d_6a_52
            } else {
                0x9b_99_91
            }),
            edge: match year {
                y if y < CalendarYear(1992) => (rgb(0xc9_b1_4a), 0.12),
                // The strip of bumps that a cane can feel.
                _ => (rgb(0xe9_b9_1f), 0.6),
            },
            sign: if era.black_signs() {
                [rgb(0x0f_0f_0f), rgb(0xf7_f7_f3)]
            } else {
                [rgb(0x16_32_5c), rgb(0xf4_f1_e6)]
            },
        }
    }
}

pub(super) struct Works {
    pub body: Paint,
    pub glow: Paint,
    pub ads: Paint,
    /// How many of those hang so far.
    pub hung: usize,
    pub solid: Vec<Obstacle>,
    pub look: Look,
    /// Whether it is seen from near by, and has its small parts.
    pub near: bool,
    pub origin: DVec3,
}

/// The side of a flat piece's rim that is drawn: all of them but where the next one joins on.
const THIN_M: f32 = 0.02;

impl Works {
    /// A box that is only drawn.
    pub fn block(&mut self, centre: Vec3, along: Vec3, half: Vec3, colour: Colour, faces: Faces) {
        self.body.block(centre, along, half, colour, faces);
    }

    /// A small part, drawn from near by.
    pub fn detail(&mut self, centre: Vec3, along: Vec3, half: Vec3, colour: Colour) {
        if self.near {
            self.body.block(centre, along, half, colour, ALL);
        }
    }

    /// What stops the fly along the line from `a` to `b`, `thick` metres through.
    pub fn stop(&mut self, [a, b]: [Vec2; 2], thick: f32, [low, high]: [f32; 2]) {
        let along = b - a;
        if along.length() < THIN_M || high - low < THIN_M {
            return;
        }
        self.solid.push(Obstacle::OrientedBox {
            centre_m: self.origin + up((a + b) / 2.0, (low + high) / 2.0).as_dvec3(),
            half_m: Vec3::new(along.length() / 2.0, (high - low) / 2.0, thick / 2.0),
            // The box's own x axis, (cos, −sin) in plan, along the wall.
            yaw: (-along.y).atan2(along.x),
        });
    }

    /// An upright wall from `a` to `b`.
    pub fn wall(&mut self, ends: [Vec2; 2], thick: f32, heights: [f32; 2], colour: Colour) {
        let ([a, b], [low, high]) = (ends, heights);
        let along = b - a;
        if along.length() < THIN_M || high - low < THIN_M {
            return;
        }
        let half = Vec3::new(along.length() / 2.0, (high - low) / 2.0, thick / 2.0);
        let centre = up((a + b) / 2.0, (low + high) / 2.0);
        self.block(centre, up(along, 0.0), half, colour, ALL);
        self.stop(ends, thick, heights);
    }

    /// A post from `foot` to the height `top`.
    pub fn post(&mut self, foot: Vec3, top: f32, half: f32, along: Vec2, colour: Colour) {
        let high = top - foot.y;
        let centre = foot + Vec3::Y * (high / 2.0);
        let size = Vec3::new(half, high / 2.0, half);
        self.block(centre, up(along, 0.0), size, colour, ALL);
        let (at, side) = (
            Vec2::new(foot.x, foot.z),
            along.normalize_or(Vec2::X) * half,
        );
        self.stop([at - side, at + side], half * 2.0, [foot.y, top]);
    }

    /// A flat or sloping piece, `thick` metres through, its four top corners in order round it.
    /// `rim` says which of the sides from each corner to the next are seen.
    pub fn plate(&mut self, top: [Vec3; 4], thick: f32, colours: [Colour; 2], rim: [bool; 4]) {
        let down = Vec3::Y * thick;
        self.body.quad(top, colours[0], Vec3::Y);
        self.body.quad(top.map(|p| p - down), colours[1], -Vec3::Y);
        let middle = top.iter().sum::<Vec3>() / 4.0;
        for i in (0..4).filter(|&i| rim[i]) {
            let (a, b) = (top[i], top[(i + 1) % 4]);
            let mut out = (a + b) / 2.0 - middle;
            out.y = 0.0;
            if a.distance(b) > THIN_M {
                let shade = dim(colours[1], 0.9);
                self.body.quad([a, b, b - down, a - down], shade, out);
            }
        }
        self.stop_plate(top, thick);
    }

    pub fn stop_plate(&mut self, top: [Vec3; 4], thick: f32) {
        let [a, b, c, d] = top.map(|p| (self.origin + p.as_dvec3()).as_vec3());
        for [a, b, c] in [[a, b, c], [a, c, d]] {
            let facing = (b - a).cross(c - a);
            if facing.length() < 1e-3 {
                continue;
            }
            self.solid.push(Obstacle::Slab {
                top: if facing.y >= 0.0 {
                    [a, b, c]
                } else {
                    [a, c, b]
                },
                bottom: SlabBottom::Depth(thick),
            });
        }
    }

    /// A railing from `a` to `b`, its feet there.
    pub fn railing(&mut self, a: Vec3, b: Vec3, high: f32) {
        let iron = self.look.iron;
        let along = b - a;
        let long = along.length();
        if long < 0.1 {
            return;
        }
        let (mid, half) = ((a + b) / 2.0, long / 2.0);
        let mut heights = vec![(high, 0.035)];
        if self.near {
            heights.extend([(high * 0.66, 0.018), (high * 0.36, 0.018), (0.08, 0.018)]);
        }
        for (y, thick) in heights {
            let size = Vec3::new(half, thick, 0.025);
            self.block(mid + Vec3::Y * y, along, size, iron, ALL);
        }
        let n = (long / 1.6).ceil() as usize;
        for i in 0..=n {
            let foot = a.lerp(b, i as f32 / n as f32) + Vec3::Y * (high / 2.0);
            let flat = Vec3::new(along.x, 0.0, along.z).normalize_or(Vec3::X);
            self.detail(foot, flat, Vec3::new(0.03, high / 2.0, 0.03), iron);
        }
        self.stop_sloping(a, b, 0.08, high);
    }

    /// What stops the fly over the sloping line from `a` to `b`, up to `high` over it.
    fn stop_sloping(&mut self, a: Vec3, b: Vec3, thick: f32, high: f32) {
        let climbs = (b.y - a.y).abs();
        let n = (climbs / 0.5).ceil().max(1.0) as usize;
        for i in 0..n {
            let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / n as f32));
            let plan = [p, q].map(|p| Vec2::new(p.x, p.z));
            self.stop(plan, thick, [p.y.min(q.y), p.y.max(q.y) + high]);
        }
    }

    /// A flight's steps and stringers.
    pub fn steps(&mut self, flight: &Flight, tread: Colour) {
        let iron = self.look.iron;
        let Flight {
            run, half, rise, ..
        } = *flight;
        let corner = |u, v, y| flight.at(u, v, y);
        let slope = |y: f32| {
            let at = |u: f32, v: f32| corner(u, v, y);
            [at(0.0, -half), at(run, -half), at(run, half), at(0.0, half)]
        };
        if self.near {
            let n = (rise / 0.18).round().max(1.0) as usize;
            let way = up(flight.way, 0.0);
            for i in 0..n {
                let (u0, u1) = (i as f32 / n as f32 * run, (i + 1) as f32 / n as f32 * run);
                let (y0, y1) = (rise * i as f32 / n as f32, rise * (i + 1) as f32 / n as f32);
                let at = |u: f32, v: f32, y: f32| {
                    let p = corner(u, v, 0.0);
                    Vec3::new(p.x, flight.foot.y + y, p.z)
                };
                let nosing = [
                    at(u0, -half, y1),
                    at(u1, -half, y1),
                    at(u1, half, y1),
                    at(u0, half, y1),
                ];
                self.body.quad(nosing, tread, Vec3::Y);
                let riser = [
                    at(u0, -half, y0),
                    at(u0, half, y0),
                    at(u0, half, y1),
                    at(u0, -half, y1),
                ];
                self.body.quad(riser, dim(tread, 0.6), -way);
            }
        } else {
            self.body.quad(slope(0.05), tread, Vec3::Y);
        }
        self.body.quad(slope(-0.2), dim(iron, 0.6), -Vec3::Y);
        for v in [-half - 0.04, half + 0.04] {
            let (a, b) = (corner(0.0, v, -0.05), corner(run, v, -0.05));
            let size = Vec3::new(a.distance(b) / 2.0, 0.2, 0.04);
            self.block((a + b) / 2.0, b - a, size, iron, ALL);
        }
        self.stop_plate(slope(0.0), 0.25);
    }

    /// A lamp under a ceiling at `at`.
    pub fn lamp(&mut self, at: Vec3, along: Vec2) {
        let size = Vec3::new(0.45, 0.04, 0.09);
        self.glow
            .block(at, up(along, 0.0), size, rgb(0xff_f3_d6), ALL);
    }

    /// A poster on a board, drawn from near by.
    pub fn poster(&mut self, board: &super::super::letters::Board) {
        if self.near {
            let paints = (&mut self.body, &mut self.ads);
            posters::poster(paints, board, self.look.band, self.hung, 1.0);
            self.hung += 1;
        }
    }

    /// Words on a board that faces `out`, drawn from near by.
    pub fn board(&mut self, board: super::super::letters::Board, half: Vec2, text: &str) {
        let [ground, ink] = self.look.sign;
        self.body.block(
            board.centre - board.out * 0.02,
            board.along,
            Vec3::new(half.x, half.y, 0.02),
            ground,
            ALL,
        );
        if self.near {
            let high = (half.y * 1.1).min(half.x * 1.86 / super::super::letters::width(text, 1.0));
            board.write(&mut self.body, text, Vec2::ZERO, high, 0.006, ink);
        }
    }
}

/// The floor along `axis` between `from` and `to` along it and `low` and `high` across it, with
/// the `wells` left out: each piece's bounds, along and across.
pub(super) fn strips(
    axis: &Axis,
    [from, to]: [f32; 2],
    [low, high]: [f32; 2],
    wells: &[Well],
    most: f32,
) -> Vec<[f32; 4]> {
    let mut cuts = vec![from, to];
    let ends = wells.iter().flat_map(|w| [w.from, w.to]);
    cuts.extend(ends.filter(|e| (from + THIN_M..to - THIN_M).contains(e)));
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < THIN_M);
    let mut pieces = Vec::new();
    for &[a, b] in cuts.array_windows() {
        let middle = (a + b) / 2.0;
        let mut gaps: Vec<_> = wells
            .iter()
            .filter(|w| (w.from..w.to).contains(&middle))
            .map(|w| [w.low, w.high])
            .collect();
        gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let stops = axis.stops(a, b, most);
        let mut left = low;
        for [gap, on] in gaps.into_iter().chain([[high, high]]) {
            if gap - left > THIN_M {
                let across = stops.array_windows().map(|&[s, e]| [s, e, left, gap]);
                pieces.extend(across);
            }
            left = left.max(on);
        }
    }
    pieces
}

/// The four corners of a piece of a floor at the height `y`.
pub(super) fn corners(axis: &Axis, [from, to, low, high]: [f32; 4], y: f32) -> [Vec3; 4] {
    // The end of a leg takes that leg's side of a bend; the axis makes both sides meet.
    [(from, low), (to, low), (to, high), (from, high)].map(|(s, t)| up(axis.at(s, t), y))
}
