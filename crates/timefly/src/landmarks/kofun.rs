//! A keyhole tomb mound (landmark plan Task 26): Daisen Kofun, the largest of the Mozu group,
//! its three tiers rising out of three moats (`kofun`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw (from the square front to the
//! round rear), `+z` across it, `+y` up from the pad. The mound is a height grid from the site
//! file (its three tiers stepped in from the surveyed outline, the summits flat, the neck
//! between them lower where the outline narrows), drawn down past the water so the moat meets
//! it at the surveyed edge. Its slopes take the stage's `finish`:
//!
//! - **stone:** as built in the mid-5th century, the slopes faced with river stones
//!   (fukiishi), the terraces and summits bare earth (where rows of clay cylinders, haniwa,
//!   stood: too small to draw at the mound's scale);
//! - **grass:** overgrown with bamboo grass and scrub after it was closed;
//! - **forest:** the pines, cedars and oaks planted from 1887.
//!
//! The moats lie at water level round it; the third, outermost one only while `third_moat`
//! (farmed over in the Genroku era, dug out again in 1896).
//!
//! The site's geometry lives in its own file under `data/landmarks/sites/`, named by `site`.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{GROUND_TOP_M, Lod, Model, jitter};
use super::parts::prism;
use crate::geometry::Builder;

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "daisen-kofun",
    include_str!("../../../../data/landmarks/sites/daisen-kofun.json"),
)];

/// The river stones' grey, the terraces' bare earth, grass and scrub, the planted forest's
/// floor and crowns, and the moats' water.
pub const STONE: [u8; 3] = [136, 132, 124];
pub const EARTH: [u8; 3] = [170, 146, 112];
pub const GRASS: [u8; 3] = [112, 132, 70];
pub const SCRUB: [u8; 3] = [86, 104, 58];
pub const FOREST_FLOOR: [u8; 3] = [46, 68, 40];
const CROWN: [u8; 3] = [40, 72, 42];
pub const WATER: [u8; 3] = [58, 86, 84];

/// The moats' water surface over the pad, clear of its seat.
const WATER_TOP_M: f32 = GROUND_TOP_M + 0.05;
/// A cell is a terrace (or a summit) where its corners differ by less than this (m).
const LEVEL_M: f32 = 0.3;
/// The planted forest's crowns: their spacing (m), radius and the trees' height to the crown.
const TREE_SPACING_M: f32 = 11.0;
const CROWN_M: f32 = 5.5;
const TREE_M: f32 = 14.0;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Finish {
    Stone,
    Grass,
    Forest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    site: String,
    finish: Finish,
    #[serde(default)]
    third_moat: bool,
    #[serde(default)]
    seed: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Grid {
    pub(super) origin_m: [f32; 2],
    pub(super) step_m: f32,
    pub(super) cols: usize,
    pub(super) rows: usize,
    /// Row by row along `z`, in decimetres over the water.
    heights_dm: Vec<i32>,
}

impl Grid {
    pub(super) fn at(&self, i: usize, j: usize) -> f32 {
        self.heights_dm[j * self.cols + i] as f32 / 10.0
    }

    fn point(&self, i: usize, j: usize) -> Vec3 {
        Vec3::new(
            self.origin_m[0] + i as f32 * self.step_m,
            self.at(i, j),
            self.origin_m[1] + j as f32 * self.step_m,
        )
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    grid: Grid,
    /// The inner moats' outlines (`[x, z]`, m): the mound stands in the first.
    moats: Vec<Vec<[f32; 2]>>,
    /// The outermost moat's pieces.
    third_moat: Vec<Vec<[f32; 2]>>,
    /// The mound's surveyed outline at the water.
    mound: Vec<[f32; 2]>,
}

impl Site {
    fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        let s: Site = serde_json::from_str(text).ok()?;
        let g = &s.grid;
        (g.cols >= 2
            && g.rows >= 2
            && g.step_m > 0.0
            && g.heights_dm.len() == g.cols * g.rows
            && s.mound.len() >= 3)
            .then_some(s)
    }
}

fn outline(ring: &[[f32; 2]]) -> Vec<Vec2> {
    ring.iter().map(|&[x, z]| Vec2::new(x, z)).collect()
}

/// A hash in `[0, 1)`.
fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// The mound: the grid's cells, every `every`th sample, each in its finish's colour for a slope
/// or a terrace. Cells wholly under the water are left out.
pub(super) fn mound(m: &mut Model, g: &Grid, slope: [u8; 3], level: [u8; 3], every: usize) {
    let mut slopes = Builder::default();
    let mut levels = Builder::default();
    let mut j = 0;
    while j + every < g.rows {
        let mut i = 0;
        while i + every < g.cols {
            let (a, b, c, d) = (
                g.point(i, j),
                g.point(i + every, j),
                g.point(i, j + every),
                g.point(i + every, j + every),
            );
            let lo = a.y.min(b.y).min(c.y).min(d.y);
            let hi = a.y.max(b.y).max(c.y).max(d.y);
            if hi > 0.0 {
                let target = if hi - lo < LEVEL_M && hi > 1.0 {
                    &mut levels
                } else {
                    &mut slopes
                };
                // Facing up: (a, d, b) and (a, c, d) wind anticlockwise seen from above.
                target.add(&[a, b, c, d], &[[0, 3, 1], [0, 2, 3]]);
            }
            i += every;
        }
        j += every;
    }
    m.part(slope).append_shifted(&slopes, Vec3::ZERO);
    if !levels.is_empty() {
        m.part(level).append_shifted(&levels, Vec3::ZERO);
    }
}

/// The planted forest's crowns over the mound, on a jittered lattice.
fn forest(m: &mut Model, g: &Grid, st: &Stage, lod: Lod) {
    let (spacing, grow) = match lod {
        Lod::Full => (TREE_SPACING_M, 1.0),
        Lod::Mid => (TREE_SPACING_M * 2.0, 1.6),
        Lod::Far => return,
    };
    let colours: Vec<[u8; 3]> = (0..3).map(|k| jitter(CROWN, st.seed + k, 10)).collect();
    let mut parts: Vec<Builder> = colours.iter().map(|_| Builder::default()).collect();
    let size = Vec2::new(
        (g.cols - 1) as f32 * g.step_m,
        (g.rows - 1) as f32 * g.step_m,
    );
    let (nx, nz) = ((size.x / spacing) as u32, (size.y / spacing) as u32);
    for k in 0..nx * nz {
        let (u, v) = ((k % nx) as f32, (k / nx) as f32);
        let p = Vec2::new(
            g.origin_m[0] + (u + unit(st.seed, 2 * k)) * spacing,
            g.origin_m[1] + (v + unit(st.seed, 2 * k + 1)) * spacing,
        );
        let (i, j) = (
            ((p.x - g.origin_m[0]) / g.step_m) as usize,
            ((p.y - g.origin_m[1]) / g.step_m) as usize,
        );
        if i + 1 >= g.cols || j + 1 >= g.rows {
            continue;
        }
        let ground = g
            .at(i, j)
            .min(g.at(i + 1, j))
            .min(g.at(i, j + 1))
            .min(g.at(i + 1, j + 1));
        // Trees stand a little in from the water.
        if ground < 1.5 {
            continue;
        }
        let r = CROWN_M * grow * (0.8 + 0.4 * unit(st.seed ^ 0x51, k));
        let top = ground + TREE_M * (0.8 + 0.4 * unit(st.seed ^ 0x77, k));
        crown(&mut parts[(k % 3) as usize], Vec3::new(p.x, top, p.y), r);
    }
    for (c, b) in colours.into_iter().zip(parts) {
        if !b.is_empty() {
            m.part(c).append_shifted(&b, Vec3::ZERO);
        }
    }
}

/// A tree crown: an octahedron, flattened a little.
fn crown(b: &mut Builder, c: Vec3, r: f32) {
    let h = 0.8 * r;
    let p = [
        c + Vec3::new(r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, r),
        c + Vec3::new(-r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, -r),
        c + Vec3::new(0.0, h, 0.0),
        c + Vec3::new(0.0, -h, 0.0),
    ];
    b.add(
        &p,
        &[
            [0, 4, 1],
            [1, 4, 2],
            [2, 4, 3],
            [3, 4, 0],
            [1, 5, 0],
            [2, 5, 1],
            [3, 5, 2],
            [0, 5, 3],
        ],
    );
}

/// Colliders over the mound: a box per block of cells, as high as its highest corner.
fn colliders(m: &mut Model, g: &Grid, block: usize, min_height: f32) {
    for j in (0..g.rows - 1).step_by(block) {
        for i in (0..g.cols - 1).step_by(block) {
            let (i1, j1) = ((i + block).min(g.cols - 1), (j + block).min(g.rows - 1));
            let top = (j..=j1)
                .flat_map(|jj| (i..=i1).map(move |ii| (ii, jj)))
                .map(|(ii, jj)| g.at(ii, jj))
                .fold(f32::MIN, f32::max);
            if top < min_height {
                continue;
            }
            let (a, b) = (g.point(i, j), g.point(i1, j1));
            m.collide(
                Vec3::new((a.x + b.x) / 2.0, top / 2.0, (a.z + b.z) / 2.0),
                Vec3::new(b.x - a.x, top, b.z - a.z),
            );
        }
    }
}

/// Daisen Kofun at one stage.
pub fn kofun(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let st: Stage = serde_json::from_value(Value::Object(params.clone())).ok()?;
    let site = Site::named(&st.site)?;
    let g = &site.grid;
    let mut m = Model::default();
    let every = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 4,
    };
    let (slope, level) = match st.finish {
        Finish::Stone => (STONE, EARTH),
        Finish::Grass => (GRASS, SCRUB),
        Finish::Forest => (FOREST_FLOOR, FOREST_FLOOR),
    };
    mound(&mut m, g, slope, level, every);
    if st.finish == Finish::Forest {
        forest(&mut m, g, &st, lod);
    }
    // The water, under the mound where the first moat surrounds it.
    let water = m.part(WATER);
    let thirds: &[Vec<[f32; 2]>] = if st.third_moat { &site.third_moat } else { &[] };
    for ring in site.moats.iter().chain(thirds) {
        if ring.len() >= 3 {
            prism(water, &outline(ring), WATER_TOP_M - 0.3, WATER_TOP_M, false);
        }
    }
    colliders(&mut m, g, 10, 3.0);
    Some(m)
}

/// Cahokia's four terraces, sampled from USGS 3DEP. The smaller first platform
/// is schematic. The summit building disappears when the town is abandoned.
pub fn monks_mound(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    use super::parts::{slab, solid};
    let phase = super::models::text(params, "phase")?;
    let mut grid: Grid = serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/monks-mound.json"
    ))
    .ok()?;
    // At the foot the elevation survey captures decimetres of floodplain relief.
    // Let the terrain draw that ground where the mesh would overlap the pad.
    for height in &mut grid.heights_dm {
        if (*height as f32) < GROUND_TOP_M * 10. {
            *height = 0;
        }
    }
    let (slope, level) = match phase {
        "early" => {
            grid.step_m *= 0.56;
            grid.origin_m = grid.origin_m.map(|v| v * 0.56);
            for height in &mut grid.heights_dm {
                *height = (*height).min(125);
            }
            ([152, 122, 82], [166, 136, 92])
        }
        "occupied" => ([135, 128, 78], [168, 140, 95]),
        "grass" => (GRASS, SCRUB),
        _ => return None,
    };
    let mut m = Model::default();
    let stride = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 4,
    };
    mound(&mut m, &grid, slope, level, stride);
    colliders(&mut m, &grid, 1, 0.6);
    if phase == "occupied" {
        let y = 30.;
        solid(
            &mut m,
            [143, 101, 65],
            Vec3::new(17., y + 1., 0.),
            Vec3::new(31., 6., 15.),
        );
        slab(
            m.part([118, 93, 62]),
            1.,
            33.,
            &[
                Vec2::new(-8., y + 4.),
                Vec2::new(8., y + 4.),
                Vec2::new(0., y + 9.),
            ],
        );
        m.collide(Vec3::new(17., y + 6., 0.), Vec3::new(32., 4., 10.));
        if lod == Lod::Full {
            let b = m.part([98, 74, 51]);
            for x in (2..33).step_by(2) {
                for z in [-7.5, 7.5] {
                    b.cuboid(
                        Vec3::new(x as f32, y + 1., z),
                        Vec3::new(0.22, 6., 0.28),
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
    Some(m)
}

#[cfg(test)]
#[path = "kofun_tests.rs"]
mod tests;
