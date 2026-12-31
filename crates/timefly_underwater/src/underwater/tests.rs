use std::sync::Arc;

use bevy::asset::AssetPlugin;
use bevy::math::DVec2;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::dive::Dive;
use timefly_core::geo::RenderDir;
use timefly_core::region::biome::{BiomeClass, VegetationEra, vegetation_era};
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::water::{Column, Water};

use super::*;
use crate::scene::{REGION_SUN_COLOR, REGION_SUN_LUX};
use crate::sky::sky_params;
use crate::water::DrawnWater;

const WGSL: &str = include_str!("../../../timefly/assets/shaders/underwater.wesl");

fn at_depth(kind: Water, depth_m: f64) -> WaterHere {
    let column = Column {
        bed_m: -60.0,
        level_m: 0.0,
    };
    WaterHere::new(column, kind, -depth_m)
}

const STILL: Current = Current {
    flow_mps: Vec2::ZERO,
    carried_m: DVec2::ZERO,
};

fn luminance(c: Vec3) -> f32 {
    c.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

fn era_and_biome() -> (VegetationEra, BiomeClass) {
    (vegetation_era(YearsBp(0.0)), BiomeClass::TemperateBroadleaf)
}

#[test]
fn the_water_darkens_and_takes_its_own_hue_with_depth() {
    let mut last = f32::MAX;
    for depth in [0.0, 2.0, 10.0, 25.0, 50.0] {
        let water = at_depth(Water::Sea, depth);
        let (fog, ambient) = water_look(&water, &STILL);
        let seen = luminance(Vec3::from_array(
            fog.color.to_linear().to_f32_array_no_alpha(),
        ));
        assert!(seen < last, "{depth}: {seen}");
        last = seen;
        assert!(ambient.brightness > 0.0);
    }
    let light = |depth| light_in(&at_depth(Water::Sea, depth)).0;
    // Red goes first.
    assert!(light(50.0).x < 0.3 * light(50.0).z);
    assert!(light(0.0).x > 0.6 * light(0.0).z);
    let (_, deep) = water_look(&at_depth(Water::Sea, 50.0), &STILL);
    let (_, shallow) = water_look(&at_depth(Water::Sea, 0.0), &STILL);
    assert!(deep.brightness < 0.4 * shallow.brightness);
}

/// The painterly materials never shade a surface below a share of the full sun's light: that share
/// has to follow the daylight down, or the deepest bed glows.
#[test]
fn the_shade_floors_sink_with_the_daylight() {
    let shader = include_str!("../../../timefly/assets/shaders/daylight.wesl");
    assert!(shader.contains("select(1.0, -fog.directional_light_exponent, under_water())"));
    let mut last = 1.0;
    for depth in [0.5, 5.0, 20.0, 50.0] {
        let share = -water_look(&at_depth(Water::Sea, depth), &STILL)
            .0
            .directional_light_exponent;
        assert!(share > 0.0 && share < last, "{depth}: {share}");
        last = share;
    }
    // The air's fog has a real exponent, so nothing changes there.
    let (era, biome) = era_and_biome();
    for night in [0.0, 1.0] {
        let (fog, _) = camera_look(era, biome, night);
        assert!(fog.directional_light_exponent > 0.0);
    }
    // Every material with a floor asks.
    for material in [
        include_str!("../../../timefly/assets/shaders/ground.wesl"),
        include_str!("../../../timefly/assets/shaders/scatter.wesl"),
        include_str!("../../../timefly/assets/shaders/plants.wesl"),
        include_str!("../../../timefly/assets/shaders/coat.wesl"),
        include_str!("../../../timefly/assets/shaders/people.wesl"),
        include_str!("../../../timefly/assets/shaders/settlement.wesl"),
        include_str!("../../../timefly/assets/shaders/landmark_surface.wesl"),
    ] {
        assert!(material.contains(" * daylight_share()"));
    }
}

#[test]
fn a_silty_river_hides_what_a_clear_sea_shows() {
    let reach = |water: &WaterHere| match falloff(water) {
        FogFalloff::ExponentialSquared { density } => 1.0 / density,
        other => panic!("{other:?}"),
    };
    let river = reach(&at_depth(
        Water::River {
            half_width_m: 200.0,
        },
        2.0,
    ));
    let sea = reach(&at_depth(Water::Sea, 2.0));
    assert!(river < 0.3 * sea, "{river} {sea}");
    // The disc's rim is lost in the clearest water, and within 2 degrees of the horizon from the
    // deepest dive.
    assert!(SURFACE_RADIUS_M > 3.0 * sea);
    assert!((MAX_DEPTH_M as f32 / SURFACE_RADIUS_M).atan().to_degrees() < 2.0);
}

#[test]
fn the_backdrop_is_the_fogs_and_brightens_overhead() {
    let (era, biome) = era_and_biome();
    let water = at_depth(Water::Lake, 4.0);
    let dome = backdrop(&water, sky_params(era, biome));
    let (fog, _) = water_look(&water, &STILL);
    let fog = Vec3::from_array(fog.color.to_linear().to_f32_array_no_alpha());
    for (part, glow) in [(dome.zenith, UP_GLOW), (dome.horizon, 1.0), (dome.fog, 1.0)] {
        assert!(
            part.truncate().abs_diff_eq(fog * glow, 1e-6),
            "{part} {fog}"
        );
    }
    assert_eq!(
        (dome.horizon.w, dome.fog.w),
        (0.0, 0.0),
        "no glow of the sun's"
    );
    assert_eq!(dome.zenith.w, glow_from(&water));
    assert!(WGSL.contains(&format!("const UP_GLOW: f32 = {UP_GLOW};")));
    assert_eq!((dome.sun.w, dome.sun_color), (0.0, Vec4::ZERO));
}

/// A hull or a pier too far off to see has the fog's one colour up to the surface, so the water
/// behind it must have that colour as well.
#[test]
fn nothing_past_the_murks_reach_stands_out_against_the_water() {
    for (kind, depth_m) in [(Water::Sea, 3.0), (Water::Lake, 1.0), (Water::Lake, 5.0)] {
        let water = at_depth(kind, depth_m);
        let waterline = water.depth_m.atan2(water.murk.sight_m).sin() as f32;
        assert!(glow_from(&water) >= waterline, "{kind:?}");
        assert!(glow_from(&water) < waterline + 0.1, "{kind:?}");
    }
    // It still brightens overhead in the deep, and the sky in the air from the horizon up.
    assert!(glow_from(&at_depth(Water::Sea, MAX_DEPTH_M)) < 0.7);
    let (era, biome) = era_and_biome();
    assert_eq!(sky_params(era, biome).zenith.w, 0.0);
    assert!(WGSL.contains("(dir.y - under.eye.w) / (1.0 - under.eye.w)"));
    assert!(
        include_str!("../../../timefly/assets/shaders/sky.wesl").contains("dip + sky.zenith.w")
    );
}

#[test]
fn the_shader_gets_the_eye_wrapped_and_the_surface_above_it() {
    let (era, biome) = era_and_biome();
    let air = sky_params(era, biome);
    let water = at_depth(Water::Sea, 3.0);
    let eye = DVec3::new(-120_000.25, -3.0, 77_777.5);
    let p = under_params(UnderwaterPart::Specks, &water, &STILL, eye, &air);
    assert_eq!(p.state.x, 1.0);
    assert_eq!(p.state.y, SPECK_BOX_M);
    for (wrapped, whole) in p.eye.truncate().to_array().iter().zip(eye.to_array()) {
        assert!((0.0..EYE_WRAP_M as f32).contains(wrapped));
        // A whole number of boxes away, so the specks stay where they are.
        let boxes = (whole - f64::from(*wrapped)) / f64::from(SPECK_BOX_M);
        assert!((boxes - boxes.round()).abs() < 1e-3, "{boxes}");
    }
    let s = under_params(UnderwaterPart::Surface, &water, &STILL, eye, &air);
    assert_eq!(s.state.x, 0.0);
    assert!((s.state.z + 0.03).abs() < 1e-6 && f64::from(s.state.z) > eye.y);
}

/// A river carries all that shows in the water past the nymph, by the same way and as far.
#[test]
fn a_river_carries_the_water_past_the_eye() {
    let (era, biome) = era_and_biome();
    let air = sky_params(era, biome);
    let water = at_depth(Water::River { half_width_m: 9.0 }, 1.0);
    let river = Current {
        flow_mps: Vec2::new(6.0, -1.0),
        carried_m: DVec2::new(40.0, 7.0),
    };
    let eye = DVec3::new(1_000.0, -1.0, 500.0);
    for part in [
        UnderwaterPart::Surface,
        UnderwaterPart::Specks,
        UnderwaterPart::Bubbles,
    ] {
        let p = under_params(part, &water, &river, eye, &air);
        assert_eq!((p.eye.x, p.eye.z), (960.0, 493.0));
        assert_eq!(p.flow, Vec4::new(6.0, -1.0, 1.0, BUBBLES_DOWN_M as f32));
        // Every box fits whole into the eye's wrap.
        assert_eq!(EYE_WRAP_M % f64::from(p.state.y), 0.0);
    }
    let (fog, _) = water_look(&water, &river);
    let told = fog.directional_light_color.to_linear();
    assert_eq!((told.green, told.blue, told.alpha), (40.0, 7.0, 0.0));
    let shader = include_str!("../../../timefly/assets/shaders/daylight.wesl");
    assert!(shader.contains("fog.directional_light_color.gb, under_water()"));
    assert_eq!(
        water_look(&water, &STILL)
            .0
            .directional_light_color
            .to_linear()
            .green,
        0.0
    );
}

#[test]
fn the_specks_fill_their_box_evenly() {
    let mesh = specks_mesh(SPECKS);
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions");
    };
    assert_eq!(at.len(), 4 * SPECKS);
    let mut octants = [0usize; 8];
    for p in at.iter().step_by(4) {
        assert!(p.iter().all(|v| (0.0..1.0).contains(v)));
        let octant = (0..3)
            .filter(|&k| p[k] >= 0.5)
            .map(|k| 1 << k)
            .sum::<usize>();
        octants[octant] += 1;
    }
    let even = SPECKS / 8;
    assert!(
        octants.iter().all(|&n| n.abs_diff(even) < even / 4),
        "{octants:?}"
    );
}

/// Straight up lies the sky, and past 48.6 degrees off it the surface is a mirror: the shader's
/// index of refraction says so.
#[test]
fn the_window_in_the_surface_is_snells() {
    assert!(WGSL.contains("const WATER_INDEX: f32 = 1.33;"));
    let edge = (1.0f32 / 1.33).asin().to_degrees();
    assert!((48.0..49.2).contains(&edge));
    assert!(WGSL.contains("WATER_INDEX * WATER_INDEX * (1.0 - cos_in * cos_in)"));
}

fn region() -> Arc<RegionGrid> {
    let field = |size_m| {
        let ground = vec![-30.0; 81];
        let mut field = Field::dry(9, size_m, ground, vec![[0; 4]; 81]);
        field.water_level_m_mut().fill(0.0);
        field
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 9,
            apron_res: 9,
            ..RegionSpec::new(RenderDir(bevy::math::DVec3::Y), YearsBp(0.0), 1)
        },
        inner: field(REGION_SIZE_M),
        apron: field(APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

/// The region's camera, sun, dome and water, with this module's systems.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<SkyMaterial>()
        .init_asset::<crate::water::WaterMaterial>()
        .init_asset::<UnderwaterMaterial>()
        .init_asset::<submerged::SubmergedMaterial>()
        .init_asset::<crate::landmarks::surface::SurfaceMaterial>()
        .init_asset::<StandardMaterial>()
        .init_asset::<drowned::DrownedMaterial>()
        .init_resource::<DiveState>();
    add_underwater_systems(&mut app);
    let (era, biome) = era_and_biome();
    let world = app.world_mut();
    world.spawn((
        RegionCamera,
        Transform::from_xyz(0.0, -4.0, 0.0),
        camera_look(era, biome, 0.0),
    ));
    world.spawn((
        TerrainSun,
        DirectionalLight {
            illuminance: REGION_SUN_LUX,
            color: REGION_SUN_COLOR,
            ..default()
        },
    ));
    let entity = world.spawn(Visibility::Inherited).id();
    let grid = region();
    let material = world
        .resource_mut::<Assets<SkyMaterial>>()
        .add(SkyMaterial {
            params: sky_params(era, biome),
            night: default(),
        });
    let dome = world.spawn_empty().id();
    world.insert_resource(RegionSky {
        grid: grid.clone(),
        night: 0.0,
        dome,
        material,
        era,
        biome,
    });
    world.insert_resource(RegionWater {
        grid,
        drawn: Some(DrawnWater {
            entity,
            material: Handle::default(),
            shoals: Handle::default(),
        }),
    });
    app.update();
    app
}

/// What the player sees change: the fog's colour, the ambient brightness, the sun, the dome,
/// whether the water from above shows, and how many of this module's parts do.
fn look(app: &mut App) -> (Vec4, f32, f32, SkyParams, bool, usize) {
    let world = app.world_mut();
    let (fog, ambient) = world
        .query_filtered::<(&DistanceFog, &AmbientLight), With<RegionCamera>>()
        .single(world)
        .unwrap();
    let (fog, ambient) = (fog.color.to_linear().to_vec4(), ambient.brightness);
    let sun = world
        .query::<&DirectionalLight>()
        .single(world)
        .unwrap()
        .illuminance;
    let sky = world.resource::<RegionSky>().material.clone();
    let dome = world
        .resource::<Assets<SkyMaterial>>()
        .get(&sky)
        .unwrap()
        .params;
    let water = world
        .resource::<RegionWater>()
        .drawn
        .as_ref()
        .unwrap()
        .entity;
    let shown = *world.get::<Visibility>(water).unwrap() != Visibility::Hidden;
    let parts = world
        .query_filtered::<&Visibility, With<UnderwaterScene>>()
        .iter(world)
        .filter(|v| **v != Visibility::Hidden)
        .count();
    (fog, ambient, sun, dome, shown, parts)
}

#[test]
fn going_under_floods_the_view_and_coming_up_puts_the_air_back() {
    let mut app = app();
    let air = look(&mut app);
    assert!(air.4 && air.5 == 0);
    for _ in 0..2 {
        for depth in [2.0, 20.0] {
            let water = at_depth(Water::Sea, depth);
            *app.world_mut().resource_mut::<DiveState>() = DiveState {
                dive: Dive::Under { held_s: 0.0 },
                water: Some(water),
                ..default()
            };
            app.update();
            app.update();
            let under = look(&mut app);
            assert_eq!((under.4, under.5), (false, 2));
            // Dimmed once from the air's, not again each frame.
            assert!((under.2 - REGION_SUN_LUX * water.daylight()).abs() < 1e-2);
            assert_eq!(under.3, backdrop(&water, air.3));
        }
        *app.world_mut().resource_mut::<DiveState>() = DiveState::default();
        app.update();
        app.update();
        assert_eq!(look(&mut app), air);
    }
}

/// The bed's stones are laid round the nymph a few tiles a frame, follow it, and are gone in the
/// air; the ground's paint is told what the bed is made of for as long.
#[test]
fn the_bed_is_laid_round_the_nymph() {
    use crate::application::flight::FlyState;
    use crate::application::view::DrawnRegion;
    use timefly_core::terrain::LodSettings;

    let mut app = app();
    let world = app.world_mut();
    let camera = world.spawn_empty().id();
    world.insert_resource(DrawnRegion {
        grid: region(),
        camera,
        settings: LodSettings::region(),
        holds_cloud: false,
    });
    let swim_to = |app: &mut App, x: f64, y: f64| {
        let world = app.world_mut();
        world.insert_resource(FlyState {
            pos_m: DVec3::new(x, y, 40.0),
            ..default()
        });
        *world.resource_mut::<DiveState>() = DiveState {
            dive: Dive::Under { held_s: 0.0 },
            water: Some(at_depth(Water::Sea, -y)),
            ..default()
        };
    };
    let tiles = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&bed::StoneTile>().iter(world).count()
    };
    swim_to(&mut app, 12.0, -28.0);
    app.update();
    let first = tiles(&mut app);
    assert!((1..=6).contains(&first), "{first}");
    assert!(app.world().resource::<BedHere>().0.is_some());
    for _ in 0..40 {
        app.update();
    }
    let all = tiles(&mut app);
    assert!(all > 40, "{all}");
    // They follow the nymph rather than pile up behind it.
    swim_to(&mut app, 52.0, -28.0);
    for _ in 0..40 {
        app.update();
    }
    assert!(tiles(&mut app).abs_diff(all) < 12);
    // Far above the bed there is nothing to see, and nothing in the air.
    swim_to(&mut app, 52.0, -1.0);
    app.world_mut().resource_mut::<DiveState>().water = Some(WaterHere {
        murk: timefly_core::water::Murk {
            sight_m: 5.0,
            colour: [0.1; 3],
        },
        ..at_depth(Water::Sea, 1.0)
    });
    app.update();
    app.update();
    assert_eq!(tiles(&mut app), 0);
    *app.world_mut().resource_mut::<DiveState>() = DiveState::default();
    app.update();
    assert_eq!(app.world().resource::<BedHere>().0, None);
}

/// The river the nymph sees run past is the one that carries it, and none does in the air.
#[test]
fn the_river_round_the_nymph_is_the_one_that_carries_it() {
    use crate::application::dive::RiverFlow;
    use crate::application::flight::FlyState;
    use crate::application::view::DrawnRegion;
    use timefly_core::region::grid::encode_river;
    use timefly_core::terrain::LodSettings;

    let mut grid = region();
    let fields = Arc::get_mut(&mut grid).unwrap();
    for field in [&mut fields.inner, &mut fields.apron] {
        field.river_mut().fill(encode_river(60.0, 3.0, 1.0, 0.0));
    }
    let mut app = app();
    let world = app.world_mut();
    let camera = world.spawn_empty().id();
    world.insert_resource(DrawnRegion {
        grid,
        camera,
        settings: LodSettings::region(),
        holds_cloud: false,
    });
    world.insert_resource(FlyState {
        pos_m: DVec3::new(0.0, -5.0, 0.0),
        ..default()
    });
    *world.resource_mut::<DiveState>() = DiveState {
        dive: Dive::Under { held_s: 0.0 },
        water: Some(at_depth(Water::River { half_width_m: 50.0 }, 5.0)),
        ..default()
    };
    app.update();
    let world = app.world_mut();
    let carries = world.resource::<RiverFlow>().0;
    // Region +z is south.
    assert!(carries.abs_diff_eq(Vec2::new(3.0, -1.0), 0.01), "{carries}");
    assert_eq!(carries, world.resource::<Current>().flow_mps);
    *world.resource_mut::<DiveState>() = DiveState::default();
    app.update();
    assert_eq!(app.world().resource::<RiverFlow>().0, Vec2::ZERO);
}

/// `bed.wesl` and `daylight.wesl` keep to the core's rules and the region's sun.
#[test]
fn the_bed_shader_mirrors_the_rules() {
    use timefly_core::water::bed::{PATCH_SHIFT, ROCK_SLOPE_FROM, ROCK_SLOPE_TO};
    let bed = include_str!("../../../timefly/assets/shaders/bed.wesl");
    for line in [
        format!("const ROCK_SLOPE_FROM: f32 = {ROCK_SLOPE_FROM};"),
        format!("const ROCK_SLOPE_TO: f32 = {ROCK_SLOPE_TO};"),
        format!("const PATCH_SHIFT: f32 = {PATCH_SHIFT};"),
    ] {
        assert!(bed.contains(&line), "{line}");
    }
    let sun = REGION_SUN_DIRECTION.normalize();
    let level = Vec2::new(sun.x, sun.z) / 1.33;
    let lean = level / (1.0 - level.length_squared()).sqrt();
    let daylight = include_str!("../../../timefly/assets/shaders/daylight.wesl");
    let line = format!(
        "const SUN_LEAN: vec2<f32> = vec2<f32>({:.3}, {:.3});",
        lean.x, lean.y
    );
    assert!(daylight.contains(&line), "{line}");
}
