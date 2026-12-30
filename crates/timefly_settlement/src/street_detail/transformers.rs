//! The transformers that hang on a quarter of the utility poles, each with Megawatt Mogul's logo
//! on it up and down the street.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use bevy_math::{DVec2, Vec3};
use bevy_mesh::Mesh;
use timefly_geom::Builder;

use super::{Piece, hash_at, heading, turn};
use crate::street_signs::faces::{Faces, WHOLE};

/// Its pale grey paint, which the dark logo shows on.
const PAINT: [u8; 3] = [164, 170, 168];
const SALT_TRANSFORMER: u32 = 0x7A45_0001;
/// The share of the poles that have one.
const SHARE: f64 = 0.25;
/// Its radius and height (m), and how far (m) its middle is out from the pole's and down from the
/// pole's top.
const RADIUS_M: f32 = 0.22;
const TALL_M: f32 = 0.75;
const OUT_M: f32 = 0.32;
const DOWN_M: f32 = 2.3;
/// It is this many flat sides round. A logo goes round this many of them, and stands off them by
/// so much (m).
const SIDES: usize = 12;
const LOGO_SIDES: usize = 4;
const LOGO_OFF_M: f32 = 0.008;

/// The middle of the transformer on the pole at `at`, whose top is `height` over it, if it has one.
fn middle(at: Vec3, crossarm: f32, height: f32) -> Option<Vec3> {
    let p = DVec2::new(at.x.into(), at.z.into());
    (hash_at(p, SALT_TRANSFORMER) < SHARE)
        .then(|| at + Vec3::Y * (height - DOWN_M) + heading(crossarm) * OUT_M)
}

/// The way from the middle to the `k`th edge between its sides. Edge 0 looks along the crossarm.
fn edge(crossarm: f32, k: usize) -> Vec3 {
    heading(crossarm - TAU * k as f32 / SIDES as f32)
}

/// Hangs one on the pole, if it has one.
pub(super) fn transformer_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    crossarm: f32,
    height: f32,
) {
    let Some(middle) = middle(at, crossarm, height) else {
        return;
    };
    let up = Vec3::Y * TALL_M * 0.5;
    let mut points = vec![middle - up, middle + up];
    for k in 0..SIDES {
        let rim = middle + edge(crossarm, k) * RADIUS_M;
        points.extend([rim - up, rim + up]);
    }
    let mut faces = Vec::new();
    for k in 0..SIDES {
        let (low, next) = (2 + 2 * k, 2 + 2 * ((k + 1) % SIDES));
        let (high, next_high) = (low + 1, next + 1);
        faces.extend([
            [low, high, next_high],
            [low, next_high, next],
            [0, low, next],
            [1, next_high, high],
        ]);
    }
    out.entry(PAINT).or_default().add(&points, &faces);
}

/// The middles of the transformers among a chunk's `pieces`, from the chunk's middle `origin`, and
/// the ways (yaw) that the two logos on each look.
pub fn transformers(pieces: &[Piece], origin: DVec2) -> impl Iterator<Item = (Vec3, [f32; 2])> {
    let o = Vec3::new(origin.x as f32, 0.0, origin.y as f32);
    pieces.iter().filter_map(move |piece| match piece {
        Piece::UtilityPole {
            at,
            crossarm,
            height,
            ..
        } => {
            let middle = middle(*at - o, *crossarm, *height)?;
            Some((middle, [FRAC_PI_2, -FRAC_PI_2].map(|side| crossarm + side)))
        }
        _ => None,
    })
}

/// The logos on the transformers among `pieces`, if there are any.
pub fn transformer_logos(pieces: &[Piece], origin: DVec2) -> Option<Mesh> {
    let mut hung = transformers(pieces, origin).peekable();
    hung.peek()?;
    let mut faces = Faces::default();
    for (middle, ways) in hung {
        for facing in ways {
            put_logo(&mut faces, middle, facing);
        }
    }
    Some(faces.mesh())
}

/// A logo as wide as high, bent round the side of a transformer that looks to `facing`.
fn put_logo(faces: &mut Faces, middle: Vec3, facing: f32) {
    let radius = RADIUS_M + LOGO_OFF_M;
    let side = 2.0 * radius * (TAU / SIDES as f32 * 0.5).sin();
    let up = Vec3::Y * side * LOGO_SIDES as f32 * 0.5;
    let ([left, top], [right, foot]) = WHOLE;
    // From the reader's left to right.
    let rim = |k: usize| {
        let turned = (k as f32 - LOGO_SIDES as f32 * 0.5) * TAU / SIDES as f32;
        middle + turn(facing + turned) * Vec3::X * radius
    };
    let across = |k: usize| left + (right - left) * k as f32 / LOGO_SIDES as f32;
    for k in 0..LOGO_SIDES {
        let (a, b) = (rim(k), rim(k + 1));
        let out = (b - a).cross(Vec3::Y).normalize();
        let uv = ([across(k), top], [across(k + 1), foot]);
        faces.quad([a + up, b + up, b - up, a - up], out, uv);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poles() -> Vec<Piece> {
        (0..40)
            .map(|k| Piece::UtilityPole {
                at: Vec3::new(1_000.0 + 38.0 * k as f32, 12.0, 500.0),
                crossarm: 0.3 * k as f32,
                height: 8.8,
                concrete: false,
            })
            .collect()
    }

    /// Every transformer has its two logos, on it and readable from outside, and no other pole has.
    #[test]
    fn every_transformer_has_a_logo_on_both_sides() {
        let origin = DVec2::new(900.0, 480.0);
        let o = Vec3::new(900.0, 0.0, 480.0);
        let mut middles = Vec::new();
        for piece in poles() {
            let Piece::UtilityPole {
                at,
                crossarm,
                height,
                ..
            } = piece
            else {
                unreachable!()
            };
            let mut model = HashMap::new();
            transformer_model(&mut model, at - o, crossarm, height);
            let logos = transformer_logos(&[piece], origin);
            assert_eq!(model.is_empty(), logos.is_none());
            let Some(logos) = logos else {
                continue;
            };
            let middle = middle(at - o, crossarm, height).unwrap();
            middles.push(middle);
            for [a, b, c] in model[&PAINT].faces() {
                let out = (b - a).cross(c - a);
                assert!(out.dot((a + b + c) / 3.0 - middle) > 0.0);
            }
            let read = |id| logos.attribute(id).unwrap().as_float3().unwrap().to_vec();
            let at = read(Mesh::ATTRIBUTE_POSITION);
            let out = read(Mesh::ATTRIBUTE_NORMAL);
            assert_eq!(at.len(), 2 * LOGO_SIDES * 4);
            for (p, n) in at.iter().zip(&out) {
                let from = Vec3::from(*p) - middle;
                assert!(from.y.abs() < TALL_M * 0.5);
                let (round, n) = (from.with_y(0.0), Vec3::from(*n));
                assert!((round.length() - RADIUS_M - LOGO_OFF_M).abs() < 1e-3);
                assert!(round.normalize().dot(n) > 0.9);
                // Clear of the pole.
                assert!((round + heading(crossarm) * OUT_M).length() > 0.13);
            }
        }
        assert!((4..=18).contains(&middles.len()), "{}", middles.len());
        assert!(transformer_logos(&[], origin).is_none());
    }
}
