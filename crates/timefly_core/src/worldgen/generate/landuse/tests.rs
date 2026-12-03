use std::sync::{Arc, OnceLock};

use proptest::prelude::*;

use super::*;
use crate::formats::{DType, Grid, GridKind};
use crate::landuse::DEFAULT_DENSITY_SCALE;
use crate::worldgen::REGION_SIZE_M;
use crate::worldgen::grid::{LANDUSE_CLEARING, LANDUSE_CROPLAND};
use crate::worldgen::testkit::dir;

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
    #![proptest_config(ProptestConfig::with_cases(24))]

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
