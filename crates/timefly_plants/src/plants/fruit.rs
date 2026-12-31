//! Close-up fruit plants in clearings and fields. A ground tile owns at
//! most one, using the seed and footing of a short ground-cover plant.
use super::PlantTiles;
use crate::landmarks::PaddySurface;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::{PlantTileSystems, PlantView};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::{DVec2, DVec3},
    prelude::*,
};
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    region::{biome::BiomeClass, grid::RegionGrid},
    settlement::SettlementField,
    spatial::seed_unit,
    terrain::{blended_water, drawn_ground_m, swash::swash_crest_m},
    vegetation::{
        cultivated::{Fruit, ground_fruit, tree_fruit},
        kinds::SizeClass,
        place::{Plant, class_tile_m, cropland},
    },
};
use timefly_plant_models::ground_fruit::{banana, pineapple, pumpkin, watermelon};

/// A drawn fruit plant and the fruit it shows ([`tree_fruit`] and [`ground_fruit`] decide it).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FruitPlant(pub Fruit);
use Fruit::*;

#[derive(Resource)]
struct Models {
    pineapple: Handle<Mesh>,
    banana: Handle<Mesh>,
    pumpkin: Handle<Mesh>,
    watermelon: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}
#[derive(Component)]
struct Checked;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        attach.after(PlantTileSystems).before(RenderOriginSystems),
    );
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Models {
        pineapple: meshes.add(pineapple()),
        banana: meshes.add(banana()),
        pumpkin: meshes.add(pumpkin()),
        watermelon: meshes.add(watermelon()),
        material: materials.add(StandardMaterial {
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.84,
            alpha_mode: crate::scene::FADES,
            ..default()
        }),
    });
}

/// The farmed ground near a ground tile: the settlements, a village's own fields over it and a
/// rice terrace, the sources [`crops`](super::crops) plants rows from.
struct Farmed<'a> {
    settlements: Option<&'a crate::settlement::SettlementTiles>,
    field: Option<&'a SettlementField>,
    terrace: Option<&'a PaddySurface>,
}

impl Farmed<'_> {
    /// Whether crop rows may grow at `x`, `z`: a regional or surveyed field parcel, a village's
    /// farm field or a rice terrace. Pineapples and bananas keep out of them.
    fn field_at(&self, g: &RegionGrid, x: f64, z: f64) -> bool {
        cropland(g, x, z)
            || g.surveyed_land().crop_field_at(x, z).is_some()
            || self.field.is_some_and(|f| f.cultivated(x, z))
            || self
                .terrace
                .is_some_and(|t| t.height(DVec2::new(x, z)).is_some())
    }
}

fn site(view: &PlantView, p: &Plant, farmed: &Farmed) -> Option<(Fruit, DVec3)> {
    let (x, z) = (p.local_m.x, p.local_m.z);
    let g = &view.grid;
    let (lat, lon) = geo_to_latlon(render_to_geo(g.spec.frame().local_to_dir(x, z)));
    let ground = ground_fruit(g.spec.snapshot, lat, lon, p.biome, p.seed).filter(|_| {
        cropland(g, x, z)
            && !farmed
                .settlements
                .is_some_and(|s| s.mapped_block_excludes_farming(g, DVec2::new(x, z)))
    });
    let kind = if let Some(fruit) = ground {
        fruit
    } else {
        // A pineapple or banana among a field's rows of grain reads as a stray: they grow on
        // open ground and in gardens off the fields.
        let fruit = tree_fruit(g.spec.snapshot, lat, lon, p.biome, p.local_m.y, p.seed)?;
        if farmed.field_at(g, x, z) {
            return None;
        }
        fruit
    };
    let y = drawn_ground_m(g, &view.settings, x, z, 0);
    let w = blended_water(g, x, z);
    if w.ribbon_m >= 0. && (w.level_m >= y || swash_crest_m(g, x, z) > 0.) {
        return None;
    }
    let on_ground = matches!(kind, Pumpkin | Watermelon);
    let (radius, tolerance) = if on_ground { (1., 0.046) } else { (0.5, 0.085) };
    for (dx, dz) in [(radius, 0.), (-radius, 0.), (0., radius), (0., -radius)] {
        if (drawn_ground_m(g, &view.settings, x + dx, z + dz, 0) - y).abs() > tolerance
            || on_ground && swash_crest_m(g, x + dx, z + dz) > 0.
        {
            return None;
        }
    }
    Some((kind, DVec3::new(x, f64::from(y) - 0.018, z)))
}

fn attach(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
    (checked, paddies): (Query<(), With<Checked>>, Query<&PaddySurface>),
    art: Option<Res<Models>>,
) {
    let (Some(v), Some(art)) = (view, art) else {
        return;
    };
    if !v.grid.spec.snapshot.is_recent()
        || v.camera_local_m.y > 1450.
        || !tiles
            .grid()
            .is_some_and(|g| std::sync::Arc::ptr_eq(g, &v.grid))
    {
        return;
    }
    for tile in tiles
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Ground && !checked.contains(t.entity))
    {
        let centre = tile.key.centre();
        let mut picks = tile
            .plants
            .iter()
            .filter(|p| {
                matches!(
                    p.biome,
                    BiomeClass::TropicalRainforest
                        | BiomeClass::MonsoonSavanna
                        | BiomeClass::Mediterranean
                        | BiomeClass::TemperateBroadleaf
                        | BiomeClass::Steppe
                        | BiomeClass::HotDesert
                ) && !p.kind.is_fungus()
                    && p.height_m <= 0.47
                    && (p.local_m.xz() - centre).abs().max_element() < 5.
                    && seed_unit(p.seed, 33) < 0.055
            })
            .peekable();
        if picks.peek().is_none() {
            commands.entity(tile.entity).insert(Checked);
            continue;
        }
        // Wait while a settlement tile that reaches this one is not placed.
        let rect = tile.key.rect();
        let field = match settlements.as_ref().map(|s| s.field_for(rect, &v.grid)) {
            None => None,
            Some(Some(field)) => field,
            Some(None) => continue,
        };
        let farmed = Farmed {
            settlements: settlements.as_deref(),
            field: field.as_deref(),
            terrace: paddies
                .iter()
                .find(|s| s.near(centre, rect.size_m as f32 * 0.5)),
        };
        let mut candidates = picks
            .filter_map(|p| site(&v, p, &farmed).map(|(kind, at)| (p, kind, at)))
            .peekable();
        if candidates.peek().is_none() {
            commands.entity(tile.entity).insert(Checked);
            continue;
        }
        // Wait for the larger tiles before marking this one checked. The
        // three metre inset keeps the trunk search inside the parent tiles.
        let neighbours = |class| {
            tiles.placed().find(|t| {
                t.key.class == class
                    && (t.key.centre() - centre).abs().max_element() < class_tile_m(class) * 0.5
            })
        };
        let (Some(trees), Some(shrubs)) =
            (neighbours(SizeClass::Tree), neighbours(SizeClass::Shrub))
        else {
            continue;
        };
        commands.entity(tile.entity).insert(Checked);
        let Some((p, kind, at)) = candidates.find(|(_, kind, at)| {
            let clearance = if *kind == Pineapple { 0.8 } else { 1.2 };
            trees
                .plants
                .iter()
                .chain(shrubs.plants.iter())
                .all(|other| {
                    let radius = if other.kind.class() == SizeClass::Tree {
                        use timefly_core::vegetation::kinds::plant_variant;
                        let trunk = crate::scene::obstacles::trunk_shares(
                            other.kind,
                            plant_variant(other.seed),
                        )
                        .map_or(0.04, |r| r.0);
                        trunk * other.height_m
                    } else {
                        0.23 * other.height_m
                    };
                    other.local_m.xz().distance_squared(at.xz())
                        >= (clearance + f64::from(radius)).powi(2)
                })
        }) else {
            continue;
        };
        let mesh = match kind {
            Pineapple => &art.pineapple,
            Banana => &art.banana,
            Pumpkin => &art.pumpkin,
            Watermelon => &art.watermelon,
        };
        commands.spawn((
            ChildOf(tile.entity),
            FruitPlant(kind),
            ScatterAnchor { local_m: at },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(art.material.clone()),
            Transform::from_rotation(Quat::from_rotation_y(p.yaw))
                .with_scale(Vec3::splat(0.86 + 0.27 * seed_unit(p.seed, 34) as f32)),
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 14.0..19.0,
                use_aabb: false,
            },
        ));
    }
}
