//! The tunnel round a train that the fly rides, between the stations: a length of it, to be set one
//! after another, and the wall round its mouths. It is dark but for a lamp on each length.

use bevy_math::Vec3;
use bevy_mesh::Mesh;

use super::super::interior::Light;
use super::super::paint::{ALL, Colour, Paint, dim, rgb};

/// The length (m) of a piece.
pub const TUBE_M: f64 = 12.0;
/// How far its walls stand from the middle of the track, and its floor and roof from the top of
/// the rails (m): clear of the widest car.
const HALF_M: f32 = 2.35;
const BED_M: f32 = -0.35;
const TOP_M: f32 = 4.1;
/// How far (m) the wall round a mouth reaches.
const ROUND_M: f32 = 14.0;

/// The models of a tunnel. `x` runs along it, from the middle of the piece, at the height of the
/// rails' top.
pub struct Tunnel {
    pub piece: Mesh,
    /// Its lamps, as bright as they are.
    pub lamps: Mesh,
    /// The wall round a mouth, seen from both sides.
    pub mouth: Mesh,
}

pub fn tunnel() -> Tunnel {
    let mut piece = Paint::default();
    let half = TUBE_M as f32 / 2.0;
    // The lamp is in the middle, on the right: the walls are lightest beside it.
    let steps = 8;
    let light = |x: f32, near: f32| Light::TUNNEL * (0.35 + near * (-(x / 2.2).powi(2)).exp());
    for i in 0..steps {
        let [a, b] = [i, i + 1].map(|k| half * (2.0 * k as f32 / steps as f32 - 1.0));
        for (z, near) in [(HALF_M, 2.6), (-HALF_M, 1.3)] {
            for (low, high, wall) in [
                (BED_M, 1.4, 0x4a4843),
                (1.4, 2.9, 0x5a5751),
                (2.9, TOP_M, 0x4a4843),
            ] {
                let c = |x| dim(rgb(wall), light(x, near));
                shaded(
                    &mut piece,
                    [[a, low, z], [b, low, z], [b, high, z], [a, high, z]],
                    [c(a), c(b), c(b), c(a)],
                    Vec3::NEG_Z * z,
                );
            }
        }
        for (y, towards, colour, near) in [
            (BED_M, Vec3::Y, 0x4b463e, 0.9),
            (TOP_M, Vec3::NEG_Y, 0x4a4843, 0.7),
        ] {
            let c = |x| dim(rgb(colour), light(x, near));
            shaded(
                &mut piece,
                [
                    [a, y, -HALF_M],
                    [b, y, -HALF_M],
                    [b, y, HALF_M],
                    [a, y, HALF_M],
                ],
                [c(a), c(b), c(b), c(a)],
                towards,
            );
        }
    }
    // A rib, and a pipe along each side.
    for z in [HALF_M, -HALF_M] {
        let inside = z - z.signum() * 0.08;
        let middle = (BED_M + TOP_M) / 2.0;
        piece.block(
            Vec3::new(-half, middle, inside),
            Vec3::X,
            Vec3::new(0.14, (TOP_M - BED_M) / 2.0, 0.08),
            dim(rgb(0x3b3a36), Light::TUNNEL * 0.5),
            ALL,
        );
        piece.block(
            Vec3::new(0.0, 0.9, inside),
            Vec3::X,
            Vec3::new(half, 0.05, 0.05),
            dim(rgb(0x6b6860), Light::TUNNEL * 0.6),
            ALL,
        );
    }
    let mut lamps = Paint::default();
    lamps.block(
        Vec3::new(0.0, 2.15, HALF_M - 0.08),
        Vec3::X,
        Vec3::new(0.12, 0.09, 0.07),
        rgb(0xffe2a8),
        ALL,
    );
    let mut mouth = Paint::default();
    let (low, high) = (BED_M, TOP_M);
    let far = ROUND_M;
    for towards in [Vec3::X, Vec3::NEG_X] {
        for [z0, z1, y0, y1] in [
            [-far, -HALF_M, low - far, high + far],
            [HALF_M, far, low - far, high + far],
            [-HALF_M, HALF_M, high, high + far],
            [-HALF_M, HALF_M, low - far, low],
        ] {
            let q = [[y0, z0], [y0, z1], [y1, z1], [y1, z0]].map(|[y, z]| Vec3::new(0.0, y, z));
            mouth.quad(q, dim(rgb(0x4a4843), Light::TUNNEL * 0.4), towards);
        }
    }
    Tunnel {
        piece: piece.mesh(),
        lamps: lamps.mesh(),
        mouth: mouth.mesh(),
    }
}

fn shaded(paint: &mut Paint, corners: [[f32; 3]; 4], colours: [Colour; 4], towards: Vec3) {
    let corner = |i: usize| (Vec3::from(corners[i]), colours[i], bevy_math::Vec2::ZERO);
    paint.face(&[0, 1, 2, 3].map(corner), towards);
}

#[cfg(test)]
mod tests {
    use super::super::shape::Shape;
    use super::*;
    use timefly_core::transport::subway::trains::{FLOOR_M, Stock};

    #[test]
    fn a_train_fits_in_it() {
        for stock in Stock::ALL {
            let widest = Shape::of(stock).side_m + 0.3;
            // Its ends swing out a little where the tunnel bends.
            assert!(widest < HALF_M - 0.3, "{stock:?}");
        }
        assert!(FLOOR_M as f32 + 2.7 < TOP_M);
        let tunnel = tunnel();
        assert!(tunnel.piece.count_vertices() < 700);
    }
}
