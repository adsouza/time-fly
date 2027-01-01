//! The fruit of the trees and cacti round the eye, made round. The full meshes reach 150 m, so
//! their fruit has few sides; within some 20 m this draws the kind's close-up mesh
//! (`PlantVariantMeshes::close`) over them, with the plant's own place, tag and material, so it
//! sways with the tree and hides the coarse fruit inside it.

use super::PlantTiles;
use super::material::PlantSurface;
use super::tiles::PlantAssets;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::{PlantTier, PlantTileSystems, PlantView, SUDDEN_LODS, TERRAIN_LAYER, plant_tag};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    light::NotShadowCaster,
    mesh::MeshTag,
    prelude::*,
};
use timefly_core::vegetation::{
    kinds::{SizeClass, plant_variant},
    place::Plant,
};

/// How far (m) from the foot of a plant up to so tall its round fruit is drawn: a tall tree's
/// hang far over its foot. A few steps, as each range is a line in the renderer's table.
const RANGES_M: [(f32, f32); 3] = [(8.0, 20.0), (16.0, 28.0), (f32::MAX, 40.0)];
/// The web draws them out to this share of that.
const WEB_SHARE: f32 = 0.7;
/// They fade in over this much (m).
const FADE_M: f32 = 3.0;
/// They are spawned this far (m) before they show, and kept as far again.
const AHEAD_M: f32 = 2.0;

fn range_m(tier: PlantTier, height_m: f32) -> f32 {
    let step = RANGES_M.iter().find(|r| height_m <= r.0);
    let share = if tier == PlantTier::Web {
        WEB_SHARE
    } else {
        1.0
    };
    share * step.map_or(0.0, |r| r.1)
}

/// The plants of a tile that have a close-up mesh, each with what draws it now. On the tile's own
/// entity, so it goes with the tile.
#[derive(Component)]
struct CloseFruit(Vec<(Plant, Option<Entity>)>);

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (note_tiles, draw)
            .chain()
            .after(PlantTileSystems)
            .before(RenderOriginSystems),
    );
}

/// Finds the fruit plants of the tiles that have come near.
fn note_tiles(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    (tiles, assets): (Res<PlantTiles>, Option<Res<PlantAssets>>),
    noted: Query<(), With<CloseFruit>>,
) {
    let (Some(view), Some(assets)) = (view, assets) else {
        return;
    };
    let reach = f64::from(range_m(PlantTier::current(), f32::MAX) + 2.0 * AHEAD_M);
    let near = tiles.placed().filter(|t| {
        t.shown
            && matches!(t.key.class, SizeClass::Tree | SizeClass::Shrub)
            && t.nearest_m(view.camera_local_m) < reach
            && !noted.contains(t.entity)
    });
    for tile in near {
        let bears = |p: &&Plant| assets.close_mesh(p.kind, plant_variant(p.seed)).is_some();
        let plants = tile.plants.iter().filter(bears).map(|p| (*p, None));
        commands
            .entity(tile.entity)
            .insert(CloseFruit(plants.collect()));
    }
}

/// Draws those round the eye, and stops drawing those left behind.
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    assets: Option<Res<PlantAssets>>,
    mut tiles: Query<(Entity, &mut CloseFruit)>,
) {
    let (Some(view), Some(assets)) = (view, assets) else {
        return;
    };
    for (tile, mut fruit) in &mut tiles {
        for (plant, drawn) in &mut fruit.bypass_change_detection().0 {
            let end = range_m(PlantTier::current(), plant.height_m);
            let off = view.camera_local_m.distance(plant.local_m) as f32 - end;
            match *drawn {
                Some(e) if off > 2.0 * AHEAD_M => {
                    commands.entity(e).despawn();
                    *drawn = None;
                }
                None if off < AHEAD_M => {
                    *drawn = spawn(&mut commands, (tile, plant), &assets, end);
                }
                _ => {}
            }
        }
    }
}

fn spawn(
    commands: &mut Commands,
    (tile, plant): (Entity, &Plant),
    assets: &PlantAssets,
    end_m: f32,
) -> Option<Entity> {
    let mesh = assets.close_mesh(plant.kind, plant_variant(plant.seed))?;
    let material = assets.material(plant.kind.class(), PlantSurface::Solid);
    let fade = if SUDDEN_LODS { 0.0 } else { FADE_M };
    let slot = (
        Name::new("Close fruit"),
        ChildOf(tile),
        ScatterAnchor {
            local_m: plant.local_m,
        },
        Transform::from_rotation(Quat::from_rotation_y(plant.yaw))
            .with_scale(Vec3::splat(plant.height_m)),
        MeshTag::new(plant_tag(plant.biome, plant.era, plant.seed)),
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        NotShadowCaster,
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: end_m - fade..end_m,
            use_aabb: false,
        },
    );
    Some(commands.spawn(slot).id())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plants::meshes::plant_meshes;
    use crate::scene::PlantLod;
    use timefly_core::vegetation::kinds::PlantKind;

    /// Tony, 2026-12-29: "Can the spherical fruit be rounder up close".
    #[test]
    fn every_fruit_tree_and_cactus_has_round_fruit_close_by() {
        use PlantKind::*;
        let bearing = [
            Citrus,
            Pomegranate,
            Persimmon,
            Cacao,
            Jackfruit,
            Durian,
            Apple,
            Pear,
            Peach,
            Mango,
            Papaya,
            PricklyPear,
            DragonFruit,
        ];
        for kind in PlantKind::ALL {
            for lod in [PlantLod::Full, PlantLod::Mid, PlantLod::Low] {
                for plant in plant_meshes(kind, lod) {
                    let want = lod == PlantLod::Full && bearing.contains(&kind);
                    assert_eq!(plant.close.is_some(), want, "{kind:?} {lod:?}");
                    let Some(mesh) = plant.close else { continue };
                    let triangles = mesh.indices().unwrap().len() / 3;
                    assert!((1_000..=7_000).contains(&triangles), "{kind:?} {triangles}");
                }
            }
        }
    }

    #[test]
    fn a_tall_trees_fruit_is_round_from_further_off_and_the_webs_from_nearer() {
        let native = |h| range_m(PlantTier::Native, h);
        assert_eq!([4.0, 12.0, 25.0].map(native), [20.0, 28.0, 40.0]);
        assert!(range_m(PlantTier::Web, 4.0) < native(4.0));
    }

    #[test]
    fn draw_spawns_keeps_and_despawns_close_fruit() {
        use bevy::app::{App, Update};
        use bevy::math::DVec3;
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::biome::BiomeClass;
        use timefly_core::terrain::LodSettings;
        use timefly_core::vegetation::continent::Continent;
        use timefly_core::vegetation::place::fixtures::grid_with;

        let mut app = App::new();
        app.add_systems(Update, draw);
        let plant = Plant {
            kind: PlantKind::Apple,
            local_m: DVec3::ZERO,
            yaw: 0.0,
            height_m: 10.0,
            seed: 7,
            biome: BiomeClass::TemperateBroadleaf,
            era: timefly_core::region::biome::VegetationEra::Modern,
        };
        let tile = app.world_mut().spawn(CloseFruit(vec![(plant, None)])).id();
        // Missing resources -> early return.
        app.update();
        assert!(
            app.world().get::<CloseFruit>(tile).unwrap().0[0]
                .1
                .is_none()
        );

        let grid = std::sync::Arc::new(grid_with(
            geo_to_render(latlon_to_geo(40.0, -74.0)),
            YearsBp(0.0),
            BiomeClass::TemperateBroadleaf,
            Continent::Americas,
            0,
            |_, _| 0.0,
        ));
        let end = range_m(PlantTier::current(), plant.height_m) as f64;
        app.insert_resource(PlantAssets::test_close_assets(
            PlantKind::Apple,
            Handle::default(),
        ));
        app.insert_resource(PlantView {
            grid,
            camera_local_m: DVec3::new(0.0, end + f64::from(AHEAD_M) - 1.0, 0.0),
            heading: bevy::math::DVec2::NEG_Y,
            settings: LodSettings::region(),
        });
        app.update();
        let spawned = app.world().get::<CloseFruit>(tile).unwrap().0[0]
            .1
            .expect("spawned close fruit");
        assert!(app.world().get::<ScatterAnchor>(spawned).is_some());

        // Hysteresis band keeps the entity.
        app.world_mut().resource_mut::<PlantView>().camera_local_m =
            DVec3::new(0.0, end + f64::from(AHEAD_M) * 1.5, 0.0);
        app.update();
        assert_eq!(
            app.world().get::<CloseFruit>(tile).unwrap().0[0].1,
            Some(spawned)
        );

        // Beyond 2 * AHEAD_M despawns and clears the slot.
        app.world_mut().resource_mut::<PlantView>().camera_local_m =
            DVec3::new(0.0, end + f64::from(AHEAD_M) * 2.5, 0.0);
        app.update();
        assert!(
            app.world().get::<CloseFruit>(tile).unwrap().0[0]
                .1
                .is_none()
        );
        assert!(app.world().get_entity(spawned).is_err());
    }
}
