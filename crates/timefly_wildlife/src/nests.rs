//! The stick nests in the treetops (Tony, 2026-12-29): eagles' and hawks' in tall trees and crows'
//! in the cities'. A nest is one mesh with its colours in the vertices; its origin is the middle of
//! its rim, and it goes down from there.
//!
//! From sources: a bald eagle's nest is 5 to 6 feet across and 2 to 4 feet deep, of woven sticks
//! with grass and moss between them, near the trunk of a tall sturdy tree, high up but below its
//! top (Cornell Lab, All About Birds, "Bald Eagle"), and always near water (American Eagle
//! Foundation, "Bald Eagle Nests"); an American crow's is about 41 cm across and 24 cm deep, of
//! sticks, lined with bark, fur and grass (Birdfact, "Crow Nesting"). In Vienna, 96 crows' nests
//! stood in 1.62 km² in 2001, 40 of them in use, 16 m up on average (Egretta 45, 2002). That a
//! hawk's nest is two thirds of an eagle's, how near "near water" is, and how many nests there are
//! in a forest are estimates.

use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use std::f32::consts::TAU;
use timefly_geom::{Builder, oval, shaded_mesh_in, taper};

type Rgb = [u8; 3];

/// Whose nest it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nest {
    Eagle,
    /// A hawk's, or another large raptor's.
    Hawk,
    Crow,
}

/// A bald eagle nests within this distance (m) of water.
pub const NEAR_WATER_M: f64 = 2_000.0;
/// Crows' nests are this far (m) apart at least: some 60 to a square kilometre of trees.
pub const CROWS_APART_M: f64 = 110.0;
/// How many (0 to 1) of the crows' nests are in use.
pub const CROWS_AT_HOME: f32 = 0.42;

/// What a nest is built like (m).
struct Make {
    across: f32,
    deep: f32,
    /// The cup's width and depth.
    cup: [f32; 2],
    /// How many sticks show, and how thick and long they are.
    sticks: usize,
    thick: f32,
    long: f32,
    lining: Rgb,
    eggs: usize,
    /// An egg's half-width and half-length.
    egg: [f32; 2],
    shell: Rgb,
}

/// The sticks' colours: weathered grey ones on brown.
const STICKS: [Rgb; 4] = [
    [122, 99, 74],
    [146, 128, 104],
    [94, 72, 52],
    [164, 150, 128],
];
/// Between the sticks it is dark.
const CORE: Rgb = [62, 47, 35];

impl Nest {
    pub const ALL: [Self; 3] = [Self::Eagle, Self::Hawk, Self::Crow];

    /// How wide (m) it is.
    pub fn across_m(self) -> f32 {
        self.make().across
    }

    /// How deep (m) it is, from its rim to its foot.
    pub fn deep_m(self) -> f32 {
        self.make().deep
    }

    /// How far (m) under the rim its cup's floor is.
    pub fn cup_m(self) -> f32 {
        self.make().cup[1]
    }

    fn make(self) -> Make {
        const GRASS: Rgb = [178, 160, 106];
        match self {
            Self::Eagle => Make {
                across: 1.8,
                deep: 0.9,
                cup: [0.8, 0.1],
                sticks: 280,
                thick: 0.0145,
                long: 0.95,
                lining: GRASS,
                eggs: 2,
                egg: [0.028, 0.037],
                shell: [232, 228, 216],
            },
            Self::Hawk => Make {
                across: 1.2,
                deep: 0.55,
                cup: [0.5, 0.08],
                sticks: 190,
                thick: 0.0105,
                long: 0.6,
                lining: [122, 134, 82],
                eggs: 2,
                egg: [0.023, 0.029],
                shell: [226, 216, 198],
            },
            Self::Crow => Make {
                across: 0.46,
                deep: 0.24,
                cup: [0.2, 0.08],
                sticks: 130,
                thick: 0.0045,
                long: 0.26,
                lining: [140, 112, 78],
                eggs: 4,
                egg: [0.0145, 0.02],
                shell: [138, 170, 152],
            },
        }
    }

    /// Its mesh, with eggs in it while it is `in_use`.
    pub fn model(self, in_use: bool) -> Mesh {
        let make = self.make();
        let half = make.across / 2.0;
        // Its wall from the foot up over the rim, then the cup from the rim in.
        let wall = [
            [0.0, -1.0],
            [0.42, -0.94],
            [0.72, -0.62],
            [0.88, -0.28],
            [0.86, -0.04],
        ];
        let wall = wall.map(|[r, y]| [r * half, y * make.deep]);
        let [wide, floor] = [make.cup[0] / 2.0, make.cup[1]];
        let rim = wall[4];
        let cup = [
            rim,
            [wide, -0.3 * floor],
            [0.62 * wide, -0.85 * floor],
            [0.0, -floor],
        ];
        let mut core = Builder::default();
        turned(&mut core, &wall);
        let mut lining = Builder::default();
        turned(&mut lining, &cup);
        let mut sticks: [Builder; STICKS.len()] = Default::default();
        for i in 0..make.sticks {
            let dice = |salt: u32| dice(i as u32, salt);
            let round = TAU * (i as f32 * 0.618_034 + 0.1 * dice(1)).fract();
            // More of them toward the rim, some on top of it.
            let up = (i as f32 + 0.5) / make.sticks as f32;
            let y = -make.deep * (1.0 - up).powf(1.4) + 0.05 * half * up;
            let out = Quat::from_rotation_y(-round) * Vec3::X;
            let along = Quat::from_rotation_y(-round) * Vec3::Z;
            let on = wall_at(&wall, y) * (1.02 - 0.22 * up.powi(6) * dice(2));
            // It lies along the wall, askew and with an end out.
            let askew = 0.9 * (dice(3) - 0.5);
            let tilt = 0.7 * (dice(4) - 0.5) * (1.0 - 0.75 * up);
            let way = (along + out * askew + Vec3::Y * tilt).normalize();
            let long = make.long * (0.6 + 0.6 * dice(5));
            let middle = out * on + Vec3::Y * y;
            let thick = make.thick * (0.6 + 0.8 * dice(6));
            let ends = [middle - way * long * 0.5, middle + way * long * 0.5];
            sticks[i % STICKS.len()].prism(ends[0], ends[1], thick);
        }
        let mut eggs = Builder::default();
        for i in 0..make.eggs * usize::from(in_use) {
            let round = TAU * i as f32 / make.eggs as f32 + 0.4;
            let away = make.egg[1] * if make.eggs > 2 { 1.15 } else { 0.9 };
            let at = Quat::from_rotation_y(round) * Vec3::X * away;
            let lies = Vec3::Y * (make.egg[0] * 0.8 - floor);
            let radii = Vec3::new(make.egg[1], make.egg[0], make.egg[0]);
            oval(&mut eggs, at + lies, radii);
        }
        let mut layers = vec![(core, CORE), (lining, make.lining), (eggs, make.shell)];
        layers.extend(sticks.into_iter().zip(STICKS));
        // It is shaded from its foot up.
        let foot = Vec3::Y * make.deep;
        for (part, _) in &mut layers {
            let mut raised = Builder::default();
            raised.append_shifted(part, foot);
            *part = raised;
        }
        shaded_mesh_in(&layers, make.deep).translated_by(-foot)
    }
}

/// The top of the bough that holds a crow's nest: a fork of three, 1 high up to where it meets the
/// nest at its origin, to be stretched down to the tree's wood. It meets the nest [`HELD`] of the
/// way down that.
pub fn fork() -> Mesh {
    const BARK: Rgb = [92, 74, 57];
    let mut b = Builder::default();
    let crotch = Vec3::new(0.0, -0.45, 0.0);
    taper(&mut b, crotch - Vec3::Y * 0.55, crotch, 0.026, 0.02);
    for k in 0..3 {
        let round = Quat::from_rotation_y(TAU * k as f32 / 3.0 + 0.5);
        let out = 0.62 * Nest::Crow.across_m() / 2.0;
        let bend = round * Vec3::new(0.7 * out, -0.2, 0.0);
        taper(&mut b, crotch, bend, 0.016, 0.012);
        taper(&mut b, bend, round * Vec3::X * out, 0.012, 0.007);
    }
    shaded_mesh_in(&[(b, BARK)], 1.0)
}

/// How far down a crow's nest its bough's prongs reach, of its depth.
pub const HELD: f32 = 0.7;

/// A number (0 to 1) of stick `i`'s own.
fn dice(i: u32, salt: u32) -> f32 {
    let x = (i ^ salt.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b);
    let x = (x ^ x >> 13).wrapping_mul(0xc2b2_ae35);
    (x ^ x >> 16) as f32 / u32::MAX as f32
}

/// How far out a wall of `[radius, height]`s going up is at `y`.
fn wall_at(wall: &[[f32; 2]], y: f32) -> f32 {
    let step = wall.windows(2).find(|w| y <= w[1][1]);
    step.map_or(wall[wall.len() - 1][0], |w| {
        let [[r0, y0], [r1, y1]] = [w[0], w[1]];
        r0 + (r1 - r0) * ((y - y0) / (y1 - y0)).clamp(0.0, 1.0)
    })
}

/// `outline`'s `[radius, height]`s turned about the Y axis, out to the side it goes up on.
fn turned(b: &mut Builder, outline: &[[f32; 2]]) {
    const SIDES: usize = 14;
    let points: Vec<Vec3> = outline
        .iter()
        .flat_map(|[r, y]| {
            (0..SIDES).map(move |k| {
                let (s, c) = (TAU * k as f32 / SIDES as f32).sin_cos();
                Vec3::new(r * c, *y, r * s)
            })
        })
        .collect();
    let mut faces = Vec::new();
    for ring in 0..outline.len() - 1 {
        for k in 0..SIDES {
            let next = (k + 1) % SIDES;
            let [a, b] = [ring * SIDES + k, ring * SIDES + next];
            let [c, d] = [a + SIDES, b + SIDES];
            if outline[ring][0] > 0.0 {
                faces.push([a, c, b]);
            }
            if outline[ring + 1][0] > 0.0 {
                faces.push([b, c, d]);
            }
        }
    }
    b.add(&points, &faces);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_nest_is_as_wide_and_deep_as_its_birds_build_it() {
        for nest in Nest::ALL {
            let mesh = nest.model(true);
            let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let at = at.as_float3().unwrap();
            let out = |p: &[f32; 3]| p[0].hypot(p[2]);
            // Most of it is within its width; the ends of sticks stand out.
            let within = at.iter().filter(|p| out(p) < 0.55 * nest.across_m());
            let share = within.count() as f32 / at.len() as f32;
            assert!((0.5..0.98).contains(&share), "{nest:?} {share}");
            let far = at.iter().map(out).fold(0.0, f32::max);
            assert!(far < 0.9 * nest.across_m(), "{nest:?} {far}");
            let low = at.iter().map(|p| p[1]).fold(0.0, f32::min);
            assert!(low > -1.35 * nest.deep_m(), "{nest:?} {low}");
            let high = at.iter().map(|p| p[1]).fold(0.0, f32::max);
            assert!(high < 0.15 * nest.across_m(), "{nest:?} {high}");
            assert!(at.len() / 3 < 8_000, "{nest:?} {}", at.len() / 3);
            assert!(nest.model(false).count_vertices() < at.len());
        }
        let [eagle, hawk, crow] = Nest::ALL.map(Nest::across_m);
        assert!((1.5..=1.9).contains(&eagle) && hawk < eagle && (0.4..=0.5).contains(&crow));
    }

    #[test]
    fn its_cup_faces_up_and_its_wall_out() {
        let mut b = Builder::default();
        turned(&mut b, &[[0.5, 0.0], [0.0, -0.2]]);
        let up = shaded_mesh_in(&[(b, CORE)], 1.0);
        let normals = up.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        assert!(normals.as_float3().unwrap().iter().all(|n| n[1] > 0.5));
        let mut b = Builder::default();
        turned(&mut b, &[[0.5, -1.0], [0.6, 0.0]]);
        let out = shaded_mesh_in(&[(b, CORE)], 1.0);
        let at = out.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let normals = out.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        let pairs = at
            .as_float3()
            .unwrap()
            .iter()
            .zip(normals.as_float3().unwrap());
        for (p, n) in pairs {
            assert!(p[0] * n[0] + p[2] * n[2] > 0.0);
        }
    }
}
