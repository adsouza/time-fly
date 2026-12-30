//! The newspapers that some read instead of a book.

use bevy_math::Vec3;
use bevy_mesh::Mesh;
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::newspapers::{corners, edition, opens_from_right};
use timefly_core::settlement::city::street_signs::StreetVoice;
use timefly_geom::newspaper::{Newspaper, Piece, Words};
use timefly_geom::people::{Layers, Rgb, Surface, roll};

/// The paper someone reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::people) struct News {
    pub press: StreetVoice,
    pub year: YearCe,
    pub tabloid: bool,
}

/// The names and headlines of a paper, on their press's sheet
/// ([`timefly_core::settlement::city::newspapers`]).
#[derive(Clone, Debug)]
pub struct Headlines {
    pub press: StreetVoice,
    pub mesh: Mesh,
}

/// How high the fold is over their hips, and how far before them (m).
const UP_M: f32 = 0.4;
const AHEAD_M: f32 = 0.33;

impl News {
    /// Where the hands hold it, from the hips.
    pub fn hands(self) -> [Vec3; 2] {
        let (x, y, z) = if self.tabloid {
            (AHEAD_M - 0.09, UP_M - 0.01, 0.23)
        } else {
            (AHEAD_M - 0.1, UP_M, 0.31)
        };
        [-z, z].map(|z| Vec3::new(x, y, z))
    }

    /// The paper of the reader with this `seed`, whose hips are there, but for its words, which
    /// are apart.
    pub fn draw(self, l: &mut Layers, hips: Vec3, seed: u64) -> Headlines {
        let held = Newspaper {
            tabloid: self.tabloid,
            spine: hips + Vec3::new(AHEAD_M, UP_M, 0.0),
            fold: 0.42,
            lean: 0.22,
            from_right: opens_from_right(self.press),
            pick: (16.0 * roll(seed, 84)) as usize,
        };
        let (plain, words) = held.draw();
        for piece in &plain {
            // Round from the upper left corner by the lower ones.
            l.on(Surface::Plain, shaded(piece))
                .add(&piece.corners, &[[0, 3, 2], [0, 2, 1]]);
        }
        let paper = edition(self.press, self.year, self.tabloid, seed);
        let mut print = Layers::default();
        for (which, piece) in &words {
            let uv = corners(match which {
                Words::Name => paper.name,
                Words::Front => paper.front,
                Words::Inside => paper.inside,
            });
            // The sheet is white, so that it takes the paper's colour.
            let paint = (Surface::Plain, shaded(piece));
            print.combed(paint, [1, 1], |across, row| {
                // From the reader's right to their left.
                let k = [[1, 0], [2, 3]][row][usize::from(across > 0.5)];
                (piece.corners[k], uv[k].into())
            });
        }
        Headlines {
            press: self.press,
            mesh: print.mesh(),
        }
    }
}

/// The colour of a piece in its light, which is linear.
fn shaded(piece: &Piece) -> Rgb {
    let by = piece.light.powf(1.0 / 2.2);
    piece.colour.map(|c| (f32::from(c) * by).round() as u8)
}
