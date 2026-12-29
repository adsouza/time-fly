//! Close-up fruit plants in clearings and fields. A ground tile owns at
//! most one, using the seed and footing of a short ground-cover plant.
mod pumpkin;
mod watermelon;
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
use std::f32::consts::{PI, TAU};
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
use timefly_landmarks::geometry::{Builder, coloured_mesh, oval, taper};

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
        pumpkin: meshes.add(pumpkin::mesh()),
        watermelon: meshes.add(watermelon::mesh()),
        material: materials.add(StandardMaterial {
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.84,
            alpha_mode: crate::scene::FADES,
            ..default()
        }),
    });
}

fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

// A folded blade with a raised midrib, arching from the stem to a pointed tip.
fn blade(b: &mut Builder, base: Vec3, dir: Vec3, reach: f32, rise: f32, droop: f32, width: f32) {
    let side = dir.cross(Vec3::Y);
    let section = |i: usize| {
        let t = i as f32 / 6.;
        let mid = base + dir * (reach * t) + Vec3::Y * (rise * t - droop * t * t);
        let w = width * (0.08 + 0.92 * (PI * t).sin());
        let edge = mid - Vec3::Y * w * 0.34;
        [edge - side * w, mid, edge + side * w]
    };
    let mut prev = section(0);
    for i in 1..=6 {
        let next = section(i);
        b.add(
            &[prev[0], prev[1], prev[2], next[0], next[1], next[2]],
            &[[0, 1, 3], [1, 4, 3], [1, 2, 4], [2, 5, 4]],
        );
        prev = next;
    }
}

fn pineapple() -> Mesh {
    let [mut leaves, mut lime, mut gold, mut rind] = std::array::from_fn(|_| Builder::default());
    taper(&mut leaves, Vec3::ZERO, Vec3::Y * 0.57, 0.048, 0.025);
    for i in 0..24 {
        let f = i as f32 / 24.;
        blade(
            if i % 3 == 0 { &mut lime } else { &mut leaves },
            Vec3::Y * 0.03,
            radial(i as f32 * 2.4),
            0.68 - 0.49 * f,
            0.73 + 0.11 * f,
            0.63 - 0.42 * f,
            0.049,
        );
    }
    let centre = Vec3::Y * 0.696;
    oval(&mut rind, centre, Vec3::new(0.121, 0.182, 0.121));
    // Offset rows of raised golden diamonds around the amber fruit.
    for row in 0..7 {
        let y = (row as f32 - 3.) * 0.044;
        let r = 0.12 * (1. - (y / 0.19).powi(2)).sqrt();
        for i in 0..12 {
            let dir = radial((i as f32 + 0.5 * (row % 2) as f32) * TAU / 12.);
            let c = centre + dir * r + Vec3::Y * y;
            let side = dir.cross(Vec3::Y) * r * 0.255;
            let up = Vec3::Y * 0.039;
            gold.add(
                &[c + dir * 0.015, c + side, c + up, c - side, c - up],
                &[[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 1]],
            );
        }
    }
    for i in 0..13 {
        let f = i as f32 / 13.;
        blade(
            &mut lime,
            Vec3::Y * 0.835,
            radial(i as f32 * 2.4),
            0.145 - 0.12 * f,
            0.19 + 0.17 * f,
            0.085,
            0.027,
        );
    }
    coloured_mesh([
        (leaves, [43, 110, 70]),
        (lime, [123, 169, 48]),
        (gold, [255, 186, 33]),
        (rind, [175, 85, 15]),
    ])
}

fn banana() -> Mesh {
    let [mut leaves, mut lime, mut stem, mut fruit, mut flower] =
        std::array::from_fn(|_| Builder::default());
    let top = Vec3::Y * 1.83;
    taper(&mut stem, Vec3::ZERO, top, 0.135, 0.072);
    for i in 0..9 {
        let dir = radial(i as f32 * 2.4);
        let f = i as f32 / 9.;
        let joint = top + dir * 0.29 + Vec3::Y * (0.06 + f * 0.27);
        taper(&mut lime, top - Vec3::Y * 0.08, joint, 0.037, 0.019);
        blade(
            if i % 3 == 0 { &mut lime } else { &mut leaves },
            joint,
            dir,
            1.38 - 0.91 * f,
            0.92 + f * 0.8,
            1.72 - 1.36 * f,
            0.225,
        );
    }
    let hook = Vec3::new(0.44, 1.91, 0.);
    taper(&mut stem, top, hook, 0.047, 0.029);
    taper(&mut stem, hook, hook - Vec3::Y * 0.87, 0.029, 0.016);
    for row in 0..4 {
        let root = hook - Vec3::Y * (0.26 + row as f32 * 0.126);
        for j in 0..8 {
            let dir = radial(j as f32 * TAU / 8. + row as f32 * 0.38);
            let bend = root + dir * 0.135 - Vec3::Y * 0.029;
            let tip = root + dir * 0.219 + Vec3::Y * 0.072;
            taper(&mut fruit, root + dir * 0.035, bend, 0.022, 0.039);
            taper(&mut fruit, bend, tip, 0.039, 0.016);
            taper(&mut stem, tip, tip + Vec3::Y * 0.017, 0.015, 0.008);
        }
    }
    let bud = hook - Vec3::Y * 0.88;
    oval(&mut flower, bud, Vec3::new(0.077, 0.104, 0.077));
    taper(&mut flower, bud, bud - Vec3::Y * 0.198, 0.077, 0.006);
    coloured_mesh([
        (leaves, [42, 134, 56]),
        (lime, [132, 183, 58]),
        (stem, [113, 117, 41]),
        (fruit, [255, 208, 39]),
        (flower, [160, 39, 80]),
    ])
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fruit_meshes_have_colours_and_finite_geometry() {
        for mesh in [pineapple(), banana()] {
            assert_eq!(
                mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len(),
                mesh.count_vertices()
            );
            let p = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            assert!(p.iter().flatten().all(|c| c.is_finite()));
            assert!(p.iter().any(|v| v[1] > 1.) && p.iter().any(|v| v[1] <= 0.));
        }
    }
}
