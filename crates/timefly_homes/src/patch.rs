//! What a home's inside is drawn from: four-cornered patches, each of one surface and tint,
//! lit once all of them are in place.

use std::collections::BTreeSet;

use bevy_math::{Vec2, Vec3};
use timefly_wording::books::Print;

use crate::broadcast::Programme;

/// What a patch is made of: a texture of its own that the patch's colour tints, in greys but for
/// the patterned tiles ([`crate::tilework`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Surface {
    /// Nothing to see but the colour.
    Plain,
    /// Limewash, mud plaster or paint.
    Plaster,
    /// Boards laid side by side.
    Boards,
    /// Wood with its grain, for furniture.
    Wood,
    Earth,
    /// Reeds, rushes or straw, woven or laid.
    Matting,
    /// Square tiles.
    Tiles,
    Brick,
    /// Wallpaper with stripes, and with flowers.
    Stripes,
    Flowers,
    /// Woven cloth, and a carpet's figures.
    Cloth,
    Carpet,
    /// Frosted glass, which light comes through but no shapes.
    Frosted,
    /// Terry cloth, all small loops.
    Towelling,
    /// Glazed ceramic ware (toilets, basins, tubs).
    Porcelain,
    /// Painted tiles: Portugal's blue ones and its older yellow and blue, Tunisia's, Turkey's,
    /// Holland's and Mexico's; and Morocco's cut ones.
    Azulejo,
    Tapete,
    Qallaline,
    Zellige,
    Iznik,
    Delft,
    Talavera,
    /// Cement tiles pressed with flowers, small white hexagons, white tiles laid like bricks,
    /// black and white by turns, glass mosaic, the flowers of about 1970, and marble chips.
    Cement,
    Hexagons,
    Metro,
    Checks,
    Mosaic,
    Seventies,
    Terrazzo,
    /// What is on television ([`crate::broadcast`]).
    OnAir(Programme),
    /// The sign of a maker of computers ([`crate::pear`]).
    Pear,
    /// A laptop's keys and pad ([`crate::broadcast::keys`]).
    Keys,
    /// Something printed, which has a place of its own on the sheet: a book's cover.
    Printed(Print),
}

impl Surface {
    /// All but the printed ones, whose sheets are not made here.
    pub const ALL: [Surface; 42] = [
        Surface::Plain,
        Surface::Plaster,
        Surface::Boards,
        Surface::Wood,
        Surface::Earth,
        Surface::Matting,
        Surface::Tiles,
        Surface::Brick,
        Surface::Stripes,
        Surface::Flowers,
        Surface::Cloth,
        Surface::Carpet,
        Surface::Frosted,
        Surface::Towelling,
        Surface::Porcelain,
        Surface::Azulejo,
        Surface::Tapete,
        Surface::Qallaline,
        Surface::Zellige,
        Surface::Iznik,
        Surface::Delft,
        Surface::Talavera,
        Surface::Cement,
        Surface::Hexagons,
        Surface::Metro,
        Surface::Checks,
        Surface::Mosaic,
        Surface::Seventies,
        Surface::Terrazzo,
        Surface::OnAir(Programme::News),
        Surface::OnAir(Programme::Pong),
        Surface::OnAir(Programme::Maze),
        Surface::OnAir(Programme::Blocks),
        Surface::OnAir(Programme::Invaders),
        Surface::OnAir(Programme::Bricks),
        Surface::OnAir(Programme::Runner),
        Surface::OnAir(Programme::TimeFly),
        Surface::OnAir(Programme::Files),
        Surface::OnAir(Programme::Table),
        Surface::OnAir(Programme::Laptop),
        Surface::Pear,
        Surface::Keys,
    ];

    /// Those of `patches`, each once.
    pub fn of<'a>(patches: impl Iterator<Item = &'a Patch>) -> BTreeSet<Self> {
        patches.map(|p| p.surface).collect()
    }

    /// How much of a wall or floor (m) one repeat of its texture covers.
    pub fn repeat_m(self) -> f32 {
        match self {
            Surface::Plain => 1.0,
            Surface::Plaster | Surface::Earth => 2.4,
            Surface::Boards => 1.2,
            Surface::Wood => 0.8,
            Surface::Matting | Surface::Brick => 0.9,
            Surface::Tiles
            | Surface::OnAir(_)
            | Surface::Pear
            | Surface::Keys
            | Surface::Printed(_) => 1.0,
            Surface::Stripes | Surface::Flowers => 0.6,
            Surface::Cloth => 0.35,
            Surface::Carpet => 1.4,
            Surface::Frosted => 0.4,
            Surface::Towelling => 0.24,
            Surface::Porcelain => 0.36,
            Surface::Azulejo | Surface::Tapete | Surface::Qallaline => 0.28,
            Surface::Iznik | Surface::Zellige | Surface::Seventies => 0.3,
            Surface::Delft => 0.26,
            Surface::Talavera => 0.22,
            Surface::Cement => 0.4,
            Surface::Hexagons => 0.26,
            Surface::Metro => 0.6,
            Surface::Checks => 0.8,
            Surface::Mosaic => 0.36,
            Surface::Terrazzo => 0.5,
        }
    }

    /// How much of what is behind it a surface hides (0 to 1).
    pub fn opacity(self) -> f32 {
        if self == Surface::Frosted { 0.86 } else { 1.0 }
    }
}

/// A colour in linear light.
pub type Tint = [f32; 3];

/// A colour in linear light, as the light on it leaves it, and how much of that light is steady:
/// 1 but near an open fire.
pub type Lit = [f32; 4];

/// `colour` in a light that is steady.
pub(crate) fn steady([r, g, b]: Tint) -> Lit {
    [r, g, b, 1.0]
}

/// The tint of an sRGB `0xRRGGBB`.
pub fn tint(hex: u32) -> Tint {
    [16, 8, 0].map(|s| {
        let c = ((hex >> s) & 0xFF) as f32 / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// `c` made `by` times as bright.
pub fn shade(c: Tint, by: f32) -> Tint {
    c.map(|x| x * by)
}

/// Part of the way from `a` to `b`.
pub fn mix(a: Tint, b: Tint, t: f32) -> Tint {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// A flat or curved patch with four corners, against the clock seen from its front. Three are
/// enough: then the last two are one.
#[derive(Copy, Clone, Debug)]
pub struct Patch {
    pub surface: Surface,
    pub colour: Tint,
    /// Whether it shines by itself, whatever light falls on it.
    pub glows: bool,
    pub at: [Vec3; 4],
    pub normal: [Vec3; 4],
    pub uv: [Vec2; 4],
}

/// Something the fly can't pass: an upright box, turned about its middle.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Solid {
    pub centre: Vec3,
    pub half: Vec3,
    /// The way its x axis points, across the floor.
    pub along: Vec2,
}

impl Solid {
    pub fn between(lo: Vec3, hi: Vec3) -> Self {
        Self {
            centre: (lo + hi) / 2.0,
            half: (hi - lo) / 2.0,
            along: Vec2::X,
        }
    }

    /// Whether a ball of `radius` at `p` touches it.
    pub fn touches(&self, p: Vec3, radius: f32) -> bool {
        let d = p - self.centre;
        let flat = Vec2::new(d.x, d.z);
        let own = Vec3::new(flat.dot(self.along), d.y, flat.dot(self.along.perp()));
        (own.abs() - self.half).max(Vec3::ZERO).length() < radius
    }
}

/// A light in a home: a lamp or a fire.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Lamp {
    pub at: Vec3,
    pub colour: Tint,
    /// How brightly it lights a wall a metre away, against daylight in a well-lit room as 1.
    pub power: f32,
    /// Whether it is an open fire, whose light flickers with its flames ([`crate::flames::glow`]).
    pub burns: bool,
}

/// Which way a thing stands: moved to `at`, its front (+z) turned towards `front`.
#[derive(Copy, Clone, Debug)]
pub struct Stand {
    pub at: Vec3,
    pub front: Vec2,
}

impl Stand {
    /// Its own x axis in the room.
    pub fn right(&self) -> Vec2 {
        Vec2::new(self.front.y, -self.front.x)
    }

    pub fn turn(&self, v: Vec3) -> Vec3 {
        let p = self.right() * v.x + self.front * v.z;
        Vec3::new(p.x, v.y, p.y)
    }

    pub fn place(&self, v: Vec3) -> Vec3 {
        self.at + self.turn(v)
    }
}

/// A flat four-cornered patch textured by metres along its own sides.
pub fn flat(surface: Surface, colour: Tint, at: [Vec3; 4], from: Vec2) -> Patch {
    let normal = (at[1] - at[0])
        .cross(at[2] - at[0])
        .try_normalize()
        .or_else(|| (at[2] - at[0]).cross(at[3] - at[0]).try_normalize())
        .unwrap_or(Vec3::Y);
    let u = (at[1] - at[0]).normalize_or(Vec3::X);
    let v = normal.cross(u);
    Patch {
        surface,
        colour,
        glows: false,
        at,
        normal: [normal; 4],
        uv: at.map(|p| {
            let d = p - at[0];
            (from + Vec2::new(d.dot(u), -d.dot(v))) / surface.repeat_m()
        }),
    }
}

/// The six sides of a box.
pub fn block(surface: Surface, colour: Tint, lo: Vec3, hi: Vec3, out: &mut Vec<Patch>) {
    let c = |x: u8, y: u8, z: u8| {
        let pick = |k: u8, a: f32, b: f32| if k == 0 { a } else { b };
        Vec3::new(
            pick(x, lo.x, hi.x),
            pick(y, lo.y, hi.y),
            pick(z, lo.z, hi.z),
        )
    };
    let from = Vec2::new(lo.x + lo.z, lo.y);
    for at in [
        [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
        [c(1, 0, 0), c(0, 0, 0), c(0, 1, 0), c(1, 1, 0)],
        [c(1, 0, 1), c(1, 0, 0), c(1, 1, 0), c(1, 1, 1)],
        [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
        [c(0, 1, 1), c(1, 1, 1), c(1, 1, 0), c(0, 1, 0)],
        [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
    ] {
        out.push(flat(surface, colour, at, from));
    }
}

/// A turned shape: `profile`'s radii and heights, from its foot up, round an upright axis.
pub fn turned(
    surface: Surface,
    colour: Tint,
    foot: Vec3,
    profile: &[[f32; 2]],
    sides: u32,
    out: &mut Vec<Patch>,
) {
    let way = |k: u32| Vec2::from_angle(k as f32 / sides as f32 * std::f32::consts::TAU);
    let mut run = 0.0;
    for pair in profile.windows(2) {
        let ([r0, y0], [r1, y1]) = (pair[0], pair[1]);
        let slant = Vec2::new(r1 - r0, y1 - y0);
        let long = slant.length();
        if long < 1e-5 {
            continue;
        }
        let round = r0.max(r1) * std::f32::consts::TAU;
        for k in 0..sides {
            // Angles run from x towards z, which is with the clock seen from above.
            let (a, b) = (way(k + 1), way(k));
            let at = |w: Vec2, r: f32, y: f32| foot + Vec3::new(w.x * r, y, w.y * r);
            let normal =
                |w: Vec2| Vec3::new(w.x * slant.y, -slant.x, w.y * slant.y).normalize_or(Vec3::Y);
            let uv =
                |k: u32, v: f32| Vec2::new(k as f32 / sides as f32 * round, v) / surface.repeat_m();
            out.push(Patch {
                surface,
                colour,
                glows: false,
                at: [at(a, r0, y0), at(b, r0, y0), at(b, r1, y1), at(a, r1, y1)],
                normal: [normal(a), normal(b), normal(b), normal(a)],
                uv: [
                    uv(k + 1, run),
                    uv(k, run),
                    uv(k, run + long),
                    uv(k + 1, run + long),
                ],
            });
        }
        run += long;
    }
}

/// A smooth skin over `rings`, each as many points round the same axis, from its foot on: round
/// an upright one from x towards z, and round one along x from z upwards. A ring drawn together into a line or a point closes it.
pub fn skin(surface: Surface, colour: Tint, rings: &[Vec<Vec3>], out: &mut Vec<Patch>) {
    let Some(sides) = rings.first().map(Vec::len) else {
        return;
    };
    // The corners of the patch from ring `r` up and from point `k` on, and which way it faces.
    let corners = |r: usize, k: usize| {
        [
            (r, (k + 1) % sides),
            (r, k),
            (r + 1, k),
            (r + 1, (k + 1) % sides),
        ]
    };
    let mut normals = vec![Vec3::ZERO; rings.len() * sides];
    for (r, k) in (1..rings.len()).flat_map(|r| (0..sides).map(move |k| (r - 1, k))) {
        let [a, b, c, d] = corners(r, k).map(|(r, k)| rings[r][k]);
        let facing = (c - a).cross(d - b);
        for (r, k) in corners(r, k) {
            normals[r * sides + k] += facing;
        }
    }
    let mut run = 0.0;
    for r in 1..rings.len() {
        let long = rings[r][0].distance(rings[r - 1][0]);
        let mut round = 0.0;
        for k in 0..sides {
            let at = corners(r - 1, k).map(|(r, k)| rings[r][k]);
            let wide = at[0].distance(at[1]).max(at[2].distance(at[3]));
            if (at[2] - at[0]).cross(at[3] - at[1]).length() > 1e-9 {
                let uv = [(wide, 0.0), (0.0, 0.0), (0.0, long), (wide, long)];
                out.push(Patch {
                    surface,
                    colour,
                    glows: false,
                    at,
                    normal: corners(r - 1, k)
                        .map(|(r, k)| normals[r * sides + k].normalize_or(Vec3::Y)),
                    uv: uv.map(|(u, v)| Vec2::new(round + u, run + v) / surface.repeat_m()),
                });
            }
            round += wide;
        }
        run += long;
    }
}

/// A plump pillow round `middle`, `half` its size along `right`, `up` and the way it faces: its
/// corners are round, and it is thin along its edges.
pub fn pillow(
    surface: Surface,
    colour: Tint,
    middle: Vec3,
    [right, up]: [Vec3; 2],
    half: Vec3,
    out: &mut Vec<Patch>,
) {
    /// Into how many patches each side is cut, both ways.
    const CUTS: u8 = 8;
    /// How far its corners are drawn in, against its half sides.
    const ROUND: f32 = 0.12;
    let face = right.cross(up);
    // Closer together towards the edges, where it curves the most.
    let step = |k: u8| (f32::from(k) / f32::from(CUTS) - 0.5) * std::f32::consts::PI;
    let corner = |i: u8, j: u8, side: f32| {
        let ((x, a), (y, b)) = (step(i).sin_cos(), step(j).sin_cos());
        let at = Vec2::new(x * (1.0 - ROUND * y * y), y * (1.0 - ROUND * x * x));
        let plump = (a * b).max(0.0).powf(0.7);
        let place = |v: Vec3| right * v.x + up * v.y + face * v.z;
        let normal = Vec3::new(x.powi(3), y.powi(3), side * plump);
        let uv = at * Vec2::new(half.x, -half.y) / surface.repeat_m();
        (
            middle + place(at.extend(side * plump) * half),
            place(normal).normalize_or(face * side),
            uv,
        )
    };
    for side in [1.0, -1.0] {
        for (i, j) in (0..CUTS).flat_map(|i| (0..CUTS).map(move |j| (i, j))) {
            let mut round = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            if side < 0.0 {
                round.reverse();
            }
            let all = round.map(|(i, j)| corner(i, j, side));
            out.push(Patch {
                surface,
                colour,
                glows: false,
                at: all.map(|c| c.0),
                normal: all.map(|c| c.1),
                uv: all.map(|c| c.2),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_turned_shapes_and_pillows_face_outwards() {
        let mut patches = Vec::new();
        block(
            Surface::Plain,
            [1.0; 3],
            Vec3::splat(-0.5),
            Vec3::splat(0.5),
            &mut patches,
        );
        turned(
            Surface::Plain,
            [1.0; 3],
            Vec3::NEG_Y * 0.5,
            &[[0.3, 0.0], [0.5, 0.5], [0.0, 1.0]],
            8,
            &mut patches,
        );
        let ring = |r: f32, y: f32| {
            let way = |k: u8| Vec2::from_angle(f32::from(k) / 8.0 * std::f32::consts::TAU) * r;
            (0..8).map(way).map(|p| Vec3::new(p.x, y, p.y)).collect()
        };
        let rings = [
            ring(0.0, -0.5),
            ring(0.4, -0.4),
            ring(0.5, 0.3),
            ring(0.0, 0.5),
        ];
        skin(Surface::Plain, [1.0; 3], &rings, &mut patches);
        let lean = [Vec3::X, Vec3::new(0.0, 0.8, -0.6)];
        let half = Vec3::new(0.2, 0.18, 0.07);
        pillow(
            Surface::Plain,
            [1.0; 3],
            Vec3::ZERO,
            lean,
            half,
            &mut patches,
        );
        for p in patches {
            let mid = p.at.iter().sum::<Vec3>() / 4.0;
            let wound = (p.at[2] - p.at[0]).cross(p.at[3] - p.at[1]);
            assert!(wound.dot(mid) > 0.0, "{p:?}");
            assert!(p.normal.iter().all(|n| n.dot(mid) > 0.0), "{p:?}");
        }
    }
}
