//! Paintings on a building's walls and vaults, shown from photographs of the real ones, and the
//! Guggenheim's show of parodies ([`super::guggenheim_pictures`]), and on the walls of royal tombs,
//! drawn for the game.
//!
//! A landmark's colours are generated, with no image files (O16). Frescoes are the exception
//! (Tony's ruling, 2026-12-22): a [`Painting`] names a [`PICTURES`] entry and carries the surface
//! it is painted on. It hangs a hair in front of the plaster, so the building stands complete
//! while its pictures load, and only a building's close-up model has any.

use crate::prelude::*;
use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, PrimitiveTopology};

use super::models::Model;

/// Every picture the models hang: the files `landmarks/paintings/<name>.fresco.jpg` of the
/// shell's assets, each with its source and licence in `data/landmarks/paintings.json`.
pub const PICTURES: [&str; 114] = [
    "sistine-ceiling",
    "sistine-judgment",
    "sistine-moses-1",
    "sistine-moses-2",
    "sistine-moses-3",
    "sistine-moses-4",
    "sistine-moses-5",
    "sistine-moses-6",
    "sistine-christ-1",
    "sistine-christ-2",
    "sistine-christ-3",
    "sistine-christ-4",
    "sistine-christ-5",
    "sistine-christ-6",
    "sistine-resurrection",
    "sistine-body-of-moses",
    "parody-arnolfini",
    "parody-ermine",
    "parody-vitruvian",
    "parody-self-portrait-28",
    "parody-mona-lisa",
    "parody-creation",
    "parody-henry-viii",
    "parody-vertumnus",
    "parody-basket",
    "parody-cavalier",
    "parody-night-watch",
    "parody-meninas",
    "parody-milkmaid",
    "parody-pearl-earring",
    "parody-napoleon",
    "parody-wanderer",
    "parody-great-wave",
    "parody-washington",
    "parody-horse-fair",
    "parody-gleaners",
    "parody-whistlers-mother",
    "parody-sunrise",
    "parody-boating",
    "parody-dance-class",
    "parody-folies-bergere",
    "parody-madame-x",
    "parody-grande-jatte",
    "parody-sunflowers",
    "parody-bandaged-ear",
    "parody-starry-night",
    "parody-card-players",
    "parody-scream",
    "parody-chat-noir",
    "parody-adele",
    "parody-kiss",
    "parody-dance",
    "parody-malevich",
    "parody-kandinsky",
    "parody-mondrian",
    "parody-american-gothic",
    "tate-cholmondeley-ladies",
    "tate-hogarth",
    "tate-hay-wain",
    "tate-temeraire",
    "tate-carnation-lily",
    "tate-lady-of-shalott",
    "tate-surprised",
    "tate-blue-horse",
    "tate-discs",
    "tate-sunblind",
    "tate-architectonic",
    "tate-red-wedge",
    "tate-hebuterne",
    "tate-senecio",
    "moma-feneon",
    "moma-sleeping-fly",
    "moma-dream",
    "moma-berlin-street",
    "moma-fluttering-machine",
    "moma-water-lilies",
    "nefertari-senet",
    "nefertari-osiris-kiosk",
    "nefertari-mummy",
    "nefertari-cow",
    "nefertari-osiris",
    "nefertari-anubis",
    "nefertari-serket",
    "nefertari-neith",
    "nefertari-khepri",
    "nefertari-horakhty",
    "nefertari-maat",
    "nefertari-vulture",
    "nefertari-cobra",
    "nefertari-ptah",
    "nefertari-ram",
    "nefertari-thoth",
    "nefertari-atum",
    "nefertari-cows",
    "nefertari-stair-left",
    "nefertari-stair-right",
    "nefertari-gates",
    "nefertari-portals",
    "nefertari-gate-five",
    "nefertari-first-portal",
    "nefertari-hathor",
    "nefertari-throne",
    "nefertari-pillars",
    "nefertari-jars",
    "nefertari-abydos",
    "nefertari-sons",
    "nefertari-wings",
    "nefertari-praise",
    "nefertari-bench",
    "nefertari-stars",
    "tutankhamun-north",
    "tutankhamun-south",
    "tutankhamun-east",
    "tutankhamun-west",
];

/// How far (m) a painting stands out from its wall, to win the depth test against it.
pub const PROUD_M: f32 = 0.03;

/// A picture on the surface it is painted on.
#[derive(Clone, Debug, PartialEq)]
pub struct Painting {
    /// Its name in [`PICTURES`].
    pub picture: &'static str,
    pub corners: Vec<Corner>,
    pub triangles: Vec<[u32; 3]>,
}

/// A point of a painted surface.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Corner {
    pub at: Vec3,
    /// The way the surface faces.
    pub out: Vec3,
    /// Where it lies on the picture, from its top left corner to (1, 1).
    pub uv: Vec2,
}

impl Painting {
    /// `picture` on the grid of `cells[0]` by `cells[1]` cells over `at(u, v)`, for `u` and `v`
    /// from 0 to 1.
    pub fn sheet(
        picture: &'static str,
        cells: [usize; 2],
        at: impl Fn(f32, f32) -> Corner,
    ) -> Self {
        let [cols, rows] = cells;
        let corners: Vec<Corner> = (0..=rows)
            .flat_map(|r| (0..=cols).map(move |c| (c, r)))
            .map(|(c, r)| at(c as f32 / cols as f32, r as f32 / rows as f32))
            .collect();
        let mut triangles: Vec<[usize; 3]> = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                let i = r * (cols + 1) + c;
                let across = i + cols + 2;
                triangles.extend([[i, i + 1, across], [i, across, across - 1]]);
            }
        }
        // The grid winds one way throughout, so it is turned as a whole: in a tight fold a single
        // facet can face away from its own corner's `out`.
        let facing: f32 = triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|k| corners[k].at);
                (b - a).cross(c - a).dot(corners[t[0]].out)
            })
            .sum();
        let triangles = triangles
            .into_iter()
            .map(|[a, b, c]| if facing < 0. { [a, c, b] } else { [a, b, c] })
            .map(|t| t.map(|k| k as u32))
            .collect();
        Self {
            picture,
            corners,
            triangles,
        }
    }

    /// `picture` whole on a flat wall: `top_left`, then along its top and down its side as a
    /// viewer before it sees them.
    pub fn panel(picture: &'static str, top_left: Vec3, right: Vec3, down: Vec3) -> Self {
        let out = down.cross(right).normalize();
        Self::sheet(picture, [1, 1], |u, v| Corner {
            at: top_left + right * u + down * v + out * PROUD_M,
            out,
            uv: Vec2::new(u, v),
        })
    }

    /// The part of its picture from `top` to `foot` (shares of the picture's height), on the same
    /// surface.
    pub fn cropped(mut self, top: f32, foot: f32) -> Self {
        for c in &mut self.corners {
            c.uv.y = top + (foot - top) * c.uv.y;
        }
        self
    }

    /// Together with `other`, a second surface that shows the same picture.
    pub fn with(mut self, other: Self) -> Self {
        let first = self.corners.len() as u32;
        self.corners.extend(other.corners);
        let moved = other.triangles.iter().map(|t| t.map(|k| first + k));
        self.triangles.extend(moved);
        self
    }

    /// Carried by a move of the model it hangs in.
    pub fn placed(mut self, place: impl Fn(Vec3) -> Vec3) -> Self {
        let origin = place(Vec3::ZERO);
        for c in &mut self.corners {
            c.at = place(c.at);
            c.out = place(c.out) - origin;
        }
        self
    }

    /// Its mesh, to draw with the picture as its colour.
    pub fn mesh(&self) -> Mesh {
        let of = |f: fn(&Corner) -> [f32; 3]| self.corners.iter().map(f).collect::<Vec<_>>();
        let uv: Vec<[f32; 2]> = self.corners.iter().map(|c| c.uv.into()).collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, of(|c| c.at.into()))
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, of(|c| c.out.into()))
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(
            self.triangles.iter().flatten().copied().collect(),
        ))
    }
}

impl Model {
    pub fn hang(&mut self, painting: Painting) {
        self.paintings.push(painting);
    }
}
