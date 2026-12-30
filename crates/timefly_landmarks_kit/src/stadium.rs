//! Baseball infield geometry shared between `timefly_landmarks::stadium` and world sites.

use crate::geometry::Builder;
use crate::models::{GROUND_TOP_M, Lod, Model};
use crate::prelude::*;
use std::f32::consts::TAU;

const CHALK: [u8; 3] = [241, 240, 216];
const CLAY: [u8; 3] = [186, 117, 72];
const MOUND_CLAY: [u8; 3] = [206, 146, 100];
const GRASS: [[u8; 3]; 2] = [[86, 138, 60], [98, 152, 68]];
pub const PITCH_TOP_M: f32 = GROUND_TOP_M + 0.15;

fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn quad(b: &mut Builder, p: [Vec3; 4], normal: Vec3) {
    let flip = (p[1] - p[0]).cross(p[2] - p[0]).dot(normal) < 0.0;
    let tris = if flip {
        [[0, 2, 1], [0, 3, 2]]
    } else {
        [[0, 1, 2], [0, 2, 3]]
    };
    b.add(&p, &tris);
}

fn fan(b: &mut Builder, centre: Vec2, edge: &[Vec2], y: f32) {
    let n = edge.len();
    for i in 0..n {
        let (a, c) = (edge[i], edge[(i + 1) % n]);
        let tri = [at(centre, y), at(a, y), at(c, y)];
        let flip = (tri[1] - tri[0]).cross(tri[2] - tri[0]).y < 0.0;
        b.add(&tri, if flip { &[[0, 2, 1]] } else { &[[0, 1, 2]] });
    }
}

/// Between bases (90 feet), and from home plate to the pitcher's rubber (60 feet 6 inches).
const BASE_M: f32 = 27.43;
const RUBBER_M: f32 = 18.44;
/// The infield's clay reaches this far (95 feet) from the rubber.
const INFIELD_M: f32 = 28.96;
/// The clay round home plate and each base (13 feet), and the mound's radius (9 feet) and
/// height (10 inches).
const BASE_CLAY_M: f32 = 3.96;
const MOUND_M: f32 = 2.74;
const MOUND_HEIGHT_M: f32 = 0.254;
/// The clay's reach into foul ground beside the base lines, and the lines' clay inside them.
const FOUL_CLAY_M: f32 = 1.4;
const PATH_M: f32 = 0.9;

/// A baseball infield by the rules' measures: home plate at `plate`, centre field towards the
/// unit vector `out`, every length times `scale` where the ground is too small for it, and foul
/// lines `foul_m` long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallField {
    pub plate: Vec2,
    pub out: Vec2,
    pub scale: f32,
    pub foul_m: f32,
}

/// The clay's and the grass's height (m) over the turf an infield is laid on.
const PLATE_UP_M: f32 = 0.01;
const GRASS_UP_M: f32 = 0.03;
const MOUND_UP_M: f32 = 0.04;
/// How flat (m) the top of the mound is about the rubber.
const CROWN_M: f32 = 0.9;
/// How far (m) someone's feet take to go up or down a step in the ground.
const STEP_M: f32 = 0.5;

/// A ball field as it was laid in a model, for those who play on it: they are drawn apart from the
/// model's parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Infield {
    pub field: BallField,
    /// The height (m) in the model that it was laid at.
    pub y: f32,
    /// How much lower (m) the turf round it is.
    pub drop_m: f32,
}

impl Infield {
    /// Home plate, in the model's space.
    pub fn home(&self) -> Vec3 {
        at(self.field.plate, self.y)
    }

    /// How high (m) the ground is over home plate's at `p`: metres toward centre field from it, and
    /// to the right of that, toward first base.
    pub fn height_m(&self, p: Vec2) -> f32 {
        let scale = self.field.scale;
        let p = p / scale;
        let from_rubber = p.distance(Vec2::X * RUBBER_M);
        let up = 1.0 - ((from_rubber - CROWN_M) / (MOUND_M - CROWN_M)).clamp(0.0, 1.0);
        // How far within the infield's edges, or the plate's clay.
        let [first, third] = [p.x + p.y, p.x - p.y].map(|m| m * std::f32::consts::FRAC_1_SQRT_2);
        let infield = (INFIELD_M - from_rubber)
            .min(first + FOUL_CLAY_M)
            .min(third + FOUL_CLAY_M);
        let within = infield.max(BASE_CLAY_M - p.length()) * scale;
        let on = (within / STEP_M + 0.5).clamp(0.0, 1.0);
        let on = on * on * (3.0 - 2.0 * on);
        up * (MOUND_UP_M + MOUND_HEIGHT_M) - (1.0 - on) * self.drop_m
    }
}

impl BallField {
    /// The point `u` metres along the first-base line and `v` along the third.
    fn to(&self, u: f32, v: f32) -> Vec2 {
        let side = self.out.perp();
        self.plate
            + ((self.out + side) * u + (self.out - side) * v)
                * (std::f32::consts::FRAC_1_SQRT_2 * self.scale)
    }

    /// `n` + 1 points of the arc of radius `r` about `(u, v)` from bearing `from` to `to`
    /// (radians from the first-base line toward the third).
    fn arc(&self, [u, v]: [f32; 2], r: f32, [from, to]: [f32; 2], n: usize) -> Vec<Vec2> {
        (0..=n)
            .map(|i| {
                let (s, c) = (from + (to - from) * i as f32 / n as f32).sin_cos();
                self.to(u + r * c, v + r * s)
            })
            .collect()
    }

    /// Lays the infield at `y`, `drop_m` over the turf round it: the clay, the grass square inside the base
    /// paths, the mound, and nearer the lines, the bases and the batter's boxes.
    pub fn draw(&self, m: &mut Model, [y, drop_m]: [f32; 2], lod: Lod) {
        use std::f32::consts::{FRAC_PI_2 as Q, PI};
        m.infields.push(Infield {
            field: *self,
            y,
            drop_m,
        });
        let n = match lod {
            Lod::Full => 24,
            Lod::Mid => 12,
            Lod::Far => 6,
        };
        let rubber = RUBBER_M * std::f32::consts::FRAC_1_SQRT_2;
        let middle = self.to(BASE_M / 2., BASE_M / 2.);
        // The clay: out to an arc about the rubber, in to a strip outside each base line.
        let meet = ((-FOUL_CLAY_M - rubber) / INFIELD_M).asin();
        let mut clay = self.arc([rubber; 2], INFIELD_M, [meet, Q - meet], n);
        clay.push(self.to(-FOUL_CLAY_M, -FOUL_CLAY_M));
        fan(m.part(CLAY), middle, &clay, y);
        let plate = self.arc([0.; 2], BASE_CLAY_M, [0., TAU], n);
        fan(m.part(CLAY), self.plate, &plate, y + PLATE_UP_M);
        // The grass square, its corners cut round the plate and the bases.
        let mut grass = Vec::new();
        for (corner, from) in [
            ([0., 0.], Q),
            ([BASE_M, 0.], PI),
            ([BASE_M; 2], 1.5 * PI),
            ([0., BASE_M], TAU),
        ] {
            // Each cut runs from one side of the square to the next.
            let tuck = (PATH_M / BASE_CLAY_M).asin();
            grass.extend(self.arc(corner, BASE_CLAY_M, [from - tuck, from - Q + tuck], n / 4));
        }
        fan(m.part(GRASS[1]), middle, &grass, y + GRASS_UP_M);
        self.mound(m, y + MOUND_UP_M, n / 2 + 2);
        if lod == Lod::Far {
            return;
        }
        let chalk = y + 0.06;
        for v in [[1., 0.], [0., 1.]] {
            let far = self.foul_m / self.scale;
            line(m, self.plate, self.to(v[0] * far, v[1] * far), 0.16, chalk);
        }
        for [u, v] in [[BASE_M, 0.], [BASE_M; 2], [0., BASE_M]] {
            line(
                m,
                self.to(u - 0.35, v),
                self.to(u + 0.35, v),
                0.35,
                chalk + 0.03,
            );
        }
        line(
            m,
            self.plate - self.out * 0.3,
            self.plate + self.out * 0.3,
            0.3,
            chalk + 0.01,
        );
        if lod == Lod::Full {
            self.batters_boxes(m, chalk);
        }
    }

    /// The mound: a low cone of clay cut flat round the rubber, a white slab.
    fn mound(&self, m: &mut Model, y: f32, n: usize) {
        let centre = self.plate + self.out * (RUBBER_M * self.scale);
        let ring = |r: f32| -> Vec<Vec2> {
            (0..n)
                .map(|i| centre + Vec2::from_angle(TAU * i as f32 / n as f32) * r * self.scale)
                .collect()
        };
        let (foot, crown) = (ring(MOUND_M), ring(CROWN_M));
        let top = y + MOUND_HEIGHT_M;
        let b = m.part(MOUND_CLAY);
        for i in 0..n {
            let j = (i + 1) % n;
            quad(
                b,
                [
                    at(foot[i], y),
                    at(foot[j], y),
                    at(crown[j], top),
                    at(crown[i], top),
                ],
                Vec3::Y,
            );
        }
        fan(b, centre, &crown, top);
        let across = self.out.perp() * 0.305;
        line(m, centre - across, centre + across, 0.12, top + 0.02);
    }

    /// The chalked boxes either side of home plate, six feet by four.
    fn batters_boxes(&self, m: &mut Model, y: f32) {
        let side = self.out.perp();
        for s in [-1., 1.] {
            let corner =
                |u: f32, v: f32| self.plate + self.out * (0.91 * u) + side * s * (0.37 + 1.22 * v);
            let c = [
                corner(-1., 0.),
                corner(1., 0.),
                corner(1., 1.),
                corner(-1., 1.),
            ];
            for i in 0..4 {
                line(m, c[i], c[(i + 1) % 4], 0.05, y);
            }
        }
    }
}

/// A chalk line from `a` to `b`, `half` metres either side of its middle.
fn line(m: &mut Model, a: Vec2, b: Vec2, half: f32, y: f32) {
    let edge = (b - a).normalize_or_zero().perp() * half;
    quad(
        m.part(CHALK),
        [a - edge, b - edge, b + edge, a + edge].map(|p| at(p, y)),
        Vec3::Y,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever stands on the mound is up on it, and the turf round the infield is a step down.
    #[test]
    fn an_infield_is_as_high_as_it_is_drawn() {
        for scale in [1.0, 0.8] {
            let field = BallField {
                plate: Vec2::new(-40.0, 6.0),
                out: Vec2::from_angle(0.4),
                scale,
                foul_m: 80.0,
            };
            let mut m = Model::default();
            field.draw(&mut m, [2.0, 0.15], Lod::Full);
            let [laid] = m.infields[..] else {
                panic!("{:?}", m.infields)
            };
            assert_eq!(laid.home(), Vec3::new(-40.0, 2.0, 6.0));
            let high = |x: f32, z: f32| laid.height_m(Vec2::new(x, z) * scale);
            assert!(high(0.0, 0.0).abs() < 1e-6);
            assert!((high(RUBBER_M, 0.0) - 0.294).abs() < 1e-4);
            assert!((0.05..0.25).contains(&high(RUBBER_M - 1.8, 0.0)));
            // Second base and first; the outfield, and foul ground on either side.
            for [x, z] in [[38.8, 0.0], [19.4, 19.4], [-2.0, 0.0]] {
                assert!(high(x, z).abs() < 1e-6, "{x} {z} {}", high(x, z));
            }
            for [x, z] in [[80.0, 0.0], [5.0, 14.0], [5.0, -14.0], [-9.0, 0.0]] {
                assert!((high(x, z) + 0.15).abs() < 1e-6, "{x} {z} {}", high(x, z));
            }
        }
    }
}
