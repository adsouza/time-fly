//! Street signs at the corners, signs over the highways, and the awnings over tall buildings'
//! doors ([`timefly_wording::street_signs`] tells what the signs say and how they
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
use timefly_wording::street_signs::{HighwayPaint, StreetPaint, StreetVoice};

use crate::survey_types::Piece;

pub use crate::survey_types::{HighwaySign, Plate, Stand, StreetSign};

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
