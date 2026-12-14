//! Level-of-detail patches for the deep-time globe (Plan B step 3): each plate draws the
//! recent globe's patches ([`super::lod`]) on its own plate-fixed lattice, lifted by its own
//! detailed height, wherever its crust (or the skirt band beside it) may show.
//!
//! **Selection** ([`select_plate_patches`]). For every plate with a current rotation, the camera
//! is taken into the plate's fixed frame and the patch quadtree is selected there, keeping only
//! the patches the plate may draw in ([`PlateCoverage`]): the footprint cells whose interval
//! accepts the current age, grown by one cell for the skirt band. The patch lattice is the
//! footprints' grid refined ([`GlobeLod::cells_per_face`] is a multiple of the footprints' cube
//! size), so a patch covers whole footprint cells, or lies inside one, and the coverage test is
//! one lookup in a pyramid of those cells.
//!
//! **Which plate a pixel shows.** The GPU resolves each vertex and pixel against the footprints
//! through [`FootprintTable`]: for a plate at a plate-fixed direction, the cell the direction
//! falls in ([`footprint_cell`], the cube tie rule of [`dir_to_texel`] in `f32`) lists the
//! plate's interval list, or lists it as a *skirt* (the cell borders one of the plate's own,
//! and takes that cell's list), or does not list it (nothing draws). A real entry is
//! [`PlateFootprints::contains`] word for word; a skirt draws the frames' own land in cracks
//! between plates, behind every plate surface, as the plate pieces' skirts did, and reaches
//! only [`skirt_flare_rad`] past the plate's own cells ([`FootprintTable::skirt_source`]).
//!
//! **Seams** ([`seam_weights`]): a footprint cell is a seam where it, or a neighbour, is not
//! owned by exactly one and the same plate. The shader filters the weights bilinearly and keys
//! the detail noise on the era-frame direction near seams (so plates that meet draw one noise
//! field). Near seams, and where another plate has land in era space ([`EraCandidates`]),
//! plates rank at the pixel's common era direction, as [`super::rendered_surface`] does; the
//! era-space overlap switches only that depth, never the noise key, so the other plate's
//! straight cell edges draw no line through the visible plate's detail.

use std::collections::{HashMap, HashSet};

use bevy_math::{DVec3, Quat, Vec3};

use super::lod::{GlobeLod, GlobePatch, select_where};
use crate::cube::{CubeFace, dir_to_texel, face_coords_dir};
use crate::geo::RenderDir;
use crate::geodynamics::{PlateFootprints, PlateIndex, interval_accepts};

/// The skirt bit of a [`FootprintTable`] entry's plate word.
pub const FOOTPRINT_SKIRT: u32 = 1 << 31;

/// One plate's validity intervals in a footprint cell, as `(younger_myr, older_myr)`. Cells
/// with the same plate and intervals share one list; the GPU gets one validity flag word per
/// list for the current age and the endpoints' source ages.
#[derive(Clone, Debug, PartialEq)]
pub struct IntervalList {
    pub plate: PlateIndex,
    pub intervals: Vec<(f64, f64)>,
}

impl IntervalList {
    /// Whether one of the intervals accepts `age_myr` ([`interval_accepts`]).
    pub fn accepts(&self, age_myr: f64) -> bool {
        self.intervals
            .iter()
            .any(|&(y, o)| interval_accepts(y, o, age_myr))
    }
}

/// The footprints' cell index of `(face, col, row)`: `[face][row][col]`.
fn cell_index(face: CubeFace, col: u32, row: u32, n: u32) -> usize {
    (face as usize * n as usize + row as usize) * n as usize + col as usize
}

fn cell_location(cell: usize, n: u32) -> (CubeFace, u32, u32) {
    let per_face = (n * n) as usize;
    let within = cell % per_face;
    (
        CubeFace::ALL[cell / per_face],
        (within % n as usize) as u32,
        (within / n as usize) as u32,
    )
}

/// The cell `(face, col, row)` and its eight neighbours (itself first), each the cell holding
/// the centre of the cell one step away in face coordinates; past a face's edge, the cell on
/// the next face. Duplicates (at a cube corner) are dropped.
pub fn neighbourhood(face: CubeFace, col: u32, row: u32, n: u32) -> Vec<usize> {
    let mut out = Vec::with_capacity(9);
    let step = 2.0 / f64::from(n);
    let sc = 2.0 * (f64::from(col) + 0.5) / f64::from(n) - 1.0;
    let tc = 2.0 * (f64::from(row) + 0.5) / f64::from(n) - 1.0;
    for (dc, dr) in [
        (0, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ] {
        let d = face_coords_dir(face, sc + f64::from(dc) * step, tc + f64::from(dr) * step);
        let (f, c, r) = dir_to_texel(d, n);
        let cell = cell_index(f, c, r, n);
        if !out.contains(&cell) {
            out.push(cell);
        }
    }
    out
}

/// The footprint cell of a plate-fixed unit direction in `f32`, as `globe.wesl`'s
/// `footprint_cell` computes it: [`dir_to_texel`]'s face choice and floor rule.
pub fn footprint_cell(p: Vec3, n: u32) -> usize {
    let a = p.abs();
    let (face, sc, tc) = if a.x >= a.y && a.x >= a.z {
        if p.x > 0.0 {
            (CubeFace::PosX, -p.z / a.x, -p.y / a.x)
        } else {
            (CubeFace::NegX, p.z / a.x, -p.y / a.x)
        }
    } else if a.y >= a.z {
        if p.y > 0.0 {
            (CubeFace::PosY, p.x / a.y, p.z / a.y)
        } else {
            (CubeFace::NegY, p.x / a.y, -p.z / a.y)
        }
    } else if p.z > 0.0 {
        (CubeFace::PosZ, p.x / a.z, -p.y / a.z)
    } else {
        (CubeFace::NegZ, -p.x / a.z, -p.y / a.z)
    };
    let last = n as f32 - 1.0;
    let index = |c: f32| ((c + 1.0) * 0.5 * n as f32).floor().clamp(0.0, last) as u32;
    cell_index(face, index(sc), index(tc), n)
}

/// The deduplicated interval lists and, per cell, each plate's list: `cells[c]` holds
/// `(plate, list id)` sorted by plate.
pub struct FootprintLists {
    pub lists: Vec<IntervalList>,
    pub cells: Vec<Vec<(u32, u32)>>,
}

/// Groups each cell's entries by plate into shared interval lists.
pub fn footprint_lists(footprints: &PlateFootprints) -> FootprintLists {
    let n = footprints.cube_size;
    let count = 6 * (n * n) as usize;
    let mut ids: HashMap<(u32, Vec<(u64, u64)>), u32> = HashMap::new();
    let mut lists = Vec::new();
    let mut cells = Vec::with_capacity(count);
    for cell in 0..count {
        let start = footprints.offsets[cell] as usize;
        let end = footprints.offsets[cell + 1] as usize;
        let entries = &footprints.entries[start..end];
        let mut here = Vec::new();
        let mut i = 0;
        while i < entries.len() {
            let plate = entries[i].plate_index;
            let mut intervals = Vec::new();
            while i < entries.len() && entries[i].plate_index == plate {
                intervals.push((entries[i].younger_myr, entries[i].older_myr));
                i += 1;
            }
            let key = (
                plate.0,
                intervals
                    .iter()
                    .map(|&(y, o)| (y.to_bits(), o.to_bits()))
                    .collect(),
            );
            let id = *ids.entry(key).or_insert_with(|| {
                lists.push(IntervalList { plate, intervals });
                lists.len() as u32 - 1
            });
            here.push((plate.0, id));
        }
        cells.push(here);
    }
    FootprintLists { lists, cells }
}

/// The footprints as `globe.wesl` reads them (`footprint_entry`): `words[0]` is the cube size
/// `n`, `words[1 + c]..words[2 + c]` bound cell `c`'s entries (absolute word indices, two words
/// each: the plate index, with [`FOOTPRINT_SKIRT`] on a skirt, and the interval list), sorted
/// by plate. A plate appears at most once per cell.
#[derive(Clone, Debug, PartialEq)]
pub struct FootprintTable {
    pub words: Vec<u32>,
}

impl FootprintTable {
    pub fn build(footprints: &PlateFootprints, lists: &FootprintLists) -> FootprintTable {
        let n = footprints.cube_size;
        let count = 6 * (n * n) as usize;
        let mut per_cell: Vec<Vec<(u32, u32)>> = lists.cells.clone();
        // Skirts: a plate absent from a cell beside one of its own draws its skirt there, with
        // the list of the first such neighbour in `neighbourhood` order.
        for (cell, out) in per_cell.iter_mut().enumerate() {
            let (face, col, row) = cell_location(cell, n);
            let mut skirts: Vec<(u32, u32)> = Vec::new();
            for nb in neighbourhood(face, col, row, n).into_iter().skip(1) {
                for &(plate, list) in &lists.cells[nb] {
                    let owned = lists.cells[cell].iter().any(|&(p, _)| p == plate);
                    if !owned && !skirts.iter().any(|&(p, _)| p == plate) {
                        skirts.push((plate, list));
                    }
                }
            }
            out.extend(skirts.into_iter().map(|(p, l)| (p | FOOTPRINT_SKIRT, l)));
            out.sort_by_key(|&(p, _)| p & !FOOTPRINT_SKIRT);
        }
        let header = 2 + count;
        let mut words = Vec::with_capacity(header + 4 * count);
        words.push(n);
        let mut at = header as u32;
        for cell in &per_cell {
            words.push(at);
            at += 2 * cell.len() as u32;
        }
        words.push(at);
        for cell in &per_cell {
            for &(p, l) in cell {
                words.extend([p, l]);
            }
        }
        FootprintTable { words }
    }

    pub fn cube_size(&self) -> u32 {
        self.words[0]
    }

    /// The entry `globe.wesl`'s `footprint_entry` finds for `plate` at plate-fixed `p`:
    /// `(plate word, list)`, or `None` where the plate neither owns nor skirts the cell.
    pub fn entry(&self, plate: u32, p: Vec3) -> Option<(u32, u32)> {
        let cell = footprint_cell(p, self.cube_size());
        let (start, end) = (self.words[1 + cell], self.words[2 + cell]);
        (start..end)
            .step_by(2)
            .map(|i| (self.words[i as usize], self.words[i as usize + 1]))
            .find(|&(w, _)| w & !FOOTPRINT_SKIRT == plate)
    }
}

/// The most a skirt reaches past its plate's own cells (radians, about 111 km).
pub const SKIRT_FLARE_MAX_RAD: f32 = std::f32::consts::PI / 180.0;

/// How far a skirt reaches past its plate's own cells (radians): one footprint cell, at most
/// [`SKIRT_FLARE_MAX_RAD`]. Neighbouring plates rotate and lift independently, so their rims
/// part by up to about a cell; a skirt wider than that would paint frame land where the
/// reference shows ocean.
pub fn skirt_flare_rad(cube_size: u32) -> f32 {
    (std::f32::consts::FRAC_PI_2 / cube_size.max(1) as f32).min(SKIRT_FLARE_MAX_RAD)
}

/// An orthonormal tangent frame at unit `p`, as `globe.wesl`'s `tangent_frame`.
pub fn tangent_frame(p: Vec3) -> (Vec3, Vec3) {
    let up = if p.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let t1 = up.cross(p).normalize();
    (t1, p.cross(t1))
}

/// The points a skirt pixel probes for its plate's own cells, in order: `flare` along each
/// tangent axis, then along the diagonals (`flare` per axis, as a mitred corner reaches).
pub fn skirt_probes(p: Vec3, flare: f32) -> [Vec3; 8] {
    let (t1, t2) = tangent_frame(p);
    let steps = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (1.0, -1.0),
        (-1.0, -1.0),
    ];
    steps.map(|(a, b): (f32, f32)| (p + (t1 * a + t2 * b) * flare).normalize())
}

impl FootprintTable {
    /// Where `plate` only skirts the cell of plate-fixed `p`: the entry `(plate, list)` of the
    /// plate's own cell within [`skirt_flare_rad`] of `p` (the first of [`skirt_probes`] that
    /// lands in one), or `None` past the skirt's reach. `globe.wesl`'s `skirt_source`.
    pub fn skirt_source(&self, plate: u32, p: Vec3) -> Option<(u32, u32)> {
        let flare = skirt_flare_rad(self.cube_size());
        skirt_probes(p, flare)
            .into_iter()
            .filter_map(|q| self.entry(plate, q))
            .find(|&(w, _)| w & FOOTPRINT_SKIRT == 0)
    }
}

/// Per footprint cell (`[face][row][col]`), 1 where the cell or one of its neighbours is not
/// owned by exactly one and the same plate (at any age), else 0: `globe.wesl` filters these
/// bilinearly, so the weight ramps over a cell toward a seam.
pub fn seam_weights(footprints: &PlateFootprints, lists: &FootprintLists) -> Vec<f32> {
    let n = footprints.cube_size;
    let single = |cell: usize| match lists.cells[cell].as_slice() {
        [(plate, _)] => Some(*plate),
        _ => None,
    };
    (0..lists.cells.len())
        .map(|cell| {
            let (face, col, row) = cell_location(cell, n);
            let mut owners = neighbourhood(face, col, row, n).into_iter().map(single);
            let first = owners.next().flatten();
            let interior = first.is_some() && owners.all(|o| o == first);
            if interior { 0.0 } else { 1.0 }
        })
        .collect()
}

/// Which footprint cells each plate may draw in: per plate, the cells listing it and their
/// neighbours (the skirt band), at every level of a pyramid over each face (level `m` cells are
/// `2^m` footprint cells wide), each with the interval lists that put the plate there. Built
/// once; an age only picks the lists that accept it ([`PlateCoverage::at_age`]), so scrubbing
/// time never rebuilds it.
#[derive(Clone, Debug, Default)]
pub struct PlateCoverage {
    n: u32,
    cells: HashMap<u64, Vec<u32>>,
    /// Each list's plate.
    list_plates: Vec<u32>,
}

/// The interval lists accepting one age, and the plates that own one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoverageAge {
    lists: Vec<bool>,
    plates: HashSet<u32>,
}

impl CoverageAge {
    pub fn has_plate(&self, plate: u32) -> bool {
        self.plates.contains(&plate)
    }
}

fn coverage_key(plate: u32, level: u32, face: u32, col: u32, row: u32) -> u64 {
    (u64::from(plate) << 32)
        | (u64::from(level) << 28)
        | (u64::from(face) << 24)
        | (u64::from(row) << 12)
        | u64::from(col)
}

impl PlateCoverage {
    pub fn new(footprints: &PlateFootprints, lists: &FootprintLists) -> PlateCoverage {
        let n = footprints.cube_size;
        assert!(
            n.is_power_of_two() && n <= 4096,
            "footprint cube size {n} must be a power of two up to 4096"
        );
        let mut grown: HashSet<(u32, u32, usize)> = HashSet::new();
        for (cell, owners) in lists.cells.iter().enumerate() {
            let (face, col, row) = cell_location(cell, n);
            for nb in neighbourhood(face, col, row, n) {
                for &(plate, list) in owners {
                    grown.insert((plate, list, nb));
                }
            }
        }
        let mut cells: HashMap<u64, Vec<u32>> = HashMap::new();
        for &(plate, list, cell) in &grown {
            let (face, col, row) = cell_location(cell, n);
            let mut level = 0;
            loop {
                let ids = cells
                    .entry(coverage_key(
                        plate,
                        level,
                        face as u32,
                        col >> level,
                        row >> level,
                    ))
                    .or_default();
                if !ids.contains(&list) {
                    ids.push(list);
                }
                if n >> level == 1 {
                    break;
                }
                level += 1;
            }
        }
        PlateCoverage {
            n,
            cells,
            list_plates: lists.lists.iter().map(|l| l.plate.0).collect(),
        }
    }

    /// The lists and plates of `lists` (the ones this coverage was built from) at `age_myr`.
    pub fn at_age(&self, lists: &[IntervalList], age_myr: f64) -> CoverageAge {
        let valid: Vec<bool> = lists.iter().map(|l| l.accepts(age_myr)).collect();
        let plates = valid
            .iter()
            .zip(&self.list_plates)
            .filter(|(v, _)| **v)
            .map(|(_, &p)| p)
            .collect();
        CoverageAge {
            lists: valid,
            plates,
        }
    }

    /// Whether `plate` may draw anywhere in `patch` at the age of `age`.
    pub fn covers(
        &self,
        age: &CoverageAge,
        plate: u32,
        patch: &GlobePatch,
        lod: &GlobeLod,
    ) -> bool {
        let per_cell = lod.cells_per_face() / self.n;
        let size = patch.cells(lod);
        let (level, col, row) = if size <= per_cell {
            (0, patch.origin[0] / per_cell, patch.origin[1] / per_cell)
        } else {
            let span = size / per_cell;
            (
                span.trailing_zeros(),
                patch.origin[0] / size,
                patch.origin[1] / size,
            )
        };
        self.cells
            .get(&coverage_key(plate, level, patch.face as u32, col, row))
            .is_some_and(|ids| ids.iter().any(|&l| age.lists[l as usize]))
    }
}

/// Cells per face of the era-space candidate cube ([`EraIndex`]).
pub const ERA_CUBE: u32 = 16;

/// Where each plate may lie in era space: per coarse plate-fixed cell (at most [`ERA_CUBE`]
/// per face) the plates that own a footprint cell in it with their lists, and the cell's sample
/// directions, spaced closer than the smallest era cell so that rotated samples reach every era
/// cell the coarse cell covers. Built once; [`EraIndex::candidates`] places it per age.
#[derive(Clone, Debug, Default)]
pub struct EraIndex {
    /// `(plate, coarse cell, lists)`.
    entries: Vec<(u32, usize, Vec<u32>)>,
    /// Per coarse cell, its sample directions (plate-fixed).
    samples: Vec<Vec<Vec3>>,
}

/// The plates that may cover each era-space cell at one age, as `globe.wesl` reads them
/// (`era_overlap`): `words[0]` is the cube size `m`, `words[1 + c]..words[2 + c]` bound era
/// cell `c`'s plate indices (absolute word indices), ascending.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EraCandidates {
    pub words: Vec<u32>,
}

impl EraIndex {
    pub fn new(footprints: &PlateFootprints, lists: &FootprintLists) -> EraIndex {
        let n = footprints.cube_size;
        let c = n.min(ERA_CUBE);
        // An era cell spans at least about a third of 2 / ERA_CUBE radians (at a cube corner)
        // and a coarse cell at most 2 / c; samples half an era cell apart, edges included,
        // leave no era cell between them.
        let per_axis = 6 * ERA_CUBE / c + 1;
        let mut by_coarse: HashMap<(u32, usize), Vec<u32>> = HashMap::new();
        for (cell, owners) in lists.cells.iter().enumerate() {
            let (face, col, row) = cell_location(cell, n);
            let coarse = cell_index(face, col * c / n, row * c / n, c);
            for &(plate, list) in owners {
                let at = by_coarse.entry((plate, coarse)).or_default();
                if !at.contains(&list) {
                    at.push(list);
                }
            }
        }
        let mut entries: Vec<(u32, usize, Vec<u32>)> = by_coarse
            .into_iter()
            .map(|((plate, coarse), lists)| (plate, coarse, lists))
            .collect();
        entries.sort_by_key(|&(plate, coarse, _)| (plate, coarse));
        let step = 2.0 / f64::from(c) / f64::from(per_axis - 1);
        let samples = (0..6 * (c * c) as usize)
            .map(|coarse| {
                let (face, col, row) = cell_location(coarse, c);
                let (s0, t0) = (
                    -1.0 + 2.0 * f64::from(col) / f64::from(c),
                    -1.0 + 2.0 * f64::from(row) / f64::from(c),
                );
                let mut out = Vec::with_capacity((per_axis * per_axis) as usize);
                for j in 0..per_axis {
                    for i in 0..per_axis {
                        let d = face_coords_dir(
                            face,
                            s0 + step * f64::from(i),
                            t0 + step * f64::from(j),
                        );
                        out.push(d.0.as_vec3());
                    }
                }
                out
            })
            .collect();
        EraIndex { entries, samples }
    }

    /// The plates that may cover each era cell at `age` with the plates' `current`
    /// (plate-fixed to era) rotations: a superset of the plates whose own cell, valid at the
    /// age, holds the era direction.
    pub fn candidates(&self, age: &CoverageAge, current: &[Option<Quat>]) -> EraCandidates {
        let m = ERA_CUBE;
        let count = 6 * (m * m) as usize;
        let mut cells: Vec<Vec<u32>> = vec![Vec::new(); count];
        for (plate, coarse, lists) in &self.entries {
            let Some(q) = current.get(*plate as usize).copied().flatten() else {
                continue;
            };
            if !lists.iter().any(|&l| age.lists[l as usize]) {
                continue;
            }
            for &d in &self.samples[*coarse] {
                let at = &mut cells[footprint_cell(q * d, m)];
                if at.last() != Some(plate) && !at.contains(plate) {
                    at.push(*plate);
                }
            }
        }
        let header = 2 + count;
        let total: usize = cells.iter().map(Vec::len).sum();
        let mut words = Vec::with_capacity(header + total);
        words.push(m);
        let mut at = header as u32;
        for cell in &cells {
            words.push(at);
            at += cell.len() as u32;
        }
        words.push(at);
        for mut cell in cells {
            cell.sort_unstable();
            words.extend(cell);
        }
        EraCandidates { words }
    }
}

impl EraCandidates {
    /// No plate anywhere (on an [`ERA_CUBE`] cube).
    pub fn empty() -> EraCandidates {
        let count = 6 * (ERA_CUBE * ERA_CUBE) as usize;
        let mut words = vec![ERA_CUBE];
        words.resize(2 + count, 2 + count as u32);
        EraCandidates { words }
    }

    /// The candidate plates at era direction `d`.
    pub fn plates_at(&self, d: Vec3) -> &[u32] {
        let cell = footprint_cell(d, self.words[0]);
        &self.words[self.words[1 + cell] as usize..self.words[2 + cell] as usize]
    }
}

/// A patch of one plate's lattice.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlatePatch {
    pub plate: PlateIndex,
    pub patch: GlobePatch,
}

/// The camera (globe world km) in a plate's fixed frame, for a plate placed by `current`.
pub fn plate_camera_km(camera_km: DVec3, current: Quat) -> DVec3 {
    current.as_dquat().normalize().conjugate() * camera_km
}

/// The plates as placed at one age: the draw order, each plate's current rotation (plate-fixed
/// to era, by plate index; `None` where it has none) and where they may draw.
#[derive(Copy, Clone, Debug)]
pub struct PlatesAt<'a> {
    pub order: &'a [PlateIndex],
    pub current: &'a [Option<Quat>],
    pub age: &'a CoverageAge,
}

/// The deep globe's patches for a camera at `camera_km`: for each plate of `plates.order` with
/// a current rotation, the patches of its fixed lattice it may draw in at the age, selected for
/// the camera in its frame. With `cull` off, patches behind the horizon stay (tests).
pub fn select_plate_patches(
    camera_km: DVec3,
    plates: &PlatesAt,
    coverage: &PlateCoverage,
    lod: &GlobeLod,
    cull: bool,
    out: &mut Vec<PlatePatch>,
) {
    out.clear();
    let mut patches = Vec::new();
    let age = plates.age;
    for &plate in plates.order {
        let Some(Some(q)) = plates.current.get(plate.0 as usize) else {
            continue;
        };
        if !age.has_plate(plate.0) {
            continue;
        }
        patches.clear();
        let camera = plate_camera_km(camera_km, *q);
        select_where(
            camera,
            lod,
            cull,
            &mut |p| coverage.covers(age, plate.0, p, lod),
            &mut patches,
        );
        out.extend(patches.iter().map(|&patch| PlatePatch { plate, patch }));
    }
}

/// A plate-fixed direction's footprint cell under [`dir_to_texel`] (f64), for tests comparing
/// with [`footprint_cell`].
pub fn footprint_cell_f64(p: DVec3, n: u32) -> usize {
    let (face, col, row) = dir_to_texel(RenderDir(p), n);
    cell_index(face, col, row, n)
}

#[cfg(test)]
mod tests;
