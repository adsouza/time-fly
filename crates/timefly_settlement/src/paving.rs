//! How old cities' pavements and stone streets are drawn ([`timefly_core::settlement::city::paving`]
//! says which has which). Each paving has a paint of its own, which is all a street's strip or a
//! pavement's slab carries, and [`Look::of`] that paint gives its pattern among the kit textures.
//!
//! Where a street or a pavement runs, its pattern runs with it ([`Laid`]): along it from a line
//! through the region's middle, so that it goes on from one strip to the next, and across it from
//! its first side. The mesh carries those two lengths in place of its positions.

use crate::prelude::*;
use crate::textures::Surface;
use timefly_core::settlement::city::paving::{Stone, Walk};
use timefly_geom::{Builder, Hole};

use bevy_mesh::Mesh;

/// The new pavements' concrete, plain.
pub const CONCRETE: [u8; 3] = [176, 172, 164];
/// The slabs of a stone street or a Venetian calle.
pub const SLABS: [u8; 3] = [147, 140, 128];
pub const SETTS: [u8; 3] = [126, 124, 119];
pub const COBBLES: [u8; 3] = [134, 128, 117];

/// Every pattern's repeat divides this length (m), as does the broad wear drawn over them: a chunk
/// starts its pattern at a whole number of them from the region's middle.
pub const PHASE_M: f32 = 16.0;

/// A paving's pattern.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Look {
    pub surface: Surface,
    /// Metres to its repeat.
    pub repeat_m: f32,
    /// How strongly its relief shows.
    pub relief: f32,
}

const LOOKS: [([u8; 3], Surface, f32, f32); 18] = [
    ([170, 158, 134], Surface::Flags, 3.2, 0.6),
    ([128, 136, 143], Surface::Flags, 3.2, 0.6),
    ([152, 151, 148], Surface::Flags, 3.2, 0.6),
    ([180, 171, 152], Surface::Flags, 3.2, 0.6),
    ([112, 110, 108], Surface::Flags, 3.2, 0.6),
    ([150, 94, 76], Surface::Herringbone, 1.6, 0.7),
    ([146, 98, 80], Surface::Basketweave, 1.6, 0.7),
    ([136, 112, 94], Surface::Basketweave, 1.6, 0.7),
    ([126, 126, 122], Surface::Herringbone, 1.6, 0.7),
    ([150, 148, 143], Surface::Fans, 1.6, 0.7),
    ([168, 163, 152], Surface::Panot, 0.8, 0.7),
    ([186, 181, 170], Surface::Calcada, 3.2, 0.5),
    (COBBLES, Surface::Cobbles, 1.6, 0.9),
    (SETTS, Surface::Setts, 1.6, 0.85),
    ([136, 133, 127], Surface::Fans, 1.6, 0.8),
    ([92, 91, 90], Surface::Fans, 1.6, 0.8),
    ([138, 88, 72], Surface::Herringbone, 1.6, 0.8),
    (SLABS, Surface::Flags, 3.2, 0.7),
];
const STONES_FROM: usize = 12;

/// The paint of a pavement laid with `walk`.
pub fn walk_paint(walk: Walk) -> [u8; 3] {
    match walk {
        Walk::Concrete => CONCRETE,
        // The rest are [`LOOKS`]' first, in order.
        _ => LOOKS[walk as usize - 1].0,
    }
}

/// The paint of a street laid with `stone`.
pub fn stone_paint(stone: Stone) -> [u8; 3] {
    LOOKS[STONES_FROM + stone as usize].0
}

/// Whether `colour` is a pavement's paint.
pub fn is_walk(colour: [u8; 3]) -> bool {
    colour == CONCRETE || LOOKS[..STONES_FROM].iter().any(|l| l.0 == colour)
}

impl Look {
    /// The pattern of the paint `colour`, if it has one.
    pub fn of(colour: [u8; 3]) -> Option<Look> {
        LOOKS
            .iter()
            .find(|l| l.0 == colour)
            .map(|&(_, surface, repeat_m, relief)| Look {
                surface,
                repeat_m,
                relief,
            })
    }
}

/// Strips of street or pavement with their pattern.
#[derive(Clone, Default)]
pub struct Laid {
    faces: Builder,
    /// How far along and across its strip each corner of each triangle lies.
    along: Vec<Vec2>,
}

/// How much higher (m) than the lowest a strip lies by the way it runs: where two cross, one's
/// pattern covers the other's and they don't flicker.
const CROSSING_RISE_M: f32 = 0.014;

impl Laid {
    /// Lays the flat strip `corners` (from its first side's two ends round to the other's), relative
    /// to `origin` (region-local, m), but for the `holes` in it.
    pub fn strip(&mut self, corners: [Vec3; 4], origin: DVec2, holes: &[Hole]) {
        let flat = |p: Vec3| Vec2::new(p.x, p.z);
        let run = flat(corners[1]) - flat(corners[0]);
        let other = flat(corners[2]) - flat(corners[3]);
        // The longer of its sides; every strip that runs the same way counts from the same end.
        let longer = if run.length_squared() >= other.length_squared() {
            run
        } else {
            other
        };
        let Some(mut axis) = longer.try_normalize() else {
            return;
        };
        if axis.x < 0.0 || axis.x == 0.0 && axis.y < 0.0 {
            axis = -axis;
        }
        let side = {
            let side = axis.perp();
            let inward = flat(corners[3]) + flat(corners[2]) - flat(corners[0]) - flat(corners[1]);
            if side.dot(inward) < 0.0 { -side } else { side }
        };
        let phase = origin.dot(axis.as_dvec2()).rem_euclid(f64::from(PHASE_M)) as f32;
        let from = flat(corners[0]);
        let turn = axis.y.atan2(axis.x) / std::f32::consts::PI + 0.5;
        let lift = Vec3::Y * (CROSSING_RISE_M * turn);
        let mut strip = Builder::default();
        crate::street_detail::quad_up(&mut strip, corners.map(|p| p + lift));
        strip.pierce(holes);
        for face in strip.faces() {
            self.along.extend(face.map(|p| {
                let p = flat(p);
                Vec2::new(p.dot(axis) + phase, (p - from).dot(side))
            }));
            self.faces.add(&face, &[[0, 1, 2]]);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    /// Its mesh, flat shaded, with how far along (`UV_0`'s x) and across (`UV_1`'s x) its strips it
    /// lies in place of the positions other textured meshes carry.
    pub fn mesh(&self) -> Mesh {
        let along: Vec<[f32; 2]> = self.along.iter().map(|p| [p.x, 0.0]).collect();
        let across: Vec<[f32; 2]> = self.along.iter().map(|p| [p.y, 0.0]).collect();
        self.faces
            .mesh()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, along)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, across)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALKS: [Walk; 12] = [
        Walk::YorkStone,
        Walk::Bluestone,
        Walk::Granite,
        Walk::Limestone,
        Walk::Basalt,
        Walk::RedHerringbone,
        Walk::RedBasketweave,
        Walk::BrownBasketweave,
        Walk::GreyHerringbone,
        Walk::Mosaic,
        Walk::Panot,
        Walk::Calcada,
    ];
    const STONES: [Stone; 6] = [
        Stone::Cobbles,
        Stone::Setts,
        Stone::Fans,
        Stone::Sampietrini,
        Stone::Klinkers,
        Stone::Slabs,
    ];

    #[test]
    fn every_paving_has_a_paint_and_a_pattern_of_its_own() {
        let surface = |paint| Look::of(paint).unwrap().surface;
        assert_eq!(
            WALKS.map(|w| surface(walk_paint(w))),
            [
                [Surface::Flags; 5].as_slice(),
                &[Surface::Herringbone, Surface::Basketweave],
                &[Surface::Basketweave, Surface::Herringbone],
                &[Surface::Fans, Surface::Panot, Surface::Calcada],
            ]
            .concat()[..]
        );
        assert_eq!(
            STONES.map(|s| surface(stone_paint(s))),
            [
                Surface::Cobbles,
                Surface::Setts,
                Surface::Fans,
                Surface::Fans,
                Surface::Herringbone,
                Surface::Flags,
            ]
        );
        for (i, look) in LOOKS.iter().enumerate() {
            assert!(LOOKS[..i].iter().all(|l| l.0 != look.0), "{look:?}");
            assert!(!crate::roads::tarred(look.0) && look.0 != CONCRETE);
            let times = PHASE_M / look.2;
            assert!((times - times.round()).abs() < 1e-5, "{look:?}");
        }
        assert!(WALKS.iter().all(|&w| is_walk(walk_paint(w))) && is_walk(CONCRETE));
        assert!(!STONES.iter().any(|&s| is_walk(stone_paint(s))));
        assert_eq!(walk_paint(Walk::Concrete), CONCRETE);
        assert_eq!(Look::of(CONCRETE), None);
    }

    /// A strip's corners, `from` to `to` m along a street that runs at `angle` from the region's
    /// middle, 2 m wide, relative to `origin`.
    fn strip(angle: f64, [from, to]: [f64; 2], origin: DVec2) -> [Vec3; 4] {
        let axis = DVec2::from_angle(angle);
        let side = axis.perp() * 2.0;
        [axis * from, axis * to, axis * to + side, axis * from + side].map(|p| {
            let p = p - origin;
            Vec3::new(p.x as f32, 5.0, p.y as f32)
        })
    }

    #[test]
    fn a_pattern_runs_on_along_its_street_from_chunk_to_chunk() {
        for angle in [0.3, 1.2, 2.0, 3.0, -0.4, -2.2] {
            let origins = [DVec2::new(200.0, 600.0), DVec2::new(-200.0, 1000.0)];
            let [a, b] = [([900.0, 908.0], origins[0]), ([908.0, 916.0], origins[1])].map(
                |(run, origin)| {
                    let mut laid = Laid::default();
                    laid.strip(strip(angle, run, origin), origin, &[]);
                    laid
                },
            );
            assert_eq!(a.along.len(), 6);
            // Where they meet, both count the same, but for whole phases.
            let ends = |laid: &Laid| {
                let low = laid.along.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
                let high = laid.along.iter().map(|p| p.x).fold(f32::MIN, f32::max);
                let across = laid.along.iter().map(|p| p.y).fold(f32::MIN, f32::max);
                assert!((high - low - 8.0).abs() < 1e-3 && (across - 2.0).abs() < 1e-3);
                [low, high]
            };
            let ([a0, a1], [b0, b1]) = (ends(&a), ends(&b));
            let gap = |p: f32, q: f32| {
                let d = (p - q).rem_euclid(PHASE_M);
                d.min(PHASE_M - d)
            };
            assert!(gap(a1, b0).min(gap(a0, b1)) < 2e-3, "{angle}");
        }
    }

    #[test]
    fn crossing_strips_lie_one_over_the_other_and_a_stair_cuts_them() {
        let height = |angle| {
            let mut laid = Laid::default();
            laid.strip(strip(angle, [0.0, 8.0], DVec2::ZERO), DVec2::ZERO, &[]);
            assert!(!laid.is_empty());
            laid.faces.positions()[0].y
        };
        assert!((height(0.4) - height(0.4 + std::f64::consts::FRAC_PI_2)).abs() > 0.005);
        // The same street from its other end.
        assert!((height(0.4) - height(0.4 - std::f64::consts::PI)).abs() < 1e-5);
        let hole = Hole {
            corners: [(2.0, 0.5), (4.0, 0.5), (4.0, 1.5), (2.0, 1.5)].map(|(x, y)| Vec2::new(x, y)),
            low: 0.0,
            high: 9.0,
        };
        let mut laid = Laid::default();
        laid.strip(strip(0.0, [0.0, 8.0], DVec2::ZERO), DVec2::ZERO, &[hole]);
        assert!(laid.along.len() > 6 && laid.along.len() == 3 * laid.faces.faces().count());
        assert_eq!(laid.mesh().count_vertices(), laid.along.len());
        // Nothing to lay.
        laid.strip([Vec3::ZERO; 4], DVec2::ZERO, &[]);
    }
}
