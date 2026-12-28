//! Flat paint: shapes laid coat on coat over a flat side of a vehicle.
use super::*;

/// A flat side to paint on: a point on it, and the way out of it.
#[derive(Copy, Clone)]
pub(super) struct Canvas {
    at: Vec3,
    right: Vec3,
    out: Vec3,
}

/// How much further out (m) each coat lies than the one under it.
pub(super) const COAT_M: f32 = 0.006;

impl Canvas {
    pub(super) fn new(at: [f32; 3], out: Vec3) -> Canvas {
        Canvas {
            at: at.into(),
            right: Vec3::Y.cross(out),
            out,
        }
    }

    /// The point `u` m to the right and `v` m up, on this coat.
    pub(super) fn point(self, [u, v]: [f32; 2], coat: u8) -> Vec3 {
        self.at + self.right * u + Vec3::Y * v + self.out * (COAT_M * f32::from(coat))
    }

    /// A shape that bulges outward all round, counter-clockwise.
    pub(super) fn shape(self, b: &mut Builder, coat: u8, outline: &[[f32; 2]]) {
        let points: Vec<Vec3> = outline.iter().map(|&p| self.point(p, coat)).collect();
        let fan: Vec<[usize; 3]> = (1..points.len() - 1).map(|k| [0, k, k + 1]).collect();
        b.add(&points, &fan);
    }

    pub(super) fn panel(self, b: &mut Builder, coat: u8, [u, v]: [f32; 2], [w, h]: [f32; 2]) {
        let (w, h) = (w / 2.0, h / 2.0);
        let corners = [
            [u - w, v - h],
            [u + w, v - h],
            [u + w, v + h],
            [u - w, v + h],
        ];
        self.shape(b, coat, &corners);
    }

    pub(super) fn diamond(self, b: &mut Builder, coat: u8, [u, v]: [f32; 2], [w, h]: [f32; 2]) {
        let (w, h) = (w / 2.0, h / 2.0);
        self.shape(b, coat, &[[u - w, v], [u, v - h], [u + w, v], [u, v + h]]);
    }

    /// A round patch, or the part of one from one share of a turn to another.
    pub(super) fn round(
        self,
        b: &mut Builder,
        coat: u8,
        [u, v]: [f32; 2],
        radius: f32,
        part: [f32; 2],
    ) {
        const SIDES: usize = 10;
        let turn = |k: usize| part[0] + (part[1] - part[0]) * k as f32 / SIDES as f32;
        let mut outline: Vec<[f32; 2]> = vec![[u, v]];
        outline.extend((0..=SIDES).map(|k| {
            let (s, c) = (turn(k) * std::f32::consts::TAU).sin_cos();
            [u + radius * c, v + radius * s]
        }));
        self.shape(b, coat, &outline);
    }

    /// A leaf or petal from `[u, v]`, as long and wide as `size`, leaning `turn` of a circle round
    /// from the right.
    pub(super) fn petal(
        self,
        b: &mut Builder,
        coat: u8,
        [u, v]: [f32; 2],
        size: [f32; 2],
        turn: f32,
    ) {
        let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
        let [long, wide] = size;
        let at = |a: f32, w: f32| {
            [
                u + a * long * c - w * wide * s,
                v + a * long * s + w * wide * c,
            ]
        };
        let outline = [
            at(0.0, 0.0),
            at(0.45, -0.42),
            at(0.8, -0.38),
            at(1.0, 0.0),
            at(0.8, 0.38),
            at(0.45, 0.42),
        ];
        self.shape(b, coat, &outline);
    }
}
