use bevy_math::DVec3;

use super::*;
use crate::geo::RenderDir;
use crate::terrain::detail::{DETAIL_ROUGH_M, DETAIL_SOFT_M, FINEST_QUAD_M, octave_weight};
use crate::testkit::dir;
use crate::vegetation::kinds::PlantKind;
use crate::vegetation::lattice::{TileRect, lattice_cells};
use crate::vegetation::params::tree_per_ha;

pub(super) use super::fixtures::{field_of, grid_with, in_drawn_water, tile};

const PLANT_CLASSES: [SizeClass; 3] = [SizeClass::Tree, SizeClass::Shrub, SizeClass::Ground];

/// Gentle rolling ground a few hundred metres up (slopes well under the trees' 0.5).
fn rolling(x: f64, z: f64) -> f32 {
    (400.0 + 60.0 * (x / 7_000.0).sin() * (z / 9_000.0).cos()) as f32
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

/// Farmers cleared the boulders from their fields, but not from ground too steep for one.
#[test]
fn boulders_stay_off_level_fields_of_crops() {
    let boulders = |crop: u8, steep: f64| {
        let mut g = grid_with(
            dir(48.0, 10.0),
            YearsBp(0.0),
            BiomeClass::TemperateBroadleaf,
            Continent::Eurasia,
            150,
            |x, _| (2_000.0 - steep * x) as f32,
        );
        for f in [&mut g.inner, &mut g.apron] {
            f.landuse_mut().fill([crop, 0, 0, crop]);
        }
        place_tile(
            &field_of(&g),
            SizeClass::Boulder,
            tile(0.0, 0.0, SizeClass::Boulder),
        )
        .len()
    };
    let wild = boulders(0, 0.02);
    assert!(wild > 0);
    assert_eq!(boulders(254, 0.02), 0);
    assert_eq!(boulders(254, 0.5), boulders(0, 0.5));
}

/// Nor do trees stand in the grassy margin where a wood meets a field: the paint stops the wood at a ragged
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
    let (mut kept, mut cleared, mut grazed) = (0, 0, 0);
    for i in 0..400 {
        let x = f64::from(i) * 2.5 - 200.0;
        for z in [-3_000.0, 0.0, 1_777.7] {
            let k = clearing_factor(SizeClass::Tree, &g, x, z, 0.01, 0.0, || false);
            if x > 0.0 && field_sea_margin(&g, x, z, share) < 0.5 {
                assert!(
                    (k - (1.0 - 160.0 / 254.0)).abs() < 1e-3,
                    "x {x}, z {z}: {k}"
                );
                kept += 1;
            } else if x > 500.0 && k == 0.0 {
                let steep = clearing_factor(SizeClass::Tree, &g, x, z, 0.2, 0.0, || false);
                assert!((steep - (1.0 - 160.0 / 254.0)).abs() < 1e-3);
                cleared += 1;
            } else if x > 500.0 {
                // A wild parcel a village grazes keeps no trees.
                let by_town = clearing_factor(SizeClass::Tree, &g, x, z, 0.01, 0.0, || true);
                assert_eq!(by_town, 0.0, "x {x}, z {z}");
                grazed += 1;
            }
        }
    }
    assert!(
        kept > 50 && cleared > 10 && grazed > 10,
        "{kept} kept, {cleared} cleared, {grazed} grazed"
    );
}

/// River-heads step 4: a creek through farmland keeps a gallery of trees. Within
/// `GALLERY_REACH_M[0]` of its edge no field is laid (`cropland` false) and the clearing leaves
/// the wood standing, so trees stand there in parcels the fields farm everywhere else. Nor is a
/// crop laid on the headland `FIELD_BANK_BUFFER_M` wide past the strip's outer edge
/// (`GALLERY_REACH_M[1]`), so the crops stop short of the bank's green (the 2026-12-17
/// Madagascar bug shot), though its parcels stay farmed (grass) and treeless; beyond it nothing
/// changes.
#[test]
fn a_creek_keeps_a_gallery_of_trees_through_its_fields() {
    use super::{clearing_factor, cropland, gallery_of, keeps_fields_off};
    use crate::region::grid::encode_river;
    use crate::vegetation::params::{FIELD_BANK_BUFFER_M, GALLERY_REACH_M};
    const HALF_WIDTH_M: f32 = 3.0;
    let half_farmed = [80u8, 47, 0, 127];
    let (crop, pasture) = (80.0 / 254.0, 47.0 / 254.0);
    let mut g = grid_with(
        dir(48.0, 10.0),
        YearsBp(0.0),
        BiomeClass::TemperateBroadleaf,
        Continent::Eurasia,
        60,
        |x, z| (0.001 * (x + z)) as f32,
    );
    // A creek running north–south along x = 0: every texel carries its offset from it.
    for f in [&mut g.inner, &mut g.apron] {
        f.landuse_mut().fill(half_farmed);
        let (res, size) = (f.res() as usize, f.size_m);
        let step = size / (res - 1) as f64;
        for (i, r) in f.river_mut().iter_mut().enumerate() {
            let x = (-size / 2.0 + (i % res) as f64 * step) as f32;
            *r = encode_river(HALF_WIDTH_M - x.abs(), 0.0, 0.5, x);
        }
    }
    // Both ends of the strip move out by the creek's half-width.
    let (near, far) = (
        2.0 * HALF_WIDTH_M + GALLERY_REACH_M[0],
        2.0 * HALF_WIDTH_M + GALLERY_REACH_M[1],
    );
    let headland = far + FIELD_BANK_BUFFER_M;
    let (mut farmed_points, mut headland_farmed, mut far_crops) = (0, 0, 0);
    for i in 0..400 {
        let x = f64::from(i) * 0.5 - 100.0;
        for z in [-3_000.0, 0.0, 1_777.7, 40_000.0] {
            let water = blended_water(&g, x, z);
            let (gallery, fieldless) = (gallery_of(&water), keeps_fields_off(&water));
            let farmed = crate::landuse::parcels::farmed([x as f32, z as f32], crop, pasture);
            let k = clearing_factor(SizeClass::Tree, &g, x, z, 0.01, gallery, || false);
            let d = x.abs() as f32;
            if d < near - 0.01 {
                assert!((gallery - 1.0).abs() < 1e-4, "x {x}: gallery {gallery}");
                assert!(!cropland(&g, x, z), "a field at x {x}, z {z}");
                assert!((k - 1.0).abs() < 1e-6, "x {x}, z {z}: {k}");
                farmed_points += usize::from(farmed);
            } else if d < headland - 0.01 {
                // The headland: no crop, but its parcels are still farmed (grass): no trees.
                assert!(fieldless, "x {x}");
                assert!(
                    !cropland(&g, x, z),
                    "a crop on the headland at x {x}, z {z}"
                );
                if farmed && d > far + 0.01 {
                    assert_eq!(k, 0.0, "a tree on a headland parcel at x {x}, z {z}");
                    headland_farmed += 1;
                }
            } else if d > headland + 0.01 {
                assert_eq!(gallery, 0.0, "x {x}");
                assert!(!fieldless, "x {x}");
                far_crops += usize::from(cropland(&g, x, z));
            }
        }
    }
    assert!(
        farmed_points > 20 && headland_farmed > 10 && far_crops > 20,
        "{farmed_points} {headland_farmed} {far_crops}"
    );
    // The trees: some stand on the bank in a parcel the fields farm elsewhere, none beyond the
    // strip.
    let f = field_of(&g);
    let step = class_tile_m(SizeClass::Tree);
    let trees: Vec<Plant> = (0..12)
        .flat_map(|k| {
            let rect = tile(-step / 2.0, step * f64::from(k), SizeClass::Tree);
            place_tile(&f, SizeClass::Tree, rect)
        })
        .collect();
    let mut on_bank = 0;
    for p in &trees {
        let (x, z) = (p.local_m.x, p.local_m.z);
        if !crate::landuse::parcels::farmed([x as f32, z as f32], crop, pasture) {
            continue;
        }
        assert!((x.abs() as f32) < far, "a tree in a field at x {x}, z {z}");
        on_bank += 1;
    }
    assert!(on_bank > 10, "{on_bank} bank trees in farmed parcels");
}

/// A grid of `biome` with no land use and a river of `half_width_m` along x = 0.
fn grid_with_river(biome: BiomeClass, half_width_m: f32) -> RegionGrid {
    use crate::region::grid::encode_river;
    let mut g = grid_with(
        dir(7.0, 14.6),
        YearsBp(0.0),
        biome,
        Continent::Africa,
        60,
        |x, z| (0.001 * (x + z)) as f32,
    );
    for f in [&mut g.inner, &mut g.apron] {
        let (res, size) = (f.res() as usize, f.size_m);
        let step = size / (res - 1) as f64;
        for (i, r) in f.river_mut().iter_mut().enumerate() {
            let x = (-size / 2.0 + (i % res) as f64 * step) as f32;
            *r = encode_river(half_width_m - x.abs(), 0.0, 0.5, x);
        }
    }
    g
}

/// The gallery's trees: in an open woodland that is no dry biome (a Flowering-plants savanna,
/// whose riparian byte grows nothing extra), the bank still grows about `1 + RIPARIAN_GAIN` times
/// the trees of the land beyond; a wide river's strip reaches farther out than a creek's, and a
/// creek's narrows toward its head.
#[test]
fn a_gallery_thickens_the_trees_in_every_climate_and_widens_with_the_river() {
    use super::gallery_of;
    use crate::vegetation::params::{
        GALLERY_HEAD_SHARE, GALLERY_REACH_M, GALLERY_REACH_PER_HALF_WIDTH,
    };
    let g = grid_with_river(BiomeClass::MonsoonSavanna, 3.0);
    let f = field_of(&g);
    let step = class_tile_m(SizeClass::Tree);
    let trees: Vec<Plant> = (0..40)
        .flat_map(|k| {
            let rect = tile(-step / 2.0, step * f64::from(k), SizeClass::Tree);
            place_tile(&f, SizeClass::Tree, rect)
        })
        .collect();
    // The full strip (out to 6 + 15 m from the centreline, past the trees' own clearance of the
    // water) against an equal width of land well beyond it.
    let (bank, beyond) = trees.iter().fold((0, 0), |(b, o), p| {
        let x = p.local_m.x.abs();
        (
            b + usize::from((8.0..21.0).contains(&x)),
            o + usize::from((80.0..93.0).contains(&x)),
        )
    });
    let ratio = bank as f64 / beyond.max(1) as f64;
    println!("bank {bank}, beyond {beyond}");
    assert!(beyond > 20 && ratio > 2.2, "bank {bank}, beyond {beyond}");
    // A river 80 m wide: the strip is whole 40 + 15 + 40 m from its centreline.
    let wide = grid_with_river(BiomeClass::MonsoonSavanna, 40.0);
    let out = GALLERY_REACH_PER_HALF_WIDTH * 40.0;
    for (x, want) in [
        (f64::from(40.0 + GALLERY_REACH_M[0] + out) - 0.5, 1.0),
        (f64::from(40.0 + GALLERY_REACH_M[1] + out) + 0.5, 0.0),
    ] {
        let got = gallery_of(&blended_water(&wide, x, 500.0));
        assert!((got - want).abs() < 1e-3, "x {x}: {got}");
    }
    // Near a spring (half-width 0.4 m) the strip is a quarter as deep: whole to 0.4 + 3.75 m
    // out from the edge, none past 0.4 + 8.75 m, where a full creek's is still whole.
    let head = grid_with_river(BiomeClass::MonsoonSavanna, 0.4);
    let reach = GALLERY_REACH_M.map(|r| r * GALLERY_HEAD_SHARE + 0.4);
    for (x, want) in [
        (f64::from(0.4 + reach[0]) - 0.5, 1.0),
        (f64::from(0.4 + reach[1]) + 0.5, 0.0),
    ] {
        let got = gallery_of(&blended_water(&head, x, 500.0));
        assert!((got - want).abs() < 2e-2, "head x {x}: {got}");
    }
    let creek = gallery_of(&blended_water(
        &grid_with_river(BiomeClass::MonsoonSavanna, 3.0),
        12.0,
        500.0,
    ));
    assert!((creek - 1.0).abs() < 1e-3, "creek at 12 m: {creek}");
}

/// A savanna stream's gallery is a riverside wood (river heads: the bank trees matched the
/// scrub): its full strip grows about [`GALLERY_TREE_PER_HA`] trees a hectare, many times the
/// open land's, of the gallery's own kinds in the riparian green, while the land beyond keeps
/// its own; and by a spring the trees stand within a few metres of the trickle.
#[test]
fn a_savanna_stream_keeps_a_riverside_wood_of_its_own_trees() {
    use crate::vegetation::mix::{GALLERY_BIOME, gallery_trees};
    use crate::vegetation::params::GALLERY_TREE_PER_HA;
    let trees_of = |half_width_m: f32| -> Vec<Plant> {
        let g = grid_with_river(BiomeClass::MonsoonSavanna, half_width_m);
        let f = field_of(&g);
        let step = class_tile_m(SizeClass::Tree);
        (0..40)
            .flat_map(|k| {
                let rect = tile(-step / 2.0, step * f64::from(k), SizeClass::Tree);
                place_tile(&f, SizeClass::Tree, rect)
            })
            .collect()
    };
    let wood = gallery_trees(VegetationEra::Modern, BiomeClass::MonsoonSavanna).expect("a wood");
    let trees = trees_of(3.0);
    let z_span = trees.iter().map(|p| p.local_m.z).fold(0.0f64, f64::max)
        - trees.iter().map(|p| p.local_m.z).fold(f64::MAX, f64::min);
    let (mut bank, mut own, mut beyond) = (0, 0, 0);
    for p in &trees {
        let x = p.local_m.x.abs();
        if (8.0..21.0).contains(&x) {
            bank += 1;
            if p.biome == GALLERY_BIOME {
                assert!(
                    wood.iter().any(|e| e.kind == p.kind),
                    "{:?} on the bank",
                    p.kind
                );
                own += 1;
            }
        } else if (80.0..93.0).contains(&x) {
            assert_eq!(p.biome, BiomeClass::MonsoonSavanna, "beyond at x {x}");
            beyond += 1;
        }
    }
    // Both banks, 13 m each, along the tiles' run.
    let per_ha = bank as f64 / (2.0 * 13.0 * z_span / 1e4);
    println!("bank {bank} ({per_ha:.0}/ha, {own} the wood's), beyond {beyond}, z span {z_span:.0}");
    assert!(
        per_ha > 0.6 * f64::from(GALLERY_TREE_PER_HA) && bank > 5 * beyond.max(1),
        "bank {bank} ({per_ha:.0}/ha), beyond {beyond}"
    );
    assert!(
        own * 10 > bank * 9,
        "{own} of {bank} bank trees are the wood's"
    );
    // By a spring (half-width 0.4 m): trees within 1.5–6 m of the water's edge.
    let near_head = trees_of(0.4)
        .iter()
        .filter(|p| (1.9..6.4).contains(&p.local_m.x.abs()))
        .count();
    assert!(near_head > 20, "{near_head} trees by the spring");
}

/// A creek too narrow for the carve is painted on ground left as it is, its water no higher than
/// its bed (the fixture's level 0 under rising ground): no tuft, shrub or tree stands in its
/// channel, nor within `CREEK_PLANT_MARGIN_M` of its edge (the 2026-12-16 Cameroon bug shot),
/// while its banks keep their plants.
#[test]
fn no_plant_stands_in_a_painted_creek() {
    use super::CREEK_PLANT_MARGIN_M;
    let half_width = 1.5;
    let g = grid_with_river(BiomeClass::MonsoonSavanna, half_width);
    let f = field_of(&g);
    let reach = f64::from(half_width + CREEK_PLANT_MARGIN_M);
    for class in [SizeClass::Ground, SizeClass::Shrub, SizeClass::Tree] {
        let step = class_tile_m(class);
        let tiles = (640.0 / step).ceil() as i32;
        let plants: Vec<Plant> = (0..tiles)
            .flat_map(|k| {
                [-step, 0.0].map(|x0| place_tile(&f, class, tile(x0, step * f64::from(k), class)))
            })
            .flatten()
            .collect();
        let inside = plants.iter().filter(|p| p.local_m.x.abs() < reach).count();
        let banks = plants
            .iter()
            .filter(|p| (reach..reach + 4.0).contains(&p.local_m.x.abs()))
            .count();
        println!("{class:?}: {inside} in the creek, {banks} on its banks");
        assert_eq!(inside, 0, "{class:?} in the creek");
        if class == SizeClass::Ground {
            assert!(banks > 20, "{banks} tufts on the banks");
        }
    }
}

/// The terrain paint's gallery strip is the plants': the same reach, the same standing-water
/// cut-off, the same headland past it, and the fields and clearing give way to them as
/// `clearing_factor` does.
#[test]
fn the_shader_paints_the_same_gallery() {
    use crate::vegetation::params::{
        FIELD_BANK_BUFFER_M, GALLERY_COVER, GALLERY_FULL_HALF_WIDTH_M, GALLERY_HALF_WIDTH_CAP_M,
        GALLERY_HEAD_SHARE, GALLERY_REACH_M, GALLERY_REACH_PER_HALF_WIDTH, RIPARIAN_GAIN,
    };
    let wesl = include_str!("../../../../timefly/assets/shaders/terrain.wesl");
    for line in [
        format!(
            "const GALLERY_REACH_M = vec2<f32>({:.1}, {:.1});",
            GALLERY_REACH_M[0], GALLERY_REACH_M[1]
        ),
        "const WET_BANK_STANDING = vec2<f32>(0.3, 0.6);".to_string(),
        "if ribbon >= WET_BANK_STANDING.x * TAP_RIBBON_NONE_M {".to_string(),
        format!("const GALLERY_REACH_PER_HALF_WIDTH: f32 = {GALLERY_REACH_PER_HALF_WIDTH:.1};"),
        format!("const GALLERY_HALF_WIDTH_CAP_M: f32 = {GALLERY_HALF_WIDTH_CAP_M:.1};"),
        format!("const GALLERY_GAIN: f32 = {RIPARIAN_GAIN:.1};"),
        format!("const GALLERY_FULL_HALF_WIDTH_M: f32 = {GALLERY_FULL_HALF_WIDTH_M:.1};"),
        format!("const GALLERY_HEAD_SHARE: f32 = {GALLERY_HEAD_SHARE:.2};"),
        "let out = GALLERY_REACH_PER_HALF_WIDTH * clamp(w.z, 0.0, GALLERY_HALF_WIDTH_CAP_M);"
            .to_string(),
        "let share = clamp(w.z / GALLERY_FULL_HALF_WIDTH_M, GALLERY_HEAD_SHARE, 1.0);".to_string(),
        "let reach = GALLERY_REACH_M * share + vec2<f32>(out);".to_string(),
        "let gallery = (1.0 - smoothstep(reach.x, reach.y, -ribbon)) * inner;".to_string(),
        format!("const FIELD_BANK_BUFFER_M: f32 = {FIELD_BANK_BUFFER_M:.1};"),
        "let cut = reach.y + FIELD_BANK_BUFFER_M;".to_string(),
        "return vec2<f32>(gallery, 1.0 - fieldless);".to_string(),
        "lu = vec4<f32>(lu.x * bank.y, lu.y + lu.x * headland, lu.zw);".to_string(),
        format!("const GALLERY_COVER: f32 = {GALLERY_COVER:.1};"),
        "let cover_free = max(min(surf.flags.x * (1.0 + GALLERY_GAIN * gallery), 1.0), GALLERY_COVER * gallery)"
            .to_string(),
        "let field_margin = sea_margin * (1.0 - gallery) * (1.0 - smoothstep(0.075, 0.16, slope));"
            .to_string(),
        "let wild = 1.0 - clamp(lu.w, 0.0, 1.0) * (1.0 - gallery);".to_string(),
    ] {
        assert!(wesl.contains(&line), "terrain.wesl lacks `{line}`");
    }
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

/// No boulder lies in a lava lake or on ground an active vent buries.
#[test]
fn no_boulder_lies_on_active_volcanic_ground() {
    use crate::region::volcano::{Deposit, VolcanicSurface};
    let steep = |x: f64, _: f64| (2_000.0 - 0.8 * x) as f32;
    let mut g = grid_with(
        dir(43.0, 5.0),
        YearsBp(0.0),
        BiomeClass::Mediterranean,
        Continent::Eurasia,
        150,
        steep,
    );
    let t = tile(0.0, 0.0, SizeClass::Boulder);
    assert!(!place_tile(&field_of(&g), SizeClass::Boulder, t).is_empty());
    let active = VolcanicSurface(32 | Deposit::Ash as u8);
    g.inner.volcanic.fill(active);
    assert!(place_tile(&field_of(&g), SizeClass::Boulder, t).is_empty());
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

    // Where the texel carries a stand height, the trees take the height map's stand at their
    // own place (not the texel's rounded byte, so neighbouring regions agree), whatever their
    // kinds' ranges, and the count stays.
    use crate::vegetation::forests::FOREST_HEIGHT_SHIFT;
    use crate::vegetation::place::STAND_HEIGHT_SHARES;
    use crate::vegetation::tree_heights;
    let stand = tree_heights::at(48.2, 8.2).expect("the Black Forest has a stand height");
    let [lo, hi] = STAND_HEIGHT_SHARES.map(|s| s * stand);
    let sized = [8u8, 45].map(|byte| {
        trees(&with_forest(
            BiomeClass::TemperateBroadleaf,
            [255, 255, 0, flags | byte << FOREST_HEIGHT_SHIFT],
        ))
    });
    for tall in &sized {
        assert_eq!(tall.len(), conifers.len());
        // Within a 256 m tile the map's 3.7 km cells blend by a few percent at most.
        assert!(
            tall.iter()
                .all(|p| (lo * 0.95..=hi * 1.05).contains(&p.height_m)),
            "{stand}"
        );
    }
    assert_eq!(sized[0], sized[1]);

    // Before the Modern era the map is not read.
    let old = YearsBp::from_myr(50.0);
    let mapped = trees(&at_age(BiomeClass::Steppe, [255, 255, 0, flags], old));
    let plain_old = trees(&at_age(BiomeClass::Steppe, [0; 4], old));
    assert_eq!(mapped, plain_old);
}

/// Madagascar's highland grassland (the 2026-12-16 bug shot, 21.1° S 46.6° E, 1,253 m, at
/// Present): Africa's steppe table holds conifers for the Maghreb's junipers and pines, but none
/// grow wild here, so its acacias and broadleaf trees take all the picks, as many trees as
/// before. The Atlas's steppe keeps them. A pine plantation the forest map shows stands at the
/// stop the map was made for, not at 1776, which borrows the 1992 map's kind.
#[test]
fn no_wild_conifers_south_of_the_sahara() {
    use crate::vegetation::forests::{FOREST_COVER, FOREST_KIND};
    let trees = |lat: f64, lon: f64, age: YearsBp, forest: [u8; 4]| {
        let mut g = grid_with(
            dir(lat, lon),
            age,
            BiomeClass::Steppe,
            Continent::Africa,
            0,
            |_, _| 1_253.0,
        );
        for f in [&mut g.inner, &mut g.apron] {
            f.forest_mut().fill(forest);
        }
        let f = field_of(&g);
        (0..8)
            .flat_map(|k| {
                place_tile(
                    &f,
                    SizeClass::Tree,
                    tile(256.0 * f64::from(k), 0.0, SizeClass::Tree),
                )
            })
            .collect::<Vec<_>>()
    };
    let conifers = |v: &[Plant]| {
        v.iter()
            .filter(|p| p.kind == PlantKind::ConiferTree)
            .count()
    };
    let present = YearsBp(0.0);
    let madagascar = trees(-21.112, 46.609, present, [0, 0, 0, FOREST_COVER]);
    let atlas = trees(33.0, -5.0, present, [0, 0, 0, FOREST_COVER]);
    assert!(madagascar.len() > 20, "{}", madagascar.len());
    assert_eq!(conifers(&madagascar), 0);
    assert!(
        madagascar
            .iter()
            .all(|p| matches!(p.kind, PlantKind::Acacia | PlantKind::BroadleafTree)),
    );
    assert!(
        conifers(&atlas) * 5 > atlas.len(),
        "{} of {}",
        conifers(&atlas),
        atlas.len()
    );

    let plantation = [255, 255, 0, FOREST_COVER | FOREST_KIND];
    let planted = trees(-21.112, 46.609, present, plantation);
    assert!(planted.len() > 20, "{}", planted.len());
    assert_eq!(conifers(&planted), planted.len());
    let before = trees(
        -21.112,
        46.609,
        crate::deep_time::CalendarYear(1776).age(),
        [0, 255, 0, FOREST_KIND],
    );
    assert!(!before.is_empty());
    assert_eq!(conifers(&before), 0);
}

/// Skagafjörður at Present (the horses' renders of 2026-12-28 stood in a spruce forest): in the
/// giant conifers' climate an open texel grows nothing, a wood is low birch in the bright green,
/// a plantation conifers of a few decades' height, and no river is lined with trees.
#[test]
fn iceland_grows_birch_and_only_where_its_woods_are() {
    use crate::vegetation::forests::{FOREST_COVER, FOREST_KIND};
    let flags = FOREST_COVER | FOREST_KIND;
    let trees = |lat: f64, year: i32, forest: [u8; 4], clearing: u8| {
        let mut g = grid_with(
            dir(lat, -19.45),
            crate::deep_time::CalendarYear(year).age(),
            BiomeClass::TemperateRainforest,
            Continent::Eurasia,
            0,
            |_, _| 20.0,
        );
        for f in [&mut g.inner, &mut g.apron] {
            f.forest_mut().fill(forest);
            f.landuse_mut().fill([0, 0, 0, clearing]);
        }
        let tile = TileRect {
            min_m: [-128.0, -128.0],
            size_m: 256.0,
        };
        place_tile(&field_of(&g), SizeClass::Tree, tile)
    };
    assert!(trees(65.65, 2026, [0, 0, 255, flags], 254).is_empty());
    let birch = trees(65.65, 2026, [153, 0, 255, flags], 0);
    assert!(birch.len() > 50, "{}", birch.len());
    for p in &birch {
        assert_eq!((p.kind, p.biome), (PlantKind::BroadleafTree, GALLERY_BIOME));
        assert!((1.0..12.0).contains(&p.height_m), "{}", p.height_m);
    }
    let planted = trees(65.65, 2026, [153, 255, 102, flags], 0);
    let larches = planted.iter().filter(|p| p.kind == PlantKind::Larch);
    let share = larches.count() as f64 / planted.len() as f64;
    assert!((0.25..0.55).contains(&share), "{share}");
    for p in &planted {
        assert!(matches!(p.kind, PlantKind::Larch | PlantKind::ConiferTree));
        assert!((7.0..13.0).contains(&p.height_m), "{}", p.height_m);
    }
    // The same climate off the island keeps its giants.
    let elsewhere = trees(57.0, 2026, [0; 4], 0);
    assert!(elsewhere.iter().any(|p| p.height_m > 25.0));
}

/// What lies on sand asks for a shore mostly of sand, pebbles for one mostly of shingle, and a
/// rocky shore is strewn with boulders.
#[test]
fn sand_pebbles_and_boulders_each_keep_to_their_shore() {
    use super::{beach_sand, beach_shingle};
    use crate::region::grid::{SURFACE_SHORE, encode_continent_shore};
    use crate::region::land_cover::{Cover, Survey};
    use crate::region::shore::ShoreLevels;
    use crate::settlement::SettlementField;
    let shore = |rock: u8, shingle: u8| {
        let mut g = grid_with(
            dir(50.8, -0.1),
            YearsBp(0.0),
            BiomeClass::TemperateBroadleaf,
            Continent::Eurasia,
            0,
            |_, _| 0.7,
        );
        for f in [&mut g.inner, &mut g.apron] {
            f.surface_mut()
                .iter_mut()
                .for_each(|s| s[3] = SURFACE_SHORE);
            for e in f.ecology_mut() {
                e[ECOLOGY_CONTINENT] =
                    encode_continent_shore(Continent::Eurasia as u8, ShoreLevels { rock, shingle });
            }
        }
        g
    };
    for (rock, shingle, want) in [
        (0, 0, (true, false)),
        (0, 1, (true, false)),
        (0, 3, (false, true)),
        (1, 2, (false, true)),
        (3, 0, (false, false)),
    ] {
        let g = shore(rock, shingle);
        let got = (beach_sand(&g, 5.0, 9.0), beach_shingle(&g, 5.0, 9.0));
        assert_eq!(got, want, "{rock} rock, {shingle} shingle");
        let ground = shore_ground(&g, 5.0, 9.0);
        assert!(
            (ground.rock - f32::from(rock) / 3.0).abs() < 1e-3,
            "{ground:?}"
        );
        assert!((ground.sand + ground.shingle + ground.rock - 1.0).abs() < 1e-3);
    }
    let tile = TileRect {
        min_m: [-100.0, -100.0],
        size_m: 200.0,
    };
    let boulders = |g: &RegionGrid| place_tile(&field_of(g), SizeClass::Boulder, tile).len();
    assert_eq!(boulders(&shore(0, 0)), 0);
    let rocky = boulders(&shore(3, 0));
    assert!((800..2_400).contains(&rocky), "{rocky}");

    // A town's waterfront keeps the rock below it, but not the boulders its streets displaced.
    let (corner, urban) = (1e3_f32, f32::from(Cover::Urban as u8));
    let town = Survey::from_rows(vec![
        [-corner, -corner, 3.0 * corner, -corner],
        [-corner, 3.0 * corner, urban, 0.0],
    ]);
    let settled = SettlementField::default().with_land_cover(&town);
    assert!(settled.urban(0.0, 0.0));
    let in_town = |g: &RegionGrid| {
        let field = PlantField {
            settlements: Some(&settled),
            ..field_of(g)
        };
        place_tile(&field, SizeClass::Boulder, tile).len()
    };
    assert_eq!(in_town(&shore(3, 0)), rocky);
    let mut inland = shore(3, 0);
    for f in [&mut inland.inner, &mut inland.apron] {
        f.elevation_m_mut().iter_mut().for_each(|h| *h = 6.0);
    }
    assert!(boulders(&inland) > 0);
    assert_eq!(in_town(&inland), 0);
}

/// No tree, shrub or grass roots in a shore's pebbles or bare rock near the water; behind a sandy
/// beach, or higher up, they do.
#[test]
fn nothing_grows_on_a_shores_low_rock_and_pebbles() {
    use crate::region::grid::encode_continent_shore;
    use crate::region::shore::ShoreLevels;
    let tile = TileRect {
        min_m: [-60.0, -60.0],
        size_m: 120.0,
    };
    let plants = |h: f32, rock: u8, shingle: u8| {
        let mut g = grid_with(
            dir(50.8, -0.1),
            YearsBp(0.0),
            BiomeClass::TemperateBroadleaf,
            Continent::Eurasia,
            0,
            |_, _| h,
        );
        for f in [&mut g.inner, &mut g.apron] {
            for e in f.ecology_mut() {
                e[ECOLOGY_CONTINENT] =
                    encode_continent_shore(Continent::Eurasia as u8, ShoreLevels { rock, shingle });
            }
        }
        [SizeClass::Tree, SizeClass::Shrub, SizeClass::Ground]
            .map(|class| place_tile(&field_of(&g), class, tile).len())
    };
    assert_eq!(plants(2.0, 2, 1), [0; 3]);
    assert_eq!(plants(2.0, 0, 3), [0; 3]);
    let sand = plants(2.0, 0, 0);
    assert!(sand[0] > 100, "{sand:?}");
    assert_eq!(plants(8.0, 0, 3), plants(8.0, 0, 0));
}

#[test]
fn dry_beach_sand_keeps_off_swash_mangroves_ice_and_polar_shores() {
    use super::dry_beach_sand;
    use crate::region::grid::{SURFACE_SHORE, encode_continent_mangrove};
    let beach = |biome: BiomeClass, h: f32, water: f32, ice: u8, shore: u8, mangrove: u8| {
        let mut g = grid_with(
            dir(36.0, -75.7),
            YearsBp(0.0),
            biome,
            Continent::Americas,
            40,
            |_, _| h,
        );
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(water);
            for s in f.surface_mut() {
                s[2] = ice;
                s[3] = shore;
            }
            for e in f.ecology_mut() {
                e[ECOLOGY_CONTINENT] = if mangrove > 0 {
                    encode_continent_mangrove(Continent::Americas as u8, mangrove)
                } else if shore != 0 {
                    crate::region::grid::encode_continent_shore(
                        Continent::Americas as u8,
                        crate::region::shore::ShoreLevels::default(),
                    )
                } else {
                    Continent::Americas as u8
                };
            }
        }
        g
    };

    assert!(dry_beach_sand(
        &beach(
            BiomeClass::TemperateBroadleaf,
            0.7,
            0.0,
            0,
            SURFACE_SHORE,
            0
        ),
        0.0,
        0.0
    ));
    assert!(dry_beach_sand(
        &beach(BiomeClass::MonsoonSavanna, 0.7, 0.0, 0, SURFACE_SHORE, 0),
        0.0,
        0.0
    ));
    // Inland without shore flag.
    assert!(!dry_beach_sand(
        &beach(BiomeClass::TemperateBroadleaf, 0.7, 0.0, 0, 0, 0),
        0.0,
        0.0
    ));
    // Underwater.
    assert!(!dry_beach_sand(
        &beach(
            BiomeClass::TemperateBroadleaf,
            0.7,
            1.0,
            0,
            SURFACE_SHORE,
            0
        ),
        0.0,
        0.0
    ));
    // Icy / snowy.
    assert!(!dry_beach_sand(
        &beach(
            BiomeClass::TemperateBroadleaf,
            0.7,
            0.0,
            255,
            SURFACE_SHORE,
            0
        ),
        0.0,
        0.0
    ));
    // Mangrove mudflat.
    assert!(!dry_beach_sand(
        &beach(BiomeClass::MonsoonSavanna, 0.7, 0.0, 0, SURFACE_SHORE, 6),
        0.0,
        0.0
    ));
    // Polar biomes.
    assert!(!dry_beach_sand(
        &beach(BiomeClass::Tundra, 0.7, 0.0, 0, SURFACE_SHORE, 0),
        0.0,
        0.0
    ));
    assert!(!dry_beach_sand(
        &beach(BiomeClass::IceCap, 0.7, 0.0, 0, SURFACE_SHORE, 0),
        0.0,
        0.0
    ));
    // Swash zone on a gentle slope crossing sea level.
    let mut slope = grid_with(
        dir(36.0, -75.7),
        YearsBp(0.0),
        BiomeClass::TemperateBroadleaf,
        Continent::Americas,
        40,
        |x, _| (0.02 * x) as f32,
    );
    for f in [&mut slope.inner, &mut slope.apron] {
        f.water_level_m_mut().fill(0.0);
        for s in f.surface_mut() {
            s[3] = SURFACE_SHORE;
        }
        for e in f.ecology_mut() {
            e[ECOLOGY_CONTINENT] = crate::region::grid::encode_continent_shore(
                Continent::Americas as u8,
                crate::region::shore::ShoreLevels::default(),
            );
        }
    }
    assert!(
        swash_crest_m(&slope, 5.0, 0.0) > 0.0,
        "expected gentle shore at x=5 to lie in swash"
    );
    assert!(!dry_beach_sand(&slope, 5.0, 0.0));
    assert!(dry_beach_sand(&slope, 45.0, 0.0));
}

/// Water counts as near out to [`SHORE_REACH_M`] on every side of it, from the shore itself on,
/// and the water fade answers for ground far from any without a look at it.
#[test]
fn drawn_water_is_near_within_the_shores_reach() {
    use super::near_drawn_water;
    // Ground rising 0.05 m a metre out of the water, whose edge (drawn deeper than 5 cm) is the
    // line 1 m into it.
    for k in 0..8 {
        let (s, c) = (f64::from(k) * std::f64::consts::FRAC_PI_4).sin_cos();
        let mut g = grid_with(
            dir(7.0, 14.6),
            YearsBp(0.0),
            BiomeClass::MonsoonSavanna,
            Continent::Africa,
            60,
            |x, z| (0.05 * (x * c + z * s)) as f32,
        );
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(0.0);
            for e in f.ecology_mut() {
                e[super::ECOLOGY_WATER_FADE] = 0;
            }
        }
        // Up the slope and 3 km along the shore from the middle.
        let near = |g: &RegionGrid, up: f64| {
            near_drawn_water(g, up * c - 3_000.0 * s, up * s + 3_000.0 * c)
        };
        for up in [-500.0, -10.0, 0.0, 10.0, 18.5] {
            assert!(near(&g, up), "{k}: {up}");
        }
        for up in [19.5, 30.0, 500.0] {
            assert!(!near(&g, up), "{k}: {up}");
        }
    }
}

/// The water fade answers only where all four texels round the point carry it, the texels are
/// fine enough, and the apron too where it shows.
#[test]
fn a_full_water_fade_answers_without_probing() {
    use super::near_drawn_water;
    use crate::region::grid::{Field, RegionSpec};
    use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
    // A flooded region, 586 m texels, whose fades alone may say otherwise.
    let grid = |inner_fade: u8, apron_res: u32, apron_fade: u8| {
        let field = |res: u32, size_m: f64, fade: u8| {
            let n = (res * res) as usize;
            let mut f = Field::dry(res, size_m, vec![-5.0; n], vec![[0; 4]; n]);
            f.water_level_m_mut().fill(0.0);
            for e in f.ecology_mut() {
                e[super::ECOLOGY_WATER_FADE] = fade;
            }
            f
        };
        RegionGrid {
            spec: RegionSpec::new(dir(7.0, 14.6), YearsBp(0.0), 1),
            inner: field(513, REGION_SIZE_M, inner_fade),
            apron: field(apron_res, APRON_SIZE_M, apron_fade),
            boulders: Vec::new(),
        }
    };
    let edge = REGION_SIZE_M / 2.0 - 100.0;
    let full = grid(255, 129, 255);
    assert!(!near_drawn_water(&full, 100.0, 100.0));
    // The apron's texels are too wide to answer where the apron shows.
    assert!(near_drawn_water(&full, edge, 0.0));
    assert!(near_drawn_water(&grid(254, 129, 255), 100.0, 100.0));
    let mut one = grid(255, 129, 255);
    let col = 513 / 2;
    one.inner.ecology_mut()[(col * 513 + col) as usize][super::ECOLOGY_WATER_FADE] = 200;
    assert!(near_drawn_water(&one, 100.0, 100.0));
    assert!(!near_drawn_water(&one, 2_000.0, 100.0));
}

/// Plants keep a margin off a rock's foot from their base; a boulder from its own side.
#[test]
fn a_boulder_keeps_its_own_width_off_a_rock() {
    use super::{ROCK_MARGIN_M, on_rock};
    let rock = crate::voxel::testkit::every_kind()[0];
    let plant = |kind: PlantKind, x: f64| Plant {
        kind,
        local_m: rock.seat_m + rock.dir_to_region(bevy_math::Vec3::X * x as f32),
        height_m: 2.0,
        yaw: 0.0,
        seed: 1,
        biome: BiomeClass::Mediterranean,
        era: vegetation_era(YearsBp(0.0)),
    };
    // The end of its foot along its own first axis.
    let foot = f64::from(rock.local_bounds().1.x);
    for (kind, margin) in [
        (PlantKind::Boulder, ROCK_MARGIN_M + 2.0),
        (PlantKind::BroadleafTree, ROCK_MARGIN_M),
    ] {
        let margin = f64::from(margin);
        assert!(
            on_rock(&[rock], &plant(kind, foot + margin - 0.05)),
            "{kind:?}"
        );
        assert!(
            !on_rock(&[rock], &plant(kind, foot + margin + 0.05)),
            "{kind:?}"
        );
        assert!(!on_rock(&[], &plant(kind, 0.0)));
    }
}

/// Sand-sea biomes on dry, open ground are the desert's floor; other biomes are not.
#[test]
fn only_a_sandy_biome_is_a_desert_floor() {
    let at = |biome| {
        let mut g = grid_with(
            dir(23.0, 10.0),
            YearsBp(0.0),
            biome,
            Continent::Africa,
            60,
            |_, _| 300.0,
        );
        for f in [&mut g.inner, &mut g.apron] {
            for s in f.surface_mut() {
                s[2] = 0;
            }
        }
        super::desert_floor(&g, 0.0, 0.0)
    };
    assert!(at(BiomeClass::HotDesert));
    assert!(!at(BiomeClass::MonsoonSavanna));
    assert!(!at(BiomeClass::TemperateBroadleaf));
}
