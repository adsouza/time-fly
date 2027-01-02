//! The present-day streets' close detail ([`timefly_settlement::street_detail`]): sidewalks and
//! kerbs, cycle lanes and tracks, crossings, traffic signals, bus stops and signs. The settlement tiles
//! lay the pieces into their survey chunks; this builds a chunk's pieces, one mesh per colour
//! and one for its shopfronts, awnings, signs, bins, mailboxes and hydrants ([`super::shop_paint`]), only while the
//! camera is within [`SPAWN_M`] of it, and drops them past [`KEEP_M`]. Its bicycle racks
//! ([`bike_racks`]) share a mesh a kind.

use std::collections::{HashMap, HashSet};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;

use super::buses::Buses;
use super::darks::Darks;
use super::kiosks::{self, KioskScreens};
use super::livestock::{LivestockAssets, stand_at_trough};
use super::shop_paint::ShopPaint;
use super::subway_stairs::Stairs;
use super::survey::Paint;
use super::tiles::{SettlementTileKey, SettlementTiles, ShownTile};
use crate::landmarks::surface::SurfaceMaterial;
use crate::people::{daylit, head_on};
use crate::scene::{PlantView, PrintedPage, TERRAIN_LAYER};
use crate::terrain::TerrainScene;
use timefly_core::geo::render_to_geo;
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_core::transport::buses::lights::Lights;
use timefly_settlement::buses::Locals;
use timefly_settlement::paving::Laid;
use timefly_settlement::street_detail::bike_racks::{self, RackKind};
use timefly_settlement::street_detail::{
    ALCOVE_DARK, BUILT_PER_FRAME, CYCLE_PAVING, FADE_M, KEEP_M, Piece, SPAWN_M, laid, model,
    shopfront_signs_meshes, signals, transformer_logos, waiters,
};
use timefly_settlement::street_signs::faces::{Lettering, sign_faces};
use timefly_settlement::survey::CHUNK_M;
use timefly_wording::books::Print;
use timefly_wording::street_signs::spoken;

type ChunkId = (Entity, i32, i32);
type Queued<'a> = (f64, ChunkId, DVec2, DVec2, &'a [Piece]);

/// A chunk's entity.
struct Built {
    parent: Entity,
    /// Height (m) that `parent` is raised to so `VisibilityRange` works in high-altitude cities.
    height: f32,
    /// What holds the lamps of its traffic signals, apart as they change with the buses.
    lamps: Option<Entity>,
}

/// The chunks whose pieces are built, by their tile's entity and chunk cell; the materials, by
/// colour.
#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<ChunkId, Built>,
    /// How many changes of the traffic lights the lamps show.
    changes: u64,
    materials: HashMap<[u8; 3], Paint>,
    slab_materials: HashMap<[u8; 3], Paint>,
    paint_materials: HashMap<[u8; 3], Paint>,
    lamp_materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    sign_materials: HashMap<Texture, Handle<StandardMaterial>>,
    print_materials: HashMap<Print, Handle<StandardMaterial>>,
    shops: Option<ShopPaint>,
    /// The meshes of the kinds of rack in view: none is kept once its last rack is gone.
    racks: HashMap<RackKind, AssetId<Mesh>>,
}

const SLAB_DEPTH_BIAS: f32 = super::survey::GROUND_ROAD_DEPTH_BIAS + 100.0;
const PAINT_DEPTH_BIAS: f32 = super::survey::GROUND_ROAD_DEPTH_BIAS + 200.0;

/// Builds the street detail of the survey chunks within [`SPAWN_M`] of the camera (at most
/// [`BUILT_PER_FRAME`] a frame, nearest first) and drops it past [`KEEP_M`].
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    (view, terrain): (Option<Res<PlantView>>, Option<Res<TerrainScene>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut tar: ResMut<Assets<SurfaceMaterial>>,
    mut images: ResMut<Assets<Image>>,
    buses: Res<Buses>,
    livestock: Option<Res<LivestockAssets>>,
    (mut drawn, mut screens): (Local<Drawn>, ResMut<KioskScreens>),
) {
    let Some(view) = view else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue = Vec::new();
    for tile in tiles.shown() {
        sort_tile(tile, eye, &drawn.built, &mut wanted, &mut queue);
    }
    drawn.built.retain(|id, built| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(built.parent).try_despawn();
        }
        keep
    });
    if drawn.built.is_empty() && drawn.sign_materials.len() > 2 {
        drawn.sign_materials.clear();
    }
    if drawn.built.is_empty() && !drawn.print_materials.is_empty() {
        drawn.print_materials.clear();
    }
    let lights = buses.lights();
    drawn.change_lights(
        &mut commands,
        (&tiles, terrain.as_deref()),
        lights,
        &mut meshes,
        &mut materials,
    );
    queue.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, id, origin, tile_origin, pieces) in queue.into_iter().take(BUILT_PER_FRAME) {
        // The horses at its troughs come with it, so it waits for them to load.
        if livestock.is_none() && horses(pieces).next().is_some() {
            continue;
        }
        let stairs = Stairs::of_chunk(terrain.as_deref(), origin, origin + CHUNK_M / 2.);
        let parent = build(
            &mut commands,
            (&mut meshes, &mut materials, &mut tar, &mut images),
            &mut drawn,
            (id, origin, tile_origin, eye, pieces),
            &stairs,
        );
        let standing = stairs.clear(pieces);
        let height = street_height(&standing);
        if let Some(assets) = &livestock {
            stand_horses(&mut commands, assets, parent, origin, height, pieces);
        }
        let middle = origin + CHUNK_M / 2.;
        let middle = DVec3::new(middle.x, height.into(), middle.y);
        kiosks::hang(
            &mut commands,
            &mut screens,
            (&mut meshes, &mut materials),
            (parent, middle.as_vec3(), &standing),
        );
        seat_waiters(
            &mut commands,
            (&mut meshes, &mut materials),
            &mut drawn.print_materials,
            (&view, parent, middle, &standing),
        );
        let lamps = drawn.lamps(
            &mut commands,
            (parent, id, height, &standing),
            lights,
            &mut meshes,
            &mut materials,
        );
        drawn.built.insert(
            id,
            Built {
                parent,
                height,
                lamps,
            },
        );
    }
}

fn corner(id: ChunkId) -> DVec2 {
    DVec2::new(f64::from(id.1), f64::from(id.2)) * CHUNK_M
}

impl Drawn {
    /// Draws anew the lamps of the chunks whose signals changed since the last frame.
    fn change_lights(
        &mut self,
        commands: &mut Commands,
        (tiles, terrain): (&SettlementTiles, Option<&TerrainScene>),
        lights: Option<&Lights>,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let now = lights.map_or(0, |l| l.changes);
        let before = std::mem::replace(&mut self.changes, now);
        if now == before {
            return;
        }
        // Other buses, or none: every lamp goes by them.
        let anew = now < before;
        let changed = |low: DVec2| lights.is_some_and(|l| l.changed(before, low, low + CHUNK_M));
        for tile in tiles.shown().map(|(_, tile)| tile) {
            for (&(cx, cz), chunk) in tile.layout.survey.chunks.iter() {
                let id = (tile.entity, cx, cz);
                let Some(built) = self.built.get(&id) else {
                    continue;
                };
                if built.lamps.is_none() || !(anew || changed(corner(id))) {
                    continue;
                }
                let (parent, height, old) = (built.parent, built.height, built.lamps);
                if let Some(lamps) = old {
                    commands.entity(lamps).try_despawn();
                }
                let stairs = Stairs::of_chunk(terrain, corner(id), corner(id) + CHUNK_M / 2.);
                let pieces = stairs.clear(&chunk.street);
                let of = (parent, id, height, &pieces[..]);
                let lamps = self.lamps(commands, of, lights, meshes, materials);
                self.built.insert(
                    id,
                    Built {
                        parent,
                        height,
                        lamps,
                    },
                );
            }
        }
    }

    /// Draws the lamps of the traffic signals among a chunk's pieces that stand, if any do: as the `lights` the buses
    /// have come to say, and the rest in colours of their own.
    fn lamps(
        &mut self,
        commands: &mut Commands,
        (parent, id, height, pieces): (Entity, ChunkId, f32, &[Piece]),
        lights: Option<&Lights>,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Option<Entity> {
        let shown = |at, way| Some(lights?.about(at)?.light(way));
        let lamps = signals::lamps(pieces, corner(id) + CHUNK_M / 2., shown);
        if lamps.is_empty() {
            return None;
        }
        let holder = (Transform::default(), Visibility::Inherited, ChildOf(parent));
        let holder = commands.spawn(holder).id();
        for (colour, builder) in lamps {
            let material = self
                .lamp_materials
                .entry(colour)
                .or_insert_with(|| materials.add(crate::landmarks::material(colour)));
            commands.spawn((
                // Shift vertices down by `height` (not `holder`'s Transform) so VisibilityRange
                // measures from the raised chunk parent in high-altitude cities.
                Mesh3d(meshes.add(builder.mesh().translated_by(Vec3::Y * -height))),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                VisibilityRange::abrupt(0.0, FADE_M.end),
                ChildOf(holder),
            ));
        }
        Some(holder)
    }
}

/// The horses' places at each trough that has some among `pieces`, and the trough's yaw.
fn horses(pieces: &[Piece]) -> impl Iterator<Item = (&[Vec3], f32)> {
    pieces.iter().filter_map(|piece| match piece {
        Piece::Trough { horses, yaw, .. } if !horses.is_empty() => Some((&horses[..], *yaw)),
        _ => None,
    })
}

/// Stands the horses at the troughs among a chunk's `pieces` under its `parent`, which [`build`]
/// puts at its middle.
fn stand_horses(
    commands: &mut Commands,
    assets: &LivestockAssets,
    parent: Entity,
    origin: DVec2,
    height: f32,
    pieces: &[Piece],
) {
    let centre = origin + CHUNK_M / 2.;
    let centre = Vec3::new(centre.x as f32, height, centre.y as f32);
    for (at, yaw) in horses(pieces) {
        let at = at.iter().map(|p| *p - centre);
        stand_at_trough(commands, assets, parent, at, yaw);
    }
}

/// Seats waiting commuters on the benches of bus shelters among `pieces` under `parent`.
fn seat_waiters(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    print_materials: &mut HashMap<Print, Handle<StandardMaterial>>,
    (view, parent, middle, pieces): (&PlantView, Entity, DVec3, &[Piece]),
) {
    let stops = pieces.iter().filter_map(|piece| match piece {
        Piece::BusStop {
            at,
            facing,
            shelter: true,
            bench: true,
        } => Some((*at, *facing)),
        _ => None,
    });
    let mut stops = stops.peekable();
    if stops.peek().is_none() {
        return;
    }
    let geo = render_to_geo(view.grid.spec.frame().local_to_dir(middle.x, middle.z));
    let year = view.grid.spec.snapshot.year();
    let locals = Locals::at(geo, year);
    let voice = spoken(geo, year.into());
    let middle_vec = middle.as_vec3();
    let shared = (
        RenderLayers::layer(TERRAIN_LAYER),
        NotShadowCaster,
        VisibilityRange::abrupt(0.0, waiters::WAITERS_M),
    );
    for (at, facing) in stops {
        let Some(waiters) = waiters::shelter(at, &locals, voice) else {
            continue;
        };
        let body = commands
            .spawn((
                Mesh3d(meshes.add(waiters.bodies)),
                daylit(),
                Transform::from_translation(at - middle_vec)
                    .with_rotation(Quat::from_rotation_y(facing)),
                Visibility::Inherited,
                shared.clone(),
                ChildOf(parent),
            ))
            .id();
        for head in waiters.heads {
            commands.spawn((head_on(body, head), daylit(), shared.clone()));
        }
        for (print, mesh) in waiters.news.into_iter().chain(waiters.covers) {
            let material = print_materials
                .entry(print)
                .or_insert_with(|| {
                    materials.add(StandardMaterial {
                        perceptual_roughness: 0.7,
                        reflectance: 0.1,
                        ..default()
                    })
                })
                .clone();
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material),
                PrintedPage(print),
                Transform::default(),
                shared.clone(),
                ChildOf(body),
            ));
        }
    }
}

/// Sorts one shown tile's non-empty street chunks against `eye`.
fn sort_tile<'a>(
    (key, tile): (&SettlementTileKey, &'a ShownTile),
    eye: DVec2,
    built: &HashMap<ChunkId, Built>,
    wanted: &mut HashSet<ChunkId>,
    queue: &mut Vec<Queued<'a>>,
) {
    if key.distance_m(eye) > KEEP_M + CHUNK_M {
        return;
    }
    let tile_origin = DVec2::from(key.rect().min_m);
    for (&(cx, cz), chunk) in tile
        .layout
        .survey
        .chunks
        .iter()
        .filter(|(_, c)| !c.street.is_empty())
    {
        sort_chunk(
            (tile.entity, cx, cz),
            tile_origin,
            &chunk.street,
            eye,
            built,
            wanted,
            queue,
        );
    }
}

/// Keeps a built chunk within [`KEEP_M`] of `eye`, or queues an unbuilt one within [`SPAWN_M`].
fn sort_chunk<'a>(
    id: ChunkId,
    tile_origin: DVec2,
    pieces: &'a [Piece],
    eye: DVec2,
    built: &HashMap<ChunkId, Built>,
    wanted: &mut HashSet<ChunkId>,
    queue: &mut Vec<Queued<'a>>,
) {
    let origin = corner(id);
    // The distance to the chunk's square, not its centre: a street at its edge is near.
    let near = eye.clamp(origin, origin + CHUNK_M);
    let dist = eye.distance(near);
    if built.contains_key(&id) {
        if dist <= KEEP_M {
            wanted.insert(id);
        }
    } else if dist <= SPAWN_M {
        queue.push((dist, id, origin, tile_origin, pieces));
    }
}

/// Builds one chunk's street detail meshes under its tile's entity, one mesh per colour.
fn build(
    commands: &mut Commands,
    (meshes, materials, tar, images): (
        &mut Assets<Mesh>,
        &mut Assets<StandardMaterial>,
        &mut Assets<SurfaceMaterial>,
        &mut Assets<Image>,
    ),
    drawn: &mut Drawn,
    (id, origin, tile_origin, eye, pieces): (ChunkId, DVec2, DVec2, DVec2, &[Piece]),
    stairs: &Stairs,
) -> Entity {
    let pieces = &stairs.clear(pieces)[..];
    // The meshes stand at the chunk's middle: the shader fades a mesh by the camera's
    // distance to its origin, whatever its bounds (Lyon and London 1929, 2026-12-18: from
    // the chunk's corner, pavements by the camera faded out as sky-blue strips). And at its
    // streets' height: from the sea's, nothing showed in a city higher than the fade is long
    // (Mexico City, 2026-12-28).
    let centre = origin + CHUNK_M / 2.;
    let offset = centre - tile_origin;
    let drop = timefly_core::terrain::curvature_drop_m(eye.distance(centre)) as f32;
    let height = street_height(pieces);
    let lower = |mesh: Mesh| mesh.translated_by(Vec3::Y * -height);
    let parent = commands
        .spawn((
            Transform::from_xyz(offset.x as f32, height - drop, offset.y as f32),
            Visibility::Inherited,
            ChildOf(id.0),
        ))
        .id();
    let mut paint = Vec::new();
    let mut slabs = Vec::new();
    let mut shops = Vec::new();
    let mut racks = Vec::new();
    let mut other = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Paint { .. } | Piece::SewerLid { .. } | Piece::CurbRamp { .. } => {
                paint.push(piece.clone())
            }
            Piece::Slab { .. } | Piece::Bumpout { .. } => slabs.push(piece.clone()),
            Piece::Shopfront { .. }
            | Piece::Canopy(_)
            | Piece::StreetSign(_)
            | Piece::HighwaySign(_)
            | Piece::StreetBin(_)
            | Piece::Mailbox(_)
            | Piece::Hydrant(_)
            | Piece::Dumpster(_)
            | Piece::LinkKiosk(_) => shops.push(piece.clone()),
            Piece::BikeRack { ends, kind } => racks.push((*ends, *kind)),
            _ => other.push(piece.clone()),
        }
    }
    let layers = [
        (&paint, &mut drawn.paint_materials, PAINT_DEPTH_BIAS),
        (&slabs, &mut drawn.slab_materials, SLAB_DEPTH_BIAS),
        (&other, &mut drawn.materials, 0.0),
    ];
    for (slice, shared, depth_bias) in layers {
        if slice.is_empty() {
            continue;
        }
        // The old streets' pavements lie in their patterns, the rest plain.
        let mut patterns = laid(slice, centre, stairs.holes());
        for (colour, mut builder) in model(slice, centre) {
            let strips = patterns.remove(&colour);
            if depth_bias > 0.0 && strips.is_none() {
                builder.pierce(stairs.holes());
            }
            if strips.as_ref().map_or(builder.is_empty(), Laid::is_empty) {
                continue;
            }
            // Of what lies on the ground, the cycle tracks are asphalt.
            let paved = depth_bias > 0.0 && CYCLE_PAVING.contains(&colour);
            let paint = shared.entry(colour).or_insert_with(|| {
                if strips.is_some() {
                    Paint::ground(colour, depth_bias, materials, tar)
                } else {
                    Paint::new(colour, paved, depth_bias, materials, tar)
                }
            });
            let mut part = commands.spawn((
                Transform::default(),
                RenderLayers::layer(TERRAIN_LAYER),
                // Kerbs, paint and street furniture are too low or thin for their shadows to
                // show at the sun's cascade resolution, and would add a draw per cascade.
                NotShadowCaster,
                // Abrupt range avoids VISIBILITY_RANGE_DITHER: under DepthPrepass with a
                // sky-blue clear color, dithered discards let solid prepass depth punch
                // sky-blue strips through the road and terrain underneath.
                VisibilityRange::abrupt(0.0, FADE_M.end),
                ChildOf(parent),
            ));
            match strips {
                Some(strips) => paint.lay(&mut part, lower(strips.mesh()), meshes),
                None => paint.dress(&mut part, lower(builder.mesh()), meshes),
            }
        }
    }
    if !shops.is_empty() || !racks.is_empty() {
        let paint = drawn
            .shops
            .get_or_insert_with(|| ShopPaint::new(materials, images));
        for (ends, kind) in racks {
            let mesh = rack_mesh(kind, paint, &mut drawn.racks, meshes);
            let (at, turn) = bike_racks::seat(ends);
            let middle = Vec3::new(centre.x as f32, height, centre.y as f32);
            commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(paint.material.clone()),
                Transform::from_translation(at - middle).with_rotation(turn),
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                VisibilityRange::abrupt(0.0, bike_racks::SEEN_M),
                ChildOf(parent),
            ));
        }
        let middle = Vec3::new(centre.x as f32, height, centre.y as f32);
        if let Some(darks) = Darks::of(&shops, -middle, paint.uv(ALCOVE_DARK)) {
            commands.spawn((
                Mesh3d(meshes.add(darks.mesh())),
                MeshMaterial3d(paint.material.clone()),
                darks,
                Transform::default(),
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                VisibilityRange::abrupt(0.0, FADE_M.end),
                ChildOf(parent),
            ));
        }
        if let Some(mesh) = paint.mesh(&mut model(&shops, centre)) {
            commands.spawn((
                Mesh3d(meshes.add(lower(mesh))),
                MeshMaterial3d(paint.material.clone()),
                Transform::default(),
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                VisibilityRange::abrupt(0.0, FADE_M.end),
                ChildOf(parent),
            ));
        }
    }
    let shop_signs = shopfront_signs_meshes(pieces, centre)
        .into_iter()
        .map(|(lang, mesh)| (Texture::Shops(lang), mesh));
    let signs = sign_faces(pieces, centre)
        .into_iter()
        .map(|(lettering, mesh)| (Texture::Signs(lettering), mesh));
    let logos = transformer_logos(pieces, centre).map(|mesh| (Texture::Logo, mesh));
    for (texture, mesh) in shop_signs.chain(signs).chain(logos) {
        let material = drawn
            .sign_materials
            .entry(texture)
            .or_insert_with(|| texture.material(materials, images))
            .clone();
        commands.spawn((
            Mesh3d(meshes.add(lower(mesh))),
            MeshMaterial3d(material),
            Transform::default(),
            RenderLayers::layer(TERRAIN_LAYER),
            NotShadowCaster,
            VisibilityRange::abrupt(0.0, FADE_M.end),
            ChildOf(parent),
        ));
    }
    parent
}

/// The mesh that every rack of `kind` in view shares.
fn rack_mesh(
    kind: RackKind,
    paint: &ShopPaint,
    known: &mut HashMap<RackKind, AssetId<Mesh>>,
    meshes: &mut Assets<Mesh>,
) -> Handle<Mesh> {
    let in_use = known
        .get(&kind)
        .and_then(|&id| meshes.get_strong_handle(id));
    in_use.unwrap_or_else(|| {
        let mesh = paint
            .mesh(&mut bike_racks::rack_parts(kind))
            .expect("a rack has parts");
        let handle = meshes.add(mesh);
        known.insert(kind, handle.id());
        handle
    })
}

/// The height (m) half way between the lowest and the highest of `pieces`.
fn street_height(pieces: &[Piece]) -> f32 {
    let heights = || pieces.iter().map(|p| p.anchor().y);
    heights()
        .reduce(f32::min)
        .zip(heights().reduce(f32::max))
        .map_or(0.0, |(low, high)| (low + high) * 0.5)
}

/// The texture of a kind of lettered sign, or of the power company's logo.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
enum Texture {
    Shops(SignLanguage),
    Signs(Lettering),
    Logo,
}

impl Texture {
    fn material(
        self,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Handle<StandardMaterial> {
        let image = match self {
            Self::Shops(lang) => super::shop_signs::build_sign_atlas(lang),
            Self::Signs(lettering) => super::street_signs::build_atlas(lettering),
            Self::Logo => return crate::signs::megawatt_mogul(materials, images),
        };
        materials.add(crate::signs::sign_look(images.add(image)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use bevy::ecs::system::RunSystemOnce;
    use timefly_settlement::street_detail::Piece;

    #[test]
    fn street_detail_uses_abrupt_visibility_range() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<Image>();
        let tile = app.world_mut().spawn_empty().id();
        let pieces = vec![Piece::Paint {
            corners: [
                Vec3::new(0.0, 2240.0, 0.0),
                Vec3::new(4.0, 2240.0, 0.0),
                Vec3::new(4.0, 2240.0, 1.0),
                Vec3::new(0.0, 2240.0, 1.0),
            ],
            colour: [230, 230, 224],
        }];
        let mut drawn = Drawn::default();
        let parent = {
            let mut meshes = app.world_mut().remove_resource::<Assets<Mesh>>().unwrap();
            let mut materials = app
                .world_mut()
                .remove_resource::<Assets<StandardMaterial>>()
                .unwrap();
            let mut images = app.world_mut().remove_resource::<Assets<Image>>().unwrap();
            let mut tar = Assets::default();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, app.world());
            let entity = build(
                &mut commands,
                (&mut meshes, &mut materials, &mut tar, &mut images),
                &mut drawn,
                ((tile, 0, 0), DVec2::ZERO, DVec2::ZERO, DVec2::ZERO, &pieces),
                &Stairs::default(),
            );
            queue.apply(app.world_mut());
            app.world_mut().insert_resource(meshes);
            app.world_mut().insert_resource(materials);
            app.world_mut().insert_resource(images);
            entity
        };
        app.world_mut().flush();
        let mut ranges = app
            .world_mut()
            .query_filtered::<&VisibilityRange, With<ChildOf>>();
        let found: Vec<_> = ranges.iter(app.world()).cloned().collect();
        assert!(!found.is_empty(), "expected street detail child entity");
        assert!(app.world().get::<ChildOf>(parent).is_some());
        // The range is measured from the mesh's origin: in a high city it is up at the streets.
        let height = app.world().get::<Transform>(parent).unwrap().translation.y;
        assert!((height - 2240.0).abs() < 1.0, "{height}");
        let heights: Vec<f32> = app
            .world()
            .resource::<Assets<Mesh>>()
            .iter()
            .filter_map(|(_, mesh)| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3())
            .flatten()
            .map(|p| p[1])
            .collect();
        assert!(!heights.is_empty() && heights.iter().all(|y| y.abs() < 1.0));
        for range in found {
            assert!(
                range.is_abrupt(),
                "street detail must use abrupt VisibilityRange to match DepthPrepass"
            );
            assert_eq!(range.end_margin.end, FADE_M.end);
        }
    }

    #[test]
    fn generic_street_pieces_build_across_all_layers() {
        use timefly_core::settlement::city::street_detail::LampStyle;
        use timefly_wording::shopfronts::{PharmacyEmblem, ShopEra};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<Image>();
        let tile = app.world_mut().spawn_empty().id();
        let pieces = vec![
            Piece::StreetLamp {
                at: Vec3::ZERO,
                facing: 0.0,
                reach: 1.5,
                style: LampStyle::Cobra,
            },
            Piece::UtilityPole {
                at: Vec3::new(10.0, 0.0, 0.0),
                crossarm: 0.0,
                height: 8.8,
                concrete: false,
            },
            Piece::Wire {
                a: Vec3::new(10.0, 8.4, 0.0),
                b: Vec3::new(40.0, 8.4, 0.0),
                sag: 0.5,
            },
            Piece::SewerLid {
                at: Vec3::new(5.0, 0.04, 0.0),
                yaw: 0.0,
                grate: false,
            },
            Piece::CurbRamp {
                edge: [Vec3::new(0.0, 0.02, 4.0), Vec3::new(1.6, 0.02, 4.0)],
                lip: [Vec3::new(0.0, 0.16, 4.45), Vec3::new(1.6, 0.16, 4.45)],
                back: [Vec3::new(0.0, 0.16, 5.1), Vec3::new(1.6, 0.16, 5.1)],
                tactile: true,
            },
            Piece::Bumpout {
                edge: [Vec3::new(4.0, 0.0, 4.0), Vec3::new(8.0, 0.0, 4.0)],
                base: [Vec3::new(3.0, 0.15, 5.35), Vec3::new(9.0, 0.15, 5.35)],
                rise: 0.15,
                planter: true,
            },
            Piece::Shopfront {
                at: Vec3::new(0.0, 0.0, 10.0),
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: 0,
                lang: Some(SignLanguage::English),
                era: ShopEra::Modern,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio: false,
            },
            rack(20.0),
            rack(40.0),
        ];
        let mut drawn = Drawn::default();
        {
            let mut meshes = app.world_mut().remove_resource::<Assets<Mesh>>().unwrap();
            let mut materials = app
                .world_mut()
                .remove_resource::<Assets<StandardMaterial>>()
                .unwrap();
            let mut images = app.world_mut().remove_resource::<Assets<Image>>().unwrap();
            let mut tar = Assets::default();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, app.world());
            build(
                &mut commands,
                (&mut meshes, &mut materials, &mut tar, &mut images),
                &mut drawn,
                ((tile, 0, 0), DVec2::ZERO, DVec2::ZERO, DVec2::ZERO, &pieces),
                &Stairs::default(),
            );
            queue.apply(app.world_mut());
            app.world_mut().insert_resource(meshes);
            app.world_mut().insert_resource(materials);
            app.world_mut().insert_resource(images);
        }
        app.world_mut().flush();
        assert!(!drawn.paint_materials.is_empty());
        assert!(!drawn.slab_materials.is_empty());
        assert!(!drawn.materials.is_empty());
        assert!(!drawn.sign_materials.is_empty());
        let mut ranges = app
            .world_mut()
            .query_filtered::<&VisibilityRange, With<ChildOf>>();
        let found: Vec<_> = ranges.iter(app.world()).collect();
        assert!(!found.is_empty());
        assert!(found.iter().all(|r| r.is_abrupt()));

        // The two racks share a mesh and stand where they were laid.
        let [&id] = drawn.racks.values().collect::<Vec<_>>()[..] else {
            panic!("one kind of rack");
        };
        let mut drawn_at = Vec::new();
        let mut parts = app.world_mut().query::<(&Mesh3d, &Transform, &ChildOf)>();
        for (mesh, transform, parent) in parts.iter(app.world()) {
            if mesh.id() == id {
                let chunk = app.world().get::<Transform>(parent.parent()).unwrap();
                drawn_at.push(chunk.transform_point(transform.translation));
            }
        }
        drawn_at.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(drawn_at.len(), 2);
        for (at, x) in drawn_at.into_iter().zip([20.0, 40.0]) {
            // The Earth curves away a little from the camera.
            assert!(at.distance(Vec3::new(x, 0.0, 6.0)) < 0.02, "{at}");
        }
    }

    fn rack(x: f32) -> Piece {
        use timefly_core::settlement::city::bike_racks::{Cycling, Lay, Rack};
        Piece::BikeRack {
            ends: [Vec3::new(x - 1.4, 0.0, 6.0), Vec3::new(x + 1.4, 0.0, 6.0)],
            kind: RackKind {
                rack: Rack::Staples,
                lay: Lay::Along,
                cycling: Cycling::Much,
                year: 2026,
                variant: 0,
            },
        }
    }

    #[test]
    fn a_streets_detail_comes_and_goes_with_the_camera() {
        use super::super::scene_tests::{region, scene_app};
        use super::super::tiles::TileLayout;
        use bevy::math::DVec3;
        use timefly_core::terrain::LodSettings;

        let grid = region(40.7, -74.0, 2026, |_, _| 5.0);
        let mut app = scene_app(&grid);
        app.init_resource::<SettlementTiles>()
            .init_resource::<Buses>()
            .init_resource::<super::super::kiosks::KioskScreens>()
            .add_systems(Update, draw);
        // A line painted across the street, in each of four chunks along it.
        let mut layout = TileLayout::default();
        for cx in 0..4 {
            let x = cx as f32 * CHUNK_M as f32 + 100.0;
            let corner = |dx: f32, z: f32| Vec3::new(x + dx, 5.0, z);
            let line = Piece::Paint {
                corners: [
                    corner(0.0, 10.0),
                    corner(4.0, 10.0),
                    corner(4.0, 11.0),
                    corner(0.0, 11.0),
                ],
                colour: [230, 230, 224],
            };
            let chunks = std::sync::Arc::make_mut(&mut layout.survey.chunks);
            chunks.entry((cx, 0)).or_default().street = vec![line];
        }
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let tile = ShownTile::bare(app.world_mut(), key, layout);
        let entity = tile.entity;
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);
        // How many chunks stand once the camera has been at `x` for a few frames.
        let mut standing_at = |x: f64| {
            app.insert_resource(PlantView {
                grid: grid.clone(),
                settings: LodSettings::region(),
                camera_local_m: DVec3::new(x, 20.0, 10.0),
                heading: DVec2::Y,
            });
            for _ in 0..4 {
                app.update();
            }
            let chunks = app.world().get::<Children>(entity);
            chunks.map_or(0, |c| c.len())
        };
        assert_eq!(standing_at(-SPAWN_M - 50.0), 0);
        assert_eq!(standing_at(0.0), 2);
        // Built, a chunk stays a little past where it came.
        assert_eq!(standing_at(-KEEP_M + 10.0), 1);
        assert_eq!(standing_at(-KEEP_M - 10.0), 0);
        assert_eq!(standing_at(800.0), 4);
        assert_eq!(standing_at(9_000.0), 0);
    }

    /// A chunk's horses stand under it, each at its own place, facing their trough.
    #[test]
    fn horses_stand_at_the_troughs_that_have_them() {
        use bevy::ecs::system::RunSystemOnce;
        use timefly_core::settlement::troughs::{Holds, Make, STREET_SIZE};
        let trough = |horses: Vec<Vec3>| Piece::Trough {
            at: Vec3::new(210.0, 5.0, 190.0),
            yaw: 0.0,
            size: STREET_SIZE,
            make: Make::Stone,
            holds: Holds::Water,
            horses,
        };
        let places = vec![Vec3::new(209.5, 5.0, 191.5), Vec3::new(210.5, 5.0, 191.5)];
        let pieces = vec![trough(places), trough(Vec::new())];
        assert_eq!(horses(&pieces).count(), 1);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>();
        let world = app.world_mut();
        world
            .run_system_once(super::super::livestock::load)
            .unwrap();
        let parent = world.spawn_empty().id();
        world
            .run_system_once(
                move |mut commands: Commands, assets: Res<LivestockAssets>| {
                    stand_horses(&mut commands, &assets, parent, DVec2::ZERO, 5.0, &pieces);
                },
            )
            .unwrap();
        let stood: Vec<Transform> = (world.get::<Children>(parent).unwrap().iter())
            .map(|e| *world.get::<Transform>(e).unwrap())
            .collect();
        assert_eq!(stood.len(), 2);
        for (t, x) in stood.iter().zip([9.5, 10.5]) {
            assert_eq!(t.translation, Vec3::new(x, 0.0, -8.5));
            // The trough lies on the side they face, −z of them.
            assert!((t.rotation * Vec3::X).z < -0.999);
        }
    }

    #[test]
    fn waiters_sit_only_at_benched_shelters_and_leave_with_the_chunk() {
        use super::super::scene_tests::{region, scene_app};
        use super::super::tiles::TileLayout;
        use crate::people::Face;
        use timefly_core::terrain::LodSettings;

        let grid = region(40.7, -74.0, 2026, |_, _| 5.0);
        let mut app = scene_app(&grid);
        app.init_resource::<SettlementTiles>()
            .init_resource::<Buses>()
            .init_resource::<super::super::kiosks::KioskScreens>()
            .add_systems(Update, draw);

        let mut layout = TileLayout::default();
        let chunks = std::sync::Arc::make_mut(&mut layout.survey.chunks);
        let only_unbenched = vec![
            Piece::BusStop {
                at: Vec3::new(50.0, 5.38, 50.0),
                facing: 0.0,
                shelter: false,
                bench: false,
            },
            Piece::BusStop {
                at: Vec3::new(70.0, 5.38, 50.0),
                facing: 0.0,
                shelter: true,
                bench: false,
            },
        ];
        chunks.entry((0, 0)).or_default().street = only_unbenched;

        let benched: Vec<Piece> = (0..12)
            .map(|k| Piece::BusStop {
                at: Vec3::new(2050.0 + k as f32 * 20.0, 5.38, 60.0),
                facing: 0.0,
                shelter: true,
                bench: true,
            })
            .collect();
        chunks.entry((5, 0)).or_default().street = benched;

        let key = SettlementTileKey { ix: 0, iz: 0 };
        let tile = ShownTile::bare(app.world_mut(), key, layout);
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);

        let faces_at = |app: &mut App, x: f64| {
            app.insert_resource(PlantView {
                grid: grid.clone(),
                settings: LodSettings::region(),
                camera_local_m: DVec3::new(x, 12.0, 50.0),
                heading: DVec2::X,
            });
            for _ in 0..3 {
                app.update();
            }
            let mut q = app.world_mut().query::<(&Face, &VisibilityRange)>();
            q.iter(app.world())
                .map(|(_, r)| r.clone())
                .collect::<Vec<_>>()
        };

        // Chunk (0, 0) has only pole/unbenched stops: no waiters.
        assert!(faces_at(&mut app, 60.0).is_empty());
        // Chunk (5, 0) has benched shelters: waiters spawn with abrupt visibility range.
        let near = faces_at(&mut app, 2150.0);
        assert!(!near.is_empty(), "expected waiters on benched shelters");
        for range in near {
            assert!(range.is_abrupt());
            assert_eq!(range.end_margin.end, waiters::WAITERS_M);
        }
        // Far past KEEP_M, chunk (5, 0) and its waiters are despawned.
        assert!(faces_at(&mut app, 9_000.0).is_empty());
    }

    #[test]
    fn signal_lamps_sit_at_the_housing_height_for_elevated_cities() {
        for base_y in [20.0_f32, 2_240.0_f32] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>();
            let piece = Piece::Signal {
                at: Vec3::new(10.0, base_y, 20.0),
                arm: 0.0,
                reach: 0.0,
                faces: vec![0.0],
                pedestrian: Vec::new(),
                style: timefly_core::settlement::city::street_detail::Style(0),
            };
            let pieces = [piece];
            let height = street_height(&pieces);
            assert!((height - base_y).abs() < 1e-4);
            let mut drawn = Drawn::default();
            let parent = app
                .world_mut()
                .spawn(Transform::from_xyz(0.0, height, 0.0))
                .id();
            let holder = app
                .world_mut()
                .run_system_once(
                    move |mut commands: Commands,
                          mut meshes: ResMut<Assets<Mesh>>,
                          mut materials: ResMut<Assets<StandardMaterial>>| {
                        drawn.lamps(
                            &mut commands,
                            (parent, (parent, 0, 0), height, &pieces),
                            None,
                            &mut meshes,
                            &mut materials,
                        )
                    },
                )
                .unwrap()
                .expect("signal lamps spawned");
            let meshes = app.world().resource::<Assets<Mesh>>();
            let children = app.world().get::<Children>(holder).unwrap();
            let mut saw_vertex = false;
            for child in children.iter() {
                let mesh = meshes
                    .get(&app.world().get::<Mesh3d>(child).unwrap().0)
                    .unwrap();
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("lamp mesh missing positions");
                };
                for p in pos {
                    saw_vertex = true;
                    let world_y = height + p[1];
                    assert!(
                        world_y > base_y && world_y < base_y + 10.0,
                        "lamp vertex floated to {world_y} above base {base_y}"
                    );
                }
            }
            assert!(saw_vertex);
        }
    }
}
