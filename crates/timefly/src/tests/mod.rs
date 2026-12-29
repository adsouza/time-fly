//! Cross-plugin unit tests that exercise multiple Split B crates together (`timefly_shell`,
//! `timefly_settlement_scene`, `timefly_ui`, `timefly_plants`, `timefly_underwater`,
//! `timefly_bench`, and `timefly`'s own `wildlife`/`primary_window`).

mod audio_manifest;
mod flight_input_ui;
mod fly_hud;
mod navigation_ui;
mod settlement_plants;
mod ui_fonts;

use std::sync::Arc;

use bevy::material::MaterialProperties;
use bevy::math::DVec2;
use bevy::pbr::{Material, PreparedMaterial};
use bevy::prelude::*;
use bevy::render::erased_render_asset::ErasedRenderAssets;

use crate::args::{parse_launch_args, parse_query_args};
use crate::fly_camera::FlyState;
use crate::plants::PlantMaterial;
use crate::plants::obstacles::add_obstacle_systems;
use crate::render_origin::RenderOrigin;
use crate::scene::drawn_once::leave_the_prepass;
use crate::scene::obstacles::mobile::{Body, Bounds, Mobile, TrackOrigin};
use crate::textures::{
    GENERATED_TEXTURE_BUDGET_BYTES, Natural, layer_bytes, natural_texture_array, wood,
};
use crate::ui::credits::CREDITS_TEXT;

#[test]
fn painting_cc_by_authors_are_credited() {
    #[derive(serde::Deserialize)]
    struct Ledger {
        paintings: Vec<Entry>,
    }
    #[derive(serde::Deserialize)]
    struct Entry {
        author: String,
        licence: String,
    }
    let ledger = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/landmarks/paintings.json");
    let ledger: Ledger = serde_json::from_str(&std::fs::read_to_string(ledger).unwrap()).unwrap();
    for e in &ledger.paintings {
        if e.licence.starts_with("CC-BY") {
            assert!(
                CREDITS_TEXT.contains(&e.author),
                "{} is not credited",
                e.author
            );
        }
    }
}

#[test]
fn gpu_frame_line_reports_unavailable_without_samples() {
    assert_eq!(
        crate::bench::gpu_frame_line("Indus tributaries", &[], false),
        "gpu time: unavailable"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn bench_flags_disable_vsync_on_native() {
    use bevy::window::PresentMode;
    for flag in ["--journey-bench", "--low-flight-bench", "--region-bench"] {
        let parsed = parse_launch_args([flag.to_string()]);
        assert_eq!(
            crate::primary_window(&parsed).present_mode,
            PresentMode::AutoNoVsync,
            "{flag}"
        );
    }
    let web = parse_query_args("?region-bench&target-fps=30");
    assert!(web.region_bench);
}

/// Every generated texture, the kit's included, fits the budget with mips.
#[test]
fn all_generated_textures_fit_the_budget() {
    let natural = natural_texture_array();
    assert_eq!(natural.texture_descriptor.mip_level_count, 9);
    assert_eq!(
        natural.texture_descriptor.size.depth_or_array_layers as usize,
        2 * Natural::ALL.len()
    );
    let natural_bytes = natural.data.unwrap().len();
    assert_eq!(natural_bytes, layer_bytes() * 2 * Natural::ALL.len());
    let (colour, normal) = crate::settlement::textures::kit_texture_arrays();
    // The boats' woods and the crocodiles' skin have two layers each.
    let paint_bytes = 2 * layer_bytes() * (wood::Wood::ALL.len() + 1);
    let people_bytes = layer_bytes() * timefly_texgen::people::Surface::ALL.len();
    let home_bytes: usize = timefly_homes::patch::Surface::ALL
        .into_iter()
        .filter_map(timefly_homes::texture::texture)
        .map(|(_, _, texels)| texels.len())
        .sum();
    let total = natural_bytes
        + paint_bytes
        + home_bytes
        + people_bytes
        + colour.data.unwrap().len()
        + normal.data.unwrap().len();
    assert!(total <= GENERATED_TEXTURE_BUDGET_BYTES, "{total}");
}

#[test]
fn plant_material_enables_prepass() {
    assert!(<PlantMaterial as Material>::enable_prepass());
}

#[test]
fn only_standard_materials_leave_the_prepass() {
    let mut world = World::new();
    world.init_resource::<ErasedRenderAssets<PreparedMaterial>>();
    let mut schedule = Schedule::default();
    schedule.add_systems(leave_the_prepass);
    let prepared = || PreparedMaterial {
        binding: default(),
        properties: Arc::new(MaterialProperties {
            prepass_enabled: true,
            shadows_enabled: true,
            ..default()
        }),
    };
    let bird = AssetId::<StandardMaterial>::Uuid {
        uuid: AssetId::<StandardMaterial>::DEFAULT_UUID,
    };
    let tree = AssetId::<PlantMaterial>::Uuid {
        uuid: AssetId::<PlantMaterial>::DEFAULT_UUID,
    };
    let mut boat = Assets::<StandardMaterial>::default();
    let boat = boat.add(StandardMaterial::default()).id();
    // The boat's material is made in a later frame than the others.
    for new in [&[bird.untyped(), tree.untyped()][..], &[boat.untyped()]] {
        for &id in new {
            world
                .resource_mut::<ErasedRenderAssets<PreparedMaterial>>()
                .insert(id, prepared());
        }
        schedule.run(&mut world);
    }
    let materials = world.resource::<ErasedRenderAssets<PreparedMaterial>>();
    for (id, prepass) in [
        (bird.untyped(), false),
        (boat.untyped(), false),
        (tree.untyped(), true),
    ] {
        let properties = &materials.get(id).unwrap().properties;
        assert_eq!(properties.prepass_enabled, prepass);
        assert!(properties.shadows_enabled, "it still casts its shadow");
    }
}

#[test]
fn moving_boxes_follow_scale_rotation_rebasing_visibility_and_unload() {
    let mut app = App::new();
    add_obstacle_systems(&mut app);
    app.insert_resource(FlyState {
        pos_m: bevy::math::DVec3::new(502., 0., 0.),
        ..default()
    });
    let body = Body {
        parts: Arc::from([Bounds {
            centre: Vec3::X,
            half: Vec3::new(3., 1., 1.),
        }]),
        occupant: None,
        previous: None,
    };
    let pose = |x| {
        GlobalTransform::from(
            Transform::from_xyz(x, 0., 0.)
                .with_scale(Vec3::splat(2.))
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        )
    };
    let id = app
        .world_mut()
        .spawn((body, pose(500.), InheritedVisibility::VISIBLE))
        .id();
    let mut time = Time::<Virtual>::default();
    time.advance_by(std::time::Duration::from_millis(200));
    app.insert_resource(time);
    app.update();
    let boxes = |a: &App| a.world().resource::<Mobile>().0.clone();
    assert!(boxes(&app)[0].holds(bevy::math::DVec3::new(500., 0., -7.), 0.1));
    assert!(!boxes(&app)[0].holds(bevy::math::DVec3::new(504., 0., -2.), 0.1));
    app.insert_resource(RenderOrigin {
        origin_m: DVec2::new(500., 0.),
    });
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .advance_by(std::time::Duration::from_millis(10));
    app.world_mut().entity_mut(id).insert(pose(2.));
    app.update();
    assert!((boxes(&app)[0].travel_m() - bevy::math::DVec3::X * 2.).length() < 0.001);
    assert!((boxes(&app)[0].velocity_mps().x - 10.).abs() < 0.001);
    app.world_mut()
        .entity_mut(id)
        .insert(InheritedVisibility::HIDDEN);
    app.update();
    assert!(boxes(&app).is_empty());
    app.world_mut()
        .entity_mut(id)
        .insert((pose(10.), InheritedVisibility::VISIBLE));
    app.update();
    assert_eq!(boxes(&app)[0].travel_m(), bevy::math::DVec3::ZERO);
    app.world_mut()
        .entity_mut(id)
        .get_mut::<Body>()
        .unwrap()
        .assign(bevy::math::DVec3::X);
    app.world_mut().entity_mut(id).insert(pose(-10.));
    app.update();
    assert_eq!(boxes(&app)[0].travel_m(), bevy::math::DVec3::ZERO);
    // The car's fresh local transform wins over a stale global one.
    app.world_mut().entity_mut(id).insert((
        TrackOrigin(DVec2::new(490., 0.)),
        Visibility::Inherited,
        Transform::from_xyz(4., 0., 0.),
    ));
    app.update();
    assert_eq!(boxes(&app)[0].anchor().x, 495.);
    app.world_mut()
        .entity_mut(id)
        .insert(Transform::from_xyz(4.5, 0., 0.));
    app.update();
    assert!((boxes(&app)[0].velocity_mps().x - 50.).abs() < 0.001);
    app.world_mut().entity_mut(id).insert(Visibility::Hidden);
    app.update();
    assert!(boxes(&app).is_empty());
    app.world_mut().despawn(id);
    app.update();
    assert!(boxes(&app).is_empty());
}
