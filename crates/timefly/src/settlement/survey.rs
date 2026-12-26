//! Stream building and road packs intersecting a settlement tile. Placement and planting read
//! the same roof triangles the renderer uses, including the gaps around courtyard wings.
use std::{
    collections::{HashMap, HashSet},
    io,
};

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    ecs::system::SystemParam,
    math::DVec2,
    prelude::*,
};

use super::tiles::{SettlementSource, SettlementTileKey};
use crate::scene::RoadDecks;
use timefly_core::deep_time::YearCe;
use timefly_landmarks::geometry::Builder;
pub(super) use timefly_settlement::survey::*;

/// A survey pack as a Bevy asset: [`timefly_settlement::survey::Pack`], loaded by [`Loader`].
#[derive(Asset, TypePath)]
pub(super) struct Pack(pub(super) timefly_settlement::survey::Pack);

#[derive(Default, TypePath)]
pub(super) struct Loader;
impl AssetLoader for Loader {
    type Asset = Pack;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        context: &mut LoadContext<'_>,
    ) -> io::Result<Pack> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        timefly_settlement::survey::Pack::parse_named(&bytes, &context.path().to_string()).map(Pack)
    }
    fn extensions(&self) -> &[&str] {
        &["ohb", "rds", "sds", "glf"]
    }
}

#[derive(Default)]
pub(super) struct PackCache {
    generation: Option<u64>,
    tiles: HashMap<SettlementTileKey, Vec<(Layer, usize)>>,
    handles: HashMap<(Layer, usize), crate::asset_retry::SceneryLoad<Pack>>,
}

impl PackCache {
    /// Drops loaded handles not needed by any currently active/pending tile, while keeping
    /// omitted sentinels until their tiles are evicted by `retain`.
    pub(super) fn release_idle(
        &mut self,
        active: &[(SettlementTileKey, super::tiles::TileDetail)],
    ) {
        let mut needed_bundles = HashSet::new();
        for &(key, detail) in active {
            if let Some(ids) = self.tiles.get(&key) {
                for &(layer, i) in ids {
                    if layer == Layer::ModernStreetDetails && !detail.street() {
                        continue;
                    }
                    needed_bundles.insert((layer, i / FRAMES_PER_PACK));
                }
            }
        }
        self.handles
            .retain(|bundle, load| load.is_omitted() || needed_bundles.contains(bundle));
    }
}

#[derive(SystemParam)]
pub(super) struct SurveyPacks<'w, 's> {
    assets: Option<Res<'w, Assets<Pack>>>,
    server: Option<Res<'w, AssetServer>>,
    clock: Res<'w, crate::clock::LoadClock>,
    cache: Local<'s, PackCache>,
}

impl SurveyPacks<'_, '_> {
    pub fn clear(&mut self) {
        *self.cache = default();
    }
    pub fn release_idle(&mut self, active: &[(SettlementTileKey, super::tiles::TileDetail)]) {
        self.cache.release_idle(active);
    }
    pub fn retain(&mut self, generation: u64, keys: &HashSet<SettlementTileKey>) {
        if self.cache.generation != Some(generation) {
            *self.cache = PackCache {
                generation: Some(generation),
                ..default()
            };
        } else if self.cache.tiles.keys().any(|k| !keys.contains(k)) {
            self.cache.tiles.retain(|k, _| keys.contains(k));
            let keep: HashSet<_> = self
                .cache
                .tiles
                .values()
                .flatten()
                .map(|&(layer, i)| (layer, i / FRAMES_PER_PACK))
                .collect();
            self.cache.handles.retain(|i, _| keep.contains(i));
        }
    }

    /// Everything a tile reads to be placed here, once its packs are in.
    pub fn for_tile(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        detail: super::tiles::TileDetail,
    ) -> Option<Inputs> {
        let mut inputs = self.frames_for(source, key, detail)?;
        inputs.complete(source, key);
        Some(inputs)
    }

    /// The survey frames a tile reads, once their packs are in.
    pub fn frames_for(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        detail: super::tiles::TileDetail,
    ) -> Option<Inputs> {
        let (Some(server), Some(assets)) = (&self.server, &self.assets) else {
            return Some(Inputs::default());
        };
        let (lat, lon, dy, year) = neighbourhood(source, key);
        let cache = &mut *self.cache;
        let ids = cache
            .tiles
            .entry(key)
            .or_insert_with(|| needed(source, key));
        let read =
            |&&(layer, _): &&(Layer, usize)| layer != Layer::ModernStreetDetails || detail.street();
        let mut waiting = false;
        for &(layer, i) in ids.iter().filter(read) {
            let bundle = i / FRAMES_PER_PACK;
            let handle = cache.handles.entry((layer, bundle)).or_insert_with(|| {
                crate::asset_retry::SceneryLoad::new(
                    server.load(pack_path(layer, bundle)),
                    self.clock.elapsed_s,
                )
            });
            waiting |= !handle.settled(server, assets, self.clock.elapsed_s);
        }
        if waiting {
            return None;
        }
        let mut inputs = Inputs::default();
        for &(layer, i) in ids.iter().filter(read) {
            let handle = &cache.handles[&(layer, i / FRAMES_PER_PACK)];
            if let Some(pack) = handle.get(assets) {
                take_frames(&mut inputs, layer, i, &pack.0, (lat, lon, dy, year));
            }
        }
        Some(inputs)
    }
}

/// Where a layer's pack `bundle` is served from.
fn pack_path(layer: Layer, bundle: usize) -> String {
    let prefix = if cfg!(target_arch = "wasm32") {
        layer.web_prefix()
    } else {
        ""
    };
    format!(
        "{prefix}{}/{bundle}.{}",
        layer.directory(),
        layer.extension()
    )
}

/// The frames of `pack` a tile reads: every frame covering the tile for roads and mapped
/// buildings, otherwise the one frame `i` names.
fn take_frames(
    inputs: &mut Inputs,
    layer: Layer,
    i: usize,
    pack: &timefly_settlement::survey::Pack,
    at: (f64, f64, f64, YearCe),
) {
    if layer.covering() {
        take_covering(inputs, layer, pack, at);
    } else if let Some(frame) = pack.0.get(i % FRAMES_PER_PACK) {
        inputs.frames.push((layer, frame.clone()));
    }
}

fn take_covering(
    inputs: &mut Inputs,
    layer: Layer,
    pack: &timefly_settlement::survey::Pack,
    (lat, lon, dy, year): (f64, f64, f64, YearCe),
) {
    // Today's streets serve earlier stops too, but their frames are dated at the Present.
    let year = if layer == Layer::ModernRoads {
        year.max(YearCe::PRESENT)
    } else {
        year
    };
    let covers = |b| timefly_core::settlement::city::survey::frame_covers(&b, lat, lon, dy, year);
    for frame in pack.0.iter().filter(|f| f.bounds.is_some_and(covers)) {
        if layer == Layer::ModernBuildings {
            inputs.modern.push(frame.clone());
        } else {
            inputs.frames.push((layer, frame.clone()));
        }
    }
}

/// Keep only the low-altitude neighbourhood resident on the GPU. Chunks share materials,
/// follow their settlement tile on recentres, and disappear with it on a snapshot change.
pub(super) const GROUND_ROAD_DEPTH_BIAS: f32 = 200.0;

fn ground_road_material(colour: [u8; 3]) -> StandardMaterial {
    StandardMaterial {
        depth_bias: GROUND_ROAD_DEPTH_BIAS,
        ..crate::landmarks::material(colour)
    }
}

#[derive(Default)]
pub(super) struct Drawn {
    chunks: HashMap<(Entity, i32, i32), Entity>,
    materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    road_materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    solid_materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    roof_texture: Option<Handle<Image>>,
    concrete: Option<Handle<StandardMaterial>>,
}

/// A subtle neutral membrane/gravel speckle texture so flat OHM solid roofs do not render as
/// untextured matte slabs.
fn roof_membrane_texture() -> Image {
    use crate::textures::{
        TEXTURE_PX, colour_mip, fbm, hash3, mip_chain, rgba_layer, texture_array, unit,
    };
    use bevy::render::render_resource::TextureFormat;
    let pixels = rgba_layer(|x, y| {
        let u = (x as f32 + 0.5) / TEXTURE_PX as f32;
        let v = (y as f32 + 0.5) / TEXTURE_PX as f32;
        let grain = unit(hash3(x, y, 107));
        let patch = fbm(u, v, 5, 5, 3, 211);
        let shade = (224.0 + 26.0 * (patch - 0.5) + 18.0 * (grain - 0.5)).clamp(190.0, 255.0);
        let b = shade as u8;
        [b, b, b, 255]
    });
    texture_array(
        &[mip_chain(&pixels, colour_mip)],
        TextureFormat::Rgba8UnormSrgb,
    )
}

fn solid_mesh(builder: &Builder) -> Mesh {
    const REPEAT_M: f32 = 12.0;
    let mesh = builder.mesh();
    let vectors = |attr| mesh.attribute(attr).unwrap().as_float3().unwrap();
    let uv: Vec<_> = vectors(Mesh::ATTRIBUTE_POSITION)
        .iter()
        .zip(vectors(Mesh::ATTRIBUTE_NORMAL))
        .map(|(&[x, y, z], &[nx, ny, nz])| {
            if ny.abs() > 0.7 {
                [x / REPEAT_M, z / REPEAT_M]
            } else {
                let across = if nx.abs() > nz.abs() { z } else { x };
                [across / REPEAT_M, -y / REPEAT_M]
            }
        })
        .collect();
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

#[derive(Component)]
pub(super) struct SurveyChunk;

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn draw(
    mut commands: Commands,
    mut transforms: Query<&mut Transform, With<SurveyChunk>>,
    terrain: Option<Res<crate::terrain::TerrainScene>>,
    tiles: Res<super::SettlementTiles>,
    view: Option<Res<crate::scene::PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    assets: Option<Res<super::SettlementAssets>>,
    mut drawn: Local<Drawn>,
) {
    let (Some(view), Some(assets)) = (view, assets) else {
        drawn.chunks.clear();
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue = Vec::new();
    for (key, tile) in tiles.shown() {
        if key.distance_m(eye) > MESH_RANGE_M + CHUNK_M / 2. {
            continue;
        }
        for (&(cx, cz), solids) in tile.layout.survey.chunks.iter() {
            let origin = DVec2::new(f64::from(cx), f64::from(cz)) * CHUNK_M;
            let dist = eye.distance(origin + CHUNK_M / 2.);
            if dist > MESH_RANGE_M {
                continue;
            }
            let id = (tile.entity, cx, cz);
            wanted.insert(id);
            // Curvature follows the eye. Keeping the drop from first sight
            // can bury a surface road by 80 cm after the camera flies in.
            let y = -timefly_core::terrain::curvature_drop_m(dist) as f32;
            if let Some(&entity) = drawn.chunks.get(&id) {
                if let Ok(mut transform) = transforms.get_mut(entity)
                    && transform.translation.y != y
                {
                    transform.translation.y = y;
                }
            } else {
                queue.push((dist, id, origin, DVec2::from(key.rect().min_m), solids));
            }
        }
    }
    drawn.chunks.retain(|id, entity| {
        if wanted.contains(id) {
            true
        } else {
            commands.entity(*entity).try_despawn();
            false
        }
    });
    queue.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (dist, id, origin, tile_origin, solids) in queue.into_iter().take(3) {
        let mut road_colours = HashMap::new();
        for road in &solids.roads {
            road.draw(origin, &mut road_colours);
        }
        let mut colours = HashMap::new();
        let mut obstacles = Vec::new();
        let mut concrete = Builder::default();
        let supports: Vec<_> = solids
            .freeways
            .iter()
            .filter_map(|span| span.draw(origin, &mut colours, &mut concrete, &mut obstacles))
            .collect();
        let mut shore = Builder::default();
        for face in &solids.surfaces {
            face.draw(origin, &mut colours, &mut shore);
        }
        let mut facades = Facades::default();
        let mut solid_colours = HashMap::new();
        for solid in &solids.buildings {
            solid.draw(origin, &mut solid_colours, &mut facades, &mut obstacles)
        }
        let offset = origin - tile_origin;
        let chunk = commands
            .spawn((
                SurveyChunk,
                Transform::from_xyz(
                    offset.x as f32,
                    -timefly_core::terrain::curvature_drop_m(dist) as f32,
                    offset.y as f32,
                ),
                Visibility::Inherited,
                ChildOf(id.0),
            ))
            .id();
        let roads = solids
            .roads
            .iter()
            .map(|r| r.corners)
            .chain(solids.freeways.iter().map(|r| r.corners));
        if let Some(decks) = RoadDecks::new(roads.collect()) {
            commands.entity(chunk).insert(decks);
        }
        if !obstacles.is_empty() {
            commands
                .entity(chunk)
                .insert(crate::scene::obstacles::SurveyObstacles::new(obstacles));
        }
        if !shore.is_empty()
            && let Some(scene) = terrain.as_deref()
        {
            commands.spawn((
                Mesh3d(meshes.add(shore.mesh())),
                MeshMaterial3d(scene.material.clone()),
                bevy::mesh::MeshTag::new(crate::terrain::SURVEY_SHORE_TAG),
                bevy::camera::visibility::RenderLayers::layer(crate::scene::TERRAIN_LAYER),
                // The land overlay must not cast its raised inland edge onto the terrain.
                bevy::light::NotShadowCaster,
                ChildOf(chunk),
            ));
        }
        for (kit, walls) in facades {
            let Some(mesh) = walls.finish() else {
                continue;
            };
            let metro = || super::kits::shipped_kits().kits.for_family("metro");
            let kit = kit.unwrap_or_else(metro);
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(assets.material(kit).clone()),
                bevy::camera::visibility::RenderLayers::layer(crate::scene::TERRAIN_LAYER),
                ChildOf(chunk),
            ));
        }
        for (colour, builder) in road_colours {
            let material = drawn
                .road_materials
                .entry(colour)
                .or_insert_with(|| materials.add(ground_road_material(colour)));
            commands.spawn((
                Mesh3d(meshes.add(builder.mesh())),
                MeshMaterial3d(material.clone()),
                bevy::camera::visibility::RenderLayers::layer(crate::scene::TERRAIN_LAYER),
                ChildOf(chunk),
            ));
        }
        for (colour, builder) in colours {
            let material = drawn
                .materials
                .entry(colour)
                .or_insert_with(|| materials.add(crate::landmarks::material(colour)));
            commands.spawn((
                Mesh3d(meshes.add(builder.mesh())),
                MeshMaterial3d(material.clone()),
                bevy::camera::visibility::RenderLayers::layer(crate::scene::TERRAIN_LAYER),
                ChildOf(chunk),
            ));
        }
        if !solid_colours.is_empty() {
            let tex = drawn
                .roof_texture
                .get_or_insert_with(|| images.add(roof_membrane_texture()))
                .clone();
            for (colour, builder) in solid_colours {
                let material = drawn.solid_materials.entry(colour).or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color_texture: Some(tex.clone()),
                        perceptual_roughness: 0.94,
                        ..crate::landmarks::material(colour)
                    })
                });
                commands.spawn((
                    Mesh3d(meshes.add(solid_mesh(&builder))),
                    MeshMaterial3d(material.clone()),
                    bevy::camera::visibility::RenderLayers::layer(crate::scene::TERRAIN_LAYER),
                    ChildOf(chunk),
                ));
            }
        }
        if !concrete.is_empty() {
            let material = drawn.concrete.get_or_insert_with(|| {
                materials.add(super::roads::concrete::material(&mut images))
            });
            commands.spawn((
                Mesh3d(meshes.add(super::roads::concrete::mesh(&concrete))),
                MeshMaterial3d(material.clone()),
                bevy::camera::visibility::RenderLayers::layer(crate::scene::TERRAIN_LAYER),
                ChildOf(chunk),
            ));
            if !supports.is_empty() {
                commands
                    .entity(chunk)
                    .insert(super::roads::columns::Columns::new(
                        origin,
                        supports,
                        material.clone(),
                    ));
            }
        }
        drawn.chunks.insert(id, chunk);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_road_material_uses_positive_integer_depth_bias() {
        let m = ground_road_material([84, 84, 84]);
        assert!(m.depth_bias >= 1.0 && m.depth_bias.fract() == 0.0);
    }

    #[test]
    fn roof_membrane_texture_matches_mip_chain_dimensions() {
        use crate::textures::{TEXTURE_PX, layer_bytes, mip_levels};
        let image = roof_membrane_texture();
        assert_eq!(image.texture_descriptor.size.width, TEXTURE_PX);
        assert_eq!(image.texture_descriptor.size.height, TEXTURE_PX);
        assert_eq!(image.texture_descriptor.mip_level_count, mip_levels());
        assert_eq!(image.data.as_ref().unwrap().len(), layer_bytes());
    }

    #[test]
    fn release_idle_drops_loaded_handles_but_keeps_omitted_sentinels() {
        use super::super::tiles::TileDetail;
        use bevy::asset::Handle;

        let tile = SettlementTileKey { ix: 0, iz: 0 };
        let roads_bundle = (Layer::ModernRoads, 0);
        let streets_bundle = (Layer::ModernStreetDetails, 0);
        let omitted_bundle = (Layer::ModernBuildings, 1);

        let mut cache = PackCache::default();
        cache.tiles.insert(
            tile,
            vec![
                (Layer::ModernRoads, 0),
                (Layer::ModernStreetDetails, 0),
                (Layer::ModernBuildings, FRAMES_PER_PACK),
            ],
        );
        let dummy_handle = || Handle::<Pack>::default();
        cache.handles.insert(
            roads_bundle,
            crate::asset_retry::SceneryLoad::new(dummy_handle(), 0.0),
        );
        cache.handles.insert(
            streets_bundle,
            crate::asset_retry::SceneryLoad::new(dummy_handle(), 0.0),
        );
        // Mark omitted by creating a handle then settling it against a missing asset past timeout.
        let mut omitted = crate::asset_retry::SceneryLoad::new(dummy_handle(), 0.0);
        let mut app = App::new();
        app.add_plugins(bevy::asset::AssetPlugin::default())
            .init_asset::<Pack>();
        let server = app.world().resource::<AssetServer>();
        let assets = app.world().resource::<Assets<Pack>>();
        assert!(omitted.settled(server, assets, 10_000.0));
        assert!(omitted.is_omitted());
        cache.handles.insert(omitted_bundle, omitted);

        // When active at Chunks detail, ModernRoads stays, ModernStreetDetails drops, omitted stays.
        cache.release_idle(&[(tile, TileDetail::Chunks)]);
        assert!(cache.handles.contains_key(&roads_bundle));
        assert!(!cache.handles.contains_key(&streets_bundle));
        assert!(cache.handles.contains_key(&omitted_bundle));

        // When no tiles are active, all loaded handles drop; omitted sentinel stays until eviction.
        cache.release_idle(&[]);
        assert!(!cache.handles.contains_key(&roads_bundle));
        assert!(cache.handles.contains_key(&omitted_bundle));
    }
}
