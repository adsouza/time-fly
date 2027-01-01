use std::collections::BTreeSet;

use super::*;
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};
use crate::region::grid::{Field, RegionSpec};

/// What a synthetic region holds: heights, one biome, roughness, ice, and where the water stands.
struct Ground {
    biome: BiomeClass,
    age: YearsBp,
    roughness: u8,
    ice: u8,
    /// The water's level where it stands over the ground (`None`: dry everywhere).
    water_m: Option<f32>,
    centre: RenderDir,
}

impl Default for Ground {
    fn default() -> Ground {
        Ground {
            biome: BiomeClass::Mediterranean,
            age: YearsBp(0.0),
            roughness: 120,
            ice: 0,
            water_m: Some(0.0),
            centre: geo_to_render(latlon_to_geo(43.0, 5.0)),
        }
    }
}

/// A region at `g.centre`: an 8 km inner field of 257 texels (31 m), a 40 km apron of 65, heights
/// `h(x, z)` (in local metres), the water at `g.water_m` wherever the ground lies below it.
fn grid(g: &Ground, h: impl Fn(f64, f64) -> f32) -> RegionGrid {
    let era = vegetation_era(g.age);
    let field = |res: u32, size_m: f64| {
        let step = size_m / f64::from(res - 1);
        let mut elevation = Vec::new();
        for row in 0..res {
            for col in 0..res {
                let x = -size_m / 2.0 + f64::from(col) * step;
                let z = -size_m / 2.0 + f64::from(row) * step;
                elevation.push(h(x, z));
            }
        }
        let n = elevation.len();
        let mut f = Field::dry(
            res,
            size_m,
            elevation,
            vec![[g.biome as u8, era as u8, g.ice, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, 0, g.roughness, 255];
        }
        if let Some(level) = g.water_m {
            for i in 0..n {
                if f.elevation_m()[i] < level {
                    f.water_level_m_mut()[i] = level;
                }
            }
        }
        f
    };
    RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 65,
            ..RegionSpec::new(g.centre, g.age, 7)
        },
        inner: field(257, 8_000.0),
        apron: field(65, 40_000.0),
        boulders: Vec::new(),
    }
}

/// A cliffed coast: sea 8 m deep west of `x = −50`, rising to `top` m by `x = 250`.
fn coast(top: f32) -> impl Fn(f64, f64) -> f32 {
    move |x, _| {
        let t = ((x + 50.0) / 300.0).clamp(0.0, 1.0) as f32;
        -8.0 + (top + 8.0) * t * t * (3.0 - 2.0 * t)
    }
}

fn tile(x0: f64, z0: f64, size_m: f64) -> TileRect {
    TileRect {
        min_m: [x0, z0],
        size_m,
    }
}

fn place(grid: &RegionGrid, t: TileRect) -> Vec<RockFeature> {
    features_in(&RockField::new(grid, LodSettings::region()), t)
}

fn of(fs: &[RockFeature], kind: RockKind) -> Vec<RockFeature> {
    fs.iter().copied().filter(|f| f.kind == kind).collect()
}

fn keys(fs: &[RockFeature]) -> BTreeSet<(RockKind, u32)> {
    fs.iter().map(|f| (f.kind, f.seed)).collect()
}

/// The province's strongest direction on a coarse scan of the globe.
fn karst_centre() -> RenderDir {
    let mut best = (0.0, geo_to_render(latlon_to_geo(0.0, 0.0)));
    for lat in (-30..=30).step_by(1) {
        for lon in (0..360).step_by(1) {
            let d = geo_to_render(latlon_to_geo(f64::from(lat) * 0.5, f64::from(lon) * 0.5));
            let p = carbonate_province(d.0);
            if p > best.0 {
                best = (p, d);
            }
            if p >= 0.999 {
                return d;
            }
        }
    }
    best.1
}

#[test]
fn a_tile_holds_the_features_of_its_quarters_and_placement_repeats() {
    let g = grid(&Ground::default(), coast(45.0));
    let whole = place(&g, tile(-512.0, -256.0, 512.0));
    assert_eq!(whole, place(&g, tile(-512.0, -256.0, 512.0)));
    let mut quarters = Vec::new();
    for (dx, dz) in [(0.0, 0.0), (256.0, 0.0), (0.0, 256.0), (256.0, 256.0)] {
        quarters.extend(place(&g, tile(-512.0 + dx, -256.0 + dz, 256.0)));
    }
    assert_eq!(keys(&whole), keys(&quarters));
    assert!(!whole.is_empty());
}

#[test]
fn sea_stacks_stand_off_cliffed_coasts_and_not_off_low_ones() {
    let t = tile(-420.0, -2_000.0, 4_000.0);
    let g = grid(&Ground::default(), coast(45.0));
    let stacks = of(&place(&g, t), RockKind::SeaStack);
    assert!(
        stacks.len() >= 5,
        "{} stacks off a 45 m cliff",
        stacks.len()
    );
    for s in &stacks {
        assert!(
            coast(45.0)(s.seat_m.x, 0.0) < -0.5,
            "stack on land at {}",
            s.seat_m
        );
        assert_eq!(s.water_m, Some(0.0));
        assert!(
            s.seat_m.y < -0.4,
            "stack seat {} not under the sea",
            s.seat_m.y
        );
        let above = s.seat_m.y + f64::from(s.dims[2]);
        assert!(above >= 4.0, "stack top {above} m");
        assert!(s.dims[2] <= MAX_FEATURE_HEIGHT_M);
    }
    let low = grid(&Ground::default(), coast(6.0));
    assert!(of(&place(&low, t), RockKind::SeaStack).is_empty());
    // A lake at 300 m is no sea.
    let lake = grid(
        &Ground {
            water_m: Some(300.0),
            ..Ground::default()
        },
        |x, z| coast(45.0)(x, z) + 300.0,
    );
    assert!(of(&place(&lake, t), RockKind::SeaStack).is_empty());
}

#[test]
fn a_tidal_channel_at_sea_level_is_not_a_cliffed_coast() {
    let mut g = grid(&Ground::default(), coast(45.0));
    let t = tile(-420., -2_000., 4_000.);
    let sea_rocks = |grid: &RegionGrid| place(grid, t).into_iter().any(|r| r.water_m.is_some());
    assert!(sea_rocks(&g));
    g.inner
        .ground_features_mut()
        .push(GroundFeature::gorge_water(
            [-250., -2_100.],
            [-250., 2_100.],
            [0.; 2],
            300.,
        ));
    assert!(!sea_rocks(&g));
}

#[test]
fn coastal_arches_run_toward_the_land_with_the_hole_above_the_water() {
    let g = grid(&Ground::default(), coast(45.0));
    let arches = of(&place(&g, tile(-200.0, -3_000.0, 300.0)), RockKind::Arch);
    // The land lies along +x: the ring's local +x must point there.
    for a in &arches {
        let x_axis = a.dir_to_region(bevy_math::Vec3::X);
        assert!(x_axis.x > 0.9, "arch turned {x_axis}");
        let hole_top = a.seat_m.y + f64::from(a.dims[3]);
        assert!(hole_top >= 2.9, "hole top {hole_top}");
    }
}

#[test]
fn desert_arches_need_rough_desert_ground() {
    let flat = |_: f64, _: f64| 900.0;
    let t = tile(-2_000.0, -2_000.0, 4_000.0);
    let desert = Ground {
        biome: BiomeClass::HotDesert,
        roughness: 220,
        water_m: None,
        ..Ground::default()
    };
    let arches = of(&place(&grid(&desert, flat), t), RockKind::Arch);
    assert!(arches.len() >= 3, "{} desert arches", arches.len());
    assert!(arches.iter().all(|a| a.water_m.is_none()));
    let smooth = Ground {
        roughness: 40,
        ..desert
    };
    assert!(of(&place(&grid(&smooth, flat), t), RockKind::Arch).is_empty());
    let wood = Ground {
        biome: BiomeClass::TemperateBroadleaf,
        ..desert
    };
    assert!(of(&place(&grid(&wood, flat), t), RockKind::Arch).is_empty());
}

#[test]
fn overhangs_and_ledges_follow_steep_rocky_slopes_downhill() {
    let rocky = Ground {
        water_m: None,
        ..Ground::default()
    };
    let steep = |x: f64, _: f64| (1_500.0 - 0.8 * x) as f32;
    let t = tile(-1_000.0, -1_000.0, 2_000.0);
    let steep_grid = grid(&rocky, steep);
    let fs = place(&steep_grid, t);
    let (over, ledges) = (of(&fs, RockKind::Overhang), of(&fs, RockKind::Ledges));
    assert!(
        over.len() >= 10 && ledges.len() >= 10,
        "{} {}",
        over.len(),
        ledges.len()
    );
    for f in over.iter().chain(&ledges) {
        // Downhill is +x here: local +z points there.
        let z_axis = f.dir_to_region(bevy_math::Vec3::Z);
        assert!(z_axis.x > 0.9, "{:?} faces {z_axis}", f.kind);
    }
    let field = RockField::new(&steep_grid, LodSettings::region());
    for f in &ledges {
        let n = f.dims[4] as usize;
        assert!((2..=4).contains(&n));
        for k in 1..n {
            assert!(
                f.dims[5 + k] < f.dims[4 + k],
                "shelves step uphill: {:?}",
                f.dims
            );
            // Each shelf sits where the ground has climbed its rise.
            let z_axis = f.dir_to_region(bevy_math::Vec3::Z);
            let p = f.seat_m + z_axis * f64::from(f.dims[5 + k]);
            let g = drawn_ground_m(field.grid, &field.settings, p.x, p.z, 0);
            let want = f.seat_m.y as f32 + k as f32 * f.dims[3];
            assert!((g - want).abs() < 1.0, "shelf {k} ground {g} for {want}");
        }
    }
    let gentle = |x: f64, _: f64| (900.0 - 0.1 * x) as f32;
    let fs = place(&grid(&rocky, gentle), t);
    assert!(of(&fs, RockKind::Overhang).is_empty() && of(&fs, RockKind::Ledges).is_empty());
    let forest = Ground {
        biome: BiomeClass::TropicalRainforest,
        roughness: 0,
        ..rocky
    };
    let fs = place(&grid(&forest, steep), t);
    assert!(of(&fs, RockKind::Overhang).is_empty() && of(&fs, RockKind::Ledges).is_empty());
}

#[test]
fn karst_towers_need_tower_karst_a_humid_biome_and_rooted_plants() {
    let ha_long = geo_to_render(latlon_to_geo(20.91, 107.18));
    assert!(tower_karst(ha_long, YearsBp(0.0)) >= crate::voxel::karst::AREA_FLOOR);
    let flat = |_: f64, _: f64| 120.0;
    let t = tile(-1_500.0, -1_500.0, 3_000.0);
    let karst = Ground {
        biome: BiomeClass::TropicalRainforest,
        roughness: 0,
        water_m: None,
        centre: ha_long,
        ..Ground::default()
    };
    let towers = of(&place(&grid(&karst, flat), t), RockKind::KarstTower);
    assert!(towers.len() >= 40, "{} towers", towers.len());
    for f in &towers {
        assert!(f.dims[2] <= MAX_FEATURE_HEIGHT_M && f.dims[0] <= f.dims[2] / 2.2 + 1e-3);
    }
    for other in [
        Ground {
            age: YearsBp::from_myr(500.0),
            ..karst
        },
        Ground {
            biome: BiomeClass::HotDesert,
            ..karst
        },
        Ground {
            centre: geo_to_render(latlon_to_geo(43.0, 5.0)),
            ..karst
        },
    ] {
        assert!(of(&place(&grid(&other, flat), t), RockKind::KarstTower).is_empty());
    }
}

/// While the map is today's, the noise province alone raises no tower: 1526 Manhattan's oak
/// forest stood on schist and marble with no tower karst (a cone stood by Sapohanikan).
#[test]
fn no_karst_tower_stands_in_manhattan_in_1526() {
    let manhattan = geo_to_render(latlon_to_geo(40.737, -74.009));
    let age = YearsBp(500.0);
    assert_eq!(tower_karst(manhattan, age), 0.0);
    let centre = karst_centre();
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(centre));
    assert!(crate::voxel::karst::area_at(lat, lon).is_none());
    assert_eq!(tower_karst(centre, age), 0.0);
    let flat = |_: f64, _: f64| 30.0;
    let t = tile(-1_500.0, -1_500.0, 3_000.0);
    for c in [manhattan, centre] {
        let wood = Ground {
            biome: BiomeClass::TemperateBroadleaf,
            age,
            roughness: 0,
            water_m: None,
            centre: c,
            ..Ground::default()
        };
        assert!(of(&place(&grid(&wood, flat), t), RockKind::KarstTower).is_empty());
    }
}

#[test]
fn before_todays_map_karst_towers_follow_the_carbonate_province() {
    let centre = karst_centre();
    let deep = YearsBp::from_myr(1.0);
    assert!(carbonate_province(centre.0) > 0.9);
    assert_eq!(tower_karst(centre, deep), carbonate_province(centre.0));
    let wood = Ground {
        biome: BiomeClass::TropicalRainforest,
        age: deep,
        roughness: 0,
        water_m: None,
        centre,
        ..Ground::default()
    };
    let flat = |_: f64, _: f64| 120.0;
    let t = tile(-1_500.0, -1_500.0, 3_000.0);
    assert!(of(&place(&grid(&wood, flat), t), RockKind::KarstTower).len() >= 40);
}

#[test]
fn nothing_stands_on_ice_or_in_a_river_or_lake() {
    let iced = Ground {
        ice: 255,
        ..Ground::default()
    };
    assert!(place(&grid(&iced, coast(45.0)), tile(-800.0, -800.0, 1_600.0)).is_empty());
    let steep = |x: f64, _: f64| (1_500.0 - 0.8 * x) as f32;
    let lake = Ground {
        water_m: Some(3_000.0),
        ..Ground::default()
    };
    assert!(place(&grid(&lake, steep), tile(-800.0, -800.0, 1_600.0)).is_empty());
}

#[test]
fn features_near_finds_every_feature_over_a_tile() {
    let g = grid(&Ground::default(), coast(45.0));
    let field = RockField::new(&g, LodSettings::region());
    let all = place(&g, tile(-512.0, -900.0, 1_000.0));
    for (size, count) in [(64.0, 8), (16.0, 24)] {
        for (a, b) in (0..count).flat_map(|a| (0..count).map(move |b| (a, b))) {
            let min = DVec2::new(-256.0, -640.0) + size * DVec2::new(f64::from(a), f64::from(b));
            let near = features_near(&field, tile(min.x, min.y, size));
            for f in all.iter().filter(|f| reaches_into(f, min, size)) {
                assert!(near.contains(f), "{:?} at {} missed", f.kind, f.seat_m);
            }
        }
    }
}

/// Whether any of a square's 33 × 33 points lies under `f`.
fn reaches_into(f: &RockFeature, min: DVec2, size: f64) -> bool {
    (0..=32).any(|i| {
        (0..=32).any(|j| {
            let at = min + size / 32.0 * DVec2::new(f64::from(i), f64::from(j));
            f.covers(at.x, at.y, 0.0)
        })
    })
}

/// A long rock turned across a tile's corner reaches into it though the tile's point nearest its
/// seat is clear of it: those rocks were left out of the tile.
#[test]
fn a_rock_turned_across_a_corner_is_over_the_square() {
    let mut turned = 0;
    for f in crate::voxel::testkit::every_kind() {
        let seat = DVec2::new(f.seat_m.x, f.seat_m.z);
        for (a, b) in (-20..20).flat_map(|a| (-20..20).map(move |b| (a, b))) {
            let (min, size) = (seat + 2.0 * DVec2::new(f64::from(a), f64::from(b)), 16.0);
            if reaches_into(&f, min, size) {
                assert!(f.over_square(min, size, 0.5), "{:?} from {min}", f.kind);
                turned += usize::from(f.ground_distance_m(seat.clamp(min, min + size)) > 0.5);
            }
        }
        let far = seat + super::super::MAX_FEATURE_REACH_M + 1.0;
        assert!(!f.over_square(far, 16.0, 0.5), "{:?}", f.kind);
    }
    assert!(turned > 0, "no rock is turned across a corner");
}

/// No rock stands in a lava lake or on ground an active vent buries.
#[test]
fn no_rock_stands_on_active_volcanic_ground() {
    use crate::region::volcano::{Deposit, VolcanicSurface};
    let desert = Ground {
        biome: BiomeClass::HotDesert,
        roughness: 220,
        water_m: None,
        ..Ground::default()
    };
    let mut g = grid(&desert, |_, _| 900.0);
    let t = tile(-2_000.0, -2_000.0, 4_000.0);
    assert!(!place(&g, t).is_empty());
    let active = VolcanicSurface(32 | Deposit::Ash as u8);
    assert!(active.excluded());
    g.inner.volcanic.fill(active);
    assert!(place(&g, t).is_empty());
}

/// Spec §15 (M5 Task 22): overlapping regions place the same rock. Two regions 2 km apart, both
/// over the same cliffed coast and slopes (heights given in the era frame through A's frame),
/// list the same cells' features where both hold them, at the same place, size and (to the
/// grids' interpolation) height. As with plants (`overlapping_regions_grow_the_same_plants`),
/// the two regions' texel lattices never coincide, so a cell on a rule's edge (a keep value
/// between the two regions' probabilities, a cliff just at [`CLIFF_MIN_M`]) may go either way;
/// such cells stay a small share.
#[test]
fn overlapping_regions_place_the_same_rock() {
    use crate::region::frame::RegionFrame;
    let a = Ground::default().centre;
    let fa = RegionFrame { center: a };
    let b = fa.local_to_dir(2_000.0, 0.0);
    let fb = RegionFrame { center: b };
    // A cliffed coast along x = −50 in A's frame, with a rocky ridge rising inland.
    let ground = move |x: f64, z: f64| coast(60.0)(x, z) + (0.08 * (x - 400.0).max(0.0)) as f32;
    let ga = grid(&Ground::default(), ground);
    let gb = grid(
        &Ground {
            centre: b,
            ..Ground::default()
        },
        |x, z| {
            let (xa, za) = fa.dir_to_local(fb.local_to_dir(x, z)).unwrap();
            ground(xa, za)
        },
    );
    let in_a = place(&ga, tile(-1_600.0, -1_600.0, 3_200.0));
    let in_b = place(&gb, tile(-3_600.0, -1_600.0, 3_200.0));
    let inner = |x: f64, z: f64| x.abs() < 1_200.0 && z.abs() < 1_200.0;
    let from_a: Vec<&RockFeature> = in_a
        .iter()
        .filter(|f| inner(f.seat_m.x, f.seat_m.z))
        .collect();
    let from_b: Vec<(RockFeature, f64, f64)> = in_b
        .iter()
        .map(|f| {
            let (x, z) = fa
                .dir_to_local(fb.local_to_dir(f.seat_m.x, f.seat_m.z))
                .unwrap();
            (*f, x, z)
        })
        .filter(|(_, x, z)| inner(*x, *z))
        .collect();
    assert!(from_a.len() >= 5, "{} features to compare", from_a.len());
    let ka = keys(&from_a.iter().map(|f| **f).collect::<Vec<_>>());
    let kb = keys(&from_b.iter().map(|(f, _, _)| *f).collect::<Vec<_>>());
    let differ = ka.symmetric_difference(&kb).count();
    let all = ka.union(&kb).count();
    assert!(
        differ * 5 <= all,
        "{differ} of {all} cells differ: only in A {:?}, only in B {:?}",
        ka.difference(&kb).collect::<Vec<_>>(),
        kb.difference(&ka).collect::<Vec<_>>()
    );
    let mut shared = 0;
    for f in &from_a {
        let Some((g, x, z)) = from_b
            .iter()
            .find(|(g, _, _)| (g.kind, g.seed) == (f.kind, f.seed))
        else {
            continue;
        };
        shared += 1;
        let (dx, dz) = (x - f.seat_m.x, z - f.seat_m.z);
        assert!(
            dx.hypot(dz) < 0.05,
            "{:?} {} moved {dx}, {dz}",
            f.kind,
            f.seed
        );
        // A stack or a tower is seated on the lowest drawn ground under it, which each region
        // reads from its own texels, and its height reaches from there to a top fixed by its
        // cell: the top agrees and only the buried foot differs. Arches, overhangs and ledges
        // sit on the drawn ground, so they differ by as much as the two regions' ground does
        // round them (ruling R1). Every other size agrees.
        let tall = matches!(f.kind, RockKind::SeaStack | RockKind::KarstTower);
        let top = |r: &RockFeature| r.seat_m.y + if tall { f64::from(r.dims[2]) } else { 0.0 };
        let mut gap: f64 = 0.0;
        for i in -2..=2 {
            for j in -2..=2 {
                let (px, pz) = (
                    f.seat_m.x + 20.0 * f64::from(i),
                    f.seat_m.z + 20.0 * f64::from(j),
                );
                let (qx, qz) = fb.dir_to_local(fa.local_to_dir(px, pz)).unwrap();
                let s = LodSettings::region();
                let d = drawn_ground_m(&ga, &s, px, pz, 0) - drawn_ground_m(&gb, &s, qx, qz, 0);
                gap = gap.max(f64::from(d).abs());
            }
        }
        let allowed = if tall { 0.05 } else { gap + 0.05 };
        assert!(
            (top(g) - top(f)).abs() <= allowed,
            "{:?} {} top {} against {} (ground gap {gap})",
            f.kind,
            f.seed,
            top(g),
            top(f)
        );
        let sizes = |r: &RockFeature| {
            let mut d = r.dims;
            if tall {
                d[2] = 0.0;
            }
            d
        };
        assert_eq!(sizes(g), sizes(f), "{:?} {}", f.kind, f.seed);
        assert!((g.yaw - f.yaw).abs() < 1e-3, "{:?} {} yaw", f.kind, f.seed);
    }
    let kinds: BTreeSet<RockKind> = from_a.iter().map(|f| f.kind).collect();
    println!("{shared} of {all} features of {kinds:?} agree; {differ} on an edge");
}

/// The highest ground round a rock is looked for all the way round, at its reach.
#[test]
fn the_highest_ground_is_found_on_every_side() {
    // A flat hill 5 m high and 160 m across in level ground.
    let hill = DVec2::new(700.0, -500.0);
    let g = grid(&Ground::default(), |x, z| {
        if hill.distance(DVec2::new(x, z)) < 80.0 {
            25.0
        } else {
            20.0
        }
    });
    let field = RockField::new(&g, LodSettings::region());
    for k in 0..8 {
        let at = hill - DVec2::from_angle(f64::from(k) * std::f64::consts::FRAC_PI_4) * 300.0;
        let round = |r_m| highest_ground(&field, at.x, at.y, r_m);
        assert!((round(300.0) - 25.0).abs() < 1.0, "{k}: {}", round(300.0));
        assert!((round(60.0) - 20.0).abs() < 1.0, "{k}: {}", round(60.0));
    }
}

#[test]
fn tropical_macrostrat_carbonate_outside_curated_areas_raises_karst_towers() {
    let bambui = geo_to_render(latlon_to_geo(-19.31, -45.48));
    assert!(crate::voxel::karst::area_at(-19.31, -45.48).is_none());
    assert!(
        tower_karst(bambui, YearsBp(0.0)) >= crate::voxel::karst::MACROSTRAT_CARBONATE_FLOOR,
        "Bambui Brazil should qualify via Macrostrat carbonate"
    );
    let flat = |_: f64, _: f64| 120.0;
    let t = tile(-1_500.0, -1_500.0, 3_000.0);
    let karst = Ground {
        biome: BiomeClass::TropicalRainforest,
        roughness: 0,
        water_m: None,
        centre: bambui,
        ..Ground::default()
    };
    let towers = of(&place(&grid(&karst, flat), t), RockKind::KarstTower);
    assert!(!towers.is_empty(), "expected karst towers at Bambui Brazil");
}

#[test]
fn temperate_carbonate_boosts_overhangs_without_karst_towers_and_unconsolidated_suppresses_them() {
    let dolomites = geo_to_render(latlon_to_geo(46.54, 11.83));
    let yosemite = geo_to_render(latlon_to_geo(37.74, -119.53));
    let unconsolidated = geo_to_render(latlon_to_geo(-28.125, 148.125));
    assert_eq!(tower_karst(dolomites, YearsBp(0.0)), 0.0);
    let flat = |_: f64, _: f64| 120.0;
    let humid = Ground {
        biome: BiomeClass::TemperateBroadleaf,
        roughness: 0,
        water_m: None,
        centre: dolomites,
        ..Ground::default()
    };
    assert!(
        of(
            &place(&grid(&humid, flat), tile(-1_500.0, -1_500.0, 3_000.0)),
            RockKind::KarstTower
        )
        .is_empty()
    );

    let slope_65 = |x: f64, _: f64| (1_500.0 - 0.65 * x) as f32;
    let t = tile(-1_000.0, -1_000.0, 2_000.0);
    let carb_over = of(
        &place(
            &grid(
                &Ground {
                    water_m: None,
                    centre: dolomites,
                    ..Ground::default()
                },
                slope_65,
            ),
            t,
        ),
        RockKind::Overhang,
    );
    let gran_over = of(
        &place(
            &grid(
                &Ground {
                    water_m: None,
                    centre: yosemite,
                    ..Ground::default()
                },
                slope_65,
            ),
            t,
        ),
        RockKind::Overhang,
    );
    assert!(
        carb_over.len() > gran_over.len(),
        "carbonate overhangs ({}) should exceed granite overhangs ({})",
        carb_over.len(),
        gran_over.len()
    );

    let slope_80 = |x: f64, _: f64| (1_500.0 - 0.80 * x) as f32;
    let carb_80 = of(
        &place(
            &grid(
                &Ground {
                    water_m: None,
                    centre: dolomites,
                    ..Ground::default()
                },
                slope_80,
            ),
            t,
        ),
        RockKind::Overhang,
    );
    let drift_80 = of(
        &place(
            &grid(
                &Ground {
                    water_m: None,
                    centre: unconsolidated,
                    ..Ground::default()
                },
                slope_80,
            ),
            t,
        ),
        RockKind::Overhang,
    );
    assert!(
        drift_80.len() * 4 < carb_80.len(),
        "unconsolidated overhangs ({}) should be far fewer than carbonate ({})",
        drift_80.len(),
        carb_80.len()
    );
}
