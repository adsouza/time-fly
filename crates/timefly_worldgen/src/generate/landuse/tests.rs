use std::sync::{Arc, OnceLock};

use proptest::prelude::*;

use super::*;
use timefly_core::formats::{DType, Grid, GridKind};
use timefly_core::geo::RenderDir;
use timefly_core::landuse::DEFAULT_DENSITY_SCALE;
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::grid::{LANDUSE_CLEARING, LANDUSE_CROPLAND};
use timefly_core::spatial::lattice_cells_salted;
use timefly_core::testkit::dir;

/// A 0.25° land-use grid whose cropland swings smoothly (a 10° by 7.5° pattern), pasture a tenth,
/// no built-up land, and the cells south of 60°S unknown.
fn smooth_grid() -> Grid {
    let (width, height) = (1440u32, 720u32);
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height {
        for col in 0..width {
            if row >= 600 {
                data.extend_from_slice(&[255; 4]);
                continue;
            }
            let a = std::f64::consts::TAU * f64::from(col) / 40.0;
            let b = std::f64::consts::TAU * f64::from(row) / 30.0;
            let crop = (127.0 + 100.0 * a.sin() * b.cos()).round() as u8;
            data.extend_from_slice(&[40, crop, 25, 0]);
        }
    }
    Grid {
        kind: GridKind::LatLon,
        dtype: DType::U8,
        channels: 4,
        width,
        height,
        data,
    }
}

/// Two steps (1,000 and 2,000 years) holding the same smooth grid.
fn steps() -> &'static LandUseSteps {
    static STEPS: OnceLock<LandUseSteps> = OnceLock::new();
    STEPS.get_or_init(|| {
        let grid = Arc::new(smooth_grid());
        let mut s = LandUseSteps::new(&[YearsBp(1000.0), YearsBp(2000.0)], DEFAULT_DENSITY_SCALE);
        assert!(s.insert(YearsBp(1000.0), grid.clone()));
        assert!(s.insert(YearsBp(2000.0), grid));
        s
    })
}

fn spec_at(lat: f64, lon: f64, age: f64) -> RegionSpec {
    RegionSpec::new(dir(lat, lon), YearsBp(age), 1)
}

fn field(res: u32) -> Field {
    let n = (res * res) as usize;
    Field::dry(res, REGION_SIZE_M, vec![0.0; n], vec![[0; 4]; n])
}

fn passed(spec: &RegionSpec, steps: &LandUseSteps, res: u32) -> Field {
    let mut f = field(res);
    landuse_pass(&mut f, spec, steps);
    f
}

#[test]
fn a_field_starts_with_no_land_use() {
    assert!(field(9).landuse().iter().all(|t| *t == LANDUSE_NONE));
}

/// Nothing loaded for the age, or an age older than HYDE's oldest step: the field stays natural.
#[test]
fn ages_before_hyde_are_natural() {
    let mut f = field(9);
    f.landuse_mut().fill([1, 2, 3, 4]);
    landuse_pass(&mut f, &spec_at(27.3, 68.1, 2500.0), steps());
    assert!(f.landuse().iter().all(|t| *t == LANDUSE_NONE));
    let unloaded = LandUseSteps::new(&[YearsBp(1000.0), YearsBp(2000.0)], DEFAULT_DENSITY_SCALE);
    let f = passed(&spec_at(27.3, 68.1, 1500.0), &unloaded, 9);
    assert!(f.landuse().iter().all(|t| *t == LANDUSE_NONE));
    // Loaded and in range: known.
    let f = passed(&spec_at(27.3, 68.1, 1500.0), steps(), 9);
    assert!(f.landuse().iter().all(|t| *t != LANDUSE_NONE));
}

/// Each texel holds the land use at its own direction; unknown cells stay unknown, the clearing
/// is the shares' sum.
#[test]
fn texels_read_the_land_use_at_their_direction() {
    let spec = spec_at(48.0, 10.0, 1200.0);
    let f = passed(&spec, steps(), 17);
    let basis = spec.frame().basis();
    for (k, t) in f.landuse().iter().enumerate() {
        let (row, col) = (k as u32 / 17, k as u32 % 17);
        let (x, z) = f.local_of(row, col);
        let geo = render_to_geo(basis.local_to_dir(x, z));
        assert_eq!(*t, encode_landuse(&values(steps(), geo, spec.snapshot)));
        assert!(t[LANDUSE_CLEARING] >= t[LANDUSE_CROPLAND], "{t:?}");
        assert_eq!(t[2], 0);
    }
    let south = passed(&spec_at(-75.0, 0.0, 1200.0), steps(), 9);
    assert!(south.landuse().iter().all(|t| *t == LANDUSE_NONE));
}

/// The strip size doesn't change the result.
#[test]
fn strips_give_the_same_field() {
    let spec = spec_at(30.0, 70.0, 1700.0);
    let whole = passed(&spec, steps(), 33);
    let mut f = field(33);
    let mut pass = LandUsePass::new(&spec, steps());
    let mut n = 0;
    while !pass.step(&mut f, steps(), 5) {
        n += 1;
    }
    assert_eq!(n, 6);
    assert_eq!(f.landuse(), whole.landuse());
}

/// A byte of `field` read bilinearly at local `(x, z)`.
fn bilinear(f: &Field, byte: usize, x: f64, z: f64) -> f64 {
    let u = (x + f.size_m / 2.0) / f.spacing_m();
    let v = (z + f.size_m / 2.0) / f.spacing_m();
    let last = f64::from(f.res() - 1);
    let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
    let (fu, fv) = (u - c0, v - r0);
    let n = f.res() as usize;
    let at = |r: f64, c: f64| f64::from(f.landuse()[r as usize * n + c as usize][byte]);
    let top = at(r0, c0) + (at(r0, c0 + 1.0) - at(r0, c0)) * fu;
    let bottom = at(r0 + 1.0, c0) + (at(r0 + 1.0, c0 + 1.0) - at(r0 + 1.0, c0)) * fu;
    top + (bottom - top) * fv
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(timefly_core::testkit::proptest_cases(24)))]

    /// Two regions whose centres lie up to 120 km apart read the same land use where they
    /// overlap, to their interpolation.
    #[test]
    fn overlapping_regions_agree_on_the_landuse_field(
        lat in -50.0f64..60.0,
        lon in -180.0f64..180.0,
        east in -120e3f64..120e3,
        north in -120e3f64..120e3,
        px in -0.4f64..0.4,
        pz in -0.4f64..0.4,
    ) {
        let a = spec_at(lat, lon, 1300.0);
        let b_centre = a.frame().local_to_dir(east, -north);
        let b = RegionSpec::new(b_centre, YearsBp(1300.0), 1);
        let (fa, fb) = (passed(&a, steps(), 65), passed(&b, steps(), 65));
        // A point inside both inner fields.
        let (x, z) = (east / 2.0 + px * REGION_SIZE_M / 2.0, -north / 2.0 + pz * REGION_SIZE_M / 2.0);
        let point = a.frame().local_to_dir(x, z);
        let (xb, zb) = b.frame().dir_to_local(point).unwrap();
        prop_assume!(xb.abs() < REGION_SIZE_M / 2.0 && zb.abs() < REGION_SIZE_M / 2.0);
        prop_assume!(x.abs() < REGION_SIZE_M / 2.0 && z.abs() < REGION_SIZE_M / 2.0);
        for byte in [LANDUSE_CROPLAND, LANDUSE_CLEARING] {
            let (va, vb) = (bilinear(&fa, byte, x, z), bilinear(&fb, byte, xb, zb));
            prop_assert!((va - vb).abs() <= 2.0, "byte {byte}: {va} against {vb}");
        }
    }
}

/// A thin land use everywhere (about 5% cropland, a few people per km²), as HYDE gives the upper
/// Euphrates in 3400 BCE.
fn thin_steps() -> &'static LandUseSteps {
    static STEPS: OnceLock<LandUseSteps> = OnceLock::new();
    STEPS.get_or_init(|| {
        let (width, height) = (1440u32, 720u32);
        let data = [40u8, 13, 6, 0].repeat((width * height) as usize);
        let grid = Arc::new(Grid {
            kind: GridKind::LatLon,
            dtype: DType::U8,
            channels: 4,
            width,
            height,
            data,
        });
        let mut s = LandUseSteps::new(&[YearsBp(1000.0), YearsBp(2000.0)], DEFAULT_DENSITY_SCALE);
        assert!(s.insert(YearsBp(1000.0), grid.clone()));
        assert!(s.insert(YearsBp(2000.0), grid));
        s
    })
}

/// A field `size_m` across of `res` texels for `spec`, passed over `steps`.
fn passed_small(spec: &RegionSpec, steps: &LandUseSteps, res: u32, size_m: f64) -> Field {
    let n = (res * res) as usize;
    let mut f = Field::dry(res, size_m, vec![0.0; n], vec![[0; 4]; n]);
    landuse_pass(&mut f, spec, steps);
    f
}

/// The settlement lattice cells within `tile` that could keep a site, found the plain way.
fn anchors_in(spec: &RegionSpec, steps: &LandUseSteps, tile: TileRect) -> Vec<[f64; 2]> {
    let basis = spec.frame().basis();
    lattice_cells_salted(&basis, tile, SITE_CELL_M, site_salt())
        .filter_map(|cell| {
            let lu = values(steps, render_to_geo(cell.dir), spec.snapshot);
            let area = cell.area_m2(SITE_CELL_M) / 1e6;
            (lu.cropland.is_some_and(|c| c > 0.0)
                && seed_unit(cell.seed, STREAM_KEEP) < keep_bound(&lu, true, area))
            .then(|| basis.dir_to_local(cell.dir))
            .flatten()
            .map(|(x, z)| [x, z])
        })
        .collect()
}

/// Thin cropland gathers round the cells villages are drawn from (the owner's bug shot near
/// Şanlıurfa at 5,435 years ago, 2026-12-08: a lone field kilometres from anyone), and the
/// field's share over a wide area still follows the land use.
#[test]
fn thin_fields_gather_round_the_village_cells() {
    let spec = spec_at(37.4, 38.0, 1500.0);
    let (res, size) = (129u32, 40_000.0);
    let f = passed_small(&spec, thin_steps(), res, size);
    let reach = GATHER_REACH_M * GATHER_SEARCH_REACHES;
    let anchors = anchors_in(
        &spec,
        thin_steps(),
        TileRect {
            min_m: [-size / 2.0 - reach, -size / 2.0 - reach],
            size_m: size + 2.0 * reach,
        },
    );
    assert!(anchors.len() > 20, "{} anchors", anchors.len());
    let hyde = values(thin_steps(), render_to_geo(spec.center), spec.snapshot)
        .cropland
        .unwrap();
    let (mut near, mut far, mut all) = ((0.0, 0), (0.0, 0), 0.0);
    for (k, t) in f.landuse().iter().enumerate() {
        let (x, z) = f.local_of(k as u32 / res, k as u32 % res);
        let d = anchors
            .iter()
            .map(|a| (a[0] - x).hypot(a[1] - z))
            .fold(f64::INFINITY, f64::min);
        let crop = f64::from(t[LANDUSE_CROPLAND]) / 254.0;
        all += crop;
        if d < 600.0 {
            near = (near.0 + crop, near.1 + 1);
        } else if d > 2_500.0 {
            far = (far.0 + crop, far.1 + 1);
        }
        // The clearing follows the cropland.
        assert!(t[LANDUSE_CLEARING] >= t[LANDUSE_CROPLAND], "{t:?}");
    }
    let (near, far) = (near.0 / f64::from(near.1), far.0 / f64::from(far.1.max(1)));
    let mean = all / f64::from(res * res);
    assert!(near > 3.0 * f64::from(hyde), "near {near}, HYDE {hyde}");
    assert!(far < 0.1 * f64::from(hyde), "far {far}, HYDE {hyde}");
    assert!(
        (mean - f64::from(hyde)).abs() < 0.25 * f64::from(hyde),
        "mean {mean}, HYDE {hyde}"
    );
}

/// The anchors are the lattice's, so two overlapping regions find the same ones, and the strip
/// size doesn't change the gathered field.
#[test]
fn gathered_fields_agree_across_regions_and_strips() {
    let a = spec_at(37.4, 38.0, 1500.0);
    let b = RegionSpec::new(
        a.frame().local_to_dir(7_000.0, -4_000.0),
        YearsBp(1500.0),
        1,
    );
    let (ba, bb) = (a.frame().basis(), b.frame().basis());
    let (mut ga, mut gb) = (Gather::default(), Gather::default());
    let mut found_a: Vec<RenderDir> = Vec::new();
    for k in -2..2 {
        for p in ga.band(k, &ba, 20_000.0, thin_steps(), a.snapshot) {
            found_a.push(ba.local_to_dir(p[0], p[1]));
        }
    }
    let mut found_b: Vec<RenderDir> = Vec::new();
    for k in -4..4 {
        for p in gb.band(k, &bb, 30_000.0, thin_steps(), b.snapshot) {
            found_b.push(bb.local_to_dir(p[0], p[1]));
        }
    }
    // Every anchor A found well inside B's search is one B found too.
    let mut checked = 0;
    for d in &found_a {
        let (x, z) = bb.dir_to_local(*d).unwrap();
        if x.abs() > 25_000.0 || z.abs() > 20_000.0 {
            continue;
        }
        checked += 1;
        assert!(
            found_b.iter().any(|e| (e.0 - d.0).length() * 6.371e6 < 1.0),
            "{x}, {z} missing from the other region"
        );
    }
    assert!(checked > 20, "{checked}");
    // Strips.
    let whole = passed_small(&a, thin_steps(), 65, 20_000.0);
    let n = 65u32;
    let mut f = Field::dry(n, 20_000.0, vec![0.0; 65 * 65], vec![[0; 4]; 65 * 65]);
    let mut pass = LandUsePass::new(&a, thin_steps());
    while !pass.step(&mut f, thin_steps(), 7) {}
    assert_eq!(f.landuse(), whole.landuse());
}

// ---------------------------------------------------------------------------------------------
// Dry lands farm their rivers (the owner, 2026-12-14).

use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::region::grid::encode_river;

/// A dry texel's cropland: raised by its water, lowered away from it; a wet one's, or one with
/// no water in its window, left as HYDE has it.
#[test]
fn dry_cropland_moves_to_the_water() {
    let lu = LandUseSample {
        density_per_km2: Some(20.0),
        cropland: Some(0.05),
        pasture: Some(0.1),
        built: Some(0.0),
        inhabited: Some(true),
    };
    let at = |pull, mean: f32, dry: f32| WaterAt {
        pull,
        mean,
        spread: dry / (mean + WATER_MEAN_SOFT),
        dry,
    };
    let crop = |pull, mean, dry| watered(&lu, at(pull, mean, dry)).cropland.unwrap();
    // Wet, or no water near: unchanged.
    assert_eq!(crop(1.0, 0.3, 0.0), 0.05);
    assert_eq!(crop(0.0, 0.0, 1.0), 0.05);
    // Desert by a river whose band fills a third of the window: about three times as much on
    // the bank (with the soft share left in place), little on the sand.
    let by = crop(1.0, 0.3, 1.0);
    let off = crop(0.0, 0.3, 1.0);
    assert!(by > 0.15 && by < 0.17, "{by}");
    assert!(off < 0.005, "{off}");
    // Unknown and zero cropland stay so; the pasture is not moved.
    let none = LandUseSample {
        cropland: None,
        ..lu
    };
    assert_eq!(watered(&none, at(1.0, 0.3, 1.0)), none);
    assert_eq!(watered(&lu, at(1.0, 0.3, 1.0)).pasture, Some(0.1));
}

/// A desert field `spacing_m` apart, `res` texels across, its ground rising 1 m a km from a
/// 60 m river that winds north–south near column `river_col`.
fn desert_river(res: u32, spacing_m: f64, river_col: f64) -> Field {
    let n = (res * res) as usize;
    let mut f = Field::dry(
        res,
        spacing_m * f64::from(res - 1),
        vec![0.0; n],
        vec![
            [
                BiomeClass::HotDesert as u8,
                VegetationEra::Modern as u8,
                0,
                0
            ];
            n
        ],
    );
    let hw = 30.0;
    for r in 0..res {
        let centre = river_col + 6.0 * (f64::from(r) / 17.0).sin();
        for c in 0..res {
            let i = (r * res + c) as usize;
            let offset = (f64::from(c) - centre) * spacing_m;
            f.elevation_m_mut()[i] = 200.0 + (offset.abs() / 1000.0) as f32;
            f.water_level_m_mut()[i] = f.elevation_m()[i] - 5.0;
            if offset.abs() <= hw + 2.0 * spacing_m {
                // The river's surface, drawn only inside its ribbon.
                let ribbon = hw - offset.abs();
                f.river_mut()[i] = encode_river(ribbon as f32, 0.4, 0.0, offset as f32);
                f.water_level_m_mut()[i] = 200.5;
            }
        }
    }
    f
}

/// The pull's mean over the field, and the share of the land use it keeps: moving the fields
/// keeps HYDE's cropland over the window (no floor adds any), with caps aside.
#[test]
fn moving_fields_keeps_the_share_over_the_window() {
    let mut f = desert_river(161, 300.0, 80.0);
    let mut eco = crate::generate::ecology::EcologyPass::new(&f);
    while !eco.step(&mut f, u32::MAX) {}
    let water = Watered::new(eco.take_farm_water());
    let lu = LandUseSample {
        density_per_km2: Some(20.0),
        cropland: Some(0.05),
        pasture: Some(0.1),
        built: Some(0.0),
        inhabited: Some(true),
    };
    // Over the middle rows' full width (48 km, the river's whole window inside).
    let (mut sum, mut count, mut bank, mut sand) = (0.0, 0, 0.0f32, 1.0f32);
    for r in 60..100 {
        for c in 0..161 {
            let w = water.at(r, c);
            let crop = watered(&lu, w).cropland.unwrap();
            sum += f64::from(crop);
            count += 1;
            if w.pull > 0.9 {
                bank = bank.max(crop);
            }
            if (52..57).contains(&c) {
                sand = sand.min(crop);
            }
        }
    }
    let mean = sum / f64::from(count);
    assert!((mean - 0.05).abs() < 0.0075, "mean {mean}");
    assert!(bank > 0.2, "bank {bank}");
    assert!(sand < 0.01, "sand {sand}");
}

/// The pass over a desert river: fields gather on the river's flats, the sand far off keeps
/// HYDE's thin share (no water in its window), and the strip size doesn't matter.
#[test]
fn a_desert_rivers_fields_cling_to_its_flats() {
    let spec = spec_at(0.3, 38.0, 1500.0);
    let (res, spacing) = (161u32, 500.0);
    let mut whole = desert_river(res, spacing, 40.0);
    ecology_and_landuse_pass(&mut whole, &spec, thin_steps());
    // Strips.
    let mut f = desert_river(res, spacing, 40.0);
    let mut eco = crate::generate::ecology::EcologyPass::new(&f);
    while !eco.step(&mut f, 9) {}
    let mut pass = LandUsePass::with_water(&spec, thin_steps(), eco.take_farm_water());
    while !pass.step(&mut f, thin_steps(), 7) {}
    assert_eq!(f.landuse(), whole.landuse());
    // Without water, for the village gather alone.
    let mut dry = desert_river(res, spacing, 40.0);
    landuse_pass(&mut dry, &spec, thin_steps());
    // The mean cropland byte between `lo` and `hi` metres from the river's centre line.
    let band = |f: &Field, lo: f64, hi: f64| {
        let (mut s, mut n) = (0.0, 0);
        for r in 20..140 {
            let centre = 40.0 + 6.0 * (f64::from(r) / 17.0).sin();
            for c in 0..res {
                let d = (f64::from(c) - centre).abs() * spacing;
                if d >= lo && d < hi {
                    s += f64::from(f.landuse()[(r * res + c) as usize][LANDUSE_CROPLAND]);
                    n += 1;
                }
            }
        }
        s / f64::from(n)
    };
    let (near, near_dry) = (band(&whole, 0.0, 1_000.0), band(&dry, 0.0, 1_000.0));
    let (mid, mid_dry) = (band(&whole, 5_000.0, 9_000.0), band(&dry, 5_000.0, 9_000.0));
    let (far, far_dry) = (
        band(&whole, 40_000.0, 60_000.0),
        band(&dry, 40_000.0, 60_000.0),
    );
    println!("near {near} ({near_dry}), mid {mid} ({mid_dry}), far {far} ({far_dry})");
    assert!(near > 2.5 * near_dry, "near {near} against {near_dry}");
    assert!(mid < 0.3 * mid_dry, "mid {mid} against {mid_dry}");
    assert!(
        (far - far_dry).abs() <= 0.05 * far_dry,
        "far {far} against {far_dry}"
    );
}

/// Two regions over the same desert river read the same fields where everything within two
/// tents of a texel (32 km) lies inside both.
#[test]
fn overlapping_regions_agree_on_watered_fields() {
    let (res, spacing) = (241u32, 500.0);
    let big_res = 321u32;
    let big = desert_river(big_res, spacing, 160.0);
    let centre = spec_at(0.3, 38.0, 1500.0);
    let window = |col0: u32| {
        let n = (res * res) as usize;
        let mut f = Field::dry(
            res,
            spacing * f64::from(res - 1),
            vec![0.0; n],
            vec![[0; 4]; n],
        );
        for r in 0..res {
            for c in 0..res {
                let (i, j) = (
                    (r * res + c) as usize,
                    ((40 + r) * big_res + col0 + c) as usize,
                );
                f.elevation_m_mut()[i] = big.elevation_m()[j];
                f.surface_mut()[i] = big.surface()[j];
                f.water_level_m_mut()[i] = big.water_level_m()[j];
                f.river_mut()[i] = big.river()[j];
            }
        }
        // The window's centre, in the big field's frame.
        let (x, z) = big.local_of(40 + res / 2, col0 + res / 2);
        let spec = RegionSpec::new(centre.frame().local_to_dir(x, z), centre.snapshot, 1);
        ecology_and_landuse_pass(&mut f, &spec, thin_steps());
        f
    };
    let (a, b) = (window(0), window(80));
    let (mut checked, mut farmed) = (0, 0);
    for r in 100..140u32 {
        for c in 150..171u32 {
            let ta = a.landuse()[(r * res + c) as usize];
            let tb = b.landuse()[(r * res + c - 80) as usize];
            checked += 1;
            if ta[LANDUSE_CROPLAND] > 40 {
                farmed += 1;
            }
            assert!(
                ta[LANDUSE_CROPLAND].abs_diff(tb[LANDUSE_CROPLAND]) <= 2,
                "({r}, {c}): {ta:?} against {tb:?}"
            );
        }
    }
    assert!(farmed > 20, "{farmed} of {checked} farmed");
}

/// Nobody farms or grazes a mangrove forest: the share of the texel under mangroves comes out
/// of its cropland and pasture, and the built-up ground and the unknowns stay as they were.
#[test]
fn mangroves_take_their_share_of_the_fields() {
    let lu = LandUseSample {
        density_per_km2: Some(40.0),
        cropland: Some(0.4),
        pasture: Some(0.2),
        built: Some(0.05),
        inhabited: Some(true),
    };
    let under = under_mangroves(&lu, 0.75);
    assert!((under.cropland.unwrap() - 0.1).abs() < 1e-6);
    assert!((under.pasture.unwrap() - 0.05).abs() < 1e-6);
    assert_eq!(under.built, Some(0.05));
    assert_eq!(under_mangroves(&lu, 0.0), lu);
    let unknown = LandUseSample {
        cropland: None,
        ..lu
    };
    assert_eq!(under_mangroves(&unknown, 1.0).cropland, None);
}

/// The forest map's open ground takes its HYDE cell's fields: a texel under a closed forest
/// farms nothing, one in a cell's open ground farms its share of the cell's fields over that
/// ground, and no texel farms more than its open ground holds.
#[test]
fn fields_fit_round_the_mapped_forest() {
    let lu = LandUseSample {
        density_per_km2: Some(40.0),
        cropland: Some(0.3),
        pasture: Some(0.1),
        built: Some(0.1),
        inhabited: Some(true),
    };
    let fitted = |open, mean| fit_to_forest(&lu, open, mean);
    // Closed forest.
    assert_eq!(fitted(0.0, 0.5).cropland, Some(0.0));
    assert_eq!(fitted(0.0, 0.5).pasture, Some(0.0));
    // Open ground in a half-forested cell: twice its fields, crop and pasture alike.
    let open = fitted(1.0, 0.5);
    assert!((open.cropland.unwrap() - 0.6).abs() < 1e-6, "{open:?}");
    assert!((open.pasture.unwrap() - 0.2).abs() < 1e-6, "{open:?}");
    assert_eq!(open.built, lu.built);
    // Over the cell the fields still follow HYDE: half the texels open, half closed.
    let mean = (fitted(1.0, 0.5).cropland.unwrap() + fitted(0.0, 0.5).cropland.unwrap()) / 2.0;
    assert!((mean - 0.3).abs() < 1e-6, "{mean}");
    // Capped at the open ground the built share leaves, and at the largest gain.
    let tight = fitted(0.5, 0.05);
    let farmed = tight.cropland.unwrap() + tight.pasture.unwrap();
    assert!((farmed - 0.4).abs() < 1e-6, "{tight:?}");
    let far = fitted(1.0, 0.01);
    assert!(
        far.cropland.unwrap() + far.pasture.unwrap() <= 0.9 + 1e-6,
        "{far:?}"
    );
    // An open cell is left as HYDE has it; unknowns stay unknown.
    assert_eq!(fitted(1.0, 1.0), lu);
    let unknown = LandUseSample {
        pasture: None,
        ..lu
    };
    assert_eq!(fit_to_forest(&unknown, 0.0, 0.5), unknown);
}

/// At a stop with a forest map, a forest biome's open ground is cleared of its trees and
/// canopy, its forest farms nothing, and a steppe's clearing stays its fields'.
#[test]
fn a_forest_biome_is_cleared_to_the_map() {
    use timefly_core::region::biome::BiomeClass;
    use timefly_core::vegetation::forests::{FOREST_COVER, FOREST_KIND};
    let steps = {
        let grid = Arc::new(smooth_grid());
        let mut s = LandUseSteps::new(&[YearsBp(0.0), YearsBp(1000.0)], DEFAULT_DENSITY_SCALE);
        assert!(s.insert(YearsBp(0.0), grid.clone()));
        assert!(s.insert(YearsBp(1000.0), grid));
        s
    };
    // The Black Forest at Present.
    let spec = spec_at(48.2, 8.2, 0.0);
    let res = 17;
    for biome in [BiomeClass::TemperateBroadleaf, BiomeClass::Steppe] {
        let mut f = field(res);
        for (i, t) in f.forest_mut().iter_mut().enumerate() {
            // The west half under closed forest, the east half open.
            *t = if (i as u32 % res) < res / 2 {
                [255, 255, 0, FOREST_COVER | FOREST_KIND]
            } else {
                [0, 0, 0, FOREST_COVER]
            };
        }
        for s in f.surface_mut() {
            s[0] = biome as u8;
        }
        landuse_pass(&mut f, &spec, &steps);
        for (i, t) in f.landuse().iter().enumerate() {
            let col = i as u32 % res;
            if col < res / 2 {
                assert_eq!(t[LANDUSE_CROPLAND], 0, "{biome:?} {t:?}");
                assert_eq!(t[LANDUSE_CLEARING], 0, "{biome:?} {t:?}");
            } else if biome == BiomeClass::TemperateBroadleaf {
                assert_eq!(t[LANDUSE_CLEARING], 254, "{biome:?} {t:?}");
            } else {
                // The fields' own clearing: crop, pasture and built-up ground.
                let sum: u32 = t[..3].iter().map(|&b| u32::from(b)).sum();
                assert!(t[LANDUSE_CROPLAND] > 0, "{biome:?} {t:?}");
                assert!(
                    u32::from(t[LANDUSE_CLEARING]).abs_diff(sum.min(254)) <= 1,
                    "{t:?}"
                );
            }
        }
    }
    // Before the maps the fields are HYDE's alone.
    let old = spec_at(48.2, 8.2, 1000.0);
    let mut f = field(res);
    f.forest_mut().fill([255, 255, 0, FOREST_KIND]);
    for s in f.surface_mut() {
        s[0] = BiomeClass::TemperateBroadleaf as u8;
    }
    landuse_pass(&mut f, &old, &steps);
    let plain = passed(&old, &steps, res);
    assert_eq!(f.landuse(), plain.landuse());
}

/// Iceland's forest biome is cleared to its own woods at stops without a map, and at those older
/// than any land use, where the rest stays unknown.
#[test]
fn iceland_is_cleared_to_its_woods_at_every_stop() {
    use timefly_core::vegetation::forests::{FOREST_COVER, FOREST_KIND};
    let ages = [YearsBp(0.0), YearsBp(1000.0)];
    let mut steps = LandUseSteps::new(&ages, DEFAULT_DENSITY_SCALE);
    for age in ages {
        assert!(steps.insert(age, Arc::new(smooth_grid())));
    }
    let res = 17;
    for age in [250.0, 21_000.0] {
        let mut f = field(res);
        for (i, t) in f.forest_mut().iter_mut().enumerate() {
            let cover = if (i as u32 % res) < res / 2 { 153 } else { 0 };
            *t = [cover, 0, 255, FOREST_COVER | FOREST_KIND];
        }
        for s in f.surface_mut() {
            s[0] = BiomeClass::TemperateRainforest as u8;
        }
        landuse_pass(&mut f, &spec_at(65.65, -19.45, age), &steps);
        for (i, t) in f.landuse().iter().enumerate() {
            let wooded = (i as u32 % res) < res / 2;
            assert_eq!(t[LANDUSE_CLEARING], if wooded { 0 } else { 254 }, "{t:?}");
            if wooded && age < 1000.0 {
                assert_eq!(t[LANDUSE_CROPLAND], 0);
            }
            if age > 1000.0 {
                assert_eq!(t[LANDUSE_CROPLAND], LANDUSE_UNKNOWN);
            }
        }
    }
}

use timefly_core::region::grid::LANDUSE_PASTURE;

/// A desert field `res` texels 300 m apart over `height(row, col)` (m), with a lake standing at
/// 100 m over every texel below it, as the generator writes one: the lake's level over its
/// water, and the ground's own level 5 m under it elsewhere.
fn desert_lake(res: u32, height: impl Fn(u32, u32) -> f32) -> Field {
    let n = (res * res) as usize;
    let mut f = Field::dry(
        res,
        300.0 * f64::from(res - 1),
        vec![0.0; n],
        vec![
            [
                BiomeClass::HotDesert as u8,
                VegetationEra::Modern as u8,
                0,
                0
            ];
            n
        ],
    );
    for r in 0..res {
        for c in 0..res {
            let i = (r * res + c) as usize;
            let h = height(r, c);
            f.elevation_m_mut()[i] = h;
            f.water_level_m_mut()[i] = if h < 100.0 { 100.0 } else { h - 5.0 };
        }
    }
    f
}

/// Texel `i`'s cropland and pasture bytes.
fn farmed(f: &Field, i: usize) -> (u8, u8) {
    let t = f.landuse()[i];
    (t[LANDUSE_CROPLAND], t[LANDUSE_PASTURE])
}

/// The owner's Qinghai Lake shot (2026-12-15): fields drawn on shoals a metre out of the lake.
/// No texel under the lake holds fields, nor a two-texel shoal, nor a spit or shore a few
/// decimetres over the lake; an island of 2.25 km² and the shore above the beach keep theirs.
#[test]
fn a_lakes_water_shoals_and_beach_hold_no_fields() {
    let res = 41u32;
    // The lake fills the west half; the ground rises 0.5 m a texel east of column 20.
    let height = |r: u32, c: u32| -> f32 {
        let (r, c) = (r as i32, c as i32);
        // A shoal of two texels, 1.4 m out of the water (as at 37.10°N 100.37°E).
        if (r, c) == (10, 10) || (r, c) == (11, 10) {
            return 101.4;
        }
        // An island of 5 × 5 texels, 5 m high.
        if (25..30).contains(&r) && (5..10).contains(&c) {
            return 105.0;
        }
        // A spit 0.4 m high, one texel wide, out from the shore along row 20.
        if r == 20 && (14..20).contains(&c) {
            return 100.4;
        }
        if c < 20 {
            95.0
        } else {
            100.3 + 0.5 * (c - 20) as f32
        }
    };
    let spec = spec_at(0.3, 38.0, 1500.0);
    for with_ecology in [true, false] {
        let mut f = desert_lake(res, height);
        if with_ecology {
            ecology_and_landuse_pass(&mut f, &spec, thin_steps());
        } else {
            landuse_pass(&mut f, &spec, thin_steps());
        }
        let at = |r: u32, c: u32| farmed(&f, (r * res + c) as usize);
        for r in 0..res {
            for c in 0..res {
                if height(r, c) < 100.0 {
                    assert_eq!(at(r, c), (0, 0), "lake ({r}, {c})");
                }
            }
        }
        // The shore well above the beach, and the island, are farmed either way.
        assert!(at(20, 30).0 > 0, "{:?}", at(20, 30));
        assert!(at(27, 7).0 > 0, "{:?}", at(27, 7));
        if with_ecology {
            assert_eq!(at(10, 10), (0, 0), "shoal");
            assert_eq!(at(11, 10), (0, 0), "shoal");
            for c in 14..20 {
                assert_eq!(at(20, c), (0, 0), "spit at column {c}");
            }
            // The beach (0.3 m over the lake) is bare; the texel behind it keeps its fields.
            assert_eq!(at(5, 20), (0, 0), "beach");
            assert!(at(5, 21).0 > 0, "{:?}", at(5, 21));
        }
    }
}

/// Whether each texel is on a 4-connected patch of land of fewer than `max` texels that does
/// not reach the field's edge, by flood fill (the test's own reckoning of an islet).
fn islet_texels(land: &[bool], res: usize, max: usize) -> Vec<bool> {
    let mut seen = vec![false; land.len()];
    let mut out = vec![false; land.len()];
    for start in 0..land.len() {
        if !land[start] || seen[start] {
            continue;
        }
        let (mut patch, mut todo, mut edge) = (vec![], vec![start], false);
        seen[start] = true;
        while let Some(i) = todo.pop() {
            patch.push(i);
            let (r, c) = (i / res, i % res);
            edge |= r == 0 || c == 0 || r + 1 == res || c + 1 == res;
            let mut next = vec![];
            if r > 0 {
                next.push(i - res);
            }
            if r + 1 < res {
                next.push(i + res);
            }
            if c > 0 {
                next.push(i - 1);
            }
            if c + 1 < res {
                next.push(i + 1);
            }
            for j in next {
                if land[j] && !seen[j] {
                    seen[j] = true;
                    todo.push(j);
                }
            }
        }
        if !edge && patch.len() < max {
            for i in patch {
                out[i] = true;
            }
        }
    }
    out
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(timefly_core::testkit::proptest_cases(48)))]

    /// Fields never sit on water: over any desert lake shore and its islands, no texel under
    /// drawn water and no islet holds cropland or pasture, in strips of any size; and the land
    /// is farmed somewhere.
    #[test]
    fn fields_never_sit_on_water(
        bumps in proptest::collection::vec((0u32..33, 0u32..33, -6.0f32..6.0, 1.0f32..5.0), 1..12),
        rows in 1u32..40,
    ) {
        let res = 33u32;
        let height = |r: u32, c: u32| -> f32 {
            let mut h = 96.0 + 0.4 * c as f32;
            for &(br, bc, lift, radius) in &bumps {
                let d2 = (r as f32 - br as f32).powi(2) + (c as f32 - bc as f32).powi(2);
                h += lift * (-d2 / (radius * radius)).exp();
            }
            h
        };
        let spec = spec_at(0.3, 38.0, 1500.0);
        let mut f = desert_lake(res, height);
        let mut eco = crate::generate::ecology::EcologyPass::new(&f);
        while !eco.step(&mut f, rows) {}
        let mut pass = LandUsePass::with_water(&spec, thin_steps(), eco.take_farm_water());
        while !pass.step(&mut f, thin_steps(), rows) {}
        let n = res as usize;
        let land: Vec<bool> = (0..n * n).map(|i| f.elevation_m()[i] >= 100.0).collect();
        let islets = islet_texels(&land, n, (ISLET_MAX_M2 / (300.0 * 300.0)).ceil() as usize);
        let mut farmed_land = 0;
        for i in 0..n * n {
            let (crop, pasture) = farmed(&f, i);
            if !land[i] || islets[i] {
                prop_assert_eq!((crop, pasture), (0, 0), "texel {} (islet {})", i, islets[i]);
            } else if crop > 0 {
                farmed_land += 1;
            }
        }
        prop_assert!(farmed_land > 0);
    }
}

#[test]
fn built_up_texels_flatten_detail_relief_via_water_fade() {
    let grid_with_built = |built: u8| -> LandUseSteps {
        let (width, height) = (1440u32, 720u32);
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..width * height {
            data.extend_from_slice(&[0, 0, 0, built]);
        }
        let grid = Arc::new(Grid {
            kind: GridKind::LatLon,
            dtype: DType::U8,
            channels: 4,
            width,
            height,
            data,
        });
        let mut s = LandUseSteps::new(&[YearsBp(1000.0), YearsBp(2000.0)], DEFAULT_DENSITY_SCALE);
        assert!(s.insert(YearsBp(1000.0), grid.clone()));
        assert!(s.insert(YearsBp(2000.0), grid));
        s
    };
    let spec = spec_at(40.75, -73.98, 1500.0);
    let mut rural = field(9);
    rural.ecology_mut().fill([0, 0, 0, 200]);
    landuse_pass(&mut rural, &spec, &grid_with_built(0));
    assert!(rural.ecology().iter().all(|e| e[ECOLOGY_WATER_FADE] == 200));

    let mut urban = field(9);
    urban.ecology_mut().fill([0, 0, 0, 200]);
    urban.ecology_mut()[0][ECOLOGY_WATER_FADE] = 0;
    landuse_pass(&mut urban, &spec, &grid_with_built(250));
    assert_eq!(urban.ecology()[0][ECOLOGY_WATER_FADE], 0);
    assert!(
        urban.ecology()[1..]
            .iter()
            .all(|e| e[ECOLOGY_WATER_FADE] == 0)
    );
}
