use super::*;
use bevy_math::DVec3;
use proptest::prelude::*;
use timefly_core::cube::{CubeFace, texel_center_dir};
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::Grid;
use timefly_core::geodynamics::{CrustModel, PlateIndex};
use timefly_core::globe::{PlateRotations, plate_rotations, rendered_surface};
use timefly_core::region::coarse::{DeepField, RecentField, SnapshotField, snapshot_field};
use timefly_core::region::tiles::TileSet;
use timefly_core::surface::FrameSelection;
use timefly_core::testkit::*;

fn spec_at(centre: RenderDir, ma: f64, inner_res: u32, apron_res: u32) -> RegionSpec {
    RegionSpec {
        center: centre,
        snapshot: YearsBp::from_myr(ma),
        seed: 7,
        inner_res,
        apron_res,
        sea_level_anomaly_m: 0.0,
    }
}

fn generate<F: CoarseField>(spec: RegionSpec, field: &F) -> RegionGrid {
    RegionGenerator::new(spec, field, None).finish()
}

/// A grid as comparable bits: (inner heights, inner surface, apron heights, apron surface).
type GridBits = (Vec<u32>, Vec<[u8; 4]>, Vec<u32>, Vec<[u8; 4]>);

fn bits(grid: &RegionGrid) -> GridBits {
    let b = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    (
        b(grid.inner.elevation_m()),
        grid.inner.surface().to_vec(),
        b(grid.apron.elevation_m()),
        grid.apron.surface().to_vec(),
    )
}

/// Rolling terrain from sea floor to mountains, so every branch of the generator runs.
fn hilly(d: RenderDir) -> f64 {
    let p = d.0 * 40.0;
    2200.0 * (p.x.sin() * p.y.cos() + 0.4 * p.z.sin()) - 300.0
}

fn assert_finite(grid: &RegionGrid, label: &str) {
    for f in [&grid.inner, &grid.apron] {
        assert!(
            f.elevation_m().iter().all(|h| h.is_finite()),
            "{label}: non-finite height"
        );
        assert!(
            f.surface().iter().all(|s| s[0] < 12 && s[1] < 6),
            "{label}: bad surface code"
        );
        assert_eq!(f.elevation_m().len(), (f.res() * f.res()) as usize);
    }
}

#[test]
fn coastline_clamp_rule() {
    assert_eq!(coastline_clamp(-50.0, [10.0, 20.0, 5.0, 1.0]), 1.0);
    assert_eq!(coastline_clamp(300.0, [10.0, 20.0, 5.0, 1.0]), 300.0);
    assert_eq!(coastline_clamp(50.0, [-10.0, -20.0, -5.0, -1.0]), -1.0);
    assert_eq!(coastline_clamp(-300.0, [-10.0, -20.0, -5.0, -1.0]), -300.0);
    assert_eq!(coastline_clamp(50.0, [-10.0, 20.0, -5.0, -1.0]), 50.0);
    assert_eq!(
        coastline_clamp(-50.0, [10.0, 0.0, 5.0, 1.0]),
        -50.0,
        "0 is not land"
    );
}

proptest! {
    #[test]
    fn coastline_clamp_keeps_the_corners_side(
        h in -9000.0f64..9000.0,
        corners in prop::array::uniform4(-9000.0f64..9000.0),
    ) {
        let out = coastline_clamp(h, corners);
        if corners.iter().all(|&c| c > 0.0) {
            prop_assert!(out >= 1.0 && out >= h);
        } else if corners.iter().all(|&c| c < 0.0) {
            prop_assert!(out <= -1.0 && out <= h);
        } else {
            prop_assert_eq!(out, h);
        }
        // Only ever moves h towards the corners' side, and only as far as ±1 m.
        prop_assert!(out == h || out.abs() == 1.0);
    }
}

#[test]
fn paleo_trough_survives_between_land_corners() {
    // One outer corner crosses zero while the bed at the centre stays deep.
    for edge in [-0.01, 0.0, 0.01] {
        assert_eq!(
            detail::paleo_height(-150.0, -20.0, [edge, 27.0, 4.0, 2.0]),
            -170.0
        );
    }
    assert!(detail::paleo_height(4.0, -20.0, [3.0; 4]) > 0.0);
    assert!(detail::paleo_height(-4.0, 20.0, [-3.0; 4]) < 0.0);
    assert_eq!(detail::paleo_height(4.0, 20.0, [3.0; 4]), 24.0);
    assert_eq!(detail::paleo_height(-4.0, -20.0, [-3.0; 4]), -24.0);
}

#[test]
fn detail_never_lifts_open_ocean() {
    // Deep-time spacing gives the most octaves and the biggest amplitude.
    for depth in [-2.0, -60.0, -4000.0] {
        let field = FnField {
            f: |d: RenderDir| depth - 300.0 * (d.0.x * 50.0).sin().abs(),
            spacing_m: 111_000.0,
            koppen: None,
        };
        let grid = generate(spec_at(dir(-20.0, -140.0), 100.0, 65, 33), &field);
        for f in [&grid.inner, &grid.apron] {
            let top = f.elevation_m().iter().cloned().fold(f32::MIN, f32::max);
            assert!(top <= -1.0, "depth {depth}: {top}");
        }
    }
}

/// The fine relief boxes ([`timefly_core::region::fine_relief`]) join the inner field's ground where
/// it is today's terrain: over a flat field at the Grand Canyon, the Colorado's bed at Phantom
/// Ranch falls and Yavapai Point rises by the shipped box's residual at Present, and nothing
/// moves at 30,000 years ago (the PaleoDEM-era rule) or in the apron.
#[test]
fn fine_relief_joins_todays_ground_only() {
    let field = FnField {
        f: |_: RenderDir| 1500.0,
        spacing_m: 1852.0,
        koppen: Some(4),
    };
    let relief = timefly_core::region::fine_relief::shipped();
    let centre = dir(36.1, -112.1);
    let points = [(36.1006, -112.095), (36.0657, -112.1175), (35.75, -112.5)];
    for (ma, on) in [(0.0, true), (0.03, false)] {
        let g = RegionGenerator::new(spec_at(centre, ma, 129, 33), &field, None);
        for (lat, lon) in points {
            let want = 1500.0 + if on { relief.residual_m(lat, lon) } else { 0.0 };
            let (h, _) = g.sample_point(dir(lat, lon));
            assert!(
                (f64::from(h) - want).abs() < 25.0,
                "{ma} Ma at {lat}, {lon}: {h} m against {want:.0} m"
            );
            let (apron, _) = g.sample_point_in(FieldKind::Apron, dir(lat, lon));
            assert!((f64::from(apron) - 1500.0).abs() < 25.0, "apron {apron} m");
        }
    }
    assert!(relief.residual_m(36.1006, -112.095) < -200.0);
}

/// Texels on today's mangrove map take its level beside their continent in ecology byte 1, in
/// the Holocene only: a low flat field at the Indus delta's south-east creeks, at Present and
/// in the last glacial (its texels then stand over a sea 120 m lower in the real world, and the
/// map is today's).
#[test]
fn texels_on_the_mangrove_map_carry_its_level() {
    use timefly_core::region::grid::{ecology_continent, ecology_mangrove};
    let field = FnField {
        f: |_: RenderDir| 1.0,
        spacing_m: 1852.0,
        koppen: Some(4),
    };
    let centre = dir(23.927, 67.573);
    let forest = dir(23.927, 67.573);
    let city = dir(24.86, 67.01);
    let now = RegionGenerator::new(spec_at(centre, 0.0, 129, 33), &field, None);
    let t = now.sample_texel_in(FieldKind::Inner, forest);
    assert_eq!(t.mangrove, timefly_core::vegetation::mangroves::LEVELS);
    assert_eq!(t.continent, Continent::Eurasia);
    assert_eq!(now.sample_texel_in(FieldKind::Inner, city).mangrove, 0);
    let glacial = RegionGenerator::new(spec_at(centre, 0.02, 129, 33), &field, None);
    assert_eq!(
        glacial.sample_texel_in(FieldKind::Inner, forest).mangrove,
        0
    );
    // The grid keeps both in byte 1.
    let grid = now.finish();
    let i = (64 * 129 + 64) as usize;
    let byte = grid.inner.ecology()[i][ecology::ECOLOGY_CONTINENT];
    assert_eq!(ecology_continent(byte), Continent::Eurasia as u8);
    assert!(ecology_mangrove(byte) > 0.9, "{byte:#x}");
}

/// The coast's texels record what the shore is made of in ecology byte 1 in place of the
/// mangroves' level: Brighton's shingle from the map, nothing on ground too high or too deep to be
/// a shore, nor on the bare land before plants. A rocky shore's ground is rough.
#[test]
fn texels_of_the_coast_carry_their_shores_ground() {
    use timefly_core::region::frame::EARTH_RADIUS_M;
    use timefly_core::region::grid::{ecology_continent, ecology_shore};
    let sample = |h: f64, ma: f64, lat: f64, lon: f64| {
        let at = dir(lat, lon);
        // Ground `h` high there, falling to the sea in the south.
        let field = FnField {
            f: move |d: RenderDir| h + (d.0 - at.0).y * EARTH_RADIUS_M / 100.0,
            spacing_m: 1852.0,
            koppen: Some(15),
        };
        let g = RegionGenerator::new(spec_at(at, ma, 129, 33), &field, None);
        let shore = g.sample_texel_in(FieldKind::Inner, at).shore;
        let grid = g.finish();
        (shore, grid.inner.ecology()[(64 * 129 + 64) as usize])
    };
    let (brighton, bytes) = sample(1.0, 0.0, 50.8185, -0.1360);
    assert!(brighton.unwrap().shingle >= 2, "{brighton:?}");
    let byte = bytes[ecology::ECOLOGY_CONTINENT];
    assert_eq!(ecology_shore(byte), brighton);
    assert_eq!(ecology_continent(byte), Continent::Eurasia as u8);
    for (h, ma) in [(90.0, 0.0), (-40.0, 0.0), (1.0, 600.0)] {
        assert_eq!(sample(h, ma, 50.8185, -0.1360).0, None, "{h} m, {ma} Ma");
    }
    let (hudson, rough) = sample(1.0, 0.0, 40.8020, -73.9740);
    assert_eq!(hudson.unwrap().rock, 2);
    assert!(
        rough[ecology::ECOLOGY_ROUGHNESS] > bytes[ecology::ECOLOGY_ROUGHNESS] + 40,
        "{rough:?} {bytes:?}"
    );
}

/// Texels on land read the forest map (`vegetation::forests`): the Black Forest at Present
/// carries the 2020 map's closed conifer cover, in 1776 only the 1992 map's kind of trees, and
/// in the last glacial nothing.
#[test]
fn texels_on_land_carry_the_forest_map() {
    use timefly_core::vegetation::forests::{self, FOREST_COVER, FOREST_KIND, FOREST_NONE};
    let field = FnField {
        f: |_: RenderDir| 600.0,
        spacing_m: 1852.0,
        koppen: Some(15),
    };
    let centre = dir(48.2, 8.2);
    let now = RegionGenerator::new(spec_at(centre, 0.0, 129, 33), &field, None);
    let t = now.sample_texel_in(FieldKind::Inner, centre);
    let (forest, flags) = forests::of_texel(t.forest);
    assert_eq!(flags, FOREST_COVER | FOREST_KIND, "{t:?}");
    assert!(forest.cover > 0.6 && forest.needle > 0.6, "{forest:?}");
    let colonial = RegionGenerator::new(spec_at(centre, 250e-6, 129, 33), &field, None);
    let (old, flags) = forests::of_texel(colonial.sample_texel_in(FieldKind::Inner, centre).forest);
    assert_eq!(flags, FOREST_KIND);
    assert_eq!(old.cover, 0.0);
    assert!(old.needle > 0.6, "{old:?}");
    let glacial = RegionGenerator::new(spec_at(centre, 0.02, 129, 33), &field, None);
    assert_eq!(
        glacial.sample_texel_in(FieldKind::Inner, centre).forest,
        FOREST_NONE
    );
    // Both stops carry the stand's height (`vegetation::tree_heights`).
    let height = forests::texel_height_m(t.forest).expect("the Black Forest's trees");
    assert!((10.0..50.0).contains(&height), "{height}");
    // Iceland's come from its woods' own history, by the ground's height: at 600 m only what
    // the map sees there, none in the glacial.
    let skagafjordur = dir(65.65, -19.45);
    for ma in [1100e-6, 0.02] {
        let g = RegionGenerator::new(spec_at(skagafjordur, ma, 129, 33), &field, None);
        let t = g.sample_texel_in(FieldKind::Inner, skagafjordur);
        let (forest, flags) = forests::of_texel(t.forest);
        assert_eq!(flags, FOREST_COVER | FOREST_KIND, "{ma} Ma");
        assert!(forest.cover < 0.05, "{ma} Ma: {forest:?}");
        assert_eq!(forest.needle, 0.0);
    }
    // So do its river beds carved to the sea's level, which elsewhere read no map.
    let bed = FnField {
        f: |_: RenderDir| -2.0,
        spacing_m: 1852.0,
        koppen: Some(15),
    };
    for (place, flags) in [(skagafjordur, FOREST_COVER | FOREST_KIND), (centre, 0)] {
        let g = RegionGenerator::new(spec_at(place, 0.0, 129, 33), &bed, None);
        let t = g.sample_texel_in(FieldKind::Inner, place);
        assert_eq!(forests::of_texel(t.forest).1, flags);
    }
    // The grid keeps them in its forest field.
    let grid = now.finish();
    let i = (64 * 129 + 64) as usize;
    assert_eq!(
        forests::of_texel(grid.inner.forest()[i]).1,
        FOREST_COVER | FOREST_KIND
    );
    assert!(forests::texel_height_m(grid.inner.forest()[i]).is_some());
    assert_eq!(grid.inner.forest().len(), grid.inner.elevation_m().len());
    assert_eq!(grid.apron.forest().len(), grid.apron.elevation_m().len());
}

#[test]
fn determinism() {
    let field = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: None,
    };
    let spec = spec_at(dir(12.0, 34.0), 66.0, 33, 17);
    assert_eq!(bits(&generate(spec, &field)), bits(&generate(spec, &field)));
    let other = RegionSpec { seed: 8, ..spec };
    assert_ne!(
        bits(&generate(spec, &field)).0,
        bits(&generate(other, &field)).0,
        "the seed changes the detail"
    );
}

#[test]
fn chunking_is_invisible() {
    let field = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: None,
    };
    let spec = spec_at(dir(-40.0, 100.0), 150.0, 33, 17);
    let whole = bits(&generate(spec, &field));
    for chunk in [1, 7, 64] {
        let mut g = RegionGenerator::new(spec, &field, None);
        assert_eq!(g.rows_remaining(), 33 + 17);
        let mut calls = 0;
        while g.rows_remaining() > 0 {
            g.generate_rows(chunk);
            calls += 1;
        }
        assert_eq!(calls, 50u32.div_ceil(chunk));
        assert_eq!(bits(&g.finish()), whole, "chunks of {chunk}");
    }
    // Blocks produced out of order (as parallel tasks would) and assembled in order.
    let g = RegionGenerator::new(spec, &field, None);
    let late = g.rows(FieldKind::Inner, 20..33);
    let early = g.rows(FieldKind::Inner, 0..20);
    let apron = vec![
        g.rows(FieldKind::Apron, 0..5),
        g.rows(FieldKind::Apron, 5..17),
    ];
    assert_eq!(bits(&g.assemble(vec![early, late], apron)), whole);
}

/// Rolling terrain like [`hilly`], its scale, relief and sea level drawn by a property.
fn rolling(freq: f64, relief: f64, sea_m: f64) -> impl Fn(RenderDir) -> f64 + Sync + Copy {
    move |d| {
        let p = d.0 * freq;
        relief * (p.x.sin() * p.y.cos() + 0.4 * p.z.sin()) - sea_m
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(timefly_core::testkit::proptest_cases(64)))]

    /// Anywhere on the globe, in any deep era, for any rolling terrain and seed, a region is
    /// a function of its spec: the same generated twice, in chunks of any size, from row
    /// blocks split anywhere, and prepared in steps of any budget on one lattice or two.
    #[test]
    fn any_deep_region_is_a_function_of_its_spec(
        lat in -89.0f64..89.0,
        lon in -180.0f64..180.0,
        ma in 2.0f64..400.0,
        seed in any::<u32>(),
        (freq, relief, sea_m) in (5.0f64..60.0, 200.0f64..4000.0, -1000.0f64..1000.0),
        chunk in 1u32..60,
        (split, apron_split) in (0u32..=33, 0u32..=17),
        max_nodes in 1u32..5000,
        two_lattices in any::<bool>(),
    ) {
        let field = FnField {
            f: rolling(freq, relief, sea_m),
            spacing_m: if two_lattices { 1852.0 } else { 111_000.0 },
            koppen: None,
        };
        let spec = RegionSpec { seed, ..spec_at(dir(lat, lon), ma, 33, 17) };
        let whole = bits(&generate(spec, &field));
        prop_assert_eq!(&bits(&generate(spec, &field)), &whole, "twice");
        let mut g = RegionGenerator::new(spec, &field, None);
        while g.rows_remaining() > 0 {
            g.generate_rows(chunk);
        }
        prop_assert_eq!(&bits(&g.finish()), &whole, "chunks of {}", chunk);
        let g = RegionGenerator::new(spec, &field, None);
        let late = g.rows(FieldKind::Inner, split..33);
        let early = g.rows(FieldKind::Inner, 0..split);
        let apron = vec![
            g.rows(FieldKind::Apron, 0..apron_split),
            g.rows(FieldKind::Apron, apron_split..17),
        ];
        prop_assert_eq!(&bits(&g.assemble(vec![early, late], apron)), &whole, "blocks");
        let mut prep = RegionPrep::new(spec, &field, None, None);
        loop {
            let before = prep.units_done();
            let done = prep.step(max_nodes);
            prop_assert!(prep.units_done() - before <= u64::from(max_nodes));
            if done {
                break;
            }
        }
        prop_assert_eq!(&bits(&prep.finish().finish()), &whole, "steps of {}", max_nodes);
    }

    /// Two deep regions any offset apart agree, wherever both reach, inner and apron, on
    /// heights and every surface byte but those read from each region's own apron window:
    /// the biome and the snowline's dryness raise (with the snow it moves).
    #[test]
    fn overlapping_deep_regions_agree(
        lat in -89.0f64..89.0,
        lon in -180.0f64..180.0,
        ma in 2.0f64..400.0,
        seed in any::<u32>(),
        (freq, relief, sea_m) in (5.0f64..60.0, 200.0f64..4000.0, -1000.0f64..1000.0),
        (east, north) in (-150_000.0f64..150_000.0, -150_000.0f64..150_000.0),
    ) {
        let field = FnField {
            f: rolling(freq, relief, sea_m),
            spacing_m: 111_000.0,
            koppen: None,
        };
        let a = dir(lat, lon);
        let frame = RegionFrame { center: a };
        let b = frame.local_to_dir(east, north);
        let spec = |c| RegionSpec { seed, ..spec_at(c, ma, 33, 17) };
        let (ga, gb) = (
            RegionGenerator::new(spec(a), &field, None),
            RegionGenerator::new(spec(b), &field, None),
        );
        // Along the line from one centre to the other, which lies in both regions.
        for k in 0..=8 {
            let t = f64::from(k) / 8.0;
            let p = frame.local_to_dir(t * east, t * north);
            for kind in [FieldKind::Inner, FieldKind::Apron] {
                let (ha, sa) = ga.sample_point_in(kind, p);
                let (hb, sb) = gb.sample_point_in(kind, p);
                prop_assert_eq!(ha.to_bits(), hb.to_bits(), "{:?} probe {}", kind, k);
                assert_same_surface_but_dryness(sa, sb);
            }
        }
    }
}

#[test]
#[should_panic(expected = "misaligned Inner field rows")]
fn assembly_rejects_shifted_rows_even_when_the_total_length_matches() {
    let field = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: None,
    };
    let g = RegionGenerator::new(spec_at(dir(-40.0, 100.0), 150.0, 3, 3), &field, None);
    let mut first = g.rows(FieldKind::Inner, 0..1);
    let mut rest = g.rows(FieldKind::Inner, 1..3);
    rest.ecology.push(first.ecology.pop().unwrap());
    g.join_rows(vec![first, rest], vec![g.rows(FieldKind::Apron, 0..3)]);
}

#[test]
fn generator_is_sync_and_send() {
    fn sync<T: Sync>() {}
    fn send<T: Send>() {}
    type Deep<'a> = RegionGenerator<'a, DeepField<'a>>;
    type Snap<'a> = RegionGenerator<'a, SnapshotField<'a>>;
    sync::<Deep<'static>>();
    sync::<Snap<'static>>();
    send::<Snap<'static>>();
}

#[test]
fn overlap_agreement() {
    let a = dir(30.0, 10.0);
    // About 100 km east.
    let b = RegionFrame { center: a }.local_to_dir(100_000.0, 0.0);
    let probe = RegionFrame { center: a }.local_to_dir(50_000.0, -20_000.0);
    // Recent: everything, biome included, is a function of the direction.
    let mut tiles = flat_tiles_around(&[a, b], 350.0, 26);
    tiles.set_overview(flat_overview(340.0, 26)).unwrap();
    let (era, present) = (ice_frame(380.0, 0.2), ice_frame(350.0, 0.0));
    let recent = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
    let ga = RegionGenerator::new(spec_at(a, 0.021, 33, 17), &recent, None);
    let gb = RegionGenerator::new(spec_at(b, 0.021, 33, 17), &recent, None);
    assert_eq!(ga.sample_point(probe), gb.sample_point(probe));
    // Apron texels too (from the overview), even far apart and with different tiles loaded.
    let only_a = {
        let mut t = flat_tiles(a, 350.0, 26);
        t.set_overview(flat_overview(340.0, 26)).unwrap();
        t
    };
    let recent_a = RecentField::new(&only_a, [&era, &era], 0.0, &present, false).unwrap();
    let ga = RegionGenerator::new(spec_at(a, 0.021, 33, 17), &recent_a, None);
    let far = RegionFrame { center: a }.local_to_dir(900_000.0, 300_000.0);
    assert_eq!(
        ga.sample_point_in(FieldKind::Apron, far),
        gb.sample_point_in(FieldKind::Apron, far)
    );
    // Deep: heights and every byte but the biome (the zonal rule's coast distance comes from
    // each region's own apron window).
    let field = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: None,
    };
    let ga = RegionGenerator::new(spec_at(a, 100.0, 33, 17), &field, None);
    let gb = RegionGenerator::new(spec_at(b, 100.0, 33, 17), &field, None);
    for k in 0..20 {
        let p = RegionFrame { center: a }.local_to_dir(f64::from(k) * 6_000.0, -30_000.0);
        let (ha, sa) = ga.sample_point(p);
        let (hb, sb) = gb.sample_point(p);
        assert_eq!(ha.to_bits(), hb.to_bits(), "probe {k}");
        assert_eq!(sa[1..], sb[1..]);
    }
    // Deep and ETOPO-dominant (the two-level path at 1 Ma), with every tile loaded: heights and
    // all bytes but the biome agree, inner and apron.
    {
        let crust = rift(0);
        let frames = rift_frames(|d| (hilly(d) as f32, true));
        let mut tiles = TileSet::new();
        for r in 15..21 {
            for c in 12..24 {
                tiles
                    .insert(
                        r,
                        c,
                        timefly_core::region::tiles::fixtures::tile_from(r, c, |lat, lon| {
                            (
                                (200.0 + 150.0 * (lat * 3.0).sin() * (lon * 2.0).cos()) as f32,
                                3,
                            )
                        }),
                    )
                    .unwrap();
            }
        }
        tiles.set_overview(flat_overview(250.0, 3)).unwrap();
        let field = rift_deep(&crust, &frames, &tiles, 1.0);
        let c = dir(0.0, -88.0);
        let d = RegionFrame { center: c }.local_to_dir(100_000.0, 0.0);
        let ga = RegionGenerator::new(spec_at(c, 1.0, 33, 17), &field, None);
        let gb = RegionGenerator::new(spec_at(d, 1.0, 33, 17), &field, None);
        for k in 0..20 {
            let p = RegionFrame { center: c }.local_to_dir(f64::from(k) * 6_000.0, 30_000.0);
            for kind in [FieldKind::Inner, FieldKind::Apron] {
                let (ha, sa) = ga.sample_point_in(kind, p);
                let (hb, sb) = gb.sample_point_in(kind, p);
                assert_eq!(ha.to_bits(), hb.to_bits(), "1 Ma {kind:?} probe {k}");
                assert_same_surface_but_dryness(sa, sb);
            }
        }
    }
    // Grid texels are exactly sample_point at their own directions.
    let grid = generate(spec_at(a, 100.0, 33, 17), &field);
    let frame = RegionFrame { center: a };
    for row in 0..33 {
        for col in 0..33 {
            let (x, z) = grid.inner.local_of(row, col);
            let i = (row * 33 + col) as usize;
            let (h, s) = ga.sample_point(frame.local_to_dir(x, z));
            assert_eq!(grid.inner.elevation_m()[i].to_bits(), h.to_bits());
            assert_eq!(grid.inner.surface()[i], s);
        }
    }
}

/// The rift at 100 Ma, frames of 500 m land everywhere, all covered: land exactly where plates
/// are, the ocean shell in the gap.
fn rift_deep<'a>(
    crust: &'a CrustModel,
    frames: &'a [Grid],
    tiles: &'a TileSet,
    age: f64,
) -> SnapshotField<'a> {
    snapshot_field(&timeline(), crust, tiles, false, age, |i| &frames[i]).unwrap()
}

fn rift_frames(paleo: impl Fn(RenderDir) -> (f32, bool)) -> Vec<Grid> {
    (0..7)
        .map(|i| {
            if i < 4 {
                ice_frame(0.0, 0.0)
            } else {
                paleo_frame(&paleo)
            }
        })
        .collect()
}

#[test]
fn deep_matches_globe() {
    let crust = rift(0);
    let frames = rift_frames(|_| (500.0, true));
    let tiles = TileSet::new();
    let field = rift_deep(&crust, &frames, &tiles, 100.0);
    let SnapshotField::Deep(deep) = &field else {
        panic!()
    };
    let sampling = *deep.sampling();
    let rotations: Vec<PlateRotations> = (0..2)
        .map(|p| plate_rotations(crust.rotations(), PlateIndex(p), &sampling))
        .collect();
    // The globe's land, plus the thin era-fixed cracks within 50 km of plate land where a
    // region shows the frames' own land instead of the shell's crack fill (`sliver_land_m`).
    let slivers = std::cell::Cell::new(0);
    let globe_land = |d: RenderDir| {
        let land = rendered_surface(&crust, d, &sampling, &rotations, |_, _| {
            timefly_core::globe::FrameSample {
                elevation_m: 500.0,
                covered: true,
            }
        })
        .is_land();
        if !land && deep.sliver_land_m(d).is_some() {
            slivers.set(slivers.get() + 1);
            return true;
        }
        land
    };
    // Straddling plate 202's western edge (render z ~ 0.3).
    let spec = spec_at(dir(0.0, 72.0), 100.0, 33, 33);
    let g = RegionGenerator::new(spec, &field, None);
    // Coarse truth: every precomputed node has the globe's land/sea sign.
    let mut nodes = 0;
    for lattice in &g.lattices {
        for (f, block) in lattice.blocks.iter().enumerate() {
            let Some(b) = block else { continue };
            for r in 0..b.h {
                for c in 0..b.w {
                    let node = b.nodes[(r * b.w + c) as usize];
                    assert!(lattice.kinds.len() <= 4);
                    let d = texel_center_dir(CubeFace::ALL[f], b.c0 + c, b.r0 + r, lattice.n);
                    assert_eq!(node.elevation_m > 0.0, globe_land(d), "node {d:?}");
                    nodes += 1;
                }
            }
        }
    }
    assert!(nodes > 100);
    // Texels: wherever the four corners agree, the generated sign is the globe's.
    let grid = g.finish();
    let frame = spec.frame();
    let g = RegionGenerator::new(spec, &field, None);
    let (mut agreed, mut land, mut sea) = (0, 0, 0);
    for (kind, f) in [
        (FieldKind::Inner, &grid.inner),
        (FieldKind::Apron, &grid.apron),
    ] {
        for row in 0..f.res() {
            for col in 0..f.res() {
                let (x, z) = f.local_of(row, col);
                let d = frame.local_to_dir(x, z);
                let (_, corners) = g.coarse_and_corners(kind, d);
                let h = f.elevation_m()[(row * f.res() + col) as usize];
                if corners.iter().all(|&c| c > 0.0) || corners.iter().all(|&c| c < 0.0) {
                    agreed += 1;
                    assert_eq!(h > 0.0, corners[0] > 0.0, "{kind:?} ({row},{col})");
                    assert_eq!(h > 0.0, globe_land(d), "{kind:?} ({row},{col}) h {h}");
                }
                if h > 0.0 {
                    land += 1;
                } else {
                    sea += 1;
                }
            }
        }
    }
    assert!(
        agreed > 1000 && land > 100 && sea > 100,
        "{agreed} {land} {sea}"
    );
    // The fixture's gap edge is such a crack along its first 50 km.
    assert!(slivers.get() > 0);
}

#[test]
fn thin_era_fixed_cracks_stay_land() {
    // The 10 Ma Task 8 shot's straight channels: lattice nodes landing in a thin crack between
    // plates read the globe's ocean shell, whose covered land is the -200 m crack fill, so rows
    // of texels dipped below sea level across dry land.
    let frames = rift_frames(|_| (400.0, true));
    let tiles = TileSet::new();
    for (gap_deg, label) in [(0.4f32, "thin"), (4.0, "wide")] {
        let crust = sliver(gap_deg);
        let field = rift_deep(&crust, &frames, &tiles, 100.0);
        let SnapshotField::Deep(deep) = &field else {
            panic!()
        };
        let sampling = *deep.sampling();
        let rotations: Vec<PlateRotations> = (0..2)
            .map(|p| plate_rotations(crust.rotations(), PlateIndex(p), &sampling))
            .collect();
        let mid = crack_dir(0.0, -f64::from(gap_deg) / 2.0);
        let globe = rendered_surface(&crust, mid, &sampling, &rotations, |_, _| {
            timefly_core::globe::FrameSample {
                elevation_m: 400.0,
                covered: true,
            }
        });
        assert_eq!(
            globe,
            timefly_core::globe::RenderedSurface::Ocean,
            "{label}: the globe's crack"
        );
        let grid = generate(spec_at(mid, 100.0, 65, 33), &field);
        let lowest = |f: &Field| f.elevation_m().iter().copied().fold(f32::MAX, f32::min);
        let g = RegionGenerator::new(spec_at(mid, 100.0, 65, 33), &field, None);
        if label == "thin" {
            // 44 km wide: every crack point is within 50 km of plate land.
            assert_eq!(deep.sliver_land_m(mid), Some(400.0));
            assert!(
                lowest(&grid.inner) > 0.0,
                "inner dips to {}",
                lowest(&grid.inner)
            );
            assert!(
                lowest(&grid.apron) > 0.0,
                "apron dips to {}",
                lowest(&grid.apron)
            );
        } else {
            // 445 km wide: its middle is a real gap and keeps the globe's water.
            assert_eq!(deep.sliver_land_m(mid), None);
            assert!(g.sample_point(mid).0 < 0.0);
            let edge = crack_dir(0.0, -0.1);
            assert!(deep.sliver_land_m(edge).is_some(), "the gap's first 50 km");
        }
    }
}

#[test]
fn detail_has_no_step_at_plate_boundaries() {
    // Two plates meeting with no gap, over flat 400 m land: only the detail's seed changes
    // across the boundary. Each key's detail is independent noise, so without blending the
    // boundary was a step of hundreds of metres along a straight footprint edge: the dark lines
    // of the 10 Ma Task 8 shot.
    let crust = sliver(0.0);
    let frames = rift_frames(|_| (400.0, true));
    let tiles = TileSet::new();
    let field = rift_deep(&crust, &frames, &tiles, 100.0);
    let grid = generate(spec_at(crack_dir(0.0, 0.0), 100.0, 257, 9), &field);
    let f = &grid.inner;
    let n = f.res() as usize;
    let mut steps: Vec<f32> = Vec::new();
    for r in 0..n {
        for c in 0..n - 1 {
            steps.push((f.elevation_m()[r * n + c + 1] - f.elevation_m()[r * n + c]).abs());
        }
    }
    for r in 0..n - 1 {
        for c in 0..n {
            steps.push((f.elevation_m()[(r + 1) * n + c] - f.elevation_m()[r * n + c]).abs());
        }
    }
    steps.sort_by(f32::total_cmp);
    let p99 = steps[steps.len() * 99 / 100];
    let worst = *steps.last().unwrap();
    println!("neighbour steps: p99 {p99:.1} m, worst {worst:.1} m");
    assert!(
        worst < 3.0 * p99,
        "a seam: worst step {worst} m vs p99 {p99} m"
    );
}

#[test]
fn recent_adds_ice_delta() {
    let centre = dir(62.0, -45.0);
    let mut tiles = flat_tiles(centre, 100.0, 29);
    tiles.set_overview(flat_overview(100.0, 29)).unwrap();
    let (era, present) = (ice_frame(2100.0, 1.0), ice_frame(100.0, 0.0));
    let field = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
    let grid = generate(spec_at(centre, 0.021, 33, 17), &field);
    for (h, s) in grid.inner.elevation_m().iter().zip(grid.inner.surface()) {
        assert!((h - 2100.0).abs() < 150.0, "{h}");
        assert_eq!(s[2], 255, "ice code");
    }
    // A -100 m shelf with the delta +120: +20 m land, clamped to stay land.
    let mut tiles = flat_tiles(centre, -100.0, 0);
    tiles.set_overview(flat_overview(-100.0, 0)).unwrap();
    let (era, present) = (ice_frame(20.0, 0.0), ice_frame(-100.0, 0.0));
    let field = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
    let grid = generate(spec_at(centre, 0.021, 33, 17), &field);
    for (h, s) in grid.inner.elevation_m().iter().zip(grid.inner.surface()) {
        assert!(*h >= 1.0 && (h - 20.0).abs() < 10.0, "{h}");
        // No corner below sea level: no sea, so no shore, however low the plain.
        assert_eq!(s[3] & SURFACE_SHORE, 0, "{h}");
    }
}

#[test]
fn glacial_eras_lower_the_snowline() {
    // Ruling R18: 3,200 m ground at the Alps' latitude is below today's 3,645 m snowline and
    // above the Last Glacial Maximum's 2,645 m one (sea 120 m lower). A sea 220 km out keeps
    // the dryness raise (ruling R27) at zero: near a coast, humid class. The
    // Hungarian plain has no mapped glacier.
    let centre = dir(46.5, 19.0);
    let field = FnField {
        f: |d: RenderDir| {
            if d.0.dot(centre.0) > (2.0f64).to_radians().cos() {
                3200.0
            } else {
                -1000.0
            }
        },
        spacing_m: 1000.0,
        koppen: Some(26), // Dfb: temperate broadleaf, so only the snowline decides the ice
    };
    let today = generate(spec_at(centre, 0.021, 33, 17), &field);
    assert!(
        today.inner.surface().iter().all(|s| s[2] == 0),
        "no ice today"
    );
    let lgm = RegionSpec {
        sea_level_anomaly_m: -120.0,
        ..spec_at(centre, 0.021, 33, 17)
    };
    let glacial = generate(lgm, &field);
    assert!(
        glacial.inner.surface().iter().all(|s| s[2] == 255),
        "snow at the LGM"
    );
    // The biome is the data's either way; only the ice byte changes.
    assert!(
        glacial
            .inner
            .surface()
            .iter()
            .all(|s| s[0] == BiomeClass::TemperateBroadleaf as u8)
    );
    // The zonal rule (no Köppen class) turns the ground alpine under the lowered snowline.
    let zonal = FnField {
        koppen: None,
        ..field
    };
    let glacial = generate(lgm, &zonal);
    assert!(
        glacial
            .inner
            .surface()
            .iter()
            .all(|s| s[0] == BiomeClass::Alpine as u8)
    );
}

#[test]
fn regions_at_awkward_places_are_finite() {
    let crust = rift(0);
    let frames = rift_frames(|d| (hilly(d) as f32, d.0.x > -0.6));
    let tiles = TileSet::new();
    let deep = rift_deep(&crust, &frames, &tiles, 100.0);
    let places = [
        ("antimeridian east", dir(0.0, 179.9)),
        ("antimeridian west", dir(0.0, -179.9)),
        ("near the north pole", dir(89.5, 10.0)),
        ("near the south pole", dir(-89.5, -170.0)),
        ("north pole", dir(90.0, 0.0)),
        ("open ocean (rift gap)", dir(0.0, -90.0)),
        ("plate boundary", dir(-5.0, 72.0)),
        ("cube corner", RenderDir(DVec3::ONE.normalize())),
    ];
    for (label, centre) in places {
        assert_finite(&generate(spec_at(centre, 100.0, 33, 17), &deep), label);
    }
    // Recent eras across the antimeridian (with tiles) and at a pole (no tiles: cube fallback).
    let centre = dir(-12.0, 179.9);
    let mut tiles = flat_tiles(centre, 40.0, 1);
    tiles.set_overview(flat_overview(40.0, 1)).unwrap();
    let (era, present) = (ice_frame(80.0, 0.0), ice_frame(40.0, 0.0));
    let recent = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
    let grid = generate(spec_at(centre, 0.021, 33, 17), &recent);
    assert_finite(&grid, "recent antimeridian");
    assert!(
        grid.inner.elevation_m().iter().all(|&h| h >= 1.0),
        "all land"
    );
    let empty = TileSet::new();
    let polar = RecentField::new(&empty, [&era, &era], 0.0, &present, true).unwrap();
    assert_finite(
        &generate(spec_at(dir(89.5, 0.0), 0.021, 33, 17), &polar),
        "recent pole",
    );
}

#[test]
fn vegetation_follows_age() {
    let field = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: None,
    };
    for ma in [0.0, 25.0, 200.0, 350.0, 420.0, 500.0] {
        let spec = spec_at(dir(5.0, 5.0), ma, 17, 9);
        let era = vegetation_era(spec.snapshot) as u8;
        let grid = generate(spec, &field);
        for f in [&grid.inner, &grid.apron] {
            assert!(f.surface().iter().all(|s| s[1] == era), "{ma} Ma");
        }
        // Grasslands only in the last 20 Myr.
        if ma > 20.0 {
            let grass = [BiomeClass::Steppe as u8, BiomeClass::MonsoonSavanna as u8];
            assert!(grid.inner.surface().iter().all(|s| !grass.contains(&s[0])));
        }
    }
}

#[test]
fn mountains_have_more_detail_than_plains() {
    let rms_and_mean = |elevation: f64| {
        let field = FnField {
            f: move |_| elevation,
            spacing_m: 111_000.0,
            koppen: None,
        };
        let grid = generate(spec_at(dir(40.0, -100.0), 100.0, 65, 9), &field);
        let n = grid.inner.elevation_m().len() as f64;
        let d: Vec<f64> = grid
            .inner
            .elevation_m()
            .iter()
            .map(|&h| f64::from(h) - elevation)
            .collect();
        let mean = d.iter().sum::<f64>() / n;
        let rms = (d.iter().map(|x| x * x).sum::<f64>() / n).sqrt();
        (rms, mean)
    };
    let (plains, _) = rms_and_mean(150.0);
    let (mountains, mean) = rms_and_mean(2500.0);
    assert!(mountains > 3.0 * plains, "{mountains} vs {plains}");
    assert!(plains > 1.0, "plains get some detail: {plains}");
    // Ridged detail is centred, so it does not shift the coarse trend much.
    assert!(mean.abs() < 0.5 * mountains, "mean {mean} rms {mountains}");
}

#[test]
fn octaves_stop_at_the_source_spacing() {
    // Recent data at 1.85 km: the apron (4.7 km texels) adds no detail at all.
    let field = FnField {
        f: |_| 400.0,
        spacing_m: 1852.0,
        koppen: Some(26),
    };
    let g = RegionGenerator::new(spec_at(dir(45.0, 7.0), 0.0, 1025, 513), &field, None);
    assert_eq!(
        g.layers[0].octaves, 2,
        "1852 m down to 586 m: cells 1852 and 926 m"
    );
    assert_eq!(g.layers[1].octaves, 0);
    let apron = g.rows(FieldKind::Apron, 250..252);
    assert!(apron.elevation_m.iter().all(|&h| h == 400.0));
    let inner = g.rows(FieldKind::Inner, 500..501);
    assert!(inner.elevation_m.iter().any(|&h| h != 400.0));
}

/// The shoreline band (sand on today's coasts, mats on the Barren era's) is the sea's: a low
/// plain inland, however near sea level, is no shore (Kanto's lowlands read as sand bands along
/// the Tone, bug shot 2026-11-27 16:29:55). A 3 m plain east of a sea at 30.05° E: the flag sits
/// at the coast and nowhere 15 km or more inland.
#[test]
fn the_shore_flag_belongs_to_the_sea() {
    let centre = dir(0.0, 30.0);
    let field = FnField {
        f: |d: RenderDir| if latlon(d).1 > 30.05 { 3.0 } else { -50.0 },
        spacing_m: 1852.0,
        koppen: None,
    };
    let grid = generate(spec_at(centre, 0.0, 257, 129), &field);
    let coast_x = RegionFrame { center: centre }
        .dir_to_local(dir(0.0, 30.05))
        .expect("on the frame")
        .0;
    let f = &grid.inner;
    let (mut inland_low, mut coastal_shore) = (0, 0);
    for row in 0..f.res() {
        for col in 0..f.res() {
            let i = (row * f.res() + col) as usize;
            let (x, _) = f.local_of(row, col);
            let (h, shore) = (f.elevation_m()[i], f.surface()[i][3] & SURFACE_SHORE != 0);
            if x > coast_x + 15_000.0 {
                assert!(
                    !shore,
                    "a shore {:.1} km inland, {h} m",
                    (x - coast_x) / 1000.0
                );
                inland_low += usize::from(f64::from(h).abs() <= SHORE_BAND_M);
            } else if h > 0.0 && x > coast_x && x < coast_x + 2_000.0 {
                coastal_shore += usize::from(shore);
            }
        }
    }
    // The hazard: the inland plain lies within the band's heights.
    assert!(inland_low > 1000, "{inland_low} low inland texels");
    assert!(
        coastal_shore > 50,
        "{coastal_shore} shore texels at the coast"
    );
}

#[test]
fn coast_distance_grows_inland() {
    // Land east of the centre's meridian.
    let centre = dir(0.0, 30.0);
    let field = FnField {
        f: |d: RenderDir| if latlon(d).1 > 30.0 { 300.0 } else { -300.0 },
        spacing_m: 111_000.0,
        koppen: None,
    };
    let g = RegionGenerator::new(spec_at(centre, 100.0, 33, 129), &field, None);
    let frame = RegionFrame { center: centre };
    for km in [200.0, 500.0, 900.0] {
        let d = g.coast_km_at(frame.local_to_dir(km * 1000.0, 0.0));
        assert!((f64::from(d) - km).abs() < 40.0, "{km}: {d}");
    }
    assert_eq!(g.coast_km_at(frame.local_to_dir(-300_000.0, 0.0)), 0.0);
    assert_eq!(
        g.coast_km_at(frame.local_to_dir(1_500_000.0, 0.0)),
        COAST_UNKNOWN_KM
    );
}

#[test]
fn height_at_is_bilinear() {
    let field = Field::dry(
        3,
        200.0,
        vec![0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0],
        vec![[0; 4]; 9],
    );
    assert_eq!(field.height_at(-100.0, -100.0), Some(0.0));
    assert_eq!(field.height_at(100.0, 100.0), Some(80.0));
    assert_eq!(field.height_at(-50.0, 0.0), Some(35.0));
    assert_eq!(field.height_at(101.0, 0.0), None);
    assert_eq!(field.local_of(2, 1), (0.0, 100.0));
}

#[test]
fn snapshot_selection_drives_the_field() {
    // 50 ka is a deep bracket between the bridge frame and 4.47 Ma (ruling R5).
    let s = timeline();
    assert!(matches!(s.select_frames(0.05), FrameSelection::Deep(_)));
    assert!(matches!(s.select_frames(0.021), FrameSelection::Recent(_)));
    assert!(matches!(
        s.select_frames(0.028),
        FrameSelection::Bridge { .. }
    ));
}

#[test]
fn prep_in_steps_matches_new() {
    // One lattice shared by both fields (deep spacing) and two lattices (recent spacing).
    for spacing_m in [111_000.0, 1852.0] {
        let field = FnField {
            f: hilly,
            spacing_m,
            koppen: None,
        };
        let spec = spec_at(dir(-33.0, 151.0), 100.0, 33, 17);
        let whole = bits(&RegionGenerator::new(spec, &field, None).finish());
        for max_nodes in [1, 97, u32::MAX] {
            let mut prep = RegionPrep::new(spec, &field, None, None);
            let mut steps = 0u64;
            loop {
                let before = prep.units_done();
                let done = prep.step(max_nodes);
                steps += 1;
                // Every step stays within its budget (the final transform counts no units).
                assert!(prep.units_done() - before <= u64::from(max_nodes));
                if done {
                    break;
                }
            }
            assert!(prep.step(max_nodes), "stays done");
            if max_nodes == 1 {
                assert!(steps > u64::from(lattice::PLAN_UNITS), "{steps} steps");
            }
            assert_eq!(
                bits(&prep.finish().finish()),
                whole,
                "{spacing_m} m, steps of {max_nodes}"
            );
        }
        // finish() completes a part-built prep.
        let mut prep = RegionPrep::new(spec, &field, None, None);
        prep.step(500);
        assert_eq!(bits(&prep.finish().finish()), whole);
    }
}

#[test]
fn apron_reads_the_overview_not_tiles() {
    // Tiles say 100 m, the overview 300 m, the ICE-6G frames 50 m with no change since: the
    // inner field reads tiles, the apron only the overview (at 1852 m spacing the apron adds no
    // detail, so its texels are the overview exactly).
    let centre = dir(-25.0, 135.0);
    let mut tiles = flat_tiles(centre, 100.0, 4);
    let (era, present) = (ice_frame(50.0, 0.0), ice_frame(50.0, 0.0));
    let spec = spec_at(centre, 0.021, 33, 17);
    {
        let recent = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
        // Without an overview the apron falls back to the cube frames, never to tiles.
        let grid = generate(spec, &recent);
        assert!(grid.apron.elevation_m().iter().all(|&h| h == 50.0));
        assert!(
            grid.inner
                .elevation_m()
                .iter()
                .all(|&h| (h - 100.0).abs() < 10.0)
        );
    }
    tiles.set_overview(flat_overview(300.0, 4)).unwrap();
    let recent = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
    let grid = generate(spec, &recent);
    assert!(grid.apron.elevation_m().iter().all(|&h| h == 300.0));
    assert!(grid.inner.elevation_m().iter().all(|&h| h == 100.0));
}

#[test]
fn deep_tiles_needed_cover_every_inner_read() {
    // At 1 Ma plate 101 has turned 0.9 degrees, so its present-day reads sit about 100 km west
    // of the era square: centred at lon -88, the carried square crosses into the tile column
    // west of -90 that the era square does not touch.
    let crust = rift(0);
    let frames = rift_frames(|_| (500.0, true));
    let centre = dir(0.0, -88.0);
    let frame = RegionFrame { center: centre };
    let overview = || flat_overview(300.0, 0);
    let probe = TileSet::new();
    let field = rift_deep(&crust, &frames, &probe, 1.0);
    let needed = field.tiles_needed(&frame);
    let era_square = TileSet::needed_for(&frame);
    assert!(era_square.iter().all(|t| needed.contains(t)));
    assert!(
        needed.len() > era_square.len(),
        "{needed:?} vs {era_square:?}"
    );
    // Tiles at 100 m, the overview at 300 m: any inner read that misses a tile shows.
    let with = |tiles: &[(u8, u8)]| {
        let mut set = TileSet::new();
        for &(r, c) in tiles {
            set.insert(
                r,
                c,
                timefly_core::region::tiles::fixtures::tile_from(r, c, |_, _| (100.0, 1)),
            )
            .unwrap();
        }
        set.set_overview(overview()).unwrap();
        set
    };
    let exact = with(&needed);
    assert!(exact.missing(&needed).is_empty(), "fallback stays false");
    let mut everything: Vec<(u8, u8)> = Vec::new();
    for r in 15..21 {
        for c in 12..24 {
            everything.push((r, c));
        }
    }
    let all = with(&everything);
    let era_only = with(&era_square);
    assert!(
        !era_only.missing(&needed).is_empty(),
        "the era square alone reports fallback"
    );
    let spec = spec_at(centre, 1.0, 33, 17);
    let grid = |tiles: &TileSet| {
        let field = rift_deep(&crust, &frames, tiles, 1.0);
        assert!(
            field.tiles_needed(&frame) == needed,
            "independent of the loaded tiles"
        );
        bits(&RegionGenerator::new(spec, &field, None).finish())
    };
    let (g_exact, g_all, g_era) = (grid(&exact), grid(&all), grid(&era_only));
    assert_eq!(
        g_exact, g_all,
        "exactly the needed tiles read like every tile"
    );
    assert_ne!(
        g_era.0, g_all.0,
        "the era square alone misses carried reads"
    );
    assert_eq!(g_era.2, g_all.2, "the apron reads only the overview");
}

#[test]
fn tiles_needed_covers_every_river_read() {
    use crate::generate::river_tile_margin_m;
    use std::sync::Mutex;
    use timefly_core::hydrology::params::{INCISION_WINDOW_M, RIVER_MIN_DISCHARGE_M3S, SUBPOINT_M};
    use timefly_core::hydrology::{CubeLattice, Down};
    // The 1 Ma deep field of `deep_tiles_needed_cover_every_inner_read`: plate 101's present-day
    // reads sit 0.9 degrees west of the era frame. Centred at lon -87.3, the carried inner
    // square plus 5 km stays east of the tile edge at -90, but the reads of a river's upstream
    // window west of the square cross it.
    let crust = rift(0);
    let frames = rift_frames(|_| (500.0, true));
    let centre = dir(0.0, -87.3);
    let frame = RegionFrame { center: centre };
    let lattice = CubeLattice { n: 900 };
    let margin = river_tile_margin_m(&lattice);
    let probe = TileSet::new();
    let needed = rift_deep(&crust, &frames, &probe, 1.0).tiles_needed_with_margin(&frame, margin);
    // A 150,000-250,000 m³/s river flowing east through the region from 420 km west of its
    // centre.
    let mut nodes: Vec<u32> = Vec::new();
    for k in 0..=840 {
        let x = -420_000.0 + 1000.0 * f64::from(k);
        let v = lattice.nearest(frame.local_to_dir(x, 10_000.0));
        if nodes.last() != Some(&v) {
            nodes.push(v);
        }
    }
    let mouth = nodes.pop().expect("nodes");
    let len = nodes.len();
    let hydro = river_hydro(
        lattice,
        &[RiverChain {
            q: (0..len).map(|k| 150_000.0 + 200.0 * k as f32).collect(),
            bed: (0..len).map(|k| 400.0 - 4.0 * k as f32).collect(),
            nodes,
            end: Down::Ocean(mouth),
        }],
        vec![],
    );
    // Tiles at 100 m, the overview at 300 m: a read that misses a tile shows.
    let with = |tiles: &[(u8, u8)]| {
        let mut set = TileSet::new();
        for &(r, c) in tiles {
            set.insert(
                r,
                c,
                timefly_core::region::tiles::fixtures::tile_from(r, c, |_, _| (100.0, 1)),
            )
            .unwrap();
        }
        set.set_overview(flat_overview(300.0, 0)).unwrap();
        set
    };
    let exact = with(&needed);
    let field = rift_deep(&crust, &frames, &exact, 1.0);
    let reads: Mutex<Vec<RenderDir>> = Mutex::new(Vec::new());
    let floor_at = |d: RenderDir| {
        reads.lock().unwrap().push(d);
        field.sample(d).elevation_m
    };
    let key_at = |d: RenderDir| (d.0, 1);
    let mut builder = super::rivers::RiverBuilder::new(
        &hydro,
        &frame,
        REGION_SIZE_M / 2.0,
        SUBPOINT_M,
        RIVER_MIN_DISCHARGE_M3S as f32,
    );
    while !builder.step(&floor_at, &key_at, 10_000) {}
    let rivers = builder.finish();
    assert!(!rivers.subpoints().is_empty());
    let reads = reads.into_inner().unwrap();
    assert!(reads.len() > 10_000, "{} reads", reads.len());
    // Exactly the needed tiles read like every tile (the M2 pattern).
    let mut everything: Vec<(u8, u8)> = Vec::new();
    for r in 15..21 {
        for c in 12..24 {
            everything.push((r, c));
        }
    }
    let all_tiles = with(&everything);
    let all = rift_deep(&crust, &frames, &all_tiles, 1.0);
    let misses = |field: &SnapshotField| {
        reads
            .iter()
            .filter(|&&d| field.sample(d).elevation_m != all.sample(d).elevation_m)
            .count()
    };
    assert_eq!(misses(&field), 0, "every river read lies in a needed tile");
    // The hazards: the inner field's own tiles miss reads, and the reads reach past Task 3's
    // margin (1.9 spacings plus the incision window).
    let inner_tiles = rift_deep(&crust, &frames, &probe, 1.0).tiles_needed(&frame);
    let inner = with(&inner_tiles);
    assert!(misses(&rift_deep(&crust, &frames, &inner, 1.0)) > 0);
    let basis = frame.basis();
    let beyond = reads
        .iter()
        .map(|&d| {
            let (x, z) = basis.dir_to_local(d).unwrap();
            x.abs().max(z.abs()) - REGION_SIZE_M / 2.0
        })
        .fold(f64::MIN, f64::max);
    let old = 1.9 * lattice.mean_spacing_m() + INCISION_WINDOW_M;
    assert!(
        beyond > old && beyond < margin,
        "{beyond} vs {old}, {margin}"
    );
}

/// Steps a prep through with `max_nodes` per step; returns (slowest step before the last,
/// the last step (the coast-distance transform), number of steps), in seconds.
fn prep_profile<F: CoarseField>(spec: RegionSpec, field: &F, max_nodes: u32) -> (f64, f64, u64) {
    let mut prep = RegionPrep::new(spec, field, None, None);
    let (mut worst, mut steps) = (0.0f64, 0u64);
    loop {
        let t = std::time::Instant::now();
        let done = prep.step(max_nodes);
        let dt = t.elapsed().as_secs_f64();
        steps += 1;
        if done {
            return (worst, dt, steps);
        }
        worst = worst.max(dt);
    }
}

/// Profiles step sizes, each on a field fresh from `make` (so field-side caches start cold).
fn print_profile<F: CoarseField>(label: &str, spec: RegionSpec, make: impl Fn() -> F) {
    let field = make();
    let t = std::time::Instant::now();
    let _ = RegionPrep::new(spec, &field, None, None);
    println!(
        "  {label}: RegionPrep::new {:.3} ms",
        t.elapsed().as_secs_f64() * 1e3
    );
    for max_nodes in [256, 1024, 4096] {
        let field = make();
        let (worst, last, steps) = prep_profile(spec, &field, max_nodes);
        println!(
            "  {label}: step({max_nodes}): {steps} steps, slowest {:.2} ms, final transform {:.2} ms",
            worst * 1e3,
            last * 1e3
        );
    }
}

/// Single-threaded generation of a full deep region on a 150-plate synthetic bake. Run with
/// `cargo test --release -p timefly_worldgen generation_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timing; run in release"]
fn generation_timing() {
    let crust = rift(148);
    let frames = rift_frames(|d| (hilly(d) as f32, true));
    let tiles = TileSet::new();
    let field = rift_deep(&crust, &frames, &tiles, 100.0);
    let spec = RegionSpec::new(dir(10.0, 60.0), YearsBp::from_myr(100.0), 1);
    let t0 = std::time::Instant::now();
    let g = RegionGenerator::new(spec, &field, None);
    let t_new = t0.elapsed();
    let grid = g.finish();
    let t_all = t0.elapsed();
    assert_finite(&grid, "timing");
    println!(
        "deep region {}^2 + {}^2: new {:.3} s, total {:.3} s (single thread)",
        grid.inner.res(),
        grid.apron.res(),
        t_new.as_secs_f64(),
        t_all.as_secs_f64()
    );
    print_profile("deep", spec, || rift_deep(&crust, &frames, &tiles, 100.0));
    // Deep, ETOPO-dominant (1 Ma: 78% modern terrain, 1,852 m spacing), mid-latitude and at a
    // cube corner, on the 150-plate model.
    for (label, centre) in [
        ("deep 1 Ma mid-latitude", dir(46.0, 8.0)),
        ("deep 1 Ma cube corner", RenderDir(DVec3::ONE.normalize())),
    ] {
        let mut tiles = flat_tiles(centre, 700.0, 26);
        tiles
            .set_overview(timefly_core::region::tiles::fixtures::overview_from(
                12,
                |_, _| (700.0, 26),
            ))
            .unwrap();
        let field = rift_deep(&crust, &frames, &tiles, 1.0);
        assert_eq!(field.source_spacing_m(), 1852.0);
        let spec = RegionSpec::new(centre, YearsBp::from_myr(1.0), 1);
        let t0 = std::time::Instant::now();
        let g = RegionGenerator::new(spec, &field, None);
        let t_new = t0.elapsed();
        let grid = g.finish();
        println!(
            "{label}: new {:.3} s, total {:.3} s (single thread)",
            t_new.as_secs_f64(),
            t0.elapsed().as_secs_f64()
        );
        assert_finite(&grid, label);
        print_profile(label, spec, || rift_deep(&crust, &frames, &tiles, 1.0));
    }
    // Recent regions with tiles: mid-latitude, and at a cube corner, where lattice nodes are
    // densest (the worst case for `new`).
    let (era, present) = (ice_frame(1500.0, 0.5), ice_frame(1200.0, 0.0));
    for (label, centre) in [
        ("mid-latitude", dir(46.0, 8.0)),
        ("cube corner", RenderDir(DVec3::ONE.normalize())),
    ] {
        let mut tiles = flat_tiles(centre, 1200.0, 26);
        // The bake's 5' overview (2161 x 4321).
        tiles
            .set_overview(timefly_core::region::tiles::fixtures::overview_from(
                12,
                |_, _| (1200.0, 26),
            ))
            .unwrap();
        let recent = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
        let t0 = std::time::Instant::now();
        let g = RegionGenerator::new(RegionSpec::new(centre, YearsBp(21_000.0), 1), &recent, None);
        let t_new = t0.elapsed();
        let nodes: usize = g
            .lattices
            .iter()
            .flat_map(|l| l.blocks.iter().flatten())
            .map(|b| b.nodes.len())
            .sum();
        let grid = g.finish();
        println!(
            "recent region ({label}, {} tiles, {nodes} nodes): new {:.3} s, total {:.3} s \
             (single thread)",
            tiles.len(),
            t_new.as_secs_f64(),
            t0.elapsed().as_secs_f64()
        );
        assert_finite(&grid, "timing recent");
        print_profile(label, RegionSpec::new(centre, YearsBp(21_000.0), 1), || {
            recent
        });
    }
}

#[test]
fn the_snowline_raise_round_trips_through_the_surface_byte() {
    for raise in [0.0, 3.0, 500.0, 777.7, 1000.0] {
        let byte = encode_snowline_raise(raise);
        assert_eq!(byte & SURFACE_SHORE, 0);
        let back = decode_snowline_raise(byte | SURFACE_SHORE);
        assert!(
            (back - raise).abs() <= MAX_SNOWLINE_RAISE_M / 254.0 + 1e-9,
            "{raise} -> {back}"
        );
    }
    assert_eq!(encode_snowline_raise(-5.0), 0);
    assert_eq!(encode_snowline_raise(5000.0), SURFACE_RAISE_STEPS);
    assert_eq!(encode_snowline_raise(f64::NAN), 0);
}

/// Two regions' surface codes at one point agree except where they read the coast distance
/// from their own aprons (rulings R9, R27): the biome byte, and the snowline's dryness raise,
/// with the snow (ice byte) it moves. Where the raise agrees, the ice must agree too.
fn assert_same_surface_but_dryness(a: [u8; 4], b: [u8; 4]) {
    assert_eq!(a[1], b[1], "era");
    assert_eq!(a[3] & SURFACE_SHORE, b[3] & SURFACE_SHORE, "shore");
    if a[3] & SURFACE_RAISE_STEPS == b[3] & SURFACE_RAISE_STEPS {
        assert_eq!(a[2], b[2], "ice with the same raise");
    }
}

/// Lattice nodes live in allocations of one size whatever the region, so the allocator reuses a
/// freed lattice's memory for the next region's: macOS keeps freed blocks resident and hands them
/// back only for a request of the same size, so lattices of varying sizes each added their own
/// 17-31 MiB to the footprint (M3 hop memory, `docs/testing/m3/performance.md`).
#[test]
fn lattice_nodes_live_in_allocations_of_one_size() {
    let chunk = lattice::NODE_CHUNK * std::mem::size_of::<lattice::PackedNode>();
    assert_eq!(chunk, 512 << 10);
    // Coarser and finer sources: lattices of different sizes.
    for spacing_m in [111_000.0, 9_000.0] {
        let field = FnField {
            f: |d: RenderDir| 800.0 * (d.0.x * 40.0).sin() + 200.0,
            spacing_m,
            koppen: None,
        };
        let g = RegionGenerator::new(spec_at(dir(10.0, 30.0), 0.0, 33, 17), &field, None);
        let sizes = g.node_allocation_bytes();
        assert!(!sizes.is_empty());
        assert!(
            sizes
                .iter()
                .all(|&s| s == chunk || (cfg!(target_arch = "wasm32") && (1..chunk).contains(&s))),
            "{spacing_m} m: node allocations {sizes:?}, want all {chunk}"
        );
    }
    // A store over several chunks reads back every node in order.
    let mut store = lattice::NodeStore::default();
    let n = 2 * lattice::NODE_CHUNK + 5;
    for i in 0..n {
        store.push(lattice::PackedNode::test_node(i as f32), n);
    }
    assert_eq!(store.len(), n);
    assert_eq!(
        store.allocation_bytes().collect::<Vec<_>>(),
        vec![
            chunk,
            chunk,
            if cfg!(target_arch = "wasm32") {
                5 * std::mem::size_of::<lattice::PackedNode>()
            } else {
                chunk
            }
        ]
    );
    for i in [0, 1, lattice::NODE_CHUNK - 1, lattice::NODE_CHUNK, n - 1] {
        assert_eq!(store.get(i).map(|p| p.elevation_m), Some(i as f32));
        assert_eq!(store[i].elevation_m, i as f32);
    }
    assert!(store.get(n).is_none());
}

// ---- Rivers and lakes (Task 6): carved terrain, water fields and boulders. ----

mod water {
    use super::*;
    use crate::generate::lakefit::LakeFit;
    use crate::generate::rivers::{RegionRivers, chord_point};
    use crate::generate::water::decode_river;
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::params::{NO_WATER_DROP_M, RIVER_MIN_DISCHARGE_M3S, SUBPOINT_M};
    use timefly_core::hydrology::{
        CubeLattice, Down, EraHydrology, HydroGraph, HydroPrep, NodeSample, NodeSource,
    };
    use timefly_core::region::frame::EARTH_RADIUS_M;
    use timefly_core::terrain::blended_water;
    use timefly_core::testkit::shipped_table;

    /// FNV-1a (64-bit) over the M3 fields' bytes: each field's heights (f32, little-endian)
    /// then its surface bytes, inner field first.
    fn m3_hash(grid: &RegionGrid) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |b: u8| {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        };
        for f in [&grid.inner, &grid.apron] {
            for x in f.elevation_m() {
                x.to_le_bytes().into_iter().for_each(&mut eat);
            }
            for (s, &x) in f.surface().iter().zip(f.elevation_m()) {
                // The shore bit as M3 set it (the height alone), so these goldens still pin
                // every other byte; the test checks the bit itself against the sea.
                let m3_shore = if m3_shore_band(x) { SURFACE_SHORE } else { 0 };
                [s[0], s[1], s[2], (s[3] & !SURFACE_SHORE) | m3_shore]
                    .into_iter()
                    .for_each(&mut eat);
            }
        }
        h
    }

    /// M3's shore rule: the height within [`SHORE_BAND_M`] of sea level.
    fn m3_shore_band(h: f32) -> bool {
        let h = f64::from(h);
        h > -SHORE_BAND_M && h <= SHORE_BAND_M
    }

    /// [`m3_hash`] of each fixture of `overlap_agreement` and `prep_in_steps_matches_new`, from
    /// the generator at 273e20b (before any rivers code; 65259b5 gave the same values), the
    /// shore bit hashed as M3 set it. The four that read the zonal rule's classes were re-pinned
    /// when `class_warp` bent the class lines (2026-12-04); with the warp off they still match
    /// the M3 values.
    const M3_GOLDEN: [(&str, u64); 8] = [
        ("prep deep", 0xd723_ce7e_f649_db6e),
        ("prep recent", 0x097d_92e7_ab5c_fbc9),
        ("overlap recent a", 0xeef6_b23a_3b2e_c482),
        ("overlap recent b", 0xeef6_b23a_3b2e_c482),
        ("overlap deep a", 0x2b78_9ca0_8ec2_2bb9),
        ("overlap deep b", 0xb0e1_2e10_55b3_940f),
        ("overlap 1 Ma", 0x484c_04de_cc0b_1670),
        ("1 Ma 129/65", 0x3622_e244_e4c5_8987),
    ];

    /// A region without a pass, and per texel (inner, then apron) whether a coastline corner is
    /// below sea level.
    fn m3_region<F: CoarseField>(spec: RegionSpec, field: &F) -> (RegionGrid, Vec<bool>) {
        let g = RegionGenerator::new(spec, field, None);
        let frame = spec.frame();
        let mut below = Vec::new();
        for kind in [FieldKind::Inner, FieldKind::Apron] {
            let res = g.rows_in(kind);
            let size = if kind == FieldKind::Inner {
                REGION_SIZE_M
            } else {
                APRON_SIZE_M
            };
            for row in 0..res {
                for col in 0..res {
                    let (x, z) = local_of(res, size, row, col);
                    let (_, c) = g.coarse_and_corners(kind, frame.local_to_dir(x, z));
                    below.push(c.iter().any(|&v| v < 0.0));
                }
            }
        }
        (g.finish(), below)
    }

    /// The fixtures of `overlap_agreement` and `prep_in_steps_matches_new`.
    fn m3_golden_regions() -> Vec<(&'static str, RegionGrid, Vec<bool>)> {
        let mut out = Vec::new();
        for (label, spacing_m) in [("prep deep", 111_000.0), ("prep recent", 1852.0)] {
            let field = FnField {
                f: hilly,
                spacing_m,
                koppen: None,
            };
            let (g, b) = m3_region(spec_at(dir(-33.0, 151.0), 100.0, 33, 17), &field);
            out.push((label, g, b));
        }
        let a = dir(30.0, 10.0);
        let b = RegionFrame { center: a }.local_to_dir(100_000.0, 0.0);
        let mut tiles = flat_tiles_around(&[a, b], 350.0, 26);
        tiles.set_overview(flat_overview(340.0, 26)).unwrap();
        let (era, present) = (ice_frame(380.0, 0.2), ice_frame(350.0, 0.0));
        let recent = RecentField::new(&tiles, [&era, &era], 0.0, &present, false).unwrap();
        for (label, c) in [("overlap recent a", a), ("overlap recent b", b)] {
            let (g, bl) = m3_region(spec_at(c, 0.021, 33, 17), &recent);
            out.push((label, g, bl));
        }
        let field = FnField {
            f: hilly,
            spacing_m: 111_000.0,
            koppen: None,
        };
        for (label, c) in [("overlap deep a", a), ("overlap deep b", b)] {
            let (g, bl) = m3_region(spec_at(c, 100.0, 33, 17), &field);
            out.push((label, g, bl));
        }
        let crust = rift(0);
        let frames = rift_frames(|d| (hilly(d) as f32, true));
        let mut tiles = TileSet::new();
        for r in 15..21 {
            for c in 12..24 {
                tiles
                    .insert(
                        r,
                        c,
                        timefly_core::region::tiles::fixtures::tile_from(r, c, |lat, lon| {
                            (
                                (200.0 + 150.0 * (lat * 3.0).sin() * (lon * 2.0).cos()) as f32,
                                3,
                            )
                        }),
                    )
                    .unwrap();
            }
        }
        tiles.set_overview(flat_overview(250.0, 3)).unwrap();
        let field = rift_deep(&crust, &frames, &tiles, 1.0);
        let c = dir(0.0, -88.0);
        let (g, bl) = m3_region(spec_at(c, 1.0, 33, 17), &field);
        out.push(("overlap 1 Ma", g, bl));
        let (g, bl) = m3_region(spec_at(c, 1.0, 129, 65), &field);
        out.push(("1 Ma 129/65", g, bl));
        out
    }

    #[test]
    fn without_a_pass_the_terrain_is_m3s() {
        let (mut sea, mut dry, mut shores) = (0, 0, 0);
        for ((label, grid, below), (golden_label, golden)) in
            m3_golden_regions().into_iter().zip(M3_GOLDEN)
        {
            assert_eq!(label, golden_label);
            assert_eq!(
                m3_hash(&grid),
                golden,
                "{label}: the heights or surface moved"
            );
            assert!(grid.boulders.is_empty());
            let texels = grid
                .inner
                .elevation_m()
                .iter()
                .chain(grid.apron.elevation_m());
            let levels = grid
                .inner
                .water_level_m()
                .iter()
                .chain(grid.apron.water_level_m());
            let rivers = grid.inner.river().iter().chain(grid.apron.river());
            let surfaces = grid.inner.surface().iter().chain(grid.apron.surface());
            for ((((&h, &level), river), below), surface) in
                texels.zip(levels).zip(rivers).zip(below).zip(surfaces)
            {
                assert_eq!(*river, RIVER_NONE, "{label}");
                // Without a pass the sea stands wherever a coastline corner is below sea
                // level: the shore is M3's band there, and nowhere else.
                assert_eq!(
                    surface[3] & SURFACE_SHORE != 0,
                    m3_shore_band(h) && below,
                    "{label}: the shore at {h} m"
                );
                shores += usize::from(m3_shore_band(h) && !below);
                if below {
                    assert_eq!(level.to_bits(), 0f32.to_bits(), "{label}: sea level");
                    sea += 1;
                } else {
                    assert_eq!(level, h - NO_WATER_DROP_M as f32, "{label}: dry");
                    dry += 1;
                }
            }
        }
        assert!(sea > 1000 && dry > 1000, "both cases: {sea} sea, {dry} dry");
        // The hazard: texels M3 flagged as shore with no sea at their corners.
        assert!(shores > 0, "{shores} inland band texels");
    }

    // ---- Synthetic eras. ----

    /// A pass's elevation from a function of the direction.
    struct PassTerrain<G: Fn(RenderDir) -> f64 + Sync>(G);

    impl<G: Fn(RenderDir) -> f64 + Sync> NodeSource for PassTerrain<G> {
        fn node(&self, dir: RenderDir) -> NodeSample {
            NodeSample {
                elevation_m: (self.0)(dir) as f32,
                ice: 0.0,
            }
        }

        fn data_lakes(&self) -> bool {
            false
        }
    }

    /// The continental pass at present-day climate over `f` on a lattice of size `n`.
    fn pass_over(n: u32, f: impl Fn(RenderDir) -> f64 + Sync) -> EraHydrology {
        let table = shipped_table();
        let climate = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        let mut prep = HydroPrep::with_lake_levels(CubeLattice { n }, YearsBp(0.0), &[]);
        let source = PassTerrain(f);
        while !prep.step(&source, &climate, &table, 1 << 20) {}
        prep.finish()
    }

    #[test]
    fn deep_biomes_read_the_same_continental_coast_in_overlapping_regions() {
        let a = dir(0.0, 0.0);
        let frame = RegionFrame { center: a };
        let terrain = |d: RenderDir| d.0.x * 4000.0;
        let hydro = pass_over(40, terrain);
        let field = FnField {
            f: terrain,
            spacing_m: 111_000.0,
            koppen: None,
        };
        let b = frame.local_to_dir(100_000.0, 0.0);
        let left = RegionGenerator::new(spec_at(a, 100.0, 33, 17), &field, Some(&hydro));
        let right = RegionGenerator::new(spec_at(b, 100.0, 33, 17), &field, Some(&hydro));
        let mut span = Vec::new();
        for k in 0..20 {
            let p = frame.local_to_dir(5_000.0 * f64::from(k), 0.0);
            let coast = left.coast_km_at(p);
            assert_eq!(coast, right.coast_km_at(p));
            span.push(coast);
        }
        assert!(
            span.last().unwrap() - span.first().unwrap() > 5.0,
            "{span:?}"
        );
    }

    /// A wet continent around `centre` (Task 5's fixture, on any axis): a 1,800 m cone 0.45 rad
    /// in radius with ridges, ocean beyond.
    fn continent(centre: DVec3, d: RenderDir) -> f64 {
        let p = d.0.normalize();
        let r = p.dot(centre).clamp(-1.0, 1.0).acos();
        let (north, east) = RegionFrame {
            center: RenderDir(centre),
        }
        .north_east();
        let theta = p.dot(north).atan2(p.dot(east));
        1800.0 * (1.0 - r / 0.45)
            + 250.0 * (7.0 * theta).sin() * (r * 30.0).cos()
            + 120.0 * (p.dot(north) * 40.0).sin()
    }

    /// The river node direction with the most rivers of at least `min_q` within 150 km.
    fn densest_rivers(hydro: &EraHydrology, min_q: f32) -> RenderDir {
        let mut near = Vec::new();
        let nodes = hydro.rivers.nodes();
        let best = nodes
            .iter()
            .step_by(7)
            .filter(|n| n.discharge_m3s >= min_q)
            .map(|n| {
                hydro.rivers.near(
                    &hydro.lattice,
                    hydro.lattice.dir(n.node),
                    150_000.0,
                    &mut near,
                );
                let count = near
                    .iter()
                    .filter(|&&i| nodes[i as usize].discharge_m3s >= min_q)
                    .count();
                (count, n.node)
            })
            .max()
            .expect("rivers");
        hydro.lattice.dir(best.1)
    }

    fn texel_bits(t: &Texel) -> (u32, u32, [u16; 4]) {
        (t.h.to_bits(), t.water_level_m.to_bits(), t.river)
    }

    /// Asserts two regions give the same texels at `probes`; returns how many show a river
    /// and how many were carved (differ from the same region without a pass).
    fn assert_texels_agree<F: CoarseField>(
        ga: &RegionGenerator<F>,
        gb: &RegionGenerator<F>,
        bare: &RegionGenerator<F>,
        probes: &[(FieldKind, RenderDir)],
    ) -> (usize, usize) {
        let (mut rivers, mut carved) = (0, 0);
        for (i, &(kind, p)) in probes.iter().enumerate() {
            let (a, b) = (ga.sample_texel_in(kind, p), gb.sample_texel_in(kind, p));
            assert_eq!(texel_bits(&a), texel_bits(&b), "{kind:?} probe {i}");
            assert_same_surface_but_dryness(a.surface, b.surface);
            rivers += usize::from(a.river != RIVER_NONE);
            carved += usize::from(bare.sample_texel_in(kind, p).h != a.h);
        }
        (rivers, carved)
    }

    /// Probes in both regions' squares (of `kind`): every refined sub-point of `ga`'s rivers
    /// that lies in both, nudged off the centreline, then a grid; `count` in all.
    fn overlap_probes<F: CoarseField>(
        ga: &RegionGenerator<F>,
        gb: &RegionGenerator<F>,
        kind: FieldKind,
        count: usize,
    ) -> Vec<(FieldKind, RenderDir)> {
        let half = if kind == FieldKind::Inner {
            REGION_SIZE_M / 2.0
        } else {
            APRON_SIZE_M / 2.0
        } * 0.98;
        let (fa, fb) = (ga.spec().frame(), gb.spec().frame());
        let inside = |d: RenderDir| {
            [fa, fb].iter().all(|f| {
                f.dir_to_local(d)
                    .is_some_and(|(x, z)| x.abs() < half && z.abs() < half)
            })
        };
        let mut out: Vec<(FieldKind, RenderDir)> = Vec::new();
        let rivers = ga.rivers(kind).expect("a pass");
        let subs: Vec<DVec3> = rivers
            .subpoints()
            .iter()
            .map(|s| s.dir)
            .filter(|&d| inside(RenderDir(d)))
            .collect();
        let step = (subs.len() / (count / 2)).max(1);
        for (k, d) in subs.iter().step_by(step).enumerate() {
            let (north, east) = RegionFrame {
                center: RenderDir(*d),
            }
            .north_east();
            let off = (k % 7) as f64 * 3.0 / EARTH_RADIUS_M;
            out.push((kind, RenderDir((*d + (east + north) * off).normalize())));
        }
        let mut k = 0u32;
        while out.len() < count && k < 100_000 {
            // A Weyl sequence over A's square.
            let (u, v) = (
                (f64::from(k) * 0.618_033_988_75).fract(),
                (f64::from(k) * 0.754_877_666_25).fract(),
            );
            let d = fa.local_to_dir((2.0 * u - 1.0) * half, (2.0 * v - 1.0) * half);
            if inside(d) {
                out.push((kind, d));
            }
            k += 1;
        }
        out
    }

    /// Two regions `dist_m` apart either side of `mid`, at the standard resolutions, with the
    /// pass: 200 inner and 200 apron probes agree by bits, rivers included.
    fn assert_regions_agree<F: CoarseField>(
        hydro: &EraHydrology,
        field: &F,
        a: RenderDir,
        b: RenderDir,
    ) -> (usize, usize, usize) {
        let spec = |c| spec_at(c, 0.0, 1025, 513);
        let ga = RegionGenerator::new(spec(a), field, Some(hydro));
        let gb = RegionGenerator::new(spec(b), field, Some(hydro));
        let bare = RegionGenerator::new(spec(a), field, None);
        let mut probes = overlap_probes(&ga, &gb, FieldKind::Inner, 200);
        let inner_probes = probes.len();
        probes.extend(overlap_probes(&ga, &gb, FieldKind::Apron, 200));
        assert_eq!(probes.len(), 400);
        let (inner_rivers, inner_carved) =
            assert_texels_agree(&ga, &gb, &bare, &probes[..inner_probes]);
        let (apron_rivers, _) = assert_texels_agree(&ga, &gb, &bare, &probes[inner_probes..]);
        // The two regions refine different sets: the agreement is not a shared cache.
        assert_ne!(
            ga.rivers(FieldKind::Inner).unwrap().subpoints().len(),
            gb.rivers(FieldKind::Inner).unwrap().subpoints().len()
        );
        (inner_rivers, inner_carved, apron_rivers)
    }

    #[test]
    fn rivers_agree_bit_for_bit_where_regions_overlap() {
        let c0 = DVec3::X;
        let hydro = pass_over(419, move |d| continent(c0, d));
        let field = FnField {
            f: move |d: RenderDir| continent(c0, d),
            spacing_m: 1852.0,
            koppen: None,
        };
        let a = densest_rivers(&hydro, RIVER_MIN_DISCHARGE_M3S as f32);
        let b = RegionFrame { center: a }.local_to_dir(100_000.0, 0.0);
        let (inner_rivers, carved, apron_rivers) = assert_regions_agree(&hydro, &field, a, b);
        // The hazard: rivers in the overlap, inner and apron, and the terrain carved by them.
        assert!(inner_rivers > 60, "{inner_rivers} inner river probes");
        assert!(carved > 60, "{carved} carved probes");
        assert!(apron_rivers > 20, "{apron_rivers} apron river probes");
    }

    /// Water-fit Task 2: the fine ground of two regions 100 km apart, each computed alone (no
    /// shared cache), agrees bit for bit wherever both reach, over blocks either side of both
    /// squares and the face seam nearest them. Each is the terrain a bare region draws there.
    #[test]
    fn fine_ground_agrees_bit_for_bit_where_regions_overlap() {
        use super::fine::{FINE_BLOCK, FineGrid, FineGround, FineNode};
        let c0 = DVec3::new(1.0, 1.0, 0.0).normalize();
        let hydro = pass_over(120, move |d| continent(c0, d));
        let field = FnField {
            f: move |d: RenderDir| continent(c0, d),
            spacing_m: 1852.0,
            koppen: None,
        };
        // A is 60 km south of the +X/+Y face seam, which runs east and west through `c0`.
        let a = RegionFrame {
            center: RenderDir(c0),
        }
        .local_to_dir(0.0, -60_000.0);
        let frame = RegionFrame { center: a };
        let b = frame.local_to_dir(100_000.0, 0.0);
        let spec = |c| spec_at(c, 0.0, 129, 65);
        let ga = RegionGenerator::new(spec(a), &field, Some(&hydro));
        let gb = RegionGenerator::new(spec(b), &field, Some(&hydro));
        let bare = RegionGenerator::new(spec(a), &field, None);
        let grid = FineGrid::new();
        let reach = FineGround::reach_m(&hydro.lattice);
        let edge = REGION_SIZE_M / 2.0 + reach;
        // Lines north across the seam: from A's centre, between the centres, and just inside
        // and past each region's eastern reach.
        let mut nodes: Vec<FineNode> = Vec::new();
        for x in [
            0.0,
            50_000.0,
            edge - 2_000.0,
            edge + 2_000.0,
            100_000.0 + edge + 2_000.0,
        ] {
            for k in 0..600 {
                let v = grid.nearest(frame.local_to_dir(x, -10_000.0 + 250.0 * f64::from(k)));
                if nodes.last() != Some(&v) {
                    nodes.push(v);
                }
            }
        }
        let (sa, sb) = (ga.sampler(), gb.sampler());
        let (mut fa, mut fb) = (
            ga.fine_ground(false).unwrap(),
            gb.fine_ground(false).unwrap(),
        );
        let (mut both, mut only_b, mut faces) = (0, 0, Vec::new());
        for &v in &nodes {
            let (ha, hb) = (fa.height(&sa, v), fb.height(&sb, v));
            match (ha, hb) {
                (Some(ha), Some(hb)) => {
                    assert_eq!(ha.to_bits(), hb.to_bits(), "{v:?}");
                    let texel = bare.sample_texel_in(FieldKind::Inner, grid.dir(v));
                    assert_eq!(ha.to_bits(), texel.h.to_bits(), "{v:?} against the texel");
                    both += 1;
                }
                (None, Some(_)) => only_b += 1,
                (None, None) => {}
                (Some(_), None) => panic!("{v:?} is in A's reach but not B's"),
            }
            if !faces.contains(&v.face) {
                faces.push(v.face);
            }
        }
        assert!(
            both > 6 * FINE_BLOCK as usize,
            "{both} nodes in both reaches"
        );
        assert!(
            only_b > FINE_BLOCK as usize,
            "{only_b} nodes past A's reach"
        );
        assert!(faces.len() > 1, "the probes stay on {faces:?}");
        assert!(
            fa.blocks_computed() >= 10,
            "{} blocks",
            fa.blocks_computed()
        );
        // The ground is no constant: the probes read real relief.
        let hs: Vec<f32> = nodes.iter().filter_map(|&v| fa.height(&sa, v)).collect();
        let span = hs.iter().copied().fold(f32::MIN, f32::max)
            - hs.iter().copied().fold(f32::MAX, f32::min);
        assert!(span > 50.0, "{span} m of relief");
    }

    /// The era's cache gives a second region exactly the bits it would compute alone, without
    /// computing the blocks the first region shared; a block past the first region's reach is
    /// never shared.
    #[test]
    fn the_era_cache_serves_a_second_region_its_own_bits() {
        use super::fine::{FINE_BLOCK, FineGrid, FineGround};
        let c0 = DVec3::X;
        let hydro = pass_over(120, move |d| continent(c0, d));
        let field = FnField {
            f: move |d: RenderDir| continent(c0, d),
            spacing_m: 1852.0,
            koppen: None,
        };
        let a = dir(10.0, 5.0);
        let frame = RegionFrame { center: a };
        let b = frame.local_to_dir(0.0, 120_000.0);
        let spec = |c| spec_at(c, 0.0, 129, 65);
        let ga = RegionGenerator::new(spec(a), &field, Some(&hydro));
        let gb = RegionGenerator::new(spec(b), &field, Some(&hydro));
        let grid = FineGrid::new();
        let edge = REGION_SIZE_M / 2.0 + FineGround::reach_m(&hydro.lattice);
        let start = grid.nearest(frame.local_to_dir(-40_000.0, 60_000.0));
        let mut nodes: Vec<_> = (0..4 * FINE_BLOCK as i64)
            .flat_map(|k| [grid.step(start, k, 0), grid.step(start, 0, k)])
            .collect();
        // Straddling A's northern reach, inside B's: computed by A, but not shared.
        let rim = grid.nearest(frame.local_to_dir(0.0, edge));
        nodes.extend((-40..40).map(|k| grid.step(rim, k, 0)));
        assert_eq!(crate::generate::fine::fine_cache(&hydro).blocks(), 0);
        let from_a = ga.fine_heights(&nodes);
        let shared = crate::generate::fine::fine_cache(&hydro).blocks();
        assert!(shared >= 8, "{shared} blocks shared");
        let (sb, mut alone, mut through) = (
            gb.sampler(),
            gb.fine_ground(false).unwrap(),
            gb.fine_ground(true).unwrap(),
        );
        for (k, &v) in nodes.iter().enumerate() {
            let own = alone.height(&sb, v);
            assert_eq!(
                through.height(&sb, v).map(f32::to_bits),
                own.map(f32::to_bits),
                "{v:?}"
            );
            if let (Some(x), Some(y)) = (from_a[k], own) {
                assert_eq!(x.to_bits(), y.to_bits(), "{v:?}");
            }
        }
        // B computed only the rim's blocks, which A could not share.
        assert!(through.blocks_computed() > 0);
        assert!(
            through.blocks_computed() + shared as u64 <= alone.blocks_computed(),
            "{} computed through the cache, {} alone, {shared} shared",
            through.blocks_computed(),
            alone.blocks_computed()
        );
        // A cloned pass starts with an empty cache.
        assert_eq!(
            crate::generate::fine::fine_cache(&hydro.clone()).blocks(),
            0
        );
    }

    /// Rivers along great circles `local z = z_i` of `frame`, west to east over ±150 km: chains
    /// of the lattice's nearest nodes (consecutive nodes are lattice steps), discharge `q`, on a
    /// bed falling `slope` eastward from 5,000 m at the centre (gentle: 1e-4), each in a V
    /// valley. Returns the pass and the terrain.
    fn rivers_along(
        lattice: CubeLattice,
        frame: RegionFrame,
        lines_z: &[f64],
        q: f32,
        slope: f64,
    ) -> (EraHydrology, impl Fn(RenderDir) -> f64 + Sync + Copy) {
        let basis = frame.basis();
        let bed = move |x: f64| 5000.0 - slope * x;
        let chains: Vec<RiverChain> = lines_z
            .iter()
            .map(|&z| {
                let mut nodes: Vec<u32> = Vec::new();
                for k in 0..=300 {
                    let v =
                        lattice.nearest(basis.local_to_dir(-150_000.0 + 1000.0 * f64::from(k), z));
                    if nodes.last() != Some(&v) {
                        nodes.push(v);
                    }
                }
                let mouth = nodes.pop().expect("nodes");
                RiverChain {
                    q: vec![q; nodes.len()],
                    bed: nodes
                        .iter()
                        .map(|&v| {
                            let (x, _) = basis.dir_to_local(lattice.dir(v)).expect("near");
                            bed(x) as f32
                        })
                        .collect(),
                    nodes,
                    end: Down::Ocean(mouth),
                }
            })
            .collect();
        let hydro = river_hydro(lattice, &chains, vec![]);
        let (zs, n) = ([lines_z[0], *lines_z.last().expect("lines")], lines_z.len());
        let floor = move |d: RenderDir| {
            let (x, z) = basis.dir_to_local(d).unwrap_or((0.0, 0.0));
            let dist = if n == 1 {
                (z - zs[0]).abs()
            } else {
                (z - zs[0]).abs().min((z - zs[1]).abs())
            };
            bed(x) + 5.0 + 0.05 * dist
        };
        (hydro, floor)
    }

    /// Review Focus 3: two regions straddling the cube corner at 35.26° N, 45° E agree, rivers
    /// included, and the rivers in the overlap cross the face seams.
    #[test]
    fn rivers_agree_bit_for_bit_at_a_cube_corner() {
        let corner = dir(35.26439, 45.0);
        assert!(corner.0.abs_diff_eq(DVec3::ONE.normalize(), 1e-6));
        let frame = RegionFrame { center: corner };
        // Two meandering rivers (w = 274 m) on the recent lattice: one 8 km south of the corner,
        // crossing the PosZ/PosX edge; one 20 km north, crossing into PosY and out.
        let (hydro, floor) = rivers_along(
            CubeLattice { n: 900 },
            frame,
            &[8_000.0, -20_000.0],
            3000.0,
            1e-4,
        );
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        // South-west and south-east of the corner: either side of the PosX/PosZ edge, which
        // runs due south from it.
        let (a, b) = (
            frame.local_to_dir(-50_000.0, 30_000.0),
            frame.local_to_dir(50_000.0, 30_000.0),
        );
        // The cube face: the axis and sign of the largest component.
        let face = |d: RenderDir| {
            let v = d.0.to_array();
            let k = (0..3)
                .max_by(|&i, &j| v[i].abs().total_cmp(&v[j].abs()))
                .expect("three axes");
            (k, v[k] > 0.0)
        };
        assert_ne!(face(a), face(b), "the centres lie on different faces");
        let (inner_rivers, carved, apron_rivers) = assert_regions_agree(&hydro, &field, a, b);
        assert!(inner_rivers > 60, "{inner_rivers} inner river probes");
        assert!(carved > 60, "{carved} carved probes");
        assert!(apron_rivers > 20, "{apron_rivers} apron river probes");
        // The refined rivers near the corner lie on all three faces, and meander.
        let ga = RegionGenerator::new(spec_at(a, 0.0, 1025, 513), &field, Some(&hydro));
        let near: Vec<DVec3> = ga
            .rivers(FieldKind::Inner)
            .unwrap()
            .subpoints()
            .iter()
            .map(|s| s.dir)
            .filter(|d| d.angle_between(corner.0) * EARTH_RADIUS_M < 100_000.0)
            .collect();
        let faces: std::collections::BTreeSet<(usize, bool)> =
            near.iter().map(|&d| face(RenderDir(d))).collect();
        assert_eq!(faces.len(), 3, "faces {faces:?}");
        let off_line = near
            .iter()
            .filter_map(|&d| frame.dir_to_local(RenderDir(d)))
            .filter(|&(_, z)| (z - 8_000.0).abs().min((z + 20_000.0).abs()) > 100.0)
            .count();
        assert!(
            off_line > 50,
            "{off_line} sub-points meander off the valley axes"
        );
    }

    /// The cube-corner agreement extended to boulders and their foam sites (Task 11c): two
    /// regions either side of the PosX/PosZ edge, a rapid (a 3% bed) crossing it 8 km south of
    /// the corner, hold the same boulders and foam sites, bit for bit, where both squares hold
    /// them.
    #[test]
    fn boulders_and_foam_sites_agree_at_a_cube_corner() {
        let corner = dir(35.26439, 45.0);
        let frame = RegionFrame { center: corner };
        let (hydro, floor) = rivers_along(CubeLattice { n: 900 }, frame, &[8_000.0], 150.0, 0.03);
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let (a, b) = (
            frame.local_to_dir(-50_000.0, 30_000.0),
            frame.local_to_dir(50_000.0, 30_000.0),
        );
        let ga = RegionGenerator::new(spec_at(a, 0.0, 1025, 33), &field, Some(&hydro));
        let gb = RegionGenerator::new(spec_at(b, 0.0, 1025, 33), &field, Some(&hydro));
        let half = REGION_SIZE_M / 2.0;
        let in_square = |g: &RegionGenerator<_>, d: DVec3| {
            g.spec()
                .frame()
                .dir_to_local(RenderDir(d))
                .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half)
        };
        type Key = (u32, [u64; 3]);
        let key = |d: DVec3, seed: u32| -> Key { (seed, d.to_array().map(f64::to_bits)) };
        let bits = |b: &Boulder| {
            (
                [
                    b.base_m,
                    b.radius_m,
                    b.wet,
                    b.level_m,
                    b.flow_mps[0],
                    b.flow_mps[1],
                ]
                .map(f32::to_bits),
                b.seed,
            )
        };
        let shared = |g: &RegionGenerator<_>, other: &RegionGenerator<_>| {
            let mut v: Vec<Boulder> = g
                .boulders()
                .iter()
                .copied()
                .filter(|bo| in_square(other, bo.dir))
                .collect();
            v.sort_by_key(|b| key(b.dir, b.seed));
            v
        };
        let (sa, sb) = (shared(&ga, &gb), shared(&gb, &ga));
        assert!(sa.len() > 300, "{} shared boulders", sa.len());
        assert_eq!(sa.len(), sb.len());
        for (x, y) in sa.iter().zip(&sb) {
            assert_eq!(key(x.dir, x.seed), key(y.dir, y.seed));
            assert_eq!(bits(x), bits(y));
        }
        let (fa, fb): (Vec<FoamSite>, Vec<FoamSite>) =
            (foam_sites(&sa).collect(), foam_sites(&sb).collect());
        assert!(fa.len() > 100, "{} shared foam sites", fa.len());
        assert_eq!(fa, fb);
        // The shared boulders lie on both faces of the edge, beside the corner.
        let face = |d: DVec3| {
            let v = d.to_array();
            (0..3)
                .max_by(|&i, &j| v[i].abs().total_cmp(&v[j].abs()))
                .expect("three axes")
        };
        let faces: std::collections::BTreeSet<usize> = sa.iter().map(|b| face(b.dir)).collect();
        assert!(faces.len() >= 2, "faces {faces:?}");
    }

    /// Fix round 1: rapids too dense for the cap are thinned by direction (a hash of each
    /// cluster), not cut at a region-dependent prefix. Two steep rivers 30 km apart carry about
    /// 28,800 boulders over a region's square before thinning, past `MAX_BOULDERS`; thinned,
    /// both regions keep every cluster they hold, and where their squares overlap (the eastern
    /// two thirds of the first one, where the old cap cut) they hold the same boulders, bit for
    /// bit.
    #[test]
    fn thinned_rapids_agree_where_regions_overlap() {
        use crate::generate::water::subsegment_clusters;
        use timefly_core::hydrology::params::MAX_BOULDERS;
        let frame = RegionFrame {
            center: dir(20.0, 30.0),
        };
        let (hydro, floor) = rivers_along(
            CubeLattice { n: 900 },
            frame,
            &[-15_000.0, 15_000.0],
            60.0,
            0.03,
        );
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let (a, b) = (frame.center, frame.local_to_dir(100_000.0, 0.0));
        let ga = RegionGenerator::new(spec_at(a, 0.0, 1025, 33), &field, Some(&hydro));
        let gb = RegionGenerator::new(spec_at(b, 0.0, 1025, 33), &field, Some(&hydro));
        let half = REGION_SIZE_M / 2.0;
        let in_square = |g: &RegionGenerator<_>, d: DVec3| {
            g.spec()
                .frame()
                .dir_to_local(RenderDir(d))
                .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half)
        };
        // The hazard: before thinning the first region's rapids hold more than the cap (a
        // full rapid's clusters hold 4 boulders on average).
        let unthinned: f64 = ga
            .rivers(FieldKind::Inner)
            .unwrap()
            .sub_segments()
            .filter(|(s, e)| s.rapid > 0.0 && in_square(&ga, s.dir) && in_square(&ga, e.dir))
            .map(|(s, e)| 4.0 * f64::from(subsegment_clusters(s, e)))
            .sum();
        assert!(
            unthinned > f64::from(MAX_BOULDERS),
            "{unthinned} boulders before thinning"
        );
        for g in [&ga, &gb] {
            assert_eq!(g.boulders_dropped(), 0, "the cap never fires");
            assert!(g.boulders().len() < MAX_BOULDERS as usize);
        }
        let key = |b: &Boulder| (b.seed, b.dir.to_array().map(f64::to_bits));
        let bits = |b: &Boulder| {
            [
                b.base_m,
                b.radius_m,
                b.wet,
                b.level_m,
                b.flow_mps[0],
                b.flow_mps[1],
            ]
            .map(f32::to_bits)
        };
        let shared = |g: &RegionGenerator<_>, other: &RegionGenerator<_>| {
            let mut v: Vec<Boulder> = g
                .boulders()
                .iter()
                .copied()
                .filter(|bo| in_square(other, bo.dir))
                .collect();
            v.sort_by_key(key);
            v
        };
        let (sa, sb) = (shared(&ga, &gb), shared(&gb, &ga));
        assert!(sa.len() > 3_000, "{} shared boulders", sa.len());
        assert_eq!(sa.len(), sb.len());
        for (x, y) in sa.iter().zip(&sb) {
            assert_eq!(key(x), key(y));
            assert_eq!(bits(x), bits(y));
        }
        // Rocks all along both rivers, out to the far end of the overlap, where a prefix cut
        // in sub-segment order would have left none.
        let east = |b: &Boulder| ga.spec().frame().dir_to_local(RenderDir(b.dir)).unwrap().0;
        let far = sa.iter().map(east).fold(f64::MIN, f64::max);
        assert!(far > 140_000.0, "the shared rocks reach x = {far} m");
        // Fix round 2: the regions' grids drop the rocks in their own blend band at the inner
        // field's edge, where the river fades out; elsewhere they keep the same rocks.
        let drawn = |g: &RegionGenerator<_>| {
            let grid = RegionGenerator::new(
                RegionSpec {
                    apron_res: 513,
                    ..*g.spec()
                },
                &field,
                Some(&hydro),
            )
            .finish();
            grid.boulders
                .iter()
                .map(&key)
                .collect::<std::collections::BTreeSet<_>>()
        };
        let (ka, kb) = (drawn(&ga), drawn(&gb));
        let band = |g: &RegionGenerator<_>, b: &Boulder| {
            let (x, z) = g.spec().frame().dir_to_local(RenderDir(b.dir)).unwrap();
            x.abs().max(z.abs()) > half - 4.0 * APRON_SIZE_M / 512.0
        };
        let (mut both, mut in_a_band) = (0, 0);
        for b in &sa {
            if band(&ga, b) || band(&gb, b) {
                in_a_band += 1;
                continue;
            }
            assert!(
                ka.contains(&key(b)) && kb.contains(&key(b)),
                "{b:?} drawn by one region only"
            );
            both += 1;
        }
        assert!(
            both > 2_000,
            "{both} shared rocks outside the bands, {in_a_band} inside one"
        );
    }

    /// Thinning keeps or drops whole clusters: each kept cluster has all its members, and a
    /// cluster is kept exactly when its hash falls under `BOULDER_KEEP_FRACTION`.
    #[test]
    fn thinning_keeps_whole_clusters() {
        use crate::generate::water::cluster_kept;
        use timefly_core::hydrology::params::BOULDER_KEEP_FRACTION;
        let g = rapids(150.0, true);
        let clusters = clusters_of(&g);
        let full = rapid_subsegments(&g, 0.999..=1.0);
        let counts = subsegment_counts(&g);
        let mut kept = std::collections::BTreeSet::new();
        for (c, boulders, _) in &clusters {
            assert!(
                cluster_kept(c.river, c.k, c.index),
                "only kept clusters are listed"
            );
            kept.insert((c.river, c.k, c.index));
            if full.contains_key(&(c.river, c.k)) {
                assert_eq!(
                    boulders.len(),
                    c.members.len(),
                    "the whole cluster is sized"
                );
            }
        }
        let mut listed = 0;
        for &(river, k) in full.keys() {
            for index in 0..counts[&(river, k)].0 {
                listed += 1;
                assert_eq!(
                    kept.contains(&(river, k, index)),
                    cluster_kept(river, k, index),
                    "({river}, {k}, {index})"
                );
            }
        }
        let share = full
            .keys()
            .map(|&(r, k)| {
                (0..counts[&(r, k)].0)
                    .filter(|&c| kept.contains(&(r, k, c)))
                    .count()
            })
            .sum::<usize>() as f64
            / f64::from(listed);
        assert!(listed > 200, "{listed} clusters");
        assert!(
            (share - BOULDER_KEEP_FRACTION).abs() < 0.05,
            "kept {share} of the clusters, the fraction {BOULDER_KEEP_FRACTION}"
        );
    }

    /// The cap is a guard: past it, the region keeps the first boulders and counts the rest.
    #[test]
    fn the_boulder_cap_guard_counts_its_overflow() {
        use crate::generate::water::cap_boulders;
        let g = rapids(150.0, true);
        let all = g.boulders().to_vec();
        assert!(all.len() > 100);
        let mut capped = all.clone();
        assert_eq!(cap_boulders(&mut capped, 100), all.len() as u32 - 100);
        assert_eq!(&capped[..], &all[..100]);
        let mut whole = all.clone();
        assert_eq!(cap_boulders(&mut whole, all.len()), 0);
        assert_eq!(whole, all);
    }

    /// Fix round 2: the region keeps a boulder only where the drawn water (the water shader's
    /// own quantities, `blended_water` over the region's texels) holds it; every foam site gets
    /// a collar (fix round 5: the collar shader clips its foam at the drawn water). Real widths: a narrow steep river
    /// (Q 20 m³/s, 22 m), a 61 m one (Q 150) and a 200 m one (Q 1,600, fix round 4: clusters
    /// spread across it and fitting slides reach far from each cluster's centre), each on a 3%
    /// bed along a line oblique to the lattice, so the course kinks at every node; and the
    /// straight equator rapid. Non-vacuous:
    /// the generator's rocks near the banks stand outside the drawn water in each fixture.
    #[test]
    fn placed_boulders_and_collars_lie_in_the_drawn_water() {
        use timefly_core::hydrology::params::MAX_BOULDERS;
        use timefly_core::terrain::drawn::collar_wake_radii;
        let frame = RegionFrame {
            center: dir(20.0, 30.0),
        };
        let oblique = |q: f32| {
            let (hydro, floor) = rivers_along(
                CubeLattice { n: 900 },
                frame,
                &[-15_000.0, 37_000.0],
                q,
                0.03,
            );
            let field = Box::leak(Box::new(FnField {
                f: floor,
                spacing_m: 1852.0,
                koppen: Some(26),
            }));
            let hydro = Box::leak(Box::new(hydro));
            let c = frame.local_to_dir(20_000.0, 0.0);
            // The real apron resolution: the drawn water blends toward the apron over four of
            // its texels from the inner field's edge.
            let g: RegionGenerator<'static, _> =
                RegionGenerator::new(spec_at(c, 0.0, 1025, 513), &*field, Some(&*hydro));
            let unplaced: Vec<Boulder> = clusters_of(&g)
                .into_iter()
                .flat_map(|(_, b, _)| b)
                .collect();
            (unplaced, g.finish())
        };
        let straight = || {
            let (hydro, floor) = equator_river(150.0, |a| 3600.0 - 0.024 * a, 0.05);
            let field = FnField {
                f: floor,
                spacing_m: 1852.0,
                koppen: Some(26),
            };
            let g = RegionGenerator::new(
                spec_at(LAT.dir(eq(405)), 0.0, 1025, 513),
                &field,
                Some(&hydro),
            );
            let unplaced: Vec<Boulder> = clusters_of(&g)
                .into_iter()
                .flat_map(|(_, b, _)| b)
                .collect();
            (unplaced, g.finish())
        };
        for (name, (unplaced, grid), kinked) in [
            ("narrow, kinked", oblique(20.0), true),
            ("61 m, kinked", oblique(150.0), true),
            ("200 m, kinked", oblique(1600.0), true),
            ("61 m, straight", straight(), false),
        ] {
            let basis = grid.spec.frame().basis();
            let local = |b: &Boulder| basis.dir_to_local(RenderDir(b.dir)).unwrap();
            let outside = |b: &Boulder| {
                let (x, z) = local(b);
                let w = blended_water(&grid, x, z);
                w.thickness_m <= 0.0 || w.ribbon_m < b.radius_m
            };
            // The hazard: the rocks as sized on the routing geometry, away from the blend band,
            // that the drawn water doesn't hold (where the course kinks between the 293 m texels).
            let interior = |b: &Boulder| {
                let (x, z) = local(b);
                timefly_core::terrain::drawn::drawn_from_the_inner_field(&grid, x, z)
            };
            let hazard = unplaced
                .iter()
                .filter(|b| interior(b) && outside(b))
                .count();
            println!(
                "{name}: {} generated, {hazard} outside the drawn water, {} placed",
                unplaced.len(),
                grid.boulders.len()
            );
            assert!(unplaced.len() > 200, "{name}: {} boulders", unplaced.len());
            if kinked {
                assert!(
                    hazard > 10,
                    "{name}: only {hazard} rocks outside the drawn water"
                );
            }
            // Not too many lost: the blend band is a quarter of the square. Past MAX_BOULDERS
            // the region keeps that many (whole clusters) whatever the fit does, so the 200 m
            // river is judged against the cap, not against all it generated.
            let considered = unplaced.len().min(MAX_BOULDERS as usize);
            assert!(
                grid.boulders.len() * 3 > considered,
                "{name}: {} of {} kept ({} generated)",
                grid.boulders.len(),
                considered,
                unplaced.len()
            );
            let mut collars = 0;
            for b in &grid.boulders {
                let (x, z) = local(b);
                let w = blended_water(&grid, x, z);
                assert!(
                    w.thickness_m > 0.0,
                    "{name}: a rock on dry ground: {b:?} {w:?}"
                );
                assert!(
                    w.ribbon_m >= b.radius_m,
                    "{name}: a rock {} m across a ribbon of {} m: {b:?}",
                    b.radius_m,
                    w.ribbon_m
                );
                // Fix round 5: every foam site has a collar, a breaker's with the full wake of
                // its speed (the collar shader clips the foam at the drawn water).
                assert_eq!(b.collar, b.foam_site().is_some(), "{name}: {b:?}");
                if b.collar {
                    collars += 1;
                    let speed = b.flow_mps[0].hypot(b.flow_mps[1]);
                    let want = if b.top_m() > b.level_m && speed > 1e-6 {
                        collar_wake_radii(speed) as f32
                    } else {
                        0.0
                    };
                    assert_eq!(b.wake_radii, want, "{name}: {b:?}");
                }
            }
            assert!(collars > 20, "{name}: {collars} collars");
        }
    }

    /// Fix round 4 (Important 1 of the rounds 2–3 re-review): each emulated lattice draws the
    /// water at a point from that point's own cell, however far it lies from the cluster. Round
    /// 2 built one 2 × 2 cell about each cluster's centre, so a point more than about 29 m away
    /// (a member's spread, a collar's wake, a fitting slide) read the cell's clamped edge. On a
    /// 200 m (Q 1,600) kinked rapid, points out to 300 m from each cluster's centre are checked
    /// against `blended_water` over a region built from the four texels around the point, laid
    /// out as `DRAWN_LATTICES` lays them, read from the generator.
    #[test]
    fn drawn_lattices_read_each_points_own_cell() {
        use crate::generate::water::{DRAWN_LATTICES, DrawnCache, DrawnLattices};
        use timefly_core::terrain::blended_water;
        let frame = RegionFrame {
            center: dir(20.0, 30.0),
        };
        let (hydro, floor) = rivers_along(
            CubeLattice { n: 900 },
            frame,
            &[-15_000.0, 37_000.0],
            1_600.0,
            0.03,
        );
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let g = RegionGenerator::new(
            spec_at(frame.local_to_dir(20_000.0, 0.0), 0.0, 1025, 33),
            &field,
            Some(&hydro),
        );
        let t = REGION_SIZE_M / 1024.0;
        let texel = |d: DVec3| g.sample_texel_in(FieldKind::Inner, RenderDir(d));
        let bed = |d: DVec3| {
            let x = texel(d);
            crate::generate::water::BoulderBed {
                base_m: x.h,
                level_m: x.water_level_m,
                river: x.river,
            }
        };
        // The reference: lattice k's cell around p (m east and south of `origin`), its corners
        // read from the generator, drawn by `blended_water` over a 2 × 2 region of them.
        let reference = |origin: DVec3, k: usize, p: bevy_math::DVec2| {
            let (north, east) = RegionFrame {
                center: RenderDir(origin),
            }
            .north_east();
            let (deg, a, b) = DRAWN_LATTICES[k];
            let (sn, c) = deg.to_radians().sin_cos();
            let (x, z) = (p.x * c + p.y * sn, -p.x * sn + p.y * c);
            let (u, v) = (x / t - a, z / t - b);
            let (j0, i0) = (u.floor(), v.floor());
            let corner = |i: f64, j: f64| {
                let (cx, cz) = ((j + a) * t, (i + b) * t);
                let (e, s) = (cx * c - cz * sn, cx * sn + cz * c);
                texel((origin + (east * e - north * s) / EARTH_RADIUS_M).normalize())
            };
            let corners = [
                corner(i0, j0),
                corner(i0, j0 + 1.0),
                corner(i0 + 1.0, j0),
                corner(i0 + 1.0, j0 + 1.0),
            ];
            let mut field =
                Field::dry(2, t, corners.iter().map(|x| x.h).collect(), vec![[0; 4]; 4]);
            for (k, x) in corners.iter().enumerate() {
                field.water_level_m_mut()[k] = x.water_level_m;
                field.river_mut()[k] = x.river;
            }
            // An apron so fine that the blend toward it (which has no river banks) takes none of
            // the cell.
            let apron = Field::dry(2, 1e-6 * t, vec![0.0; 4], vec![[0; 4]; 4]);
            let grid = RegionGrid {
                spec: *g.spec(),
                inner: field,
                apron,
                boulders: Vec::new(),
            };
            blended_water(&grid, (u - j0 - 0.5) * t, (v - i0 - 0.5) * t)
        };
        let mut cache = DrawnCache::default();
        let (mut checked, mut far, mut wet) = (0, 0, 0);
        let clusters = g
            .rivers(FieldKind::Inner)
            .map(|r| {
                crate::generate::water::boulder_clusters(
                    r,
                    &g.spec().frame().basis(),
                    REGION_SIZE_M / 2.0,
                )
            })
            .unwrap();
        for c in clusters.iter().step_by(37).take(40) {
            cache.start((c.river, c.k));
            let mut lattices = DrawnLattices::new(c.origin(), t, &bed, &mut cache);
            let centre = lattices.tangent(c.centre());
            for step in 0..12 {
                let a = std::f64::consts::TAU * f64::from(step) / 12.0 + 0.3;
                let reach = 12.0 + 26.0 * f64::from(step);
                let p = centre + bevy_math::DVec2::new(a.cos(), a.sin()) * reach;
                for k in 0..DRAWN_LATTICES.len() {
                    let got = lattices.sample(k, p);
                    let want = reference(c.origin(), k, p);
                    checked += 1;
                    far += usize::from(reach > 0.15 * t);
                    wet += usize::from(want.thickness_m > 0.0 && want.ribbon_m >= 0.0);
                    for (name, x, y) in [
                        ("level", got.level_m, want.level_m),
                        ("thickness", got.thickness_m, want.thickness_m),
                        ("ribbon", got.ribbon_m, want.ribbon_m),
                    ] {
                        assert!(
                            (x - y).abs() < 2e-3,
                            "lattice {k}, {reach} m out: {name} {x} vs {y}"
                        );
                    }
                }
            }
        }
        println!("{checked} samples, {far} more than 44 m out, {wet} drawn wet");
        assert!(checked > 5_000 && far > 3_000 && wet > 1_000);
    }

    /// Fix round 3: a rock the drawn water doesn't hold is moved toward the channel's centre and
    /// shrunk until it fits, not dropped. On a narrow (22 m, Q 20) steep river whose course kinks
    /// at every node, away from the apron-blend band: the fitting first tries each rock where it
    /// was sized, so every rock the drop-only rule (round 2) keeps still ships, and every one of
    /// them that is no breaker ships unchanged; and the fitting keeps more. (Fix round 4: this
    /// replaces round 3's fitted 74% bar; `fitting_moves_a_bank_rock_toward_the_centreline` tests
    /// the fitting itself.)
    #[test]
    fn narrow_kinked_rapids_keep_their_clusters() {
        use crate::generate::water::{DrawnCache, DrawnLattices};
        let frame = RegionFrame {
            center: dir(20.0, 30.0),
        };
        let (hydro, floor) = rivers_along(
            CubeLattice { n: 900 },
            frame,
            &[-15_000.0, 37_000.0],
            20.0,
            0.03,
        );
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let c = frame.local_to_dir(20_000.0, 0.0);
        let g = RegionGenerator::new(spec_at(c, 0.0, 1025, 513), &field, Some(&hydro));
        let band = REGION_SIZE_M / 2.0 - 4.0 * APRON_SIZE_M / 512.0;
        let basis = g.spec().frame().basis();
        let interior = |d: DVec3| {
            basis
                .dir_to_local(RenderDir(d))
                .is_some_and(|(x, z)| x.abs().max(z.abs()) < band - 100.0)
        };
        let texel_m = REGION_SIZE_M / 1024.0;
        let bed = |d: DVec3| {
            let t = g.sample_texel_in(FieldKind::Inner, RenderDir(d));
            crate::generate::water::BoulderBed {
                base_m: t.h,
                level_m: t.water_level_m,
                river: t.river,
            }
        };
        let mut cache = DrawnCache::default();
        let (mut rocks, mut drop_only, mut fitted, mut unchanged) = (0, 0, 0, 0);
        for (c, sized, held) in clusters_of(&g) {
            if !interior(c.centre()) {
                continue;
            }
            cache.start((c.river, c.k));
            let mut lattices = DrawnLattices::new(c.origin(), texel_m, &bed, &mut cache);
            for (b, m) in sized.iter().zip(&c.members) {
                rocks += 1;
                let shipped = held.iter().find(|h| h.seed == b.seed);
                fitted += usize::from(shipped.is_some());
                let p = lattices.tangent(b.dir);
                if !lattices.fits(p, f64::from(b.radius_m)) {
                    continue;
                }
                drop_only += 1;
                let shipped = shipped.expect("a rock the drop-only rule keeps ships");
                if m.rise_m.is_none() {
                    assert_eq!(
                        Boulder {
                            collar: false,
                            wake_radii: 0.0,
                            ..*shipped
                        },
                        *b,
                        "kept where it was sized"
                    );
                    unchanged += 1;
                }
            }
        }
        println!(
            "{rocks} rocks sized: the drop-only rule keeps {drop_only}, the fitting {fitted} \
             ({unchanged} non-breakers unchanged)"
        );
        assert!(
            rocks > 2_000 && unchanged > 500,
            "{rocks} rocks, {unchanged}"
        );
        assert!(fitted > drop_only, "the fitting keeps more");
    }

    /// The continent's pass and a dense region at `inner`/`apron` resolution.
    fn continent_region(
        inner: u32,
        apron: u32,
    ) -> (
        EraHydrology,
        RegionSpec,
        impl Fn(RenderDir) -> f64 + Sync + Copy,
    ) {
        let c0 = DVec3::X;
        let f = move |d: RenderDir| continent(c0, d);
        let hydro = pass_over(419, f);
        let centre = densest_rivers(&hydro, RIVER_MIN_DISCHARGE_M3S as f32);
        (hydro, spec_at(centre, 0.0, inner, apron), f)
    }

    /// FNV-1a (64-bit) over everything a grid stores: each field's heights, surface, ecology,
    /// water levels and river codes (inner field first), then the boulders' bits.
    fn grid_hash(grid: &RegionGrid) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |bytes: &[u8]| {
            for &b in bytes {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for f in [&grid.inner, &grid.apron] {
            for i in 0..f.elevation_m().len() {
                eat(&f.elevation_m()[i].to_le_bytes());
                eat(&f.surface()[i]);
                eat(&f.ecology()[i]);
                eat(&f.water_level_m()[i].to_le_bytes());
                for r in f.river()[i] {
                    eat(&r.to_le_bytes());
                }
            }
        }
        for b in &grid.boulders {
            for x in b.dir.to_array() {
                eat(&x.to_le_bytes());
            }
            eat(&b.base_m.to_le_bytes());
            eat(&b.radius_m.to_le_bytes());
            eat(&b.seed.to_le_bytes());
        }
        h
    }

    /// M5 Task 5: one region pinned at the 2260 BCE stop (4,285 game years), its era's pass run
    /// at that age over the continent: a change to its heights, surface, ecology, water, rivers
    /// or boulders is a generator change to explain, not a data one. Re-pinned on 2026-12-03:
    /// a corridor course holds its offset where the valley's minimum vanishes and never runs
    /// more across its chord than along it (`rivers`, Sidestep), and the apron's courses, whose
    /// floor lattice is coarser than their corridor, no longer search it (Unresolved floor).
    /// Re-pinned again the same day: a lake's water spreads past its reach over lower ground,
    /// with its dam beyond the spread (`water::lake_spread`). And again: the inner rivers' beds
    /// are lowered onto the fine ground (`rivers`, Fine floor, water-fit Task 4). Re-pinned on
    /// 2026-12-04: a river wider than about 150 m greens its floodplain past the 3 km bank band
    /// (`ecology`, the owner's Harappan playtest); only the ecology bytes changed. And again:
    /// the zonal classes are read through `class_warp`, so their lines bend. Re-pinned on
    /// 2026-12-05: a smaller stream stops drawing where it first reaches a larger sibling
    /// (`rivers`, Early join). The expanded volcano catalog adds Tambora, Merapi and
    /// Bromo/Tengger to this footprint. Disabling their stamps reproduces the old hash.
    /// Re-pinned on 2026-12-08: a river's water never stands below the water it ends in
    /// (`rivers`, Sea floor; the New Orleans shot), and a reach held so flows slowly.
    /// Re-pinned on 2026-12-16: a source rises as a spring and draws a headwater above it
    /// (`rivers`, Spring and Headwaters; the Cameroon and Morocco shots). And again: a lake's
    /// outflow is no source, so it rises as no spring and draws no headwater (`rivers`,
    /// `leaves_lake`; the Salto Grande shot).
    /// Re-pinned on 2026-12-19: dry backwater banks stay `RIVER_NONE` (Welland shot) and steep
    /// coastal land within 350 m keeps `SURFACE_SHORE` (Wollongong shot).
    /// Re-pinned on 2026-12-21: a lowland river's speed reads its bed's fall over up to ±10 km
    /// (`rivers`, Speed; the Xuzhou renders).
    /// Re-pinned on 2026-12-23: the coast's texels record what the shore is made of, and a rocky
    /// one is rough. Leaving the shore's ground out reproduces the old hash.
    /// Re-pinned on 2026-12-27: `APRON_RIVER_MIN_DISCHARGE_M3S` lowered from 200 to 50 m³/s so
    /// medium rivers appear on the apron and globe.
    /// Re-pinned on 2027-01-01: a tributary that stops short of a larger river is led on into it.
    /// Leaving the leads out reproduces the old hash.
    /// Re-pinned on 2027-01-01: unmapped Holocene coasts no longer generate synthetic beaches
    /// (`shore::texel_levels` returns `None`).
    #[test]
    fn a_region_at_the_2260_bce_stop_is_pinned() {
        const AGE: YearsBp = YearsBp(4285.0);
        const GOLDEN: u64 = 0xd18a_4f36_9717_d26e;
        let c0 = DVec3::X;
        let f = move |d: RenderDir| continent(c0, d);
        let table = shipped_table();
        let climate = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        let mut prep = HydroPrep::with_lake_levels(CubeLattice { n: 419 }, AGE, &[]);
        while !prep.step(&PassTerrain(f), &climate, &table, 1 << 20) {}
        let hydro = prep.finish();
        let centre = densest_rivers(&hydro, RIVER_MIN_DISCHARGE_M3S as f32);
        let spec = spec_at(centre, AGE.myr(), 129, 65);
        let field = FnField {
            f,
            spacing_m: 1852.0,
            koppen: None,
        };
        let grid = RegionGenerator::new(spec, &field, Some(&hydro)).finish();
        let rivers = grid
            .inner
            .river()
            .iter()
            .filter(|&&r| r != RIVER_NONE)
            .count();
        assert!(rivers > 100, "{rivers} river texels");
        assert_eq!(grid_hash(&grid), GOLDEN, "{:#018x}", grid_hash(&grid));
    }

    #[test]
    fn grid_texels_equal_sample_texel_at_their_directions() {
        let (hydro, spec, f) = continent_region(129, 65);
        let field = FnField {
            f,
            spacing_m: 1852.0,
            koppen: None,
        };
        let g = RegionGenerator::new(spec, &field, Some(&hydro));
        let grid = RegionGenerator::new(spec, &field, Some(&hydro)).finish();
        let frame = spec.frame();
        let mut rivers = 0;
        for (kind, f) in [
            (FieldKind::Inner, &grid.inner),
            (FieldKind::Apron, &grid.apron),
        ] {
            for row in 0..f.res() {
                for col in 0..f.res() {
                    let (x, z) = f.local_of(row, col);
                    let i = (row * f.res() + col) as usize;
                    let t = g.sample_texel_in(kind, frame.local_to_dir(x, z));
                    assert_eq!(f.elevation_m()[i].to_bits(), t.h.to_bits());
                    assert_eq!(f.surface()[i], t.surface);
                    assert_eq!(f.water_level_m()[i].to_bits(), t.water_level_m.to_bits());
                    assert_eq!(f.river()[i], t.river);
                    rivers += usize::from(t.river != RIVER_NONE);
                }
            }
        }
        assert!(rivers > 100, "{rivers} river texels");
        assert_eq!(
            grid.boulders,
            timefly_core::terrain::drawn::region_boulders(&grid, g.boulders())
        );
    }

    /// Walks every refined centreline in the inner field (away from the apron blend)
    /// downstream at 50 m steps. The water rule evaluated at the centreline
    /// (`sample_texel_in`) never rises. The grid's bilinear read (`blended_water`) never rises
    /// by more than 1e-3 m, except within two texels of a real bend: a vertex where the
    /// centreline turns by more than 5° (meanders, confluences, kinks at nodes). There the
    /// texels on either side of the bend take the level of different legs (each texel holds the
    /// level of its nearest point), so the read can rise by up to the level's fall over a few
    /// texels; the bound there is `1e-3 + 4 × texel × slope`, `slope` the steeper of the two
    /// sub-segments' level slopes. Segment joins count as vertices (the down segment's first
    /// sub-segment is looked up); a river's end into the sea or a lake does not. Reads whose
    /// four texels include one whose water is not a river (at a mouth, the sea's level 0 beside
    /// the channel) mix two waters and are not bounded; they are counted.
    #[test]
    fn water_never_flows_uphill_along_a_refined_centreline() {
        // Task 5's tree in its own valleys: confluences and meanders.
        let (hydro, f) = valley_tree();
        let field = FnField {
            f,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(LAT.dir(eq(410)), 0.0, 1025, 513);
        let (straight, bends) = assert_never_uphill(spec, &field, &hydro);
        assert!(
            straight > 2000 && bends > 2000,
            "{straight} straight, {bends} bends"
        );
        // The pass's rivers on the wet continent, where the edge-minimum relaxation made
        // hairpins before fix round 1.
        let (hydro, spec, f) = continent_region(1025, 513);
        let field = FnField {
            f,
            spacing_m: 1852.0,
            koppen: None,
        };
        let (straight, bends) = assert_never_uphill(spec, &field, &hydro);
        assert!(straight > 20_000, "{straight} straight, {bends} bends");
    }

    /// [`water_never_flows_uphill_along_a_refined_centreline`]'s walk; returns the steps on
    /// straight reaches and near bends.
    fn assert_never_uphill<F: CoarseField>(
        spec: RegionSpec,
        field: &F,
        hydro: &EraHydrology,
    ) -> (usize, usize) {
        let g = RegionGenerator::new(spec, field, Some(hydro));
        let rivers: &RegionRivers = g.rivers(FieldKind::Inner).unwrap();
        let grid = RegionGenerator::new(spec, field, Some(hydro)).finish();
        let basis = spec.frame().basis();
        let texel = grid.inner.spacing_m();
        let inner_only = REGION_SIZE_M / 2.0 - 4.0 * grid.apron.spacing_m() - texel;
        // Sub-segments by segment, in flow order.
        let mut segments: Vec<Vec<(DVec3, DVec3, f32, f32)>> = Vec::new();
        let mut last_river = None;
        for (a, b) in rivers.sub_segments() {
            if last_river != Some(a.river) {
                segments.push(Vec::new());
                last_river = Some(a.river);
            }
            segments
                .last_mut()
                .expect("pushed")
                .push((a.dir, b.dir, a.level_m, b.level_m));
        }
        let metres = |p: DVec3, q: DVec3| p.angle_between(q) * EARTH_RADIUS_M;
        let turn = |p: DVec3, q: DVec3, r: DVec3| {
            let t0 = (q - p) - q * q.dot(q - p);
            let t1 = (r - q) - q * q.dot(r - q);
            t0.angle_between(t1).to_degrees()
        };
        let slope = |s: &(DVec3, DVec3, f32, f32)| f64::from(s.2 - s.3) / metres(s.0, s.1).max(1.0);
        // Each segment's first sub-segment, by its start's bits: a segment's last sub-segment
        // ends exactly there.
        let first: std::collections::HashMap<[u64; 3], (DVec3, DVec3, f32, f32)> = segments
            .iter()
            .map(|seg| (seg[0].0.to_array().map(f64::to_bits), seg[0]))
            .collect();
        let (mut point_steps, mut straight, mut bends) = (0usize, 0usize, 0usize);
        let (mut mixed_steps, mut last_mixed) = (0usize, false);
        let (mut worst_straight, mut worst_bend) = (f32::NEG_INFINITY, f64::NEG_INFINITY);
        for seg in &segments {
            let mut last: Option<(f32, f32)> = None;
            for (j, sub) in seg.iter().enumerate() {
                let (a, b) = (sub.0, sub.1);
                let n = (metres(a, b) / 50.0).ceil().max(1.0) as u32;
                // The turn at either end, and the steeper slope beside it: none at a river's
                // end, and none at a segment's start, which the upstream segment's walk saw.
                let start =
                    (j > 0).then(|| (turn(seg[j - 1].0, a, b), slope(&seg[j - 1]).max(slope(sub))));
                let next = seg
                    .get(j + 1)
                    .or_else(|| first.get(&b.to_array().map(f64::to_bits)));
                let end = next.map(|nx| (turn(a, b, nx.1), slope(sub).max(slope(nx))));
                for i in 0..n {
                    let p = chord_point(a, b, f64::from(i) / f64::from(n));
                    let Some((x, z)) = basis.dir_to_local(RenderDir(p)) else {
                        continue;
                    };
                    if x.abs() > inner_only || z.abs() > inner_only {
                        last = None;
                        continue;
                    }
                    let point = g
                        .sample_texel_in(FieldKind::Inner, RenderDir(p))
                        .water_level_m;
                    let read = blended_water(&grid, x, z).level_m;
                    // The four texels of the bilinear read.
                    let (u, v) = (
                        ((x + REGION_SIZE_M / 2.0) / texel).floor() as usize,
                        ((z + REGION_SIZE_M / 2.0) / texel).floor() as usize,
                    );
                    let res = grid.inner.res() as usize;
                    let mixed = [(v, u), (v, u + 1), (v + 1, u), (v + 1, u + 1)]
                        .iter()
                        .any(|&(r, c)| grid.inner.river()[r * res + c] == RIVER_NONE);
                    let near = |v: DVec3, bend: Option<(f64, f64)>| {
                        let (deg, s) = bend?;
                        (deg > 5.0 && metres(p, v) < 2.0 * texel).then_some(s)
                    };
                    let bend_slope = [near(a, start), near(b, end)]
                        .into_iter()
                        .flatten()
                        .fold(-1.0f64, f64::max);
                    if let Some((point_before, read_before)) = last {
                        assert!(
                            point <= point_before,
                            "the rule rises: {point_before} -> {point} at ({x:.0}, {z:.0})"
                        );
                        point_steps += 1;
                        let rise = read - read_before;
                        if mixed || last_mixed {
                            mixed_steps += 1;
                        } else if bend_slope < 0.0 {
                            worst_straight = worst_straight.max(rise);
                            assert!(rise <= 1e-3, "{read_before} -> {read} at ({x:.0}, {z:.0})");
                            straight += 1;
                        } else {
                            let bound = 1e-3 + 4.0 * texel * bend_slope.min(1.0);
                            worst_bend = worst_bend.max(f64::from(rise) / bound);
                            assert!(
                                f64::from(rise) <= bound,
                                "{read_before} -> {read} at ({x:.0}, {z:.0}), bound {bound}"
                            );
                            bends += 1;
                        }
                    }
                    last = Some((point, read));
                    last_mixed = mixed;
                }
            }
        }
        println!(
            "{point_steps} steps: {straight} straight (worst rise {worst_straight} m), {bends} near \
             bends (worst {worst_bend:.2} of the bound), {mixed_steps} beside standing water"
        );
        (straight, bends)
    }

    // ---- A sub-texel river: a hand-made chain on Task 5's n = 819 equator row. ----

    const N: u32 = 819;
    const ROW: u32 = 409;
    const LAT: CubeLattice = CubeLattice { n: N };

    fn eq(col: u32) -> u32 {
        LAT.node(CubeFace::PosX, col, ROW)
    }

    /// Metres east along the equator from the PosX face centre (east is render −Z there).
    fn along_m(d: DVec3) -> f64 {
        (-d.z).atan2(d.x) * EARTH_RADIUS_M
    }

    fn north_m(d: DVec3) -> f64 {
        d.y.clamp(-1.0, 1.0).asin() * EARTH_RADIUS_M
    }

    /// A river east along the equator row from column 380 to 440, of discharge `q`, on a bed
    /// `bed(along)`, in a V valley `wall` steep around it.
    fn equator_river(
        q: f32,
        bed: fn(f64) -> f64,
        wall: f64,
    ) -> (EraHydrology, impl Fn(RenderDir) -> f64 + Sync + Copy) {
        let cols: Vec<u32> = (380..=440).collect();
        let hydro = river_hydro(
            LAT,
            &[RiverChain {
                nodes: cols.iter().map(|&c| eq(c)).collect(),
                q: vec![q; cols.len()],
                bed: cols
                    .iter()
                    .map(|&c| bed(along_m(LAT.dir(eq(c)).0)) as f32)
                    .collect(),
                end: Down::Ocean(eq(441)),
            }],
            vec![],
        );
        let floor = move |d: RenderDir| bed(along_m(d.0)) + 5.0 + wall * north_m(d.0).abs();
        (hydro, floor)
    }

    fn gentle_bed(a: f64) -> f64 {
        800.0 - 1e-3 * a
    }

    /// Task 5's tree in valleys of its own: a meandering main river east along the equator
    /// row (columns 380-440, Q 2,000-3,300, slope 1e-4), a tributary joining at column 400
    /// from row 395 and one at column 420 from row 424 (40 m per node), each in a V valley,
    /// so the relaxation keeps every river on its valley axis.
    fn valley_tree() -> (EraHydrology, impl Fn(RenderDir) -> f64 + Sync + Copy) {
        let main_bed = |a: f64| 2000.0 - 1e-4 * (a - along_m(LAT.dir(eq(380)).0));
        let cols: Vec<u32> = (380..=440).collect();
        let main = RiverChain {
            nodes: cols.iter().map(|&c| eq(c)).collect(),
            q: cols
                .iter()
                .map(|&c| {
                    2000.0 + if c >= 400 { 900.0 } else { 0.0 } + if c >= 420 { 400.0 } else { 0.0 }
                })
                .collect(),
            bed: cols
                .iter()
                .map(|&c| main_bed(along_m(LAT.dir(eq(c)).0)) as f32)
                .collect(),
            end: Down::Ocean(eq(441)),
        };
        let per_m = 40.0 / LAT.mean_spacing_m();
        let trib = |col: u32, from_row: u32, step: usize, count: u32, q: f32| {
            let nodes = lattice_walk(&LAT, LAT.node(CubeFace::PosX, col, from_row), step, count);
            let at = main_bed(along_m(LAT.dir(eq(col)).0));
            RiverChain {
                q: vec![q; nodes.len()],
                bed: nodes
                    .iter()
                    .map(|&v| (at + per_m * north_m(LAT.dir(v).0).abs()) as f32)
                    .collect(),
                nodes,
                end: Down::River(eq(col)),
            }
        };
        let (ta, tb) = (trib(400, 395, 6, 13, 900.0), trib(420, 424, 2, 14, 400.0));
        let side = |c: &RiverChain| north_m(LAT.dir(c.nodes[0]).0).signum();
        let tribs = [
            (along_m(LAT.dir(eq(400)).0), side(&ta)),
            (along_m(LAT.dir(eq(420)).0), side(&tb)),
        ];
        let hydro = river_hydro(LAT, &[main, ta, tb], vec![]);
        let floor = move |d: RenderDir| {
            let (a, n) = (along_m(d.0), north_m(d.0));
            let mut f = main_bed(a) + 5.0 + 0.05 * n.abs();
            for (ac, s) in tribs {
                if n * s > 0.0 {
                    f = f.min(main_bed(ac) + per_m * n.abs() + 5.0 + 0.05 * (a - ac).abs());
                }
            }
            f
        };
        (hydro, floor)
    }

    #[test]
    fn a_sub_texel_river_is_drawn_by_its_ribbon() {
        let (hydro, floor) = equator_river(20.0, gentle_bed, 0.05);
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        // 586 m texels; the river runs 200 m north of a texel row, between rows.
        let centre = RegionFrame {
            center: LAT.dir(eq(410)),
        }
        .local_to_dir(0.0, 200.0);
        let spec = spec_at(centre, 0.0, 513, 513);
        let g = RegionGenerator::new(spec, &field, Some(&hydro));
        let grid = RegionGenerator::new(spec, &field, Some(&hydro)).finish();
        let rivers = g.rivers(FieldKind::Inner).unwrap();
        let w = 2.0 * rivers.subpoints()[0].half_width_m;
        assert!((w - 22.36).abs() < 0.01, "w {w}");
        let basis = spec.frame().basis();
        let texel = grid.inner.spacing_m();
        let (mut inside, mut checked) = (0, 0);
        for k in 0..40 {
            // Cross-sections along the river, at sub-point and in-between positions.
            let x0 = -100_000.0 + 5_123.0 * f64::from(k);
            for i in -120..=120 {
                let z = -200.0 + 0.5 * f64::from(i);
                let p = basis.local_to_dir(x0, z);
                // The exact distance to the centreline, from the point query.
                let exact = rivers
                    .texel(p, 1000.0, texel)
                    .hit
                    .expect("in the valley")
                    .offset_m
                    .abs();
                let s = blended_water(&grid, x0, z);
                checked += 1;
                if s.ribbon_m > 0.0 {
                    inside += 1;
                    assert!(
                        exact <= w / 2.0 + 0.25,
                        "ribbon {} at {exact} m from the centre",
                        s.ribbon_m
                    );
                    assert!(s.thickness_m > 0.0, "water over the channel: {s:?}");
                }
                if exact < w / 2.0 - 0.25 {
                    assert!(s.ribbon_m > 0.0, "drawn at {exact} m: {s:?}");
                }
            }
            // The hazard: the texels either side hold negative ribbons, so interpolating the
            // ribbon itself would draw nothing.
            let (u, v) = (
                ((x0 + REGION_SIZE_M / 2.0) / texel).floor() as usize,
                ((-200.0 + REGION_SIZE_M / 2.0) / texel).floor() as usize,
            );
            let n = grid.inner.res() as usize;
            for (r, c) in [(v, u), (v, u + 1), (v + 1, u), (v + 1, u + 1)] {
                let [ribbon, ..] = decode_river(grid.inner.river()[r * n + c]);
                assert!(ribbon < 0.0, "texel ({r}, {c}) ribbon {ribbon}");
            }
        }
        assert!(
            inside > 40 * 30 && checked == 40 * 241,
            "{inside} of {checked}"
        );
    }

    #[test]
    fn a_river_draws_no_water_over_the_open_sea() {
        // The 3 Ma Panama bug shots: on a coarse lattice (n = 180, about 55 km) a river's
        // ocean node lies tens of km offshore, so a bed lerped all the way to that node
        // would remain perched above the drawn coast.
        // A wet coastal plain 2° north of the equator, sloping 4e-4 south to a straight coast,
        // folded into a broad V (2e-3) so one large river runs down its axis into a sea floor
        // falling 2% offshore.
        let coast = dir(2.0, 10.0);
        let basis = RegionFrame { center: coast }.basis();
        let terrain = move |d: RenderDir| {
            let (x, z) = basis.dir_to_local(d).unwrap_or((0.0, 1e7));
            let north = -z;
            if north >= 0.0 {
                3.0 + 4e-4 * north + 2e-3 * x.abs()
            } else {
                -5.0 + 0.02 * north
            }
        };
        let hydro = pass_over(180, terrain);
        let field = FnField {
            f: terrain,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(coast, 0.0, 513, 129);
        let g = RegionGenerator::new(spec, &field, Some(&hydro));
        // The fixture extends well offshore. Refined levels have reached sea level there.
        let rivers = g.rivers(FieldKind::Inner).expect("a pass");
        let over_sea = rivers
            .sub_segments()
            .filter(|(a, _)| a.coarse_m < -20.0)
            .count();
        assert!(
            over_sea > 5,
            "only {over_sea} sub-points over the deep sea floor"
        );
        assert!(
            rivers
                .sub_segments()
                .all(|(a, _)| a.coarse_m >= -20.0 || a.level_m <= 0.0)
        );
        let deepest = rivers
            .sub_segments()
            .map(|(a, _)| a.depth_m)
            .fold(0.0f32, f32::max);
        let grid = RegionGenerator::new(spec, &field, Some(&hydro)).finish();
        let f = &grid.inner;
        let n = f.res() as usize;
        let is_river = |i: usize| f.river()[i] != RIVER_NONE;
        let is_sea =
            |i: usize| f.water_level_m()[i] == 0.0 && !is_river(i) && f.elevation_m()[i] < 0.0;
        let mut drawn = Vec::new();
        let mut at_coast = 0;
        for r in 1..n - 1 {
            for c in 1..n - 1 {
                let i = r * n + c;
                if !is_river(i) {
                    continue;
                }
                // Deeper than any channel: the open sea's floor.
                if f.elevation_m()[i] < -deepest - 10.0 {
                    drawn.push((r, c, f.elevation_m()[i], f.water_level_m()[i]));
                }
                let near_sea = [i - 1, i + 1, i - n, i + n].into_iter().any(is_sea);
                at_coast += usize::from(near_sea && f.elevation_m()[i] > -deepest - 10.0);
            }
        }
        assert!(
            drawn.is_empty(),
            "{} river texels over the open sea, e.g. (row, col, h, level) {:?}",
            drawn.len(),
            &drawn[..drawn.len().min(5)]
        );
        // The rivers still meet the sea.
        assert!(at_coast > 0, "no river texel beside the sea");
    }

    #[test]
    fn an_inland_basin_below_sea_level_is_not_sea() {
        // A -28 m bowl 40 km across in the dry subtropics (22° N) on a 500 m dome 1,900 km in
        // radius, over 1,100 km from the ocean: a terminal basin (a wet climate would fill it to
        // its rim, where the sea's level could not show anyway).
        let c0 = dir(22.0, 30.0).0;
        let bowl = RegionFrame {
            center: RenderDir(c0),
        }
        .local_to_dir(600_000.0, 0.0);
        let land = move |d: RenderDir| {
            let base = 500.0 * (1.0 - d.0.angle_between(c0) / 0.3);
            let r = d.0.angle_between(bowl.0) * EARTH_RADIUS_M;
            let t = ((r - 20_000.0) / 40_000.0).clamp(0.0, 1.0);
            -28.0 * (1.0 - t) + base * t
        };
        let hydro = pass_over(419, land);
        let field = FnField {
            f: land,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(bowl, 0.0, 129, 513);
        let grid = RegionGenerator::new(spec, &field, Some(&hydro)).finish();
        let bare = RegionGenerator::new(spec, &field, None).finish();
        let lakes: Vec<f32> = hydro.lakes.iter().map(|l| l.level_m).collect();
        let (mut below, mut lake, mut dry) = (0, 0, 0);
        for i in 0..grid.inner.elevation_m().len() {
            let level = grid.inner.water_level_m()[i];
            let h = grid.inner.elevation_m()[i];
            assert_ne!(level, 0.0, "texel {i} is sea at h {h}");
            assert!(
                lakes.contains(&level)
                    || level == h - NO_WATER_DROP_M as f32
                    || grid.inner.river()[i] != RIVER_NONE,
                "texel {i}: level {level} at h {h}"
            );
            // The hazard: without the pass, these texels are sea.
            if bare.inner.water_level_m()[i] == 0.0 {
                below += 1;
                lake += usize::from(lakes.contains(&level));
                dry += usize::from(level == h - NO_WATER_DROP_M as f32);
            }
        }
        println!("{below} texels under the bowl's corners: {lake} lake, {dry} dry");
        assert!(below > 50, "{below} texels under the bowl's corners");
        // The bowl is not filled to its rim, where the sea's level could not show anyway.
        assert!(
            lakes.iter().all(|&l| l < 0.0) || dry > 0,
            "the basin must be dry or below sea level: lakes {lakes:?}"
        );
    }

    #[test]
    fn the_sea_band_covers_every_shoreline() {
        // An east-west coast along the equator at the PosX face centre (land north), with
        // bays and headlands 2-5 km across reaching 8 km in, on the recent lattice (n = 900,
        // about 11 km here): much of the shoreline is water in cells whose four lattice taps
        // are land.
        let coast = RenderDir(DVec3::X);
        let lattice = CubeLattice { n: 900 };
        // The mean coast 3 km south of a row of lattice nodes, so bays reach past that row
        // into cells whose four taps are land.
        let row_m = north_m(lattice.dir(lattice.nearest(coast)).0);
        let shore = move |d: RenderDir| {
            let east = along_m(d.0);
            let wobble = 5_000.0 * (east / 900.0).sin() + 3_000.0 * (east / 430.0 + 1.0).sin();
            // Metres north of the coastline, lightly sloped.
            let north = north_m(d.0) - (row_m - 3_000.0) - wobble;
            if north > 0.0 {
                0.004 * north + 2.0
            } else {
                0.01 * north - 2.0
            }
        };
        let hydro = pass_over(lattice.n, shore);
        let field = FnField {
            f: shore,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(coast, 0.0, 513, 33);
        let g = RegionGenerator::new(spec, &field, Some(&hydro));
        let grid = RegionGenerator::new(spec, &field, Some(&hydro)).finish();
        let frame = spec.frame();
        let f = &grid.inner;
        let (mut mixed, mut sub_cell) = (0, 0);
        for row in 0..f.res() {
            for col in 0..f.res() {
                let (x, z) = f.local_of(row, col);
                let d = frame.local_to_dir(x, z);
                let (_, c) = g.coarse_and_corners(FieldKind::Inner, d);
                if c.iter().all(|&v| v < 0.0) || c.iter().all(|&v| v > 0.0) {
                    continue;
                }
                let i = (row * f.res() + col) as usize;
                let (h, level) = (f.elevation_m()[i], f.water_level_m()[i]);
                mixed += 1;
                // Under sea level, water stands over the ground; above it, only a river or a
                // lake may (sign(level − h) == sign(−h) for the sea and dry land).
                if h < 0.0 {
                    assert!(level > h, "({row}, {col}): h {h}, level {level}");
                } else if f.river()[i] == RIVER_NONE && level != 0.0 {
                    assert!(level < h, "({row}, {col}): h {h}, level {level}");
                } else if f.river()[i] == RIVER_NONE {
                    assert_eq!(
                        (level - h).signum(),
                        (-h).signum(),
                        "({row}, {col}): h {h}, sea"
                    );
                }
                if h < 0.0 && !hydro.ocean_tap(d) {
                    sub_cell += 1;
                }
            }
        }
        // The hazard: shoreline water the lattice's four taps call land.
        assert!(
            mixed > 500 && sub_cell >= 10,
            "{mixed} mixed, {sub_cell} sub-cell"
        );
    }

    /// Review fix (round 2): on the deep lattice (n = 180, 51 km spacing) the pass's strait
    /// reach is one step, so a below-sea basin two steps from the ocean is inland. Texels in the
    /// cell between the coastal land row and the basin row must not get the sea from the ocean
    /// node beyond the coastal row.
    #[test]
    fn a_basin_two_deep_steps_inland_is_not_sea() {
        let lattice = CubeLattice { n: 180 };
        // An island in the dry band (22° N) on the PosX face, rows -1 to 3 and 41 columns: a
        // coastal land row, the basin row (17 columns at -300 m, two steps from the ocean),
        // a rim, and rows draining north to the ocean, so the basin's catchment is its own rim
        // and it stays a terminal (dry or low) basin.
        let centre = lattice.nearest(dir(22.0, 90.0));
        let (face, c_col, c_row) = lattice.face_col_row(centre);
        assert_eq!(face, CubeFace::PosX);
        let north_row = |r: u32| north_m(lattice.dir(lattice.node(face, c_col, r)).0);
        let step: i64 = if north_row(c_row + 1) > north_row(c_row) {
            1
        } else {
            -1
        };
        let k_of = |v: u32| {
            let (f, col, row) = lattice.face_col_row(v);
            (
                f,
                (i64::from(row) - i64::from(c_row)) * step,
                i64::from(col) - i64::from(c_col),
            )
        };
        let node_e = move |v: u32| -> f64 {
            match k_of(v) {
                (f, _, _) if f != CubeFace::PosX => -200.0,
                (_, k, c) if !(-1..=3).contains(&k) || c.abs() > 20 => -200.0,
                (_, -1, _) => 50.0,
                (_, 0, c) if c.abs() <= 8 => -300.0,
                (_, 0, _) | (_, 1, _) => 60.0,
                (_, 2, _) => 40.0,
                _ => 20.0,
            }
        };
        let land = move |d: RenderDir| {
            lattice
                .taps(d)
                .iter()
                .map(|&(v, w)| w * node_e(v))
                .sum::<f64>()
        };
        let hydro = pass_over(lattice.n, land);
        let basin = centre;
        let row_node = |k: i64| {
            lattice.node(
                face,
                c_col,
                u32::try_from(i64::from(c_row) + k * step).unwrap(),
            )
        };
        assert!(!hydro.is_ocean(basin), "the basin is inland");
        assert!(!hydro.is_ocean(row_node(-1)), "the coastal row is land");
        assert!(hydro.is_ocean(row_node(-2)), "the ocean row");
        // The basin's lake, if any, is below sea level: where the sea would outrank it.
        assert!(
            hydro.lakes.iter().all(|l| l.level_m < 0.0),
            "{:?}",
            hydro.lakes
        );
        let field = FnField {
            f: land,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        // Centred on the cell between the coastal row and the basin.
        let mid = RenderDir((lattice.dir(row_node(-1)).0 + lattice.dir(basin).0).normalize());
        // A submerged channel here can connect to the marine cells, but the
        // measured coastal ridge separates this basin from them.
        assert!(!hydro.ocean_tap(mid));
        assert!(crate::generate::water::submerged_inlet(&hydro, mid, |_| {
            -2.0
        }));
        assert!(!crate::generate::water::submerged_inlet(&hydro, mid, land));
        let spec = spec_at(mid, 0.0, 129, 513);
        let grid = RegionGenerator::new(spec, &field, Some(&hydro)).finish();
        let bare = RegionGenerator::new(spec, &field, None).finish();
        let frame = spec.frame();
        let f = &grid.inner;
        let (mut inland_below, mut old_rule_sea) = (0, 0);
        for row in 0..f.res() {
            for col in 0..f.res() {
                let (x, z) = f.local_of(row, col);
                let d = frame.local_to_dir(x, z);
                if hydro.ocean_tap(d) {
                    continue;
                }
                let i = (row * f.res() + col) as usize;
                if bare.inner.water_level_m()[i] != 0.0 {
                    continue;
                }
                inland_below += 1;
                // The hazard: an ocean node among the taps' neighbours.
                let near = lattice.taps(d).iter().any(|&(v, _)| {
                    lattice
                        .neighbours(v)
                        .iter()
                        .flatten()
                        .any(|&u| hydro.is_ocean(u))
                });
                old_rule_sea += usize::from(near);
                assert_ne!(
                    f.water_level_m()[i],
                    0.0,
                    "({row}, {col}) is sea over the basin"
                );
            }
        }
        assert!(
            inland_below > 50 && old_rule_sea > 50,
            "{inland_below} inland texels below sea level, {old_rule_sea} by the taps' neighbours"
        );
    }

    /// 2% beds: rapids along the whole river.
    fn steep_bed(a: f64) -> f64 {
        3000.0 - 0.02 * a
    }

    #[test]
    fn boulders_lie_in_rapids_and_agree_across_regions() {
        let (hydro, floor) = equator_river(150.0, steep_bed, 0.05);
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let a = LAT.dir(eq(405));
        let b = RegionFrame { center: a }.local_to_dir(100_000.0, 0.0);
        let ga = RegionGenerator::new(spec_at(a, 0.0, 1025, 33), &field, Some(&hydro));
        let gb = RegionGenerator::new(spec_at(b, 0.0, 1025, 33), &field, Some(&hydro));
        let half = REGION_SIZE_M / 2.0;
        for g in [&ga, &gb] {
            let rivers = g.rivers(FieldKind::Inner).unwrap();
            let texel = REGION_SIZE_M / 1024.0;
            assert!(g.boulders().len() > 500, "{} boulders", g.boulders().len());
            for bo in g.boulders() {
                let hit = rivers
                    .texel(RenderDir(bo.dir), 5000.0, texel)
                    .hit
                    .expect("in a valley");
                assert!(
                    hit.ribbon_m >= bo.radius_m - 1e-3,
                    "in the channel: {hit:?} {bo:?}"
                );
                let rapid = rivers.subpoints().iter().any(|s| {
                    s.rapid > 0.0
                        && s.dir.angle_between(bo.dir) * EARTH_RADIUS_M
                            <= SUBPOINT_M + f64::from(s.half_width_m)
                });
                assert!(rapid, "{bo:?} near a rapid");
                let t = g.sample_texel_in(FieldKind::Inner, RenderDir(bo.dir));
                assert_eq!(bo.base_m.to_bits(), t.h.to_bits(), "on the channel bed");
                assert!((0.0..=1.0).contains(&bo.wet));
                assert!(bo.base_m < t.water_level_m, "under the river: {bo:?} {t:?}");
            }
        }
        let in_square = |g: &RegionGenerator<_>, d: DVec3| {
            g.spec()
                .frame()
                .dir_to_local(RenderDir(d))
                .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half)
        };
        let key = |bo: &Boulder| (bo.seed, bo.dir.to_array().map(f64::to_bits));
        let shared = |g: &RegionGenerator<_>, other: &RegionGenerator<_>| {
            let mut v: Vec<Boulder> = g
                .boulders()
                .iter()
                .copied()
                .filter(|bo| in_square(other, bo.dir))
                .collect();
            v.sort_by_key(key);
            v
        };
        let (sa, sb) = (shared(&ga, &gb), shared(&gb, &ga));
        assert!(sa.len() > 300, "{} shared boulders", sa.len());
        assert_eq!(sa.len(), sb.len());
        for (x, y) in sa.iter().zip(&sb) {
            assert_eq!(
                x.dir.to_array().map(f64::to_bits),
                y.dir.to_array().map(f64::to_bits)
            );
            assert_eq!(
                (
                    [
                        x.base_m,
                        x.radius_m,
                        x.wet,
                        x.level_m,
                        x.flow_mps[0],
                        x.flow_mps[1]
                    ]
                    .map(f32::to_bits),
                    x.seed,
                ),
                (
                    [
                        y.base_m,
                        y.radius_m,
                        y.wet,
                        y.level_m,
                        y.flow_mps[0],
                        y.flow_mps[1]
                    ]
                    .map(f32::to_bits),
                    y.seed,
                )
            );
        }
        assert!(
            ga.boulders().len() > sa.len(),
            "the sets differ outside the overlap"
        );
    }

    /// The equator river of discharge `q` on a bed that makes it a full rapid (`full`, a 2.4%
    /// bed: `rapid` = 1) or a half one (1.3%: `rapid` ≈ 0.5).
    fn rapids(
        q: f32,
        full: bool,
    ) -> RegionGenerator<'static, FnField<impl Fn(RenderDir) -> f64 + Sync + Copy>> {
        let bed: fn(f64) -> f64 = if full {
            |a| 3600.0 - 0.024 * a
        } else {
            |a| 3000.0 - 0.013 * a
        };
        let (hydro, floor) = equator_river(q, bed, 0.05);
        let field = Box::leak(Box::new(FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        }));
        let hydro = Box::leak(Box::new(hydro));
        RegionGenerator::new(spec_at(LAT.dir(eq(405)), 0.0, 1025, 33), field, Some(hydro))
    }

    /// Two full rapids (3% beds) of discharge `q` 52 km apart on lines oblique to the lattice, so
    /// their courses kink at every node.
    fn kinked_rapids(
        q: f32,
    ) -> RegionGenerator<'static, FnField<impl Fn(RenderDir) -> f64 + Sync + Copy>> {
        let frame = RegionFrame {
            center: dir(20.0, 30.0),
        };
        let (hydro, floor) = rivers_along(
            CubeLattice { n: 900 },
            frame,
            &[-15_000.0, 37_000.0],
            q,
            0.03,
        );
        let field = Box::leak(Box::new(FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        }));
        let hydro = Box::leak(Box::new(hydro));
        let c = frame.local_to_dir(20_000.0, 0.0);
        RegionGenerator::new(spec_at(c, 0.0, 1025, 33), field, Some(hydro))
    }

    /// The generator's boulder clusters, each with its boulders inside the region as sized
    /// (before the drawn-water hold) and as held, rebuilt as the generator builds them (its
    /// centre's bed first); the held ones, in cluster order, are checked to be the generator's
    /// boulders.
    fn clusters_of<F: CoarseField>(
        g: &RegionGenerator<F>,
    ) -> Vec<(
        crate::generate::water::BoulderCluster,
        Vec<Boulder>,
        Vec<Boulder>,
    )> {
        use crate::generate::water::{
            BoulderBed, DrawnCache, DrawnLattices, boulder_clusters, hold_in_drawn_water,
            size_cluster,
        };
        let rivers = g.rivers(FieldKind::Inner).unwrap();
        let frame = g.spec().frame();
        let half = REGION_SIZE_M / 2.0;
        let texel_m = REGION_SIZE_M / f64::from(g.spec().inner_res - 1);
        let bed = |d: DVec3| {
            let t = g.sample_texel_in(FieldKind::Inner, RenderDir(d));
            BoulderBed {
                base_m: t.h,
                level_m: t.water_level_m,
                river: t.river,
            }
        };
        let inside = |b: &Boulder| {
            frame
                .dir_to_local(RenderDir(b.dir))
                .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half)
        };
        let mut held_all = Vec::new();
        let mut cache = DrawnCache::default();
        let out: Vec<_> = boulder_clusters(rivers, &frame.basis(), half)
            .into_iter()
            .map(|c| {
                let centre = bed(c.centre());
                let spread = c.spread_m(centre.depth_m());
                let dirs = c.member_dirs(spread);
                let beds: Vec<BoulderBed> = dirs.iter().map(|&d| bed(d)).collect();
                assert_eq!(beds[0], centre);
                let sized = size_cluster(&c, spread, &dirs, &beds);
                cache.start((c.river, c.k));
                let mut lattices = DrawnLattices::new(c.origin(), texel_m, &bed, &mut cache);
                let held = hold_in_drawn_water(
                    &mut lattices,
                    &c,
                    sized.iter().copied().zip(beds.iter().copied()).collect(),
                );
                let held: Vec<Boulder> = held.into_iter().filter(inside).collect();
                held_all.extend(held.iter().copied());
                (c, sized.into_iter().filter(inside).collect(), held)
            })
            .collect();
        // The fixtures' rapids run the whole square, so the cap may cut them.
        assert_eq!(
            held_all.len(),
            g.boulders().len() + g.boulders_dropped() as usize
        );
        assert_eq!(
            &held_all[..g.boulders().len()],
            g.boulders(),
            "the generator's boulders, in cluster order"
        );
        out
    }

    /// Every sub-segment's cluster count before thinning and its length (m), by `(river, k)`.
    fn subsegment_counts<F: CoarseField>(
        g: &RegionGenerator<F>,
    ) -> std::collections::BTreeMap<(u32, u32), (u32, f64)> {
        use crate::generate::water::subsegment_clusters;
        g.rivers(FieldKind::Inner)
            .unwrap()
            .sub_segments()
            .map(|(a, b)| {
                (
                    (a.river, a.k),
                    (subsegment_clusters(a, b), metres(a.dir, b.dir)),
                )
            })
            .collect()
    }

    /// The sub-segments whose rapid lies in `range` and whose boulders all fall in the square
    /// (both ends 20 km inside it): `(river, k) → rapid`.
    fn rapid_subsegments<F: CoarseField>(
        g: &RegionGenerator<F>,
        range: std::ops::RangeInclusive<f32>,
    ) -> std::collections::BTreeMap<(u32, u32), f32> {
        let frame = g.spec().frame();
        let inside = |d: DVec3| {
            frame
                .dir_to_local(RenderDir(d))
                .is_some_and(|(x, z)| x.abs().max(z.abs()) < REGION_SIZE_M / 2.0 - 20_000.0)
        };
        g.rivers(FieldKind::Inner)
            .unwrap()
            .sub_segments()
            .filter(|(a, b)| range.contains(&a.rapid) && inside(a.dir) && inside(b.dir))
            .map(|(a, _)| ((a.river, a.k), a.rapid))
            .collect()
    }

    fn metres(a: DVec3, b: DVec3) -> f64 {
        a.angle_between(b) * EARTH_RADIUS_M
    }

    /// Fix round 4: at `rapid` = 1 a 125 m river (Q 625) holds a cluster every 30–60 m along
    /// its channel, and each sub-segment the clusters its area calls for; a cluster holds 2–5
    /// boulders at `rapid` 1 (1–2 at 0.5) around its largest, within 3 cluster radii.
    #[test]
    fn rapids_hold_clustered_boulders() {
        use crate::generate::water::cluster_kept;
        use std::collections::BTreeMap;
        use timefly_core::hydrology::params::BOULDER_CLUSTER_REACH;
        for (full, range, members) in [(true, 0.999..=1.0, 2..=5), (false, 0.4..=0.6, 1..=2)] {
            let g = rapids(625.0, full);
            let subs = rapid_subsegments(&g, range.clone());
            assert!(subs.len() > 50, "full {full}: {} sub-segments", subs.len());
            let counts = subsegment_counts(&g);
            let mut by_sub: BTreeMap<(u32, u32), Vec<_>> = BTreeMap::new();
            for (c, boulders, _) in clusters_of(&g) {
                by_sub
                    .entry((c.river, c.k))
                    .or_default()
                    .push((c, boulders));
            }
            let (mut along_m, mut listed, mut several, mut spread) = (0.0, 0, 0, 0);
            let mut sizes = std::collections::BTreeSet::new();
            for &(river, k) in subs.keys() {
                let clusters = by_sub.get(&(river, k)).map(Vec::as_slice).unwrap_or(&[]);
                let (n, length_m) = counts[&(river, k)];
                let kept: Vec<u32> = (0..n).filter(|&c| cluster_kept(river, k, c)).collect();
                let indices: Vec<u32> = clusters.iter().map(|(c, _)| c.index).collect();
                assert_eq!(
                    indices, kept,
                    "({river}, {k}): {n} clusters before thinning"
                );
                along_m += length_m;
                listed += kept.len();
                for (c, boulders) in clusters {
                    assert_eq!(boulders.len(), c.members.len());
                    assert!(
                        members.contains(&boulders.len()),
                        "{} members",
                        boulders.len()
                    );
                    sizes.insert(boulders.len());
                    let centre = boulders[0];
                    assert_eq!(centre.dir, c.centre(), "the centre comes first");
                    let big = f64::from(centre.radius_m);
                    for b in boulders {
                        assert!(b.radius_m <= centre.radius_m, "the largest at the centre");
                        let d = metres(b.dir, centre.dir);
                        assert!(
                            d <= BOULDER_CLUSTER_REACH * big * (1.0 + 1e-6) + 1e-3,
                            "a member {d} m from its centre, radius {big} m"
                        );
                    }
                    if boulders.len() > 1 {
                        several += 1;
                        spread += usize::from(
                            boulders[1..]
                                .iter()
                                .any(|b| metres(b.dir, centre.dir) > big),
                        );
                    }
                }
            }
            // Members spread around the centre (a two-rock cluster's one member may be clamped
            // to the channel or lie within a centre grown to break the deepest water).
            assert!(spread * 10 >= several * 8, "{spread} of {several} spread");
            let spacing = along_m / listed as f64;
            println!("full {full}: a cluster every {spacing:.1} m, sizes {sizes:?}");
            assert_eq!(sizes.len(), members.count(), "every size occurs");
            if full {
                assert!(
                    (30.0..=60.0).contains(&spacing),
                    "a cluster every {spacing} m"
                );
            }
        }
    }

    /// At `rapid` = 1 at least a third of the rocks that ship break the surface (fix round 4,
    /// Important 2 of the rounds 2–3 re-review: judged after the drawn-water fitting, which can
    /// slide a breaker into deeper water or shrink it), wherever the cap lets them (water up to
    /// `2 × cap − BOULDER_BREAK_M[1]` deep over the cluster's beds); and few breakers ship under
    /// the water.
    #[test]
    fn a_third_of_a_full_rapids_rocks_break_the_surface() {
        use timefly_core::hydrology::params::BOULDER_BREAK_M;
        // A 125 m river and a 200 m one, each on a course that kinks at every node, where the
        // fitting moves rocks most. The detail noise under the channel makes the water at the
        // beds deeper than the channel's own depth, up to tens of metres.
        for q in [625.0, 1_600.0] {
            let g = kinked_rapids(q);
            let full = rapid_subsegments(&g, 0.999..=1.0);
            assert!(full.len() > 50, "q {q}: {} full sub-segments", full.len());
            let (mut checked, mut too_deep, mut shipped, mut breaking) = (0, 0, 0, 0);
            let (mut breakers, mut sunk) = (0, 0);
            for (c, sized, held) in clusters_of(&g) {
                if !full.contains_key(&(c.river, c.k)) || sized.len() != c.members.len() {
                    continue;
                }
                let deepest = sized
                    .iter()
                    .map(|b| f64::from(b.level_m - b.base_m))
                    .fold(0.0, f64::max);
                if deepest > 2.0 * c.cap_m - BOULDER_BREAK_M[1] {
                    too_deep += 1;
                    continue;
                }
                checked += 1;
                for b in &held {
                    let t = g.sample_texel_in(FieldKind::Inner, RenderDir(b.dir));
                    assert_eq!(b.level_m.to_bits(), t.water_level_m.to_bits());
                    assert_eq!(b.base_m.to_bits(), t.h.to_bits(), "re-seated on its bed");
                    shipped += 1;
                    breaking += usize::from(b.top_m() > b.level_m);
                    let m = c.members.iter().zip(&sized).find(|(_, s)| s.seed == b.seed);
                    if m.is_some_and(|(m, _)| m.rise_m.is_some()) {
                        breakers += 1;
                        sunk += usize::from(b.top_m() <= b.level_m);
                    }
                }
            }
            println!(
                "q {q}: {checked} clusters checked, {too_deep} in water too deep; {breaking} of \
                 {shipped} shipped rocks break; {sunk} of {breakers} breakers ship under"
            );
            assert!(
                checked > 100 && shipped > 300,
                "{checked} clusters, {shipped} rocks"
            );
            assert!(too_deep * 10 < checked, "{too_deep} too deep of {checked}");
            assert!(
                3 * breaking >= shipped,
                "q {q}: {breaking} of {shipped} break the surface"
            );
            assert!(sunk * 100 < breakers, "{sunk} of {breakers} breakers sunk");
        }
    }

    #[test]
    fn clustered_boulders_stay_in_the_channel() {
        // A narrow river (22 m: clusters wider than the channel are clamped), a mid one and a
        // wide one, at a full and a half rapid.
        for (q, full) in [(20.0, true), (150.0, false), (150.0, true), (2_000.0, true)] {
            let g = rapids(q, full);
            let rivers = g.rivers(FieldKind::Inner).unwrap();
            let texel = REGION_SIZE_M / 1024.0;
            assert!(
                g.boulders().len() > 500,
                "q {q}: {} boulders",
                g.boulders().len()
            );
            for bo in g.boulders() {
                let hit = rivers
                    .texel(RenderDir(bo.dir), 5000.0, texel)
                    .hit
                    .expect("in a valley");
                assert!(
                    hit.ribbon_m >= bo.radius_m - 1e-3,
                    "q {q}: wholly in the channel: {hit:?} {bo:?}"
                );
                assert!(bo.radius_m <= hit.half_width_m / 2.0 + 1e-3, "{bo:?}");
                let t = g.sample_texel_in(FieldKind::Inner, RenderDir(bo.dir));
                assert_eq!(bo.base_m.to_bits(), t.h.to_bits(), "on the channel bed");
                assert!(bo.base_m < t.water_level_m, "under the river: {bo:?} {t:?}");
            }
        }
    }

    #[test]
    fn foam_sites_mark_rocks_at_the_surface() {
        use timefly_core::hydrology::params::FOAM_SITE_DEPTH_M;
        let g = rapids(150.0, false);
        let sites: Vec<FoamSite> = foam_sites(g.boulders()).collect();
        let (mut deep, mut breaking) = (0, 0);
        let mut it = sites.iter();
        for b in g.boulders() {
            let at_surface = b.base_m < b.level_m && b.top_m() >= b.level_m - FOAM_SITE_DEPTH_M;
            deep += usize::from(!at_surface);
            if !at_surface {
                assert_eq!(b.foam_site(), None);
                continue;
            }
            breaking += usize::from(b.top_m() > b.level_m);
            let s = it.next().expect("a site per rock at the surface");
            assert_eq!(
                (s.dir, s.seed, s.radius_m, s.top_m),
                (b.dir, b.seed, b.radius_m, b.top_m())
            );
            // Its level and flow are the water's at its boulder.
            let t = g.sample_texel_in(FieldKind::Inner, RenderDir(b.dir));
            assert_eq!(s.level_m.to_bits(), t.water_level_m.to_bits());
            let [_, east, north, _] = decode_river(t.river);
            assert_eq!(s.flow_mps, [east, north]);
            // The river runs east along the equator, at rapids speed.
            let speed = east.hypot(north);
            assert!(speed >= 3.0, "{s:?}");
            assert!(east > 0.9 * speed, "downstream is east: {s:?}");
        }
        assert!(it.next().is_none());
        assert!(
            sites.len() > 200 && breaking > 100 && deep > 100,
            "{} sites, {breaking} breaking, {deep} deep",
            sites.len()
        );
    }

    /// Every stored quantity's bits, boulders included.
    type AllBits = (GridBits, Vec<u32>, Vec<[u16; 4]>, Vec<u32>, Vec<Boulder>);

    fn all_bits(grid: &RegionGrid) -> AllBits {
        let levels = grid
            .inner
            .water_level_m()
            .iter()
            .chain(grid.apron.water_level_m())
            .map(|x| x.to_bits())
            .collect();
        let rivers = grid
            .inner
            .river()
            .iter()
            .chain(grid.apron.river())
            .copied()
            .collect();
        let boulder_bits = grid
            .boulders
            .iter()
            .flat_map(|b| {
                [
                    b.base_m.to_bits(),
                    b.radius_m.to_bits(),
                    b.seed,
                    b.wet.to_bits(),
                    b.level_m.to_bits(),
                    b.flow_mps[0].to_bits(),
                    b.flow_mps[1].to_bits(),
                ]
            })
            .collect();
        (
            bits(grid),
            levels,
            rivers,
            boulder_bits,
            grid.boulders.clone(),
        )
    }

    #[test]
    fn prep_in_steps_matches_new_with_a_pass() {
        let (hydro, floor) = equator_river(150.0, steep_bed, 0.05);
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(LAT.dir(eq(405)), 0.0, 65, 17);
        let generator = RegionGenerator::new(spec, &field, Some(&hydro));
        // The generator's boulders (at 4.7 km texels the drawn water holds none of them).
        assert!(!generator.boulders().is_empty(), "boulders");
        let whole = all_bits(&generator.finish());
        assert!(whole.2.iter().any(|&r| r != RIVER_NONE), "river texels");
        for max_nodes in [1, 97, 4096, u32::MAX] {
            let mut prep = RegionPrep::new(spec, &field, Some(&hydro), None);
            let mut steps = 0u64;
            loop {
                let before = prep.units_done();
                let done = prep.step(max_nodes);
                steps += 1;
                assert!(prep.units_done() - before <= u64::from(max_nodes));
                if done {
                    break;
                }
            }
            assert!(prep.step(max_nodes), "stays done");
            assert_eq!(
                all_bits(&prep.finish().finish()),
                whole,
                "steps of {max_nodes} ({steps} steps)"
            );
        }
        let mut prep = RegionPrep::new(spec, &field, Some(&hydro), None);
        prep.step(5000);
        assert_eq!(all_bits(&prep.finish().finish()), whole);
    }

    /// What the player is told moves on with every step, and counts through the headwaters.
    #[test]
    fn the_rivers_are_counted_while_their_headwaters_are_traced() {
        use timefly_core::work::Doing;
        let (hydro, floor) = equator_river(150.0, steep_bed, 0.05);
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(LAT.dir(eq(382)), 0.0, 65, 17);
        let told = |hydro| {
            let mut prep = RegionPrep::new(spec, &field, hydro, None);
            let mut told = vec![prep.doing()];
            while !prep.step(16) {
                told.push(prep.doing());
            }
            assert!(told.is_sorted(), "{told:?}");
            told.dedup();
            told
        };
        let with_rivers = told(Some(&hydro));
        assert_eq!(with_rivers[..2], [Step::Hills.into(), Step::Valleys.into()]);
        for percent in [1, 20, 40, 60, 80, TRACED_PERCENT] {
            assert!(
                with_rivers.contains(&Doing::counted(Step::Valleys, percent, 100)),
                "{percent}: {with_rivers:?}"
            );
        }
        // Without a pass there is next to nothing to do.
        assert_eq!(told(None), [Step::Hills.into(), Step::Valleys.into()]);
    }

    /// Plans `prep` and fills it through [`RegionPrep::fill_runs`], sampling the runs last first
    /// (as parallel workers might finish) and adding them in order.
    fn fill_by_runs<F: CoarseField>(prep: &mut RegionPrep<'_, F>, chunk: usize) {
        while prep.stage() == PrepStage::Plan {
            prep.step(u32::MAX);
        }
        assert_eq!(prep.stage(), PrepStage::Fill);
        let runs = prep.fill_runs(chunk);
        assert!(runs.len() > 1, "{} runs", runs.len());
        let sampler = prep.fill_sampler();
        let mut filled: Vec<_> = runs.iter().rev().map(|r| sampler.sample(r)).collect();
        filled.reverse();
        for f in filled {
            prep.add_fill(f);
        }
        assert_eq!(prep.stage(), PrepStage::Lakes);
        assert!(prep.fill_runs(chunk).is_empty());
    }

    #[test]
    fn a_fill_in_runs_or_handed_over_matches_one_in_steps() {
        let (hydro, floor) = equator_river(150.0, steep_bed, 0.05);
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(LAT.dir(eq(405)), 0.0, 65, 17);
        let whole = all_bits(&RegionGenerator::new(spec, &field, Some(&hydro)).finish());
        for chunk in [1, 37, 1 << 20] {
            let mut prep = RegionPrep::new(spec, &field, Some(&hydro), None);
            fill_by_runs(&mut prep, chunk);
            assert_eq!(all_bits(&prep.finish().finish()), whole, "runs of {chunk}");
        }
        // Filled without the pass (as the job does while the era's pass runs), then handed to
        // the prep that has it.
        let mut early = RegionPrep::new(spec, &field, None, None);
        fill_by_runs(&mut early, 97);
        let filled = early.into_filled().expect("filled");
        let prep = RegionPrep::new(spec, &field, Some(&hydro), None).with_filled(filled);
        assert_eq!(prep.stage(), PrepStage::Lakes);
        assert_eq!(all_bits(&prep.finish().finish()), whole, "handed over");
        // Another region's lattices are not taken up, nor is an unfilled prep handed over.
        let mut other = RegionPrep::new(spec_at(LAT.dir(eq(407)), 0.0, 65, 17), &field, None, None);
        fill_by_runs(&mut other, 1 << 20);
        let prep = RegionPrep::new(spec, &field, Some(&hydro), None)
            .with_filled(other.into_filled().expect("filled"));
        assert_eq!(prep.stage(), PrepStage::Plan);
        assert_eq!(all_bits(&prep.finish().finish()), whole, "kept its own");
        assert!(
            RegionPrep::new(spec, &field, None, None)
                .into_filled()
                .is_none()
        );
    }

    #[test]
    fn rows_carry_the_water_fields_in_any_order() {
        let (hydro, floor) = equator_river(150.0, steep_bed, 0.05);
        let field = FnField {
            f: floor,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(LAT.dir(eq(405)), 0.0, 65, 17);
        let g = RegionGenerator::new(spec, &field, Some(&hydro));
        let whole = all_bits(&RegionGenerator::new(spec, &field, Some(&hydro)).finish());
        let late = g.rows(FieldKind::Inner, 40..65);
        let early = g.rows(FieldKind::Inner, 0..40);
        let apron = vec![
            g.rows(FieldKind::Apron, 0..9),
            g.rows(FieldKind::Apron, 9..17),
        ];
        assert_eq!(all_bits(&g.assemble(vec![early, late], apron)), whole);
    }

    /// Counts the field's samples, delegating everything.
    struct Counting<'f, F: CoarseField> {
        inner: &'f F,
        tiles: std::sync::atomic::AtomicU64,
        overview: std::sync::atomic::AtomicU64,
    }

    impl<'f, F: CoarseField> Counting<'f, F> {
        fn new(inner: &'f F) -> Self {
            Counting {
                inner,
                tiles: Default::default(),
                overview: Default::default(),
            }
        }

        fn counts(&self) -> (u64, u64) {
            use std::sync::atomic::Ordering::Relaxed;
            (self.tiles.load(Relaxed), self.overview.load(Relaxed))
        }
    }

    impl<F: CoarseField> CoarseField for Counting<'_, F> {
        fn sample(&self, d: RenderDir) -> timefly_core::region::coarse::CoarseSample {
            self.tiles
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.inner.sample(d)
        }

        fn sample_overview(&self, d: RenderDir) -> timefly_core::region::coarse::CoarseSample {
            self.overview
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.inner.sample_overview(d)
        }

        fn source_spacing_m(&self) -> f64 {
            self.inner.source_spacing_m()
        }

        fn paleolat(&self, d: RenderDir) -> f64 {
            self.inner.paleolat(d)
        }

        fn lattice_key(
            &self,
            d: RenderDir,
            nearest: timefly_core::region::coarse::KeyKind,
        ) -> timefly_core::region::coarse::LatticeKey {
            self.inner.lattice_key(d, nearest)
        }
    }

    /// Rows of both fields across `threads` scoped threads in 16-row blocks (as
    /// `generate_parallel` does on the task pool); seconds.
    fn rows_parallel<F: CoarseField>(g: &RegionGenerator<F>, threads: usize) -> f64 {
        let t = std::time::Instant::now();
        let mut blocks: Vec<(FieldKind, std::ops::Range<u32>)> = Vec::new();
        for kind in [FieldKind::Inner, FieldKind::Apron] {
            let rows = g.rows_in(kind);
            for b in 0..rows.div_ceil(16) {
                blocks.push((kind, b * 16..((b + 1) * 16).min(rows)));
            }
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((kind, range)) = blocks.get(i).cloned() else {
                            break;
                        };
                        std::hint::black_box(g.rows(kind, range));
                    }
                });
            }
        });
        t.elapsed().as_secs_f64()
    }

    /// The generation time and memory rivers add on Task 5's river-dense region (the wet
    /// continent at n = 900, the densest 300 km square). Run with
    /// `cargo test --release -p timefly_worldgen --lib water_generation_timing -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing; run in release"]
    fn water_generation_timing() {
        use crate::generate::rivers::river_read_reach_m;
        use std::time::Instant;
        use timefly_core::hydrology::params::HYDRO_RECENT_N;
        let c0 = DVec3::X;
        let f = move |d: RenderDir| {
            continent(c0, d) + 40.0 * (d.0.y * 3000.0).sin() * (d.0.z * 2100.0).cos()
        };
        let t = Instant::now();
        let hydro = pass_over(HYDRO_RECENT_N, f);
        println!(
            "pass {:.2} s, {} river nodes",
            t.elapsed().as_secs_f64(),
            hydro.rivers.nodes().len()
        );
        let centre = densest_rivers(&hydro, RIVER_MIN_DISCHARGE_M3S as f32);
        let base = FnField {
            f,
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let spec = spec_at(centre, 0.0, 1025, 513);
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        for run in 0..2 {
            println!("--- run {run}");
            let mut rows_single = [0.0; 2];
            let mut rows_par = [0.0; 2];
            let mut prep_s = [0.0; 2];
            let mut samples = [(0u64, 0u64); 2];
            let mut bytes = [0usize; 2];
            for (k, hydro) in [None, Some(&hydro)].into_iter().enumerate() {
                let field = Counting::new(&base);
                let t = Instant::now();
                let g = RegionGenerator::new(spec, &field, hydro);
                prep_s[k] = t.elapsed().as_secs_f64();
                samples[k] = field.counts();
                let t = Instant::now();
                let inner = g.rows(FieldKind::Inner, 0..1025);
                let apron = g.rows(FieldKind::Apron, 0..513);
                rows_single[k] = t.elapsed().as_secs_f64();
                rows_par[k] = rows_parallel(&g, threads);
                let grid = g.assemble(vec![inner], vec![apron]);
                bytes[k] = grid.bytes();
                if let Some(h) = hydro {
                    let (ri, ra) = (
                        g.rivers(FieldKind::Inner).unwrap(),
                        g.rivers(FieldKind::Apron).unwrap(),
                    );
                    let river_texels = grid
                        .inner
                        .river()
                        .iter()
                        .filter(|&&r| r != RIVER_NONE)
                        .count();
                    let apron_river = grid
                        .apron
                        .river()
                        .iter()
                        .filter(|&&r| r != RIVER_NONE)
                        .count();
                    println!(
                        "rivers: inner {} sub-points ({:.1} MiB), apron {} sub-points ({:.1} MiB); \
                         {} boulders ({} dropped); river texels inner {river_texels}, apron {apron_river}; \
                         working bytes {:.1} MiB; pass {:.1} MiB",
                        ri.subpoints().len(),
                        ri.bytes() as f64 / 1048576.0,
                        ra.subpoints().len(),
                        ra.bytes() as f64 / 1048576.0,
                        grid.boulders.len(),
                        g.boulders_dropped(),
                        g.working_bytes() as f64 / 1048576.0,
                        h.bytes() as f64 / 1048576.0,
                    );
                }
            }
            println!(
                "prep: {:.1} ms -> {:.1} ms (+{:.1}); rows single-threaded {:.1} -> {:.1} ms (+{:.1}); \
                 rows on {threads} threads {:.1} -> {:.1} ms (+{:.1})",
                prep_s[0] * 1e3,
                prep_s[1] * 1e3,
                (prep_s[1] - prep_s[0]) * 1e3,
                rows_single[0] * 1e3,
                rows_single[1] * 1e3,
                (rows_single[1] - rows_single[0]) * 1e3,
                rows_par[0] * 1e3,
                rows_par[1] * 1e3,
                (rows_par[1] - rows_par[0]) * 1e3,
            );
            println!(
                "field samples (tiles, overview): {:?} -> {:?}: on demand +{} tile-level, +{} overview-level",
                samples[0],
                samples[1],
                samples[1].0 - samples[0].0,
                samples[1].1 - samples[0].1
            );
            println!(
                "RegionGrid::bytes {} -> {} ({:.2} -> {:.2} MiB)",
                bytes[0],
                bytes[1],
                bytes[0] as f64 / 1048576.0,
                bytes[1] as f64 / 1048576.0
            );
        }
        // The web: RegionPrep stepped at WEB_PREP_STEP (256) units; the slowest step with rivers.
        for budget in [64u32, 256, 1024] {
            for (label, h) in [("no pass", None), ("pass", Some(&hydro))] {
                let mut prep = RegionPrep::new(spec, &base, h, None);
                let (mut worst, mut steps, mut total) = (0.0f64, 0u32, 0.0f64);
                loop {
                    let t = Instant::now();
                    let done = prep.step(budget);
                    let dt = t.elapsed().as_secs_f64();
                    total += dt;
                    steps += 1;
                    if done {
                        break;
                    }
                    worst = worst.max(dt);
                }
                println!(
                    "step({budget}) {label}: {steps} steps, total {:.1} ms, slowest {:.2} ms (before the final transform)",
                    total * 1e3,
                    worst * 1e3
                );
            }
        }
        // Task 5's centreline geometry here: long sub-segments and sharp turns.
        {
            let g = RegionGenerator::new(spec, &base, Some(&hydro));
            let subs: Vec<(DVec3, DVec3, u32)> = g
                .rivers(FieldKind::Inner)
                .unwrap()
                .sub_segments()
                .map(|(a, b)| (a.dir, b.dir, a.river))
                .collect();
            let len = |a: DVec3, b: DVec3| a.angle_between(b) * EARTH_RADIUS_M;
            let long = subs
                .iter()
                .filter(|s| len(s.0, s.1) > 2.0 * SUBPOINT_M)
                .count();
            // Rivers at least 182 m wide meander (λ = 11 w ≥ 2 km).
            let meandering = g
                .rivers(FieldKind::Inner)
                .unwrap()
                .sub_segments()
                .filter(|(a, b)| len(a.dir, b.dir) > 2.0 * SUBPOINT_M && a.half_width_m >= 91.0)
                .count();
            // Where along their segments the long sub-segments sit.
            {
                let rr = g.rivers(FieldKind::Inner).unwrap();
                let mut max_k: std::collections::HashMap<u32, u32> = Default::default();
                for sp in rr.subpoints() {
                    let e = max_k.entry(sp.river).or_insert(0);
                    *e = (*e).max(sp.k);
                }
                let (mut near_start, mut near_end, mut middle, mut jumps) = (0, 0, 0, 0);
                let mut longest_by = [0.0f64; 3];
                for (a, b) in rr.sub_segments() {
                    if len(a.dir, b.dir) <= 2.0 * SUBPOINT_M {
                        continue;
                    }
                    let l = len(a.dir, b.dir);
                    if a.k <= 3 {
                        near_start += 1;
                        longest_by[0] = longest_by[0].max(l);
                    } else if a.k + 3 >= max_k[&a.river] {
                        near_end += 1;
                        longest_by[1] = longest_by[1].max(l);
                    } else {
                        middle += 1;
                        longest_by[2] = longest_by[2].max(l);
                    }
                    // A middle leg that crosses the chord: the minimum switched sides.
                    let n = &hydro.rivers.nodes()[a.river as usize];
                    let (c0, c1) = (
                        hydro.lattice.dir(n.node).0,
                        hydro
                            .lattice
                            .dir(match n.down {
                                timefly_core::hydrology::Down::River(j) => {
                                    hydro.rivers.nodes()[j as usize].node
                                }
                                timefly_core::hydrology::Down::Ocean(v)
                                | timefly_core::hydrology::Down::Lake(_, v)
                                | timefly_core::hydrology::Down::Ice(v)
                                | timefly_core::hydrology::Down::Sink(v) => v,
                            })
                            .0,
                    );
                    let nrm = c0.cross(c1).normalize();
                    jumps += usize::from(a.dir.dot(nrm).signum() != b.dir.dot(nrm).signum());
                }
                println!(
                    "long legs: {near_start} within 3 sub-points of a start, {near_end} of an end, \
                     {middle} mid-segment (longest {:.0} / {:.0} / {:.0} m); {jumps} cross the \
                     coarse line",
                    longest_by[0], longest_by[1], longest_by[2]
                );
            }
            let over = subs
                .iter()
                .filter(|s| len(s.0, s.1) > 1.5 * SUBPOINT_M)
                .count();
            println!(
                "long sub-segments on meandering rivers: {meandering} of {long}; longer than 1.5 \
                 sub-points: {over}"
            );
            let longest = subs.iter().map(|s| len(s.0, s.1)).fold(0.0, f64::max);
            let mut hairpins = 0;
            for w in subs.windows(2) {
                if w[0].1 == w[1].0 {
                    let q = w[0].1;
                    let t0 = (q - w[0].0) - q * q.dot(q - w[0].0);
                    let t1 = (w[1].1 - q) - q * q.dot(w[1].1 - q);
                    hairpins += usize::from(t0.angle_between(t1).to_degrees() > 150.0);
                }
            }
            println!(
                "centrelines: {} sub-segments, {long} longer than 2 sub-points (longest {longest:.0} m), \
                 {hairpins} turns over 150 degrees within a segment",
                subs.len()
            );
        }
        // The gathers (one unit each, no terrain reads).
        for (label, half, sub, q) in [
            (
                "inner",
                REGION_SIZE_M / 2.0,
                SUBPOINT_M,
                RIVER_MIN_DISCHARGE_M3S,
            ),
            (
                "apron",
                APRON_SIZE_M / 2.0,
                SUBPOINT_M.max(APRON_SIZE_M / 1024.0),
                timefly_core::hydrology::params::APRON_RIVER_MIN_DISCHARGE_M3S,
            ),
        ] {
            let t = Instant::now();
            let b =
                super::super::rivers::RiverBuilder::new(&hydro, &spec.frame(), half, sub, q as f32);
            println!("{label} gather {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
            drop(b);
        }
        // Widening the inner lattice's precomputed square by the river reads' reach.
        let g = RegionGenerator::new(spec, &base, None);
        let inner = &g.lattices[g.layers[0].lattice];
        let reach = river_read_reach_m(&hydro.lattice, SUBPOINT_M);
        let nodes_of = |half: f64| {
            let mut l = lattice::Lattice::new(
                inner.n,
                timefly_core::region::tiles::SourceLevel::Tiles,
                half,
            );
            while !l.planned() {
                l.plan(&spec.frame().basis(), u32::MAX);
            }
            l.blocks
                .iter()
                .flatten()
                .map(|b| u64::from(b.w) * u64::from(b.h))
                .sum::<u64>()
        };
        let half = REGION_SIZE_M / 2.0
            + 1852.0 / 2.0
            + 2.0 * (1852.0f64 / 4.0).max(REGION_SIZE_M / 1024.0);
        let (now, wide) = (nodes_of(half), nodes_of(half + reach));
        println!(
            "inner lattice: half {:.0} m, {now} nodes ({:.1} MiB); widened by {reach:.0} m: {wide} nodes ({:.1} MiB), +{} nodes",
            half,
            now as f64 * 8.0 / 1048576.0,
            wide as f64 * 8.0 / 1048576.0,
            wide - now
        );
    }

    // ---- Lake walls (Task 8b). ----

    /// A lake on a tilted plane: footprint = the n = 300 lattice's nodes within `radius_m` of a
    /// point `offset` (east, north m) from the region's centre, at `rise_m` over the plane there.
    #[derive(Copy, Clone, Debug)]
    struct TiltedLake {
        offset: (f64, f64),
        radius_m: f64,
        rise_m: f64,
        slope: f64,
        bearing: f64,
        data: bool,
    }

    /// The region (inner and apron at 129 x 129) over a tilted lake: `(grid, the lake's level
    /// as drawn (`None` where the fine check found no lake), the same region without the pass,
    /// the lake's fit)`.
    fn tilted_lake_region(t: TiltedLake) -> (RegionGrid, Option<f32>, RegionGrid, LakeFit) {
        use timefly_core::hydrology::{Lake, LakeKind};
        let centre = dir(12.0, 21.0);
        let frame = RegionFrame { center: centre };
        let (north, east) = frame.north_east();
        let (c, s) = (t.bearing.cos(), t.bearing.sin());
        let plane = move |d: RenderDir| {
            let p = d.0.normalize();
            let (x, z) = (p.dot(east) * EARTH_RADIUS_M, p.dot(north) * EARTH_RADIUS_M);
            900.0 + t.slope * (x * c + z * s)
        };
        let middle = frame.local_to_dir(t.offset.0, -t.offset.1);
        let level = (plane(middle) + t.rise_m) as f32;
        let lattice = CubeLattice { n: 300 };
        let nodes: Vec<(u32, u16)> = (0..lattice.len())
            .filter(|&v| lattice.dir(v).0.angle_between(middle.0) * EARTH_RADIUS_M < t.radius_m)
            .map(|v| (v, 0))
            .collect();
        assert!(!nodes.is_empty(), "{t:?}");
        let lake = Lake {
            level_m: level,
            spill_m: level,
            kind: if t.data {
                LakeKind::Data
            } else {
                LakeKind::Open
            },
            inflow_m3s: 100.0,
            evaporation_m3s: 10.0,
            outflow_m3s: 90.0,
            area_km2: 1000.0,
            exit: nodes[0].0,
            surplus_m3s: 0.0,
        };
        let hydro = river_hydro(lattice, &[], vec![lake]).with_lake_nodes(&nodes);
        let field = FnField {
            f: plane,
            spacing_m: 1852.0,
            koppen: Some(8),
        };
        let spec = spec_at(centre, 0.0, 129, 129);
        let g = RegionGenerator::new(spec, &field, Some(&hydro));
        // A mapped lake is never checked: it is drawn as planned.
        let fit = match g.lake_fits() {
            [] => LakeFit::Held,
            [(0, fit)] => *fit,
            other => panic!("one lake, fits {other:?}"),
        };
        let grid = g.finish();
        let bare = RegionGenerator::new(spec, &field, None).finish();
        (grid, fit.level_m(level), bare, fit)
    }

    /// Lake texels (water at `level`, standing over their ground) with a 4-neighbour that is dry
    /// with ground below `level − 0.5 m`, over both fields, as `(field, row, col)`; and how many
    /// lake texels and texels whose ground the pass raised above the bare region's there are.
    ///
    /// The level alone does not name a lake texel: a dry texel stores its ground less
    /// `NO_WATER_DROP_M`, which can equal the level to the bit (2026-12-08, CI: an apron texel
    /// 1,500 km from a 36 km lake, ground 1170.5248 m, the lake at 1106.5248 m). Water standing
    /// over the ground does, since a dry texel's ground is above its stored level. A texel in
    /// the lake's reach whose ground is above the level draws no water either, and neither does
    /// the blend between it and a dry neighbour (both thicknesses are negative): no wall.
    fn lake_walls(
        grid: &RegionGrid,
        level: Option<f32>,
        bare: &RegionGrid,
    ) -> (Vec<(u8, u32, u32)>, usize, usize) {
        let level = level.unwrap_or(f32::NAN);
        let (mut walls, mut lake, mut raised) = (Vec::new(), 0, 0);
        for (k, (f, b)) in [(&grid.inner, &bare.inner), (&grid.apron, &bare.apron)]
            .into_iter()
            .enumerate()
        {
            let n = f.res();
            let at = |r: u32, c: u32| (r * n + c) as usize;
            for r in 0..n {
                for c in 0..n {
                    let i = at(r, c);
                    raised += usize::from(f.elevation_m()[i] > b.elevation_m()[i] + 0.25);
                    if f.water_level_m()[i] != level || level <= f.elevation_m()[i] {
                        continue;
                    }
                    lake += 1;
                    let near = [
                        (r.wrapping_sub(1), c),
                        (r + 1, c),
                        (r, c.wrapping_sub(1)),
                        (r, c + 1),
                    ];
                    for (rr, cc) in near.into_iter().filter(|&(rr, cc)| rr < n && cc < n) {
                        let j = at(rr, cc);
                        let h = f.elevation_m()[j];
                        let dry = f.water_level_m()[j] == h - NO_WATER_DROP_M as f32;
                        if dry && h < level - 0.5 {
                            walls.push((k as u8, r, c));
                        }
                    }
                }
            }
        }
        (walls, lake, raised)
    }

    /// A dry texel whose marker (its ground less `NO_WATER_DROP_M`) equals the lake's level is
    /// dry ground, not lake water, so lower dry ground beside it is no wall. The property test
    /// below drew one by chance on CI (2026-12-08); here it is planted in the apron's corner,
    /// 1,700 km from the lake.
    #[test]
    fn a_dry_texel_whose_marker_equals_the_level_is_no_lake_texel() {
        let t = TiltedLake {
            offset: (-20_000.0, 7_000.0),
            radius_m: 60_000.0,
            rise_m: 120.0,
            slope: 0.003,
            bearing: 0.2,
            data: true,
        };
        let (mut grid, level, bare, _) = tilted_lake_region(t);
        let level = level.expect("a mapped lake is drawn as planned");
        let (walls, lake, _) = lake_walls(&grid, Some(level), &bare);
        assert!(
            walls.is_empty() && lake > 500,
            "{lake} lake texels, {walls:?}"
        );
        let drop = NO_WATER_DROP_M as f32;
        let f = &mut grid.apron;
        assert!(f.water_level_m()[0] != level && f.water_level_m()[1] != level);
        // The corner texel: ground `drop` above the level, so its dry marker is the level.
        (f.elevation_m_mut()[0], f.water_level_m_mut()[0]) = (level + drop, level);
        // Its neighbour: dry ground 10 m below the level.
        (f.elevation_m_mut()[1], f.water_level_m_mut()[1]) = (level - 10.0, level - 10.0 - drop);
        let (walls, planted, _) = lake_walls(&grid, Some(level), &bare);
        assert_eq!((walls, planted), (vec![], lake));
    }

    #[test]
    fn a_lake_edge_over_lower_ground_is_dammed() {
        // 3 m per km toward the east: the lake's east reach ends 100+ m above the ground. A
        // mapped lake keeps its level whatever the fine ground says, so its dam holds it.
        let t = TiltedLake {
            offset: (-20_000.0, 7_000.0),
            radius_m: 60_000.0,
            rise_m: 120.0,
            slope: 0.003,
            bearing: 0.2,
            data: true,
        };
        let (grid, level, bare, fit) = tilted_lake_region(t);
        assert_eq!(fit, LakeFit::Held);
        let (walls, lake, raised) = lake_walls(&grid, level, &bare);
        println!("{lake} lake texels, {raised} raised, {} walls", walls.len());
        assert!(lake > 500, "{lake} lake texels");
        // The hazard: ground below the level beyond the lake's reach, so the dam engages.
        assert!(raised > 20, "{raised} texels raised");
        assert!(
            walls.is_empty(),
            "walls at {:?}",
            &walls[..walls.len().min(10)]
        );
    }

    /// Water-fit Task 3: the same lake by the water balance on the tilted plane. Its basin
    /// drains down the slope inside its own domain, so the fine check lowers it to where it
    /// leaves (or finds no lake at all), and no water stands at the planned level.
    #[test]
    fn a_balance_lake_on_a_tilted_plain_drains() {
        let t = TiltedLake {
            offset: (-20_000.0, 7_000.0),
            radius_m: 60_000.0,
            rise_m: 120.0,
            slope: 0.003,
            bearing: 0.2,
            data: false,
        };
        let (grid, level, bare, fit) = tilted_lake_region(t);
        let planned = tilted_lake_region(TiltedLake { data: true, ..t })
            .1
            .unwrap();
        println!("{fit:?}, planned {planned}");
        assert!(
            matches!(fit, LakeFit::Dry(_)) || level.is_some_and(|l| l < planned - 50.0),
            "{fit:?} against {planned}"
        );
        let standing = [&grid.inner, &grid.apron]
            .iter()
            .flat_map(|f| f.water_level_m().iter())
            .filter(|&&w| w == planned)
            .count();
        assert_eq!(standing, 0, "texels at the planned level");
        let (walls, _, _) = lake_walls(&grid, level, &bare);
        assert!(
            walls.is_empty(),
            "walls at {:?}",
            &walls[..walls.len().min(10)]
        );
    }

    /// Water-fit Task 3: a lake the lattice holds in a bowl, drained through a gorge 2 km wide
    /// that no lattice node sees. The fine check lowers it to the gorge's floor, and
    /// overlapping regions that each check it find the same fit and draw the same water where
    /// both draw it; a region whose square only one of them reaches still agrees there.
    #[test]
    fn a_gorge_the_lattice_misses_lowers_its_lake_alike_in_every_region() {
        use timefly_core::hydrology::{Lake, LakeKind};
        let centre = dir(-8.0, 30.0);
        let frame = RegionFrame { center: centre };
        let (north, east) = frame.north_east();
        let c = centre.0;
        // A bowl 40 km across with its floor at 600 m and its rim at 900 m, on a plain at 500 m;
        // a gorge cut east through the rim down to 700 m.
        let ground = move |d: RenderDir| {
            let p = d.0.normalize();
            let (x, z) = (
                (p - c).dot(east) * EARTH_RADIUS_M,
                (p - c).dot(north) * EARTH_RADIUS_M,
            );
            let r = x.hypot(z);
            let bowl = if r < 20_000.0 {
                600.0 + 300.0 * (r / 20_000.0).powi(2)
            } else if r < 30_000.0 {
                900.0 - 400.0 * (r - 20_000.0) / 10_000.0
            } else {
                500.0
            };
            if x > 0.0 && z.abs() < 1_000.0 && r > 15_000.0 {
                bowl.min(700.0)
            } else {
                bowl
            }
        };
        let lattice = CubeLattice { n: 300 };
        let nodes: Vec<(u32, u16)> = (0..lattice.len())
            .filter(|&v| lattice.dir(v).0.angle_between(c) * EARTH_RADIUS_M < 20_000.0)
            .map(|v| (v, 0))
            .collect();
        assert!(!nodes.is_empty());
        let lake = Lake {
            level_m: 850.0,
            spill_m: 850.0,
            kind: LakeKind::Open,
            inflow_m3s: 100.0,
            evaporation_m3s: 10.0,
            outflow_m3s: 90.0,
            area_km2: 1000.0,
            exit: nodes[0].0,
            surplus_m3s: 0.0,
        };
        let hydro = river_hydro(lattice, &[], vec![lake]).with_lake_nodes(&nodes);
        let field = FnField {
            f: ground,
            spacing_m: 1852.0,
            koppen: Some(8),
        };
        let a = frame.local_to_dir(-60_000.0, 0.0);
        let b = frame.local_to_dir(60_000.0, 40_000.0);
        let ga = RegionGenerator::new(spec_at(a, 0.0, 129, 65), &field, Some(&hydro));
        assert_eq!(
            crate::generate::fine::fine_cache(&hydro).lakes(),
            1,
            "the era keeps the fit"
        );
        // A missing tile over the gorge changes the fit without changing the spacing.
        struct Partial;
        impl CoarseField for Partial {
            fn share_fine_ground(&self) -> bool {
                false
            }
            fn source_spacing_m(&self) -> f64 {
                1852.0
            }
            fn sample(&self, d: RenderDir) -> timefly_core::region::coarse::CoarseSample {
                FnField {
                    f: |_: RenderDir| 1200.0,
                    spacing_m: 1852.0,
                    koppen: Some(8),
                }
                .sample(d)
            }
        }
        let fresh = EraHydrology::clone(&hydro);
        let partial = |h: &EraHydrology| {
            let g = RegionGenerator::new(spec_at(b, 0.0, 129, 65), &Partial, Some(h));
            assert!(g.fine_ground(true).unwrap().cache().is_none());
            g.lake_fits().to_vec()
        };
        assert_eq!(partial(&hydro), partial(&fresh));
        assert_eq!(
            (
                crate::generate::fine::fine_cache(&fresh).lakes(),
                crate::generate::fine::fine_cache(&fresh).blocks()
            ),
            (0, 0)
        );
        let gb = RegionGenerator::new(spec_at(b, 0.0, 129, 65), &field, Some(&hydro));
        // A third region checks it alone, without the era's cache.
        let alone = EraHydrology::clone(&hydro);
        let gc = RegionGenerator::new(spec_at(b, 0.0, 129, 65), &field, Some(&alone));
        let fit = ga.lake_fits();
        println!("{fit:?}");
        // The gorge's floor, with the detail noise's relief on it (tens of metres on its steep
        // walls), well under the planned 850 m.
        let level = match fit {
            [(0, LakeFit::Lowered(l))] if (690.0..800.0).contains(l) => *l,
            _ => panic!("{fit:?}"),
        };
        assert_eq!(gb.lake_fits(), fit);
        assert_eq!(gc.lake_fits(), fit);
        // The water over the bowl's floor stands at the lowered level, alike in both regions.
        let mut wet = 0;
        for i in -10..=10 {
            for j in -10..=10 {
                let p = frame.local_to_dir(1_000.0 * f64::from(i), 1_000.0 * f64::from(j));
                let (ta, tb) = (
                    ga.sample_texel_in(FieldKind::Inner, p),
                    gc.sample_texel_in(FieldKind::Inner, p),
                );
                assert_eq!(ta.h.to_bits(), tb.h.to_bits());
                assert_eq!(ta.water_level_m.to_bits(), tb.water_level_m.to_bits());
                if ta.water_level_m > ta.h {
                    assert_eq!(ta.water_level_m, level);
                    wet += 1;
                }
            }
        }
        assert!(wet > 100, "{wet} wet probes");
    }

    #[test]
    fn dry_apron_marker_equal_to_lake_level_has_no_wall() {
        let t = TiltedLake {
            offset: (-28_911.58, 18_069.08),
            radius_m: 36_000.0,
            rise_m: 23.57,
            slope: 0.00556,
            bearing: 2.32,
            data: true,
        };
        let (grid, level, bare, _) = tilted_lake_region(t);
        let (walls, _, _) = lake_walls(&grid, level, &bare);
        assert!(
            walls.is_empty(),
            "{t:?}: {} walls, first {:?}",
            walls.len(),
            &walls[..walls.len().min(5)]
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(timefly_core::testkit::proptest_cases(64)))]

        #[test]
        fn lake_water_never_stands_beside_lower_dry_ground(
            ox in -60_000.0f64..60_000.0,
            oz in -60_000.0f64..60_000.0,
            radius_m in 36_000.0f64..110_000.0,
            rise_m in -40.0f64..300.0,
            slope in 0.0005f64..0.008,
            bearing in 0.0f64..std::f64::consts::TAU,
            data in any::<bool>(),
        ) {
            let t = TiltedLake { offset: (ox, oz), radius_m, rise_m, slope, bearing, data };
            let (grid, level, bare, _) = tilted_lake_region(t);
            let (walls, _, _) = lake_walls(&grid, level, &bare);
            prop_assert!(walls.is_empty(), "{:?}: {} walls, first {:?}", t, walls.len(),
                &walls[..walls.len().min(5)]);
        }
    }
}

/// The continents of the probes inside both squares, which must agree bit for bit (the byte is
/// a function of the texel's lattice key), with each region's grid holding its texels' own.
fn shared_continents<F: CoarseField>(
    ga: &RegionGenerator<'_, F>,
    gb: &RegionGenerator<'_, F>,
    label: &str,
) -> Vec<Continent> {
    let (fa, fb) = (ga.spec().frame(), gb.spec().frame());
    let half = REGION_SIZE_M / 2.0;
    let mut seen = Vec::new();
    for i in 0..60 {
        for j in -3..=3 {
            let p = fa.local_to_dir(90_000.0 + 1_000.0 * f64::from(i), 40_000.0 * f64::from(j));
            let inside_b = fb
                .dir_to_local(p)
                .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half);
            if !inside_b {
                continue;
            }
            for kind in [FieldKind::Inner, FieldKind::Apron] {
                let a = ga.sample_texel_in(kind, p).continent;
                let b = gb.sample_texel_in(kind, p).continent;
                assert_eq!(a, b, "{label} {kind:?} probe ({i}, {j})");
                seen.push(a);
            }
        }
    }
    assert!(seen.len() > 300, "{label}: {} probes", seen.len());
    for g in [ga, gb] {
        let frame = g.spec().frame();
        let grid = RegionGenerator::new(*g.spec(), g.field, None).finish();
        let res = grid.inner.res();
        for row in (0..res).step_by(4) {
            for col in (0..res).step_by(4) {
                let (x, z) = grid.inner.local_of(row, col);
                let want = g
                    .sample_texel_in(FieldKind::Inner, frame.local_to_dir(x, z))
                    .continent;
                let i = (row * res + col) as usize;
                assert_eq!(
                    timefly_core::region::grid::ecology_continent(
                        grid.inner.ecology()[i][ecology::ECOLOGY_CONTINENT]
                    ),
                    want as u8,
                    "{label} texel ({row}, {col})"
                );
            }
        }
    }
    seen
}

/// A field-sized window `(row0, col0, res)` of `big`, every per-texel value copied.
fn window(big: &Field, row0: u32, col0: u32, res: u32) -> Field {
    let spacing = big.spacing_m();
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
                ((row0 + r) * big.res() + col0 + c) as usize,
            );
            f.elevation_m_mut()[i] = big.elevation_m()[j];
            f.surface_mut()[i] = big.surface()[j];
            f.ecology_mut()[i] = big.ecology()[j];
            f.water_level_m_mut()[i] = big.water_level_m()[j];
            f.river_mut()[i] = big.river()[j];
        }
    }
    f
}

/// Overlapping regions (two squares 250 km apart, a 50 km overlap) write bit-identical
/// continent bytes, for geographic keys across the Americas' box edge at 30° W and for tracked
/// keys at 100 Ma.
///
/// The distance-derived bytes come from each region's own field. Two regions' texel lattices
/// never coincide on the sphere (each is its own centre's azimuthal projection), so the pass is
/// checked on what it sees: two windows of one field's texel lattice, overlapping as two regions
/// do. Wherever the nearest water, and the river or lake whose band governs the riparian value,
/// lie inside both (each one's chamfer path length in each window is no more than the texel's
/// distance to the overlap's edge, so the source and the whole path to it are in both windows)
/// the riparian and water-fade bytes agree within one step;
/// roughness agrees away from the windows' edges (a one-sided slope there). Not vacuous: near
/// the lake that only one window holds, they differ.
#[test]
fn the_ecology_field_agrees_between_overlapping_regions() {
    use crate::generate::water::encode_river;
    let field = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: None,
    };
    let a = dir(10.0, -31.2);
    let b = RegionFrame { center: a }.local_to_dir(250_000.0, 0.0);
    let ga = RegionGenerator::new(spec_at(a, 0.0, 33, 17), &field, None);
    let gb = RegionGenerator::new(spec_at(b, 0.0, 33, 17), &field, None);
    let seen = shared_continents(&ga, &gb, "geographic");
    assert!(seen.contains(&Continent::Americas) && seen.contains(&Continent::Eurasia));

    let crust = rift(0);
    let frames = rift_frames(|d| (hilly(d) as f32, true));
    let tiles = TileSet::new();
    let deep = rift_deep(&crust, &frames, &tiles, 100.0);
    // At 100 Ma plate 101 (today about 90° W) has turned onto plate 202's side, about 0° E.
    let c = dir(10.0, 0.0);
    let d = RegionFrame { center: c }.local_to_dir(250_000.0, 0.0);
    let ga = RegionGenerator::new(spec_at(c, 100.0, 33, 17), &deep, None);
    let gb = RegionGenerator::new(spec_at(d, 100.0, 33, 17), &deep, None);
    let probe = RegionFrame { center: c }.local_to_dir(120_000.0, 0.0);
    // Not vacuous: the overlap's crust is on a tracked plate.
    let kind = ga.coarse_and_corners(FieldKind::Inner, probe).0.kind;
    println!("tracked probe: {kind:?}");
    assert!(matches!(kind, KeyKind::Tracked(_)), "{kind:?}");
    let seen = shared_continents(&ga, &gb, "tracked");
    // Placed where the crust is today, not where it stood: the era frame puts it in Africa's box.
    let (lat, lon) = latlon(probe);
    assert_eq!(
        timefly_core::vegetation::continent::continent_of_present(lat, lon),
        Continent::Africa
    );
    assert!(seen.iter().all(|&k| k == Continent::Americas), "{seen:?}");

    // The windows: a desert field of 300 m texels with a winding river through the overlap and
    // a lake just east of the first window.
    let (res, spacing) = (161u32, 300.0);
    let n = (res * res) as usize;
    let mut big = Field::dry(
        res,
        spacing * f64::from(res - 1),
        (0..n).map(|i| 200.0 + 40.0 * ((i % 7) as f32)).collect(),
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
        let centre = 70.0 + 8.0 * (f64::from(r) / 15.0).sin();
        for c in 0..res {
            let i = (r * res + c) as usize;
            let offset = (f64::from(c) - centre) * spacing;
            if offset.abs() <= hw + 3.0 * spacing {
                let ribbon = hw - offset.abs();
                big.river_mut()[i] = encode_river(ribbon as f32, 0.4, 0.0, offset as f32);
                if ribbon > 0.0 {
                    big.water_level_m_mut()[i] = big.elevation_m()[i] + 1.0;
                }
            }
            if (f64::from(r) - 80.0).hypot(f64::from(c) - 105.0) <= 4.0 {
                big.water_level_m_mut()[i] = big.elevation_m()[i] + 3.0;
            }
        }
    }
    let (row0, wres) = (30u32, 101u32);
    let (ca, cb) = (0u32, 60u32);
    let mut wa = window(&big, row0, ca, wres);
    let mut wb = window(&big, row0, cb, wres);
    // The farther of the nearest water and the source governing the riparian value: both must
    // lie inside both windows.
    let reach = |w: &Field| {
        let (d, r) = (ecology::water_distances_m(w), ecology::riparian_reach_m(w));
        d.iter()
            .zip(&r)
            .map(|(a, b)| a.max(*b))
            .collect::<Vec<f64>>()
    };
    let (da, db) = (reach(&wa), reach(&wb));
    ecology::ecology_pass(&mut wa);
    ecology::ecology_pass(&mut wb);
    // The overlap, in the big field's columns: cb..ca + wres.
    let (mut checked, mut tinted, mut differ) = (0, 0, 0);
    for r in 0..wres {
        for c in cb..ca + wres {
            let (ia, ib) = ((r * wres + c - ca) as usize, (r * wres + c - cb) as usize);
            let edge = r.min(wres - 1 - r).min(c - cb).min(ca + wres - 1 - c);
            let e_m = f64::from(edge) * spacing;
            let (ea, eb) = (wa.ecology()[ia], wb.ecology()[ib]);
            if ea != eb {
                differ += 1;
            }
            if da[ia] > e_m || db[ib] > e_m {
                continue;
            }
            checked += 1;
            for k in [ecology::ECOLOGY_RIPARIAN, ecology::ECOLOGY_WATER_FADE] {
                assert!(
                    ea[k].abs_diff(eb[k]) <= 1,
                    "byte {k} at ({r}, {c}): {} vs {}",
                    ea[k],
                    eb[k]
                );
            }
            if edge > 0 {
                assert_eq!(
                    ea[ecology::ECOLOGY_ROUGHNESS],
                    eb[ecology::ECOLOGY_ROUGHNESS]
                );
            }
            if ea[0] > 0 && ea[0] < 255 {
                tinted += 1;
            }
        }
    }
    println!("{checked} texels checked, {tinted} on a band's slope, {differ} differ");
    assert!(
        checked > 1_000 && tinted > 200,
        "{checked} checked, {tinted} tinted"
    );
    assert!(differ > 0, "the lake should show in one window only");
}

// ---------------------------------------------------------------------------------------------
// M4 Task 4: the era's climate decides the biome up to 120 ka.

/// The region bench's centres (`timefly::bench::region::BENCH_REGIONS`), whatever their ages.
const BENCH_CENTRES: [(f64, f64); 9] = [
    (-22.0, -18.0),
    (20.0, 37.5),
    (28.0, 86.9),
    (32.5, 74.5),
    (5.0, 107.0),
    (36.0, 138.5),
    (62.0, -175.0),
    (48.5, -113.5),
    (9.0, -79.5),
];

/// Today mild and wet everywhere (broadleaf); the era frozen and dry (tundra).
fn ice_age_climate() -> RegionClimate {
    use std::sync::Arc;
    use timefly_core::testkit::climate_grid;
    RegionClimate {
        today: Arc::new(climate_grid(|_, _| (10.0, 700.0))),
        bracket: [
            Arc::new(climate_grid(|_, _| (-8.0, 200.0))),
            Arc::new(climate_grid(|_, _| (-12.0, 150.0))),
        ],
        older_weight: 0.5,
    }
}

fn tiny_spec(centre: RenderDir, years: f64) -> RegionSpec {
    RegionSpec {
        center: centre,
        snapshot: YearsBp(years),
        seed: 7,
        inner_res: 33,
        apron_res: 17,
        sea_level_anomaly_m: 0.0,
    }
}

fn generate_with<F: CoarseField>(
    spec: RegionSpec,
    field: &F,
    climate: Option<&RegionClimate>,
) -> RegionGrid {
    RegionPrep::new(spec, field, None, climate)
        .finish()
        .finish()
}

/// Texels (both fields) whose biome byte differs; panics if any other byte or height does.
fn biome_changes(a: &RegionGrid, b: &RegionGrid, label: &str) -> usize {
    let (ha, _, hb, _) = bits(a);
    let (ha2, _, hb2, _) = bits(b);
    assert!(ha == ha2 && hb == hb2, "{label}: heights changed");
    let mut changed = 0;
    for (fa, fb) in [(&a.inner, &b.inner), (&a.apron, &b.apron)] {
        for (sa, sb) in fa.surface().iter().zip(fb.surface()) {
            assert_eq!(
                sa[1..],
                sb[1..],
                "{label}: a byte other than the biome changed"
            );
            changed += usize::from(sa[0] != sb[0]);
        }
    }
    changed
}

/// Design §5.6: the present snapshot looks exactly as it does today, grids or no grids. The same
/// grids repaint every bench region at 10 ka (the hazard the present must not meet).
#[test]
fn the_present_snapshot_paints_exactly_as_before() {
    let climate = ice_age_climate();
    let koppen = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: Some(26), // Dfb: TemperateBroadleaf
    };
    let zonal = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: None,
    };
    for (lat, lon) in BENCH_CENTRES {
        for (name, field) in [("koppen", &koppen), ("zonal", &zonal)] {
            let label = format!("{name} {lat},{lon}");
            let present = tiny_spec(dir(lat, lon), 0.0);
            assert_eq!(
                bits(&generate_with(present, field, None)),
                bits(&generate_with(present, field, Some(&climate))),
                "{label}: the present changed"
            );
            let ice = tiny_spec(dir(lat, lon), 10_000.0);
            let changed = biome_changes(
                &generate_with(ice, field, None),
                &generate_with(ice, field, Some(&climate)),
                &label,
            );
            assert!(changed > 0, "{label}: the grids did not repaint 10 ka");
        }
    }
}

/// The climate biome applies for `0 < age <= 120 ka` only: beyond, the deep rule is unchanged.
#[test]
fn the_climate_biome_ends_at_120_ka() {
    let climate = ice_age_climate();
    let field = FnField {
        f: hilly,
        spacing_m: 111_000.0,
        koppen: Some(26),
    };
    let at = |years: f64| {
        let spec = tiny_spec(dir(48.5, -113.5), years);
        biome_changes(
            &generate_with(spec, &field, None),
            &generate_with(spec, &field, Some(&climate)),
            &format!("{years} years"),
        )
    };
    assert!(at(1.0) > 0, "one year ago is an era");
    assert!(at(120_000.0) > 0, "120 ka is the last baked age");
    assert_eq!(at(120_001.0), 0);
    assert_eq!(at(1.0e6), 0);
}

/// Where the era's class equals today's, today's (Köppen) biome stays; where it changed, the
/// era's class paints, and ice keeps its cap.
#[test]
fn the_climate_biome_paints_the_eras_class() {
    use std::sync::Arc;
    use timefly_core::testkit::climate_grid;
    let field = FnField {
        f: |_: RenderDir| 300.0,
        spacing_m: 111_000.0,
        koppen: Some(8), // Csa: Mediterranean
    };
    let spec = tiny_spec(dir(40.0, 15.0), 21_000.0);
    // Today a Whittaker steppe; the era another steppe, then a tundra.
    let today = Arc::new(climate_grid(|_, _| (14.0, 400.0)));
    let steppe = Arc::new(climate_grid(|_, _| (13.0, 300.0)));
    let tundra = Arc::new(climate_grid(|_, _| (-3.0, 350.0)));
    let biomes = |era: &Arc<Grid>| {
        let climate = RegionClimate {
            today: today.clone(),
            bracket: [era.clone(), era.clone()],
            older_weight: 0.0,
        };
        let grid = generate_with(spec, &field, Some(&climate));
        let mut seen: Vec<u8> = grid.inner.surface().iter().map(|s| s[0]).collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    };
    assert_eq!(biomes(&steppe), [BiomeClass::Mediterranean as u8]);
    assert_eq!(biomes(&tundra), [BiomeClass::Tundra as u8]);
    let ice = FnField {
        f: |_: RenderDir| 300.0,
        spacing_m: 111_000.0,
        koppen: Some(30), // EF: IceCap
    };
    let climate = RegionClimate {
        today: today.clone(),
        bracket: [tundra.clone(), tundra.clone()],
        older_weight: 0.0,
    };
    let grid = generate_with(spec, &ice, Some(&climate));
    assert!(
        grid.inner
            .surface()
            .iter()
            .all(|s| s[0] == BiomeClass::IceCap as u8 && s[2] == 255)
    );
}

/// The class warp (Harappa's straight dune line, 2026-12-04) moves a direction by at most its
/// octaves' summed amplitude, the same way every time, and by different amounts at points a
/// climate cell apart, so class lines bend.
#[test]
fn the_class_warp_is_bounded_and_planet_fixed() {
    let bound: f64 = CLASS_WARP.iter().map(|&(_, amp)| amp).sum::<f64>() * 3f64.sqrt();
    let mut shifts = Vec::new();
    for i in 0..64 {
        let dir = RenderDir(
            DVec3::new(
                (f64::from(i) * 0.37).sin(),
                0.3 + f64::from(i % 7) * 0.1,
                0.8,
            )
            .normalize(),
        );
        let warped = class_warp(dir);
        assert_eq!(warped, class_warp(dir));
        let moved = dir.0.angle_between(warped.0) * EARTH_RADIUS_M;
        assert!(moved <= bound, "moved {moved} m");
        shifts.push(moved);
    }
    let mean = shifts.iter().sum::<f64>() / shifts.len() as f64;
    assert!(mean > 2_000.0, "the warp barely moves anything ({mean} m)");
    assert!(
        shifts.iter().any(|&s| (s - mean).abs() > 1_000.0),
        "the warp is a uniform shift"
    );
}

/// The surveyed water's bed deepens away from the surveyed line without steps.
#[test]
fn the_survey_bed_ramps_without_steps() {
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    // The synthetic shelf off Bioko used to shoal back to 25 cm deep.
    let offshore = geo_to_render(latlon_to_geo(3.77, 8.90));
    assert!(timefly_core::hydrology::coastmask::surveyed_water(
        offshore, TODAY
    ));
    assert!(survey_bed_m(offshore, TODAY) < -4.0);
    let mut last = f64::NAN;
    for i in 0..400 {
        let lat = 36.06 - f64::from(i) * 0.0001;
        let dir = geo_to_render(latlon_to_geo(lat, -5.50));
        if !timefly_core::hydrology::coastmask::surveyed_water(dir, TODAY) {
            last = f64::NAN;
            continue;
        }
        let bed = survey_bed_m(dir, TODAY);
        assert!(
            (-SURVEY_RAMP_DEPTH_M - 1e-9..=-0.25).contains(&bed),
            "bed {bed} at {lat}"
        );
        if last.is_finite() {
            assert!(
                (bed - last).abs() < 0.75,
                "bed steps {last} -> {bed} at {lat}"
            );
        }
        last = bed;
    }
}

#[test]
fn raised_beach_height_has_shore_rise_symmetry_cap_and_blend() {
    // Symmetric across zero within the capped land band.
    for d in [10.0, 50.0, 200.0] {
        let land = raised_beach_height(d, 1.0);
        let sea = raised_beach_height(-d, -50.0);
        assert!((land + sea).abs() < 1e-12, "d={d}: land={land}, sea={sea}");
    }
    // Positive shore rise at the shoreline on land.
    assert!(raised_beach_height(0.0, 1.0) >= RAISED_SHORE_RISE_M);
    assert!(raised_beach_height(25.0, 1.0) > RAISED_SHORE_RISE_M);
    // Land caps at RAISED_SHORE_RISE_M + RAISED_LAND_MAX_M before blending back to interior.
    let cap = RAISED_SHORE_RISE_M + RAISED_LAND_MAX_M;
    assert!((raised_beach_height(SURVEY_RAMP_M, 1.0) - cap).abs() < 1e-12);
    assert!(raised_beach_height(300.0, 1.0) <= cap + 1e-12);
    // Sea side stays uncapped up to SURVEY_RAMP_M (avoiding a shallow shelf on deep coasts).
    let expected_sea = -(RAISED_SHORE_RISE_M + SURVEY_RAMP_M * RAISED_BEACH_SLOPE);
    assert!((raised_beach_height(-SURVEY_RAMP_M, -50.0) - expected_sea).abs() < 1e-12);
    // Smooth blend back to interior by 2.0 * SURVEY_RAMP_M on both sides.
    assert!((raised_beach_height(2.0 * SURVEY_RAMP_M, 1.0) - 1.0).abs() < 1e-12);
    assert!((raised_beach_height(-2.0 * SURVEY_RAMP_M, -50.0) - (-50.0)).abs() < 1e-12);
}

/// The Dead Sea's valley read as a plain at the sea's level, 370 m too high (2026-12-23).
#[test]
fn a_deep_inland_hollow_keeps_its_ground_and_a_polder_is_raised() {
    for h0 in [5.0, -0.5, -4.0, -10.0] {
        assert_eq!(inland_floor_m(1.0, h0, h0), 1.0, "{h0}");
    }
    for h0 in [-30.0, -100.0, -370.0] {
        assert_eq!(inland_floor_m(1.0, h0, h0), h0);
        // A lake's bank cut into the hollow's ground stays as it was cut.
        assert_eq!(inland_floor_m(1.0, h0, h0 - 40.0), h0 - 40.0);
    }
    // No step between the two: the ground falls all the way.
    let floors: Vec<f64> = (-40..0)
        .map(|h| inland_floor_m(1.0, f64::from(h), f64::from(h)))
        .collect();
    assert!(
        floors
            .windows(2)
            .all(|w| (0.0..3.5).contains(&(w[1] - w[0])))
    );
}

/// Today's survey: every piece of made land made.
const TODAY: timefly_core::deep_time::CalendarYear = timefly_core::hydrology::coastmask::TODAY_CE;
