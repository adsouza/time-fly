//! Street signs at the corners, signs over the highways, and the awnings over tall buildings'
//! doors ([`timefly_core::settlement::city::street_signs`] tells what the signs say and how they
//! look).
//!
//! A tile's streets are named as its roads are laid ([`names`]) and their crossings noted in the
//! survey ([`corners`]); the signs go up once every building stands ([`crate::tiles::TileJob`]),
//! as many countries hang theirs on the corner houses. Highway signs wait for the road surfaces
//! they stand on ([`highways`]). [`faces`] builds the lettered meshes, one for each texture.

pub mod canopies;
pub mod corners;
pub mod faces;
pub mod highways;
mod names;
pub(crate) mod seat;
pub mod walls;

use bevy_math::{DVec2, Vec3};
use timefly_core::settlement::city::street_signs::{HighwayPaint, StreetPaint, StreetVoice};

use crate::street_detail::Piece;

/// A sign's plate: which way it faces (yaw), its middle's height over the sign's foot (m), what
/// it says and its paint; a `finger` ends in a point.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Plate {
    pub facing: f32,
    pub up: f32,
    pub cell: u8,
    pub paint: StreetPaint,
    pub finger: bool,
}

/// What holds a street sign.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stand {
    /// A post, its plates lettered on both sides.
    Post,
    /// Two short legs.
    Board,
    /// A house's wall.
    Wall,
}

/// A street sign with its foot (or its place on the wall) at `at`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StreetSign {
    pub at: Vec3,
    pub stand: Stand,
    pub plates: Vec<Plate>,
    pub voice: StreetVoice,
}

/// A sign on a beam across a highway: `at` is the middle of the road under it, `facing` the
/// yaw toward the traffic it is read by, `legs` how far (m) out from the middle its legs stand
/// on the reader's right and left, where they do, and how far (m) below the road their feet are.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HighwaySign {
    pub at: Vec3,
    pub facing: f32,
    pub legs: [Option<[f32; 2]>; 2],
    pub cell: u8,
    pub voice: StreetVoice,
    pub paint: HighwayPaint,
}

/// An awning of every make and a sign of each kind: all the colours they come in.
pub fn one_of_each() -> Vec<Piece> {
    let street = Piece::StreetSign(StreetSign {
        at: Vec3::ZERO,
        stand: Stand::Post,
        plates: vec![Plate {
            facing: 0.0,
            up: 3.0,
            cell: 0,
            paint: StreetPaint::Green,
            finger: false,
        }],
        voice: StreetVoice::WorldEnglish,
    });
    let highway = Piece::HighwaySign(HighwaySign {
        at: Vec3::ZERO,
        facing: 0.0,
        legs: [Some([7.0, 0.3]); 2],
        cell: 0,
        voice: StreetVoice::WorldEnglish,
        paint: HighwayPaint::Green,
    });
    let awnings = canopies::Make::all().map(|make| {
        Piece::Canopy(canopies::Canopy {
            at: Vec3::ZERO,
            facing: 0.0,
            width: 3.0,
            depth: 2.0,
            make,
        })
    });
    awnings.chain([street, highway]).collect()
}

fn flat(p: Vec3) -> DVec2 {
    DVec2::new(f64::from(p.x), f64::from(p.z))
}

/// A well-mixed number for the spot `p` (to the metre), the same on every run.
pub(crate) fn dice(p: DVec2, salt: u64) -> u64 {
    let q = p.round().as_i64vec2();
    let mut h = (q.x as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((q.y as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(salt.wrapping_mul(0x94D0_49BB_1331_11EB));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}
