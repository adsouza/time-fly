//! Onshore oilfield scatter inside settlement tiles ([`timefly_core::settlement::oilfields`]).
//!
//! Deterministically places era-appropriate wooden cable-tool derricks, steel pumpjacks, tank
//! batteries, and modern drilling rigs across active oilfield ellipses on open, dry, gentle,
//! unreserved terrain. Batches each tile's static pads into one mesh per colour so dense basins
//! stay well within WebGL2 draw-call budgets.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::Arc;

use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::settlement::oilfields::RegionOilField;
use timefly_core::settlement::sites::drawn_water;
use timefly_core::terrain::drawn_ground_m;
use timefly_geom::Builder;

use crate::prelude::*;
use crate::survey::Survey;
use crate::tile_types::{SettlementSource, SettlementTileKey};

/// Tile streaming distances (m).
pub const SPAWN_M: f64 = 2_200.0;
pub const KEEP_M: f64 = 2_600.0;
pub const BUILT_PER_FRAME: usize = 2;

/// Cap scattered pads per 1 km settlement tile to keep frame cost bounded.
pub const MAX_PADS_PER_TILE: usize = 18;
/// Maximum terrain slope (`rise / run`) allowed for a pad.
const MAX_SLOPE: f32 = 0.32;
/// Half-extent (m) reserved in `survey.generated_only` around each pad.
const RESERVE_HALF_M: f64 = 12.0;

pub type Colour = [u8; 3];

const TIMBER: Colour = [118, 86, 56];
const TIMBER_DARK: Colour = [76, 54, 36];
const STEEL_GREY: Colour = [112, 118, 126];
const STEEL_DARK: Colour = [58, 62, 68];
const DERRICK_RED: Colour = [174, 52, 42];
const SAFETY_YELLOW: Colour = [214, 172, 48];
const TANK_TAN: Colour = [176, 168, 148];
const GRAVEL: Colour = [132, 126, 114];
const CONCRETE: Colour = [152, 150, 144];
/// Special colour key rendered with emissive flare material by the shell.
pub const FLARE_ORANGE: Colour = [255, 138, 36];

/// What kind of surface equipment sits on a scattered oilfield pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OilPadKind {
    WoodenDerrick,
    Pumpjack,
    LandRig,
    TankBattery,
}

/// One placed onshore oilfield pad in region-local metres.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlacedOilPad {
    pub at: Vec3,
    pub yaw: f32,
    pub kind: OilPadKind,
    pub flare: bool,
    pub seed: u32,
}

fn hash_u32(mut h: u32) -> u32 {
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h.wrapping_mul(0x297A_2D39)
}

fn unit(seed: u32, k: u32) -> f32 {
    let h = hash_u32(seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B));
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

fn choose_kind(year: CalendarYear, field: &RegionOilField, roll: f32) -> OilPadKind {
    if year < CalendarYear(field.wooden_until) {
        OilPadKind::WoodenDerrick
    } else if roll < 0.70 {
        OilPadKind::Pumpjack
    } else if roll < 0.88 {
        OilPadKind::TankBattery
    } else {
        OilPadKind::LandRig
    }
}

fn terrain_ok(source: &SettlementSource, x: f64, z: f64) -> Option<f32> {
    if source.works.reserved(x, z) || drawn_water(&source.grid, x, z).is_some() {
        return None;
    }
    let y = drawn_ground_m(&source.grid, &source.settings, x, z, 0);
    let dx = (drawn_ground_m(&source.grid, &source.settings, x + 8.0, z, 0) - y).abs() / 8.0;
    let dz = (drawn_ground_m(&source.grid, &source.settings, x, z + 8.0, 0) - y).abs() / 8.0;
    (dx.max(dz) <= MAX_SLOPE).then_some(y)
}

fn overlaps_built(survey: &Survey, x: f64, z: f64) -> bool {
    let rect = OrientedRect {
        centre: [x, z],
        half: [RESERVE_HALF_M, RESERVE_HALF_M],
        yaw: 0.0,
    };
    survey.blocks.overlaps(&rect)
        || survey.ground.overlaps(&rect)
        || survey.generated_only.overlaps(&rect)
        || survey.wayleaves.overlaps(&rect)
}

fn reserve_pad(survey: &mut Survey, x: f64, z: f64) {
    let h = RESERVE_HALF_M;
    let a = DVec2::new(x - h, z - h);
    let b = DVec2::new(x + h, z - h);
    let c = DVec2::new(x + h, z + h);
    let d = DVec2::new(x - h, z + h);
    let ground = Arc::make_mut(&mut survey.generated_only);
    ground.insert([a, b, c]);
    ground.insert([a, c, d]);
}

/// Deterministically scatters pads for active oilfields inside `key`, reserving their ground.
pub fn lay(
    source: &SettlementSource,
    key: SettlementTileKey,
    survey: &mut Survey,
    fields: &[RegionOilField],
) -> Vec<PlacedOilPad> {
    if fields.is_empty() {
        return Vec::new();
    }
    let rect = key.rect();
    let lo = DVec2::from(rect.min_m);
    let hi = lo + rect.size_m;
    let active: Vec<&RegionOilField> = fields.iter().filter(|f| f.may_overlap(lo, hi)).collect();
    if active.is_empty() {
        return Vec::new();
    }
    let year = source.grid.spec.snapshot.year();
    let grid_n = 5;
    let step = rect.size_m / f64::from(grid_n);
    let area_per_cell_km2 = (step * step) / 1_000_000.0;
    let mut out = Vec::new();
    for iz in 0..grid_n {
        for ix in 0..grid_n {
            if out.len() >= MAX_PADS_PER_TILE {
                return out;
            }
            let cell_seed = hash_u32(
                (key.ix as u32).wrapping_mul(73_856_093)
                    ^ (key.iz as u32).wrapping_mul(19_349_663)
                    ^ (ix as u32).wrapping_mul(83_492_791)
                    ^ (iz as u32).wrapping_mul(29_712_150),
            );
            let x = lo.x + (f64::from(ix) + 0.15 + 0.70 * f64::from(unit(cell_seed, 1))) * step;
            let z = lo.y + (f64::from(iz) + 0.15 + 0.70 * f64::from(unit(cell_seed, 2))) * step;
            let p = DVec2::new(x, z);
            let Some(field) = active.iter().copied().find(|f| f.contains(p)) else {
                continue;
            };
            let prob = (f64::from(field.density_per_km2) * area_per_cell_km2).clamp(0.0, 0.92);
            if f64::from(unit(cell_seed, 3)) > prob {
                continue;
            }
            let Some(y) = terrain_ok(source, x, z) else {
                continue;
            };
            if overlaps_built(survey, x, z) {
                continue;
            }
            let kind = choose_kind(year, field, unit(cell_seed, 4));
            let flare = matches!(kind, OilPadKind::LandRig)
                || (year >= CalendarYear(field.wooden_until)
                    && unit(cell_seed, 5) < field.flare_share);
            reserve_pad(survey, x, z);
            out.push(PlacedOilPad {
                at: Vec3::new(x as f32, y, z as f32),
                yaw: unit(cell_seed, 6) * TAU,
                kind,
                flare,
                seed: cell_seed,
            });
        }
    }
    out
}

fn add_box(b: &mut Builder, origin: Vec3, sin: f32, cos: f32, lo: Vec3, hi: Vec3) {
    let xform = |p: Vec3| origin + Vec3::new(p.x * cos - p.z * sin, p.y, p.x * sin + p.z * cos);
    let corners = [
        xform(Vec3::new(lo.x, lo.y, lo.z)),
        xform(Vec3::new(hi.x, lo.y, lo.z)),
        xform(Vec3::new(hi.x, lo.y, hi.z)),
        xform(Vec3::new(lo.x, lo.y, hi.z)),
        xform(Vec3::new(lo.x, hi.y, lo.z)),
        xform(Vec3::new(hi.x, hi.y, lo.z)),
        xform(Vec3::new(hi.x, hi.y, hi.z)),
        xform(Vec3::new(lo.x, hi.y, hi.z)),
    ];
    b.add(
        &corners,
        &[
            [4, 7, 6],
            [4, 6, 5],
            [0, 1, 2],
            [0, 2, 3],
            [0, 4, 5],
            [0, 5, 1],
            [2, 6, 7],
            [2, 7, 3],
            [1, 5, 6],
            [1, 6, 2],
            [3, 7, 4],
            [3, 4, 0],
        ],
    );
}

fn add_cylinder(
    b: &mut Builder,
    origin: Vec3,
    sc: (f32, f32),
    local_xz: Vec2,
    y_span: (f32, f32),
    r: f32,
    sides: usize,
) {
    let (sin, cos) = sc;
    let (y0, y1) = y_span;
    let mut pts = Vec::with_capacity(sides * 2 + 1);
    for i in 0..sides {
        let a = i as f32 * TAU / sides as f32;
        let lx = local_xz.x + r * a.cos();
        let lz = local_xz.y + r * a.sin();
        let rx = lx * cos - lz * sin;
        let rz = lx * sin + lz * cos;
        pts.push(origin + Vec3::new(rx, y0, rz));
        pts.push(origin + Vec3::new(rx, y1, rz));
    }
    let rx = local_xz.x * cos - local_xz.y * sin;
    let rz = local_xz.x * sin + local_xz.y * cos;
    let top_idx = sides * 2;
    pts.push(origin + Vec3::new(rx, y1, rz));
    let mut tris = Vec::with_capacity(sides * 3);
    for i in 0..sides {
        let j = (i + 1) % sides;
        tris.push([i * 2, i * 2 + 1, j * 2 + 1]);
        tris.push([i * 2, j * 2 + 1, j * 2]);
        tris.push([top_idx, j * 2 + 1, i * 2 + 1]);
    }
    b.add(&pts, &tris);
}

fn add_tapered_tower(
    b: &mut Builder,
    origin: Vec3,
    sc: (f32, f32),
    y0: f32,
    h: f32,
    halves: (f32, f32),
) {
    let (sin, cos) = sc;
    let (base_half, top_half) = halves;
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let b_lo = Vec3::new(sx * base_half - 0.35, y0, sz * base_half - 0.35);
        let b_hi = Vec3::new(sx * base_half + 0.35, y0 + h * 0.55, sz * base_half + 0.35);
        add_box(b, origin, sin, cos, b_lo, b_hi);
        let t_lo = Vec3::new(sx * top_half - 0.25, y0 + h * 0.45, sz * top_half - 0.25);
        let t_hi = Vec3::new(sx * top_half + 0.25, y0 + h, sz * top_half + 0.25);
        add_box(b, origin, sin, cos, t_lo, t_hi);
    }
    add_box(
        b,
        origin,
        sin,
        cos,
        Vec3::new(-base_half, y0 + h * 0.45, -base_half),
        Vec3::new(base_half, y0 + h * 0.49, base_half),
    );
    add_box(
        b,
        origin,
        sin,
        cos,
        Vec3::new(-top_half * 1.2, y0 + h, -top_half * 1.2),
        Vec3::new(top_half * 1.2, y0 + h + 0.8, top_half * 1.2),
    );
}

fn build_pad(parts: &mut HashMap<Colour, Builder>, pad: &PlacedOilPad, origin: Vec3) {
    let (sin, cos) = pad.yaw.sin_cos();
    let gravel = parts.entry(GRAVEL).or_default();
    add_box(
        gravel,
        origin,
        sin,
        cos,
        Vec3::new(-8.5, -0.5, -5.5),
        Vec3::new(8.5, 0.2, 5.5),
    );
    match pad.kind {
        OilPadKind::WoodenDerrick => {
            add_tapered_tower(
                parts.entry(TIMBER).or_default(),
                origin,
                (sin, cos),
                0.2,
                18.0,
                (2.8, 0.75),
            );
            add_box(
                parts.entry(TIMBER_DARK).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(3.2, 0.2, -2.2),
                Vec3::new(7.4, 3.0, 2.2),
            );
        }
        OilPadKind::Pumpjack => {
            add_box(
                parts.entry(CONCRETE).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(-3.8, 0.2, -1.1),
                Vec3::new(3.2, 0.65, 1.1),
            );
            // Samson post + gearbox.
            add_box(
                parts.entry(STEEL_DARK).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(-0.7, 0.65, -0.7),
                Vec3::new(0.7, 4.3, 0.7),
            );
            add_box(
                parts.entry(SAFETY_YELLOW).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(-3.2, 0.65, -0.8),
                Vec3::new(-1.6, 2.3, 0.8),
            );
            // Static pitched walking beam (seeded angle so fields look alive even batched).
            let tilt = 0.28 * ((pad.seed % 628) as f32 * 0.01).sin();
            add_box(
                parts.entry(STEEL_GREY).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(-3.0, 4.1 + tilt, -0.24),
                Vec3::new(2.9, 4.6 + tilt, 0.24),
            );
            add_box(
                parts.entry(SAFETY_YELLOW).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(2.7, 3.2 + tilt * 1.4, -0.32),
                Vec3::new(3.45, 5.0 + tilt * 1.4, 0.32),
            );
        }
        OilPadKind::TankBattery => {
            let tanks = parts.entry(TANK_TAN).or_default();
            for z in [-3.4, 0.0, 3.4] {
                add_cylinder(
                    tanks,
                    origin,
                    (sin, cos),
                    Vec2::new(0.0, z),
                    (0.2, 5.2),
                    1.65,
                    8,
                );
            }
        }
        OilPadKind::LandRig => {
            add_box(
                parts.entry(STEEL_DARK).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(-4.8, 0.2, -3.8),
                Vec3::new(4.8, 3.6, 3.8),
            );
            add_tapered_tower(
                parts.entry(DERRICK_RED).or_default(),
                origin,
                (sin, cos),
                3.6,
                28.0,
                (3.2, 0.9),
            );
            add_box(
                parts.entry(SAFETY_YELLOW).or_default(),
                origin,
                sin,
                cos,
                Vec3::new(-12.0, 0.2, -2.8),
                Vec3::new(-5.6, 2.8, 2.8),
            );
        }
    }
    if pad.flare {
        add_box(
            parts.entry(STEEL_DARK).or_default(),
            origin,
            sin,
            cos,
            Vec3::new(-6.6, 0.2, 3.8),
            Vec3::new(-6.2, 9.5, 4.2),
        );
        add_cylinder(
            parts.entry(FLARE_ORANGE).or_default(),
            origin,
            (sin, cos),
            Vec2::new(-6.4, 4.0),
            (9.4, 12.2),
            0.58,
            6,
        );
    }
}

/// Builds batched per-colour meshes for a tile's scattered oil pads relative to `tile_origin`.
pub fn model(pads: &[PlacedOilPad], tile_origin: DVec2) -> Vec<(Colour, Mesh)> {
    let mut parts: HashMap<Colour, Builder> = HashMap::new();
    for pad in pads {
        let rel = Vec3::new(
            pad.at.x - tile_origin.x as f32,
            pad.at.y,
            pad.at.z - tile_origin.y as f32,
        );
        build_pad(&mut parts, pad, rel);
    }
    parts
        .into_iter()
        .filter(|(_, b)| !b.is_empty())
        .map(|(c, b)| (c, b.mesh()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_at;
    use timefly_core::deep_time::CalendarYear;

    #[test]
    fn scatters_and_batches_oilfield_pads_by_era() {
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let field = RegionOilField {
            centre: DVec2::new(500.0, 500.0),
            axis: DVec2::X,
            semi_axes_m: DVec2::new(2000.0, 2000.0),
            built: CalendarYear(1900),
            gone: None,
            wooden_until: 1935,
            density_per_km2: 8.0,
            flare_share: 0.25,
            seed: 42,
        };
        let mut survey = Survey::default();
        let src = flat_source_at(0.0, 0.0, 20.0);
        let pads = lay(&src, key, &mut survey, &[field]);
        assert!(!pads.is_empty());
        assert!(pads.len() <= MAX_PADS_PER_TILE);
        let meshes = model(&pads, DVec2::ZERO);
        assert!(!meshes.is_empty());
    }
}
