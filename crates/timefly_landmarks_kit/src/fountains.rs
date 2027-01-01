//! Jets of water: those that dance (the Fountains of Bellagio) and a playground's that never rest: where each nozzle stands, and the mesh
//! that `fountain.wesl` bends into water. The show itself, what each nozzle does when, is the
//! shader's.
//!
//! A jet is a ribbon from its nozzle to the end of its water's flight. Each row of the ribbon is
//! the water that left the nozzle a certain time ago, so the shader can throw it as water flies
//! and a wave of pressure climbs the jet by itself.

use crate::prelude::*;
use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, PrimitiveTopology};

/// The kinds of nozzle: Bellagio's, with how many of each there are and how high they throw
/// (<https://en.wikipedia.org/wiki/Fountains_of_Bellagio>).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Nozzle {
    /// A robot arm that sways its jet to and fro.
    Oarsman,
    MiniShooter,
    SuperShooter,
    ExtremeShooter,
    /// One hole of a play fountain's fan, which takes no part in a show: the further along its
    /// row, the further it leans.
    Fan,
}

impl Nozzle {
    /// Bellagio's.
    pub const BELLAGIO: [Nozzle; 4] = [
        Nozzle::Oarsman,
        Nozzle::MiniShooter,
        Nozzle::SuperShooter,
        Nozzle::ExtremeShooter,
    ];

    /// How many Bellagio has.
    pub const fn count(self) -> usize {
        [208, 798, 192, 16, 0][self as usize]
    }

    /// The highest its water goes (m).
    pub const fn reach_m(self) -> f32 {
        match self {
            Nozzle::Oarsman => 23.0,
            Nozzle::MiniShooter => 30.0,
            Nozzle::SuperShooter => 73.0,
            Nozzle::ExtremeShooter => 140.0,
            Nozzle::Fan => 1.9,
        }
    }

    /// The ribbon's rows: a jet that sways must bend.
    const fn rows(self) -> usize {
        match self {
            Nozzle::MiniShooter => 10,
            Nozzle::Oarsman => 26,
            Nozzle::SuperShooter => 16,
            Nozzle::ExtremeShooter => 22,
            Nozzle::Fan => 12,
        }
    }
}

/// A nozzle and what the show needs to know of its place.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Jet {
    /// The nozzle, at the water's level.
    pub foot: Vec3,
    pub nozzle: Nozzle,
    /// How far along its row it stands, 0 to 1: the show runs along the rows in waves.
    pub order: f32,
    /// The level way that it sways: a unit vector along `x` and `z`.
    pub sways: Vec2,
}

/// The jets' ribbons in one mesh. The positions span what the water can reach, so its bounds hold
/// the show; UV_0 is the side of the ribbon (-1 or 1) and how far along the water's flight (0 to
/// 1), UV_1 the nozzle's number in [`Nozzle`] and its order, and the normal's `x` and `z` the
/// way it sways.
pub fn mesh(jets: &[Jet]) -> Mesh {
    let (mut at, mut sways) = (Vec::new(), Vec::new());
    let (mut along, mut whose) = (Vec::new(), Vec::new());
    let mut triangles: Vec<u32> = Vec::new();
    for jet in jets {
        let kind = jet.nozzle as usize as f32;
        let rows = jet.nozzle.rows();
        let first = at.len() as u32;
        for row in 0..=rows {
            let t = row as f32 / rows as f32;
            for side in [-1.0, 1.0] {
                at.push((jet.foot + Vec3::Y * jet.nozzle.reach_m() * t).to_array());
                sways.push([jet.sways.x, 0.0, jet.sways.y]);
                along.push([side, t]);
                whose.push([kind, jet.order]);
            }
        }
        for row in 0..rows as u32 {
            let i = first + 2 * row;
            triangles.extend([i, i + 1, i + 3, i, i + 3, i + 2]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, sways)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, along)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, whose)
    .with_inserted_indices(Indices::U32(triangles))
}

/// `n` nozzles evenly along `line(t)`, for `t` from 0 to 1, swaying along it.
pub fn row(
    nozzle: Nozzle,
    n: usize,
    closed: bool,
    line: impl Fn(f32) -> Vec3,
) -> impl Iterator<Item = Jet> {
    let gaps = if closed { n } else { n - 1 }.max(1) as f32;
    (0..n).map(move |i| {
        let order = i as f32 / gaps;
        let way = line(order + 0.004) - line(order - 0.004);
        Jet {
            foot: line(order),
            nozzle,
            order,
            sways: way.xz().normalize_or(Vec2::X),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mesh_spans_the_highest_water_and_names_every_nozzle() {
        let jets: Vec<Jet> = Nozzle::BELLAGIO
            .into_iter()
            .flat_map(|k| row(k, 3, false, |t| Vec3::new(40.0 * t, 1.0, 0.0)))
            .collect();
        let m = mesh(&jets);
        let top = m
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .iter()
            .fold(0.0_f32, |y, p| y.max(p[1]));
        assert_eq!(top, 1.0 + Nozzle::ExtremeShooter.reach_m());
        for (i, kind) in Nozzle::BELLAGIO.into_iter().enumerate() {
            assert_eq!(kind as usize, i, "the shader's table goes by this number");
        }
        assert_eq!(Nozzle::Fan as usize, 4);
        let counts: Vec<usize> = Nozzle::BELLAGIO
            .into_iter()
            .map(|k| std::hint::black_box(k).count())
            .collect();
        assert_eq!(counts, [208, 798, 192, 16]);
        assert_eq!(counts.into_iter().sum::<usize>(), 1214);
        assert_eq!(std::hint::black_box(Nozzle::Fan).count(), 0);
        assert_eq!((jets[0].order, jets[2].order), (0.0, 1.0));
        assert_eq!(jets[1].sways, Vec2::X);
    }
}
