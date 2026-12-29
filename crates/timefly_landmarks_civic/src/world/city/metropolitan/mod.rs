//! The Metropolitan Museum of Art on Fifth Avenue, Manhattan.
//!
//! `+x` looks north-north-east up the avenue and `+z` east across it, to 82nd Street. The outline
//! is New York City's own survey of its buildings, and the halls lie where the museum's own map
//! draws them. The fly's way in is up the steps from the avenue into the Great Hall. From there a
//! ring runs through the Egyptian galleries, the Temple of Dendur, the American Wing's court, the
//! armor and the medieval hall, back beside the Grand Staircase. Up the staircase, the balcony
//! leads through the Asian galleries to the Astor Court. The roof garden is open to the sky.
//!
//! The heights inside are estimates.
mod american;
mod armor;
mod asia;
mod egypt;
mod front;
mod great_hall;
mod knights;
mod medieval;
mod roof;
mod scholar;
mod temple;
#[cfg(test)]
mod tests;
mod wings;

use super::galleries::*;
use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::{Head, Opening, Wall, bays};

/// Indiana limestone in the sun, its shaded trim, and the lining of the halls.
const LIMESTONE: Colour = [190, 182, 166];
const TRIM: Colour = [170, 162, 146];
const LINING: Colour = [156, 146, 128];
const PANE: Colour = [44, 52, 60];
const BRONZE: Colour = [74, 62, 46];
const STEEL: Colour = [120, 126, 130];
const PLASTER: Colour = [160, 156, 146];
const FLOORING: Colour = [126, 118, 106];
const WOOD: Colour = [104, 74, 50];
const BLACK: Colour = [38, 40, 42];
const GILT: Colour = [196, 154, 82];
const MARBLE: Colour = [186, 182, 174];
/// The red brick of the wings of 1880 to 1894.
const OLD_BRICK: Colour = [142, 88, 72];

/// The main floor at the head of the steps, and the floor over it.
const LEVEL: f32 = 5.;
const UPPER: f32 = 12.6;
/// The roofs of the avenue's wings and of its corner pavilions, and of the middle.
const EAVES: f32 = 21.;
const CORNER: f32 = 22.5;
const CROWN: f32 = 26.7;

/// How much of the museum stands.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// The whole front on the avenue, before the wings of glass on the park.
    Avenue,
    /// The same with the armor in the Morgan Wing, where it moved in 1956.
    Knights,
    Now,
}

/// One of the five models the museum is in.
pub(super) fn build(s: &mut Site, name: &str) {
    match name {
        "temple-of-dendur" => temple::draw(s),
        "met-arms-and-armor" => park_side(s),
        "astor-court" => scholar::draw(s),
        "met-roof-garden" => roof::draw(s),
        _ => museum(s),
    }
}

fn age(s: &Site) -> Age {
    match s.phase {
        Some("avenue") => Age::Avenue,
        Some("knights") => Age::Knights,
        _ => Age::Now,
    }
}

/// The avenue's front, the Great Hall, the Grand Staircase and the Asian galleries.
fn museum(s: &mut Site) {
    let age = age(s);
    wings::masses(s, age);
    front::draw(s);
    if s.near() {
        great_hall::draw(s, age);
        if age == Age::Now {
            asia::draw(s);
        }
    }
}

/// The halls behind the staircase: medieval art, the armor and the American Wing's court.
fn park_side(s: &mut Site) {
    let age = age(s);
    wings::behind(s, age);
    if !s.near() {
        return;
    }
    medieval::draw(s, age);
    if age >= Age::Knights {
        armor::draw(s, age);
    }
    if age == Age::Now {
        american::draw(s);
    }
}

/// A picture in a gilt frame on `wall`, its middle `u` along it at `y`, `high` tall.
fn hang(s: &mut Site, side: Wall, picture: (&'static str, f32), [u, y]: [f32; 2], high: f32) {
    let (name, shape) = picture;
    let wide = high * shape * 0.92;
    let (hw, hh, rail) = (wide / 2., high / 2., 0.06 * high);
    let b = s.m.part(GILT);
    for (a, c, lo, hi) in [
        (-hw - rail, hw + rail, hh, hh + rail),
        (-hw - rail, hw + rail, -hh - rail, -hh),
        (-hw - rail, -hw, -hh, hh),
        (hw, hw + rail, -hh, hh),
    ] {
        side.rib(b, [u + a, u + c], [y + lo, y + hi], 0.14);
    }
    let corner = side.point(u - hw, y + hh, 0.02);
    let right = side.point(u + hw, y + hh, 0.02) - corner;
    if s.full() {
        let sheet = crate::paintings::Painting::panel(name, corner, right, -Vec3::Y * high);
        s.m.hang(sheet);
    }
}

/// A lamp of a warm `strength` at `at` in `room`.
fn lamp(s: &mut Site, strength: f32, at: Vec3, reach: f32, room: [Vec3; 2]) {
    let warm = Vec3::new(1., 0.88, 0.68) * strength;
    s.m.light_in(warm, at, reach, room);
}

/// Pale daylight from a skylight at `at`.
fn daylight(s: &mut Site, strength: f32, at: Vec3, reach: f32, room: [Vec3; 2]) {
    let day = Vec3::new(0.88, 0.95, 1.) * strength;
    s.m.light_in(day, at, reach, room);
}

/// A case with a glass front, its long side along `x` or `z`: `[x0, x1, z0, z1]` from `y`.
fn plinth(s: &mut Site, c: Colour, at: [f32; 4], y: f32, high: f32) {
    let [x0, x1, z0, z1] = at;
    solid_box(&mut s.m, c, v(x0, y, z0), v(x1, y + high, z1));
}

/// An arch between two halls, seen from both sides: the wall `thick` over an opening `width` wide
/// round `mid`, from its springing to `top`, along `x` or `z`.
struct Span {
    mid: Vec2,
    on_x: bool,
    /// The bay, the arch in it, and how thick the wall over it is.
    bay: f32,
    width: f32,
    thick: f32,
    crown: f32,
    top: f32,
}

impl Span {
    fn draw(&self, s: &mut Site, c: Colour) {
        let out = if self.on_x { Vec2::Y } else { Vec2::X };
        let o = Opening::new(0., self.width, 0., self.crown, Head::Round);
        for way in [out, -out] {
            let side = Wall {
                at: self.mid,
                out: way,
                lod: s.lod,
            };
            let part = s.m.part(c);
            side.arch(part, o, [self.bay, self.top], [0., self.thick / 2.]);
        }
        let r = self.width / 2.;
        let spring = self.crown - r;
        let along = out.perp();
        let mut stop = |from: f32, to: f32, foot: f32| {
            for way in [-1., 1.] {
                let at = point(
                    self.mid + along * way * (from + to) / 2.,
                    (foot + self.top) / 2.,
                );
                let size = along.abs() * (to - from) + out.abs() * self.thick;
                s.m.collide(at, point(size, self.top - foot));
            }
        };
        stop(r, self.bay / 2., spring);
        for k in 0..4 {
            let at = |k: usize| r * k as f32 / 4.;
            let foot = spring + (r * r - at(k + 1).powi(2)).max(0.).sqrt();
            stop(at(k), at(k + 1), foot);
        }
    }
}

/// A person of stone or bronze on a round base, `high` tall, facing `yaw` (from `+x` toward `+z`).
fn statue(s: &mut Site, c: Colour, at: Vec3, yaw: f32, high: f32) {
    let st = Stand::new(at, yaw, high);
    let n = s.steps(8, 5, 4);
    let b = s.m.part(c);
    for z in [-0.05, 0.05] {
        let joints = [v(0., 0.5, z), v(0.02, 0.27, z), v(-0.02 + z * 0.6, 0., z)];
        limb(b, &st, &joints, &[0.055, 0.042, 0.03], n);
    }
    let torso = [
        (v(0., 0.46, 0.), 0.085, 0.06),
        (v(0., 0.6, 0.), 0.07, 0.05),
        (v(0.01, 0.74, 0.), 0.1, 0.062),
        (v(0., 0.82, 0.), 0.085, 0.045),
        (v(0., 0.86, 0.), 0.03, 0.03),
    ];
    tube(b, &st, &torso, n);
    let head = [
        (v(0.005, 0.85, 0.), 0.026, 0.028),
        (v(0.012, 0.9, 0.), 0.04, 0.048),
        (v(0.012, 0.95, 0.), 0.04, 0.05),
        (v(0.004, 0.995, 0.), 0.015, 0.02),
    ];
    tube(b, &st, &head, n);
    let arms = [
        [v(0., 0.79, -0.1), v(-0.01, 0.62, -0.13), v(0.08, 0.5, -0.1)],
        [v(0., 0.79, 0.1), v(0.06, 0.66, 0.15), v(0.13, 0.76, 0.09)],
    ];
    for joints in arms {
        limb(b, &st, &joints, &[0.03, 0.024, 0.017], n);
    }
    s.m.collide(at + Vec3::Y * high / 2., v(0.35, 1., 0.35) * high);
}

/// A net of steel that holds the panes of a glass wall or roof. The panes are left out, for the
/// game's glass is opaque. `at` runs from corner to corner of the wall.
fn net(s: &mut Site, cells: [usize; 2], r: f32, at: impl Fn(f32, f32) -> Vec3) {
    let [n, m] = if s.full() {
        cells
    } else {
        cells.map(|c| (c / 2).max(1))
    };
    let share = |k: usize, n: usize| k as f32 / n as f32;
    let b = s.m.part(STEEL);
    for k in 0..=n {
        crate::parts::wire(b, at(share(k, n), 0.), at(share(k, n), 1.), r);
    }
    for k in 0..=m {
        crate::parts::wire(b, at(0., share(k, m)), at(1., share(k, m)), r);
    }
}
