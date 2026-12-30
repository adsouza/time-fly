//! What people bring to a beach: towels, umbrellas and bags.
use std::f32::consts::TAU;

use bevy::prelude::*;
use timefly_geom::people::roll;
use timefly_geom::{Builder, painted_mesh, taper, vertex_colour};

type Rgb = [u8; 3];

const WHITE: Rgb = [240, 238, 230];
const POLE: Rgb = [206, 196, 176];
const BRIGHT: [Rgb; 9] = [
    [214, 56, 50],
    [36, 98, 184],
    [246, 190, 48],
    [34, 150, 142],
    [238, 122, 52],
    [228, 104, 144],
    [84, 160, 84],
    [120, 78, 160],
    [120, 182, 220],
];
/// How long and wide a towel is (m).
const TOWEL_M: Vec2 = Vec2::new(1.95, 0.84);
/// How far out an umbrella reaches, how high it is, and how far down its edge hangs (m).
const SHADE_M: f32 = 1.05;
const HIGH_M: f32 = 2.05;
const EDGE_M: f32 = 1.68;
const HEM_M: f32 = 0.13;
const PANELS: usize = 8;

/// Something on the sand, about its square's middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Prop {
    pub what: What,
    pub at: Vec3,
    /// From lying along `x` on level ground.
    pub turn: Quat,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    Towel,
    Umbrella,
    Bag,
}

impl Prop {
    fn colour(&self, salt: u64) -> Rgb {
        BRIGHT[(roll(self.seed, salt) * BRIGHT.len() as f32) as usize % BRIGHT.len()]
    }

    /// Its parts by their colours, where it is.
    fn parts(&self) -> Vec<(Builder, Rgb)> {
        let main = self.colour(1);
        let second = match self.colour(2) {
            same if same == main => WHITE,
            _ if roll(self.seed, 3) < 0.6 => WHITE,
            other => other,
        };
        let parts = match self.what {
            What::Towel => towel(main, second),
            What::Umbrella => umbrella(main, second),
            What::Bag => bag(main, second),
        };
        parts
            .into_iter()
            .map(|(shape, colour)| {
                let mut placed = Builder::default();
                placed.append_with(&shape, |p| self.at + self.turn * p);
                (placed, colour)
            })
            .collect()
    }
}

/// A towel with a band across either end.
fn towel(main: Rgb, band: Rgb) -> Vec<(Builder, Rgb)> {
    let mut parts = [Builder::default(), Builder::default()];
    let half = 0.5 * TOWEL_M;
    let ends = [
        -half.x,
        -0.8 * half.x,
        -0.64 * half.x,
        0.64 * half.x,
        0.8 * half.x,
        half.x,
    ];
    for (k, pair) in ends.windows(2).enumerate() {
        let size = Vec3::new(pair[1] - pair[0], 0.024, TOWEL_M.y);
        let middle = Vec3::new(0.5 * (pair[0] + pair[1]), 0.0, 0.0);
        parts[k % 2].cuboid(middle, size, Quat::IDENTITY);
    }
    let [cloth, bands] = parts;
    vec![(cloth, main), (bands, band)]
}

/// An umbrella in panels of two colours, its foot in the sand.
fn umbrella(main: Rgb, second: Rgb) -> Vec<(Builder, Rgb)> {
    let mut pole = Builder::default();
    taper(
        &mut pole,
        Vec3::NEG_Y * 0.3,
        Vec3::Y * (HIGH_M + 0.09),
        0.021,
        0.016,
    );
    let mut panels = [Builder::default(), Builder::default()];
    let top = Vec3::Y * HIGH_M;
    for k in 0..PANELS {
        let rim = |k: usize, out: f32, y: f32| {
            let (s, c) = (TAU * k as f32 / PANELS as f32).sin_cos();
            Vec3::new(out * c, y, out * s)
        };
        // It sags between the top and the edge.
        let (out, y) = (0.55 * SHADE_M, EDGE_M + 0.58 * (HIGH_M - EDGE_M));
        let [a, b] = [k, k + 1].map(|k| rim(k, out, y));
        let [c, d] = [k, k + 1].map(|k| rim(k, SHADE_M, EDGE_M));
        let [e, f] = [k, k + 1].map(|k| rim(k, 0.99 * SHADE_M, EDGE_M - HEM_M));
        panels[k % 2].add(
            &[top, a, b, c, d, e, f],
            &[[0, 2, 1], [1, 2, 4], [1, 4, 3], [3, 4, 6], [3, 6, 5]],
        );
    }
    let [a, b] = panels;
    vec![(pole, POLE), (a, main), (b, second)]
}

/// A bag with two handles.
fn bag(main: Rgb, second: Rgb) -> Vec<(Builder, Rgb)> {
    let mut sack = Builder::default();
    sack.cuboid(Vec3::Y * 0.15, Vec3::new(0.44, 0.3, 0.19), Quat::IDENTITY);
    let mut handles = Builder::default();
    for side in [-1.0, 1.0] {
        let z = 0.1 * side;
        let up = [[-0.12, 0.22], [-0.1, 0.4], [0.1, 0.4], [0.12, 0.22]];
        for ends in up.windows(2) {
            let [a, b] = [ends[0], ends[1]].map(|[x, y]| Vec3::new(x, y, z));
            handles.prism(a, b, 0.012);
        }
    }
    vec![(sack, main), (handles, second)]
}

/// All of `props` in one.
pub(super) fn mesh(props: &[Prop]) -> Option<Mesh> {
    let (mut positions, mut normals, mut colours) = (vec![], vec![], vec![]);
    for (shape, colour) in props.iter().flat_map(Prop::parts) {
        let colour = vertex_colour(colour);
        for corners in shape.faces() {
            let [a, b, c] = corners;
            let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
            for p in corners {
                positions.push(p.to_array());
                normals.push(normal.to_array());
                colours.push(colour);
            }
        }
    }
    (!positions.is_empty()).then(|| painted_mesh(positions, normals, colours))
}
