//! The volcano tests that build regions with the generator (moved from core's `region::volcano`).

use timefly_core::deep_time::YearsBp;
use timefly_core::geo::RenderDir;
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::RegionSpec;
use timefly_core::region::volcano::fixtures::{site_vents, vent_frame};
use timefly_core::region::volcano::*;
use timefly_core::terrain::{
    LodSettings, blended_surface_m, drawn_ground_m, nearby_height_bound_m,
};
use timefly_core::testkit::FnField;

use crate::generate::{FieldKind, RegionGenerator, RegionGrid, Texel};

fn sample(id: u32, age: f64, x: f64, z: f64) -> Stamp {
    let dir = vent_frame(id).local_to_dir(x, z);
    stamp(dir, YearsBp(age), |_| 0., 1600.).unwrap()
}

fn terrain() -> FnField<impl Fn(RenderDir) -> f64 + Sync> {
    FnField {
        f: |_| 1700.,
        spacing_m: 18000.,
        koppen: None,
    }
}

fn spec(center: RenderDir, age: f64) -> RegionSpec {
    RegionSpec {
        inner_res: 33,
        apron_res: 17,
        ..RegionSpec::new(center, YearsBp(age), 7)
    }
}

#[test]
fn volcano_summit_detail_does_not_lift_ocean() {
    let ocean = FnField {
        f: |_| -200.,
        spacing_m: 18000.,
        koppen: None,
    };
    let g = RegionGenerator::new(spec(vent_frame(283030).center, 0.), &ocean, None).finish();
    assert_eq!(g.ground_features(), &[]);
    assert!(blended_surface_m(&g, 0., 0.) <= 0.);
}

#[test]
fn volcano_overlaps_agree_and_the_lake_disappears() {
    let v = vent_frame(322160);
    let field = terrain();
    let at = |offset, age| -> Texel {
        RegionGenerator::new(spec(v.local_to_dir(offset, 0.), age), &field, None)
            .sample_texel_in(FieldKind::Inner, v.center)
    };
    let lake = at(0., 0.);
    assert_eq!(lake, at(60000., 0.));
    assert_eq!((lake.h, lake.water_level_m), (1289., 1883.));
    let cone = at(0., 8000.);
    assert_eq!(cone.h, 3700.);
    assert!(cone.water_level_m < cone.h);
}

#[test]
fn volcano_ten_sites_agree_across_shifted_regions() {
    let field = terrain();
    for id in [
        "batur",
        "rinjani",
        "paektu",
        "bandai",
        "laki",
        "deception-island",
        "rangitoto",
        "eldfell",
        "kelimutu",
        "novarupta-katmai",
    ] {
        let (frame, points) = site_vents(id);
        for age in [0., 250.] {
            let a = RegionGenerator::new(spec(frame.local_to_dir(-25000., 0.), age), &field, None);
            let b = RegionGenerator::new(spec(frame.local_to_dir(25000., 0.), age), &field, None);
            let compare = |x, z| {
                let dir = frame.local_to_dir(x, z);
                let left = a.sample_texel_in(FieldKind::Inner, dir);
                let right = b.sample_texel_in(FieldKind::Inner, dir);
                assert_eq!(left, right, "{id} age {age} at {x},{z}");
                assert_eq!(left.h.to_bits(), right.h.to_bits());
                assert_eq!(left.water_level_m.to_bits(), right.water_level_m.to_bits());
            };
            for i in -40..=40 {
                let d = f64::from(i) * 125.;
                compare(d, 0.);
                compare(0., d);
            }
            for &[x, z] in &points {
                compare(x, z);
            }
        }
    }
}

fn grid(id: u32, age: f64) -> RegionGrid {
    RegionGenerator::new(spec(vent_frame(id).center, age), &terrain(), None).finish()
}

#[test]
fn volcano_flight_reaches_floor_between_texels_and_skims_lake() {
    let settings = LodSettings::region();
    for (id, rim, radius, depth) in [(283030, 3776., 250., 250.), (341060, 2809., 200., 100.)] {
        let g = grid(id, 0.);
        let ground = |x| drawn_ground_m(&g, &settings, x, 0., 0);
        assert!((ground(radius) - rim).abs() < 3.);
        assert!((ground(0.) - (rim - depth)).abs() < 3.);
        assert!((blended_surface_m(&g, 0., 0.) - (rim - depth)).abs() < 1.);
        assert!(nearby_height_bound_m(&g, radius, 0., 10.) >= rim);
    }
    assert_eq!(grid(341060, 100.).ground_features(), &[]);
    assert_eq!(blended_surface_m(&grid(322160, 0.), 0., 0.), 1883.);
}

#[test]
fn volcano_coast_changes_are_dated_and_use_ocean_water() {
    for (id, age, land) in [
        (372010, 0., true),
        (372010, 100., false),
        (262000, 0., true),
        (262000, 97., false),
        (262000, 35., true),
        (262000, 500., true),
        (243040, 0., false),
        (243040, 8., true),
        (243040, 100., false),
        (212040, 0., true),
        (212040, 2500., false),
        (212040, 4000., true),
    ] {
        let center = vent_frame(id).center;
        let ocean = FnField {
            f: |_| -130.,
            spacing_m: 18000.,
            koppen: None,
        };
        let texel = RegionGenerator::new(spec(center, age), &ocean, None)
            .sample_texel_in(FieldKind::Inner, center);
        assert_eq!(texel.h > 0., land, "{id} at {age}");
        assert_eq!(texel.water_level_m, 0.);
    }
    assert_eq!(sample(282080, 100., 4550., 1050.).sea, Some(false));
    assert_eq!(sample(282080, 500., 4550., 1050.).sea, Some(true));
}

#[test]
fn volcano_both_nearby_summits_draw() {
    let a = vent_frame(352050).center;
    let b = vent_frame(352071).center;
    let frame = RegionFrame {
        center: RenderDir((a.0 + b.0).normalize()),
    };
    let g = RegionGenerator::new(spec(frame.center, 0.), &terrain(), None).finish();
    for (center, bed) in [(a, 5661.), (b, 6226.)] {
        let (x, z) = frame.dir_to_local(center).unwrap();
        assert!((drawn_ground_m(&g, &LodSettings::region(), x, z, 0) - bed).abs() < 3.);
    }
}

#[test]
fn volcano_overlapping_shields_are_continuous_and_region_independent() {
    let a = vent_frame(332020);
    let b = vent_frame(332030);
    let (x, z) = a.dir_to_local(b.center).unwrap();
    let at = |t| a.local_to_dir(x * t, z * t);
    let field = terrain();
    let left = RegionGenerator::new(spec(a.center, 0.), &field, None);
    let right = RegionGenerator::new(spec(b.center, 0.), &field, None);
    let mut last: Option<f32> = None;
    for i in 0..=1000 {
        let dir = at(i as f64 / 1000.);
        let h = left.sample_point(dir).0;
        assert_eq!(h, right.sample_point(dir).0);
        if let Some(prev) = last {
            assert!((h - prev).abs() < 45., "{i} {h} {prev}");
        }
        last = Some(h);
    }
}
