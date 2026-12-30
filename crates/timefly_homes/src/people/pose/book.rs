//! The books that people read, with the covers of their region's
//! ([`timefly_core::settlement::city::books`]).

use bevy_math::{Quat, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::books::{Binding, Print, board, corners, cover};
use timefly_core::settlement::city::newspapers::opens_from_right;
use timefly_core::settlement::city::street_signs::StreetVoice;
use timefly_geom::people::{Layers, Rgb, Surface};

use super::{PAPER, Printed};

/// The boards of a book that has nothing on them.
const PLAIN: Rgb = [126, 40, 38];
const WHITE: Rgb = [255; 3];

/// A book from a shelf.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::people) struct Book {
    shelf: StreetVoice,
    cell: u8,
    binding: Binding,
}

impl Book {
    /// One that whoever has this `seed` could read in `year`.
    pub fn new(shelf: StreetVoice, year: YearCe, seed: u64) -> Option<Self> {
        Some(Self {
            shelf,
            cell: cover(shelf, year, seed)?,
            binding: Binding::of(year),
        })
    }
}

/// An open book between the hands, in their axes: its pages face the reader. What is on the front
/// of its cover is apart.
pub(super) fn draw(l: &mut Layers, rest: [Vec3; 2], book: Option<Book>) -> Option<Printed> {
    // They have it by its lower corners, clear of what is on the cover.
    let mid = rest[0].midpoint(rest[1]) + Vec3::new(0.065, 0.075, 0.0);
    // Its upper edge away from them.
    let tilt = Quat::from_rotation_z(-0.62);
    let boards = book.map_or(PLAIN, |b| board(b.shelf, b.cell, b.binding));
    let mut front = Layers::default();
    let spine = Vec3::new(0.006, 0.205, 0.014);
    l.of(boards)
        .cuboid(mid + tilt * Vec3::X * 0.0185, spine, tilt);
    for side in [-1.0_f32, 1.0] {
        // From the spine each half comes back towards them.
        let turn = tilt * Quat::from_rotation_y(-0.22 * side);
        let half = |x: f32| mid + turn * Vec3::new(x, 0.0, 0.0) + tilt * Vec3::Z * side * 0.066;
        let page = Vec3::new(0.012, 0.19, 0.13);
        l.on(Surface::Plain, PAPER).cuboid(half(-0.008), page, turn);
        let cover = Vec3::new(0.006, 0.205, 0.14);
        l.of(boards).cuboid(half(0.002), cover, turn);
        // The left hand has the front, or the right one if it opens from there.
        let Some(book) = book.filter(|b| (side > 0.0) == opens_from_right(b.shelf)) else {
            continue;
        };
        let uv = corners(book.cell);
        front.combed((Surface::Plain, WHITE), [1, 1], |across, row| {
            // As others see it: from the reader's right to their left.
            let k = [[1, 0], [2, 3]][row][usize::from(across > 0.5)];
            let y = [0.5, -0.5][row] * cover.y;
            let at = Vec3::new(0.0, y, (across - 0.5) * cover.z);
            (half(0.0055) + turn * at, uv[k].into())
        });
    }
    book.map(|book| Printed {
        print: Print::Covers(book.shelf, book.binding),
        mesh: front.mesh(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::{Mesh, VertexAttributeValues};

    #[test]
    fn an_open_book_folds_towards_its_reader() {
        let book = Book::new(StreetVoice::BritishEnglish, YearCe(1776.0), 1);
        let rest = [Vec3::new(0.36, 0.3, -0.12), Vec3::new(0.36, 0.3, 0.12)];
        let front = draw(&mut Layers::default(), rest, book).unwrap();
        let Some(VertexAttributeValues::Float32x3(at)) =
            front.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        // The upper corners: by the spine and at the outer edge.
        let mut upper: Vec<Vec3> = at.iter().map(|&p| p.into()).collect();
        upper.sort_by(|a, b| b.y.total_cmp(&a.y));
        let (a, b) = (upper[0], upper[1]);
        let (spine, edge) = if a.z.abs() < b.z.abs() {
            (a, b)
        } else {
            (b, a)
        };
        assert!(spine.z.abs() < 0.005, "{spine}");
        assert!(spine.x > edge.x + 0.01, "{spine} {edge}");
    }
}
