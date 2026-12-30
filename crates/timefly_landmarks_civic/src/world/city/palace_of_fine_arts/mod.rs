//! San Francisco's Palace of Fine Arts, from the Panama-Pacific fair of 1915: Bernard Maybeck's
//! Roman ruin beside a lagoon.
//!
//! `+x` looks east over the water and `+z` south. The plan and the heights are measured: the
//! outlines are OpenStreetMap's, and the columns, boxes and domes stand where the laser survey of
//! 2023 found them. The fly's ways are under the dome, through any of its eight arches, and down
//! the two curved colonnades. The exhibition hall behind them is solid.
//!
//! The ornament, the inside of the dome and everything about the first, plaster palace that
//! differs from today's are estimates.
mod ceiling;
mod colonnades;
mod hall;
mod order;
mod rotunda;
#[cfg(test)]
mod tests;

use super::galleries::*;
use super::*;

/// The paving, over the lawn; the survey's heights are over it.
const FLOOR: f32 = 0.6;

const PAVING: Colour = [158, 148, 130];
const LEAVES: Colour = [70, 98, 54];

/// How much of the palace stands, and in what state.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// Plaster on a frame of wood, for the fair.
    Fair,
    /// The same after thirty years of rain.
    Ruin,
    /// Cast again in concrete, without the ends of the colonnades.
    Rebuilt,
    /// With them, and still the tan dome.
    Whole,
    /// The dome coated in white.
    Now,
}

/// What the parts of the palace are coloured in one age.
#[derive(Copy, Clone)]
struct Paint {
    age: Age,
    /// The rotunda's columns, the colonnades', the walls, their mouldings, and what is sunk
    /// behind the reliefs.
    shaft: Colour,
    pillar: Colour,
    wall: Colour,
    trim: Colour,
    panel: Colour,
    dome: Colour,
    figure: Colour,
}

impl Paint {
    fn of(s: &Site) -> Self {
        let age = match s.phase {
            Some("fair") => Age::Fair,
            Some("ruin") => Age::Ruin,
            Some("rebuilt") => Age::Rebuilt,
            Some("whole") => Age::Whole,
            _ => Age::Now,
        };
        let (dome, fresh) = match age {
            Age::Ruin => ([150, 116, 88], false),
            Age::Now => ([206, 198, 182], true),
            _ => ([184, 122, 80], true),
        };
        if fresh {
            Self {
                age,
                shaft: [182, 118, 92],
                pillar: [190, 158, 122],
                wall: [192, 166, 134],
                trim: [206, 184, 152],
                panel: [172, 126, 98],
                dome,
                figure: [200, 176, 142],
            }
        } else {
            Self {
                age,
                shaft: [150, 114, 94],
                pillar: [146, 124, 98],
                wall: [142, 124, 100],
                trim: [156, 140, 116],
                panel: [112, 90, 72],
                dome,
                figure: [150, 134, 110],
            }
        }
    }

    /// Whether the `k`-th of the ornaments has fallen.
    fn lost(&self, k: usize) -> bool {
        self.age == Age::Ruin && (k * 7 + 3) % 5 < 2
    }
}

/// One of the four models the palace is in; the lagoon is a park's.
pub(super) fn build(s: &mut Site, name: &str) {
    let paint = Paint::of(s);
    match name {
        "palace-north-colonnade" => colonnades::draw(s, &paint, true),
        "palace-south-colonnade" => colonnades::draw(s, &paint, false),
        "palace-exhibition-hall" => hall::draw(s, &paint),
        _ => rotunda::draw(s, &paint),
    }
}

/// A height of the survey's, over the lawn.
fn up(y: f32) -> f32 {
    FLOOR + y
}

/// The outline `ring` pushed outward by `d` (inward where negative), its corners mitred.
fn grown(ring: &[Vec2], d: f32) -> Vec<Vec2> {
    let n = ring.len();
    let twice: f32 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
    let out = |a: Vec2, b: Vec2| -(b - a).normalize_or_zero().perp() * twice.signum();
    (0..n)
        .map(|i| {
            let (a, p, b) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (u, w) = (out(a, p), out(p, b));
            p + (u + w) * (d / (1. + u.dot(w)).max(0.3))
        })
        .collect()
}

/// The corners of the rectangle `[x0, x1, z0, z1]`.
fn corners([x0, x1, z0, z1]: [f32; 4]) -> [Vec2; 4] {
    [v2(x0, z0), v2(x1, z0), v2(x1, z1), v2(x0, z1)]
}

/// Courses of stone round `ring`, each as far out from it as `d` and from `lo` to `hi`. They
/// never collide.
fn courses(s: &mut Site, c: Colour, ring: &[Vec2], bands: &[[f32; 3]]) {
    let b = s.m.part(c);
    for &[d, lo, hi] in bands {
        crate::parts::prism(b, &grown(ring, d), lo, hi, true);
    }
}

/// The outline of a band `half` metres to each side of the line `way`.
fn band(way: &[Vec2], half: f32) -> Vec<Vec2> {
    let side = |sign: f32| {
        (0..way.len()).map(move |i| {
            let before = way[i] - way[i.saturating_sub(1)];
            let after = way[(i + 1).min(way.len() - 1)] - way[i];
            let (u, w) = (
                before.normalize_or(after.normalize_or_zero()).perp(),
                after.normalize_or(before.normalize_or_zero()).perp(),
            );
            way[i] + (u + w) * (sign * half / (1. + u.dot(w)))
        })
    };
    side(1.).chain(side(-1.).rev()).collect()
}

/// What the fly meets of a straight beam from `a` to `b`, `wide` across.
fn beam_box(s: &mut Site, [a, b]: [Vec2; 2], wide: f32, [lo, hi]: [f32; 2]) {
    s.m.colliders.push(crate::models::Collider {
        yaw: -(b - a).to_angle(),
        centre: point((a + b) / 2., (lo + hi) / 2.),
        half: v(a.distance(b) / 2., (hi - lo) / 2., wide / 2.),
        shell: None,
    });
}
