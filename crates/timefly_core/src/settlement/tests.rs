use proptest::prelude::*;

use super::city::{fabric, footprint, harappan, walls};
use super::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER};
use super::sites::{
    Ground, Refusal, decide_cell, ground_at, lattice_tier, place_documented, seed_unit_at,
    site_salt,
};
use super::*;
use crate::deep_time::{CalendarYear, YearCe};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::biome::{BiomeClass, vegetation_era};
use crate::region::frame::RegionFrame;
use crate::region::grid::{Field, RegionSpec};
use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
use crate::terrain::LodSettings;
use crate::testkit::dir;
use crate::vegetation::continent::Continent;
use crate::vegetation::kinds::SizeClass;
use crate::vegetation::lattice::lattice_cells_salted;
use crate::vegetation::place::{Plant, PlantField, class_tile_m, place_tile};

/// The Indus plain near Mohenjo-daro, 2260 BCE.
fn centre() -> RenderDir {
    dir(27.3, 68.1)
}

const AGE: YearsBp = YearsBp(4285.0);

/// A region at `centre` whose ground is `h(direction)` (so overlapping regions share it), every
/// texel `biome` with dryness raise `raise`, no water, no ice. Inner 129 texels, apron 65.
fn grid_at(
    centre: RenderDir,
    biome: BiomeClass,
    raise: u8,
    h: impl Fn(RenderDir) -> f32,
) -> RegionGrid {
    grid_at_age(centre, biome, raise, h, AGE)
}

/// [`grid_at`] at `age`.
fn grid_at_age(
    centre: RenderDir,
    biome: BiomeClass,
    raise: u8,
    h: impl Fn(RenderDir) -> f32,
    age: YearsBp,
) -> RegionGrid {
    let spec = RegionSpec {
        inner_res: 129,
        apron_res: 65,
        ..RegionSpec::new(centre, age, 1)
    };
    let basis = spec.frame().basis();
    let era = vegetation_era(age) as u8;
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut elevation = Vec::with_capacity(n);
        let step = size_m / f64::from(res - 1);
        for row in 0..res {
            for col in 0..res {
                let (x, z) = (
                    -size_m / 2.0 + f64::from(col) * step,
                    -size_m / 2.0 + f64::from(row) * step,
                );
                elevation.push(h(basis.local_to_dir(x, z)));
            }
        }
        let mut f = Field::dry(
            res,
            size_m,
            elevation,
            vec![[biome as u8, era, 0, raise]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, Continent::Eurasia as u8, 60, 255];
        }
        f
    };
    RegionGrid {
        spec,
        inner: field(129, REGION_SIZE_M),
        apron: field(65, APRON_SIZE_M),
        boulders: Vec::new(),
    }
}

/// Gently rolling ground about 60 m up, a function of the direction.
fn rolling(d: RenderDir) -> f32 {
    let v = d.0.normalize();
    (60.0 + 8.0 * (v.x * 900.0).sin() * (v.z * 700.0).cos()) as f32
}

/// The flat plain with local edits: `edit(x, z, field) ` may set water levels and ice.
fn plain() -> RegionGrid {
    grid_at(centre(), BiomeClass::HotDesert, 0, |_| 60.0)
}

/// Land use everywhere: inhabited, `density` people per km², some farming.
fn farmed(density: f32) -> impl Fn(GeoDir) -> LandUseSample {
    move |_| LandUseSample {
        density_per_km2: Some(density),
        cropland: Some(0.3),
        pasture: Some(0.2),
        built: Some(0.0),
        inhabited: Some(true),
    }
}

fn inputs<'a>(
    grid: &'a RegionGrid,
    landuse: &'a dyn Fn(GeoDir) -> LandUseSample,
    documented: &'a [DocumentedSite],
) -> SiteInputs<'a> {
    static KITS: std::sync::OnceLock<Kits> = std::sync::OnceLock::new();
    SiteInputs {
        grid,
        hydro: None,
        landuse,
        kits: KITS.get_or_init(Kits::single),
        documented,
        first_farming: Some(YearsBp(9000.0)),
    }
}

/// A 40 km square in the middle of the region.
fn middle() -> SiteTile {
    SiteTile {
        min_m: [-20_000.0, -20_000.0],
        size_m: 40_000.0,
    }
}

fn local_of(grid: &RegionGrid, d: RenderDir) -> (f64, f64) {
    grid.spec.frame().basis().dir_to_local(d).unwrap()
}

/// Sets water at `level` over every texel of both fields within `r` of local `(x, z)` whose
/// ground lies below it, the ground there lowered to `level − depth`.
fn flood(grid: &mut RegionGrid, x0: f64, z0: f64, r: f64, level: f32, depth: f32) {
    for f in [&mut grid.inner, &mut grid.apron] {
        for row in 0..f.res() {
            for col in 0..f.res() {
                let (x, z) = f.local_of(row, col);
                if (x - x0).hypot(z - z0) <= r {
                    let i = (row * f.res() + col) as usize;
                    f.elevation_m_mut()[i] = level - depth;
                    f.water_level_m_mut()[i] = level;
                }
            }
        }
    }
}

fn site_named(
    name: &str,
    lat: f64,
    lon: f64,
    area_ha: f32,
    phases: &[(f64, f64)],
) -> DocumentedSite {
    DocumentedSite {
        name: name.to_string(),
        centre: latlon_to_geo(lat, lon),
        area_ha: Some(area_ha),
        ice_free_centre: false,
        pleiades_id: None,
        ohm_id: None,
        friary_town: None,
        names: Vec::new(),
        phases: phases
            .iter()
            .map(|&(a, b)| (bce_age(a), bce_age(b)))
            .collect(),
        culture: "Harappan".to_string(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(16)))]

    /// Where nobody lived (the arrival table says not, or says nothing) no lattice site stands.
    #[test]
    fn no_settlement_where_nobody_lived(known in any::<bool>(), density in 0.0f32..500.0) {
        let g = plain();
        let lu = move |_: GeoDir| LandUseSample {
            density_per_km2: Some(density),
            cropland: Some(0.5),
            inhabited: known.then_some(false),
            ..LandUseSample::default()
        };
        prop_assert!(sites_in(&inputs(&g, &lu, &[]), middle()).is_empty());
    }
}

/// Before farming (no cropland, and older than the region's first farming entry) only camps.
#[test]
fn no_towns_before_farming() {
    let g = plain();
    let lu = |_: GeoDir| LandUseSample {
        density_per_km2: Some(80.0),
        inhabited: Some(true),
        ..LandUseSample::default()
    };
    let mut i = inputs(&g, &lu, &[]);
    i.first_farming = Some(YearsBp(3000.0));
    let sites = sites_in(&i, middle());
    assert!(!sites.is_empty());
    assert!(
        sites.iter().all(|s| s.tier == Tier::Camp && !s.farming),
        "{sites:?}"
    );
    // Once farming has come, the same density gives market towns and villages.
    i.first_farming = Some(YearsBp(9000.0));
    assert!(sites_in(&i, middle()).iter().any(|s| s.tier > Tier::Camp));
}

/// Every site stands on dry, ice-free ground no steeper than the limit.
#[test]
fn none_on_ice_water_or_steep_ground() {
    // A lake to the west, ice to the north-east, a steep slope to the south.
    let mut g = grid_at(centre(), BiomeClass::HotDesert, 0, |_| 60.0);
    flood(&mut g, -10_000.0, 0.0, 6_000.0, 61.0, 3.0);
    let basis = g.spec.frame().basis();
    for f in [&mut g.inner, &mut g.apron] {
        for row in 0..f.res() {
            for col in 0..f.res() {
                let (x, z) = f.local_of(row, col);
                let i = (row * f.res() + col) as usize;
                if x > 5_000.0 && z < -5_000.0 {
                    f.surface_mut()[i][2] = 255;
                }
                if z > 8_000.0 {
                    f.elevation_m_mut()[i] = (60.0 + 0.4 * (z - 8_000.0)) as f32;
                    f.water_level_m_mut()[i] = f.elevation_m()[i] - 50.0;
                }
            }
        }
    }
    let lu = farmed(60.0);
    let i = inputs(&g, &lu, &[]);
    let sites = sites_in(&i, middle());
    assert!(sites.len() > 20, "{}", sites.len());
    for s in &sites {
        let (x, z) = local_of(&g, s.centre);
        let (ground, wet) = ground_at(&i, s.centre, x, z);
        // Under the flood margin only on a platform up to it.
        let want = s.platform_top_m.map(|_| Refusal::Flood);
        assert_eq!(ground.refusal(wet, true), want, "{s:?} at ({x:.0}, {z:.0})");
        assert_eq!(s.platform_top_m, ground.platform_top_m(true), "{s:?}");
    }
    // The refusals are all met somewhere in the tile.
    let mut seen = std::collections::HashSet::new();
    for cell in lattice_cells_salted(&basis, middle(), SITE_CELL_M, site_salt()) {
        if let Some(r) = decide_cell(&i, &basis, &cell, &[]).refusal {
            seen.insert(r);
        }
    }
    for r in [Refusal::Water, Refusal::Ice, Refusal::Steep] {
        assert!(seen.contains(&r), "{r:?} never refused: {seen:?}");
    }
}

/// Near fresh water, a site's ground stands above the water plus the flood allowance, or (for
/// farmers, up to [`MAX_PLATFORM_M`] under it) its platform's top does; foragers' camps there are
/// refused.
#[test]
fn sites_sit_above_the_flood_margin() {
    // A lake whose shore rises 1 m per 200 m.
    let mut g = grid_at(centre(), BiomeClass::HotDesert, 0, move |d| {
        let (x, z) = RegionFrame { center: centre() }
            .basis()
            .dir_to_local(d)
            .unwrap();
        (60.0 + ((x + 8_000.0).hypot(z) - 3_000.0).max(0.0) / 200.0) as f32
    });
    flood(&mut g, -8_000.0, 0.0, 3_000.0, 62.0, 4.0);
    let basis = g.spec.frame().basis();
    let farmers = farmed(60.0);
    let foragers = |dir| LandUseSample {
        cropland: Some(0.0),
        ..farmers(dir)
    };
    let (mut raised, mut floods) = (0, 0);
    for (lu, farming) in [
        (&farmers as &dyn Fn(GeoDir) -> LandUseSample, true),
        (&foragers, false),
    ] {
        let i = SiteInputs {
            first_farming: None,
            ..inputs(&g, lu, &[])
        };
        for cell in lattice_cells_salted(&basis, middle(), SITE_CELL_M, site_salt()) {
            let d = decide_cell(&i, &basis, &cell, &[]);
            floods += usize::from(d.refusal == Some(Refusal::Flood));
            let (Some(s), Some(g)) = (d.site, d.ground) else {
                continue;
            };
            assert_eq!(s.farming, farming, "{s:?}");
            match g.flood_margin_m {
                Some(m) if g.height_m < m => {
                    assert!(farming && m - g.height_m <= MAX_PLATFORM_M, "{s:?}: {g:?}");
                    assert_eq!(s.platform_top_m, Some(m), "{s:?}: {g:?}");
                    assert!(m >= 62.0 + FLOOD_EXTRA_M, "{g:?}");
                    raised += 1;
                }
                _ => assert_eq!(s.platform_top_m, None, "{s:?}: {g:?}"),
            }
        }
    }
    assert!(
        raised > 0,
        "no farmers' site near the shore stood on a platform"
    );
    assert!(
        floods > 0,
        "no foragers' cell near the shore was refused for the flood margin"
    );
}

/// The platform's top is the flood margin, for farmers on ground under it by at most
/// [`MAX_PLATFORM_M`].
#[test]
fn platforms_raise_farmers_to_the_flood_margin() {
    let g = Ground {
        height_m: 10.0,
        slope: 0.0,
        ice: 0,
        fresh_water: true,
        coast: false,
        flood_margin_m: Some(12.0),
    };
    assert_eq!(g.platform_top_m(true), Some(12.0));
    assert_eq!(g.platform_top_m(false), None);
    assert_eq!(
        Ground {
            height_m: 12.5,
            ..g
        }
        .platform_top_m(true),
        None
    );
    assert_eq!(
        Ground {
            height_m: 12.0 - MAX_PLATFORM_M - 0.1,
            ..g
        }
        .platform_top_m(true),
        None
    );
    assert_eq!(
        Ground {
            flood_margin_m: None,
            ..g
        }
        .platform_top_m(true),
        None
    );
}

/// The density picks the lattice tier (D7's table).
#[test]
fn density_sets_the_tier() {
    let lu = farmed(0.0)(latlon_to_geo(0.0, 0.0));
    assert_eq!(lattice_tier(&lu, 1.0, true, true), Tier::Camp);
    assert_eq!(lattice_tier(&lu, 5.0, true, true), Tier::Hamlet);
    assert_eq!(lattice_tier(&lu, 20.0, true, true), Tier::Village);
    assert_eq!(lattice_tier(&lu, 60.0, true, true), Tier::MarketTown);
    assert_eq!(lattice_tier(&lu, 60.0, true, false), Tier::Village);
    assert_eq!(lattice_tier(&lu, 60.0, false, true), Tier::Camp);
    let bare = LandUseSample {
        cropland: Some(0.0),
        pasture: Some(0.0),
        ..lu
    };
    assert_eq!(lattice_tier(&bare, 5.0, true, true), Tier::Camp);
    // And in placement: denser land holds more and bigger sites.
    let g = plain();
    let count = |d: f32| {
        let lu = farmed(d);
        let sites = sites_in(&inputs(&g, &lu, &[]), middle());
        (sites.len(), sites.iter().map(|s| s.tier).max())
    };
    // Farmers' density is floored at the stand-in (R22), so 3 per km² places as 12 does.
    let (floored, sparse, dense) = (count(3.0), count(12.0), count(35.0));
    assert_eq!(floored, sparse);
    assert!(dense.0 > sparse.0, "{sparse:?} {dense:?}");
    assert_eq!(sparse.1, Some(Tier::Village));
    assert_eq!(dense.1, Some(Tier::Village));
}

/// The SAT test for two oriented rectangles, shrunk by `eps` (touching is not overlapping).
fn overlap(a: &OrientedRect, b: &OrientedRect, eps: f64) -> bool {
    let (ca, cb) = (a.corners(), b.corners());
    for r in [a, b] {
        let (s, c) = r.yaw.sin_cos();
        for axis in [[c, -s], [s, c]] {
            let proj = |pts: &[[f64; 2]; 4]| {
                pts.iter()
                    .map(|p| p[0] * axis[0] + p[1] * axis[1])
                    .fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            let ((a0, a1), (b0, b1)) = (proj(&ca), proj(&cb));
            if a1 - eps <= b0 || b1 - eps <= a0 {
                return false;
            }
        }
    }
    true
}

fn a_site(tier: Tier, seed: u32, buildings: u32, city: bool) -> Site {
    Site {
        origin: SiteOrigin::Documented(0),
        tier,
        kit: KitId(0),
        centre: centre(),
        seed,
        buildings,
        city,
        farming: true,
        platform_top_m: None,
        setting: Setting::OPEN,
        style: Style::Grid,
        room_m: Some(params::ROOM_REACH_M / 2.0),
    }
}

/// Open ground, or an axis any way with up to the most stretch.
fn settings() -> impl Strategy<Value = Setting> {
    prop_oneof![
        Just(Setting::OPEN),
        (0.0..std::f64::consts::PI, 1.0..2.5f64).prop_map(|(yaw, stretch)| Setting {
            axis_yaw: Some(yaw),
            stretch,
        }),
    ]
}

fn styles() -> impl Strategy<Value = Style> {
    prop_oneof![
        Just(Style::Grid),
        Just(Style::Packed),
        Just(Style::Longhouses),
        Just(Style::Ring),
        Just(Style::Tell),
        Just(Style::Hippodamian),
        Just(Style::Castrum),
        Just(Style::Wards),
        Just(Style::Plaza),
        Just(Style::Medieval),
        Just(Style::Medina),
        Just(Style::Colonial),
        Just(Style::Modern),
        Just(Style::Metro),
        Just(Style::Spheres),
        Just(Style::Terraces),
        Just(Style::TempleTown),
        Just(Style::Malagasy),
        Just(Style::Kampong),
        Just(Style::Homesteads),
        Just(Style::Machi),
    ]
}

fn tiers() -> impl Strategy<Value = Tier> {
    prop_oneof![
        Just(Tier::Camp),
        Just(Tier::Hamlet),
        Just(Tier::Village),
        Just(Tier::MarketTown),
        Just(Tier::Town),
    ]
}

/// The distance from `p` to `r`'s outline (0 inside).
fn rect_distance(r: &OrientedRect, p: [f64; 2]) -> f64 {
    let [u, v] = r.to_local(p[0], p[1]);
    let (du, dv) = (
        (u.abs() - r.half[0]).max(0.0),
        (v.abs() - r.half[1]).max(0.0),
    );
    du.hypot(dv)
}

fn segments_touch(a: &Path, b: &Path) -> bool {
    let near = |p: &Path, q: [f64; 2]| {
        p.points
            .windows(2)
            .any(|w| field::segment_distance(w[0], w[1], q) <= 0.5)
    };
    a.points.iter().any(|&q| near(b, q))
        || b.points.iter().any(|&q| near(a, q))
        || a.points
            .windows(2)
            .any(|s| b.points.windows(2).any(|t| crosses(s[0], s[1], t[0], t[1])))
}

fn crosses(p1: [f64; 2], p2: [f64; 2], q1: [f64; 2], q2: [f64; 2]) -> bool {
    let cross = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let (d1, d2) = (cross(q1, q2, p1), cross(q1, q2, p2));
    let (d3, d4) = (cross(p1, p2, q1), cross(p1, p2, q2));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(48)))]

    #[test]
    fn footprints_never_overlap(tier in tiers(), seed in any::<u32>(), n in 1u32..400, city in any::<bool>(), setting in settings(), style in styles()) {
        let l = layout(&Site { setting, style, ..a_site(tier, seed, n, city) });
        prop_assert_eq!(l.buildings.len(), n as usize);
        for (i, a) in l.buildings.iter().enumerate() {
            for b in &l.buildings[i + 1..] {
                prop_assert!(!overlap(&a.footprint, &b.footprint, 1e-6), "{:?} {:?}", a, b);
            }
        }
    }

    /// Every building touches a path, and the paths form one network.
    #[test]
    fn paths_connect_every_building(tier in tiers(), seed in any::<u32>(), n in 1u32..300, setting in settings(), style in styles()) {
        let l = layout(&Site { setting, style, ..a_site(tier, seed, n, false) });
        for b in &l.buildings {
            prop_assert!(
                l.paths.iter().any(|p| p.points.iter().any(|&q| rect_distance(&b.footprint, q) <= 0.5)),
                "{:?} reaches no path", b
            );
        }
        let mut reached = vec![false; l.paths.len()];
        let mut stack = vec![0usize];
        reached[0] = true;
        while let Some(k) = stack.pop() {
            for j in 0..l.paths.len() {
                if !reached[j] && segments_touch(&l.paths[k], &l.paths[j]) {
                    reached[j] = true;
                    stack.push(j);
                }
            }
        }
        prop_assert!(reached.iter().all(|&r| r), "{} of {} paths reached", reached.iter().filter(|&&r| r).count(), reached.len());
    }
}

#[test]
fn layout_is_a_pure_function_of_its_inputs() {
    let s = a_site(Tier::Village, 7, 40, false);
    assert_eq!(layout(&s), layout(&s));
    assert_ne!(layout(&s), layout(&Site { seed: 8, ..s }));
    // The centre doesn't enter: the layout is in the site's own frame.
    assert_eq!(
        layout(&s),
        layout(&Site {
            centre: dir(10.0, 10.0),
            ..s
        })
    );
    assert!(!layout(&s).fields.is_empty());
    assert!(
        layout(&Site {
            farming: false,
            ..s
        })
        .fields
        .is_empty()
    );
}

/// Plants keep off footprints and paths.
#[test]
fn plants_skip_reserved_ground() {
    let g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let mut site = a_site(Tier::Village, 3, 60, false);
    site.centre = g.spec.frame().local_to_dir(100.0, 100.0);
    let basis = g.spec.frame().basis();
    let field = SettlementField::new(&basis, &[(site, layout(&site))]);
    assert_eq!(field.buildings().len(), 60);
    let plain = PlantField::new(&g, LodSettings::region());
    let with = PlantField {
        settlements: Some(&field),
        ..plain
    };
    for class in [SizeClass::Tree, SizeClass::Shrub, SizeClass::Ground] {
        let step = class_tile_m(class);
        let mut skipped = 0;
        for k in 0..((300.0 / step) as i32).max(1) {
            for j in 0..((300.0 / step) as i32).max(1) {
                let t = SiteTile {
                    min_m: [-50.0 + step * f64::from(k), -50.0 + step * f64::from(j)],
                    size_m: step,
                };
                let (a, b) = (place_tile(&plain, class, t), place_tile(&with, class, t));
                assert!(b.iter().all(|p| !field.reserved(p.local_m.x, p.local_m.z)));
                assert!(b.iter().all(|p| a.contains(p)));
                skipped += a.len() - b.len();
            }
        }
        assert!(skipped > 0, "{class:?}: nothing skipped");
    }
    // A building's centre is reserved, as is a point on a street; far away nothing is.
    let b = field.buildings()[0].footprint.centre;
    assert!(field.reserved(b[0], b[1]));
    assert!(!field.reserved(5_000.0, 5_000.0));
    assert_eq!(field.buildings_near(b[0], b[1], 1.0).count(), 1);
}

/// Plants and boulders keep off the region's built works (landmark plan D3), with no
/// settlement near.
#[test]
fn plants_skip_works() {
    let g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let khufu = crate::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "giza-khufu")
        .unwrap();
    let placed = crate::landmarks::Placed {
        entry: khufu,
        stage: &khufu.stages[0],
        centre: bevy_math::DVec2::new(100.0, 100.0),
        axis: bevy_math::DVec2::new(0.0, -1.0),
        half: bevy_math::DVec2::splat(115.0),
        precinct: None,
        ruins: None,
    };
    let works = std::sync::Arc::new(crate::works::Works::of([crate::works::Work::Landmark(
        placed,
    )]));
    let field = SettlementField::default().with_works(works.clone());
    assert!(field.reserved(100.0, 100.0));
    assert!(field.cleared(100.0, 100.0));
    assert!(field.in_crown_reach(100.0 + 115.0 + 10.0, 100.0));
    assert!(!field.reserved(100.0 + 115.0 + 10.0, 100.0));
    let plain = PlantField::new(&g, LodSettings::region());
    let with = PlantField {
        settlements: Some(&field),
        ..plain
    };
    for class in [
        SizeClass::Tree,
        SizeClass::Shrub,
        SizeClass::Ground,
        SizeClass::Boulder,
    ] {
        let step = class_tile_m(class);
        let mut skipped = 0;
        for k in 0..((300.0 / step) as i32).max(1) {
            for j in 0..((300.0 / step) as i32).max(1) {
                let t = SiteTile {
                    min_m: [-50.0 + step * f64::from(k), -50.0 + step * f64::from(j)],
                    size_m: step,
                };
                let (a, b) = (place_tile(&plain, class, t), place_tile(&with, class, t));
                assert!(b.iter().all(|p| !works.reserved(p.local_m.x, p.local_m.z)));
                assert!(b.iter().all(|p| a.contains(p)));
                skipped += a.len() - b.len();
            }
        }
        assert!(skipped > 0, "{class:?}: nothing skipped");
    }
}

#[test]
fn boulders_keep_off_solar_farms() {
    use crate::region::land_cover::Survey;
    use crate::settlement::solar::{Kind, Rows};
    let mut g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let tile = SiteTile {
        min_m: [-600.0; 2],
        size_m: class_tile_m(SizeClass::Boulder),
    };
    let stones = |g: &RegionGrid| {
        let field = PlantField::new(g, LodSettings::region());
        place_tile(&field, SizeClass::Boulder, tile).len()
    };
    assert!(stones(&g) > 0);
    let code = 6 | Rows::at(Kind::Fixed, 0, 40.).code();
    let far = 9_000.0;
    g.inner.set_surveyed_land(Survey::from_rows(vec![
        [-far, -far, far, -far],
        [0., far, code as f32, -2.],
    ]));
    assert_eq!(stones(&g), 0);
}

/// Between a solar farm's rows the wild grass is kept short.
#[test]
fn grass_is_short_on_solar_farms() {
    use crate::region::land_cover::Survey;
    use crate::settlement::solar::{Kind, Rows};
    let mut g = grid_at(centre(), BiomeClass::Steppe, 0, rolling);
    let tile = SiteTile {
        min_m: [-60.0; 2],
        size_m: class_tile_m(SizeClass::Ground),
    };
    let tallest = |g: &RegionGrid| {
        let field = PlantField::new(g, LodSettings::region());
        let plants = place_tile(&field, SizeClass::Ground, tile);
        assert!(!plants.is_empty());
        plants.iter().map(|p| p.height_m).fold(0.0f32, f32::max)
    };
    assert!(tallest(&g) > 0.5);
    let code = 6 | Rows::at(Kind::Fixed, 0, 40.).code();
    let far = 9_000.0;
    g.inner.set_surveyed_land(Survey::from_rows(vec![
        [-far, -far, far, -far],
        [0., far, code as f32, -2.],
    ]));
    assert!(tallest(&g) <= 0.2);
}

/// Field boulders keep off a town's built-up ground and off a village's footprints and paths;
/// those outside are unchanged.
#[test]
fn boulders_keep_off_towns() {
    let g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let basis = g.spec.frame().basis();
    let mut town = a_site(Tier::Town, 5, 400, false);
    town.centre = g.spec.frame().local_to_dir(0.0, 0.0);
    let mut village = a_site(Tier::Village, 3, 60, false);
    village.centre = g.spec.frame().local_to_dir(1_500.0, 0.0);
    let field = SettlementField::new(
        &basis,
        &[(town, layout(&town)), (village, layout(&village))],
    );
    // The town's buildings lie on its built-up ground; the village has none.
    for b in field.buildings() {
        let [x, z] = b.footprint.centre;
        assert_eq!(field.urban(x, z), x < 750.0, "({x}, {z})");
    }
    assert!(!field.urban(5_000.0, 5_000.0));
    let plain = PlantField::new(&g, LodSettings::region());
    let with = PlantField {
        settlements: Some(&field),
        ..plain
    };
    let step = class_tile_m(SizeClass::Boulder);
    let (mut kept, mut skipped, mut between) = (0, 0, 0);
    for k in 0..((2_400.0 / step) as i32) {
        for j in 0..((1_200.0 / step) as i32) {
            let t = SiteTile {
                min_m: [-600.0 + step * f64::from(k), -600.0 + step * f64::from(j)],
                size_m: step,
            };
            let (a, b) = (
                place_tile(&plain, SizeClass::Boulder, t),
                place_tile(&with, SizeClass::Boulder, t),
            );
            let off = |p: &&Plant| {
                !field.reserved(p.local_m.x, p.local_m.z) && !field.urban(p.local_m.x, p.local_m.z)
            };
            let outside: Vec<_> = a.iter().filter(off).copied().collect();
            assert_eq!(b, outside, "{t:?}");
            kept += b.len();
            skipped += a.len() - b.len();
            // Boulders that would lie between the town's houses, off its footprints and paths.
            between += a
                .iter()
                .filter(|p| field.urban(p.local_m.x, p.local_m.z))
                .filter(|p| !field.reserved(p.local_m.x, p.local_m.z))
                .count();
        }
    }
    assert!(kept > 0 && skipped > 0, "kept {kept}, skipped {skipped}");
    assert!(
        between > 0,
        "no boulders between the town's houses to keep off"
    );
}

/// A village grazes the field parcels round its outline: any parcel within
/// TOWN_PARCEL_MARGIN_M of it, and none far off.
#[test]
fn a_village_grazes_the_parcels_round_it() {
    let g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let basis = g.spec.frame().basis();
    let mut village = a_site(Tier::Village, 3, 60, false);
    village.centre = g.spec.frame().local_to_dir(100.0, 100.0);
    let field = SettlementField::new(&basis, &[(village, layout(&village))]);
    let (_, outline) = field.painted_land().find(|(_, o)| o.is_some()).unwrap();
    let outline = *outline.unwrap();
    let [cx, cz] = outline.centre;
    for b in field.buildings() {
        let [x, z] = b.footprint.centre;
        assert!(field.grazes_parcel(x, z));
    }
    let margin = super::params::TOWN_PARCEL_MARGIN_M;
    for k in 0..24 {
        let a = f64::from(k) * std::f64::consts::TAU / 24.0;
        let (dx, dz) = (a.cos(), a.sin());
        let r = outline.radius_toward(cx + dx, cz + dz);
        // Just past the outline, its parcel is within the margin.
        let (x, z) = (cx + dx * (r + margin - 1.0), cz + dz * (r + margin - 1.0));
        assert!(field.grazes_parcel(x, z), "{a}");
        // A parcel diagonal past the margin, none is.
        let far = r + margin + f64::from(crate::landuse::parcels::MAX_PARCEL_DIAGONAL_M) + 1.0;
        assert!(!field.grazes_parcel(cx + dx * far, cz + dz * far), "{a}");
    }
}

/// Trees keep off a village's clearing, between its houses and a few metres beyond, and their
/// crowns' clearance round it, and stand as before outside that; shrubs and ground cover still
/// grow between the houses.
#[test]
fn trees_keep_off_clearings() {
    let g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let basis = g.spec.frame().basis();
    let mut village = a_site(Tier::Village, 3, 60, false);
    village.centre = g.spec.frame().local_to_dir(100.0, 100.0);
    let field = SettlementField::new(&basis, &[(village, layout(&village))]);
    for b in field.buildings() {
        let [x, z] = b.footprint.centre;
        assert!(field.cleared(x, z));
    }
    assert!(!field.cleared(5_000.0, 5_000.0));
    let plain = PlantField::new(&g, LodSettings::region());
    let with = PlantField {
        settlements: Some(&field),
        ..plain
    };
    let open = |p: &&Plant| !field.reserved(p.local_m.x, p.local_m.z);
    for (class, felled) in [(SizeClass::Tree, true), (SizeClass::Shrub, false)] {
        let step = class_tile_m(class);
        let (mut kept, mut cleared_kept) = (0, 0);
        for k in 0..((400.0 / step) as i32).max(1) {
            for j in 0..((400.0 / step) as i32).max(1) {
                let t = SiteTile {
                    min_m: [-100.0 + step * f64::from(k), -100.0 + step * f64::from(j)],
                    size_m: step,
                };
                let (a, b) = (place_tile(&plain, class, t), place_tile(&with, class, t));
                let expected: Vec<_> = a
                    .iter()
                    .filter(open)
                    .filter(|p| {
                        if felled {
                            !field.in_crown_reach(p.local_m.x, p.local_m.z)
                        } else {
                            !field.near_building(p.local_m.x, p.local_m.z, 2.5)
                        }
                    })
                    .copied()
                    .collect();
                assert_eq!(b, expected, "{class:?} {t:?}");
                kept += b.len();
                cleared_kept += b
                    .iter()
                    .filter(|p| field.cleared(p.local_m.x, p.local_m.z))
                    .count();
            }
        }
        assert!(kept > 0, "{class:?}");
        assert_eq!(
            cleared_kept == 0,
            felled,
            "{class:?}: {cleared_kept} in the clearing"
        );
    }
}

/// The distant crowns keep off a village's clearing as the near trees do (the bug shot of
/// 2026-12-05: crowns stood among a Fenland ring village's houses), and stand as before
/// outside it.
#[test]
fn distant_crowns_keep_off_clearings() {
    use crate::vegetation::lattice::TileRect;
    use crate::vegetation::place::TilePlacer;
    let g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let basis = g.spec.frame().basis();
    let mut village = a_site(Tier::Village, 3, 60, false);
    village.centre = g.spec.frame().local_to_dir(100.0, 100.0);
    let field = SettlementField::new(&basis, &[(village, layout(&village))]);
    let plain = PlantField::new(&g, LodSettings::region());
    let with = PlantField {
        settlements: Some(&field),
        ..plain
    };
    let crowns = |f: &PlantField, tile: TileRect| {
        let mut placer = TilePlacer::canopy(f, tile);
        while !placer.step(f, 64) {}
        placer.finish()
    };
    let (mut kept, mut felled) = (0, 0);
    for k in 0..4 {
        for j in 0..4 {
            let tile = TileRect {
                min_m: [-300.0 + 192.0 * f64::from(k), -300.0 + 192.0 * f64::from(j)],
                size_m: 192.0,
            };
            let (a, b) = (crowns(&plain, tile), crowns(&with, tile));
            let open = |p: &&Plant| {
                !field.reserved(p.local_m.x, p.local_m.z)
                    && !field.in_crown_reach(p.local_m.x, p.local_m.z)
            };
            let expected: Vec<_> = a.iter().filter(open).copied().collect();
            assert_eq!(b, expected, "{tile:?}");
            kept += b.len();
            felled += a.len() - b.len();
        }
    }
    assert!(kept > 0 && felled > 0, "kept {kept}, felled {felled}");
}

/// Overlapping regions decide the same sites, apart from cells whose keep value lies at the
/// edge of their probability (the regions' slopes differ by their texel lattices), and lay
/// out each shared site identically, in the same place.
fn overlapping_regions_agree(dx: f64, dz: f64, phase: f64) {
    let lu = farmed(30.0);
    let h = move |d: RenderDir| {
        let v = d.0.normalize();
        (60.0 + 8.0 * (v.x * 900.0 + phase).sin() * (v.z * 700.0).cos()) as f32
    };
    let a = grid_at(centre(), BiomeClass::HotDesert, 0, h);
    let b_centre = a.spec.frame().local_to_dir(dx, dz);
    let b = grid_at(b_centre, BiomeClass::HotDesert, 0, h);
    let (ia, ib) = (inputs(&a, &lu, &[]), inputs(&b, &lu, &[]));
    let (ba, bb) = (a.spec.frame().basis(), b.spec.frame().basis());
    // A tile of A's, halfway to B's centre, that lies inside both inner fields.
    let tile = SiteTile {
        min_m: [dx / 2.0 - 20_000.0, dz / 2.0 - 20_000.0],
        size_m: 40_000.0,
    };
    let mut shared = 0;
    for cell in lattice_cells_salted(&ba, tile, SITE_CELL_M, site_salt()) {
        let (da, db) = (
            decide_cell(&ia, &ba, &cell, &[]),
            decide_cell(&ib, &bb, &cell, &[]),
        );
        match (da.site, db.site) {
            (Some(sa), Some(sb)) => {
                assert_eq!(sa, sb);
                shared += 1;
                let (fa, fb) = (
                    SettlementField::new(&ba, &[(sa, layout(&sa))]),
                    SettlementField::new(&bb, &[(sb, layout(&sb))]),
                );
                for (x, y) in fa.buildings().iter().zip(fb.buildings()) {
                    let da = ba.local_to_dir(x.footprint.centre[0], x.footprint.centre[1]);
                    let db = bb.local_to_dir(y.footprint.centre[0], y.footprint.centre[1]);
                    assert!(sites::angle_m(da.0, db.0) < 0.05, "{x:?} {y:?}");
                    assert_eq!(x.footprint.half, y.footprint.half);
                }
            }
            (None, None) => {}
            _ => {
                let p = da.p.max(db.p);
                assert!(
                    (da.keep - p).abs() < 0.1 * p.max(0.01),
                    "{cell:?}: {da:?} against {db:?}"
                );
            }
        }
    }
    assert!(shared > 10, "{shared}");
}

// A tiny change in sampled slope used to switch cell (6326, 4767) between
// a ten-building hamlet and a 39-building village.
#[test]
fn overlapping_regions_keep_the_same_tier_at_the_hamlet_boundary() {
    overlapping_regions_agree(-54_806.897_164_457_71, 63_639.619_885_919_536, 0.0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(6)))]

    #[test]
    fn overlapping_regions_place_the_same_sites_and_footprints(
        dx in -80_000.0f64..80_000.0,
        dz in -80_000.0f64..80_000.0,
        phase in 0.0f64..std::f64::consts::TAU,
    ) {
        overlapping_regions_agree(dx, dz, phase);
    }
}

/// Sites read no climate: regions differing only in their biomes and dryness raise agree.
#[test]
fn sites_ignore_the_regional_dryness_raise() {
    let lu = farmed(30.0);
    let a = grid_at(centre(), BiomeClass::HotDesert, 0, rolling);
    let b = grid_at(centre(), BiomeClass::Steppe, 90, rolling);
    assert_eq!(
        sites_in(&inputs(&a, &lu, &[]), middle()),
        sites_in(&inputs(&b, &lu, &[]), middle())
    );
}

#[test]
fn documented_sites_are_placed_at_their_coordinates() {
    let g = plain();
    let site = site_named("Testpur", 27.35, 68.15, 20.0, &[(2600.0, 1900.0)]);
    let lu = farmed(0.5);
    let docs = [site.clone()];
    let i = inputs(&g, &lu, &docs);
    let found: Vec<Site> = sites_in(&i, middle())
        .into_iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Documented(_)))
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].centre,
        RenderDir(geo_to_render(site.centre).0.normalize())
    );
    assert_eq!(found[0].tier, Tier::Town);
    assert_eq!(found[0].buildings, 600);
    // Documented sites skip the population gate: nobody "lives" there in the land use.
    let empty = |_: GeoDir| LandUseSample::default();
    let i = inputs(&g, &empty, &docs);
    assert_eq!(sites_in(&i, middle()).len(), 1);
}

#[test]
fn documented_sites_follow_their_phase_dates() {
    let s = site_named(
        "Phased",
        27.3,
        68.1,
        5.0,
        &[(3200.0, 2600.0), (2400.0, 2000.0)],
    );
    assert!(s.occupied(bce_age(2800.0)));
    assert!(s.occupied(AGE)); // 2260 BCE
    assert!(!s.occupied(bce_age(2500.0)));
    assert!(!s.occupied(bce_age(1900.0)));
    assert!(!s.occupied(bce_age(3300.0)));
    let g = plain();
    let lu = farmed(0.5);
    let docs = [site_named("Late", 27.3, 68.1, 5.0, &[(1900.0, 1300.0)])];
    assert!(
        !sites_in(&inputs(&g, &lu, &docs), middle())
            .iter()
            .any(|s| matches!(s.origin, SiteOrigin::Documented(_)))
    );
}

#[test]
fn documented_tier_follows_area() {
    let tier = |ha: f32| site_named("x", 0.0, 0.0, ha, &[(1.0, 0.0)]).tier();
    assert_eq!(tier(1.0), Tier::Village);
    assert_eq!(tier(4.7), Tier::MarketTown);
    assert_eq!(tier(11.5), Tier::Town);
    assert_eq!(tier(250.0), Tier::Town);
    assert!(!site_named("x", 0.0, 0.0, 49.0, &[(1.0, 0.0)]).city());
    assert!(site_named("x", 0.0, 0.0, 50.0, &[(1.0, 0.0)]).city());
}

/// A chosen city takes the Harappan plan: a citadel mound in the west with its great buildings
/// on it, and a lower town of houses of many sizes and both forms, every building counted.
#[test]
fn cities_are_laid_out_on_the_harappan_plan() {
    let g = plain();
    let lu = farmed(0.5);
    let docs = [site_named("Big", 27.3, 68.1, 120.0, &[(2600.0, 1900.0)])];
    let i = inputs(&g, &lu, &docs);
    let city = sites_in(&i, middle())[0];
    assert!(city.city && city.tier == Tier::Town);
    let l = layout(&city);
    assert_eq!(l.buildings.len(), 3_600);
    let mounds: Vec<_> = l
        .buildings
        .iter()
        .filter(|b| b.form == layout::FORM_MOUND)
        .collect();
    assert_eq!(mounds.len(), 1);
    let mound = mounds[0];
    assert!((mound.height_m - harappan::MOUND_HEIGHT_M).abs() < 1e-6);
    let on: Vec<_> = l
        .buildings
        .iter()
        .filter(|b| harappan::stands_on(mound, b))
        .collect();
    // The four halls and houses along the citadel's street, all inside its edge.
    assert!(on.len() >= 10, "{}", on.len());
    for b in &on {
        for [x, z] in b.footprint.corners() {
            let [u, v] = mound.footprint.to_local(x, z);
            assert!(
                u.abs() <= mound.footprint.half[0] - harappan::MOUND_EDGE_M + 1e-6
                    && v.abs() <= mound.footprint.half[1] - harappan::MOUND_EDGE_M + 1e-6,
                "{b:?}"
            );
        }
    }
    // The citadel lies west of the lower town.
    let town: Vec<_> = l
        .buildings
        .iter()
        .filter(|b| b.form != layout::FORM_MOUND && !harappan::stands_on(mound, b))
        .collect();
    let mean_x = town.iter().map(|b| b.footprint.centre[0]).sum::<f64>() / town.len() as f64;
    assert!(mound.footprint.centre[0] < mean_x - 200.0);
    // Houses of many sizes, both forms, one storey and two.
    let areas: Vec<f64> = town
        .iter()
        .map(|b| 4.0 * b.footprint.half[0] * b.footprint.half[1])
        .collect();
    let (lo, hi) = areas
        .iter()
        .fold((f64::MAX, 0.0f64), |(lo, hi), &a| (lo.min(a), hi.max(a)));
    assert!(lo < 80.0 && hi > 400.0, "{lo} {hi}");
    let mut distinct: Vec<i64> = areas.iter().map(|a| (a / 10.0) as i64).collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(distinct.len() > 30, "{}", distinct.len());
    let courtyards = town
        .iter()
        .filter(|b| b.form == FORM_COURTYARD_HOUSE)
        .count();
    let blocks = town.iter().filter(|b| b.form == layout::FORM_HOUSE).count();
    assert!(
        courtyards > town.len() / 10 && blocks > town.len() / 10,
        "{courtyards} {blocks}"
    );
    assert!(town.iter().any(|b| b.height_m < 5.0) && town.iter().any(|b| b.height_m > 6.0));
}

/// A city's footprints never overlap, but for the buildings on the mound; every building
/// touches a path, the paths form one network, and the plan stays within the shell's reach
/// (`SITE_REACH_M`, 2 km) at the largest city in the table (Rakhigarhi, 350 ha).
#[test]
fn a_citys_footprints_and_paths_hold_together() {
    for (seed, n) in [(5u32, 600u32), (7, 1_932), (11, 10_500)] {
        let site = Site {
            city: true,
            ..a_site(Tier::Town, seed, n, true)
        };
        let l = layout(&site);
        assert_eq!(l.buildings.len(), n as usize);
        let mound = *l
            .buildings
            .iter()
            .find(|b| b.form == layout::FORM_MOUND)
            .expect("mound");
        // Footprints by grid cell, so the pairs checked are only near ones.
        let cell = 60.0;
        let mut cells: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
        for (k, b) in l.buildings.iter().enumerate() {
            if b.form == layout::FORM_MOUND {
                continue;
            }
            let [x, z] = b.footprint.centre;
            cells
                .entry(((x / cell).floor() as i64, (z / cell).floor() as i64))
                .or_default()
                .push(k);
        }
        for (&(cx, cz), ks) in &cells {
            for &a in ks {
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        for &b in cells.get(&(cx + dx, cz + dz)).into_iter().flatten() {
                            if b > a {
                                let (fa, fb) =
                                    (&l.buildings[a].footprint, &l.buildings[b].footprint);
                                assert!(!overlap(fa, fb, 1e-6), "{fa:?} {fb:?}");
                            }
                        }
                    }
                }
            }
        }
        for b in &l.buildings {
            if b.form != layout::FORM_MOUND && !harappan::stands_on(&mound, b) {
                assert!(!overlap(&mound.footprint, &b.footprint, 1e-6), "{b:?}");
            }
        }
        // Every building touches a path (by grid cell of path points too).
        let mut points: std::collections::HashMap<(i64, i64), Vec<[f64; 2]>> = Default::default();
        for p in &l.paths {
            for w in p.points.windows(2) {
                let len = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
                let steps = (len / 0.5).ceil().max(1.0) as usize;
                for k in 0..=steps {
                    let t = k as f64 / steps as f64;
                    let q = [
                        w[0][0] + (w[1][0] - w[0][0]) * t,
                        w[0][1] + (w[1][1] - w[0][1]) * t,
                    ];
                    points
                        .entry(((q[0] / cell).floor() as i64, (q[1] / cell).floor() as i64))
                        .or_default()
                        .push(q);
                }
            }
        }
        for b in &l.buildings {
            let [x, z] = b.footprint.centre;
            let (cx, cz) = ((x / cell).floor() as i64, (z / cell).floor() as i64);
            let reach = (b.footprint.half[0].hypot(b.footprint.half[1]) / cell).ceil() as i64 + 1;
            let touches = (-reach..=reach).any(|dx| {
                (-reach..=reach).any(|dz| {
                    points
                        .get(&(cx + dx, cz + dz))
                        .into_iter()
                        .flatten()
                        .any(|&q| rect_distance(&b.footprint, q) <= 0.5)
                })
            });
            assert!(touches, "{b:?} reaches no path");
        }
        // One network: union the paths whose segments touch (near ones by cell).
        let mut parent: Vec<usize> = (0..l.paths.len()).collect();
        fn find(p: &mut [usize], k: usize) -> usize {
            let mut r = k;
            while p[r] != r {
                r = p[r];
            }
            p[k] = r;
            r
        }
        let mut by_cell: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
        for (k, p) in l.paths.iter().enumerate() {
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for q in &p.points {
                lo = [lo[0].min(q[0]), lo[1].min(q[1])];
                hi = [hi[0].max(q[0]), hi[1].max(q[1])];
            }
            for cx in (lo[0] / cell).floor() as i64..=(hi[0] / cell).floor() as i64 {
                for cz in (lo[1] / cell).floor() as i64..=(hi[1] / cell).floor() as i64 {
                    by_cell.entry((cx, cz)).or_default().push(k);
                }
            }
        }
        for ks in by_cell.values() {
            for (i, &a) in ks.iter().enumerate() {
                for &b in &ks[i + 1..] {
                    if find(&mut parent, a) != find(&mut parent, b)
                        && segments_touch(&l.paths[a], &l.paths[b])
                    {
                        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                        parent[ra] = rb;
                    }
                }
            }
        }
        let root = find(&mut parent, 0);
        let apart = (0..l.paths.len())
            .filter(|&k| find(&mut parent, k) != root)
            .count();
        assert_eq!(apart, 0, "{apart} of {} paths apart", l.paths.len());
        let reach = layout_radius_m(&l);
        assert!(reach < 2_000.0, "{n}: {reach}");
    }
}

/// Every chosen city in the shipped table is Harappan, the plan [`city`] draws.
#[test]
fn every_shipped_city_is_harappan() {
    for s in shipped_sites().iter().filter(|s| s.city()) {
        assert_eq!(s.culture, "Harappan", "{}", s.name);
    }
}

#[test]
fn generated_sites_keep_clear_of_documented_ones() {
    let g = plain();
    let lu = farmed(60.0);
    // Put the documented site on a lattice site that stands without it.
    let free = sites_in(&inputs(&g, &lu, &[]), middle());
    assert!(free.len() > 20);
    let taken = free[free.len() / 2].centre;
    let mut doc = site_named("Clear", 0.0, 0.0, 40.0, &[(2600.0, 1900.0)]);
    doc.centre = render_to_geo(taken);
    let reach = doc.radius_m() + DOCUMENTED_CLEARANCE_M;
    let docs = [doc];
    let sites = sites_in(&inputs(&g, &lu, &docs), middle());
    let lattice: Vec<&Site> = sites
        .iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Lattice(_)))
        .collect();
    assert!(lattice.len() > 20);
    for s in &lattice {
        assert!(sites::angle_m(s.centre.0, taken.0) >= reach);
    }
    // Sites beyond the clearance are the ones that stood without it.
    let beyond: Vec<RenderDir> = free
        .iter()
        .filter(|s| sites::angle_m(s.centre.0, taken.0) >= reach)
        .map(|s| s.centre)
        .collect();
    assert_eq!(lattice.iter().map(|s| s.centre).collect::<Vec<_>>(), beyond);
}

/// A documented site the era's water covers moves to the nearest dry ground within the shift
/// limit, or is reported by name.
#[test]
fn a_covered_documented_site_is_moved_or_reported() {
    let mut g = plain();
    let basis = g.spec.frame().basis();
    // One lake texel a texel east of the centre wets the cells round it, from x = 0 to two
    // texels east: Shore stands 450 m inside them, so dry ground lies 450 m west. A wide lake
    // covers Drowned.
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(450.0, 0.0)));
    let shore = site_named("Shore", lat, lon, 5.0, &[(2600.0, 1900.0)]);
    let deep = site_named("Drowned", 27.3, 67.7, 5.0, &[(2600.0, 1900.0)]);
    let (dx, dz) = local_of(&g, geo_to_render(deep.centre));
    flood(&mut g, TEXEL_M, 0.0, 100.0, 61.0, 3.0);
    flood(&mut g, dx, dz, 9_000.0, 61.0, 3.0);
    let lu = farmed(0.5);
    let docs = [shore.clone(), deep.clone()];
    let i = inputs(&g, &lu, &docs);
    let (sx, sz) = local_of(&g, geo_to_render(shore.centre));
    assert!(
        ground_at(&i, geo_to_render(shore.centre), sx, sz).1,
        "Shore is wet"
    );
    let moved = place_documented(&i, &basis, &shore).expect("moved");
    let shift = sites::angle_m(moved.0, geo_to_render(shore.centre).0.normalize());
    assert!(
        shift > 400.0 && shift <= DOCUMENTED_SHIFT_M + 1.0,
        "{shift}"
    );
    let (mx, mz) = local_of(&g, moved);
    assert!(!ground_at(&i, moved, mx, mz).1);
    // The first dry probe: on the fifth 100 m ring, the twelfth of 24 directions (165°).
    let a = 165f64.to_radians();
    let (wx, wz) = (450.0 + 500.0 * a.cos(), 500.0 * a.sin());
    assert!(
        (mx - wx).abs() < 1.0 && (mz - wz).abs() < 1.0,
        "({mx}, {mz}) vs ({wx}, {wz})"
    );
    assert_eq!(place_documented(&i, &basis, &deep), None);
    assert_eq!(covered_documented(&i), vec!["Drowned".to_string()]);
}

/// An unplaced (drowned or iced) documented site does not clear surrounding lattice sites within
/// `DOCUMENTED_CLEARANCE_M`.
#[test]
fn an_unplaced_documented_site_does_not_clear_nearby_lattice_sites() {
    let mut g = plain();
    let mid_idx = (64 * g.inner.res() + 64) as usize;
    g.inner.surface_mut()[mid_idx][2] = 255;
    let lu = farmed(200.0);
    let tile = SiteTile {
        min_m: [-4_000.0, -4_000.0],
        size_m: 8_000.0,
    };
    let origin = centre();
    let (lat, lon) = geo_to_latlon(render_to_geo(origin));
    let mut doc = site_named("Iced", lat, lon, 200.0, &[(2600.0, 1900.0)]);
    doc.centre = render_to_geo(origin);
    let reach = doc.radius_m() + DOCUMENTED_CLEARANCE_M;
    let without_doc: Vec<RenderDir> = sites_in(&inputs(&g, &lu, &[]), tile)
        .into_iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Lattice(_)))
        .map(|s| s.centre)
        .collect();
    let inside_clearance: Vec<RenderDir> = without_doc
        .iter()
        .copied()
        .filter(|&c| sites::angle_m(c.0, origin.0) < reach)
        .collect();
    assert!(
        !inside_clearance.is_empty(),
        "need lattice sites inside clearance"
    );
    let docs = [doc];
    let i = inputs(&g, &lu, &docs);
    assert_eq!(
        place_documented(&i, &g.spec.frame().basis(), &docs[0]),
        None
    );
    let with_doc: Vec<RenderDir> = sites_in(&i, tile)
        .into_iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Lattice(_)))
        .map(|s| s.centre)
        .collect();
    assert_eq!(with_doc, without_doc);
}

#[test]
fn site_tables_are_checked() {
    let one = |extra: &str| {
        format!(
            r#"{{"sites":[{{"name":"A","lat":27.3,"lon":68.1,"area_ha":5,"phases":[[2600,1900]],"culture":"Harappan","source":"s"{extra}}}]}}"#
        )
    };
    let ok = sites_from_json(&one("")).unwrap();
    assert_eq!(ok[0].phases, vec![(bce_age(2600.0), bce_age(1900.0))]);
    assert_eq!(bce_age(2260.0), AGE);
    for bad in [
        r#"{"sites":[{"name":"A","lat":97,"lon":68,"area_ha":5,"phases":[[2600,1900]],"source":"s"}]}"#,
        r#"{"sites":[{"name":"A","lat":27,"lon":68,"area_ha":0,"phases":[[2600,1900]],"source":"s"}]}"#,
        r#"{"sites":[{"name":"A","lat":27,"lon":68,"area_ha":5,"phases":[],"source":"s"}]}"#,
        r#"{"sites":[{"name":"A","lat":27,"lon":68,"area_ha":5,"phases":[[1900,2600]],"source":"s"}]}"#,
        r#"{"sites":[{"name":"A","lat":27,"lon":68,"area_ha":5,"phases":[[2600,1900]],"source":" "}]}"#,
    ] {
        assert!(sites_from_json(bad).is_err(), "{bad}");
    }
    let _ = render_to_geo(centre());
}

/// The region's first farming entry: the oldest farming technology captioned over a region
/// containing the place.
#[test]
fn first_farming_reads_the_oldest_farming_entry_over_the_place() {
    use crate::culture::{Chronology, Regions};
    let (chron, regions) = (Chronology::shipped(), Regions::shipped());
    let at = |lat, lon| first_farming(chron, regions, latlon_to_geo(lat, lon)).map(|a| a.0);
    // India's farming, 7000 BCE.
    assert_eq!(at(27.32, 68.14), Some(9025.0));
    // Mesopotamia's barley, 9000 BCE.
    assert_eq!(at(33.3, 44.4), Some(11025.0));
    // Mid South Atlantic: nothing.
    assert_eq!(at(-40.0, -20.0), None);
}

#[test]
fn historical_markers_follow_the_documented_settlement_phases() {
    // Count every source near each residential site, including the OHM handoff at Sisimiut.
    let check = |lat, lon, occupied: &[i32], absent: &[i32]| {
        let centre = geo_to_render(latlon_to_geo(lat, lon)).0;
        for (&year, expected) in occupied
            .iter()
            .map(|y| (y, 1))
            .chain(absent.iter().map(|y| (y, 0)))
        {
            let count = documented::historical_marker_sites(YearsBp::of_year(year))
                .filter(|(point, _)| sites::angle_m(centre, geo_to_render(*point).0) < 300.)
                .count();
            assert_eq!(count, expected, "markers near {lat}, {lon} in {year}");
        }
    };
    check(70.0053, -42.2951, &[], &[1776]); // Former ice-sheet test fixture.
    check(69.2028, -51.1256, &[1200, 1737, 1776], &[1100, 1850]);
    check(66.87742, -53.60855, &[1776], &[1800]);
    check(66.9385, -53.6708, &[1764, 1776, 1949, 1950], &[1763]);
    check(66.86987, -52.45323, &[1859, 1960], &[1776, 1961]);
    check(-0.89134, 34.32611, &[1776], &[1900]);
    check(20.73472, -156.96444, &[1776], &[1880]);
    check(19.88798, -71.08025, &[1493, 1497], &[1498, 1776]);
}

#[test]
fn historical_markers_highlight_saint_louis_with_the_island_quarter() {
    let centre = latlon_to_geo(16.026, -16.50485);
    for (year, detailed) in [(1749, false), (1750, true)] {
        let markers = markers::historical_markers(YearsBp::of_year(year));
        let dot = markers.iter().find(|m| m.centre == centre).unwrap();
        assert_eq!(dot.detailed, detailed, "{year}");
    }
}

#[test]
fn historical_markers_follow_mesa_verde_occupation() {
    let palace = latlon_to_geo(37.1671, -108.4734);
    let spruce = latlon_to_geo(37.18395, -108.48699);
    for (year, expected) in [
        (1199, None),
        (1200, Some(palace)),
        (1279, Some(palace)),
        (1280, Some(spruce)),
        (1289, Some(spruce)),
        (1290, None),
    ] {
        let age = YearsBp::of_year(year);
        let dots: Vec<_> = markers::historical_markers(age)
            .into_iter()
            .filter(|m| m.centre == palace || m.centre == spruce)
            .map(|m| (m.centre, m.detailed))
            .collect();
        assert_eq!(
            dots.as_slice(),
            expected.map(|p| (p, true)).as_slice(),
            "{year}"
        );
        let centres: Vec<_> = documented::historical_centres(age)
            .filter(|&p| p == palace || p == spruce)
            .collect();
        assert_eq!(centres.as_slice(), expected.as_slice(), "{year}");
    }
}

#[test]
fn historical_markers_highlight_modelled_city_centres() {
    // Check the actual city centre, not a neighbouring dot within landmark range.
    let mut by_year = std::collections::HashMap::new();
    for (name, year) in [
        ("Kairouan", 1000),
        ("Hội An", 1776),
        ("Luang Prabang", 1776),
        ("Bhaktapur", 1776),
        ("Jaisalmer", 1500),
        ("Pingyao", 1776),
        ("Gyeongju", 750),
        ("Ghadamès", 1500),
        ("Djenné", 1500),
        ("Zanzibar", 1776),
        ("Harar", 1776),
        ("Ilha de Moçambique", 1776),
        ("Saint-Louis", 1776),
        ("Ollantaytambo", 1500),
        ("Fez", 1500),
        ("Cuzco", 1500),
        ("Lamu", 1776),
        ("Taos Pueblo", 1500),
        ("Acoma Pueblo", 1500),
        ("Uxmal", 1000),
        ("Palenque", 750),
        ("Chanchan", 1450),
        ("Teotihuacan", 500),
        ("Tikal", 750),
    ] {
        let city = recorded::shipped_cities()
            .iter()
            .find(|c| c.name == name)
            .unwrap();
        let markers = by_year
            .entry(year)
            .or_insert_with(|| markers::historical_markers(YearsBp::of_year(year)));
        assert!(
            markers
                .iter()
                .any(|m| m.centre == city.centre && m.detailed),
            "{name} in {year}"
        );
    }
}

#[test]
fn historical_markers_mark_detailed_historic_cities_by_era() {
    let is_detailed = |year: i32, lat: f64, lon: f64| {
        let target = geo_to_render(latlon_to_geo(lat, lon)).0;
        markers::historical_markers(YearsBp::of_year(year))
            .into_iter()
            .filter(|m| sites::angle_m(target, geo_to_render(m.centre).0) < 12_000.)
            .any(|m| m.detailed)
    };
    let has_any = |year: i32, lat: f64, lon: f64| {
        let target = geo_to_render(latlon_to_geo(lat, lon)).0;
        markers::historical_markers(YearsBp::of_year(year))
            .into_iter()
            .any(|m| sites::angle_m(target, geo_to_render(m.centre).0) < 12_000.)
    };
    // Suzhou: traced earth walls & canals from 514 BCE, brick walls & pagodas later.
    assert!(is_detailed(-500, 31.3108, 120.6211));
    assert!(is_detailed(1000, 31.3108, 120.6211));
    assert!(is_detailed(1500, 31.3108, 120.6211));
    // Yazd: ordinary settlement before badgirs (1000 CE), detailed from 1000 CE onward.
    assert!(has_any(500, 31.9005, 54.3685));
    assert!(!is_detailed(500, 31.9005, 54.3685));
    assert!(is_detailed(1026, 31.9005, 54.3685));
    assert!(is_detailed(1526, 31.9005, 54.3685));
    assert!(is_detailed(1776, 31.9005, 54.3685));
    // Cairo, Venice (painted canals), and Mohenjo-daro (Harappan city plan).
    assert!(is_detailed(1500, 30.0444, 31.2357));
    assert!(is_detailed(1500, 45.4375, 12.3358));
    assert!(is_detailed(-2260, 27.3242, 68.1357));
    // Generic recorded city without traced walls, painted canals, badgirs, or urban landmarks.
    let ordinary = markers::historical_markers(YearsBp::of_year(1500))
        .into_iter()
        .find(|m| m.priority > 0 && !m.detailed);
    assert!(ordinary.is_some(), "expected ordinary pre-1820 cities too");
}

#[test]
fn jericho_has_one_documented_location_in_each_occupied_phase() {
    let at = |year| {
        let mut sites = shipped_sites()
            .iter()
            .filter(|s| s.name == "Jericho" && s.occupied(YearsBp::of_year(year)));
        let centre = sites.next().map(|s| geo_to_latlon(s.centre));
        assert!(
            sites.next().is_none(),
            "overlapping Jericho sites in {year}"
        );
        centre
    };
    assert!(at(-17999).is_none());
    assert!(at(-8999).is_some());
    assert!(at(-3999).is_none());
    for (year, lon) in [(-7999, 35.4441), (26, 35.43528), (1200, 35.46)] {
        let (_, actual) = at(year).unwrap();
        assert!((actual - lon).abs() < 0.0001, "{year}: {actual}");
    }
}

#[test]
fn beirut_and_plovdiv_hand_off_between_sites_and_recorded_districts() {
    for (lat, lon, year, expected) in [
        (33.899, 35.506, -2260, "Beirut tell"),
        (33.899, 35.506, -1340, "Biruta"),
        (33.899, 35.506, -630, "Berot"),
        (33.899, 35.506, -15, "Berytos"),
        (33.899, 35.506, -14, "Berytus"),
        (33.899, 35.506, 550, "Berytus"),
        (33.899, 35.506, 551, "Berytus"),
        (33.899, 35.506, 750, "Bayrūt"),
        (33.899, 35.506, 1776, "Beirut"),
        (33.899, 35.506, 1800, "Beirut"),
        (42.15, 24.75, -5250, "Yasa Tepe"),
        (42.15, 24.75, -3000, "Nebet Tepe"),
        (42.15, 24.75, -230, "Philippopolis"),
        (42.15, 24.75, 250, "Philippopolis"),
        (42.15, 24.75, 750, "Philippopolis"),
        (42.15, 24.75, 1433, "Filibe"),
        (42.15, 24.75, 1929, "Plovdiv"),
    ] {
        let age = YearsBp::of_year(year);
        let centre = geo_to_render(latlon_to_geo(lat, lon)).0;
        let near = |p| sites::angle_m(centre, geo_to_render(p).0) < 3000.;
        let documented = shipped_sites()
            .iter()
            .filter(|s| near(s.centre) && s.occupied(age))
            .map(|s| s.name_at(age));
        let cities = recorded::shipped_cities()
            .iter()
            .filter(|c| near(c.centre))
            .filter(|c| {
                c.people_at(age)
                    .is_some_and(|n| footprint::eligible_record(c, n, age))
            })
            .map(|c| c.name_in(age.date()));
        assert_eq!(
            documented.chain(cities).collect::<Vec<_>>(),
            [expected],
            "{year}"
        );
    }
}

/// Auckland and Wellington were colonial towns of a few thousand at the 1857
/// stop. Their census series lets them draw below the city cutoff, from their
/// 1840 founding.
#[test]
fn new_zealand_towns_draw_from_their_founding() {
    for name in ["Auckland", "Wellington"] {
        let city = recorded::shipped_cities()
            .iter()
            .find(|c| c.name == name)
            .expect(name);
        for (year, low, high, draws) in [
            (1776, 0., 0., false),
            (1839, 0., 0., false),
            (1857, 4_000., 7_000., true),
            (1929, 60_000., 250_000., true),
        ] {
            let age = YearsBp::of_year(year);
            let people = city.people_at(age).unwrap_or(0.);
            assert!((low..=high).contains(&people), "{name} in {year}: {people}");
            assert_eq!(
                footprint::eligible_record(city, people, age),
                draws,
                "{name} in {year}"
            );
        }
    }
}

#[test]
fn fez_adds_the_royal_town_in_1276() {
    let medina = dir(34.0643, -4.9734);
    let royal_town = dir(34.0581, -4.9945);
    for (year, built) in [(1275, false), (1276, true)] {
        let grid = grid_at_age(
            medina,
            BiomeClass::HotDesert,
            0,
            |_| 400.,
            YearsBp::of_year(year),
        );
        let cities = footprint::region_footprints(&grid);
        let fez = cities.iter().find(|c| c.name == "Fez").unwrap();
        assert!(fez.built_over_local(0., 0.));
        let (x, z) = fez.frame.dir_to_local(royal_town).unwrap();
        assert_eq!(fez.built_over_local(x, z), built, "{year}");
    }
}

/// Dates where a point, a distant city, or a gap used to replace the local settlement.
#[test]
fn historical_cities_occupy_their_dated_centres() {
    for (lat, lon, year, name) in [
        (20.9664, -89.6231, 1900, "Merida"),
        (25.699, 32.642, -1339, "Waset"),
        (34.0643, -4.9734, 808, "Fez"),
        (13.335, 103.974, 850, "Hariharalaya"),
        (13.4237, 103.856, 1000, "Yasodharapura"),
        (13.4433, 103.8594, 1300, "Angkor Thom"),
        (25.326, 83.034, -419, "Kāśī"),
        (33.56, 35.371, 1200, "Sidon"),
        (14.1318, 38.7186, 390, "Aksum"),
        (19.0574, -98.3019, 600, "Cholula"),
        (16.133, -97.609, 1450, "Yucu Dzaa"),
        (39.942, 32.859, 200, "Ancyra"),
        (31.5047, 34.4643, -419, "Gaza"),
        (31.5241, 35.1002, -1619, "Hebron"),
        (24.49, 39.603, 600, "Yathrib"),
        (30.1988, 71.4718, 640, "Multan"),
        (39.775, 64.415, 1220, "Bukhara"),
        (8.3444, 80.3975, 1026, "Anuradhapura sacred city"),
        (34.749, 113.664, 1929, "Zhengzhou"),
        (44.1156, 15.2254, 200, "Iader"),
        (38.713, -9.133, 1100, "al-Ushbuna"),
        (36.721, -4.4178, 940, "Mālaqa"),
        (42.697, 23.322, 250, "Serdica"),
        (44.8214, 20.4522, 1400, "Belgrade"),
        (37.913, 40.235, 1526, "Diyarbekir"),
        (34.719, 112.765, -1599, "Yanshi Shang City"),
        (31.596, 65.704, 1750, "Nāderābād"),
        (34.1208, 35.6468, 1200, "Gibelet"),
        (36.1914, 44.0092, -599, "Arbela"),
        (45.3506, 36.4683, -419, "Panticapaeum"),
        (32.1245, 20.0643, -199, "Berenice"),
        (51.891, 0.899, 390, "Camulodunum"),
        (21.037, 105.8385, 900, "Đại La"),
    ] {
        let age = YearsBp::of_year(year);
        let centre = geo_to_render(latlon_to_geo(lat, lon)).0;
        let near = |p| sites::angle_m(centre, geo_to_render(p).0) < 800.;
        let sites = shipped_sites()
            .iter()
            .filter(|s| near(s.centre) && s.occupied(age) && s.name_at(age) == name)
            .count();
        let cities = recorded::shipped_cities()
            .iter()
            .filter(|c| {
                near(c.centre)
                    && c.name_in(age.date()) == name
                    && c.people_at(age)
                        .is_some_and(|n| footprint::eligible_record(c, n, age))
            })
            .count();
        assert_eq!(sites + cities, 1, "{name} in {year}");
    }
}

/// The shipped table parses, and its cities are the ones D7 names.
#[test]
fn the_shipped_site_table_parses() {
    let sites = shipped_sites();
    assert!(sites.len() >= 15, "{}", sites.len());
    let mohenjo = sites
        .iter()
        .find(|s| s.name == "Mohenjo-daro")
        .expect("Mohenjo-daro");
    assert!(mohenjo.city() && mohenjo.occupied(AGE));
    for s in sites {
        assert!(
            !s.phases.is_empty() && s.layout_area_ha() > 0.0,
            "{}",
            s.name
        );
    }
}

// ---- Exact geometry and rule checks (the focused mutation run's gaps) ----

#[test]
fn an_oriented_rect_turns_counter_clockwise_from_above() {
    let r = OrientedRect {
        centre: [10.0, 20.0],
        half: [3.0, 2.0],
        yaw: 30f64.to_radians(),
    };
    let (s, c) = (0.5, 3f64.sqrt() / 2.0);
    // The +u corner pair turns from +x towards −z.
    let want = [
        [10.0 - 3.0 * c - 2.0 * s, 20.0 + 3.0 * s - 2.0 * c],
        [10.0 + 3.0 * c - 2.0 * s, 20.0 - 3.0 * s - 2.0 * c],
        [10.0 + 3.0 * c + 2.0 * s, 20.0 - 3.0 * s + 2.0 * c],
        [10.0 - 3.0 * c + 2.0 * s, 20.0 + 3.0 * s + 2.0 * c],
    ];
    for (got, want) in r.corners().iter().zip(want) {
        assert!(
            (got[0] - want[0]).abs() < 1e-12 && (got[1] - want[1]).abs() < 1e-12,
            "{got:?} {want:?}"
        );
    }
    for (k, p) in r.corners().iter().enumerate() {
        let [u, v] = r.to_local(p[0], p[1]);
        let sign = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]][k];
        assert!(
            (u - 3.0 * sign[0]).abs() < 1e-12 && (v - 2.0 * sign[1]).abs() < 1e-12,
            "{k}: {u} {v}"
        );
    }
    // Inside, on the margin, and just past it along each local axis.
    let at = |u: f64, v: f64| [10.0 + u * c + v * s, 20.0 - u * s + v * c];
    for (u, v, margin, inside) in [
        (0.0, 0.0, 0.0, true),
        (2.9, 1.9, 0.0, true),
        (3.1, 0.0, 0.0, false),
        (0.0, 2.1, 0.0, false),
        (-3.1, 0.0, 0.0, false),
        (0.0, -2.1, 0.0, false),
        (3.4, 0.0, 0.5, true),
        (0.0, 2.4, 0.5, true),
        (3.6, 0.0, 0.5, false),
        (0.0, -2.6, 0.5, false),
    ] {
        let p = at(u, v);
        assert_eq!(
            r.contains(p[0], p[1], margin),
            inside,
            "({u}, {v}) margin {margin}"
        );
    }
}

/// The grid layout's geometry, exactly: every building inside its own plot cell, set back from
/// its street by a tenth of the plot left over, the same turn as the streets, its size and
/// height within its tier's ranges; each spur running from the door straight to the middle of
/// its street; parallel streets a block pitch apart and spanning every building.
#[test]
fn grid_layouts_follow_their_plots_and_streets() {
    for (tier, seed, n, plot, street, fill, height, max_yaw) in [
        (
            Tier::Town,
            7u32,
            400u32,
            18.0,
            6.0,
            [0.6, 0.85],
            [4.0f32, 7.0],
            8.0f64,
        ),
        (
            Tier::MarketTown,
            8,
            120,
            18.0,
            6.0,
            [0.6, 0.85],
            [4.0, 7.0],
            8.0,
        ),
        (
            Tier::Village,
            9,
            50,
            22.0,
            3.0,
            [0.4, 0.6],
            [2.5, 4.0],
            25.0,
        ),
        (
            Tier::Village,
            11,
            30,
            22.0,
            3.0,
            [0.4, 0.6],
            [2.5, 4.0],
            25.0,
        ),
        (
            Tier::Hamlet,
            10,
            12,
            22.0,
            3.0,
            [0.4, 0.6],
            [2.5, 4.0],
            25.0,
        ),
    ] {
        let site = Site {
            farming: false,
            ..a_site(tier, seed, n, false)
        };
        let l = layout(&site);
        assert_eq!(l.buildings.len(), n as usize);
        assert!(l.fields.is_empty());
        let pitch = 2.0 * plot + street;
        let yaw = l.buildings[0].footprint.yaw;
        assert!(yaw.abs() <= max_yaw.to_radians() + 1e-12, "{tier:?} {yaw}");
        let (s, c) = yaw.sin_cos();
        // Region axes back to the grid's.
        let grid = |p: [f64; 2]| [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
        let streets: Vec<&Path> = l.paths.iter().filter(|p| p.width_m == street).collect();
        let spurs: Vec<&Path> = l.paths.iter().filter(|p| p.width_m == 1.5).collect();
        assert_eq!(spurs.len(), n as usize);
        // The streets along u sit at v = k·pitch − pitch/2 + street/2.
        let along_u: Vec<f64> = streets
            .iter()
            .map(|p| (grid(p.points[0]), grid(p.points[1])))
            .filter(|(a, b)| (a[1] - b[1]).abs() < 1e-9)
            .map(|(a, _)| a[1])
            .collect();
        assert!(!along_u.is_empty(), "{tier:?}");
        for v in &along_u {
            let k = (v + pitch / 2.0 - street / 2.0) / pitch;
            assert!(
                (k - k.round()).abs() < 1e-9,
                "{tier:?}: a street at v = {v}"
            );
        }
        // Each spur ends on a street, and a village has one cross street, through the centre.
        for spur in &spurs {
            let end = *spur.points.last().unwrap();
            assert!(
                streets
                    .iter()
                    .any(|st| field::segment_distance(st.points[0], st.points[1], end) < 1e-6),
                "{tier:?}: a spur ends off the streets at {end:?}"
            );
        }
        if plot == 22.0 {
            let cross: Vec<_> = streets
                .iter()
                .map(|p| (grid(p.points[0]), grid(p.points[1])))
                .filter(|(a, b)| (a[0] - b[0]).abs() < 1e-9)
                .collect();
            assert_eq!(cross.len(), 1, "{tier:?}");
            assert!(cross[0].0[0].abs() < 1e-9, "{tier:?}: {cross:?}");
        }
        for (b, spur) in l.buildings.iter().zip(&spurs) {
            let f = b.footprint;
            assert_eq!(f.yaw, yaw);
            assert_eq!(
                (b.form, b.material),
                if plot == 18.0 {
                    (FORM_COURTYARD_HOUSE, layout::MATERIAL_BAKED_BRICK)
                } else {
                    (layout::FORM_HOUSE, layout::MATERIAL_MUD_BRICK)
                }
            );
            assert!((height[0]..=height[1]).contains(&b.height_m), "{b:?}");
            let (side, depth) = (2.0 * f.half[0], 2.0 * f.half[1]);
            for d in [side, depth] {
                assert!(
                    d >= fill[0] * plot - 1e-9 && d <= fill[1] * plot + 1e-9,
                    "{tier:?} {d}"
                );
            }
            // Its plot cell: [k·pitch − pitch/2 + street + i·plot, … + plot] on both axes.
            let [u, v] = grid(f.centre);
            let cell = |w: f64| {
                let base = w + pitch / 2.0 - street;
                let k = (base / pitch).floor();
                let within = base - k * pitch;
                let i = (within / plot).floor();
                (k * pitch - pitch / 2.0 + street + i * plot, i)
            };
            let ((u0, _), (v0, row)) = (cell(u), cell(v));
            assert!(
                u - f.half[0] >= u0 - 1e-9 && u + f.half[0] <= u0 + plot + 1e-9,
                "{tier:?} {b:?}"
            );
            assert!(
                v - f.half[1] >= v0 - 1e-9 && v + f.half[1] <= v0 + plot + 1e-9,
                "{tier:?} {b:?}"
            );
            // Set back from the street edge (low v for row 0, high for row 1) by a tenth of
            // the plot it leaves.
            let (edge, front, sign) = if row == 0.0 {
                (v0, v - f.half[1], -1.0)
            } else {
                (v0 + plot, v + f.half[1], 1.0)
            };
            assert!(
                ((edge - front).abs() - 0.1 * (plot - depth)).abs() < 1e-9,
                "{tier:?}: set back {} for depth {depth}",
                (edge - front).abs()
            );
            // The spur: from the door (the front's middle) to the street's middle line.
            let (a, z) = (grid(spur.points[0]), grid(spur.points[1]));
            assert!(
                (a[0] - u).abs() < 1e-9 && (a[1] - front).abs() < 1e-9,
                "{a:?} vs ({u}, {front})"
            );
            assert!((z[0] - u).abs() < 1e-9, "{z:?}");
            assert!((z[1] - (edge + sign * street / 2.0)).abs() < 1e-9, "{z:?}");
        }
        // The plots nearest the centre are taken: every building within a disc holding a
        // little over n plots.
        let far = l
            .buildings
            .iter()
            .map(|b| b.footprint.centre[0].hypot(b.footprint.centre[1]))
            .fold(0.0, f64::max);
        let disc = (f64::from(n) * pitch * pitch / 4.0 / std::f64::consts::PI).sqrt() + pitch;
        assert!(far <= disc, "{tier:?}: {far} m out, a disc of {disc}");
    }
}

/// A small "city" below the plan's least building count takes the town grid, its houses
/// varied like any town's.
#[test]
fn a_small_city_takes_the_town_grid() {
    let l = layout(&a_site(Tier::Town, 3, 50, true));
    assert_eq!(l.buildings.len(), 50);
    assert!(l.buildings.iter().all(|b| b.form != layout::FORM_MOUND));
    let first = l.buildings[0].footprint.half;
    assert!(l.buildings.iter().any(|b| b.footprint.half != first));
}

/// A ring camp: shelters evenly round a ring of `6 + 2.5 n` metres, each turned to face along
/// its spoke, a path from the hearth to its near side.
#[test]
fn camps_ring_their_hearth() {
    let ring_seeds = (0u32..).filter(|&s| seed_unit_at(s, layout::STREAM_CAMP, 0) < 1.0 / 3.0);
    for (n, seed) in [1u32, 3, 6].into_iter().zip(ring_seeds) {
        let l = layout(&Site {
            farming: false,
            ..a_site(Tier::Camp, seed, n, false)
        });
        assert_eq!(l.buildings.len(), n as usize);
        assert!(l.fields.is_empty());
        let radius = 6.0 + 2.5 * f64::from(n);
        let first = l.buildings[0].footprint.yaw;
        for (k, (b, p)) in l.buildings.iter().zip(&l.paths).enumerate() {
            let f = b.footprint;
            let a = first + std::f64::consts::TAU * k as f64 / f64::from(n);
            assert!((f.centre[0] - radius * a.cos()).abs() < 1e-9, "{k}: {f:?}");
            assert!((f.centre[1] - radius * a.sin()).abs() < 1e-9, "{k}: {f:?}");
            assert!((f.yaw - a).abs() < 1e-12);
            let size = 2.0 * f.half[0];
            assert_eq!(f.half[0], f.half[1]);
            assert!((2.0..=3.5).contains(&size), "{size}");
            assert!((1.8..=2.6).contains(&b.height_m), "{}", b.height_m);
            assert_eq!(
                (b.form, b.material),
                (layout::FORM_SHELTER, layout::MATERIAL_REED)
            );
            assert_eq!(p.points[0], [0.0, 0.0]);
            let end = p.points[1];
            assert!(
                (end[0].hypot(end[1]) - (radius - size / 2.0)).abs() < 1e-9,
                "{end:?}"
            );
            assert!((end[1].atan2(end[0]) - a.sin().atan2(a.cos())).abs() < 1e-9);
            assert_eq!(p.width_m, 1.0);
        }
    }
}

/// Fields: the tier's count, each turned to face the centre, in order round it, wholly at
/// least 20 m beyond the settlement's last building.
#[test]
fn fields_ring_a_farming_settlement() {
    for (tier, n, count) in [
        (Tier::Camp, 4u32, 2usize),
        (Tier::Hamlet, 12, 4),
        (Tier::Village, 50, 8),
        (Tier::MarketTown, 120, 12),
        (Tier::Town, 400, 12),
    ] {
        let l = layout(&a_site(tier, 21, n, false));
        assert_eq!(l.fields.len(), count, "{tier:?}");
        // The ring's inside: a camp's ring plus 20 m, or the grid's reach plus a pitch; the same
        // for every field.
        let mut inner = None::<f64>;
        let built = l
            .buildings
            .iter()
            .flat_map(|b| b.footprint.corners())
            .map(|p| p[0].hypot(p[1]))
            .fold(0.0, f64::max);
        let mut last = f64::NEG_INFINITY;
        for (k, f) in l.fields.iter().enumerate() {
            let a = f.area;
            assert!(
                (40.0..=75.0).contains(&a.half[0]) && (30.0..=60.0).contains(&a.half[1]),
                "{a:?}"
            );
            let angle = a.centre[1]
                .atan2(a.centre[0])
                .rem_euclid(std::f64::consts::TAU);
            let slot = std::f64::consts::TAU / count as f64;
            assert!(
                angle >= k as f64 * slot - 1e-9 && angle <= (k as f64 + 0.3) * slot + 1e-9,
                "{tier:?} {k}: {angle}"
            );
            assert!(angle > last);
            last = angle;
            // Its centre 20 m plus its half diagonal's bound beyond the inside.
            let r = a.centre[0].hypot(a.centre[1])
                - 20.0
                - a.half[0].max(a.half[1]) * std::f64::consts::SQRT_2;
            let inside = *inner.get_or_insert(r);
            assert!((r - inside).abs() < 1e-9, "{tier:?} {k}: {a:?} vs {inside}");
            if tier == Tier::Camp {
                let ring = l
                    .buildings
                    .iter()
                    .map(|b| b.footprint.centre[0].hypot(b.footprint.centre[1]))
                    .fold(0.0, f64::max);
                assert!((inside - (ring + 20.0)).abs() < 1e-9, "{inside} vs {ring}");
            }
            assert!(
                (a.yaw + angle).abs() < 1e-9
                    || (a.yaw + angle - std::f64::consts::TAU).abs() < 1e-9
            );
            let nearest = a
                .corners()
                .iter()
                .map(|p| p[0].hypot(p[1]))
                .fold(f64::MAX, f64::min);
            assert!(
                nearest >= built + 20.0 - 1e-6,
                "{tier:?}: a field {nearest} m out, buildings to {built}"
            );
            // Not far beyond the ring either.
            assert!(nearest <= built + 200.0, "{tier:?}: {nearest} vs {built}");
        }
    }
}

/// The settlement field carries each layout onto the region: footprints' corners land where the
/// site's frame puts them, reservation matches the footprints and paths (with the margin)
/// point by point, and `buildings_near` finds exactly the buildings whose centres are in reach.
#[test]
fn the_settlement_field_matches_its_layouts() {
    use crate::region::frame::RegionFrame;
    let g = plain();
    let basis = g.spec.frame().basis();
    let sites: Vec<(Site, Layout)> = [
        (4_000.0, -2_500.0, Tier::Village, 40u32),
        (-7_000.0, 9_000.0, Tier::Town, 150),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (x, z, tier, n))| {
        let s = Site {
            centre: basis.local_to_dir(x, z),
            ..a_site(tier, 30 + k as u32, n, false)
        };
        (s, layout(&s))
    })
    .collect();
    let field = SettlementField::new(&basis, &sites);
    let mut k = 0;
    for (site, l) in &sites {
        let local = RegionFrame {
            center: site.centre,
        }
        .basis();
        let to_region = |p: [f64; 2]| basis.dir_to_local(local.local_to_dir(p[0], p[1])).unwrap();
        let back = |x: f64, z: f64| local.dir_to_local(basis.local_to_dir(x, z)).unwrap();
        for b in &l.buildings {
            let got = field.buildings()[k];
            k += 1;
            for (p, q) in b.footprint.corners().iter().zip(got.footprint.corners()) {
                let want = to_region(*p);
                assert!(
                    (want.0 - q[0]).abs() < 1e-3 && (want.1 - q[1]).abs() < 1e-3,
                    "{want:?} vs {q:?}"
                );
            }
        }
        // Reservation, point by point, against the layout in the site's own frame (points
        // within 5 cm of an edge are skipped: the frames differ by millimetres).
        let (cx, cz) = to_region([0.0, 0.0]);
        let mut checked = [0usize; 2];
        for i in 0..4_000u64 {
            // Half the points anywhere near the site, half near a building.
            let (r, (ox, oz)) = if i % 2 == 0 {
                (400.0 * seed_unit_at(91, 1, i).sqrt(), (cx, cz))
            } else {
                let b = &l.buildings[(i / 2) as usize % l.buildings.len()];
                (
                    25.0 * seed_unit_at(91, 1, i).sqrt(),
                    to_region(b.footprint.centre),
                )
            };
            let a = std::f64::consts::TAU * seed_unit_at(91, 2, i);
            let (x, z) = (ox + r * a.cos(), oz + r * a.sin());
            let (u, v) = back(x, z);
            let dist = l
                .buildings
                .iter()
                .map(|b| {
                    // The footprint grown by the margin on every side (square corners).
                    let [lu, lv] = b.footprint.to_local(u, v);
                    (lu.abs() - b.footprint.half[0]).max(lv.abs() - b.footprint.half[1])
                        - RESERVE_MARGIN_M
                })
                .chain(l.paths.iter().flat_map(|p| {
                    p.points.windows(2).map(move |w| {
                        field::segment_distance(w[0], w[1], [u, v])
                            - p.width_m / 2.0
                            - RESERVE_MARGIN_M
                    })
                }))
                .fold(f64::MAX, f64::min);
            if dist.abs() < 0.05 {
                continue;
            }
            assert_eq!(field.reserved(x, z), dist < 0.0, "({x}, {z}): {dist}");
            checked[usize::from(dist < 0.0)] += 1;
        }
        assert!(checked[0] > 200 && checked[1] > 200, "{checked:?}");
    }
    assert_eq!(k, field.buildings().len());
    // Far from every site nothing is reserved.
    assert!(!field.reserved(60_000.0, 60_000.0));
    assert!(!field.reserved(-60_000.0, -60_000.0));
    // buildings_near against every building, at radii across several buckets.
    for i in 0..300u64 {
        let x = -9_000.0 + 15_000.0 * seed_unit_at(92, 1, i);
        let z = -4_000.0 + 15_000.0 * seed_unit_at(92, 2, i);
        let (x, z) = if i % 3 == 0 {
            let b = field.buildings()[(i as usize * 7) % field.buildings().len()];
            (b.footprint.centre[0] + 30.0, b.footprint.centre[1] - 20.0)
        } else {
            (x, z)
        };
        let r = 5.0 + 300.0 * seed_unit_at(92, 3, i);
        let mut got: Vec<[f64; 2]> = field
            .buildings_near(x, z, r)
            .map(|b| b.footprint.centre)
            .collect();
        let mut want: Vec<[f64; 2]> = field
            .buildings()
            .iter()
            .filter(|b| (b.footprint.centre[0] - x).hypot(b.footprint.centre[1] - z) <= r)
            .map(|b| b.footprint.centre)
            .collect();
        got.sort_by(|a, b| a.partial_cmp(b).unwrap());
        want.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(got, want, "({x}, {z}) r {r}");
    }
}

#[test]
fn segment_distance_is_to_the_nearest_point_of_the_segment() {
    let d = |p: [f64; 2]| field::segment_distance([0.0, 0.0], [10.0, 0.0], p);
    assert_eq!(d([5.0, 3.0]), 3.0);
    assert_eq!(d([-4.0, 3.0]), 5.0);
    assert_eq!(d([13.0, -4.0]), 5.0);
    assert_eq!(d([10.0, 0.0]), 0.0);
    // A point segment.
    assert_eq!(
        field::segment_distance([1.0, 1.0], [1.0, 1.0], [4.0, 5.0]),
        5.0
    );
}

/// The physical gates at their limits: the limits themselves pass.
#[test]
fn gates_pass_at_their_limits() {
    let g = Ground {
        height_m: 10.0,
        slope: MAX_SITE_SLOPE,
        ice: MAX_SITE_ICE,
        fresh_water: false,
        coast: false,
        flood_margin_m: Some(10.0),
    };
    assert_eq!(g.refusal(false, true), None);
    assert_eq!(
        Ground {
            ice: MAX_SITE_ICE + 1,
            ..g
        }
        .refusal(false, true),
        Some(Refusal::Ice)
    );
    assert_eq!(Ground { ice: 0, ..g }.refusal(false, true), None);
    assert_eq!(
        Ground {
            slope: MAX_SITE_SLOPE + 1e-4,
            ..g
        }
        .refusal(false, true),
        Some(Refusal::Steep)
    );
    assert_eq!(Ground { slope: 0.0, ..g }.refusal(false, true), None);
    assert_eq!(
        Ground {
            height_m: 9.99,
            ..g
        }
        .refusal(false, true),
        Some(Refusal::Flood)
    );
    assert_eq!(
        Ground {
            height_m: 9.99,
            ..g
        }
        .refusal(false, false),
        None
    );
    assert_eq!(g.refusal(true, false), Some(Refusal::Water));
}

/// The inner field's texel spacing (m): texels sit at multiples of it from the centre.
const TEXEL_M: f64 = REGION_SIZE_M / 128.0;

/// The ground read: slope from a plane, ice from the surface layer, fresh water and the flood
/// margin from a lake's drawn level (the highest within reach + 2 m + half the 2 m default
/// bankfull depth), the sea as coast, and water seen in any direction. Drawn water fills the
/// whole texel cell next to a wet texel, so the sites stand a cell further out.
#[test]
fn the_ground_read_is_exact_on_simple_ground() {
    let lu = farmed(12.0);
    // A plane rising 0.1 m per metre east (and 0.05 south).
    let g = plain();
    let basis = g.spec.frame().basis();
    let tilted = grid_at(centre(), BiomeClass::HotDesert, 0, |d| {
        let (x, z) = basis.dir_to_local(d).unwrap();
        (60.0 + 0.1 * x + 0.05 * z) as f32
    });
    let i = inputs(&tilted, &lu, &[]);
    let (ground, wet) = ground_at(&i, basis.local_to_dir(3_000.0, 1_000.0), 3_000.0, 1_000.0);
    assert!(!wet);
    assert!(
        (ground.slope - 0.1f32.hypot(0.05)).abs() < 1e-3,
        "{ground:?}"
    );
    assert!(
        (ground.height_m - (60.0 + 300.0 + 50.0)).abs() < 0.5,
        "{ground:?}"
    );
    assert!(!ground.fresh_water && !ground.coast && ground.flood_margin_m.is_none());
    // Half-iced ground.
    let mut iced = plain();
    for f in [&mut iced.inner, &mut iced.apron] {
        for s in f.surface_mut() {
            s[2] = 128;
        }
    }
    let i = inputs(&iced, &lu, &[]);
    assert_eq!(ground_at(&i, centre(), 0.0, 0.0).0.ice, 128);
    // A lake (level 61 m, its water reaching two texels from its centre) 500 m from the site
    // in each of four directions in turn: fresh water, and the margin the highest drawn water within reach
    // plus 2 + 1 m (about 64 m).
    for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let mut g = plain();
        flood(&mut g, 0.0, 0.0, 1.5 * TEXEL_M, 61.0, 3.0);
        let i = inputs(&g, &lu, &[]);
        let (x, z) = ((2.0 * TEXEL_M + 500.0) * dx, (2.0 * TEXEL_M + 500.0) * dz);
        let (ground, wet) = ground_at(&i, basis.local_to_dir(x, z), x, z);
        assert!(
            !wet && ground.fresh_water && !ground.coast,
            "({dx}, {dz}): {ground:?}"
        );
        let want = drawn_levels(&g, x, z, FLOOD_REACH_M)
            .into_iter()
            .fold(f32::MIN, f32::max)
            + 3.0;
        let margin = ground.flood_margin_m.unwrap();
        assert!((margin - want).abs() < 1e-4, "{margin} vs {want}");
        assert!((margin - 64.0).abs() < 0.5, "{margin}");
        assert_eq!(ground.refusal(false, true), Some(Refusal::Flood));
    }
    // 1.5 km off, beyond the flood reach but within 2 km: fresh water, no margin.
    let mut g = plain();
    flood(&mut g, 0.0, 0.0, 1.5 * TEXEL_M, 61.0, 3.0);
    let x = 2.0 * TEXEL_M + 1_500.0;
    assert!(drawn_levels(&g, x, 0.0, FLOOD_REACH_M).is_empty());
    let (ground, wet) = ground_at(&inputs(&g, &lu, &[]), basis.local_to_dir(x, 0.0), x, 0.0);
    assert!(
        !wet && ground.fresh_water && ground.flood_margin_m.is_none(),
        "{ground:?}"
    );
    // The sea (level 0) is coast, not fresh water, and sets no margin.
    let mut g = grid_at(centre(), BiomeClass::HotDesert, 0, |_| 2.0);
    flood(&mut g, 0.0, 0.0, 1.5 * TEXEL_M, 0.0, 3.0);
    let x = TEXEL_M + 2_000.0;
    let (ground, wet) = ground_at(&inputs(&g, &lu, &[]), basis.local_to_dir(x, 0.0), x, 0.0);
    assert!(
        !wet && ground.coast && !ground.fresh_water && ground.flood_margin_m.is_none(),
        "{ground:?}"
    );
}

/// The drawn water levels the site probes see within `reach` of `(x, z)`: rings of 100 m to
/// 2 km, 16 directions each, wet where the surface stands 5 cm above the ground.
fn drawn_levels(g: &RegionGrid, x: f64, z: f64, reach: f64) -> Vec<f32> {
    let mut out = Vec::new();
    for r in [100.0, 250.0, 500.0, 1_000.0, 1_500.0, 2_000.0] {
        if r > reach {
            continue;
        }
        for k in 0..16 {
            let a = std::f64::consts::TAU * f64::from(k) / 16.0;
            let (px, pz) = (x + r * a.cos(), z + r * a.sin());
            let level = crate::terrain::blended_surface_m(g, px, pz);
            if level > crate::terrain::blended_height_m(g, px, pz) + 0.05 {
                out.push(level);
            }
        }
    }
    out
}

/// The farming and tier rules at their edges.
#[test]
fn farming_and_tiers_at_their_edges() {
    let lu = |c: Option<f32>, p: Option<f32>| LandUseSample {
        cropland: c,
        pasture: p,
        ..LandUseSample::default()
    };
    let first = Some(YearsBp(9000.0));
    // Cropland says farming whatever the age; none, or zero, falls back to the age.
    assert!(sites::farming(
        &lu(Some(0.2), None),
        YearsBp(20_000.0),
        first
    ));
    assert!(!sites::farming(
        &lu(Some(0.0), None),
        YearsBp(20_000.0),
        first
    ));
    assert!(sites::farming(
        &lu(Some(0.0), None),
        YearsBp(9_000.0),
        first
    ));
    assert!(!sites::farming(&lu(None, None), YearsBp(9_001.0), first));
    assert!(!sites::farming(&lu(None, None), YearsBp(100.0), None));
    // Pasture alone tends the land for a hamlet; zero of both doesn't.
    assert_eq!(
        lattice_tier(&lu(Some(0.0), Some(0.2)), 3.0, true, false),
        Tier::Hamlet
    );
    assert_eq!(
        lattice_tier(&lu(Some(0.2), Some(0.0)), 3.0, true, false),
        Tier::Hamlet
    );
    assert_eq!(
        lattice_tier(&lu(Some(0.0), Some(0.0)), 3.0, true, false),
        Tier::Camp
    );
    assert_eq!(
        lattice_tier(&lu(None, None), 3.0, true, false),
        Tier::Hamlet
    );
    assert_eq!(
        lattice_tier(&lu(None, None), HAMLET_DENSITY, true, false),
        Tier::Hamlet
    );
    assert_eq!(
        lattice_tier(&lu(None, None), VILLAGE_DENSITY, true, false),
        Tier::Village
    );
    assert_eq!(
        lattice_tier(&lu(None, None), MARKET_TOWN_DENSITY, true, false),
        Tier::Village
    );
    assert_eq!(
        lattice_tier(&lu(None, None), MARKET_TOWN_DENSITY, true, true),
        Tier::MarketTown
    );
    assert_eq!(lattice_tier(&lu(None, None), 1e4, false, true), Tier::Camp);
    // Built-up non-agricultural cells (e.g. modern Arctic or coastal towns) graduate above Camp.
    let built_lu = |built: Option<f32>| LandUseSample {
        cropland: Some(0.0),
        pasture: Some(0.0),
        built,
        density_per_km2: Some(140.0),
        inhabited: Some(true),
    };
    assert_eq!(
        lattice_tier(&built_lu(None), 140.0, false, true),
        Tier::Camp
    );
    assert_eq!(
        lattice_tier(&built_lu(Some(0.0)), 140.0, false, true),
        Tier::Camp
    );
    assert_eq!(
        lattice_tier(&built_lu(Some(0.05)), 3.0, false, false),
        Tier::Hamlet
    );
    assert_eq!(
        lattice_tier(&built_lu(Some(0.05)), 15.0, false, false),
        Tier::Village
    );
    assert_eq!(
        lattice_tier(&built_lu(Some(0.05)), 140.0, false, true),
        Tier::MarketTown
    );
    // Built-up non-agricultural lattice sites stay `farming == false` (no fields or barns).
    let g = plain();
    let urban = |_geo: GeoDir| LandUseSample {
        density_per_km2: Some(140.0),
        cropland: Some(0.0),
        pasture: Some(0.0),
        built: Some(0.08),
        inhabited: Some(true),
    };
    let mut inp = inputs(&g, &urban, &[]);
    inp.first_farming = None;
    let built_sites: Vec<Site> = sites_in(&inp, middle())
        .into_iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Lattice(_)))
        .collect();
    assert!(!built_sites.is_empty());
    assert!(built_sites.iter().any(|s| s.tier >= Tier::Village));
    assert!(built_sites.iter().all(|s| !s.farming));
    // D7's building counts.
    assert_eq!(sites::building_range(Tier::Camp), (1, 6));
    assert_eq!(sites::building_range(Tier::Hamlet), (5, 20));
    assert_eq!(sites::building_range(Tier::Village), (20, 80));
    assert_eq!(sites::building_range(Tier::MarketTown), (80, 300));
    assert_eq!(sites::building_range(Tier::Town), (300, 1_500));
    // The lattice's salt is its own (pinned), not the plants'.
    assert_eq!(site_salt(), SITE_SALT_PIN);
}

/// Layouts as first recorded (2026-12-03), in micrometres so the last bit of a sine cannot move
/// them: a change to a seed stream or a rule shows here, so it is made on purpose.
#[test]
fn layouts_are_pinned() {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |x: f64| {
        h = (h ^ (x * 1e6).round() as i64 as u64).wrapping_mul(0x0100_0000_01b3);
    };
    for site in [
        a_site(Tier::Town, 7, 400, false),
        a_site(Tier::Village, 9, 30, false),
        a_site(Tier::Camp, 5, 6, false),
    ] {
        let l = layout(&site);
        let rects = l
            .buildings
            .iter()
            .map(|b| (b.footprint, f64::from(b.height_m)))
            .chain(l.fields.iter().map(|f| (f.area, 0.0)));
        for (r, height) in rects {
            for x in [
                r.centre[0],
                r.centre[1],
                r.half[0],
                r.half[1],
                r.yaw,
                height,
            ] {
                eat(x);
            }
        }
        for p in &l.paths {
            for q in &p.points {
                eat(q[0]);
                eat(q[1]);
            }
            eat(p.width_m);
        }
    }
    assert_eq!(h, LAYOUT_PIN);
}

// Updated 2026-12-13 for the smoothstep distribution of grid house heights.
const LAYOUT_PIN: u64 = 1_412_119_131_511_927_158;

/// The settlement lattice's salt as first recorded (2026-12-03).
const SITE_SALT_PIN: u32 = 3_096_217_610;

/// A site's chance goes with its score: water within reach (a lake or the coast) counts 1
/// against 0.4 without, all else (tier, flat ground, cropland) equal.
#[test]
fn the_score_favours_water() {
    let lu = farmed(12.0);
    let dry = plain();
    let mut lake = plain();
    flood(&mut lake, 2.0 * TEXEL_M, 0.0, TEXEL_M + 100.0, 61.0, 3.0);
    let mut sea = grid_at(centre(), BiomeClass::HotDesert, 0, |_| 2.0);
    flood(&mut sea, 2.0 * TEXEL_M, 0.0, TEXEL_M + 100.0, 0.0, 3.0);
    let basis = dry.spec.frame().basis();
    let tile = SiteTile {
        min_m: [-3_000.0, -3_000.0],
        size_m: 6_000.0,
    };
    let (mut fresh, mut coast) = (0, 0);
    // Most cells stop at their chance before reading the ground, so many salts.
    let cells = (0..64).flat_map(|k| lattice_cells_salted(&basis, tile, SITE_CELL_M, k));
    for cell in cells {
        let [a, b, c] =
            [&dry, &lake, &sea].map(|g| decide_cell(&inputs(g, &lu, &[]), &basis, &cell, &[]));
        let (Some(ga), Some(gb), Some(gc)) = (a.ground, b.ground, c.ground) else {
            continue;
        };
        assert!(!ga.fresh_water && !ga.coast && a.refusal.is_none(), "{a:?}");
        // Isolate the water bonus even where the ground slopes toward the shore.
        let slope_factor = |g: &Ground| 1.0 - 0.5 * f64::from(g.slope / MAX_SITE_SLOPE);
        if gb.fresh_water && b.refusal.is_none() && gb.platform_top_m(true).is_none() {
            fresh += 1;
            assert!(
                (b.village_p / a.village_p - 2.5 * slope_factor(&gb) / slope_factor(&ga)).abs()
                    < 1e-6,
                "{} vs {}",
                b.village_p,
                a.village_p
            );
        }
        if gc.coast && c.refusal.is_none() && gc.platform_top_m(true).is_none() {
            coast += 1;
            assert!(
                (c.village_p / a.village_p - 2.5 * slope_factor(&gc) / slope_factor(&ga)).abs()
                    < 1e-6,
                "{} vs {}",
                c.village_p,
                a.village_p
            );
        }
    }
    assert!(fresh > 0 && coast > 0, "{fresh} {coast}");
}

/// The small rules at their edges: the documented tiers' area limits, a site's radius, the kit
/// lookup, which entries start farming, and a one-year phase.
#[test]
fn small_rules_at_their_edges() {
    let site = |ha: f32| site_named("x", 0.0, 0.0, ha, &[(1.0, 0.0)]);
    assert_eq!(site(MARKET_TOWN_HA - 0.01).tier(), Tier::Village);
    assert_eq!(site(MARKET_TOWN_HA).tier(), Tier::MarketTown);
    assert_eq!(site(TOWN_HA - 0.01).tier(), Tier::MarketTown);
    assert_eq!(site(TOWN_HA).tier(), Tier::Town);
    // A hectare is a disc of radius √(10⁴ / π) m.
    assert!((site(1.0).radius_m() - (1e4 / std::f64::consts::PI).sqrt()).abs() < 1e-9);
    assert!((site(4.0).radius_m() - 2.0 * site(1.0).radius_m()).abs() < 1e-9);
    let kits = Kits::new(
        KitId(0),
        vec![("A".to_string(), KitId(1)), ("B".to_string(), KitId(2))],
    );
    assert_eq!(kits.for_culture(Some("B")), KitId(2));
    assert_eq!(kits.for_culture(Some("A")), KitId(1));
    assert_eq!(kits.for_culture(Some("C")), KitId(0));
    assert_eq!(kits.for_culture(None), KitId(0));
    assert!(starts_farming(EntryKind::Technology, "Wheat"));
    assert!(starts_farming(EntryKind::Technology, "Rice farming"));
    assert!(!starts_farming(EntryKind::Technology, "Buckwheat"));
    assert!(!starts_farming(EntryKind::Technology, "Pottery"));
    assert!(!starts_farming(EntryKind::Event, "Farming"));
    assert!(!starts_farming(EntryKind::Civilization, "Wheat"));
    let one_year = r#"{"sites":[{"name":"A","lat":27,"lon":68,"area_ha":5,"phases":[[2000,2000]],"source":"s"}]}"#;
    assert_eq!(
        sites_from_json(one_year).unwrap()[0].phases,
        vec![(bce_age(2000.0), bce_age(2000.0))]
    );
}

/// The field's spatial hash covers every point within the margin of a footprint or a path, also
/// across a bucket's edge (buckets are 64 m, from the region's origin).
#[test]
fn reservation_reaches_across_bucket_edges() {
    let basis = plain().spec.frame().basis();
    let site = a_site(Tier::Village, 1, 1, false);
    let building = |x: f64, z: f64| Building {
        footprint: OrientedRect {
            centre: [x, z],
            half: [0.5, 0.5],
            yaw: 0.0,
        },
        height_m: 3.0,
        form: layout::FORM_HOUSE,
        material: layout::MATERIAL_MUD_BRICK,
    };
    let path = |a: [f64; 2], b: [f64; 2]| Path {
        points: vec![a, b],
        width_m: 2.0,
    };
    let l = Layout {
        buildings: vec![building(63.0, 10.0), building(10.0, 1.0)],
        wholes: vec![],
        paths: vec![
            path([10.0, 63.0], [20.0, 63.0]),
            path([64.5, 30.0], [70.0, 30.0]),
        ],
        fields: vec![],
        landing: None,
        masses: vec![],
        playgrounds: vec![],
        grounds: vec![],
        hard_standing: vec![],
        street_blocks: vec![],
    };
    let field = SettlementField::new(&basis, &[(site, l)]);
    for (x, z) in [
        // East of the first building, across x = 64.
        (64.4, 10.0),
        // North of the second, across z = 0.
        (10.0, -0.4),
        // Either side of the first path, across z = 64 and below it.
        (15.0, 64.9),
        (15.0, 61.1),
        // West of the second path's start, across x = 64.
        (63.1, 30.0),
    ] {
        assert!(field.reserved(x, z), "({x}, {z})");
    }
    for (x, z) in [(64.6, 10.0), (15.0, 65.1), (62.4, 30.0)] {
        assert!(!field.reserved(x, z), "({x}, {z})");
    }
    assert_eq!(field::bucket(63.9, -0.1), (0, -1));
    assert_eq!(field::bucket(64.0, 128.5), (1, 2));
    assert_eq!(field::bucket(-64.0, -64.1), (-1, -2));
}

/// A documented site in the tile is listed however near its far edges it stands, takes its
/// name's FNV-1a hash as its seed, and beyond the region's shift zone along one axis stands at
/// its coordinates even on wet ground.
#[test]
fn documented_sites_at_tile_edges_and_beyond_the_region() {
    let mut g = plain();
    let basis = g.spec.frame().basis();
    let named = |name: &str, x: f64, z: f64| {
        let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(x, z)));
        site_named(name, lat, lon, 5.0, &[(2600.0, 1900.0)])
    };
    let far = g.apron.size_m / 2.0 - DOCUMENTED_SHIFT_M + 20_000.0;
    let docs = [
        named("Mohenjo-daro", 2_500.0, 0.0),
        named("Edge", 0.0, 2_500.0),
        named("Far", far, 0.0),
    ];
    flood(&mut g, far, 0.0, 60_000.0, 61.0, 3.0);
    let lu = farmed(0.5);
    let i = inputs(&g, &lu, &docs);
    let tile = SiteTile {
        min_m: [-3_000.0, -3_000.0],
        size_m: 6_000.0,
    };
    let sites = sites_in(&i, tile);
    let fnv = |name: &str| {
        let mut h = 0x811c_9dc5u32;
        for b in name.bytes() {
            h ^= u32::from(b);
            h = h.wrapping_mul(0x0100_0193);
        }
        h
    };
    for (k, name) in ["Mohenjo-daro", "Edge"].into_iter().enumerate() {
        let s = sites
            .iter()
            .find(|s| s.origin == SiteOrigin::Documented(k))
            .unwrap_or_else(|| panic!("{name} missing"));
        assert_eq!(s.seed, fnv(name), "{name}");
    }
    let at = geo_to_render(docs[2].centre);
    let (fx, fz) = local_of(&g, at);
    assert!(ground_at(&i, at, fx, fz).1, "Far stands in water");
    assert_eq!(place_documented(&i, &basis, &docs[2]), Some(at));
}

/// The score: the chance falls by half from flat ground to the steepest allowed, and a farming
/// site's goes from 0.6 with no cropland to 1 with all cropland.
#[test]
fn the_score_follows_slope_and_cropland() {
    let frame = RegionSpec::new(centre(), AGE, 1).frame().basis();
    let rise = 0.1f32;
    let flat = plain();
    let sloped = grid_at(centre(), BiomeClass::HotDesert, 0, |d| {
        60.0 + rise * frame.dir_to_local(d).map_or(0.0, |(x, _)| x as f32)
    });
    let with = |crop: f32| {
        move |_| LandUseSample {
            density_per_km2: Some(12.0),
            cropland: Some(crop),
            pasture: Some(0.2),
            built: Some(0.0),
            inhabited: Some(true),
        }
    };
    let (none, all) = (with(0.0), with(1.0));
    let basis = flat.spec.frame().basis();
    let tile = SiteTile {
        min_m: [-3_000.0, -3_000.0],
        size_m: 6_000.0,
    };
    let mut seen = 0;
    let cells = (0..64).flat_map(|k| lattice_cells_salted(&basis, tile, SITE_CELL_M, k));
    for cell in cells {
        let a = decide_cell(&inputs(&flat, &none, &[]), &basis, &cell, &[]);
        let b = decide_cell(&inputs(&flat, &all, &[]), &basis, &cell, &[]);
        let c = decide_cell(&inputs(&sloped, &none, &[]), &basis, &cell, &[]);
        let (Some(_), Some(_), Some(gc)) = (a.ground, b.ground, c.ground) else {
            continue;
        };
        seen += 1;
        assert!((gc.slope - rise).abs() < 1e-3, "{gc:?}");
        assert_eq!(a.p, a.village_p);
        assert!(b.p > b.village_p);
        assert!(
            (b.village_p / a.village_p - 1.0 / 0.6).abs() < 1e-6,
            "{} vs {}",
            b.village_p,
            a.village_p
        );
        let want = 1.0 - 0.5 * f64::from(gc.slope / MAX_SITE_SLOPE);
        assert!(
            (c.village_p / a.village_p - want).abs() < 1e-6,
            "{} vs {}",
            c.village_p,
            a.village_p
        );
    }
    assert!(seen > 0);
}

/// Every lattice site draws its building count uniformly from its tier's range, ends included:
/// `lo + ⌊(hi − lo + 1) · u⌋` for its seed's buildings value `u`.
#[test]
fn lattice_sites_draw_their_tier_building_counts() {
    let g = plain();
    let lu = farmed(12.0);
    let basis = g.spec.frame().basis();
    let tile = SiteTile {
        min_m: [-3_000.0, -3_000.0],
        size_m: 6_000.0,
    };
    let mut seen = 0;
    let cells = (0..64).flat_map(|k| lattice_cells_salted(&basis, tile, SITE_CELL_M, k));
    for cell in cells {
        if let Some(site) = decide_cell(&inputs(&g, &lu, &[]), &basis, &cell, &[]).site {
            seen += 1;
            let (lo, hi) = sites::building_range(site.tier);
            assert!((lo..=hi).contains(&site.buildings), "{site:?}");
            let u = crate::vegetation::lattice::seed_unit(cell.seed, sites::STREAM_BUILDINGS);
            let want = lo + (f64::from(hi - lo + 1) * u) as u32;
            assert_eq!(site.buildings, want, "{site:?}");
        }
    }
    assert!(seen > 0);
}

/// HYDE's density where people farm is floored at the farming stand-in (ruling R22); elsewhere,
/// and wherever it is higher, HYDE's stands; where HYDE says nothing, the stand-ins (R18).
#[test]
fn farmers_density_is_floored_at_the_stand_in() {
    use crate::settlement::params::{FALLBACK_FARMING_DENSITY, FALLBACK_FORAGING_DENSITY};
    use crate::settlement::sites::density_per_km2;
    let lu = |d: Option<f32>| LandUseSample {
        density_per_km2: d,
        ..LandUseSample::default()
    };
    assert_eq!(
        density_per_km2(&lu(Some(3.0)), true),
        FALLBACK_FARMING_DENSITY
    );
    assert_eq!(density_per_km2(&lu(Some(80.0)), true), 80.0);
    assert_eq!(density_per_km2(&lu(Some(3.0)), false), 3.0);
    assert_eq!(density_per_km2(&lu(None), true), FALLBACK_FARMING_DENSITY);
    assert_eq!(density_per_km2(&lu(None), false), FALLBACK_FORAGING_DENSITY);
}

/// No lattice tier's layout, at its most buildings, reaches past [`MAX_LATTICE_RADIUS_M`]: the
/// crowding test searches no further.
#[test]
fn lattice_layouts_stay_within_the_max_radius() {
    let mut widest: f64 = 0.0;
    for tier in [Tier::Camp, Tier::Hamlet, Tier::Village, Tier::MarketTown] {
        let (_, mut hi) = super::sites::building_range(tier);
        if tier == Tier::Camp {
            // Biome-varying forager camp tables allow up to 12 shelters.
            hi = hi.max(12);
        }
        let most = Setting {
            axis_yaw: Some(0.3),
            stretch: MAX_STRETCH[tier as usize],
        };
        for seed in 0..64 {
            for (setting, style) in [
                (Setting::OPEN, Style::Grid),
                (most, Style::Grid),
                (most, Style::Packed),
                (most, Style::Longhouses),
                (most, Style::Ring),
                (most, Style::Tell),
                (most, Style::Hippodamian),
                (most, Style::Castrum),
                (most, Style::Wards),
                (most, Style::Plaza),
                (Setting::OPEN, Style::Medieval),
                (most, Style::Medieval),
                (most, Style::Medina),
                (most, Style::Colonial),
                (most, Style::Modern),
                (most, Style::Metro),
            ] {
                let site = Site {
                    setting,
                    style,
                    ..a_site(tier, seed, hi, false)
                };
                widest = widest.max(layout_radius_m(&layout(&site)));
            }
        }
    }
    println!("widest lattice layout: {widest:.0} m");
    assert!(widest <= MAX_LATTICE_RADIUS_M, "{widest}");
}

/// Lattice sites' layouts never meet: any two stand at least their radii plus [`SITE_GAP_M`]
/// apart, however dense the land use.
#[test]
fn lattice_sites_keep_apart() {
    let g = plain();
    for density in [15.0, 60.0, 400.0] {
        let lu = farmed(density);
        let i = inputs(&g, &lu, &[]);
        let tile = SiteTile {
            min_m: [-6_000.0, -6_000.0],
            size_m: 12_000.0,
        };
        let sites: Vec<(Site, f64)> = sites_in(&i, tile)
            .into_iter()
            .map(|s| (s, layout_radius_m(&layout(&s))))
            .collect();
        assert!(sites.len() >= 3, "{density}: {}", sites.len());
        for (k, (a, ra)) in sites.iter().enumerate() {
            for (b, rb) in &sites[k + 1..] {
                let d = super::sites::angle_m(a.centre.0, b.centre.0);
                assert!(
                    d >= ra + rb + SITE_GAP_M,
                    "{density}: {:?} and {:?} {d:.0} m apart, radii {ra:.0} and {rb:.0}",
                    a.tier,
                    b.tier
                );
            }
        }
    }
}

#[test]
fn houses_stay_above_the_swash_on_a_gentle_shore() {
    let mut g = plain();
    reshape(&mut g, |x, _| (x * 0.01) as f32);
    for field in [&mut g.inner, &mut g.apron] {
        field.water_level_m_mut().fill(0.);
    }
    assert_eq!(sites::drawn_water(&g, 10., 0.), None);
    assert!(sites::washes_over(&g, 10., 0.));
    assert!(!sites::washes_over(&g, 50., 0.));
    let site = a_site(Tier::Village, 5, 80, false);
    let lu = farmed(400.);
    let fit = fit_to_water(&inputs(&g, &lu, &[]), &site, layout(&site)).unwrap();
    assert!(!fit.buildings.is_empty());
    for b in fit.buildings {
        for [x, z] in b.footprint.corners() {
            assert!(crate::terrain::swash::swash_crest_m(&g, x, z) <= 0.);
        }
    }
}

#[test]
fn nanjing_halls_and_gates_share_a_row_but_vary_by_district() {
    use super::architecture::{Design, regional_layout};
    let age = YearsBp::of_year(1929);
    let grid = grid_at_age(
        dir(32.05, 118.76667),
        BiomeClass::TemperateBroadleaf,
        0,
        |_| 20.,
        age,
    );
    let land = farmed(400.);
    let tile = SiteTile {
        min_m: [-2000.; 2],
        size_m: 4000.,
    };
    let mut quarters = std::collections::HashSet::new();
    let mut residential = 0;
    for s in sites_in(&inputs(&grid, &land, &[]), tile) {
        if !matches!(s.origin, SiteOrigin::Fabric(_)) {
            continue;
        }
        let built = regional_layout(&s, age);
        let Some(i) = built
            .buildings
            .iter()
            .position(|b| b.form == Design::Palace.form() || b.form == Design::Pavilion.form())
        else {
            if built
                .buildings
                .iter()
                .any(|b| b.form == Design::ChineseHouse.form())
            {
                residential += 1;
            }
            continue;
        };
        let hall = built.buildings[i].footprint;
        let gate = built.buildings[i + 1];
        assert_eq!(gate.form, Design::Gatehouse.form());
        let [x, z] = gate.footprint.centre;
        let [along, across] = hall.to_local(x, z);
        assert!(across.abs() < 0.01 && along.abs() < 30.);
        quarters.insert(hall.centre.map(|v| v > 0.));
        assert_eq!(regional_layout(&s, age).buildings[i].footprint, hall);
    }
    assert!(residential > 0);
    assert!(quarters.len() >= 3, "hall locations: {quarters:?}");
}

#[test]
fn chinese_city_blocks_keep_their_houses_roof_finish() {
    use super::architecture::{Design, regional_layout};
    for (lat, lon, year) in [(32.05, 118.76667, 1929), (31.3108, 120.6211, 1450)] {
        let age = YearsBp::of_year(year);
        let grid = grid_at_age(
            dir(lat, lon),
            BiomeClass::TemperateBroadleaf,
            0,
            |_| 20.,
            age,
        );
        let land = farmed(400.);
        let tile = SiteTile {
            min_m: [-500.; 2],
            size_m: 1000.,
        };
        let layouts = sites_in(&inputs(&grid, &land, &[]), tile)
            .into_iter()
            .filter(|s| matches!(s.origin, SiteOrigin::Fabric(_)))
            .map(|s| regional_layout(&s, age));
        // Each block takes the look of one of its own houses, the region's among them.
        let house = Design::ChineseHouse.form();
        let (mut blocks, mut own) = (0, 0);
        for l in layouts {
            for m in &l.masses {
                let looks_alike = |b: &&Building| (b.form, b.material) == (m.form, m.material);
                let mut held = l.buildings.iter().filter(|b| {
                    let [x, z] = b.footprint.centre;
                    m.footprint.contains(x, z, 0.0)
                });
                let bare = held.clone().next().is_none();
                assert!(bare || held.any(|b| looks_alike(&b)));
                blocks += 1;
                own += usize::from(m.form == house);
            }
        }
        assert!(own * 10 > blocks && own < blocks, "{own} of {blocks}");
    }
}

/// A fitted layout keeps no building, path or field in drawn water, and a site mostly in water
/// is dropped.
#[test]
fn fitted_layouts_stay_out_of_water() {
    let mut g = plain();
    flood(&mut g, 0.0, 0.0, 4_000.0, 59.0, 3.0);
    let lu = farmed(400.0);
    let i = inputs(&g, &lu, &[]);
    let basis = g.spec.frame().basis();
    let wet = |site: &Site, p: [f64; 2]| {
        let local = RegionFrame {
            center: site.centre,
        }
        .basis();
        let (x, z) = basis.dir_to_local(local.local_to_dir(p[0], p[1])).unwrap();
        crate::terrain::blended_surface_m(&g, x, z)
            > crate::terrain::blended_height_m(&g, x, z) + 0.05
    };
    let tile = SiteTile {
        min_m: [-5_500.0, -5_500.0],
        size_m: 11_000.0,
    };
    let (mut trimmed, mut dropped) = (0, 0);
    let sites = sites_in(&i, tile);
    assert!(sites.len() > 10, "{}", sites.len());
    for s in &sites {
        let raw = layout(s);
        let Some(fit) = fit_to_water(&i, s, raw.clone()) else {
            dropped += 1;
            continue;
        };
        trimmed += usize::from(fit.buildings.len() < raw.buildings.len());
        for b in &fit.buildings {
            assert!(!wet(s, b.footprint.centre), "{s:?}");
            assert!(
                !b.footprint.corners().into_iter().any(|c| wet(s, c)),
                "{s:?}"
            );
        }
        for p in &fit.paths {
            assert!(p.points.len() >= 2);
            assert!(!p.points.iter().any(|&q| wet(s, q)), "{s:?}");
        }
        for f in &fit.fields {
            assert!(!wet(s, f.area.centre));
        }
    }
    println!(
        "{} sites, {trimmed} trimmed, {dropped} dropped",
        sites.len()
    );
    assert!(trimmed + dropped > 0);
    // A village on the shore loses only its wet buildings; one standing in the lake goes.
    let village = |x: f64| Site {
        centre: basis.local_to_dir(x, 0.0),
        ..a_site(Tier::Village, 5, 80, false)
    };
    // Keep the same two distances from the high-water line as from the
    // resting shoreline before WaterFit started allowing for the swash.
    let reach = f64::from(crate::terrain::swash::SWASH_REACH_M);
    let shore = village(4_150.0 + reach);
    let fit = fit_to_water(&i, &shore, layout(&shore)).expect("mostly dry");
    assert!(
        (60..80).contains(&fit.buildings.len()),
        "{}",
        fit.buildings.len()
    );
    let bank = village(4_000.0 + reach);
    let dry_houses = fit_to_water(&i, &bank, layout(&bank)).expect("documented shore settlement");
    assert!((1..60).contains(&dry_houses.buildings.len()));
    let procedural = Site {
        origin: sites
            .iter()
            .find(|s| matches!(s.origin, SiteOrigin::Lattice(_)))
            .unwrap()
            .origin,
        ..bank
    };
    assert_eq!(fit_to_water(&i, &procedural, layout(&procedural)), None);
    let submerged = village(0.0);
    assert_eq!(fit_to_water(&i, &submerged, layout(&submerged)), None);
    // Dry ground leaves a layout as it was.
    let dry = plain();
    let i = inputs(&dry, &lu, &[]);
    for s in sites_in(&i, tile).iter().take(10) {
        assert_eq!(fit_to_water(&i, s, layout(s)), Some(layout(s)));
    }
}

/// Reshapes `grid`'s ground to `h(x, z)` (region-local metres), leaving it dry.
fn reshape(grid: &mut RegionGrid, h: impl Fn(f64, f64) -> f32) {
    for f in [&mut grid.inner, &mut grid.apron] {
        for row in 0..f.res() {
            for col in 0..f.res() {
                let (x, z) = f.local_of(row, col);
                let i = (row * f.res() + col) as usize;
                f.elevation_m_mut()[i] = h(x, z);
            }
        }
    }
}

/// A site lines up along the shore of water to one side (stretched its most), along the
/// contour of a slope (stretched more the steeper), and along a valley; open, level ground
/// leaves it open, and camps and documented sites stay open.
#[test]
fn settings_follow_the_ground() {
    let lu = farmed(60.0);
    // The axis's yaw, folded to a half turn, against the expected one.
    let near = |yaw: Option<f64>, want: f64| {
        let d = (yaw.expect("an axis") - want).rem_euclid(std::f64::consts::PI);
        d.min(std::f64::consts::PI - d) < 0.15
    };
    let north_south = std::f64::consts::FRAC_PI_2;
    // A lake to the west of the site: the village runs north–south along its shore.
    let mut g = plain();
    flood(&mut g, 0.0, 0.0, 4_000.0, 59.0, 3.0);
    let i = inputs(&g, &lu, &[]);
    let basis = g.spec.frame().basis();
    let shore = setting_at(&i, basis.local_to_dir(4_100.0, 0.0), Tier::Village);
    assert!(near(shore.axis_yaw, north_south), "{shore:?}");
    assert_eq!(shore.stretch, MAX_STRETCH[Tier::Village as usize]);
    // Ground rising 8 % to the east: the contour runs north–south.
    let mut g = plain();
    reshape(&mut g, |x, _| (60.0 + 0.08 * x) as f32);
    let i = inputs(&g, &lu, &[]);
    let slope = setting_at(&i, centre(), Tier::Village);
    assert!(near(slope.axis_yaw, north_south), "{slope:?}");
    let want = 1.0 + 1.5 * (0.08 - CONTOUR_SLOPE[0]) / (CONTOUR_SLOPE[1] - CONTOUR_SLOPE[0]);
    assert!((slope.stretch - want).abs() < 0.05, "{slope:?} vs {want}");
    // A valley running east–west: the village runs along it.
    let mut g = plain();
    reshape(&mut g, |_, z| (60.0 + 0.001 * z * z) as f32);
    let i = inputs(&g, &lu, &[]);
    let valley = setting_at(&i, centre(), Tier::Hamlet);
    assert!(near(valley.axis_yaw, 0.0), "{valley:?}");
    assert_eq!(valley.stretch, MAX_STRETCH[Tier::Hamlet as usize]);
    assert_eq!(setting_at(&i, centre(), Tier::Camp), Setting::OPEN);
    // Level, dry ground.
    let g = plain();
    let i = inputs(&g, &lu, &[]);
    assert_eq!(setting_at(&i, centre(), Tier::Village), Setting::OPEN);
}

/// A lined-up layout runs along its axis: its buildings reach further along it than across.
#[test]
fn stretched_layouts_run_along_their_axis() {
    for (tier, n) in [
        (Tier::Hamlet, 20),
        (Tier::Village, 80),
        (Tier::MarketTown, 300),
    ] {
        for yaw in [0.0, 1.0, 2.5] {
            let site = Site {
                setting: Setting {
                    axis_yaw: Some(yaw),
                    stretch: MAX_STRETCH[tier as usize],
                },
                ..a_site(tier, 3, n, false)
            };
            let l = layout(&site);
            assert_eq!(l.buildings.len(), n as usize);
            let (s, c) = l.buildings[0].footprint.yaw.sin_cos();
            let (mut along, mut across) = (0.0f64, 0.0f64);
            for b in &l.buildings {
                let [x, z] = b.footprint.centre;
                along = along.max((x * c - z * s).abs());
                across = across.max((x * s + z * c).abs());
            }
            assert!(along > 1.2 * across, "{tier:?} {yaw}: {along} vs {across}");
        }
    }
}

/// Camps come as rings, crescents and clusters by their seed, every shelter joined to the
/// hearth, and none overlapping (the property tests cover overlap and joins at any size).
#[test]
fn camps_take_three_shapes() {
    use std::f64::consts::TAU;
    let (mut rings, mut crescents, mut clusters) = (0, 0, 0);
    for seed in 0..60 {
        let l = layout(&a_site(Tier::Camp, seed, 6, false));
        assert_eq!(l.buildings.len(), 6);
        let radii: Vec<f64> = l
            .buildings
            .iter()
            .map(|b| b.footprint.centre[0].hypot(b.footprint.centre[1]))
            .collect();
        let mut angles: Vec<f64> = l
            .buildings
            .iter()
            .map(|b| {
                b.footprint.centre[1]
                    .atan2(b.footprint.centre[0])
                    .rem_euclid(TAU)
            })
            .collect();
        angles.sort_by(f64::total_cmp);
        let widest_gap = (0..6)
            .map(|k| (angles[(k + 1) % 6] - angles[k]).rem_euclid(TAU))
            .fold(0.0, f64::max);
        let even = radii.iter().all(|r| (r - radii[0]).abs() < 1e-9);
        if even && widest_gap < TAU / 5.0 {
            rings += 1;
        } else if even {
            // The open side: 160 degrees.
            assert!(
                (widest_gap - 160f64.to_radians()).abs() < 1e-6,
                "{seed}: {widest_gap}"
            );
            crescents += 1;
        } else {
            clusters += 1;
        }
    }
    assert!(
        rings >= 10 && crescents >= 10 && clusters >= 10,
        "{rings} {crescents} {clusters}"
    );
}

/// Every culture given a style is a civilization in the shipped chronology, and the styles
/// land where the archaeology puts them.
#[test]
fn cultures_pick_their_styles() {
    let chron = crate::culture::Chronology::shipped();
    for (name, _) in styles::CULTURE_STYLES {
        assert!(
            chron
                .entries()
                .iter()
                .any(|e| e.kind == crate::culture::EntryKind::Civilization && e.name == *name),
            "{name} is no civilization in the chronology"
        );
    }
    let at = |lat: f64, lon: f64, bce: f64| {
        style_at(latlon_to_geo(lat, lon), bce_age(bce), Tier::Village)
    };
    let town_at = |lat: f64, lon: f64, bce: f64| {
        style_at(latlon_to_geo(lat, lon), bce_age(bce), Tier::MarketTown)
    };
    // Çatalhöyük, 6500 BCE.
    assert_eq!(at(37.67, 32.83, 6500.0), Style::Packed);
    // The Linear Pottery heartland, 5200 BCE.
    assert_eq!(at(50.5, 10.0, 5200.0), Style::Longhouses);
    // Trypillia's mega-sites, 3900 BCE.
    assert_eq!(at(48.8, 30.5, 3900.0), Style::Ring);
    // Mohenjo-daro, 2260 BCE.
    assert_eq!(at(27.3, 68.1, 2260.0), Style::Grid);
    assert_eq!(style_for_culture("Harappa"), Some(Style::Grid));
    // Ur, 2500 BCE.
    assert_eq!(at(30.96, 46.10, 2500.0), Style::Tell);
    // Mycenae, 1300 BCE.
    assert_eq!(at(37.73, 22.75, 1300.0), Style::Tell);
    // Attica (Athens's own cell centre is in the Saronic Gulf), 800 BCE; Attica, Corinth,
    // Miletus and Olynthus, 400 BCE; Corinth under Rome, 100 CE.
    assert_eq!(at(38.05, 23.8, 800.0), Style::Packed);
    assert_eq!(at(38.05, 23.8, 400.0), Style::Hippodamian);
    assert_eq!(at(37.91, 22.88, 400.0), Style::Hippodamian);
    assert_eq!(at(37.53, 27.28, 400.0), Style::Hippodamian);
    assert_eq!(at(40.29, 23.35, 400.0), Style::Hippodamian);
    assert_eq!(at(37.91, 22.88, -100.0), Style::Castrum);
    // Carthage's hinterland, 300 BCE.
    assert_eq!(at(36.6, 10.1, 300.0), Style::Hippodamian);
    // Rome, 100 CE.
    assert_eq!(at(41.9, 12.5, -100.0), Style::Castrum);
    // Chang'an, 700 CE.
    assert_eq!(at(34.27, 108.94, -700.0), Style::Wards);
    // Paris and Cologne, 1200 CE; Rome after its fall.
    assert_eq!(at(48.85, 2.35, -1200.0), Style::Medieval);
    assert_eq!(at(50.94, 6.96, -1200.0), Style::Medieval);
    assert_eq!(at(41.9, 12.5, -900.0), Style::Medieval);
    // Baghdad, 900 CE; Cairo, 1200 CE; Isfahan, 1100 CE; Mecca, 700 CE.
    assert_eq!(at(33.31, 44.36, -900.0), Style::Medina);
    assert_eq!(at(30.05, 31.25, -1200.0), Style::Medina);
    assert_eq!(at(32.65, 51.67, -1100.0), Style::Medina);
    assert_eq!(at(21.42, 39.83, -700.0), Style::Medina);
    // New York's villages and towns, 1700, 1800 and 1925; Mexico City's, 1700.
    assert_eq!(at(40.75, -73.9, -1800.0), Style::Colonial);
    assert_eq!(at(40.75, -73.9, -1925.0), Style::Colonial);
    assert_eq!(town_at(40.75, -73.9, -1925.0), Style::Modern);
    assert_eq!(town_at(40.75, -73.9, -1800.0), Style::Colonial);
    assert_eq!(town_at(19.43, -99.13, -1700.0), Style::Colonial);
    // Europe's villages stay medieval while its towns grow dense.
    assert_eq!(at(48.85, 2.35, -1900.0), Style::Medieval);
    assert_eq!(town_at(48.85, 2.35, -1900.0), Style::Modern);
    // Present-day towns take towers and suburbs from 1970; their villages don't.
    assert_eq!(town_at(48.85, 2.35, -1960.0), Style::Modern);
    assert_eq!(town_at(48.85, 2.35, -2000.0), Style::Metro);
    assert_eq!(town_at(40.75, -73.9, -2000.0), Style::Metro);
    assert_eq!(town_at(35.68, 139.69, -2000.0), Style::Metro);
    assert_ne!(at(48.85, 2.35, -2000.0), Style::Metro);
    for (id, _, _, _) in styles::REGION_ERA_STYLES {
        assert!(
            crate::culture::Regions::shipped().id(id).is_some(),
            "{id} is no region"
        );
    }
    // Tikal, 700 CE, and Cahokia, 1100 CE.
    assert_eq!(at(17.22, -89.62, -700.0), Style::Plaza);
    assert_eq!(at(38.66, -90.06, -1100.0), Style::Plaza);
    // Modern Arctic towns and villages (Nuuk in 2026 vs 1776).
    let nuuk = latlon_to_geo(64.175, -51.736);
    assert_eq!(town_at(64.175, -51.736, -2026.0), Style::Metro);
    assert_eq!(town_at(64.175, -51.736, -1960.0), Style::Modern);
    assert_eq!(
        coverage::family_at(nuuk, YearsBp(0.0), Tier::MarketTown, Style::Metro),
        "metro"
    );
    assert_eq!(
        coverage::family_at(nuuk, YearsBp(0.0), Tier::Village, Style::Grid),
        "metro"
    );
    assert_eq!(
        coverage::family_at(nuuk, YearsBp(0.0), Tier::Camp, Style::Grid),
        "metro"
    );
    assert_eq!(
        coverage::family_at(nuuk, YearsBp::of_year(1776), Tier::Village, Style::Grid),
        "northern-arctic"
    );
}

#[test]
fn arctic_tundra_with_zero_hyde_has_no_farming_village() {
    let chron = crate::culture::Chronology::shipped();
    let regions = crate::culture::regions::Regions::shipped();
    let quebec_tundra = latlon_to_geo(58.495, -64.876);
    assert_eq!(first_farming(chron, regions, quebec_tundra), None);
    let empty = LandUseSample {
        density_per_km2: Some(0.0),
        cropland: Some(0.0),
        pasture: Some(0.0),
        built: Some(0.0),
        ..LandUseSample::default()
    };
    assert_eq!(sites::density_per_km2(&empty, true), 0.0);
    let few = crate::landuse::scarce::PER_KM2;
    let scarce = LandUseSample {
        density_per_km2: Some(few),
        ..empty
    };
    assert_eq!(sites::density_per_km2(&scarce, true), few);
    assert_eq!(lattice_tier(&empty, 12.0, true, false), Tier::Camp);
    assert_eq!(lattice_tier(&empty, 12.0, true, true), Tier::Camp);
}

/// A town of a style with a landmark gives it the place of one house: the largest building,
/// first, and a palace north of the centre.
#[test]
fn towns_hold_their_landmark() {
    for (style, height) in [
        (Style::Tell, 13.0),
        (Style::Hippodamian, 9.0),
        (Style::Castrum, 9.0),
        (Style::Wards, 9.0),
        (Style::Plaza, 20.0),
    ] {
        for seed in 0..12 {
            let l = layout(&Site {
                style,
                ..a_site(Tier::Town, seed, 200, false)
            });
            assert_eq!(l.buildings.len(), 200, "{style:?}");
            let first = l.buildings[0];
            assert_eq!(first.height_m, height, "{style:?}");
            let area = |b: &Building| b.footprint.half[0] * b.footprint.half[1];
            assert!(
                l.buildings[1..].iter().all(|b| area(b) < area(&first)),
                "{style:?} {seed}"
            );
            if matches!(style, Style::Wards | Style::Plaza) {
                assert!(first.footprint.centre[1] < -10.0, "{:?}", first.footprint);
            }
        }
        // A village of the same style has none.
        let l = layout(&Site {
            style,
            ..a_site(Tier::Town, 3, 12, false)
        });
        assert!(l.buildings.iter().all(|b| b.height_m < height), "{style:?}");
    }
}

/// The planned towns keep near the cardinal directions, unstretched, whatever the ground.
#[test]
fn planned_towns_ignore_the_ground() {
    let steep = Setting {
        axis_yaw: Some(1.0),
        stretch: 2.5,
    };
    for style in [Style::Hippodamian, Style::Castrum, Style::Wards] {
        for seed in 0..20 {
            let l = layout(&Site {
                style,
                setting: steep,
                ..a_site(Tier::Town, seed, 150, false)
            });
            for b in &l.buildings {
                assert!(
                    b.footprint.yaw.abs() <= 4f64.to_radians() + 1e-12,
                    "{style:?}: {:?}",
                    b.footprint
                );
            }
            let (lo, hi) = l
                .buildings
                .iter()
                .fold(([0.0f64; 2], [0.0f64; 2]), |(lo, hi), b| {
                    let c = b.footprint.centre;
                    (
                        [lo[0].min(c[0]), lo[1].min(c[1])],
                        [hi[0].max(c[0]), hi[1].max(c[1])],
                    )
                });
            let (w, d) = (hi[0] - lo[0], hi[1] - lo[1]);
            assert!(
                w.max(d) / w.min(d) < 1.8,
                "{style:?} {seed}: {w:.0} by {d:.0}"
            );
        }
    }
}

/// A tell town's blocks each turn their own way, within the limit, and some plots stay open.
#[test]
fn tell_blocks_turn_and_leave_gaps() {
    for seed in 0..10 {
        let site = Site {
            style: Style::Tell,
            ..a_site(Tier::Town, seed, 200, false)
        };
        let l = layout(&site);
        let houses = &l.buildings[1..];
        let mut yaws: Vec<f64> = houses.iter().map(|b| b.footprint.yaw).collect();
        yaws.sort_by(f64::total_cmp);
        yaws.dedup();
        assert!(yaws.len() >= 4, "{seed}: {yaws:?}");
        assert!(
            yaws[yaws.len() - 1] - yaws[0] <= 0.24 + 1e-12,
            "{seed}: {yaws:?}"
        );
        // Open plots push the town out: it reaches further than the same town without them.
        let grid = layout(&Site {
            style: Style::Grid,
            ..site
        });
        assert!(
            layout_radius_m(&l) >= layout_radius_m(&grid),
            "{seed}: {} < {}",
            layout_radius_m(&l),
            layout_radius_m(&grid)
        );
    }
}

/// Longhouses: long, narrow and all turned the same way, within the shared orientation.
#[test]
fn longhouses_run_parallel() {
    for seed in 0..20 {
        let l = layout(&Site {
            style: Style::Longhouses,
            ..a_site(Tier::Village, seed, 40, false)
        });
        assert_eq!(l.buildings.len(), 40);
        let yaw = l.buildings[0].footprint.yaw;
        assert!(
            (yaw - 0.75 * std::f64::consts::PI).abs() <= 0.3 + 1e-12,
            "{yaw}"
        );
        for b in &l.buildings {
            let f = b.footprint;
            assert_eq!(f.yaw, yaw);
            assert!(f.half[0] >= 2.5 * f.half[1], "{f:?}");
            assert!(
                (17.0 - 1e-9..=29.0 + 1e-9).contains(&(2.0 * f.half[0])),
                "{f:?}"
            );
        }
    }
}

/// A ring village keeps its centre open and sets its houses on rings, long side across.
#[test]
fn ring_villages_keep_an_open_centre() {
    for (tier, n) in [
        (Tier::Hamlet, 6u32),
        (Tier::Village, 80),
        (Tier::MarketTown, 300),
    ] {
        let l = layout(&Site {
            style: Style::Ring,
            ..a_site(tier, 11, n, false)
        });
        assert_eq!(l.buildings.len(), n as usize);
        let open = 18.0 + 2.0 * f64::from(n).sqrt();
        for b in &l.buildings {
            let f = b.footprint;
            let nearest = f
                .corners()
                .iter()
                .map(|c| c[0].hypot(c[1]))
                .fold(f64::MAX, f64::min);
            assert!(nearest >= open, "{tier:?}: {f:?} within {open}");
            // Long side across the ring: the long axis points at the centre.
            let along = [f.yaw.cos(), -f.yaw.sin()];
            let out = [f.centre[0], f.centre[1]];
            let cos = (along[0] * out[0] + along[1] * out[1]) / out[0].hypot(out[1]);
            assert!(cos.abs() > 0.999, "{f:?}");
        }
    }
}

/// A plaza town leaves its centre open: no building stands within the plaza block, the pyramid
/// faces it from the north, and a larger town closes its sides with lower platforms.
#[test]
fn plaza_towns_keep_their_plaza_open() {
    for (tier, n, marks) in [(Tier::Village, 40u32, 1), (Tier::Town, 200, 3)] {
        for seed in 0..10 {
            let l = layout(&Site {
                style: Style::Plaza,
                ..a_site(tier, seed, n, false)
            });
            assert_eq!(l.buildings.len(), n as usize);
            let stepped: Vec<_> = l
                .buildings
                .iter()
                .filter(|b| b.form == super::layout::FORM_STEPPED)
                .collect();
            assert_eq!(stepped.len(), marks, "{tier:?} {seed}");
            assert!(stepped[0].footprint.centre[1] < 0.0);
            // Nothing within 8 m of the plaza's centre (the block's centre, near the origin).
            let plaza = [stepped[0].footprint.centre[0], 10.0];
            for b in &l.buildings {
                let c = b.footprint.centre;
                assert!(
                    (c[0] - plaza[0]).hypot(c[1] - plaza[1]) > 8.0,
                    "{tier:?} {seed}: {:?}",
                    b.footprint
                );
            }
        }
    }
}

/// A medieval village: a street village's houses line one street, a green village's face an
/// open green; every house a thatched cottage.
#[test]
fn medieval_villages_line_a_street_or_a_green() {
    let (mut streets, mut greens) = (0, 0);
    for seed in 0..40 {
        for (tier, n) in [(Tier::Hamlet, 12u32), (Tier::Village, 70)] {
            let site = Site {
                style: Style::Medieval,
                ..a_site(tier, seed, n, false)
            };
            let l = layout(&site);
            assert_eq!(l.buildings.len(), n as usize);
            assert!(l.buildings.iter().all(|b| b.form == FORM_SHELTER));
            // A street village's houses all stand within a few metres of its street's line.
            let road = l.paths.iter().max_by(|a, b| {
                let len = |p: &Path| {
                    let (a, b) = (p.points[0], p.points[p.points.len() - 1]);
                    (a[0] - b[0]).hypot(a[1] - b[1])
                };
                len(a).total_cmp(&len(b))
            });
            let road = road.unwrap();
            let (a, b) = (road.points[0], road.points[road.points.len() - 1]);
            let dir = [(b[0] - a[0]), (b[1] - a[1])];
            let len = dir[0].hypot(dir[1]);
            let off = |c: [f64; 2]| ((c[0] - a[0]) * dir[1] - (c[1] - a[1]) * dir[0]).abs() / len;
            let straight = road.points.len() == 2
                && l.buildings.iter().all(|b| off(b.footprint.centre) < 12.0);
            if straight {
                streets += 1;
                assert!(n <= 30);
            } else {
                greens += 1;
                // A village-sized green, however many houses: the lane round it stays within
                // 80 m of the centre, the rest of the houses lining the road through.
                let lane = l.paths.iter().find(|p| p.points.len() > 2).unwrap();
                assert!(
                    lane.points.iter().all(|p| p[0].hypot(p[1]) < 80.0),
                    "{seed}"
                );
                // Nothing on the green: no house within 20 m of the centre.
                for b in &l.buildings {
                    let c = b.footprint.centre;
                    assert!(c[0].hypot(c[1]) > 20.0, "{seed}: {:?}", b.footprint);
                }
            }
        }
    }
    assert!(streets >= 10 && greens >= 40, "{streets} {greens}");
}

/// A medieval market town: narrow houses wall to wall on their streets, a market place with
/// the church; a medina's courtyard houses round the great mosque.
#[test]
fn market_towns_and_medinas_hold_their_centres() {
    for seed in 0..10 {
        let l = layout(&Site {
            style: Style::Medieval,
            ..a_site(Tier::MarketTown, seed, 200, false)
        });
        assert_eq!(l.buildings.len(), 200);
        assert_eq!(l.buildings[0].height_m, 16.0);
        for b in &l.buildings[1..] {
            let [w, d] = b.footprint.half;
            assert!(
                w <= 9.0 / 2.0 && d <= 34.0 * 0.42 / 2.0 + 1e-9,
                "{:?}",
                b.footprint
            );
            assert_eq!(b.form, FORM_SHELTER);
        }
        let l = layout(&Site {
            style: Style::Medina,
            ..a_site(Tier::Town, seed, 400, false)
        });
        assert_eq!(l.buildings.len(), 400);
        let mosque = l.buildings[0];
        assert_eq!(mosque.form, FORM_COURTYARD_HOUSE);
        assert!(mosque.footprint.half[0] > 10.0, "{:?}", mosque.footprint);
    }
}

/// A colonial site stays on the compass round its square; a modern town's blocks stand wall
/// to wall, several storeys high.
#[test]
fn colonial_and_modern_towns() {
    for seed in 0..10 {
        let l = layout(&Site {
            style: Style::Colonial,
            setting: Setting {
                axis_yaw: Some(1.0),
                stretch: 2.0,
            },
            ..a_site(Tier::MarketTown, seed, 150, false)
        });
        assert_eq!(l.buildings.len(), 150);
        assert_eq!(l.buildings[0].height_m, 12.0);
        assert!(
            l.buildings
                .iter()
                .all(|b| b.footprint.yaw.abs() <= 2f64.to_radians() + 1e-12)
        );
        let l = layout(&Site {
            style: Style::Modern,
            ..a_site(Tier::Town, seed, 600, false)
        });
        assert_eq!(l.buildings.len(), 600);
        for b in &l.buildings {
            assert!(b.height_m >= 10.0 && b.footprint.half[0] >= 0.96 * 5.0 - 1e-9);
        }
    }
}

/// A present-day town off the recorded cities has a main street of shops and flats at its centre
/// (no courtyard blocks: Tony, 2026-12-28, in Maryland) and detached houses round them, and no tower however large it is (Tony, 2026-12-24: Bagan's
/// towers beside the temples).
#[test]
fn metro_towns_are_low_with_suburbs_round_their_centre() {
    use super::layout::METRO_CENTRE_M;
    for (tier, n) in [
        (Tier::MarketTown, 80),
        (Tier::MarketTown, 300),
        (Tier::Town, 600),
    ] {
        for seed in 0..20 {
            let l = layout(&Site {
                style: Style::Metro,
                ..a_site(tier, seed, n, false)
            });
            assert_eq!(l.buildings.len(), n as usize);
            // The main street's shops: town houses, and plain blocks taller than any house.
            let suburban = |b: &&super::layout::Building| b.form == FORM_HOUSE && b.height_m <= 8.5;
            let houses = l.buildings.iter().filter(suburban);
            let blocks = l.buildings.iter().filter(|b| !suburban(b));
            assert!(blocks.clone().count() >= n as usize / 4, "{n}");
            assert!(houses.clone().count() > blocks.clone().count(), "{n}");
            let [lo, hi] = METRO_CENTRE_M;
            assert!(hi < 15.0 && blocks.clone().all(|b| (lo..=hi).contains(&b.height_m)));
            assert!(blocks.clone().all(|b| b.form != FORM_COURTYARD_HOUSE));
            let looks: std::collections::BTreeSet<_> =
                blocks.clone().map(|b| (b.form.0, b.material.0)).collect();
            assert!(looks.len() >= 3, "{looks:?}");
            // Every front (+z) looks onto the street its path runs to.
            for (b, path) in l
                .buildings
                .iter()
                .zip(&l.paths[l.paths.len() - n as usize..])
            {
                let [x, z] = path.points[1];
                assert!(b.footprint.to_local(x, z)[1] > b.footprint.half[1]);
            }
            // The blocks stand nearer the centre than the houses, on average.
            let mean = |bs: Vec<&super::Building>| {
                bs.iter()
                    .map(|b| b.footprint.centre[0].hypot(b.footprint.centre[1]))
                    .sum::<f64>()
                    / bs.len() as f64
            };
            assert!(mean(blocks.collect()) < mean(houses.collect()), "{n}");
        }
    }
}

#[test]
fn a_climate_follows_its_biome() {
    use super::Climate;
    use crate::region::biome::BiomeClass;
    assert_eq!(Climate::of(Some(BiomeClass::Tundra)), Climate::Cold);
    assert_eq!(Climate::of(Some(BiomeClass::Steppe)), Climate::Cold);
    assert_eq!(
        Climate::of(Some(BiomeClass::TemperateBroadleaf)),
        Climate::Temperate
    );
    assert_eq!(Climate::of(Some(BiomeClass::MonsoonSavanna)), Climate::Warm);
    assert_eq!(Climate::of(Some(BiomeClass::Mediterranean)), Climate::Warm);
    assert_eq!(Climate::of(None), Climate::Temperate);
    // Every biome has a climate, and the names are the kit table's.
    for b in BiomeClass::ALL {
        let _ = Climate::of(Some(b));
    }
    let names: Vec<&str> = Climate::ALL.iter().map(|c| c.name()).collect();
    assert_eq!(names, ["cold", "temperate", "warm"]);
}

/// Lower Central America's chiefdoms caption where they lived and build in their styles: Gran
/// Coclé's plaza rings round the Gulf of Parita, the Diquís spheres in southern Costa Rica, the
/// Tairona terraces in the Sierra Nevada de Santa Marta; each ends when its towns turn colonial.
#[test]
fn the_chibchan_chiefdoms_caption_and_build_where_they_lived() {
    use crate::culture::{Chronology, Regions, culture_at};
    let (chron, regions) = (Chronology::shipped(), Regions::shipped());
    let names = |lat: f64, lon: f64, bce: f64| -> Vec<String> {
        culture_at(chron, regions, latlon_to_geo(lat, lon), bce_age(bce))
            .iter()
            .map(|a| chron.get(a.civilization).name.clone())
            .collect()
    };
    let at = |lat: f64, lon: f64, bce: f64| {
        style_at(latlon_to_geo(lat, lon), bce_age(bce), Tier::Village)
    };
    // El Caño (Coclé), Palmar Sur (the Diquís delta) and Ciudad Perdida.
    let (cano, palmar, teyuna) = ((8.42, -80.52), (8.95, -83.47), (11.04, -73.93));
    for (place, name, style, bce, gone) in [
        (cano, "Gran Coclé", Style::Ring, -800.0, -1550.0),
        (palmar, "Diquís", Style::Spheres, -1000.0, -1550.0),
        (teyuna, "Tairona", Style::Terraces, -1200.0, -1650.0),
    ] {
        assert!(
            names(place.0, place.1, bce).contains(&name.to_string()),
            "{name}"
        );
        assert_eq!(at(place.0, place.1, bce), style, "{name}");
        assert!(
            !names(place.0, place.1, gone).contains(&name.to_string()),
            "{name}"
        );
        assert_eq!(at(place.0, place.1, gone), Style::Colonial, "{name}");
    }
    // Each only where it lived: no Tairona in Panama, no Diquís in the Sierra.
    assert!(!names(cano.0, cano.1, -1200.0).contains(&"Tairona".to_string()));
    assert!(!names(teyuna.0, teyuna.1, -1000.0).contains(&"Diquís".to_string()));
}

/// A Diquís village's spheres take the place of some houses: in a line across the plaza, inside
/// the ring of houses, as wide as tall within the known sizes; a small village has none.
#[test]
fn diquis_villages_set_spheres_across_their_plaza() {
    use super::layout::{FORM_SPHERE, MATERIAL_MONUMENT, SPHERE_DIAMETER_M};
    for seed in 0..12 {
        let site = Site {
            style: Style::Spheres,
            ..a_site(Tier::Village, seed, 48, false)
        };
        let l = layout(&site);
        assert_eq!(l.buildings.len(), 48);
        let (spheres, houses): (Vec<&Building>, Vec<&Building>) =
            l.buildings.iter().partition(|b| b.form == FORM_SPHERE);
        assert_eq!(spheres.len(), 6, "{seed}");
        let r = |b: &Building| b.footprint.centre[0].hypot(b.footprint.centre[1]);
        let nearest_house = houses.iter().map(|b| r(b)).fold(f64::MAX, f64::min);
        for s in &spheres {
            let d = 2.0 * s.footprint.half[0];
            assert_eq!(s.footprint.half[0], s.footprint.half[1]);
            assert!((d - f64::from(s.height_m)).abs() < 1e-5);
            assert!((SPHERE_DIAMETER_M[0]..=SPHERE_DIAMETER_M[1]).contains(&d));
            assert_eq!(s.material, MATERIAL_MONUMENT);
            assert!(
                r(s) + d < nearest_house,
                "{seed}: {} vs {nearest_house}",
                r(s)
            );
        }
        // One line through the centre.
        let [a, b] = [spheres[0].footprint.centre, spheres[1].footprint.centre];
        for s in &spheres[2..] {
            let [x, y] = s.footprint.centre;
            let cross = (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
            assert!(cross.abs() < 1e-6, "{seed}");
        }
        assert_eq!(
            layout(&Site {
                style: Style::Ring,
                ..site
            })
            .buildings
            .iter()
            .filter(|b| b.form == FORM_SPHERE)
            .count(),
            0
        );
    }
    let small = layout(&Site {
        style: Style::Spheres,
        ..a_site(Tier::Hamlet, 3, 6, false)
    });
    assert!(small.buildings.iter().all(|b| b.form != FORM_SPHERE));
}

/// A Tairona town is rows of round houses (the kit's house) of daub, each on its own plot for
/// its terrace.
#[test]
fn tairona_towns_are_rows_of_round_houses() {
    use super::layout::{FORM_HOUSE, MATERIAL_MUD_BRICK};
    for tier in [Tier::Village, Tier::Town] {
        let l = layout(&Site {
            style: Style::Terraces,
            ..a_site(tier, 5, 120, false)
        });
        assert_eq!(l.buildings.len(), 120);
        assert!(
            l.buildings
                .iter()
                .all(|b| b.form == FORM_HOUSE && b.material == MATERIAL_MUD_BRICK)
        );
    }
}

/// A village within 2 km of a lake gets a landing at its shore and a dry path down to it; a
/// hamlet, or a village farther off, gets none.
#[test]
fn a_village_near_water_gets_a_landing_and_a_path_down_to_it() {
    use super::sites::{LANDING_APRON_M, LANDING_PATH_M, add_landing};
    let mut g = plain();
    flood(&mut g, 0.0, 0.0, 4_000.0, 59.0, 8.0);
    let lu = farmed(400.0);
    let i = inputs(&g, &lu, &[]);
    let basis = g.spec.frame().basis();
    let at = |tier: Tier, x: f64| Site {
        centre: basis.local_to_dir(x, 0.0),
        ..a_site(tier, 5, 30, false)
    };
    let to_region = |site: &Site, p: [f64; 2]| {
        let local = RegionFrame {
            center: site.centre,
        }
        .basis();
        basis.dir_to_local(local.local_to_dir(p[0], p[1])).unwrap()
    };
    let near = at(Tier::Village, 5_500.0);
    let mut l = fit_to_water(&i, &near, layout(&near)).unwrap();
    let paths_before = l.paths.len();
    add_landing(&i, &near, &mut l);
    let landing = l.landing.expect("a landing");
    assert!(landing.standing);
    let (x, z) = to_region(&near, landing.at);
    assert!((3_900.0..4_050.0).contains(&x.hypot(z)), "{x} {z}");
    assert!(landing.out[0] < -0.9, "{:?}", landing.out);
    // A path down and an apron along the shore, on dry ground.
    assert_eq!(l.paths.len(), paths_before + 2);
    let apron = &l.paths[l.paths.len() - 1];
    assert_eq!(apron.width_m, LANDING_APRON_M[0]);
    let path = &l.paths[l.paths.len() - 2];
    assert_eq!(path.width_m, LANDING_PATH_M);
    for p in path.points.iter().chain(&apron.points) {
        let (x, z) = to_region(&near, *p);
        assert!(
            crate::terrain::blended_surface_m(&g, x, z)
                <= crate::terrain::blended_height_m(&g, x, z) + 0.05,
            "{p:?} wet"
        );
    }
    for (tier, x) in [(Tier::Hamlet, 5_500.0), (Tier::Village, 9_000.0)] {
        let s = at(tier, x);
        let mut l = layout(&s);
        let before = l.clone();
        add_landing(&i, &s, &mut l);
        assert_eq!(l, before, "{tier:?} at {x}");
    }
}

#[test]
fn architecture_regional_examples() {
    use super::architecture::{Design, Design::*, regional_layout};

    let mut site = a_site(Tier::Town, 3, 80, false);
    for (lat, lon, year, expected) in [
        (35., 135.75, 1026, Pagoda),
        (37.57, 126.98, 1026, StonePagoda),
        (34.26, 108.94, 750, Pavilion),
        (10.8, 78.7, 1526, Vimana),
        (10.78, 79.13, 1026, Vimana),
        (13.4, 103.86, 1026, Khmer),
        (21.17, 94.86, 1200, Bagan),
        (-8.5, 115.2, 1526, Meru),
        (-7.61, 110.2, 850, Borobudur),
        (29.98, 31.14, -2260, Pyramid),
        (19.43, -99.13, 1450, Aztec),
        (17.22, -89.62, 750, Maya),
        (-13.52, -71.97, 1526, Terrace),
        (37.98, 23.72, -450, GreekTemple),
        (41.9, 12.49, 250, Basilica),
        (32.66, 51.68, 1526, Iwan),
        (39.9, 32.85, 750, Byzantine),
        (14.36, -4.3, 1526, Banco),
        (48.86, 2.35, 1026, Romanesque),
        (60.9, 7.8, 1200, Stave),
        (36.06, -107.96, 1026, Pueblo),
        (12.03, 39.04, 1250, RockChurch),
        (-20.27, 30.93, 1300, Enclosure),
        (38.65, -90.06, 1026, Mound),
        (42.9, -76.5, 1526, WoodlandHouse),
        (46.8, -100.8, 1526, EarthLodge),
    ] {
        site.centre = geo_to_render(latlon_to_geo(lat, lon));
        let age = YearsBp(f64::from(2026 - year));
        let styled = regional_layout(&site, age);
        let actual = Design::from_form(styled.buildings[0].form);
        assert_eq!(actual, Some(expected), "{lat},{lon}");
        assert_eq!(styled, regional_layout(&site, age));
        let base = layout(&site);
        assert_eq!(base.paths, styled.paths);
        assert_eq!(base.buildings.len(), styled.buildings.len());
        for (a, b) in base.buildings.iter().zip(&styled.buildings) {
            assert_eq!(a.footprint, b.footprint);
        }
        // Before its people's monuments the same lots hold houses alone.
        let early = regional_layout(&site, YearsBp(6000.));
        assert_eq!(base.buildings.len(), early.buildings.len());
        for (a, b) in base.buildings.iter().zip(&early.buildings) {
            assert_eq!(a.footprint, b.footprint);
            assert_eq!(Design::from_form(b.form), None, "{lat},{lon}");
        }
    }
}

#[test]
fn architecture_japan_respects_era_and_tier() {
    use super::architecture::{Design, Design::*, regional_layout};
    let mut site = a_site(Tier::MarketTown, 1, 220, false);
    site.centre = geo_to_render(latlon_to_geo(35., 135.75));
    let designs = |s: &Site, year: i32| {
        regional_layout(s, YearsBp(f64::from(2026 - year)))
            .buildings
            .into_iter()
            .filter_map(|b| Design::from_form(b.form))
            .collect::<Vec<_>>()
    };
    assert!(designs(&site, 599).is_empty());
    assert!(designs(&site, 750).starts_with(&[Pagoda, TempleHall, Minka]));
    assert!(designs(&site, 1026).starts_with(&[Shrine, Torii, Minka]));
    site.seed = 5;
    assert!(designs(&site, 1526).starts_with(&[Pagoda]));
    assert!(designs(&site, 1700).starts_with(&[CastleKeep, Gatehouse]));
    site.tier = Tier::Hamlet;
    site.buildings = 5;
    assert_eq!(designs(&site, 1400), vec![Minka; 5]);
    // From 1500 the houses are Japan's own kit houses, roofed by date ([`super::japan`]).
    assert!(designs(&site, 1700).is_empty());
    site.tier = Tier::Camp;
    assert!(designs(&site, 1700).is_empty());
    site.tier = Tier::MarketTown;
    site.style = Style::Modern;
    assert!(
        designs(&site, 2026)
            .iter()
            .all(|d| !matches!(d, Pagoda | Shrine | Torii | CastleKeep | Gatehouse | Minka))
    );
}

#[test]
fn modern_town_civic_places_worship_stations_and_water_towers() {
    use super::architecture::{Design, regional_layout};
    let check = |lat: f64, lon: f64, year: i32, tier: Tier, n: u32, seed: u32| {
        let mut site = a_site(tier, seed, n, false);
        site.style = Style::Modern;
        site.centre = geo_to_render(latlon_to_geo(lat, lon));
        regional_layout(&site, YearsBp(f64::from(2026 - year)))
            .buildings
            .into_iter()
            .filter_map(|b| Design::from_form(b.form))
            .collect::<Vec<_>>()
    };
    let ny = (0..12)
        .flat_map(|s| check(40.73, -73.96, 1929, Tier::Town, 150, s * 31 + 7))
        .collect::<Vec<_>>();
    assert!(ny.contains(&Design::Chapel));
    assert!(ny.contains(&Design::FireStation));
    assert!(ny.contains(&Design::PoliceStation));
    assert!(ny.contains(&Design::WaterTower));

    let ist = check(41.01, 28.97, 1950, Tier::Town, 120, 1);
    assert!(ist.contains(&Design::Mosque) || ist.contains(&Design::Chapel));
    assert!(ist.contains(&Design::FireStation));

    let kyoto = check(35.01, 135.76, 1991, Tier::MarketTown, 80, 1);
    assert!(kyoto.contains(&Design::TempleHall) || kyoto.contains(&Design::Chapel));
    assert!(kyoto.contains(&Design::FireStation));
    assert!(!kyoto.contains(&Design::WaterTower));

    let delhi = (0..10)
        .flat_map(|s| check(28.61, 77.21, 1991, Tier::Town, 120, s * 17 + 3))
        .collect::<Vec<_>>();
    assert!(delhi.contains(&Design::Shikhara));

    // Before 1700: town houses, but no modern town civic restyling.
    let early = check(40.73, -73.96, 1650, Tier::Town, 150, 1);
    assert!(early.iter().all(|&d| europe::town_house(d.form())));
}

#[test]
fn farm_districts_follow_style_and_reserve_the_lane() {
    use architecture::Design;
    for (style, age, store, lane) in [
        (Style::Grid, AGE, Design::Granary, 1.5),
        (Style::Ring, AGE, Design::Granary, 1.4),
        (Style::Medieval, YearsBp(700.), Design::Barn, 3.),
        (Style::Modern, YearsBp(0.), Design::Silo, 5.),
    ] {
        let mut grid = plain();
        grid.spec.snapshot = age;
        let site = Site {
            style,
            ..a_site(Tier::Village, 54, 18, false)
        };
        let mut l = layout(&site);
        let n = l.buildings.len();
        farms::fit_farm(&inputs(&grid, &farmed(36.), &[]), &site, &mut l);
        assert!(l.fields[0].strip_m > 0.);
        assert!(l.fields[1..].iter().all(|f| f.strip_m == 0.));
        assert_eq!(l.fields[0].lane_m, lane);
        assert!(l.buildings[n..].iter().any(|b| b.form == store.form()));
        assert_eq!(
            l.buildings[n..]
                .iter()
                .any(|b| b.form == Design::Silo.form()),
            age.0 == 0.
        );
        for (i, b) in l.buildings.iter().enumerate().skip(n) {
            assert!(
                !l.buildings[..i]
                    .iter()
                    .any(|a| overlap(&a.footprint, &b.footprint, 0.))
            );
            assert!(!overlap(&l.fields[0].area, &b.footprint, 0.));
        }
        let f = SettlementField::new(&grid.spec.frame().basis(), &[(site, l)]);
        let p = f.farms()[0].area;
        let [x, z] = p.centre;
        assert!(f.cultivated(x, z) && f.reserved(x, z));
        let (s, c) = p.yaw.sin_cos();
        let (x, z) = (x + 12. * s, z + 12. * c);
        assert!(f.cultivated(x, z) && !f.reserved(x, z) && !f.cleared(x, z));
    }
}

/// The far end of a fitted track, in its own frame.
fn track_end(f: &FieldPatch) -> [f64; 2] {
    let (s, c) = f.area.yaw.sin_cos();
    let [x, z] = f.area.centre;
    [x + c * f.area.half[0], z - s * f.area.half[0]]
}

/// Two to four tracks (hamlets two) run from the village's outer walls into
/// its fields, spread round it and away from the farm's own lane, each a
/// lane-only patch with no strips.
#[test]
fn farms_send_tracks_out_into_the_fields() {
    let grid = plain();
    let mut counts = std::collections::BTreeSet::new();
    let villages = (54..84).map(|seed| (Tier::Village, seed, 18));
    for (tier, seed, n) in [(Tier::Hamlet, 11u32, 8u32), (Tier::MarketTown, 58, 60)]
        .into_iter()
        .chain(villages)
    {
        let site = a_site(tier, seed, n, false);
        let mut l = layout(&site);
        farms::fit_farm(&inputs(&grid, &farmed(36.), &[]), &site, &mut l);
        let farm = l.fields[0];
        assert!(farm.strip_m > 0., "{tier:?} {seed}");
        let tracks = &l.fields[1..];
        if tier == Tier::Hamlet {
            assert_eq!(tracks.len(), 2);
        } else {
            assert!((2..=4).contains(&tracks.len()), "{}", tracks.len());
            counts.insert(tracks.len());
        }
        let spread = std::f64::consts::TAU / tracks.len() as f64;
        let scale = if tier == Tier::Hamlet { 0.7 } else { 1. };
        let [lo, hi] = farms::TRACK_LENGTH_M;
        for t in tracks {
            assert_eq!(t.strip_m, 0.);
            assert_eq!(t.lane_m, farms::TRACK_WIDTH_M);
            assert_eq!(t.area.half[1], t.lane_m);
            // On open plain ground each runs its full seeded length.
            let length = 2. * t.area.half[0] + farms::YARD_M;
            assert!(
                length > scale * lo - 1. && length < scale * hi + 1.,
                "{length}"
            );
            // Away from the farm's lane: at least a fifth of the spread.
            let off = (t.area.yaw - farm.area.yaw)
                .sin()
                .atan2((t.area.yaw - farm.area.yaw).cos());
            assert!(off.abs() > 0.2 * spread, "{off}");
            // Clear of the farm's own field, verges and all.
            assert!(!overlap(&t.area, &farm.area, -2.), "{seed} {t:?}");
            // It starts at the outermost wall (a house's or the farmyard's).
            let (s, c) = t.area.yaw.sin_cos();
            let along = |[x, z]: [f64; 2]| x * c - z * s;
            let wall = l
                .buildings
                .iter()
                .flat_map(|b| b.footprint.corners())
                .map(along)
                .fold(f64::MIN, f64::max);
            let start = along(t.area.centre) - t.area.half[0] - farms::YARD_M;
            assert!((start - wall).abs() < 1e-6, "{start} {wall}");
        }
        // The plants' field keeps them off a track.
        let f = SettlementField::new(&grid.spec.frame().basis(), &[(site, l.clone())]);
        for t in &f.farms()[1..] {
            let [x, z] = t.area.centre;
            assert!(f.cultivated(x, z));
        }
    }
    assert!(counts.len() > 1, "{counts:?}");
}

/// Each farming site's room reaches halfway to its nearest neighbour at most, so no two sites'
/// rooms (and so their tracks) overlap; from 1900 on no site has room for tracks.
#[test]
fn sites_keep_their_tracks_to_their_own_halves() {
    let tile = SiteTile {
        min_m: [-4_000.0, -4_000.0],
        size_m: 8_000.0,
    };
    let mut grid = plain();
    let sites = sites_in(&inputs(&grid, &farmed(120.), &[]), tile);
    let farming: Vec<&Site> = sites
        .iter()
        .filter(|s| s.farming && s.tier != Tier::Camp)
        .collect();
    assert!(farming.len() > 5, "{}", farming.len());
    for a in &farming {
        let room = a.room_m.expect("a farming site has room");
        assert!(room > 0.0 && room <= params::ROOM_REACH_M / 2.0, "{room}");
        for b in &sites[..] {
            if std::ptr::eq(*a, b) {
                continue;
            }
            let d = sites::angle_m(a.centre.0, b.centre.0);
            assert!(room <= 0.5 * d + 1e-6, "{room} {d}");
        }
    }
    // Some site has a neighbour nearer than the reach.
    assert!(
        farming
            .iter()
            .any(|s| s.room_m.unwrap() < params::ROOM_REACH_M / 2.0)
    );
    grid.spec.snapshot = YearsBp(50.0);
    let modern = sites_in(&inputs(&grid, &farmed(120.), &[]), tile);
    assert!(!modern.is_empty());
    assert!(modern.iter().all(|s| s.room_m.is_none()));
}

/// A track ends at its site's room, and a site with no room lays none.
#[test]
fn farm_tracks_keep_within_the_room() {
    let grid = plain();
    for (room, any) in [(Some(450.0), true), (None, false)] {
        for seed in 54..62 {
            let site = Site {
                room_m: room,
                ..a_site(Tier::Village, seed, 18, false)
            };
            let mut l = layout(&site);
            farms::fit_farm(&inputs(&grid, &farmed(36.), &[]), &site, &mut l);
            let tracks = &l.fields[1..];
            assert_eq!(!tracks.is_empty(), any, "{seed}");
            for t in tracks {
                let [x, z] = track_end(t);
                assert!(x.hypot(z) <= 450.0 + 1e-6, "{seed} {}", x.hypot(z));
            }
        }
    }
}

/// A track ends where the land meets the sea.
#[test]
fn farm_tracks_stop_at_the_sea() {
    let basis = RegionFrame { center: centre() }.basis();
    // The coast is 1.2 km east of the village.
    let grid = grid_at(centre(), BiomeClass::HotDesert, 0, |d| {
        let (x, _) = basis.dir_to_local(d).unwrap();
        61.5 - x as f32 * 0.05
    });
    let mut stopped = 0;
    for seed in 54..62 {
        let site = a_site(Tier::Village, seed, 18, false);
        let mut l = layout(&site);
        farms::fit_farm(&inputs(&grid, &farmed(36.), &[]), &site, &mut l);
        let f = SettlementField::new(&grid.spec.frame().basis(), &[(site, l)]);
        for t in f.farms().iter().skip(1) {
            let [x, _] = track_end(t);
            assert!(x < 1_200. + farms::YARD_M, "{x}");
            stopped += usize::from(x > 900.);
        }
    }
    assert!(stopped > 0);
}

#[test]
fn farm_districts_skip_ice_water_steep_ground_and_foragers() {
    for (grid, farming) in [
        (grid_at(centre(), BiomeClass::Steppe, 0, |_| -3.), true),
        (
            grid_at(centre(), BiomeClass::Steppe, 0, |d| {
                let (x, _) = RegionFrame { center: centre() }
                    .basis()
                    .dir_to_local(d)
                    .unwrap();
                500. + x as f32 * 0.5
            }),
            true,
        ),
        (
            {
                let mut g = plain();
                for p in g.inner.surface_mut() {
                    p[2] = 255;
                }
                g
            },
            true,
        ),
        (plain(), false),
    ] {
        let site = Site {
            farming,
            ..a_site(Tier::Village, 54, 18, false)
        };
        let mut l = layout(&site);
        let n = l.buildings.len();
        farms::fit_farm(&inputs(&grid, &farmed(36.), &[]), &site, &mut l);
        assert_eq!(l.buildings.len(), n);
        assert!(l.fields.is_empty());
    }
}

#[test]
fn farm_districts_add_hamlets_only_where_there_are_crops() {
    let grid = plain();
    let with_crops = farmed(36.);
    let without_crops = |g| LandUseSample {
        cropland: Some(0.),
        ..with_crops(g)
    };
    let count = |lu: &dyn Fn(GeoDir) -> LandUseSample| {
        sites_in(&inputs(&grid, lu, &[]), middle())
            .into_iter()
            .filter(|site| site.tier == Tier::Hamlet)
            .count()
    };
    assert_eq!(count(&without_crops), 0);
    assert!(count(&with_crops) > 0);
}

/// Cusco stands in 1526 as a documented Inca town of its planned core (Tony, 2026-12-09:
/// the generated town was small for the Inca capital), built in the Andean stone kit.
#[test]
fn cusco_is_a_documented_inca_town_in_1526() {
    let cusco = shipped_sites()
        .iter()
        .find(|s| s.name == "Cusco")
        .expect("Cusco");
    assert!(cusco.occupied(YearsBp::of_year(1526)));
    assert!(!cusco.occupied(YearsBp::of_year(1400)) && !cusco.occupied(YearsBp::of_year(1776)));
    assert_eq!(cusco.tier(), Tier::Town);
    assert_eq!(cusco.culture, "Inca");
}

/// Haudenosaunee villages stand in Iroquoia at the 1526 and 1776 stops (2026-12-09: no Iroquois
/// village was found near Onondaga): Temperance House and Garoga in the early 16th century, the
/// Onondaga, Oneida and Seneca towns the Revolution burned. They build longhouses.
#[test]
fn haudenosaunee_villages_stand_at_the_1526_and_1776_stops() {
    let standing = |year: i32| -> Vec<&str> {
        shipped_sites()
            .iter()
            .filter(|s| s.culture == "Haudenosaunee" && s.occupied(YearsBp::of_year(year)))
            .map(|s| s.name.as_str())
            .collect()
    };
    assert_eq!(standing(1526), ["Temperance House", "Garoga"]);
    assert_eq!(standing(1776), ["Onondaga", "Kanonwalohale", "Kanadaseaga"]);
    assert!(standing(1929).is_empty());
    for s in shipped_sites()
        .iter()
        .filter(|s| s.culture == "Haudenosaunee")
    {
        assert_eq!(s.tier(), Tier::Village, "{}", s.name);
        for &(start, _) in &s.phases {
            let native = super::contact::native_area(s.centre, start).and_then(|a| a.style);
            assert_eq!(native, Some(Style::Stockade), "{}", s.name);
        }
    }
}

/// A stockade (2026-12-09: Onondaga and Garoga drew 40 to 50 longhouses in a grid, with no
/// palisade): a dozen or so longhouses of 20 to 46 m, not all turned the same way, inside a
/// palisade that closes round them but for its gates, every stretch clear of the houses.
#[test]
fn a_stockade_rings_a_few_long_houses_with_a_palisade() {
    use super::layout::{Building, FORM_PALISADE, FORM_SHELTER};
    for seed in 0..64 {
        let site = Site {
            style: Style::Stockade,
            ..a_site(Tier::Village, seed, 11, false)
        };
        let l = layout(&site);
        let (posts, houses): (Vec<&Building>, Vec<&Building>) =
            l.buildings.iter().partition(|b| b.form == FORM_PALISADE);
        assert!(
            (8..=11).contains(&houses.len()),
            "{seed}: {} houses",
            houses.len()
        );
        for h in &houses {
            assert_eq!(h.form, FORM_SHELTER);
            let long = 2.0 * h.footprint.half[0];
            assert!((20.0..=46.0).contains(&long), "{seed}: {long} m");
        }
        let yaws: Vec<f64> = houses.iter().map(|h| h.footprint.yaw).collect();
        let spread = yaws.iter().copied().fold(f64::MIN, f64::max)
            - yaws.iter().copied().fold(f64::MAX, f64::min);
        assert!(spread > 0.12, "{seed}: all turned alike: {spread}");
        for (i, a) in houses.iter().enumerate() {
            for b in &houses[i + 1..] {
                assert!(
                    !overlap(&a.footprint, &b.footprint, 0.0),
                    "{seed}: houses overlap"
                );
            }
        }
        // The palisade: about one stretch per 6 m, two gates, none over a house.
        assert!(posts.len() >= 20, "{seed}: {} stretches", posts.len());
        for p in &posts {
            assert!((p.height_m - 4.5).abs() < 1e-3);
            for h in &houses {
                assert!(
                    !overlap(&p.footprint, &h.footprint, 0.0),
                    "{seed}: a stretch over a house"
                );
            }
        }
        // It closes: walking round, consecutive stretches' ends meet except at the gates.
        let ends: Vec<[f64; 2]> = posts
            .iter()
            .map(|p| {
                let c = p.footprint.corners();
                [(c[1][0] + c[2][0]) / 2.0, (c[1][1] + c[2][1]) / 2.0]
            })
            .collect();
        let starts: Vec<[f64; 2]> = posts
            .iter()
            .map(|p| {
                let c = p.footprint.corners();
                [(c[0][0] + c[3][0]) / 2.0, (c[0][1] + c[3][1]) / 2.0]
            })
            .collect();
        let gaps = (0..posts.len())
            .filter(|&k| {
                let (e, s) = (ends[k], starts[(k + 1) % posts.len()]);
                (e[0] - s[0]).hypot(e[1] - s[1]) > 1.0
            })
            .count();
        assert_eq!(gaps, 2, "{seed}: gates");
    }
}

/// No plant or boulder grows where the terrain paints a roofscape (a city's footprint or
/// HYDE's built-up ground), even where the land use clears nothing; thin built shares leave
/// them be.
#[test]
fn plants_keep_off_built_ground() {
    use crate::region::grid::{LANDUSE_BUILT, encode_landuse_share};
    let count = |g: &RegionGrid| -> Vec<usize> {
        let field = PlantField::new(g, LodSettings::region());
        SizeClass::ALL
            .iter()
            .map(|&c| {
                let s = class_tile_m(c);
                let n = (256.0 / s) as i32;
                (0..n)
                    .flat_map(|k| (0..n).map(move |j| (k, j)))
                    .map(|(k, j)| {
                        let t = SiteTile {
                            min_m: [s * f64::from(k), s * f64::from(j)],
                            size_m: s,
                        };
                        place_tile(&field, c, t).len()
                    })
                    .sum()
            })
            .collect()
    };
    let built = |share: f32| {
        let mut g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
        for texel in g.inner.landuse_mut().iter_mut() {
            texel[LANDUSE_BUILT] = encode_landuse_share(Some(share));
        }
        g
    };
    let open = count(&grid_at(
        centre(),
        BiomeClass::TemperateBroadleaf,
        0,
        rolling,
    ));
    assert!(open[..3].iter().all(|&n| n > 0), "{open:?}");
    assert_eq!(count(&built(0.15)), open);
    assert_eq!(count(&built(1.0)), vec![0; SizeClass::ALL.len()]);
}

/// A garden suburb on fully built ground keeps a few yard and street trees (about
/// [`YARD_TREE_SHARE`] of its land's), each clear of the houses, but no shrub or wild grass;
/// a district of terraces on the same ground keeps none, as the roofscape does.
#[test]
fn garden_suburbs_keep_a_few_yard_trees_and_no_wild_cover() {
    use super::city::fabric::{DISTRICT_CELLS, District, Surface};
    use super::field::YARD_TREE_CLEAR_M;
    use crate::region::grid::{LANDUSE_BUILT, encode_landuse_share};
    use crate::vegetation::place::YARD_TREE_SHARE;
    let mut g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let open = PlantField::new(&g, LodSettings::region());
    let side = 500.0;
    let tiles = |class: SizeClass| {
        let s = class_tile_m(class);
        let n = (side / s) as i32;
        (0..n)
            .flat_map(move |k| (0..n).map(move |j| (k, j)))
            .map(move |(k, j)| SiteTile {
                min_m: [
                    -side / 2.0 + s * f64::from(k),
                    -side / 2.0 + s * f64::from(j),
                ],
                size_m: s,
            })
    };
    let wild: usize = tiles(SizeClass::Tree)
        .map(|t| place_tile(&open, SizeClass::Tree, t).len())
        .sum();
    for texel in g.inner.landuse_mut().iter_mut() {
        texel[LANDUSE_BUILT] = encode_landuse_share(Some(1.0));
    }
    let district = |lanes: Surface| District {
        mask: (1 << (DISTRICT_CELLS * DISTRICT_CELLS)) - 1,
        core: 60,
        cell_m: 100.0,
        turn: 0.0,
        per_ha: 30.0,
        main: lanes,
        lanes,
        temple: None,
        bazaars: 0,
        port: false,
        carthage: false,
        atlas: None,
        play: None,
        hospital: None,
        school: None,
        worship: None,
        station: None,
        water_tower: false,
        homesteads: false,
        compact: false,
        town: None,
    };
    let basis = g.spec.frame().basis();
    let count = |lanes: Surface| {
        let mut site = a_site(Tier::Town, 7, 0, false);
        site.style = Style::Metro;
        site.origin = SiteOrigin::Fabric(district(lanes));
        site.centre = g.spec.frame().local_to_dir(0.0, 0.0);
        // A street of houses through the middle.
        let layout = Layout {
            buildings: (0..20)
                .map(|i| super::layout::Building {
                    footprint: super::layout::OrientedRect {
                        centre: [-240.0 + 25.0 * f64::from(i), 0.0],
                        half: [6.0, 5.0],
                        yaw: 0.0,
                    },
                    form: FORM_HOUSE,
                    material: super::layout::MATERIAL_BAKED_BRICK,
                    height_m: 6.0,
                })
                .collect(),
            ..Layout::default()
        };
        let field = SettlementField::new(&basis, &[(site, layout)]);
        assert_eq!(field.garden(10.0, 120.0), lanes == Surface::Garden);
        assert!(!field.garden(5_000.0, 5_000.0));
        let with = PlantField {
            settlements: Some(&field),
            ..PlantField::new(&g, LodSettings::region())
        };
        let trees: Vec<Plant> = tiles(SizeClass::Tree)
            .flat_map(|t| place_tile(&with, SizeClass::Tree, t))
            .collect();
        for p in &trees {
            assert!(
                !field.near_building(p.local_m.x, p.local_m.z, YARD_TREE_CLEAR_M),
                "{p:?}"
            );
        }
        let under: usize = [SizeClass::Shrub, SizeClass::Ground]
            .into_iter()
            .flat_map(|c| tiles(c).map(move |t| (c, t)))
            .map(|(c, t)| place_tile(&with, c, t).len())
            .sum();
        (trees.len(), under)
    };
    assert!(wild > 50, "{wild}");
    let (yard, under) = count(Surface::Garden);
    assert_eq!(under, 0);
    let share = yard as f64 / wild as f64;
    assert!(
        (0.5 * YARD_TREE_SHARE..1.5 * YARD_TREE_SHARE).contains(&share),
        "{yard} of {wild} trees"
    );
    assert_eq!(count(Surface::Macadam), (0, 0));
}

/// A mapped cemetery on fully built ground keeps most of its land's trees (about
/// [`CEMETERY_TREE_SHARE`](crate::vegetation::place::CEMETERY_TREE_SHARE)): Green-Wood's renders showed a
/// wooded cemetery as open lawn under the roofscape's thinning.
#[test]
fn a_mapped_cemetery_keeps_most_of_its_trees() {
    use super::city::{CivicGround, Surface};
    use super::field::Planting;
    use crate::region::grid::{LANDUSE_BUILT, LANDUSE_CLEARING, encode_landuse_share};
    use crate::vegetation::place::CEMETERY_TREE_SHARE;
    let mut g = grid_at(centre(), BiomeClass::TemperateBroadleaf, 0, rolling);
    let side = 400.0;
    let s = class_tile_m(SizeClass::Tree);
    let n = (side / s) as i32;
    let tiles: Vec<SiteTile> = (0..n)
        .flat_map(|k| (0..n).map(move |j| (k, j)))
        .map(|(k, j)| SiteTile {
            min_m: [
                -side / 2.0 + s * f64::from(k),
                -side / 2.0 + s * f64::from(j),
            ],
            size_m: s,
        })
        .collect();
    let trees = |field: &PlantField| -> usize {
        tiles
            .iter()
            .map(|t| place_tile(field, SizeClass::Tree, *t).len())
            .sum()
    };
    let wild = trees(&PlantField::new(&g, LodSettings::region()));
    // Built over, and all of it cleared once (HYDE's Brooklyn).
    for texel in g.inner.landuse_mut().iter_mut() {
        texel[LANDUSE_BUILT] = encode_landuse_share(Some(1.0));
        texel[LANDUSE_CLEARING] = encode_landuse_share(Some(1.0));
    }
    let cemetery = CivicGround {
        rect: super::layout::OrientedRect {
            centre: [0.0, 0.0],
            half: [side / 2.0, side / 2.0],
            yaw: 0.0,
        },
        surface: Surface::Graves,
        verge_m: 0.0,
        marks: None,
    };
    let field = SettlementField::default().with_grounds([&cemetery]);
    assert_eq!(field.planting(0.0, 0.0), Some(Planting::Cemetery));
    assert!(!field.garden(0.0, 0.0));
    let kept = trees(&PlantField {
        settlements: Some(&field),
        ..PlantField::new(&g, LodSettings::region())
    });
    let roofscape = trees(&PlantField::new(&g, LodSettings::region()));
    assert!(wild > 50, "{wild}");
    assert_eq!(roofscape, 0);
    let share = kept as f64 / wild as f64;
    assert!(
        (0.7 * CEMETERY_TREE_SHARE..1.3 * CEMETERY_TREE_SHARE).contains(&share),
        "{kept} of {wild} trees"
    );
}

#[test]
fn early_london_has_one_occupied_centre_and_the_roman_wall_outlasts_the_city() {
    let city = (51.5133, -0.089);
    let strand = (51.5118, -0.1217);
    let queenhithe = (51.5116, -0.0957);
    for (year, expected) in [
        (26, None),
        (250, Some(("Londinium", city))),
        (390, Some(("Londinium", city))),
        (520, None),
        (640, Some(("Lundenwic", strand))),
        (750, Some(("Lundenwic", strand))),
        (850, Some(("Lundenwic", strand))),
        (885, Some(("Lundenwic", strand))),
        (886, Some(("Lundenburh", queenhithe))),
        (940, Some(("Lundenburh", queenhithe))),
        (1026, Some(("Lundenburh", queenhithe))),
        (1066, Some(("London", city))),
        (1526, Some(("London", city))),
    ] {
        let age = YearsBp::of_year(year);
        let grid = grid_at_age(
            dir(city.0, city.1),
            BiomeClass::TemperateBroadleaf,
            0,
            |_| 20.0,
            age,
        );
        let footprints = footprint::region_footprints(&grid);
        let local: Vec<_> = footprints
            .iter()
            .filter(|fp| {
                matches!(
                    fp.name.as_str(),
                    "London" | "Londinium" | "Lundenwic" | "Lundenburh"
                )
            })
            .collect();
        assert_eq!(local.len(), usize::from(expected.is_some()), "{year}");
        if let Some((name, at)) = expected {
            let fp = local[0];
            assert_eq!(fp.name, name, "{year}");
            assert!(fp.frame.center.distance(dir(at.0, at.1).0) < 1e-8, "{year}");
            assert!(!fabric::districts(fp).is_empty(), "{year}");
            if year == 750 {
                assert!((59.0..=61.0).contains(&fp.area_ha()));
                assert_eq!(fp.style, Style::Longhouses);
            }
            if year == 250 {
                assert_eq!(fp.style, Style::Castrum);
            }
        }
        let roman_wall = walls::traced_standing(YearCe::year(year), [city.0, city.1], 3000.0)
            .any(|section| section.built == CalendarYear(200));
        assert_eq!(roman_wall, (200..1275).contains(&year), "{year}");
    }
}

#[test]
fn small_recorded_cities_use_the_lower_threshold_before_1000_ce() {
    let sample = |people| {
        recorded::cities_from_json(&format!(
        r#"{{"cities":[{{"name":"Town","lat":51.51,"lon":-0.09,"pop":[[999,{people}],[1000,{people}]]}}]}}"#
    )).unwrap()
    };
    for (year, people, drawn) in [
        (999, 4999, false),
        (999, 5000, true),
        (1000, 19999, false),
        (1000, 20000, true),
    ] {
        let grid = grid_at_age(
            dir(51.51, -0.09),
            BiomeClass::TemperateBroadleaf,
            0,
            |_| 20.0,
            YearsBp::of_year(year),
        );
        assert_eq!(
            !footprint::footprints(&grid, &sample(people)).is_empty(),
            drawn,
            "{people} in {year}"
        );
    }
}

/// Check every town with a direct observation in the newly admitted population band.
/// The four excavated Indus cities already have their own layouts at these dates.
#[test]
fn smaller_ancient_towns_have_explicit_settlements_worldwide() {
    let table = recorded::shipped_cities();
    let mut checked = 0;
    for town in table {
        let Some(&(year, _)) = town
            .pop
            .iter()
            .find(|&&(y, p)| y < 1000.0 && (5000.0..20000.0).contains(&p))
        else {
            continue;
        };
        let grid = grid_at_age(
            geo_to_render(town.centre),
            BiomeClass::TemperateBroadleaf,
            0,
            |_| 20.0,
            YearsBp::of_year(year as i32),
        );
        let footprints = footprint::region_footprints(&grid);
        let footprint = footprints
            .iter()
            .find(|fp| fp.name == town.name_in(YearCe(year)));
        let documented_name = match town.name.as_str() {
            "Mohenjodaro" => Some("Mohenjo-daro"),
            "Harappa" | "Dholavira" | "Rakhigarhi" => Some(town.name.as_str()),
            _ => None,
        };
        if let Some(name) = documented_name {
            let documented = documented::shipped_sites();
            let tile = SiteTile {
                min_m: [-4000.0, -4000.0],
                size_m: 8000.0,
            };
            let sites = sites_in(&inputs(&grid, &farmed(100.0), documented), tile);
            assert!(
                sites.iter().any(
                    |s| matches!(s.origin, SiteOrigin::Documented(i) if documented[i].name == name)
                ),
                "{name} in {year}"
            );
            assert!(footprint.is_none(), "duplicate {name} in {year}");
        } else {
            let fp = footprint.unwrap_or_else(|| panic!("missing {} in {year}", town.name));
            assert!(!fabric::districts(fp).is_empty(), "{} in {year}", town.name);
        }
        checked += 1;
    }
    assert!(checked >= 114, "only {checked} smaller ancient towns");
}

#[test]
fn ancient_town_estimates_respect_their_dates_and_the_ordinary_cutoff() {
    for (name, year, draws) in [
        ("Pompeii", 78, true),
        ("Pompeii", 79, false),
        ("Pacbitun", 800, true),
        ("Pacbitun", 900, false),
        ("Isca", 100, false), // Its estimated lead-in is still below 5,000.
        ("Isca", 200, true),
        ("Monte Alban", -499, false),
        ("Monte Alban", -299, true),
        ("Djenné-Djeno", 800, true),
        ("Djenné", 800, false),
    ] {
        let town = recorded::shipped_cities()
            .iter()
            .find(|c| c.name == name)
            .unwrap();
        let grid = grid_at_age(
            geo_to_render(town.centre),
            BiomeClass::TemperateBroadleaf,
            0,
            |_| 20.0,
            YearsBp::of_year(year),
        );
        let drawn = footprint::region_footprints(&grid)
            .iter()
            .any(|fp| fp.name == name);
        assert_eq!(drawn, draws, "{name} in {year}");
    }
}

/// A recorded city is drawn as its districts' houses (city fabric step 4): London in 1776 on
/// open ground, its districts' houses about its people's need, no lattice site among them.
#[test]
fn a_recorded_city_is_drawn_as_its_districts() {
    let age = YearsBp(f64::from(crate::deep_time::PRESENT_YEAR_CE) - 1776.0);
    let london = dir(51.507, -0.128);
    let g = grid_at_age(london, BiomeClass::TemperateBroadleaf, 0, |_| 20.0, age);
    let fps = footprint::region_footprints(&g);
    let fp = fps
        .iter()
        .find(|f| f.name == "London")
        .expect("London's footprint");
    let land = farmed(400.0);
    let inp = inputs(&g, &land, &[]);
    let tile = SiteTile {
        min_m: [-6_000.0, -6_000.0],
        size_m: 12_000.0,
    };
    let sites = sites_in(&inp, tile);
    let districts: Vec<&Site> = sites
        .iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Fabric(_)))
        .collect();
    assert!(districts.len() > 60, "{}", districts.len());
    let laid: Vec<Layout> = districts.iter().map(|s| layout(s)).collect();
    let houses: usize = laid.iter().map(|l| l.buildings.len()).sum();
    let need = fp.people / fabric::PEOPLE_PER_HOUSE;
    // Its terraces stand unbroken, with mews behind them, so there are more buildings than its
    // people need for houses.
    assert!(
        (0.6 * need..1.7 * need).contains(&(houses as f64)),
        "{houses} houses for {need}"
    );
    // The middle band: a box per street block, a few dozen a district, far fewer than houses.
    let masses: usize = laid.iter().map(|l| l.masses.len()).sum();
    assert!(
        masses > 10 * districts.len() && masses * 10 < houses,
        "{masses} boxes, {houses} houses"
    );
    for s in sites
        .iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Lattice(_)))
    {
        assert!(
            !footprint::covers(&fps, s.centre, 0.0),
            "a lattice site in London at {:?}",
            local_of(&g, s.centre)
        );
    }
}

/// Karachi's Jinnah airport (bug shots, 2026-12-14): hamlets with their fields stood between
/// its runways and in the cantonment ground beside them in 1991 and today. No lattice site
/// comes onto the airport's grounds; the city's farmed fringe keeps its hamlets.
#[test]
fn no_hamlet_stands_on_karachis_airport_grounds() {
    for year in [1991, 2026] {
        let g = grid_at_age(
            dir(24.9065, 67.1608),
            BiomeClass::HotDesert,
            0,
            |_| 20.0,
            YearsBp::of_year(year),
        );
        let land = farmed(400.0);
        let inp = inputs(&g, &land, &[]);
        let grounds = crate::works::airport_grounds(&g.spec);
        assert_eq!(grounds.len(), 1, "{year}");
        let lattice: Vec<(f64, f64)> = sites_in(&inp, middle())
            .iter()
            .filter(|s| matches!(s.origin, SiteOrigin::Lattice(_)))
            .map(|s| local_of(&g, s.centre))
            .collect();
        assert!(!lattice.is_empty(), "{year}: no hamlets anywhere");
        for &(x, z) in &lattice {
            assert!(
                !grounds[0].contains(bevy_math::DVec2::new(x, z), 0.0),
                "{year}: a hamlet on the airport's grounds at {x:.0}, {z:.0}"
            );
        }
    }
}

/// Karachi's districts build with the dense family at both modern stops, London's do not; nor do
/// Bangkok's and Nairobi's build American suburbs, thin as they are ([`fabric::suburbs`]).
#[test]
fn karachis_districts_build_dense_and_londons_do_not() {
    for (lat, lon, year, dense) in [
        (24.86, 67.02, 1991, true),
        (24.86, 67.02, 2026, true),
        (13.75, 100.50, 1974, true),
        (13.75, 100.50, 1991, true),
        (-1.286, 36.82, 1974, true),
        (-1.286, 36.82, 1991, true),
        (-1.286, 36.82, 2026, true),
        (51.51, -0.12, 2026, false),
    ] {
        let g = grid_at_age(
            dir(lat, lon),
            BiomeClass::HotDesert,
            0,
            |_| 20.0,
            YearsBp::of_year(year),
        );
        let land = farmed(400.0);
        let kits = Kits::single().with_families(
            super::coverage::KIT_FAMILIES
                .iter()
                .enumerate()
                .map(|(k, (id, _))| (id.to_string(), KitId(k as u16 + 1)))
                .collect(),
        );
        let inp = SiteInputs {
            kits: &kits,
            ..inputs(&g, &land, &[])
        };
        let fabric: Vec<Site> = sites_in(&inp, middle())
            .into_iter()
            .filter(|s| matches!(s.origin, SiteOrigin::Fabric(_)))
            .collect();
        assert!(!fabric.is_empty(), "{lat},{lon} {year}");
        let kit = inp.kits.for_family(fabric::DENSE_FAMILY);
        let built = fabric.iter().filter(|s| s.kit == kit).count();
        let want = if dense { fabric.len() } else { 0 };
        assert_eq!(built, want, "{lat},{lon} {year}");
    }
}

/// The later centuries' styles (2026-12-09): China's walled cities after the Song, the Sahel's
/// mud-brick towns, the Mughals' and Al-Andalus's medinas, and Spain medieval after 1492.
#[test]
fn the_later_centuries_build_in_their_styles() {
    let at = |lat: f64, lon: f64, year: f64| {
        style_at(
            latlon_to_geo(lat, lon),
            YearsBp(2026.0 - year),
            Tier::Village,
        )
    };
    // Beijing in 1526 and 1776 (the plain grid before the fill-in).
    assert_eq!(at(39.91, 116.39, 1526.0), Style::Wards);
    assert_eq!(at(39.91, 116.39, 1776.0), Style::Wards);
    // Córdoba in 1026 and 1526; Delhi in 1776; Kano in 1526; Tenochtitlan in 1400.
    assert_eq!(at(37.88, -4.78, 1026.0), Style::Medina);
    assert_eq!(at(37.88, -4.78, 1526.0), Style::Medieval);
    assert_eq!(at(28.61, 77.21, 1776.0), Style::Medina);
    assert_eq!(at(12.0, 8.52, 1526.0), Style::Tell);
    assert_eq!(at(19.43, -99.13, 1400.0), Style::Plaza);
    // Present-day Córdoba builds like the rest of Europe.
    assert_eq!(
        style_at(latlon_to_geo(37.88, -4.78), YearsBp(0.0), Tier::MarketTown),
        Style::Metro
    );
}

/// The eastern North American cities of the 1857 stop are brick row-house towns, not the
/// Spanish cuadra (renders 2026-12-14: Boston and Cambridge drawn as 100 m adobe blocks).
/// Their villages keep the colonial grid, and the West keeps it until 1880.
#[test]
fn eastern_north_american_towns_are_modern_by_1857() {
    let at = |lat: f64, lon: f64, year: f64, tier| {
        style_at(latlon_to_geo(lat, lon), YearsBp(2026.0 - year), tier)
    };
    for (lat, lon) in [
        (42.36, -71.06),
        (39.95, -75.16),
        (39.10, -84.51),
        (38.63, -90.20),
    ] {
        assert_eq!(
            at(lat, lon, 1857.0, Tier::Town),
            Style::Modern,
            "{lat},{lon}"
        );
        assert_eq!(
            at(lat, lon, 1857.0, Tier::Village),
            Style::Colonial,
            "{lat},{lon}"
        );
        assert_ne!(
            at(lat, lon, 1776.0, Tier::Town),
            Style::Modern,
            "{lat},{lon}"
        );
    }
}

/// Venice builds as a lagoon city from the Rialto's founding (811) at every stop since, its
/// region's towns as theirs (2026-12-09: straight rows over the islands at 1526).
#[test]
fn venice_builds_as_a_lagoon_city() {
    let at = |lat: f64, lon: f64, year: f64| {
        style_at(latlon_to_geo(lat, lon), YearsBp(2026.0 - year), Tier::Town)
    };
    for year in [1026.0, 1526.0, 1776.0, 1929.0, 2026.0] {
        assert_eq!(at(45.4381, 12.3359, year), Style::Lagoon, "{year}");
    }
    assert_ne!(at(45.4381, 12.3359, 700.0), Style::Lagoon);
    // Padua, on the mainland.
    assert_eq!(at(45.41, 11.88, 1526.0), Style::Medieval);
}

#[test]
fn istanbul_follows_its_historical_styles_and_pera_modernizes_early() {
    let at = |lat: f64, lon: f64, year: f64| {
        style_at(latlon_to_geo(lat, lon), YearsBp(2026.0 - year), Tier::Town)
    };
    // Megarian Greek colony (Byzantion).
    assert_eq!(at(41.0125, 28.982, -399.0), Style::Hippodamian);
    // Roman and Byzantine Constantinople (no 1071 Manzikert medina switch).
    for year in [390.0, 537.0, 1026.0, 1200.0, 1452.0] {
        assert_eq!(at(41.0053, 28.9769, year), Style::Castrum, "{year}");
    }
    // Ottoman Constantinople on the Historic Peninsula.
    for year in [1453.0, 1526.0, 1776.0, 1929.0] {
        assert_eq!(at(41.0053, 28.9769, year), Style::Medina, "{year}");
    }
    // Pera/Galata modernizes earlier than 1940.
    assert_eq!(at(41.032, 28.978, 1776.0), Style::Medina);
    assert_eq!(at(41.032, 28.978, 1929.0), Style::Modern);
    // Republican and modern Istanbul.
    assert_eq!(at(41.0053, 28.9769, 1950.0), Style::Modern);
    assert_eq!(at(41.0053, 28.9769, 1991.0), Style::Metro);
    assert_eq!(at(41.0053, 28.9769, 2026.0), Style::Metro);
    // Inland Anatolia (Konya) still switches to Medina after Manzikert.
    assert_eq!(at(37.87, 32.48, 1200.0), Style::Medina);
}

/// The owner's Sindh bug shot (2026-12-10): a 1929 village drawn as a Harappan one, every house
/// a flat block of mud. From 1858 South Asia's houses mix kutcha mud with pucca brick under
/// tile, limewashed brick and houses under corrugated iron, most still mud under the Raj.
#[test]
fn a_raj_village_mixes_brick_tile_and_iron_among_its_mud_houses() {
    use super::architecture::regional_layout;
    use super::layout::{
        MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
    };
    let mut site = a_site(Tier::Village, 5, 60, false);
    site.centre = dir(23.94, 68.22);
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    // Before 1300 BCE (the Harappans' successors) the Indus family's flat mud.
    let before = regional_layout(&site, YearsBp::of_year(-1400));
    assert_eq!(before, layout(&site));
    assert_eq!(
        count(&before, FORM_HOUSE, MATERIAL_MUD_BRICK),
        before.buildings.len()
    );
    let raj = regional_layout(&site, YearsBp::of_year(1929));
    assert_eq!(raj, regional_layout(&site, YearsBp::of_year(1929)));
    assert_eq!(raj.buildings.len(), before.buildings.len());
    for (a, b) in before.buildings.iter().zip(&raj.buildings) {
        assert_eq!(a.footprint, b.footprint);
        assert_eq!(a.height_m, b.height_m);
    }
    let n = raj.buildings.len();
    let mud = count(&raj, FORM_HOUSE, MATERIAL_MUD_BRICK);
    let brick = count(&raj, FORM_SHELTER, MATERIAL_BAKED_BRICK);
    let iron = count(&raj, FORM_SHELTER, MATERIAL_REED);
    let plastered = count(&raj, FORM_HOUSE, MATERIAL_MONUMENT);
    assert_eq!(mud + brick + iron + plastered, n);
    assert!(mud * 2 > n, "{mud} of {n} kutcha");
    assert!(brick > 0 && iron > 0, "{brick} brick, {iron} iron of {n}");
    // Today, most of the village is pucca.
    let now = regional_layout(&site, YearsBp(0.0));
    assert!(count(&now, FORM_HOUSE, MATERIAL_MUD_BRICK) * 2 < n);
    // A camp is left alone.
    site.tier = Tier::Camp;
    assert_eq!(
        regional_layout(&site, YearsBp::of_year(1929)),
        layout(&site)
    );
}

/// The owner's question (2026-12-10): were India's homes in 1526 still all mud? Mostly, under a
/// roof set by the rains. From 1000 BCE to 1858 a village in the arid north-west is mostly mud
/// under flat roofs, one on the Ganga plain mostly mud under thatch with a few under country
/// tile, one in Bengal thatch, one on the Malabar coast tile and thatch.
#[test]
fn before_the_raj_south_asias_village_roofs_follow_the_rains() {
    use super::architecture::regional_layout;
    use super::layout::{
        MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
    };
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    let age = YearsBp::of_year(1526);
    // (place, lat, lon): flat mud, thatch and tile as a share of the houses, at least or at most.
    for (place, lat, lon) in [
        ("Sindh", 23.94, 68.22),
        ("Ganga", 25.6, 85.1),
        ("Bengal", 23.2, 89.0),
        ("Malabar", 11.25, 75.78),
    ] {
        let mut site = a_site(Tier::Village, 5, 60, false);
        site.centre = dir(lat, lon);
        let plain = layout(&site);
        let l = regional_layout(&site, age);
        assert_eq!(l, regional_layout(&site, age));
        assert_eq!(l.buildings.len(), plain.buildings.len());
        for (a, b) in plain.buildings.iter().zip(&l.buildings) {
            assert_eq!(a.footprint, b.footprint);
            assert_eq!(a.height_m, b.height_m);
        }
        let n = l.buildings.len();
        let flat = count(&l, FORM_HOUSE, MATERIAL_MUD_BRICK);
        let thatch = count(&l, FORM_SHELTER, MATERIAL_REED);
        let tile = count(&l, FORM_SHELTER, MATERIAL_BAKED_BRICK);
        let pucca = count(&l, FORM_HOUSE, MATERIAL_MONUMENT);
        assert_eq!(flat + thatch + tile + pucca, n, "{place}");
        let share = |k: usize| k as f64 / n as f64;
        match place {
            "Sindh" => {
                assert!(share(flat) > 0.75, "{place}: {flat} of {n} flat");
                assert_eq!(tile, 0, "{place}");
            }
            "Ganga" => {
                assert!(share(thatch) > 0.45, "{place}: {thatch} of {n} thatch");
                assert!(tile > 0 && flat > 0, "{place}: {tile} tile, {flat} flat");
            }
            "Bengal" => assert!(share(thatch) > 0.8, "{place}: {thatch} of {n} thatch"),
            _ => {
                assert_eq!(flat, 0, "{place}");
                assert!(share(tile) > 0.25, "{place}: {tile} of {n} tile");
                assert!(thatch > 0, "{place}");
            }
        }
    }
}

/// Past 1858 the kutcha houses keep the roofs the rains gave them: a Bengal or Malabar village
/// doesn't swap its thatch for flat mud roofs when the Raj's family takes over, while Sindh's
/// stay flat.
#[test]
fn the_raj_keeps_thatched_kutcha_roofs_where_the_rains_do() {
    use super::architecture::regional_layout;
    use super::layout::MATERIAL_MUD_BRICK;
    for (place, lat, lon) in [
        ("Sindh", 23.94, 68.22),
        ("Ganga", 25.6, 85.1),
        ("Bengal", 23.2, 89.0),
        ("Malabar", 11.25, 75.78),
    ] {
        let mut site = a_site(Tier::Village, 5, 60, false);
        site.centre = dir(lat, lon);
        let l = regional_layout(&site, YearsBp::of_year(1929));
        let n = l.buildings.len();
        let kutcha = |form| {
            l.buildings
                .iter()
                .filter(|b| b.form == form && b.material == MATERIAL_MUD_BRICK)
                .count()
        };
        let (flat, gabled) = (kutcha(FORM_HOUSE), kutcha(FORM_SHELTER));
        if place == "Sindh" {
            assert!(flat * 2 > n && gabled == 0, "{place}: {flat} flat of {n}");
        } else {
            assert!(
                gabled * 2 > n && flat == 0,
                "{place}: {gabled} thatched of {n}"
            );
        }
    }
}

/// The owner's pick (2026-12-10): the Cholas' and Vijayanagara's towns laid out round their
/// temple, rings of car streets lined with row houses round its court, the axial streets out
/// from the gates; the temple a vimana with its gopuram at the east gate.
#[test]
fn a_chola_town_rings_its_temple_with_car_streets() {
    use super::architecture::{Design, regional_layout};
    use super::temple_town::{CAR_STREET_M, COURT_HALF_M, HOUSE_M};
    let thanjavur = latlon_to_geo(10.78, 79.13);
    let at = |year: i32| super::styles::style_at(thanjavur, YearsBp::of_year(year), Tier::Town);
    assert_eq!(at(1026), Style::TempleTown);
    assert_eq!(at(1526), Style::TempleTown);
    // Hampi, Vijayanagara's capital.
    assert_eq!(
        super::styles::style_at(
            latlon_to_geo(15.33, 76.46),
            YearsBp::of_year(1526),
            Tier::Town
        ),
        Style::TempleTown
    );
    let mut site = a_site(Tier::Town, 21, 400, false);
    site.style = Style::TempleTown;
    site.centre = geo_to_render(thanjavur);
    let l = layout(&site);
    assert_eq!(l.buildings.len(), 400);
    // The sanctum in the middle, the gateway on the east axis at the court's wall.
    assert_eq!(l.buildings[0].footprint.centre, [0.0, 0.0]);
    let gate = l.buildings[1].footprint.centre;
    assert!(gate[1] == 0.0 && gate[0] > 0.0 && gate[0] < COURT_HALF_M);
    // No house inside the court or on an axial street; every house fronts a car street.
    for b in &l.buildings[2..] {
        let [x, z] = b.footprint.centre;
        assert!(x.abs().max(z.abs()) > COURT_HALF_M + CAR_STREET_M, "{b:?}");
        assert!(x.abs().min(z.abs()) > 5.0, "{b:?} on an axial street");
        assert!(b.footprint.half[0].max(b.footprint.half[1]) <= HOUSE_M[1] / 2.0 + 1e-9);
    }
    // At least three rings of car streets for 400 houses.
    let rings = l.paths.iter().filter(|p| p.points.len() == 5).count();
    assert!(rings >= 3, "{rings} car streets");
    // Under the Cholas from 1100 the temple's vimana stands in the court, the gopuram at its gate.
    let r = regional_layout(&site, YearsBp::of_year(1200));
    assert_eq!(Design::from_form(r.buildings[0].form), Some(Design::Vimana));
    assert_eq!(
        Design::from_form(r.buildings[1].form),
        Some(Design::Gopuram)
    );
    // A village keeps its lanes.
    site.tier = Tier::Village;
    site.buildings = 40;
    assert!(
        layout(&site)
            .buildings
            .iter()
            .all(|b| b.form != super::layout::FORM_STEPPED)
    );
}

/// A Vijayanagar district raises a vimana and a gopuram for each bazaar street's temple on its
/// ground, and its colonnades stay colonnades; a district with no temple raises none.
#[test]
fn a_bazaar_citys_districts_raise_their_own_temples_alone() {
    use super::architecture::{Design, regional_layout};
    use super::city::fabric::{DISTRICT_CELLS, District, Surface, temples_held};
    use super::layout::MATERIAL_MONUMENT;
    let district = District {
        mask: (1 << (DISTRICT_CELLS * DISTRICT_CELLS)) - 1,
        core: 200,
        cell_m: super::city::footprint::CELL_M as f32,
        turn: 0.0,
        per_ha: super::city::footprint::density_per_ha(Style::TempleTown) as f32,
        main: Surface::Earth,
        lanes: Surface::Earth,
        temple: None,
        bazaars: 0b0001,
        port: false,
        carthage: false,
        atlas: None,
        play: None,
        hospital: None,
        school: None,
        worship: None,
        station: None,
        water_tower: false,
        homesteads: false,
        compact: false,
        town: None,
    };
    let mut site = a_site(Tier::Town, 5, 0, false);
    site.style = Style::TempleTown;
    site.origin = SiteOrigin::Fabric(district);
    let age = YearsBp::of_year(1526);
    // On the Virupaksha temple's ground (100 m east of its shrine).
    site.centre = geo_to_render(latlon_to_geo(15.335171, 76.4596));
    assert_eq!(temples_held(district, &site), 1);
    let r = regional_layout(&site, age);
    assert_eq!(Design::from_form(r.buildings[0].form), Some(Design::Vimana));
    assert_eq!(
        Design::from_form(r.buildings[1].form),
        Some(Design::Gopuram)
    );
    let raised = |r: &Layout| {
        r.buildings
            .iter()
            .filter(|b| {
                matches!(
                    Design::from_form(b.form),
                    Some(Design::Vimana | Design::Gopuram)
                )
            })
            .count()
    };
    assert_eq!(raised(&r), 2);
    assert!(
        r.buildings[2..]
            .iter()
            .any(|b| b.material == MATERIAL_MONUMENT && b.form == FORM_HOUSE)
    );
    // Along the bazaar, 500 m east of the shrine: colonnades, no temple.
    site.centre = geo_to_render(latlon_to_geo(15.3343, 76.4632));
    assert_eq!(temples_held(district, &site), 0);
    let r = regional_layout(&site, age);
    assert_eq!(raised(&r), 0);
    assert!(r.buildings.iter().any(|b| b.material == MATERIAL_MONUMENT));
}

#[test]
fn a_ringed_citys_temple_district_alone_raises_the_vimana_and_gopuram() {
    use super::architecture::{Design, regional_layout};
    use super::city::fabric::{DISTRICT_CELLS, District, Surface};
    let district = |temple: [f32; 2]| District {
        mask: (1 << (DISTRICT_CELLS * DISTRICT_CELLS)) - 1,
        core: 200,
        cell_m: super::city::footprint::CELL_M as f32,
        turn: 0.0,
        per_ha: super::city::footprint::density_per_ha(Style::TempleTown) as f32,
        main: Surface::Earth,
        lanes: Surface::Earth,
        temple: Some(temple),
        bazaars: 0,
        port: false,
        carthage: false,
        atlas: None,
        play: None,
        hospital: None,
        school: None,
        worship: None,
        station: None,
        water_tower: false,
        homesteads: false,
        compact: false,
        town: None,
    };
    let mut site = a_site(Tier::Town, 5, 0, false);
    site.style = Style::TempleTown;
    site.centre = geo_to_render(latlon_to_geo(10.78, 79.13));
    let age = YearsBp::of_year(1200);
    // The district that holds the temple: its vimana, then its gopuram.
    site.origin = SiteOrigin::Fabric(district([40.0, -60.0]));
    let r = regional_layout(&site, age);
    assert_eq!(Design::from_form(r.buildings[0].form), Some(Design::Vimana));
    assert_eq!(
        Design::from_form(r.buildings[1].form),
        Some(Design::Gopuram)
    );
    // A district out in the rings: houses only.
    site.origin = SiteOrigin::Fabric(district([900.0, -60.0]));
    let r = regional_layout(&site, age);
    assert!(r.buildings.len() > 100);
    assert!(
        r.buildings
            .iter()
            .all(|b| Design::from_form(b.form).is_none()),
    );
}

#[test]
fn pleiades_keeps_calendar_boundaries_names_and_reoccupation_gaps() {
    let sites = shipped_sites();
    let find = |id| sites.iter().find(|s| s.pleiades_id == Some(id)).unwrap();
    let tepe = find(29783);
    for year in [-5999, 0, 200, 299] {
        assert!(tepe.occupied(YearsBp::of_year(year)), "{year}");
    }
    for year in [-6000, 1, 199, 300] {
        assert!(!tepe.occupied(YearsBp::of_year(year)), "{year}");
    }
    assert_eq!(tepe.area_ha, None);
    assert_eq!(tepe.tier(), Tier::Village);
    let mashkan = find(715980704);
    assert_eq!(mashkan.area_ha, Some(56.));
    assert!(!mashkan.city()); // Mesopotamia uses its regional layout.
    let volna = find(916523749);
    for (year, occupied) in [
        (300, true),
        (600, false),
        (800, true),
        (1000, false),
        (1200, true),
        (1500, false),
        (1700, true),
    ] {
        assert_eq!(volna.occupied(YearsBp::of_year(year)), occupied);
    }
    assert!(tepe.occupied(YearsBp(YearsBp::of_year(299).0 - 0.75)));
    let egypt = find(736989);
    assert_eq!(egypt.name_at(bce_age(200.)), "Panarachthis");
    assert_eq!(egypt.name_at(YearsBp::of_year(450)), "Pinarachthis");
    assert_eq!(egypt.name_at(YearsBp::of_year(150)), egypt.name);
}

#[test]
fn metro_audit_occupations_change_at_the_local_evidence_boundaries() {
    let sites = shipped_sites();
    for (id, start, last) in [
        (79574, 47, 409),
        (116850368, 1 - 6500, 1 - 5700),
        (934825975, 1 - 6850, 1 - 5670),
    ] {
        let site = sites.iter().find(|s| s.pleiades_id == Some(id)).unwrap();
        for (year, expected) in [
            (start - 1, false),
            (start, true),
            (last, true),
            (last + 1, false),
        ] {
            assert_eq!(
                site.occupied(YearsBp::of_year(year)),
                expected,
                "{id} {year}"
            );
        }
    }
    let old = sites
        .iter()
        .find(|s| s.name == "Abuja" && s.ohm_id.is_none())
        .unwrap();
    let capital = sites
        .iter()
        .find(|s| s.ohm_id == Some(8_603_678_944))
        .unwrap();
    let suleja = sites
        .iter()
        .find(|s| s.name == "Suleja" && s.ohm_id.is_none())
        .unwrap();
    assert_eq!(old.centre, suleja.centre);
    assert!(sites::angle_m(old.centre.0, capital.centre.0) > 30_000.0);
    for (year, active) in [
        (1828, [false, false, false]),
        (1829, [true, false, false]),
        (1978, [true, false, false]),
        (1979, [false, true, true]),
    ] {
        assert_eq!(
            [old, suleja, capital].map(|s| s.occupied(YearsBp::of_year(year))),
            active
        );
    }
    assert!(!sites.iter().any(|s| s.ohm_id == Some(8_379_199_416)));
}

#[test]
fn pleiades_placement_agrees_across_overlapping_regions() {
    let catalogue = shipped_sites();
    let (id, site) = catalogue
        .iter()
        .enumerate()
        .find(|(_, s)| s.pleiades_id == Some(398671587))
        .unwrap();
    let empty = |_| LandUseSample::default();
    let placed = |centre| {
        let g = grid_at(centre, BiomeClass::HotDesert, 0, |_| 60.);
        sites_in(&inputs(&g, &empty, catalogue), middle())
            .into_iter()
            .find(|s| s.origin == SiteOrigin::Documented(id))
            .unwrap()
    };
    let first = placed(geo_to_render(site.centre));
    assert_eq!(first, placed(dir(24.98, 67.36)));
    assert_eq!(first.seed, 398671587);
    assert_eq!(first.buildings, 30);
    // The five reviewed Indus overlaps keep their original identity and layout.
    // OHM supplies an earlier phase. Only one placement is occupied at the handoff.
    for year in [-3350, -3299, -2259] {
        let occupied: Vec<_> = catalogue
            .iter()
            .filter(|s| s.name == "Harappa" && s.occupied(YearsBp::of_year(year)))
            .collect();
        assert_eq!(occupied.len(), 1, "{year}");
        assert_eq!(occupied[0].ohm_id.is_some(), year < -3299);
    }
    let harappa = curated_sites()
        .iter()
        .find(|s| s.name == "Harappa")
        .unwrap();
    assert!(harappa.city() && harappa.occupied(AGE));
    assert_eq!(harappa.area_ha, Some(150.));
}

#[test]
fn asian_trade_centres_follow_the_dated_occupations() {
    let occupied = |name: &str, year: f64| -> Vec<f32> {
        let age = YearsBp(2026.0 - year);
        curated_sites()
            .iter()
            .filter(|s| s.name == name && s.occupied(age))
            .map(DocumentedSite::layout_area_ha)
            .collect()
    };
    for (year, area) in [
        (-229., None),
        (26., Some(1.)),
        (600.9, Some(1.)),
        (601., Some(35.)),
        (750., Some(35.)),
        (751., None),
        (850., None),
        (950., Some(1.)),
        (1026., Some(1.)),
        (1201., None),
    ] {
        assert_eq!(
            occupied("Ming Urik", year),
            area.into_iter().collect::<Vec<_>>(),
            "{year}"
        );
    }
    assert!(occupied("Binkat", 849.).is_empty());
    assert_eq!(occupied("Binkat", 1026.), [15.]);
    assert!(occupied("Binkat", 1300.).is_empty());
    assert_eq!(occupied("Tashkent", 1526.), [3.]);
    assert!(occupied("Chittagong", 1026.).is_empty());
    assert_eq!(occupied("Chittagong", 1526.), [3.]);

    for (name, year, people) in [("Chittagong", 1869., 15_518.), ("Tashkent", 1700., 2_000.)] {
        let city = recorded::shipped_cities()
            .iter()
            .find(|c| c.name == name)
            .unwrap();
        assert_eq!(occupied(name, year - 0.25), [3.]);
        assert!(city.people_in(YearCe(year - 0.25)).is_none());
        assert!(occupied(name, year).is_empty());
        assert!((city.people_in(YearCe(year)).unwrap() - people).abs() < 1e-6);
    }
}

#[test]
fn ohm_places_one_dated_settlement_across_regions_and_sources() {
    let sites = shipped_sites();
    let matching = |year| {
        sites
            .iter()
            .filter(|s| s.name == "Oretum" && s.occupied(YearsBp::of_year(year)))
            .collect::<Vec<_>>()
    };
    for year in [-550, -330, -329, 200, 640, 641, 710] {
        assert_eq!(matching(year).len(), 1, "{year}");
    }
    assert!(matching(711).is_empty());
    assert_eq!(matching(200)[0].pleiades_id, Some(265990));
    let later = matching(680)[0];
    assert_eq!(later.ohm_id, Some(8383712808));
    let dry = |_| LandUseSample::default();
    let place = |centre| {
        let grid = grid_at_age(
            centre,
            BiomeClass::HotDesert,
            0,
            |_| 60.,
            YearsBp::of_year(680),
        );
        sites_in(&inputs(&grid, &dry, sites), middle())
            .into_iter()
            .filter(|s| matches!(s.origin, SiteOrigin::Documented(i) if sites[i].name=="Oretum"))
            .collect::<Vec<_>>()
    };
    let here = place(geo_to_render(later.centre));
    assert_eq!(here.len(), 1);
    assert_eq!(here, place(dir(38.78, -3.70)));
    let pines = sites.iter().find(|s| s.ohm_id == Some(8418405228)).unwrap();
    assert!(pines.occupied(YearsBp(YearsBp::of_year(1960).0 + 0.25)));
    assert!(!pines.occupied(YearsBp::of_year(1960)));
}

#[test]
fn ohm_mapped_expansion_changes_the_same_ground_across_regions() {
    let added = dir(50.0561909, 19.9486279);
    let urban = |centre, year| {
        let grid = grid_at_age(
            centre,
            BiomeClass::HotDesert,
            0,
            |_| 60.,
            YearsBp::of_year(year),
        );
        super::city::footprint::footprints(&grid, &[])
            .into_iter()
            .filter(|fp| {
                fp.name == "Kazimierz"
                    && super::city::footprint::covers(std::slice::from_ref(fp), added, 0.)
            })
            .count()
    };
    for centre in [added, dir(50.07, 19.92)] {
        assert_eq!(urban(centre, 1338), 0);
        assert_eq!(urban(centre, 1340), 1);
        assert_eq!(urban(centre, 1795), 0);
    }
}

#[test]
fn ohm_unmapped_ground_keeps_its_procedural_settlements() {
    let grid = grid_at(dir(-21., 134.), BiomeClass::HotDesert, 0, |_| 60.);
    let land = farmed(60.);
    let baseline = sites_in(&inputs(&grid, &land, &[]), middle());
    assert!(!baseline.is_empty());
    assert_eq!(
        baseline,
        sites_in(&inputs(&grid, &land, shipped_sites()), middle())
    );
}

#[test]
fn ohm_index_finds_both_sides_of_the_antimeridian() {
    let sites = shipped_sites();
    for lat in [-16., 89.9] {
        let here = latlon_to_geo(lat, 179.9);
        let near: std::collections::HashSet<_> =
            documented::nearby_indices(sites, here, 160_000.).collect();
        for (i, s) in sites.iter().enumerate() {
            if sites::angle_m(here.0, s.centre.0) < 160_000. {
                assert!(near.contains(&i), "missed {}", s.name);
            }
        }
    }
}

/// The owner's Ambositra bug shot (2026-12-16): a present-day highland town of Madagascar was
/// a grid of identical courtyard blocks. It is now Malagasy: houses on their own plots, turned
/// north–south with the door to the west, brick under tile or iron with a few concrete ones,
/// and in 1857 earth and timber under thatch.
#[test]
fn madagascar_builds_its_own_houses_not_courtyard_blocks() {
    use super::architecture::regional_layout;
    use super::layout::{
        MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
    };
    use super::madagascar::{BRICK_FAMILY, HIGHLAND_FAMILY, HIGHLAND_YAW};
    let shot = latlon_to_geo(-20.411, 47.181);
    for tier in [Tier::Village, Tier::Town] {
        for year in [1026, 1857, 1929, 2026] {
            assert_eq!(
                style_at(shot, YearsBp::of_year(year), tier),
                Style::Malagasy,
                "{tier:?} {year}"
            );
        }
    }
    let family =
        |year| coverage::family_at(shot, YearsBp::of_year(year), Tier::Town, Style::Malagasy);
    assert_eq!(family(1857), HIGHLAND_FAMILY);
    assert_eq!(family(2026), BRICK_FAMILY);
    let mut site = a_site(Tier::Town, 7, 240, false);
    site.centre = geo_to_render(shot);
    site.style = Style::Malagasy;
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    let now = regional_layout(&site, YearsBp(0.0));
    assert_eq!(now.buildings.len(), 240);
    for b in &now.buildings {
        let turn = (b.footprint.yaw - HIGHLAND_YAW).abs();
        assert!(turn < 0.2, "{turn}");
        // Courtyard houses only as concrete (drawn as flat-roofed blocks).
        if b.form == FORM_COURTYARD_HOUSE {
            assert_eq!(b.material, MATERIAL_MONUMENT);
        }
    }
    let brick = count(&now, FORM_HOUSE, MATERIAL_BAKED_BRICK);
    let iron = count(&now, FORM_HOUSE, MATERIAL_REED);
    let concrete = count(&now, FORM_COURTYARD_HOUSE, MATERIAL_MONUMENT);
    assert!(
        brick > 50 && iron > 60 && (20..60).contains(&concrete),
        "{brick} {iron} {concrete}"
    );
    // The concrete stands in the centre, round the market: every concrete block is nearer
    // the centre than any brick or iron house.
    let reach = |b: &super::layout::Building| b.footprint.centre[0].hypot(b.footprint.centre[1]);
    let concrete_far = now
        .buildings
        .iter()
        .filter(|b| b.material == MATERIAL_MONUMENT)
        .map(reach)
        .fold(0.0, f64::max);
    let houses_near = now
        .buildings
        .iter()
        .filter(|b| b.form == FORM_HOUSE)
        .map(reach)
        .fold(f64::INFINITY, f64::min);
    assert!(concrete_far <= houses_near, "{concrete_far} {houses_near}");
    let then = regional_layout(&site, YearsBp::of_year(1857));
    assert_eq!(count(&then, FORM_COURTYARD_HOUSE, MATERIAL_MONUMENT), 0);
    assert_eq!(count(&then, FORM_HOUSE, MATERIAL_REED), 0);
    let earth = count(&then, FORM_HOUSE, MATERIAL_MUD_BRICK);
    assert!(earth > 120, "{earth}");
    // The east coast's villages turn with the shore, not north–south.
    site.centre = geo_to_render(latlon_to_geo(-18.15, 49.40));
    site.setting = Setting {
        axis_yaw: Some(0.3),
        stretch: 1.5,
    };
    site.tier = Tier::Village;
    let coast = layout(&site);
    assert!(
        coast
            .buildings
            .iter()
            .all(|b| (b.footprint.yaw - HIGHLAND_YAW).abs() > 0.5)
    );
}

/// Southeast Asia's towns fell back to the grid of Harappan courtyard blocks at every date to
/// the present (owner's ruling, 2026-12-16: fix every such region). Its houses now stand each on
/// its own plot, on piles or on the ground; its towns gain shophouses from 1850 and are modern
/// from 1960.
#[test]
fn southeast_asia_builds_kampongs_and_shophouses_not_courtyard_blocks() {
    use super::architecture::regional_layout;
    use super::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MATERIAL_REED};
    use super::southeast_asia::{GROUND_TOWN_FAMILY, PILES_FAMILY, TOWN_FAMILY};
    let places = [
        (13.75, 100.50), // Bangkok
        (16.87, 96.20),  // Rangoon
        (21.03, 105.85), // Hanoi
        (-7.80, 110.36), // Yogyakarta
        (14.60, 120.98), // Manila
        (2.19, 102.25),  // Malacca
        (-0.95, 100.35), // Padang
    ];
    for (lat, lon) in places {
        let here = latlon_to_geo(lat, lon);
        for tier in [Tier::Village, Tier::Town] {
            for year in [1026, 1526, 1776, 1857, 1929, 1991, 2026] {
                let style = style_at(here, YearsBp::of_year(year), tier);
                assert_ne!(style, Style::Grid, "{lat},{lon} {tier:?} {year}");
            }
        }
        assert!(matches!(
            style_at(here, YearsBp::of_year(2026), Tier::Town),
            Style::Modern | Style::Metro
        ));
    }
    let bangkok = latlon_to_geo(13.75, 100.5);
    let family =
        |geo, year| coverage::family_at(geo, YearsBp::of_year(year), Tier::Town, Style::Kampong);
    assert_eq!(family(bangkok, 1776), PILES_FAMILY);
    assert_eq!(family(bangkok, 1857), TOWN_FAMILY);
    assert_eq!(
        family(latlon_to_geo(21.03, 105.85), 1929),
        GROUND_TOWN_FAMILY
    );
    let mut site = a_site(Tier::Town, 11, 240, false);
    site.centre = geo_to_render(bangkok);
    site.style = Style::Kampong;
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    let at = |year| regional_layout(&site, YearsBp::of_year(year));
    for year in [1526, 1776, 1857, 1929] {
        let l = at(year);
        assert_eq!(l.buildings.len(), 240);
        assert!(
            l.buildings.iter().all(|b| b.form != FORM_COURTYARD_HOUSE),
            "{year}"
        );
    }
    // Before 1850: houses on piles, a few of planks under tile; no shophouses or iron.
    let old = at(1776);
    assert_eq!(count(&old, FORM_SHELTER, MATERIAL_BAKED_BRICK), 0);
    assert_eq!(count(&old, FORM_HOUSE, MATERIAL_REED), 0);
    assert!(count(&old, FORM_HOUSE, MATERIAL_BAKED_BRICK) > 40);
    // 1857: the centre is shophouses; 1929: iron on the houses beyond.
    let shophouses = count(&at(1857), FORM_SHELTER, MATERIAL_BAKED_BRICK);
    assert!((90..130).contains(&shophouses), "{shophouses}");
    let later = at(1929);
    assert!(count(&later, FORM_HOUSE, MATERIAL_REED) > 30);
    assert!(count(&later, FORM_HOUSE, MATERIAL_MUD_BRICK) > 30);
}

/// Africa south of the Sahara fell back to the grid of Harappan courtyard blocks for its towns
/// and to rows of plots for its villages (owner's ruling, 2026-12-16: fix every such region).
/// Its sites are now homesteads of round houses and a granary round a yard; square houses and
/// iron come in from 1900; the towns of West Africa and the Sahel are modern from 1965.
#[test]
fn africa_builds_homesteads_not_courtyard_blocks() {
    use super::africa::{ETHIOPIAN_FAMILY, FOREST_FAMILY, ROUND_FAMILY};
    use super::architecture::regional_layout;
    use super::layout::{MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED};
    let places = [
        (0.31, 32.58),  // Kampala (Buganda)
        (9.03, 38.74),  // Addis Ababa
        (12.61, 37.47), // Gondar
        (-6.27, 14.25), // Mbanza Kongo
        (-8.9, 25.0),   // the Luba heartland
        (-28.5, 31.0),  // Zululand
        (-17.8, 31.05), // Harare
        (6.69, -1.62),  // Kumasi
        (12.0, 8.5),    // Kano
        (13.51, 2.11),  // Niamey
        (12.65, -8.0),  // Bamako
    ];
    for (lat, lon) in places {
        let here = latlon_to_geo(lat, lon);
        for tier in [Tier::Village, Tier::Town] {
            for year in [1, 1026, 1526, 1776, 1857, 1929, 1991, 2026] {
                let style = style_at(here, YearsBp::of_year(year), tier);
                assert_ne!(style, Style::Grid, "{lat},{lon} {tier:?} {year}");
            }
        }
        assert!(
            matches!(
                style_at(here, YearsBp::of_year(2026), Tier::Town),
                Style::Modern | Style::Metro
            ),
            "{lat},{lon}"
        );
    }
    let kampala = latlon_to_geo(0.31, 32.58);
    let family = |geo, year| {
        coverage::family_at(
            geo,
            YearsBp::of_year(year),
            Tier::Village,
            Style::Homesteads,
        )
    };
    assert_eq!(family(kampala, 1857), ROUND_FAMILY);
    assert_eq!(family(latlon_to_geo(9.03, 38.74), 1857), ETHIOPIAN_FAMILY);
    assert_eq!(family(latlon_to_geo(-6.27, 14.25), 1776), FOREST_FAMILY);
    let mut site = a_site(Tier::Town, 5, 240, false);
    site.centre = geo_to_render(kampala);
    site.style = Style::Homesteads;
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    let at = |year| regional_layout(&site, YearsBp::of_year(year));
    let old = at(1857);
    assert_eq!(old.buildings.len(), 240);
    assert!(
        old.buildings.iter().all(|b| b.form == FORM_HOUSE),
        "1857: round houses only"
    );
    // Every homestead has its granary: small round houses.
    let granaries = old
        .buildings
        .iter()
        .filter(|b| b.footprint.half[0] < 1.5)
        .count();
    assert!((40..90).contains(&granaries), "{granaries}");
    let later = at(1929);
    assert!(count(&later, FORM_SHELTER, MATERIAL_REED) > 30);
    assert!(count(&later, FORM_HOUSE, MATERIAL_MUD_BRICK) > 60);
    assert_eq!(count(&later, FORM_COURTYARD_HOUSE, MATERIAL_MONUMENT), 0);
    site.tier = Tier::Village;
    let now = regional_layout(&site, YearsBp::of_year(2026));
    assert!(count(&now, FORM_COURTYARD_HOUSE, MATERIAL_MONUMENT) > 0);
    assert!(
        now.buildings
            .iter()
            .all(|b| b.form != FORM_COURTYARD_HOUSE || b.material == MATERIAL_MONUMENT)
    );
}

/// The steppe region, from the Don over the Volga and southern Siberia to Manchuria, drew its
/// every site as a grid of courtyard blocks in the yurt family, to the present (Novosibirsk,
/// Kazan); the taiga's Russian towns the same in the timber family (owner's ruling,
/// 2026-12-16). Now herders camp in rings of yurts; Russian, Ukrainian and Volga villages are
/// street villages of log or whitewashed houses from when they were built; towns are modern
/// from 1935.
#[test]
fn the_steppe_and_russia_build_villages_and_yurt_camps_not_courtyard_blocks() {
    use super::architecture::regional_layout;
    use super::layout::{MATERIAL_BAKED_BRICK, MATERIAL_REED};
    use super::steppe::{IZBA_FAMILY, KHATA_FAMILY, YURT_FAMILY};
    let places = [
        (55.8, 49.1),   // Kazan
        (48.7, 44.5),   // Volgograd
        (51.77, 55.1),  // Orenburg
        (54.98, 73.37), // Omsk
        (55.0, 82.9),   // Novosibirsk
        (52.3, 104.3),  // Irkutsk
        (62.0, 129.7),  // Yakutsk
        (58.0, 56.25),  // Perm
        (51.17, 71.4),  // Astana
        (43.25, 76.9),  // Almaty
        (47.9, 106.9),  // Ulaanbaatar
    ];
    for (lat, lon) in places {
        let here = latlon_to_geo(lat, lon);
        for tier in [Tier::Village, Tier::Town] {
            for year in [1, 1026, 1526, 1776, 1857, 1929, 1991, 2026] {
                let style = style_at(here, YearsBp::of_year(year), tier);
                assert_ne!(style, Style::Grid, "{lat},{lon} {tier:?} {year}");
            }
        }
        assert!(
            matches!(
                style_at(here, YearsBp::of_year(2026), Tier::Town),
                Style::Modern | Style::Metro
            ),
            "{lat},{lon}"
        );
    }
    let novosibirsk = latlon_to_geo(55.0, 82.9);
    let at = |geo, year, tier| {
        let age = YearsBp::of_year(year);
        let style = style_at(geo, age, tier);
        (style, coverage::family_at(geo, age, tier, style))
    };
    assert_eq!(
        at(novosibirsk, 1526, Tier::Village),
        (Style::Ring, YURT_FAMILY)
    );
    assert_eq!(
        at(novosibirsk, 1857, Tier::Village),
        (Style::Medieval, IZBA_FAMILY)
    );
    assert_eq!(
        at(novosibirsk, 1929, Tier::Town),
        (Style::Medieval, IZBA_FAMILY)
    );
    let volgograd = latlon_to_geo(48.7, 44.5);
    assert_eq!(
        at(volgograd, 1776, Tier::Village),
        (Style::Medieval, KHATA_FAMILY)
    );
    let ulaanbaatar = latlon_to_geo(47.9, 106.9);
    assert_eq!(at(ulaanbaatar, 2026, Tier::Village).1, YURT_FAMILY);
    // Moscow's villages keep their style and take the log family.
    let moscow = latlon_to_geo(55.75, 37.6);
    assert_eq!(
        at(moscow, 1857, Tier::Village),
        (Style::Medieval, IZBA_FAMILY)
    );
    // Iron comes onto the roofs from 1900.
    let mut site = a_site(Tier::Village, 9, 60, false);
    site.centre = geo_to_render(novosibirsk);
    site.style = Style::Medieval;
    let iron = |year| {
        regional_layout(&site, YearsBp::of_year(year))
            .buildings
            .iter()
            .filter(|b| b.form == FORM_SHELTER && b.material == MATERIAL_BAKED_BRICK)
            .count()
    };
    assert_eq!(iron(1857), 0);
    assert!(
        iron(1929) > 5 && iron(2026) > iron(1929),
        "{} {}",
        iron(1929),
        iron(2026)
    );
    let thatched = regional_layout(&site, YearsBp::of_year(1857))
        .buildings
        .iter()
        .filter(|b| b.material == MATERIAL_REED)
        .count();
    assert!(thatched > 30, "{thatched}");
}

/// Japan's towns and villages from the Muromachi to the Empire, Edo, Kyoto and Osaka included,
/// fell back to the grid of courtyard blocks in the Chinese family (owner's ruling,
/// 2026-12-16). Its towns are now machiya wall to wall along the streets, under boards and then
/// tile; its villages minka under thatch, more under tile each century.
#[test]
fn japan_builds_machiya_and_minka_not_courtyard_blocks() {
    use super::architecture::regional_layout;
    use super::japan::FAMILY;
    use super::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MATERIAL_REED};
    for (lat, lon) in [
        (35.0, 135.77),
        (35.68, 139.76),
        (34.69, 135.5),
        (38.27, 140.87),
    ] {
        let here = latlon_to_geo(lat, lon);
        for tier in [Tier::Village, Tier::Town] {
            for year in [1526, 1776, 1857, 1929, 1991, 2026] {
                let style = style_at(here, YearsBp::of_year(year), tier);
                assert_ne!(style, Style::Grid, "{lat},{lon} {tier:?} {year}");
            }
        }
        let age = YearsBp::of_year(1857);
        assert_eq!(
            coverage::family_at(here, age, Tier::Town, Style::Machi),
            FAMILY
        );
    }
    // Korea's towns keep their wards, not Japan's machi.
    let seoul = latlon_to_geo(37.57, 126.98);
    for year in [1776, 1929] {
        assert_eq!(
            style_at(seoul, YearsBp::of_year(year), Tier::Town),
            Style::Wards
        );
    }
    let kyoto = latlon_to_geo(35.0, 135.77);
    let mut site = a_site(Tier::Town, 4, 200, false);
    site.centre = geo_to_render(kyoto);
    site.style = Style::Machi;
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    let at = |year| regional_layout(&site, YearsBp::of_year(year));
    for year in [1526, 1776, 1857, 1929] {
        let l = at(year);
        assert!(
            l.buildings.iter().all(|b| b.form != FORM_COURTYARD_HOUSE),
            "{year}"
        );
    }
    let boards = |year| count(&at(year), FORM_SHELTER, MATERIAL_REED);
    let tiled = |year| count(&at(year), FORM_SHELTER, MATERIAL_BAKED_BRICK);
    assert!(
        boards(1526) > tiled(1526) / 2,
        "{} {}",
        boards(1526),
        tiled(1526)
    );
    assert!(
        tiled(1857) > 8 * boards(1857).max(1),
        "{} {}",
        tiled(1857),
        boards(1857)
    );
    site.tier = Tier::Village;
    site.buildings = 60;
    let village = |year| regional_layout(&site, YearsBp::of_year(year));
    let thatch = |year| count(&village(year), FORM_HOUSE, MATERIAL_MUD_BRICK);
    assert!(
        thatch(1526) > 45 && thatch(1991) < 15,
        "{} {}",
        thatch(1526),
        thatch(1991)
    );
}

#[test]
fn the_pacific_builds_villages_round_a_green_not_courtyard_blocks() {
    use super::architecture::regional_layout;
    use super::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MATERIAL_REED};
    use super::pacific::{COLONIAL_FAMILY, ISLANDS_FAMILY, VILLAGE_FAMILY};
    // Honolulu, Apia, Port Vila and Majuro lay in no region before: their islands are boxes now.
    let places = [
        ("Suva", -18.14, 178.44),
        ("Port Moresby", -9.48, 147.15),
        ("Papeete", -17.54, -149.57),
        ("Honolulu", 21.31, -157.86),
        ("Apia", -13.83, -171.76),
        ("Nuku'alofa", -21.14, -175.2),
        ("Rotorua", -38.14, 176.25),
        ("Nouméa", -22.27, 166.44),
        ("Honiara", -9.43, 159.95),
        ("Goroka", -6.08, 145.39),
        ("Port Vila", -17.73, 168.32),
        ("Majuro", 7.09, 171.38),
    ];
    for (name, lat, lon) in places {
        let here = latlon_to_geo(lat, lon);
        for tier in [Tier::Village, Tier::Town] {
            for year in [1526, 1776, 1857, 1929, 1991, 2026] {
                let style = style_at(here, YearsBp::of_year(year), tier);
                assert_ne!(style, Style::Grid, "{name} {tier:?} {year}");
                let family = coverage::family_at(here, YearsBp::of_year(year), tier, style);
                assert_ne!(family, "camps", "{name} {tier:?} {year}");
            }
        }
        let age = YearsBp::of_year(1776);
        assert_eq!(style_at(here, age, Tier::Village), Style::Ring, "{name}");
        assert_eq!(
            coverage::family_at(here, age, Tier::Village, Style::Ring),
            ISLANDS_FAMILY,
            "{name}"
        );
    }
    let at = |lat, lon, year, tier| {
        let here = latlon_to_geo(lat, lon);
        let age = YearsBp::of_year(year);
        let style = style_at(here, age, tier);
        (style, coverage::family_at(here, age, tier, style))
    };
    assert_eq!(
        at(-18.14, 178.44, 1929, Tier::Town),
        (Style::Colonial, COLONIAL_FAMILY)
    );
    assert_eq!(
        at(21.31, -157.86, 1857, Tier::Town),
        (Style::Colonial, COLONIAL_FAMILY)
    );
    assert_eq!(at(21.31, -157.86, 2026, Tier::Town).0, Style::Metro);
    assert_eq!(
        at(-13.83, -171.76, 1991, Tier::Village),
        (Style::Ring, VILLAGE_FAMILY)
    );
    // A Samoan village: fale round the green under thatch in 1776, under iron more and more
    // from 1900, a church on the green; no courtyard blocks.
    let mut site = a_site(Tier::Village, 7, 40, false);
    site.centre = geo_to_render(latlon_to_geo(-13.85, -171.6));
    site.style = Style::Ring;
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    let at = |year| regional_layout(&site, YearsBp::of_year(year));
    for year in [1776, 1929, 2026] {
        assert!(
            at(year)
                .buildings
                .iter()
                .all(|b| b.form != FORM_COURTYARD_HOUSE)
        );
    }
    let thatch = |year| count(&at(year), FORM_HOUSE, MATERIAL_MUD_BRICK);
    let iron = |year| count(&at(year), FORM_HOUSE, MATERIAL_BAKED_BRICK);
    assert!(thatch(1776) >= 38, "{}", thatch(1776));
    assert_eq!(iron(1857), 1, "the meeting house");
    assert!(
        iron(2026) > 20 && thatch(2026) > 5,
        "{} {}",
        iron(2026),
        thatch(2026)
    );
    assert_eq!(
        count(&at(2026), FORM_HOUSE, super::layout::MATERIAL_MONUMENT),
        1
    );
    // On New Guinea's coast half the houses stand on stilts.
    site.centre = geo_to_render(latlon_to_geo(-9.4, 147.1));
    let papuan = regional_layout(&site, YearsBp::of_year(1776));
    let stilts = count(&papuan, FORM_SHELTER, MATERIAL_REED);
    assert!((12..=28).contains(&stilts), "{stilts}");
}

#[test]
fn the_caribbean_and_brazil_build_plazas_and_colonial_towns_not_courtyard_blocks() {
    use super::architecture::regional_layout;
    use super::caribbean::{FOREST_FAMILY, ISLAND_FAMILY, STONE_FAMILY, TIMBER_FAMILY};
    use super::layout::{
        MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
    };
    // Nassau lay in no region before: the Bahamas are boxes now.
    let places = [
        ("Havana", 23.13, -82.38),
        ("Santo Domingo", 18.47, -69.89),
        ("Port-au-Prince", 18.54, -72.34),
        ("Kingston", 17.97, -76.79),
        ("San Juan", 18.46, -66.11),
        ("Bridgetown", 13.1, -59.62),
        ("Fort-de-France", 14.6, -61.07),
        ("Port of Spain", 10.65, -61.51),
        ("Nassau", 25.05, -77.34),
        ("Salvador", -12.97, -38.5),
        ("Recife", -8.05, -34.88),
        ("Rio", -22.91, -43.17),
        ("Ouro Preto", -20.39, -43.5),
        ("Manaus", -3.12, -60.02),
        ("Belém", -1.46, -48.5),
        ("Caracas", 10.49, -66.88),
        ("Georgetown", 6.8, -58.16),
        ("the upper Xingu", -11.0, -53.0),
    ];
    for (name, lat, lon) in places {
        let here = latlon_to_geo(lat, lon);
        for tier in [Tier::Village, Tier::Town] {
            for year in [1026, 1526, 1776, 1857, 1929, 1991, 2026] {
                let style = style_at(here, YearsBp::of_year(year), tier);
                assert_ne!(style, Style::Grid, "{name} {tier:?} {year}");
                let family = coverage::family_at(here, YearsBp::of_year(year), tier, style);
                assert_ne!(family, "camps", "{name} {tier:?} {year}");
            }
        }
    }
    let at = |lat, lon, year, tier| {
        let here = latlon_to_geo(lat, lon);
        let age = YearsBp::of_year(year);
        let style = style_at(here, age, tier);
        (style, coverage::family_at(here, age, tier, style))
    };
    // The Taíno's villages round their batey; Havana colonial in stone, modern by 1929.
    assert_eq!(
        at(23.13, -82.38, 1026, Tier::Village),
        (Style::Ring, ISLAND_FAMILY)
    );
    assert_eq!(
        at(23.13, -82.38, 1776, Tier::Town),
        (Style::Colonial, STONE_FAMILY)
    );
    assert_eq!(at(23.13, -82.38, 1929, Tier::Town).0, Style::Modern);
    assert_eq!(at(23.13, -82.38, 2026, Tier::Town).0, Style::Metro);
    // Kingston's and Bridgetown's towns in timber; Cuba's villages too.
    assert_eq!(
        at(17.97, -76.79, 1857, Tier::Town),
        (Style::Colonial, TIMBER_FAMILY)
    );
    assert_eq!(
        at(13.1, -59.62, 1776, Tier::Town),
        (Style::Colonial, TIMBER_FAMILY)
    );
    assert_eq!(
        at(22.4, -80.0, 1857, Tier::Village),
        (Style::Colonial, TIMBER_FAMILY)
    );
    // Salvador colonial in stone from 1540; the Xingu's villages their own to the present.
    assert_eq!(
        at(-12.97, -38.5, 1776, Tier::Village),
        (Style::Colonial, STONE_FAMILY)
    );
    assert_eq!(
        at(-11.0, -53.0, 2026, Tier::Village),
        (Style::Ring, FOREST_FAMILY)
    );
    assert_eq!(at(10.49, -66.88, 1857, Tier::Village).0, Style::Colonial);
    // A Jamaican village: timber under shingles and thatch in 1857, iron and concrete by
    // 2026; no courtyard blocks before the concrete.
    let mut site = a_site(Tier::Village, 9, 60, false);
    site.centre = geo_to_render(latlon_to_geo(18.2, -77.4));
    site.style = Style::Colonial;
    let count = |l: &Layout, form, material| {
        l.buildings
            .iter()
            .filter(|b| b.form == form && b.material == material)
            .count()
    };
    let at = |year| regional_layout(&site, YearsBp::of_year(year));
    let l1857 = at(1857);
    assert_eq!(count(&l1857, FORM_COURTYARD_HOUSE, MATERIAL_MONUMENT), 0);
    assert_eq!(count(&l1857, FORM_SHELTER, MATERIAL_BAKED_BRICK), 0);
    assert!(count(&l1857, FORM_SHELTER, MATERIAL_REED) > 20);
    assert!(count(&l1857, FORM_SHELTER, MATERIAL_MUD_BRICK) > 10);
    let l2026 = at(2026);
    assert!(count(&l2026, FORM_SHELTER, MATERIAL_BAKED_BRICK) > 20);
    assert!(count(&l2026, FORM_COURTYARD_HOUSE, MATERIAL_MONUMENT) > 10);
}

/// A region paints its far built ground as garden-suburb lawn only where its city has garden
/// suburbs (`footprint::garden_suburb_region`): thin post-war Western metros, not Karachi, and
/// not before 1955 (not at the 1950 stop).
#[test]
fn only_thin_post_war_metros_paint_garden_suburbs_to_the_horizon() {
    for (name, lat, lon, year, garden) in [
        ("Houston", 29.785, -95.740, 2026.0, true),
        ("Atlanta", 33.935, -84.360, 1991.0, true),
        ("London", 51.400, 0.015, 2026.0, true),
        ("Karachi", 24.900, 67.080, 2026.0, false),
        ("Bangkok", 13.750, 100.500, 1991.0, false),
        ("Nairobi", -1.286, 36.820, 1991.0, false),
        ("Johannesburg", -26.200, 28.040, 1991.0, true),
        ("Houston", 29.785, -95.740, 1929.0, false),
        ("Houston", 29.785, -95.740, 1950.0, false),
    ] {
        let age = YearsBp(f64::from(crate::deep_time::PRESENT_YEAR_CE) - year);
        let g = grid_at_age(
            dir(lat, lon),
            BiomeClass::TemperateBroadleaf,
            0,
            |_| 20.0,
            age,
        );
        assert_eq!(
            footprint::garden_suburb_region(&g),
            garden,
            "{name} in {year}"
        );
    }
}

#[test]
fn partial_district_emits_only_built_cell_runs() {
    use super::city::fabric::{District, Surface};
    // Build a 2x2 block in the north-west corner (cols 0..2, rows 0..2) plus a single cell (4, 4).
    let mask = (1u32 << 0) | (1 << 1) | (1 << 5) | (1 << 6) | (1 << 24);
    let d = District {
        mask,
        core: 100,
        cell_m: 100.0,
        turn: 0.0,
        per_ha: 50.0,
        main: Surface::Garden,
        lanes: Surface::Garden,
        temple: None,
        bazaars: 0,
        port: false,
        carthage: false,
        atlas: None,
        play: None,
        hospital: None,
        school: None,
        worship: None,
        station: None,
        water_tower: false,
        homesteads: false,
        compact: false,
        town: None,
    };
    let mut site = a_site(Tier::Town, 5, 0, false);
    site.style = Style::Modern;
    site.centre = dir(-6.346, 107.326);
    site.origin = SiteOrigin::Fabric(d);
    let frame = crate::region::frame::RegionFrame {
        center: site.centre,
    };
    let basis = frame.basis();
    let carry = super::field::SiteCarry::new(&basis, &site).unwrap();
    let mut field = super::field::SettlementField::default();
    field.add_district(&basis, &carry, &site, d);
    assert_eq!(
        field.paved().len(),
        2,
        "2x2 block merges to 1 rect plus (4,4)"
    );
    let has_paved = |x: f64, z: f64| {
        field.paved().iter().any(|(r, _)| {
            let [lx, lz] = r.to_local(x, z);
            lx.abs() <= r.half[0] && lz.abs() <= r.half[1]
        })
    };
    // Built cells inside: (-150, -150) and (+200, +200).
    assert!(has_paved(-150.0, -150.0));
    assert!(has_paved(200.0, 200.0));
    // Unbuilt north-east corner (+200, -200) must not be paved.
    assert!(!has_paved(200.0, -200.0));
}

#[test]
fn lima_uses_pre_colonial_style_at_1526_and_colonial_stone_by_1600() {
    let here = latlon_to_geo(-12.0464, -77.0428);
    let style_1526 = style_at(here, YearsBp::of_year(1526), Tier::Town);
    assert_eq!(style_1526, Style::Plaza);
    let style_1600 = style_at(here, YearsBp::of_year(1600), Tier::Town);
    assert_eq!(style_1600, Style::Colonial);
    assert_eq!(
        coverage::family_at(here, YearsBp::of_year(1600), Tier::Town, style_1600),
        "mediterranean-stone"
    );
}

#[test]
fn lutyens_new_delhi_is_modern_while_shahjahanabad_stays_medina() {
    let style = |lat: f64, lon: f64, year: f64| {
        styles::style_at(latlon_to_geo(lat, lon), YearsBp::of_date(year), Tier::Town)
    };
    assert_eq!(style(28.614, 77.210, 1929.0), Style::Modern);
    assert_eq!(style(28.614, 77.210, 1950.0), Style::Modern);
    assert_eq!(style(28.655, 77.235, 1929.0), Style::Medina);
    assert_eq!(style(28.655, 77.235, 1950.0), Style::Medina);
}

#[test]
fn a_spit_has_sea_across_the_land_from_the_near_bank() {
    let mut g = plain();
    for field in [&mut g.inner, &mut g.apron] {
        field.water_level_m_mut().fill(0.);
    }
    reshape(&mut g, |x, _| (10. - 0.01 * x.abs()) as f32);
    assert!(sites::sea_on_both_sides(&g, 750., 0.));
    reshape(&mut g, |x, _| (10. - 0.01 * x) as f32);
    assert!(!sites::sea_on_both_sides(&g, 750., 0.));
}

/// `plain`'s ground at 0 m with a river 24 m wide along the line `x = 0` (or `z = 0`, `turned`),
/// its water `depth_m` deep there and dry ground beside it.
fn river_through(turned: bool, depth_m: f32) -> RegionGrid {
    let mut g = plain();
    reshape(&mut g, |_, _| 0.0);
    for f in [&mut g.inner, &mut g.apron] {
        for row in 0..f.res() {
            for col in 0..f.res() {
                let (x, z) = f.local_of(row, col);
                let i = (row * f.res() + col) as usize;
                let across = if turned { z } else { x };
                if across.abs() < 3.0 * TEXEL_M {
                    let ribbon = (12.0 - across.abs()) as f32;
                    f.river_mut()[i] =
                        crate::region::grid::encode_river(ribbon, 0.0, 0.5, across as f32);
                    f.water_level_m_mut()[i] = depth_m;
                }
            }
        }
    }
    g
}

/// A river washes over the ground inside its banks where it stands over it, and nowhere else,
/// however high its water beside the bank.
#[test]
fn a_river_washes_over_its_channel_only() {
    let over = |depth_m: f32, x: f64| sites::washes_over(&river_through(false, depth_m), x, 50.0);
    assert!(over(2.0, 0.0) && over(2.0, 11.5) && over(2.0, -11.5));
    assert!(!over(2.0, 12.5) && !over(2.0, -12.5) && !over(2.0, 300.0));
    assert!(over(0.06, 0.0));
    assert!(!over(0.04, 0.0) && !over(0.0, 0.0) && !over(-1.0, 0.0));
}

/// A path loses the stretches that cross water, even a river far narrower than the stretch, and
/// keeps its others in unbroken runs, however little of it a step looks at.
#[test]
fn a_path_loses_only_the_stretches_that_cross_water() {
    let lu = farmed(400.0);
    let site = Site {
        centre: centre(),
        ..a_site(Tier::Village, 5, 1, false)
    };
    let paths: [&[[f64; 2]]; 7] = [
        // Over the river and on, turning on the far side.
        &[
            [-300., 0.],
            [-100., 0.],
            [90., 0.],
            [300., 0.],
            [300., 400.],
        ],
        // Straight over.
        &[[-200., -150.], [210., 130.]],
        // Over it twice.
        &[
            [-400., 40.],
            [-40., 50.],
            [60., 90.],
            [260., 500.],
            [70., 520.],
            [-50., 560.],
        ],
        // Along the bank.
        &[[20., -500.], [20., 500.]],
        // Out of the water.
        &[[0., 0.], [50., 0.], [90., 30.]],
        // Into it.
        &[[-500., -90.], [-90., -90.], [-90., 70.], [5., 70.]],
        // A single point is no path.
        &[[200., 200.]],
    ];
    let want: [&[&[usize]]; 7] = [
        &[&[0, 1], &[2, 3, 4]],
        &[],
        &[&[0, 1], &[2, 3, 4]],
        &[&[0, 1]],
        &[&[1, 2]],
        &[&[0, 1, 2]],
        &[],
    ];
    for turned in [false, true] {
        let g = river_through(turned, 2.0);
        let across = |p: [f64; 2]| if turned { [p[1], p[0]] } else { p };
        let laid: Vec<Path> = paths
            .iter()
            .enumerate()
            .map(|(k, p)| Path {
                points: p.iter().map(|&p| across(p)).collect(),
                width_m: 1.0 + k as f64,
            })
            .collect();
        let kept: Vec<Path> = laid
            .iter()
            .zip(want)
            .flat_map(|(p, runs)| {
                runs.iter().map(|run| Path {
                    points: run.iter().map(|&i| p.points[i]).collect(),
                    width_m: p.width_m,
                })
            })
            .collect();
        for n in [1, 7, 30, usize::MAX] {
            let mut fit = WaterFit::new(
                &site,
                Layout {
                    paths: laid.clone(),
                    ..Layout::default()
                },
            );
            let fitted = (0..10_000)
                .find_map(|_| fit.step(&inputs(&g, &lu, &[]), n))
                .expect("it ends")
                .expect("no house to lose");
            assert_eq!(fitted.paths, kept, "turned {turned}, {n} a step");
        }
    }
}

/// A street village's plots: each house's front stands the setback off its street, the houses
/// of a side a frontage apart and those across half a frontage along, its path runs from its
/// door to the street's middle, and the street runs a frontage past the plots at each end.
#[test]
fn a_street_villages_houses_front_its_street() {
    const FRONTAGE_M: f64 = 14.0;
    const FRONT_M: f64 = 5.0;
    let mut streets = 0;
    for seed in 0..60 {
        for n in [2u32, 9, 12, 28] {
            let l = layout(&Site {
                style: Style::Medieval,
                farming: false,
                ..a_site(Tier::Hamlet, seed, n, false)
            });
            let street = l.paths.last().unwrap();
            // A green village has its lane; a street village a spur for each house and its street.
            if l.paths.len() != n as usize + 1 || l.paths.iter().any(|p| p.points.len() > 2) {
                continue;
            }
            streets += 1;
            let [a, b] = [street.points[0], street.points[1]];
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            let along = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            let uv = |p: [f64; 2]| {
                [
                    p[0] * along[0] + p[1] * along[1],
                    p[1] * along[0] - p[0] * along[1],
                ]
            };
            let per_side = f64::from(n.div_ceil(2));
            assert!((len - (per_side + 2.0) * FRONTAGE_M).abs() < 1e-6, "{len}");
            assert!((uv(a)[0] + len / 2.0).abs() < 1e-6 && uv(a)[1].abs() < 1e-6);
            let mut sides = [Vec::new(), Vec::new()];
            for (k, house) in l.buildings.iter().enumerate() {
                let f = house.footprint;
                let [u, v] = uv(f.centre);
                assert!((v.abs() - f.half[1] - FRONT_M).abs() < 1e-6, "{f:?}");
                assert!((3.4..=4.6).contains(&f.half[0]), "{f:?}");
                assert!(
                    (11.0 * 0.85 / 2.0..=11.0 * 1.15 / 2.0).contains(&f.half[1]),
                    "{f:?}"
                );
                let turned = (f.yaw.sin() * along[0] + f.yaw.cos() * along[1]).abs();
                assert!(turned < 1e-6, "{f:?} turned off its street");
                sides[usize::from(v > 0.0)].push(u);
                let [door, middle] = [uv(l.paths[k].points[0]), uv(l.paths[k].points[1])];
                assert!((door[0] - u).abs() < 1e-6 && (middle[0] - u).abs() < 1e-6);
                assert!((door[1] - v.signum() * FRONT_M).abs() < 1e-6);
                assert!(middle[1].abs() < 1e-6);
            }
            for side in &mut sides {
                side.sort_by(f64::total_cmp);
                for w in side.windows(2) {
                    assert!((w[1] - w[0] - FRONTAGE_M).abs() < 1e-6, "{side:?}");
                }
            }
            let apart = (sides[0][0] - sides[1][0]).abs();
            assert!((apart - FRONTAGE_M / 2.0).abs() < 1e-6, "{sides:?}");
            if n.is_multiple_of(2) {
                let mean = sides.iter().flatten().sum::<f64>() / f64::from(n);
                assert!(mean.abs() < 1e-6, "{sides:?}");
            }
        }
    }
    assert!(streets >= 40, "{streets}");
}

/// Longhouse villages of both kinds are long, low, thatched sheds: the open ones all near the
/// north-west, the palisaded ones each turned its own way, with a plot empty here and there.
#[test]
fn longhouse_villages_build_long_thatched_houses() {
    let mut yaws = Vec::new();
    for seed in 0..12 {
        for (style, n, height, half) in [
            (Style::Longhouses, 30, 5.0..=7.0, 17.0 * 0.5..=17.0 * 0.85),
            (Style::Stockade, 12, 5.5..=7.0, 24.0 * 0.45..=24.0 * 0.95),
        ] {
            let l = layout(&Site {
                style,
                ..a_site(Tier::Village, seed, n, false)
            });
            let houses: Vec<_> = l
                .buildings
                .iter()
                .filter(|b| b.form != layout::FORM_PALISADE)
                .collect();
            assert_eq!(houses.len(), n as usize, "{style:?}");
            let mut turns: Vec<f64> = Vec::new();
            for b in houses {
                assert_eq!(b.form, FORM_SHELTER, "{style:?}");
                assert_eq!(b.material, layout::MATERIAL_REED, "{style:?}");
                assert!(
                    height.contains(&f64::from(b.height_m)),
                    "{style:?}: {}",
                    b.height_m
                );
                assert!(half.contains(&b.footprint.half[0]), "{style:?}: {b:?}");
                turns.push(b.footprint.yaw);
            }
            turns.sort_by(f64::total_cmp);
            let spread = turns[turns.len() - 1] - turns[0];
            if style == Style::Longhouses {
                let off = (turns[0] - 0.75 * std::f64::consts::PI).abs();
                assert!(off <= 0.3 + 1e-9 && spread < 1e-9, "{turns:?}");
            } else {
                assert!(spread > 0.05, "{turns:?}");
            }
            yaws.push(turns[0]);
        }
    }
    yaws.dedup();
    assert!(yaws.len() > 12);
}

/// The gazetteer's bins give every site whose ground may reach `reach` of a point, across the
/// date line and beside the poles too, without going through the whole table.
#[test]
fn the_sites_near_a_point_are_all_found() {
    let sites = documented::shipped_sites();
    let angle = |a: GeoDir, b: GeoDir| a.0.dot(b.0).clamp(-1.0, 1.0).acos() * 6_371_000.0;
    let mut found = 0;
    for (lat, lon) in [
        (41.9, 12.5),
        (31.3, 45.6),
        (37.0, 0.02),
        (30.0, 31.0),
        (52.0, -0.1),
        (-13.5, -72.0),
        (66.0, 179.9),
        (64.0, -179.9),
        (89.0, 40.0),
        (-89.5, 0.0),
    ] {
        let here = latlon_to_geo(lat, lon);
        for reach in [0.0, 5_000.0, 160_000.0, 600_000.0] {
            let near: std::collections::HashSet<usize> =
                documented::nearby_indices(sites, here, reach).collect();
            for (k, s) in sites.iter().enumerate() {
                let d = angle(here, s.centre) - s.radius_m() * std::f64::consts::SQRT_2;
                if d <= reach {
                    assert!(near.contains(&k), "{lat} {lon} {reach}: {}", s.name);
                    found += 1;
                }
            }
            if lat.abs() < 60.0 && reach <= 160_000.0 {
                assert!(near.len() * 4 < sites.len(), "{lat} {lon}: {}", near.len());
            }
        }
    }
    assert!(found > 1_000, "{found}");
}

/// A footprint carried into a region's frame and back into its site's is the same footprint.
#[test]
fn a_footprint_carries_to_the_region_and_back() {
    let basis = plain().spec.frame().basis();
    let site = Site {
        centre: basis.local_to_dir(120_000.0, -90_000.0),
        ..a_site(Tier::Village, 5, 1, false)
    };
    let carry = field::SiteCarry::new(&basis, &site).unwrap();
    assert!(carry.turn.abs() > 1e-3);
    let b = Building {
        footprint: OrientedRect {
            centre: [140.0, -60.0],
            half: [9.0, 4.0],
            yaw: 0.8,
        },
        height_m: 5.0,
        form: FORM_HOUSE,
        material: layout::MATERIAL_REED,
    };
    let there = carry.building(&basis, &b).unwrap();
    let back = carry.local_footprint(&basis, &there.footprint).unwrap();
    assert!((back.yaw - 0.8).abs() < 1e-9, "{back:?}");
    assert!((back.centre[0] - 140.0).hypot(back.centre[1] + 60.0) < 1e-3);
    assert_eq!(back.half, b.footprint.half);
}

/// A Harappan citadel stands across the open strip west of the lower town and a little north of
/// its middle, and the whole plan is centred on its site.
#[test]
fn a_citadel_stands_north_of_its_towns_middle() {
    let site = Site {
        setting: Setting::OPEN,
        ..a_site(Tier::Town, 11, 3_600, true)
    };
    let l = harappan::city(&site, 3_600);
    let mound = l
        .buildings
        .iter()
        .find(|b| b.form == layout::FORM_MOUND)
        .unwrap();
    let mut boxes = [[[f64::MAX; 2], [f64::MIN; 2]]; 2];
    for b in &l.buildings {
        let town = b.form != layout::FORM_MOUND && !harappan::stands_on(mound, b);
        for [x, z] in b.footprint.corners() {
            // In the plan's axes: the mound's.
            let (s, c) = mound.footprint.yaw.sin_cos();
            let p = [x * c - z * s, x * s + z * c];
            let [lo, hi] = &mut boxes[usize::from(!town)];
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    }
    let [[tlo, thi], [clo, chi]] = boxes;
    assert!((tlo[0] - chi[0] - 160.0).abs() < 1e-6, "{chi:?} {tlo:?}");
    let north = (tlo[1] + thi[1]) / 2.0 - (clo[1] + chi[1]) / 2.0;
    assert!((north - 0.12 * (thi[1] - tlo[1])).abs() < 1e-6, "{north}");
    for k in 0..2 {
        let middle = tlo[k].min(clo[k]) + thi[k].max(chi[k]);
        assert!(middle.abs() < 1e-6, "{middle}");
    }
}

/// Every recorded city at every stop reaches a rule for its plan and one for its houses. "No rule"
/// is its own answer ([`styles::style_rule_at`], [`coverage::row_rule`]): it used to read as the
/// Indus grid and the foragers' camps, which drew Dhaka as Harappa.
#[test]
fn every_recorded_city_has_a_rule() {
    let mut wrong = Vec::new();
    let mut seen = 0;
    for stop in crate::deep_time::StopCatalog::shipped().stops() {
        for c in super::recorded::shipped_cities() {
            if c.people_at(stop.age).is_none() {
                continue;
            }
            seen += 1;
            let plan = styles::style_rule_at(c.centre, stop.age, Tier::Town);
            let row = coverage::row_rule(c.centre, stop.age);
            if plan.is_none() || row.is_none_or(|f| f == "camps") {
                let year = stop.age.calendar_year();
                wrong.push(format!("{} {year:.0} {plan:?} {row:?}", c.name));
            }
        }
    }
    assert!(seen > 10_000, "{seen}");
    assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
}

/// The empires' borders and the chronology agree on who held each recorded city at each stop:
/// where a city's own culture names an empire that has borders, the borders give no other.
#[test]
fn no_city_reads_two_empires_at_once() {
    // Babur ruled Kabul as a Timurid until he took Delhi, in the year of the 1526 stop.
    const SAME: &[(&str, &str)] = &[("Mughals", "Timurid")];
    let empires = [
        "Ottoman",
        "Seljuk",
        "Mughal",
        "Safavid",
        "Timurid",
        "Mamluk",
        "Delhi Sultanate",
        "Abbasid",
        "Fatimid",
        "Byzantine",
    ];
    let (chron, regions) = (Chronology::shipped(), Regions::shipped());
    let mut wrong = Vec::new();
    let mut seen = 0;
    for stop in crate::deep_time::StopCatalog::shipped().stops() {
        let year = 2026. - stop.age.0;
        if !(600. ..1900.).contains(&year) {
            continue;
        }
        for c in super::recorded::shipped_cities() {
            if c.people_at(stop.age).is_none_or(|p| p < 10_000.0) {
                continue;
            }
            let year = crate::deep_time::YearCe(year);
            let Some((holder, _)) = crate::culture::empires::holder(c.lon_deg, c.lat_deg, year)
            else {
                continue;
            };
            let first = crate::culture::culture_at(chron, regions, c.centre, stop.age)
                .first()
                .map(|a| chron.get(a.civilization).name.as_str());
            let Some(first) = first else { continue };
            seen += 1;
            if empires.iter().any(|&e| first.contains(e) && e != holder)
                && !SAME.contains(&(first, holder))
            {
                wrong.push(format!("{} {}: {first}, {holder}", c.name, year.0));
            }
        }
    }
    assert!(seen > 300, "{seen}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Towns the chronology names no plan for, and ones past every region's outline.
#[test]
fn the_dated_defaults_and_the_nearest_region_place_towns() {
    let at =
        |lat, lon, year: i32| style_at(latlon_to_geo(lat, lon), YearsBp::of_year(year), Tier::Town);
    // Madras, Lahore and Colombo in 1950, Calicut under the Raj; Gwalior's hills in 500 BCE.
    for (lat, lon) in [(13.09, 80.28), (31.55, 74.34), (6.93, 79.84)] {
        assert_eq!(at(lat, lon, 1950), Style::Medina, "{lat} {lon}");
        assert_eq!(at(lat, lon, 1991), Style::Metro, "{lat} {lon}");
    }
    assert_eq!(at(11.25, 75.78, 1929), Style::Medina);
    assert_eq!(at(26.22, 78.18, -500), Style::Tell);
    // Tainan as the Dutch, the Qing and today's Taiwan built it.
    assert_eq!(at(22.99, 120.2, 1655), Style::Kampong);
    assert_eq!(at(22.99, 120.2, 1776), Style::Wards);
    assert_eq!(at(22.99, 120.2, 2026), Style::Metro);
    // Livorno and Patras, past Europe's outline.
    assert_eq!(at(43.55, 10.31, 1776), Style::Medieval);
    assert_eq!(at(38.25, 21.73, 1929), Style::Modern);
    // Alexandria, Antioch and Quebec.
    assert_eq!(at(31.2, 29.91, 26), Style::Hippodamian);
    assert_eq!(at(36.2, 36.16, 26), Style::Hippodamian);
    assert_eq!(at(46.81, -71.21, 1776), Style::Colonial);
    // Majorca, Odense, Las Palmas and Port Louis in 1857, and the houses of Palma.
    assert_eq!(at(39.57, 2.65, 1450), Style::Medieval);
    assert_eq!(at(55.4, 10.39, 1857), Style::Modern);
    assert_eq!(at(28.15, -15.42, 1857), Style::Modern);
    assert_eq!(at(-20.16, 57.5, 1857), Style::Colonial);
    let family = |lat, lon| {
        let age = YearsBp::of_year(1450);
        coverage::family_at(latlon_to_geo(lat, lon), age, Tier::Town, Style::Medieval)
    };
    assert_eq!(family(39.57, 2.65), family(39.47, -0.38), "as Valencia's");
    assert_ne!(family(39.57, 2.65), "camps");
}

mod friaries;
mod modelled_buildings;
