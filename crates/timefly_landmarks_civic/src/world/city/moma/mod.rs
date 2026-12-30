//! New York's Museum of Modern Art, on 53rd Street since 1939.
//!
//! `+x` looks along the street to Fifth Avenue and `+z` across it; the sculpture garden is behind,
//! toward 54th Street.
//!
//! Goodwin and Stone's building of 1939 put a flat front of white marble and milky glass among
//! brownstones. Philip Johnson laid out the garden in 1953 and built the wing of dark steel in
//! 1964. In 1984 Cesar Pelli added a hall of glass on the garden and a tower of flats on top.
//! Yoshio Taniguchi's galleries of 2004 stand round a hall over thirty metres high, and since 2019
//! more of them run on to the west, under and beside Jean Nouvel's tower.
//!
//! The outlines and the heights are the city's survey. The rooms' sizes, and which picture hangs
//! where, are estimates.
mod fronts;
mod garden;
mod goodwin;
mod hall;
mod helicopter;
mod objects;
mod rooms;
mod taniguchi;
#[cfg(test)]
mod tests;
mod towers;

use super::galleries::*;
use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::{Wall, bays};

const MARBLE: Colour = [206, 206, 200];
const LINING: Colour = [186, 185, 180];
const TERRAZZO: Colour = [112, 110, 106];
const OAK: Colour = [168, 134, 94];
const PAVING: Colour = [150, 148, 142];
const STEELWORK: Colour = [58, 62, 66];
const ALUMINIUM: Colour = [172, 176, 178];
const DAY: Colour = [218, 222, 218];
/// Curtain walls in [`Finish::Glass`].
const GREY_GLASS: Colour = [74, 84, 92];

/// The pavement, and the floors on it.
const STREET: f32 = 0.6;
const FLOOR: f32 = 0.65;
/// The museum's front on 53rd Street, and the wall of the garden on 54th.
const FRONT: f32 = 30.5;
const NORTH: f32 = -30.75;
/// The building of 1939, `[x0, x1, z0, z1]`, and the wing of 1964 beside it.
const GOODWIN: [f32; 4] = [31.6, 71.1, -4.4, FRONT];
const EAST_WING: [f32; 4] = [71.1, 85.5, -4.4, 30.3];
/// The foot of the tower of 1984.
const TOWER: [f32; 4] = [9., 31.6, -4.3, 30.];

/// What stands at the time.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// Goodwin and Stone's building alone.
    Goodwin,
    /// With Johnson's annex, his garden and his east wing.
    Johnson,
    /// With Pelli's garden hall, his west wing and the tower.
    Pelli,
    /// With Taniguchi's galleries, and those of 2019.
    Now,
}

pub(super) fn build(s: &mut Site, name: &str) {
    let age = match s.phase {
        Some("goodwin") => Age::Goodwin,
        Some("johnson") => Age::Johnson,
        Some("pelli") => Age::Pelli,
        _ => Age::Now,
    };
    match name {
        "moma-sculpture-garden" => garden::draw(s, age),
        "moma-towers" => towers::draw(s, age),
        _ => museum(s, age),
    }
}

fn museum(s: &mut Site, age: Age) {
    let west = match age {
        Age::Goodwin | Age::Johnson => 21.8,
        Age::Pelli => -20.4,
        Age::Now => -79.,
    };
    s.block(PAVING, rect([west, 85.5, NORTH - 0.6, 32.5]), -1., STREET);
    goodwin::draw(s, age);
    match age {
        Age::Goodwin => {}
        Age::Johnson => {
            fronts::annex(s);
            fronts::east_wing(s);
        }
        Age::Pelli => {
            hall::draw(s);
            fronts::west_wing(s);
            fronts::east_wing(s);
        }
        Age::Now => {
            taniguchi::draw(s);
            fronts::east_wing(s);
        }
    }
}

/// A glass wall of dark bars, `cells` across and up, on `x` when `on_x`, at `at` on the other axis.
/// The panes are left out, for the game's glass is opaque, but they stop the fly except at the
/// `doors`.
struct Screen {
    on_x: bool,
    along: [f32; 2],
    at: f32,
    y: [f32; 2],
    cells: [usize; 2],
    doors: &'static [[f32; 3]],
}

impl Screen {
    fn build(&self, s: &mut Site, c: Colour) {
        const BAR: f32 = 0.05;
        let [a0, a1] = self.along;
        let [y0, y1] = self.y;
        let flat = |a: f32, y: f32, d: f32| {
            if self.on_x {
                v(a, y, self.at + d)
            } else {
                v(self.at + d, y, a)
            }
        };
        let bar = |m: &mut Model, a: [f32; 2], y: [f32; 2]| {
            deco_box(m, c, flat(a[0], y[0], -BAR), flat(a[1], y[1], BAR));
        };
        let head = |a: f32| {
            let over = self.doors.iter().find(|d| a > d[0] && a < d[1]);
            over.map_or(y0, |d| d[2])
        };
        let [n, rows] = self.cells;
        for k in 0..=n {
            let a = a0 + BAR + (a1 - a0 - 2. * BAR) * k as f32 / n as f32;
            bar(&mut s.m, [a - BAR, a + BAR], [head(a), y1]);
        }
        for k in 0..=rows {
            let y = y0 + BAR + (y1 - y0 - 2. * BAR) * k as f32 / rows as f32;
            let mut from = a0;
            for &[d0, d1, _] in self.doors.iter().filter(|d| y < d[2]) {
                bar(&mut s.m, [from, d0], [y - BAR, y + BAR]);
                from = d1;
            }
            bar(&mut s.m, [from, a1], [y - BAR, y + BAR]);
        }
        let mut stop = |a: [f32; 2], y: [f32; 2]| {
            let (lo, hi) = (flat(a[0], y[0], -0.12), flat(a[1], y[1], 0.12));
            if a[1] - a[0] > 0.01 {
                s.m.collide((lo + hi) / 2., hi - lo);
            }
        };
        let mut from = a0;
        for &[d0, d1, top] in self.doors {
            stop([from, d0], self.y);
            stop([d0, d1], [top, y1]);
            from = d1;
        }
        stop([from, a1], self.y);
        for &[d0, d1, top] in self.doors {
            for a in [d0 - 0.07, d1 + 0.07] {
                bar(&mut s.m, [a - 0.07, a + 0.07], [y0, top + 0.14]);
            }
            bar(&mut s.m, [d0, d1], [top, top + 0.14]);
        }
    }
}

/// A floor slab over `rect` with a hole in it, both `[x0, x1, z0, z1]`: boards on top, a white
/// ceiling under it.
fn slab(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], hole: [f32; 4], [lo, hi]: [f32; 2]) {
    let [a0, a1, b0, b1] = hole;
    for [x0, x1, z0, z1] in [
        [x0, x1, z0, b0],
        [x0, x1, b1, z1],
        [x0, a0, b0, b1],
        [a1, x1, b0, b1],
    ] {
        if x1 - x0 > 0.01 && z1 - z0 > 0.01 {
            solid_box(&mut s.m, LINING, v(x0, lo, z0), v(x1, hi - 0.02, z1));
            deco_box(&mut s.m, OAK, v(x0, hi - 0.02, z0), v(x1, hi, z1));
        }
    }
}

/// A block of glass, `[x0, x1, z0, z1]`, with bars of `c` on its walls about `pitch` apart, across
/// and up.
fn glazed(s: &mut Site, tint: Colour, c: Colour, at: [f32; 4], y: [f32; 2], pitch: [f32; 2]) {
    let at = rect(at);
    s.with_finish(Finish::Glass, |s| s.block(tint, at, y[0], y[1]));
    s.roofing(at, y[1]);
    bars(s, c, &Wall::sides(at, s.lod), y, pitch);
}

/// The bars of a curtain wall on `sides`.
fn bars(s: &mut Site, c: Colour, sides: &[(Wall, f32)], [lo, hi]: [f32; 2], pitch: [f32; 2]) {
    if !s.near() {
        return;
    }
    let coarse = if s.full() { 1. } else { 2. };
    for &(side, len) in sides {
        let b = s.m.part(c);
        let n = (len / pitch[0] / coarse).round().max(1.) as usize;
        for k in 0..=n {
            let u = (len - 0.16) * (k as f32 / n as f32 - 0.5);
            side.rib(b, [u - 0.08, u + 0.08], [lo, hi], 0.1);
        }
        let rows = ((hi - lo) / pitch[1] / coarse).round().max(1.) as usize;
        for k in 1..=rows {
            let y = lo + (hi - lo) * k as f32 / rows as f32;
            side.rib(b, [-len / 2., len / 2.], [y - 0.24, y], 0.08);
        }
    }
}

/// A flight of steps from `foot` up to `head`, `wide` across, with a string under it. The fly may
/// pass over and under it.
fn flight(s: &mut Site, c: Colour, foot: Vec3, head: Vec3, wide: f32) {
    let run = head - foot;
    let level = v(run.x, 0., run.z);
    let side = level.normalize().cross(Vec3::Y).abs() * wide / 2.;
    let n = s.steps((run.y / 0.17) as usize, (run.y / 0.34) as usize, 1);
    let tread = level / n as f32;
    for k in 0..n {
        let at = foot + tread * k as f32 + Vec3::Y * run.y * (k + 1) as f32 / n as f32;
        let (a, b) = (at - side, at + tread + side);
        let lo = a.min(b) - Vec3::Y * 0.3;
        deco_box(&mut s.m, c, lo.max(v(lo.x, foot.y, lo.z)), a.max(b));
    }
    for k in 0..6 {
        let (a, b) = (k as f32 / 6., (k + 1) as f32 / 6.);
        let (p, q) = (foot + run * a - side, foot + run * b + side);
        let (lo, hi) = (p.min(q), p.max(q));
        s.m.collide((lo + hi) / 2., hi - lo);
    }
}
