use std::collections::HashMap;
use std::sync::OnceLock;

use bevy_math::DVec3;
use proptest::prelude::*;

use super::*;
use crate::geo::RenderDir;
use crate::hydrology::{CubeLattice, Down};
use crate::region::frame::RegionFrame;
use crate::region::grid::encode_river;
use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
use crate::terrain::detail::{DETAIL_ROUGH_M, DETAIL_SOFT_M, FINEST_QUAD_M, octave_weight};
use crate::vegetation::kinds::PlantKind;
use crate::vegetation::lattice::{TileRect, lattice_cells};
use crate::vegetation::params::tree_per_ha;
use crate::worldgen::generate::ecology::ecology_pass;
use crate::worldgen::generate::{RegionGenerator, RegionSpec};
use crate::worldgen::testkit::{FnField, RiverChain, dir, river_hydro};

const PLANT_CLASSES: [SizeClass; 3] = [SizeClass::Tree, SizeClass::Shrub, SizeClass::Ground];

/// A synthetic region at `centre` and `age`: every texel `biome` on `continent`, heights
/// `h(x, z)`, the ecology bytes `[0, continent, roughness, 255]` (no water, no riparian), no
/// ice. Inner 257 texels (1.17 km), apron 129 (18.75 km: its blend band, four apron texels
/// inside the inner field's edge, starts at 75 km).
pub(super) fn grid_with(
    centre: RenderDir,
    age: YearsBp,
    biome: BiomeClass,
    continent: Continent,
    roughness: u8,
    h: impl Fn(f64, f64) -> f32,
) -> RegionGrid {
    let era = vegetation_era(age);
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut elevation = Vec::with_capacity(n);
        for row in 0..res {
            for col in 0..res {
                let step = size_m / f64::from(res - 1);
                let (x, z) = (
                    -size_m / 2.0 + f64::from(col) * step,
                    -size_m / 2.0 + f64::from(row) * step,
                );
                elevation.push(h(x, z));
            }
        }
        let mut f = Field::dry(
            res,
            size_m,
            elevation,
            vec![[biome as u8, era as u8, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, continent as u8, roughness, 255];
        }
        f
    };
    RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(centre, age, 1)
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    }
}

/// Gentle rolling ground a few hundred metres up (slopes well under the trees' 0.5).
fn rolling(x: f64, z: f64) -> f32 {
    (400.0 + 60.0 * (x / 7_000.0).sin() * (z / 9_000.0).cos()) as f32
}

pub(super) fn field_of(grid: &RegionGrid) -> PlantField<'_> {
    PlantField::new(grid, LodSettings::region())
}

pub(super) fn tile(x: f64, z: f64, class: SizeClass) -> TileRect {
    TileRect {
        min_m: [x, z],
        size_m: class_tile_m(class),
    }
}

/// Every plant lies in its tile, is of the class and the field's era, and stands within its
/// kind's mix height range; its yaw is a turn.
fn assert_well_formed(field: &PlantField, class: SizeClass, t: TileRect, plants: &[Plant]) {
    for p in plants {
        assert!(t.contains(p.local_m.x, p.local_m.z), "{p:?} outside {t:?}");
        assert_eq!(p.kind.class(), class, "{p:?}");
        assert_eq!(p.era, vegetation_era(field.age), "{p:?}");
        assert!((0.0..std::f32::consts::TAU).contains(&p.yaw), "{p:?}: yaw");
        assert!(p.height_m > 0.0 && p.height_m.is_finite(), "{p:?}");
    }
}

#[test]
fn placement_is_deterministic() {
    let g = grid_with(
        dir(62.0, 27.0),
        YearsBp(0.0),
        BiomeClass::Boreal,
        Continent::Eurasia,
        100,
        rolling,
    );
    let f = field_of(&g);
    for class in PLANT_CLASSES {
        let t = tile(3_072.0, -12_288.0, class);
        let a = place_tile(&f, class, t);
        let b = place_tile(&f, class, t);
        assert!(!a.is_empty(), "{class:?}: no plants");
        assert_eq!(a, b, "{class:?}");
        assert_well_formed(&f, class, t, &a);
        // Stepped a few cells at a time, the same plants.
        let mut placer = TilePlacer::new(&f, class, t);
        let mut steps = 0;
        while !placer.step(&f, 7) {
            steps += 1;
        }
        assert!(placer.done() && steps > 10, "{steps} steps");
        assert_eq!(placer.finish(), a, "{class:?} stepped");
        // A field over another grid with the same contents: the same plants (nothing hangs
        // off the grid's address or a cache).
        let copy = g.clone();
        assert_eq!(place_tile(&field_of(&copy), class, t), a);
        println!("{class:?}: {} plants", a.len());
    }
    // Boreal is conifer-dominated.
    let trees = place_tile(&f, SizeClass::Tree, tile(0.0, 0.0, SizeClass::Tree));
    let conifers = trees
        .iter()
        .filter(|p| p.kind == PlantKind::ConiferTree)
        .count();
    assert!(
        conifers * 10 > trees.len() * 7,
        "{conifers} of {}",
        trees.len()
    );
}

/// The expected plants per hectare (the keep probabilities summed over a tile's cells, over
/// its area) are the mix's density at a cube face's centre and at its corner alike: the keep
/// test uses each cell's own area, which shrinks fivefold toward a corner while the cells
/// crowd in.
#[test]
fn expected_plants_per_hectare_are_uniform_across_a_cube_face() {
    let centre = RenderDir(DVec3::Z);
    let corner = RenderDir(DVec3::new(1.0, 1.0, 1.0).normalize());
    let near_corner = RenderDir(DVec3::new(0.97, 0.98, 1.0).normalize());
    let per_ha = f64::from(tree_per_ha(BiomeClass::TemperateBroadleaf));
    let flat = |_: f64, _: f64| 300.0f32;
    for (label, at) in [
        ("centre", centre),
        ("corner", corner),
        ("near the corner", near_corner),
    ] {
        let g = grid_with(
            at,
            YearsBp(0.0),
            BiomeClass::TemperateBroadleaf,
            Continent::Eurasia,
            0,
            flat,
        );
        let f = field_of(&g);
        let class = SizeClass::Tree;
        let (mut expected, mut grown, mut area_ha) = (0.0, 0usize, 0.0);
        for k in 0..6 {
            let t = tile(-768.0 + 256.0 * f64::from(k), 512.0, class);
            for cell in lattice_cells(&f.basis, t, class.cell_m()) {
                let d = decide_cell(&f, class, &cell, &[], true);
                expected += d.p;
                grown += usize::from(d.plant.is_some());
            }
            area_ha += t.size_m * t.size_m / 1e4;
        }
        let density = expected / area_ha;
        println!(
            "{label}: expected {density:.2}/ha, grown {:.2}/ha",
            grown as f64 / area_ha
        );
        assert!(
            (density / per_ha - 1.0).abs() < 0.005,
            "{label}: expected {density}/ha, the mix's {per_ha}"
        );
        // And the counts follow (about 9,800 trees: ±3%).
        let counted = grown as f64 / area_ha;
        assert!(
            (counted / per_ha - 1.0).abs() < 0.03,
            "{label}: {counted}/ha grown"
        );
    }
}

/// Dry banks grow more trees and shrubs (`× (1 + 2 riparian)`): a hot desert with every
/// texel's riparian byte at 255 against one at 0.
#[test]
fn a_desert_bank_is_greener_than_the_desert() {
    let count = |riparian: u8, class: SizeClass| {
        let mut g = grid_with(
            dir(32.0, -112.5),
            YearsBp(0.0),
            BiomeClass::HotDesert,
            Continent::Americas,
            60,
            rolling,
        );
        for f in [&mut g.inner, &mut g.apron] {
            for e in f.ecology_mut().iter_mut() {
                e[ECOLOGY_RIPARIAN] = riparian;
            }
        }
        let f = field_of(&g);
        let mut n = 0;
        for k in 0..4 {
            let step = class_tile_m(class);
            n += place_tile(&f, class, tile(step * f64::from(k), 0.0, class)).len();
        }
        n
    };
    let (dry, bank) = (count(0, SizeClass::Shrub), count(255, SizeClass::Shrub));
    let (dry_trees, bank_trees) = (count(0, SizeClass::Tree), count(255, SizeClass::Tree));
    println!("shrubs {dry} -> {bank}, trees {dry_trees} -> {bank_trees}");
    let ratio = bank as f64 / dry as f64;
    assert!(dry > 0 && (2.6..3.4).contains(&ratio), "{dry} -> {bank}");
    assert!(bank_trees > dry_trees, "{dry_trees} -> {bank_trees}");
    // Ground plants have no riparian gain.
    assert_eq!(count(0, SizeClass::Ground), count(255, SizeClass::Ground));
}

/// `ground_factor` gets the effective biome: a Flowering-plants savanna is open woodland
/// (TemperateBroadleaf, dryness 0), so a riparian byte (which the generator would not write
/// there, but a stale or foreign grid might) grows nothing extra. The raw savanna's dryness
/// (0.5) would triple its trees.
#[test]
fn the_riparian_gain_follows_the_effective_biome() {
    let place = |riparian: u8| {
        let mut g = grid_with(
            dir(5.0, 20.0),
            YearsBp::from_myr(50.0),
            BiomeClass::MonsoonSavanna,
            Continent::Africa,
            60,
            rolling,
        );
        for f in [&mut g.inner, &mut g.apron] {
            for e in f.ecology_mut().iter_mut() {
                e[ECOLOGY_RIPARIAN] = riparian;
            }
        }
        let f = field_of(&g);
        let t = tile(0.0, 0.0, SizeClass::Tree);
        place_tile(&f, SizeClass::Tree, t)
    };
    let (dry, bank) = (place(0), place(255));
    assert!(!dry.is_empty());
    assert_eq!(dry, bank);
}

/// A grid with drawn water: ground falling into a lake 2.7 km across at (10 km, 0), level
/// 199 m, and a 40 m river running north–south at x = −10 km (a sub-texel ribbon, its surface
/// 0.5 m over the texels' carved ground), on temperate broadleaf in `age`'s era.
fn water_grid(age: YearsBp) -> RegionGrid {
    let lake = [10_000.0, 0.0];
    let river_x = -10_000.0;
    let ground = move |x: f64, z: f64| {
        let r = (x - lake[0]).hypot(z - lake[1]);
        (190.0 + (r / 300.0).min(40.0)) as f32
    };
    let mut g = grid_with(
        dir(48.0, 10.0),
        age,
        BiomeClass::TemperateBroadleaf,
        Continent::Eurasia,
        80,
        ground,
    );
    let hw = 20.0;
    for f in [&mut g.inner, &mut g.apron] {
        for row in 0..f.res() {
            for col in 0..f.res() {
                let i = (row * f.res() + col) as usize;
                let (x, z) = f.local_of(row, col);
                if (x - lake[0]).hypot(z - lake[1]) <= 3_000.0 && f.elevation_m()[i] < 199.0 {
                    f.water_level_m_mut()[i] = 199.0;
                }
                let offset = x - river_x;
                if offset.abs() <= hw + 2.0 * f.spacing_m() {
                    f.river_mut()[i] =
                        encode_river((hw - offset.abs()) as f32, 0.0, 0.4, offset as f32);
                    f.water_level_m_mut()[i] = f.elevation_m()[i] + 0.5;
                }
            }
        }
        ecology_pass(f);
    }
    g
}

fn modern_water_grid() -> &'static RegionGrid {
    static GRID: OnceLock<RegionGrid> = OnceLock::new();
    GRID.get_or_init(|| water_grid(YearsBp(0.0)))
}

/// Whether the point is in drawn water, as placement's rule reads it.
pub(super) fn in_drawn_water(grid: &RegionGrid, x: f64, z: f64) -> bool {
    blended_surface_m(grid, x, z) > blended_height_m(grid, x, z) + DRAWN_WATER_M
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Tiles over the lake's shore and across the river: no plant stands in drawn water.
    #[test]
    fn no_plant_stands_in_drawn_water(
        lake in proptest::bool::ANY,
        along in -1.0f64..1.0,
        across in -1.0f64..1.0,
        class in 0usize..3,
    ) {
        let g = modern_water_grid();
        let f = field_of(g);
        let class = PLANT_CLASSES[class];
        let size = class_tile_m(class);
        // A tile within a tile's width of the lake's shore (r ≈ 2.7 km) or the river's line.
        let (x, z) = if lake {
            let a = along * std::f64::consts::PI;
            let r = 2_700.0 + across * size;
            (10_000.0 + r * a.cos(), r * a.sin())
        } else {
            (-10_000.0 + across * size, along * 5_000.0)
        };
        let t = TileRect { min_m: [x - size / 2.0, z - size / 2.0], size_m: size };
        for p in place_tile(&f, class, t) {
            prop_assert!(!in_drawn_water(g, p.local_m.x, p.local_m.z), "{:?}", p);
        }
    }
}

/// Compare the same forest cells with and without a straight 40 m river.
#[test]
fn trees_leave_height_dependent_clearance_at_both_river_banks() {
    let wet = field_of(modern_water_grid());
    let mut dry_grid = water_grid(YearsBp(0.0));
    for f in [&mut dry_grid.inner, &mut dry_grid.apron] {
        f.river_mut().fill(crate::region::grid::RIVER_NONE);
        f.water_level_m_mut().fill(0.0);
    }
    let dry = field_of(&dry_grid);
    let (mut excluded, mut beyond) = ([0; 2], [0; 2]);
    for row in 0..4 {
        let t = tile(-10_128.0, f64::from(row) * 256.0, SizeClass::Tree);
        let trees: std::collections::HashSet<_> = place_tile(&wet, SizeClass::Tree, t)
            .into_iter()
            .map(|p| p.seed)
            .collect();
        for p in place_tile(&dry, SizeClass::Tree, t) {
            let offset = p.local_m.x + 10_000.0;
            // The packed ribbon and offset round to f16 before interpolation.
            let bank_distance =
                -f64::from(blended_water(modern_water_grid(), p.local_m.x, p.local_m.z).ribbon_m);
            assert!((bank_distance - (offset.abs() - 20.0)).abs() < 1.0);
            if bank_distance < 0.0 {
                continue;
            }
            let side = usize::from(offset > 0.0);
            if bank_distance <= 2.0 + 0.5 * f64::from(p.height_m) {
                assert!(
                    !trees.contains(&p.seed),
                    "tree at {bank_distance} m from bank"
                );
                excluded[side] += 1;
            } else {
                assert!(
                    trees.contains(&p.seed),
                    "missing tree {bank_distance} m inland"
                );
                beyond[side] += 1;
            }
        }
    }
    assert!(excluded.into_iter().all(|n| n > 0), "{excluded:?}");
    assert!(beyond.into_iter().all(|n| n > 0), "{beyond:?}");
}

/// Far crowns and full trees share positions, species, height and bank clearances.
#[test]
fn canopy_samples_real_trees_across_tiles_and_the_river() {
    let grid = modern_water_grid();
    let field = field_of(grid);
    let rect = TileRect {
        min_m: [-10_256.0, -256.0],
        size_m: 512.0,
    };
    let sample = |tile| {
        let mut work = TilePlacer::canopy(&field, tile);
        while !work.step(&field, 7) {}
        work.finish()
    };
    let crowns = sample(rect);
    assert!(crowns.len() > 20);
    // A coarse group owns its sampled tree cells just across the coarse tile's edge.
    let near = place_tile(
        &field,
        SizeClass::Tree,
        TileRect {
            min_m: [-10_336.0, -336.0],
            size_m: 672.0,
        },
    );
    let near: HashMap<_, _> = near
        .into_iter()
        .map(|p| (p.local_m.to_array().map(f64::to_bits), p))
        .collect();
    let mut parts = HashMap::new();
    for x in [0., 256.] {
        for z in [0., 256.] {
            for p in sample(TileRect {
                min_m: [rect.min_m[0] + x, rect.min_m[1] + z],
                size_m: 256.,
            }) {
                assert!(
                    parts
                        .insert(p.local_m.to_array().map(f64::to_bits), p)
                        .is_none()
                );
            }
        }
    }
    assert_eq!(parts.len(), crowns.len());
    for p in crowns {
        let key = p.local_m.to_array().map(f64::to_bits);
        assert_eq!(near.get(&key), Some(&p));
        assert_eq!(parts.get(&key), Some(&p));
        let bank = -(blended_water(grid, p.local_m.x, p.local_m.z).ribbon_m);
        assert!(bank > 2.0 + 0.5 * p.height_m);
    }
}

/// The rule is engaged: tiles straddling the shore and the river hold cells in drawn water,
/// which grow nothing, and plants within a few metres of it.
#[test]
fn the_water_rule_bites_at_the_shore() {
    let g = modern_water_grid();
    let f = field_of(g);
    let class = SizeClass::Shrub;
    let (mut wet_cells, mut near_plants) = (0, 0);
    for (x, z) in [
        (10_000.0 + 2_700.0, 0.0),
        (10_000.0, -2_700.0),
        (-10_000.0, 1_000.0),
    ] {
        let t = TileRect {
            min_m: [x - 32.0, z - 32.0],
            size_m: 64.0,
        };
        for cell in lattice_cells(&f.basis, t, class.cell_m()) {
            let d = decide(&f, class, &cell);
            let (px, pz) = f.basis.dir_to_local(cell.dir).unwrap();
            if in_drawn_water(g, px, pz) {
                // Cells the keep test already turned down never ask.
                assert!(d.plant.is_none(), "{d:?}");
                if d.keep < d.p {
                    assert!(d.in_water, "{d:?}");
                    wet_cells += 1;
                }
            } else if let Some(p) = d.plant
                && (-3.0..=3.0).any_within(|dx, dz| in_drawn_water(g, px + dx, pz + dz))
            {
                let _ = p;
                near_plants += 1;
            }
        }
    }
    println!("{wet_cells} cells in drawn water, {near_plants} plants within 3 m of it");
    assert!(
        wet_cells > 50 && near_plants > 5,
        "{wet_cells}, {near_plants}"
    );
}

#[test]
fn bulrushes_follow_modern_river_and_lake_banks() {
    let grid = modern_water_grid();
    let field = field_of(grid);
    for x in [-9_980.0, 12_700.0, 0.0] {
        let tile = TileRect {
            min_m: [x - 48.0, -48.0],
            size_m: 96.0,
        };
        let plants = place_tile(&field, SizeClass::Ground, tile);
        let rushes: Vec<_> = plants
            .iter()
            .filter(|p| p.kind == PlantKind::Bulrush)
            .collect();
        assert_eq!(!rushes.is_empty(), x != 0.0, "bank at {x}");
        for p in rushes {
            let (px, pz) = (p.local_m.x, p.local_m.z);
            assert!((1.2..=2.2).contains(&p.height_m));
            assert!(near_drawn_water(grid, px, pz));
            assert!(!in_drawn_water(grid, px, pz));
        }
        let ancient = PlantField {
            age: YearsBp::from_myr(100.0),
            ..field_of(grid)
        };
        assert!(
            place_tile(&ancient, SizeClass::Ground, tile)
                .iter()
                .all(|p| p.kind != PlantKind::Bulrush)
        );
    }
}

/// No tree, shrub or grass stands in the strip of beach the swash floods at its top (bug shots
/// of 2026-12-03: a Lake Erie forest whose trunks and ferns stood in the swash), and the strip
/// is there to keep them out of: cells on the lake's shore are turned down for it.
#[test]
fn no_plant_stands_in_the_swash() {
    let g = modern_water_grid();
    let f = field_of(g);
    let mut swash_cells = 0;
    for class in PLANT_CLASSES {
        for (x, z) in [(10_000.0 + 2_700.0, 0.0), (10_000.0, -2_700.0)] {
            let t = TileRect {
                min_m: [x - 48.0, z - 48.0],
                size_m: 96.0,
            };
            for cell in lattice_cells(&f.basis, t, class.cell_m()) {
                let d = decide(&f, class, &cell);
                swash_cells += usize::from(d.in_swash);
                if let Some(p) = d.plant
                    && !matches!(
                        p.kind,
                        PlantKind::MicrobialMat | PlantKind::EarlyStalk | PlantKind::Bulrush
                    )
                {
                    let crest = swash_crest_m(g, p.local_m.x, p.local_m.z);
                    assert!(crest <= 0.0, "{p:?}: the swash covers it by {crest} m");
                }
            }
        }
    }
    println!("{swash_cells} cells in the swash");
    assert!(swash_cells > 20, "{swash_cells}");
}

/// Probing a square around a point.
trait AnyWithin {
    fn any_within(self, f: impl Fn(f64, f64) -> bool) -> bool;
}

impl AnyWithin for std::ops::RangeInclusive<f64> {
    fn any_within(self, f: impl Fn(f64, f64) -> bool) -> bool {
        let (lo, hi) = (*self.start(), *self.end());
        let steps = 12;
        (0..=steps).any(|i| {
            (0..=steps).any(|j| {
                let dx = lo + (hi - lo) * f64::from(i) / f64::from(steps);
                let dz = lo + (hi - lo) * f64::from(j) / f64::from(steps);
                f(dx, dz)
            })
        })
    }
}

/// Microbial mats (Barren and Early plants) and the early stalked plants grow only within
/// 20 m of drawn water; moss away from it is untouched.
#[test]
fn shore_kinds_grow_only_near_drawn_water() {
    for age in [YearsBp::from_myr(500.0), YearsBp::from_myr(400.0)] {
        let g = water_grid(age);
        let f = field_of(&g);
        let class = SizeClass::Ground;
        let mut shore = 0;
        let mut moss_far = 0;
        // Across the lake's shore and the river, and far inland.
        for (x, z) in [
            (10_000.0 + 2_690.0, 0.0),
            (-10_000.0 - 8.0, 4_000.0),
            (0.0, 40_000.0),
        ] {
            for k in 0..8 {
                let t = tile(x + 16.0 * f64::from(k) - 64.0, z, class);
                for p in place_tile(&f, class, t) {
                    let (px, pz) = (p.local_m.x, p.local_m.z);
                    match p.kind {
                        PlantKind::MicrobialMat | PlantKind::EarlyStalk => {
                            shore += 1;
                            assert!(
                                (-SHORE_REACH_M..=SHORE_REACH_M)
                                    .any_within(|dx, dz| in_drawn_water(&g, px + dx, pz + dz)),
                                "{p:?}: no drawn water within 20 m"
                            );
                        }
                        PlantKind::Moss if pz > 30_000.0 => moss_far += 1,
                        _ => {}
                    }
                }
            }
        }
        println!(
            "{} Ma: {shore} shore plants, {moss_far} moss far inland",
            age.myr()
        );
        assert!(shore > 10, "{} Ma: {shore} shore plants", age.myr());
        if vegetation_era(age) == VegetationEra::EarlyPlants {
            assert!(moss_far > 20, "{moss_far}");
        }
    }
    // The probe agrees with a brute-force search on both sides of its reach.
    let g = water_grid(YearsBp::from_myr(500.0));
    let shore_x = (0..4_000)
        .map(|k| -10_000.0 + 20.0 + f64::from(k) * 0.01)
        .find(|&x| !in_drawn_water(&g, x, 100.0))
        .expect("the river's east bank");
    assert!(near_drawn_water(&g, shore_x + SHORE_REACH_M - 0.5, 100.0));
    assert!(!near_drawn_water(&g, shore_x + SHORE_REACH_M + 0.5, 100.0));
}

/// The relief amplitude (m) LOD `lod` drops against LOD 0 on ground of `roughness` and
/// `water_fade` (0..1): each octave's amplitude times the weight it loses at that LOD's quad.
pub(super) fn dropped_relief_m(lod: u32, roughness: f32, water_fade: f32) -> f32 {
    let fade = {
        let t = ((water_fade - 0.5) / 0.5).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let quad = FINEST_QUAD_M * (1u32 << lod) as f32;
    (0..4)
        .map(|k| {
            let amp = DETAIL_SOFT_M[k] + (DETAIL_ROUGH_M[k] - DETAIL_SOFT_M[k]) * roughness;
            amp * fade * (octave_weight(k, FINEST_QUAD_M) - octave_weight(k, quad))
        })
        .sum()
}

/// Every plant's base is set 3% of its height into the full-detail drawn ground, and lies
/// within the relief LOD `L` drops (plus 5 cm for the coarser triangles' sag and 3% of its
/// height) of the ground LOD `L` draws, for LODs 0–6 (out past the trees' 1.2 km range), on
/// rough hills.
#[test]
fn plants_seat_within_tolerance_on_every_ring() {
    let hills = |x: f64, z: f64| {
        (900.0 + 250.0 * (x / 2_000.0).sin() * (z / 2_600.0).cos() + 0.02 * x) as f32
    };
    let g = grid_with(
        dir(46.5, 8.0),
        YearsBp(0.0),
        BiomeClass::TemperateBroadleaf,
        Continent::Eurasia,
        255,
        hills,
    );
    let f = field_of(&g);
    let s = f.settings;
    let mut worst = [0.0f32; 7];
    let mut n = 0;
    for class in PLANT_CLASSES {
        for k in 0..3 {
            let t = tile(
                1_000.0 + 700.0 * f64::from(k),
                -3_000.0 + 450.0 * f64::from(k),
                class,
            );
            for p in place_tile(&f, class, t) {
                n += 1;
                let (x, z) = (p.local_m.x, p.local_m.z);
                let ground0 = drawn_ground_m(&g, &s, x, z, 0);
                let embed = PLANT_EMBED * p.height_m;
                assert_eq!(p.local_m.y, f64::from(ground0) - f64::from(embed), "{p:?}");
                for lod in 0..=6u32 {
                    let drawn = drawn_ground_m(&g, &s, x, z, lod);
                    let off = (p.local_m.y as f32 - drawn).abs();
                    let bound = dropped_relief_m(lod, 1.0, 1.0) + 0.05 + embed;
                    assert!(off <= bound, "LOD {lod}: {p:?} {off} m off (bound {bound})");
                    worst[lod as usize] = worst[lod as usize].max(off - embed);
                }
            }
        }
    }
    println!("{n} plants; worst offsets less the embedding by LOD: {worst:?}");
    // The dropped octaves stay within 0.33 m out to LOD 4 (shrubs' and ground plants' rings);
    // LODs 5 and 6, which draw only trees, drop the 18 m octave too.
    for lod in 0..=4 {
        assert!(dropped_relief_m(lod, 1.0, 1.0) <= 0.33 + 1e-6, "LOD {lod}");
    }
    assert!(n > 1_000, "{n} plants");
    // Not vacuous: the coarse rings do differ from LOD 0.
    assert!(worst[6] > 0.2, "{worst:?}");
}

/// Two regions 100 km apart over a steppe valley with a river (the real generator and its
/// ecology pass): in their shared 256 m square they list the same cells, and every cell grows
/// the same kind with the same seed, its position within 1e-6 m through its direction, except
/// cells whose outcome turns on the two regions' interpolated fields: a keep value between the
/// two probabilities, a different category, or a different water answer.
#[test]
fn overlapping_regions_grow_the_same_plants() {
    let a = dir(40.0, -100.0);
    let frame = RegionFrame { center: a };
    let basis = frame.basis();
    let b = frame.local_to_dir(100_000.0, 0.0);
    // A river along z = 1.5 km of A's frame, flowing east on a gentle bed in a V valley.
    let lattice = CubeLattice { n: 900 };
    let river_z = 1_500.0;
    let mut nodes: Vec<u32> = Vec::new();
    for k in 0..=400 {
        let v = lattice.nearest(basis.local_to_dir(-150_000.0 + 1000.0 * f64::from(k), river_z));
        if nodes.last() != Some(&v) {
            nodes.push(v);
        }
    }
    let mouth = nodes.pop().expect("nodes");
    let bed = |x: f64| 600.0 - 1e-3 * x;
    let chain = RiverChain {
        q: vec![400.0; nodes.len()],
        bed: nodes
            .iter()
            .map(|&v| bed(basis.dir_to_local(lattice.dir(v)).expect("near").0) as f32)
            .collect(),
        nodes,
        end: Down::Ocean(mouth),
    };
    let hydro = river_hydro(lattice, &[chain], vec![]);
    let floor = move |d: RenderDir| {
        let (x, z) = basis.dir_to_local(d).unwrap_or((0.0, 0.0));
        bed(x) + 5.0 + 0.02 * (z - river_z).abs()
    };
    let coarse = FnField {
        f: floor,
        spacing_m: 1852.0,
        koppen: Some(7),
    };
    let spec = |centre| RegionSpec {
        center: centre,
        snapshot: YearsBp(0.0),
        seed: 7,
        inner_res: 1025,
        apron_res: 513,
        sea_level_anomaly_m: 0.0,
    };
    let ga = RegionGenerator::new(spec(a), &coarse, Some(&hydro)).finish();
    let gb = RegionGenerator::new(spec(b), &coarse, Some(&hydro)).finish();
    let (fa, fb) = (field_of(&ga), field_of(&gb));
    // The river's north bank where it crosses x = 50 km in A (it meanders off its valley's
    // axis).
    let bank_z = (0..12_000)
        .map(|k| river_z - 3_000.0 + 0.5 * f64::from(k))
        .find(|&z| in_drawn_water(&ga, 50_128.0, z))
        .expect("the river crosses x = 50 km");
    // At this latitude the projected texel centres differ. Compare the location
    // of the dry bank's half-height transition to within one 293 m inner texel.
    let edge = |grid: &RegionGrid, basis: &crate::region::frame::FrameBasis| {
        let read = |z: f64| {
            let (x, z) = basis
                .dir_to_local(fa.basis.local_to_dir(50_128.0, z))
                .unwrap();
            blended_byte(grid, x, z, |field, i| field.ecology()[i][ECOLOGY_RIPARIAN])
        };
        let peak = (0..81)
            .map(|k| read(bank_z - 2_000.0 + 50.0 * f64::from(k)))
            .fold(0.0f32, f32::max);
        assert!(peak > 0.1);
        (0..81)
            .map(|k| bank_z - 2_000.0 + 50.0 * f64::from(k))
            .find(|&z| read(z) >= peak / 2.0)
            .unwrap()
    };
    assert!(
        (edge(&ga, &fa.basis) - edge(&gb, &fb.basis)).abs()
            <= ga.inner.size_m / f64::from(ga.inner.res() - 1)
    );
    let (mut cells, mut differ, mut grown, mut sloped, mut wet) = (0, 0, 0, 0, 0);
    for class in PLANT_CLASSES {
        // The shared square, by A's coordinates, over the river's bank and its riparian band;
        // ground plants over a quarter of it.
        let size = if class == SizeClass::Ground {
            64.0
        } else {
            256.0
        };
        let t = TileRect {
            min_m: [50_128.0 - size / 2.0, bank_z - size / 2.0],
            size_m: size,
        };
        let listed: Vec<LatticeCell> = lattice_cells(&fa.basis, t, class.cell_m()).collect();
        // Region B lists the same cells over a square covering A's.
        let corners = [(0.0, 0.0), (size, 0.0), (0.0, size), (size, size)].map(|(dx, dz)| {
            let d = fa.basis.local_to_dir(t.min_m[0] + dx, t.min_m[1] + dz);
            fb.basis.dir_to_local(d).unwrap()
        });
        let lo = |k: usize| {
            corners
                .iter()
                .map(|c| [c.0, c.1][k])
                .fold(f64::MAX, f64::min)
        };
        let hi = |k: usize| {
            corners
                .iter()
                .map(|c| [c.0, c.1][k])
                .fold(f64::MIN, f64::max)
        };
        let tb = TileRect {
            min_m: [lo(0) - 10.0, lo(1) - 10.0],
            size_m: (hi(0) - lo(0)).max(hi(1) - lo(1)) + 20.0,
        };
        let in_b: HashMap<(u8, [i64; 2]), LatticeCell> =
            lattice_cells(&fb.basis, tb, class.cell_m())
                .map(|c| ((c.face, c.ij), c))
                .collect();
        // Region B's own placement over its square, by cell seed, for the placed plants.
        let mut placed_b: HashMap<u32, Vec<Plant>> = HashMap::new();
        for p in place_tile(&fb, class, tb) {
            placed_b.entry(p.seed).or_default().push(p);
        }
        let placed_a = place_tile(&fa, class, t);
        let mut from_cells = Vec::new();
        for c in &listed {
            let other = in_b.get(&(c.face, c.ij)).expect("region B lists the cell");
            assert_eq!((other.seed, other.dir.0), (c.seed, c.dir.0));
            cells += 1;
            let (da, db) = (decide(&fa, class, c), decide(&fb, class, c));
            if let Some(p) = da.plant {
                from_cells.push(p);
            }
            let ramp = |d: &Decision| d.p > 0.0 && d.p < 1.0;
            if ramp(&da) && da.p != db.p {
                sloped += 1;
            }
            wet += usize::from(da.in_water);
            match (da.plant, db.plant) {
                (Some(pa), Some(pb)) if pa.kind == pb.kind && pa.seed == pb.seed => {
                    grown += 1;
                    let d = fa.basis.local_to_dir(pa.local_m.x, pa.local_m.z);
                    let (x, z) = fb.basis.dir_to_local(d).unwrap();
                    assert!(
                        (x - pb.local_m.x).hypot(z - pb.local_m.z) < 1e-6,
                        "{pa:?} vs {pb:?}"
                    );
                    assert_eq!((pa.height_m, pa.yaw), (pb.height_m, pb.yaw));
                    // Region B's own tile placed it too.
                    assert!(
                        placed_b
                            .get(&pb.seed)
                            .is_some_and(|v| v.iter().any(|q| q.local_m == pb.local_m)),
                        "{pb:?} not in B's tile"
                    );
                }
                (None, None) => {}
                _ => {
                    differ += 1;
                    let crossed = (da.keep < da.p) != (db.keep < db.p);
                    let category = da.biome != db.biome || da.continent != db.continent;
                    let water = da.in_water != db.in_water || da.near_water != db.near_water;
                    assert!(
                        crossed || category || water,
                        "an unexplained difference: {da:?} vs {db:?}"
                    );
                }
            }
        }
        assert_eq!(
            from_cells, placed_a,
            "{class:?}: place_tile is its cells' decisions"
        );
    }
    println!(
        "{cells} cells, {grown} grow alike, {differ} differ; {sloped} on a ramp whose inputs \
         differ, {wet} in drawn water"
    );
    assert!(grown > 2_000, "{grown} plants");
    assert!(
        (differ as f64) < 0.01 * grown as f64,
        "{differ} of {grown} differ"
    );
    // Not vacuous: the riparian band's slope crosses the square, read from each region's field.
    assert!(
        sloped > 100 && wet > 20,
        "{sloped} cells on a ramp, {wet} in drawn water"
    );
}

/// Ruling R9-2: barrel cacti (the cactus mesh's barrel variant, picked by the seed as the shell
/// picks it) stand 0.3–1.5 m, while saguaros keep the kind's full range.
#[test]
fn barrel_cacti_stand_low() {
    use crate::vegetation::kinds::{BARREL_CACTUS_VARIANT, plant_variant};
    let g = grid_with(
        dir(32.0, -112.5),
        YearsBp(0.0),
        BiomeClass::HotDesert,
        Continent::Americas,
        60,
        rolling,
    );
    let f = field_of(&g);
    let (mut barrels, mut tall_saguaros) = (0, 0);
    for k in 0..40 {
        let t = tile(64.0 * f64::from(k), 0.0, SizeClass::Shrub);
        for p in place_tile(&f, SizeClass::Shrub, t) {
            if p.kind != PlantKind::Cactus {
                continue;
            }
            if plant_variant(p.seed) == BARREL_CACTUS_VARIANT {
                barrels += 1;
                assert!((0.3..=1.5).contains(&p.height_m), "{p:?}");
            } else if p.height_m > 1.5 {
                tall_saguaros += 1;
            }
        }
    }
    println!("{barrels} barrels, {tall_saguaros} tall columns");
    assert!(
        barrels > 10 && tall_saguaros > 10,
        "{barrels}, {tall_saguaros}"
    );
}

/// Ruling R9-2: in the Americas' hot deserts palms grow only on riparian bands (fan-palm
/// oases); the open desert's trees are small broadleaf trees (palo verde, mesquite). The Old
/// World's hot deserts keep their date palms.
#[test]
fn american_desert_palms_need_water() {
    let trees = |continent: Continent, riparian: u8| {
        let mut g = grid_with(
            dir(32.0, -112.5),
            YearsBp(0.0),
            BiomeClass::HotDesert,
            continent,
            60,
            rolling,
        );
        for f in [&mut g.inner, &mut g.apron] {
            for e in f.ecology_mut().iter_mut() {
                e[ECOLOGY_RIPARIAN] = riparian;
            }
        }
        let f = field_of(&g);
        let mut v = Vec::new();
        for k in 0..30 {
            let t = tile(256.0 * f64::from(k), 0.0, SizeClass::Tree);
            v.extend(place_tile(&f, SizeClass::Tree, t));
        }
        v
    };
    let palms = |v: &[Plant]| v.iter().filter(|p| p.kind == PlantKind::Palm).count();
    let open = trees(Continent::Americas, 0);
    assert!(open.len() > 50, "{} trees", open.len());
    assert_eq!(palms(&open), 0);
    assert!(
        open.iter()
            .all(|p| p.kind == PlantKind::BroadleafTree && p.height_m <= 6.0),
        "open-desert trees are small broadleaf"
    );
    let oasis = trees(Continent::Americas, 255);
    assert!(
        palms(&oasis) * 3 > oasis.len(),
        "{} of {}",
        palms(&oasis),
        oasis.len()
    );
    let sahara = trees(Continent::Africa, 0);
    assert!(
        palms(&sahara) * 5 > sahara.len(),
        "{} of {}",
        palms(&sahara),
        sahara.len()
    );
}

/// The plants of `class` in a 4 × 4 patch of broadleaf forest whose every texel holds `landuse`.
fn forest_plants(landuse: [u8; 4], class: SizeClass) -> Vec<Plant> {
    let mut g = grid_with(
        dir(48.0, 10.0),
        YearsBp(0.0),
        BiomeClass::TemperateBroadleaf,
        Continent::Eurasia,
        60,
        rolling,
    );
    for f in [&mut g.inner, &mut g.apron] {
        f.landuse_mut().fill(landuse);
    }
    let f = field_of(&g);
    // A holding spans four parcels. Space the same sixteen samples across
    // independent blocks, including the smaller 64 m shrub tiles.
    let step = class_tile_m(class).max(768.);
    (0..16)
        .flat_map(|k| {
            place_tile(
                &f,
                class,
                tile(step * f64::from(k % 4), step * f64::from(k / 4), class),
            )
        })
        .collect()
}

/// M5 Task 9: the same cells with 80% of the land cleared keep about a fifth of their trees and
/// shrubs (loosely: whole parcels go, so nearby plants share a decision); ground plants
/// are left to the paint (R17).
#[test]
fn cleared_land_has_fewer_trees() {
    let cleared = [100, 60, 43, 203];
    for class in [SizeClass::Tree, SizeClass::Shrub] {
        let (wild, kept) = (
            forest_plants([0; 4], class).len(),
            forest_plants(cleared, class).len(),
        );
        let ratio = kept as f64 / wild as f64;
        println!("{class:?}: {wild} -> {kept}");
        assert!(
            wild > 200 && (0.12..0.3).contains(&ratio),
            "{class:?}: {wild} -> {kept}"
        );
    }
    assert_eq!(
        forest_plants([0; 4], SizeClass::Ground),
        forest_plants(cleared, SizeClass::Ground)
    );
    // Fully cleared land grows no trees.
    assert!(forest_plants([254, 0, 0, 254], SizeClass::Tree).is_empty());
}

/// M5 Task 9: trees and shrubs stand only in parcels the terrain paint leaves wild, never in a
/// farmed one, and there are still some (the wild parcels keep the forest).
#[test]
fn trees_stay_off_farmed_parcels() {
    let half_farmed = [80, 47, 0, 127];
    for class in [SizeClass::Tree, SizeClass::Shrub] {
        let plants = forest_plants(half_farmed, class);
        assert!(plants.len() > 40, "{class:?}: {}", plants.len());
        for p in &plants {
            let xz = [p.local_m.x as f32, p.local_m.z as f32];
            assert!(
                !crate::landuse::parcels::farmed(xz, 80.0 / 254.0, 47.0 / 254.0),
                "{class:?} at {xz:?}"
            );
        }
    }
}

/// Nor in the grassy margin where a wood meets a field: the paint stops the wood at a ragged
/// line inside the wild parcel and draws grass out to the field, and trees standing on that grass
/// read as trees in the field (bug shots of Finland, 2026-12-04). The layout has margins to keep
/// out of: over a 2 km square, well over a thousand sample points fall in one.
#[test]
fn trees_stay_out_of_the_woods_grass_margin() {
    use crate::landuse::parcels::in_wood_margin;
    let (crop, pasture) = (80.0 / 254.0, 47.0 / 254.0);
    // Points in the margin exist on this layout.
    let mut margin_points = 0;
    for i in 0..300 {
        for j in 0..300 {
            let xz = [i as f32 * 7.3 - 1_000.0, j as f32 * 6.1 - 900.0];
            margin_points += usize::from(in_wood_margin(xz, crop, pasture));
        }
    }
    assert!(margin_points > 1_000, "{margin_points} points in a margin");
    for class in [SizeClass::Tree, SizeClass::Shrub] {
        let plants = forest_plants([80, 47, 0, 127], class);
        assert!(plants.len() > 40, "{class:?}: {}", plants.len());
        for p in &plants {
            let xz = [p.local_m.x as f32, p.local_m.z as f32];
            assert!(!in_wood_margin(xz, crop, pasture), "{class:?} at {xz:?}");
        }
    }
}

/// At the sea's edge the paint lays no field and gives the canopy back, so the trees come back
/// too: on a farmed coast sloping 1 in 100 (shore flag set), every point the field rule clears
/// (`field_sea_margin` < 0.5) keeps `1 − clearing` of its trees, and inland the farmed parcels
/// still clear them (bug shot of the Strait of Gibraltar, 2026-12-04: removed fields left bare
/// outlines).
#[test]
fn trees_come_back_where_the_sea_keeps_the_fields_off() {
    use super::{clearing_factor, field_sea_margin};
    let mut g = grid_with(
        dir(36.0, -5.5),
        YearsBp(0.0),
        BiomeClass::TemperateBroadleaf,
        Continent::Eurasia,
        60,
        |x, _z| (0.01 * x) as f32,
    );
    let lu = [100u8, 60, 0, 160];
    for f in [&mut g.inner, &mut g.apron] {
        f.landuse_mut().fill(lu);
        for t in f.surface_mut().iter_mut() {
            t[3] |= crate::region::grid::SURFACE_SHORE;
        }
    }
    let share = (100.0 + 60.0) / 254.0;
    let (mut kept, mut cleared) = (0, 0);
    for i in 0..400 {
        let x = f64::from(i) * 2.5 - 200.0;
        for z in [-3_000.0, 0.0, 1_777.7] {
            let k = clearing_factor(SizeClass::Tree, &g, x, z, 0.01);
            if x > 0.0 && field_sea_margin(&g, x, z, share) < 0.5 {
                assert!(
                    (k - (1.0 - 160.0 / 254.0)).abs() < 1e-3,
                    "x {x}, z {z}: {k}"
                );
                kept += 1;
            } else if x > 500.0 && k == 0.0 {
                let steep = clearing_factor(SizeClass::Tree, &g, x, z, 0.2);
                assert!((steep - (1.0 - 160.0 / 254.0)).abs() < 1e-3);
                cleared += 1;
            }
        }
    }
    assert!(kept > 50 && cleared > 10, "{kept} kept, {cleared} cleared");
}

/// Unknown land use (no HYDE value, a step not loaded, before HYDE) takes nothing away: the
/// plants equal those of land known to be uncleared.
#[test]
fn unknown_land_use_changes_nothing() {
    for class in PLANT_CLASSES {
        assert_eq!(
            forest_plants(crate::region::grid::LANDUSE_NONE, class),
            forest_plants([0; 4], class),
            "{class:?}"
        );
    }
}

#[test]
fn nothing_grows_on_or_under_rock() {
    // A steep rocky slope: ledges and overhangs stand on it, boulders and ground plants all round.
    let steep = |x: f64, _: f64| (2_000.0 - 0.8 * x) as f32;
    let g = grid_with(
        dir(43.0, 5.0),
        YearsBp(0.0),
        BiomeClass::Mediterranean,
        Continent::Eurasia,
        150,
        steep,
    );
    let f = field_of(&g);
    let mut rocks_seen = 0;
    for class in [SizeClass::Boulder, SizeClass::Ground] {
        for k in 0..4 {
            let t = tile(f64::from(k) * 1_024.0, 0.0, class);
            let rocks = crate::voxel::place::features_near(&f.rocks(), t);
            rocks_seen += rocks.len();
            for p in place_tile(&f, class, t) {
                assert!(
                    !on_rock(&rocks, &p),
                    "{:?} on rock at {}",
                    p.kind,
                    p.local_m
                );
            }
        }
    }
    assert!(rocks_seen > 0, "no rock on the slope");
}

/// A hot desert's tidal flat under the mangrove map grows a closed forest of mangroves and
/// nothing below them; the same flat without mangroves grows the desert's few plants, and in an
/// older era none of the forest.
#[test]
fn mangrove_cover_grows_a_mangrove_forest() {
    let with_cover = |level: u8, age: YearsBp| {
        let mut g = grid_with(
            dir(24.0, 67.5),
            age,
            BiomeClass::HotDesert,
            Continent::Eurasia,
            0,
            |_, _| 1.0,
        );
        for f in [&mut g.inner, &mut g.apron] {
            for e in f.ecology_mut().iter_mut() {
                e[ECOLOGY_CONTINENT] =
                    crate::region::grid::encode_continent_mangrove(Continent::Eurasia as u8, level);
            }
        }
        g
    };
    let tile = TileRect {
        min_m: [-96.0, -96.0],
        size_m: 192.0,
    };
    let forest = with_cover(15, YearsBp(0.0));
    let field = field_of(&forest);
    let trees = place_tile(&field, SizeClass::Tree, tile);
    let per_ha = trees.len() as f64 / (192.0 * 192.0 / 1e4);
    assert!(per_ha > 200.0, "{per_ha} trees/ha");
    assert!(trees.iter().all(|p| p.kind == PlantKind::Mangrove));
    assert!(
        trees.iter().all(
            |p| (3.5..=12.0).contains(&p.height_m) && p.biome == BiomeClass::TropicalRainforest
        )
    );
    for class in [SizeClass::Shrub, SizeClass::Ground] {
        assert!(place_tile(&field, class, tile).is_empty(), "{class:?}");
    }
    let mangroves = |level: u8| {
        place_tile(
            &field_of(&with_cover(level, YearsBp(0.0))),
            SizeClass::Tree,
            tile,
        )
        .iter()
        .filter(|p| p.kind == PlantKind::Mangrove)
        .count() as f64
    };
    // Half cover is a closed forest cut by creeks: every cell a mangrove's.
    assert_eq!(mangroves(8), trees.len() as f64);
    // A quarter's cover (level 4, `mangroves::stand` ≈ 0.43): about half the forest's trees.
    let n = mangroves(4);
    assert!(
        n > 0.3 * trees.len() as f64 && n < 0.6 * trees.len() as f64,
        "{n} of {}",
        trees.len()
    );
    // A trace of cover grows none.
    assert_eq!(mangroves(1), 0.0);
    let bare = with_cover(0, YearsBp(0.0));
    assert!(
        place_tile(&field_of(&bare), SizeClass::Tree, tile)
            .iter()
            .all(|p| p.kind != PlantKind::Mangrove)
    );
    let old = with_cover(15, YearsBp::from_myr(50.0));
    assert!(
        place_tile(&field_of(&old), SizeClass::Tree, tile)
            .iter()
            .all(|p| p.kind != PlantKind::Mangrove)
    );
}

/// A temperate broadleaf forest the forest map shows as conifers grows conifers in the map's
/// share; one it shows as broadleaf keeps its broadleaf trees; and the same texel without the
/// map keeps the climate's mix. A steppe the map shows forested grows a forest's trees.
#[test]
fn the_forest_map_sets_the_trees_kind_and_a_dry_biomes_forest() {
    use crate::vegetation::forests::{FOREST_COVER, FOREST_KIND};
    let at_age = |biome: BiomeClass, forest: [u8; 4], age: YearsBp| {
        let mut g = grid_with(dir(48.2, 8.2), age, biome, Continent::Eurasia, 0, |_, _| {
            1.0
        });
        for f in [&mut g.inner, &mut g.apron] {
            f.forest_mut().fill(forest);
        }
        g
    };
    let with_forest = |biome, forest| at_age(biome, forest, YearsBp(0.0));
    let tile = TileRect {
        min_m: [-128.0, -128.0],
        size_m: 256.0,
    };
    let trees = |g: &RegionGrid| place_tile(&field_of(g), SizeClass::Tree, tile);
    let conifer_share = |trees: &[Plant]| {
        let n = trees
            .iter()
            .filter(|p| p.kind == PlantKind::ConiferTree)
            .count();
        n as f64 / trees.len().max(1) as f64
    };
    let flags = FOREST_COVER | FOREST_KIND;
    let plain = trees(&with_forest(BiomeClass::TemperateBroadleaf, [0; 4]));
    let conifers = trees(&with_forest(
        BiomeClass::TemperateBroadleaf,
        [255, 255, 0, flags],
    ));
    let mixed = trees(&with_forest(
        BiomeClass::TemperateBroadleaf,
        [255, 128, 0, flags],
    ));
    let broad = trees(&with_forest(
        BiomeClass::TemperateBroadleaf,
        [255, 0, 255, flags],
    ));
    assert!(plain.len() > 50, "{}", plain.len());
    // The map changes the kind, not how many trees stand.
    assert_eq!(conifers.len(), plain.len());
    assert!(conifer_share(&plain) < 0.3, "{}", conifer_share(&plain));
    assert_eq!(conifer_share(&conifers), 1.0);
    let half = conifer_share(&mixed);
    assert!((0.35..0.65).contains(&half), "{half}");
    assert_eq!(conifer_share(&broad), 0.0);
    // The conifers keep the climate's own conifer heights.
    assert!(conifers.iter().all(|p| (12.0..=30.0).contains(&p.height_m)));

    // A steppe: a few trees by its climate, a forest where the map shows a closed one.
    let steppe = trees(&with_forest(BiomeClass::Steppe, [0, 0, 0, FOREST_COVER]));
    let wood = trees(&with_forest(BiomeClass::Steppe, [255, 255, 0, flags]));
    assert!(
        wood.len() > 20 * steppe.len().max(1),
        "{} {}",
        wood.len(),
        steppe.len()
    );
    assert_eq!(conifer_share(&wood), 1.0);

    // A tundra the map shows as larch: larches where the climate grows no trees, at the
    // conifers' heights; and a taiga half larch, half evergreen, grows both about evenly.
    let taiga = trees(&with_forest(BiomeClass::Tundra, [255, 255, 255, flags]));
    assert!(taiga.len() > 50, "{}", taiga.len());
    assert!(taiga.iter().all(|p| p.kind == PlantKind::Larch));
    let boreal = |forest| trees(&with_forest(BiomeClass::Boreal, forest));
    let evergreen = boreal([255, 255, 0, flags]);
    let half_larch = boreal([255, 255, 128, flags]);
    assert!(evergreen.iter().all(|p| p.kind == PlantKind::ConiferTree));
    let larches = half_larch
        .iter()
        .filter(|p| p.kind == PlantKind::Larch)
        .count() as f64
        / half_larch.len().max(1) as f64;
    assert!((0.35..0.65).contains(&larches), "{larches}");
    assert!(
        half_larch
            .iter()
            .all(|p| matches!(p.kind, PlantKind::Larch | PlantKind::ConiferTree))
    );
    let heights = |trees: &[Plant], kind| {
        let mut h: Vec<f32> = trees
            .iter()
            .filter(|p| p.kind == kind)
            .map(|p| p.height_m)
            .collect();
        h.sort_by(f32::total_cmp);
        (h[0], h[h.len() - 1])
    };
    let (larch, spruce) = (
        heights(&half_larch, PlantKind::Larch),
        heights(&half_larch, PlantKind::ConiferTree),
    );
    assert!(
        larch.0 >= spruce.0 - 2.0 && larch.1 <= spruce.1 + 2.0,
        "{larch:?} {spruce:?}"
    );

    // Before the Modern era the map is not read.
    let old = YearsBp::from_myr(50.0);
    let mapped = trees(&at_age(BiomeClass::Steppe, [255, 255, 0, flags], old));
    let plain_old = trees(&at_age(BiomeClass::Steppe, [0; 4], old));
    assert_eq!(mapped, plain_old);
}
