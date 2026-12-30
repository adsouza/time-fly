//! Optional, streamed 5° rail tiles. Pure decoding, geometry, routing, and cutting builders live
//! in [`timefly_railways`]; this module owns the asset loader, the tiles' index, landmark crossing
//! profiles, ECS spawning, and `TerrainRailCuts` publishing.
#[cfg(test)]
mod build_tests;
mod cable;
mod gather;
mod piers;
mod traffic;

use std::{
    collections::{BTreeMap, HashMap},
    io,
    sync::{Arc, Weak},
};

use bevy::render::storage::ShaderBuffer;
use bevy::{
    asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader},
    camera::visibility::RenderLayers,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::{DVec2, DVec3},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
#[cfg(test)]
use timefly_core::deep_time::CalendarYear;
use timefly_core::deep_time::YearsBp;
use timefly_core::discoveries::Find;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::transport::elevated::decks::Decks;
use timefly_core::transport::subway;
pub use timefly_core::works::RailClearance;
pub use timefly_railways::carries_tracks;
use timefly_railways::{
    Build, BuildConfig, Cuts, HEADER, RADIUS, RailCrossing, Tile as RawTile, elevated, historical,
    nearby, streetcars, track_atlas,
};
#[cfg(test)]
use timefly_railways::{Cell, RESERVE_RADIUS, ZSTD_MAGIC, active, crossing_track, urban};

use self::gather::{Gathering, Rebuild};
use crate::application::flight::FlyEye;
use crate::application::view::Underground;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::spotting::Spottable;
use crate::terrain::{TerrainRailCuts, TerrainScene, TerrainSceneSystems};

#[cfg(any(target_arch = "wasm32", test))]
const INDEX: &[u8; 2592] = include_bytes!("../../timefly/assets/railways/index.bin");

/// Where the asset server finds 5° tile number `tile`: the browser's come compressed from the data
/// repository (`railway_assets`), the desktop's from its own files or its downloads.
fn tile_path(tile: usize) -> String {
    let source = if cfg!(target_arch = "wasm32") {
        "railways://"
    } else {
        "railways/"
    };
    format!("{source}{tile}.rail")
}

/// Whether any track was ever laid in 5° tile number `tile`. The desktop's map data can be newer
/// than the build's index.
fn has_tracks(tile: usize) -> bool {
    #[cfg(target_arch = "wasm32")]
    return INDEX[tile] != 0;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let name = tile_path(tile);
        let data = crate::downloads::map_data::MapData::in_use();
        data.pack(name.as_ref()).is_some()
    }
}

// Distance the fly travels before railways rebuild around it.
pub(super) const REBUILD_M: f64 = 800.;

// Modern buildings cache whole 4 km tiles within 12 km. Cover the far
// corner, a site's reach and the distance between rebuilds.
const BUILDING_RADIUS: f64 = crate::scene::BUILDING_BLOCK_RANGE_M as f64
    + crate::scene::SETTLEMENT_TILE_M * std::f64::consts::SQRT_2
    + crate::scene::SITE_REACH_M
    + REBUILD_M;

fn config() -> BuildConfig {
    BuildConfig {
        building_radius: BUILDING_RADIUS,
        shore_height_m: crate::scene::SHORE_HEIGHT_M,
        replaces_track: crate::landmarks::replaces_track,
    }
}

/// ECS wrapper around [`timefly_railways::urban::Beds`].
#[derive(Component, Default, Deref, DerefMut)]
pub struct RailBeds(pub timefly_railways::urban::Beds);

/// New York's elevated lines, as they are laid round the fly.
#[derive(Component)]
pub struct ElevatedLines {
    pub decks: Arc<Decks>,
    pub rails: Arc<elevated::Rails>,
}

// Published in Update before both tree streams in PostUpdate. Missing tiles
// must resolve before trees can be cached for the lifetime of a region.
#[derive(Resource, Default)]
pub struct RailReservations {
    grid: Weak<RegionGrid>,
    ready: Option<Arc<RailClearance>>,
}

impl RailReservations {
    pub fn for_grid(&self, grid: &Arc<RegionGrid>) -> Option<Arc<RailClearance>> {
        if grid.spec.snapshot > YearsBp::of_year(1500) {
            return Some(Arc::default());
        }
        if !self.grid.ptr_eq(&Arc::downgrade(grid)) {
            return None;
        }
        self.ready.clone()
    }
}

pub struct RailwayPlugin;
impl Plugin for RailwayPlugin {
    #[tracing::instrument(name = "RailwayPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        crate::clock::add_load_clock(app);
        // New trains whistle (traffic::drive); the sound plugin plays it when there is one.
        app.add_message::<crate::audio::SoundAt>();
        app.init_resource::<RailReservations>()
            .init_asset::<Tile>()
            .init_asset_loader::<Loader>()
            .add_systems(
                PostUpdate,
                piers::refresh
                    .after(crate::scene::RoadMeshSystems)
                    .before(crate::render_origin::RenderOriginSystems),
            )
            .add_systems(
                Update,
                (
                    (sync, hide_from_below).chain(),
                    traffic::drive::<false>,
                    traffic::drive::<true>,
                    cable::move_cars,
                )
                    .chain()
                    .after(TerrainSceneSystems)
                    .before(crate::scene::obstacles::ObstacleSystems),
            );
    }
}

#[derive(Asset, TypePath, Deref)]
struct Tile(RawTile);

#[derive(Default, TypePath)]
struct Loader;
impl AssetLoader for Loader {
    type Asset = Tile;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, fields(path = %load_context.path()), err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        load_context: &mut LoadContext<'_>,
    ) -> io::Result<Tile> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        RawTile::parse(bytes).map(Tile)
    }
    fn extensions(&self) -> &[&str] {
        &["rail"]
    }
}

#[derive(Default)]
struct Tracks {
    grid: Weak<RegionGrid>,
    center: DVec2,
    tiles: BTreeMap<usize, crate::asset_retry::SceneryLoad<Tile>>,
    trams: streetcars::Cache,
    /// New York's elevated lines, laid over the region's ground.
    elevated: Option<Arc<Decks>>,
    loaded: usize,
    entity: Option<Entity>,
    material: Option<Handle<StandardMaterial>>,
    pending: Option<Rebuild>,
    bridge_material: Option<Handle<StandardMaterial>>,
}

#[allow(clippy::too_many_arguments)]
fn sync(
    clock: Res<crate::clock::LoadClock>,
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    server: Res<AssetServer>,
    tiles: Res<Assets<Tile>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: Local<Tracks>,
    mut reservations: ResMut<RailReservations>,
    mut rail_cuts: Option<ResMut<TerrainRailCuts>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let fly = fly.spot();
    let st = &mut *state;
    let current = scene
        .as_ref()
        .filter(|s| s.grid.spec.snapshot <= YearsBp::of_year(1500));
    if current.is_none_or(|s| !st.grid.ptr_eq(&Arc::downgrade(&s.grid))) {
        clear_tracks(
            st,
            &mut commands,
            rail_cuts.as_deref_mut(),
            &mut reservations,
        );
    }
    let (Some(scene), Some(fly)) = (current, fly) else {
        return;
    };
    let eye = fly.pos_m.xz();
    let loaded = settled_tiles(st, &server, &tiles, clock.elapsed_s);
    let first = st.grid.strong_count() == 0;
    // A build under way is shown before the next starts: a fast fly is 400 m on again before a
    // dense city's is laid.
    if st.pending.is_none() && rebuild_due(first, eye, st.center, loaded, st.loaded) {
        start_build(
            st,
            scene,
            eye,
            (&server, &tiles),
            clock.elapsed_s,
            &mut reservations,
        );
    }
    let Some(finished) = step_rebuild(st, scene, &tiles, &mut reservations) else {
        return;
    };
    show_build(
        st,
        finished,
        &mut commands,
        scene,
        (rail_cuts.as_deref_mut(), &mut buffers),
        (&mut meshes, &mut images, &mut materials),
    );
}

/// The tunnel behind a line's mouth ends somewhere under the streets, and may run through a subway
/// station there: a fly in one sees nothing of the tracks.
fn hide_from_below(
    underground: Option<Res<Underground>>,
    fly: FlyEye,
    mut tracks: Query<&mut Visibility, With<RailBeds>>,
) {
    let below = underground
        .zip(fly.spot())
        .is_some_and(|(u, fly)| u.stations.contains(fly.pos_m));
    let wanted = if below {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut seen in &mut tracks {
        seen.set_if_neq(wanted);
    }
}

/// Opens the street over the subway stairs round `center`: past where the next rebuild starts, as
/// far as a stair can be made out.
fn open_subway_stairs(cuts: &mut Cuts, scene: &TerrainScene, center: DVec2) {
    const REACH_M: f64 = 3_000.0;
    let spec = &scene.grid.spec;
    let basis = spec.frame().basis();
    for opening in subway::openings(&basis, spec.snapshot.year(), center, REACH_M) {
        let (ends, half) = opening.cut();
        let [a, b] = ends.map(|p| (p - center).as_vec2());
        cuts.open(a, b, half as f32);
    }
}

/// Leaves the tracks of a region that is gone (or no longer has railways): despawns them,
/// clears their cuts from the terrain and forgets the rail reservations.
fn clear_tracks(
    st: &mut Tracks,
    commands: &mut Commands,
    rail_cuts: Option<&mut TerrainRailCuts>,
    reservations: &mut RailReservations,
) {
    if let Some(id) = st.entity.take() {
        commands.entity(id).despawn();
    }
    if st.material.is_some()
        && let Some(cuts) = rail_cuts
    {
        cuts.clear();
    }
    *st = Tracks::default();
    if reservations.grid.strong_count() > 0 {
        *reservations = RailReservations::default();
    }
}

/// How many of the requested rail tiles have loaded or failed.
fn settled_tiles(st: &mut Tracks, server: &AssetServer, tiles: &Assets<Tile>, now_s: f64) -> usize {
    st.tiles
        .values_mut()
        .map(|load| usize::from(load.settled(server, tiles, now_s)))
        .sum()
}

/// Starts rebuilding the tracks round `eye`, asking for the tiles they need. Until they are read
/// the clearance of the last ones stands, unless a tile has yet to settle.
fn start_build(
    st: &mut Tracks,
    scene: &TerrainScene,
    eye: DVec2,
    (server, tiles): (&AssetServer, &Assets<Tile>),
    now_s: f64,
    reservations: &mut RailReservations,
) {
    if !st.grid.ptr_eq(&Arc::downgrade(&scene.grid)) {
        st.elevated = elevated::decks(&scene.grid, &scene.settings).map(Arc::new);
    }
    st.grid = Arc::downgrade(&scene.grid);
    st.center = eye;
    let cells = gather::cells_round(&scene.grid, eye);
    st.trams.retain(&cells);
    st.tiles.retain(|id, _| cells.iter().any(|c| c.tile == *id));
    for cell in cells.iter().filter(|c| has_tracks(c.tile)) {
        st.tiles.entry(cell.tile).or_insert_with(|| {
            crate::asset_retry::SceneryLoad::new(server.load(tile_path(cell.tile)), now_s)
        });
    }
    st.loaded = settled_tiles(st, server, tiles, now_s);
    let complete = st.loaded == st.tiles.len();
    if !complete || !reservations.grid.ptr_eq(&st.grid) {
        reservations.ready = None;
    }
    reservations.grid = st.grid.clone();
    st.pending = Some(Rebuild::Gathering(Gathering::new(
        scene,
        eye,
        cells,
        complete,
        st.elevated.as_deref(),
    )));
}

/// One frame's share of the rebuild under way, if there is one: reading the tracks, whose
/// clearance is published for the settlements and trees once all are read, then laying them.
/// The build, once it is laid.
fn step_rebuild(
    st: &mut Tracks,
    scene: &TerrainScene,
    tiles: &Assets<Tile>,
    reservations: &mut RailReservations,
) -> Option<Build> {
    match st.pending.take()? {
        Rebuild::Gathering(mut gathering) => {
            let window = gather::frame_window();
            let tile = |id: usize| st.tiles.get(&id)?.get(tiles).map(|t| &t.0);
            let done = gathering.advance(&scene.grid, st.center, &mut st.trams, tile, || {
                window.spent()
            });
            st.pending = Some(if done {
                let complete = gathering.complete;
                let (build, clearance) = gathering.finish();
                if complete {
                    reservations.ready = Some(Arc::new(clearance));
                }
                Rebuild::Laying(build)
            } else {
                Rebuild::Gathering(gathering)
            });
            None
        }
        Rebuild::Laying(mut build) => {
            let laid = build.advance(
                &scene.grid,
                &scene.settings,
                st.center,
                crate::scene::SHORE_HEIGHT_M,
            );
            if laid {
                return Some(build);
            }
            st.pending = Some(Rebuild::Laying(build));
            None
        }
    }
}

/// Replaces the drawn tracks with a finished build, and its cuttings in the terrain.
fn show_build(
    st: &mut Tracks,
    mut finished: Build,
    commands: &mut Commands,
    scene: &TerrainScene,
    (rail_cuts, buffers): (Option<&mut TerrainRailCuts>, &mut Assets<ShaderBuffer>),
    assets: (
        &mut Assets<Mesh>,
        &mut Assets<Image>,
        &mut Assets<StandardMaterial>,
    ),
) {
    if let Some(id) = st.entity.take() {
        commands.entity(id).despawn();
    }
    if let Some(cuts) = rail_cuts {
        let mut built = std::mem::take(&mut finished.cuts);
        open_subway_stairs(&mut built, scene, st.center);
        let areas = built.areas(st.center);
        let rows = built.rows(st.center);
        cuts.set(
            &scene.grid,
            buffers.add(ShaderBuffer::new(rows, RenderAssetUsages::RENDER_WORLD)),
            areas,
        );
    }
    if finished.points.is_empty() && finished.cars.is_empty() {
        return;
    }
    st.entity = Some(spawn_tracks(commands, st, finished, assets));
}

/// Whether the tracks round the fly are collected again: on entering a region, once the fly
/// has moved [`REBUILD_M`] from where they were collected, or when a tile has loaded (or failed)
/// since.
fn rebuild_due(first: bool, eye: DVec2, center: DVec2, loaded: usize, was_loaded: usize) -> bool {
    first || eye.distance(center) > REBUILD_M || loaded != was_loaded
}

fn track_texture() -> Image {
    let atlas = track_atlas();
    let mut img = Image::new_uninit(
        Extent3d {
            width: atlas.width,
            height: atlas.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.data = Some(atlas.data);
    img.texture_descriptor.mip_level_count = atlas.mip_level_count;
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

/// Spawns a finished build: the track mesh with its beds, routes and streetcar networks, the
/// bridge structures and piers, and the cable cars. Returns the track entity.
fn spawn_tracks(
    commands: &mut Commands,
    st: &mut Tracks,
    mut finished: Build,
    (meshes, images, materials): (
        &mut Assets<Mesh>,
        &mut Assets<Image>,
        &mut Assets<StandardMaterial>,
    ),
) -> Entity {
    let mat = st.material.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            base_color_texture: Some(images.add(track_texture())),
            unlit: true,
            cull_mode: None,
            ..default()
        })
    });
    let structure = std::mem::take(&mut finished.structures).mesh();
    let cars = std::mem::take(&mut finished.cars);
    let piers = std::mem::take(&mut finished.piers);
    // Publish the fitted beds with the mesh. Its entity is replaced on a
    // rebuild, so already drawn road columns can recheck exactly once.
    finished.beds.center = st.center;
    let mut track = commands.spawn((
        RailBeds(std::mem::take(&mut finished.beds)),
        traffic::Networks(std::mem::take(&mut finished.routes)),
        traffic::Networks(std::mem::take(&mut finished.trams)),
        Transform::default(),
        Visibility::Inherited,
        ScatterAnchor {
            local_m: DVec3::new(st.center.x, 0., st.center.y),
        },
        RenderLayers::layer(TERRAIN_LAYER),
    ));
    if let Some(decks) = &st.elevated {
        track.insert(ElevatedLines {
            decks: decks.clone(),
            rails: Arc::new(elevated::Rails {
                center: st.center,
                laid: std::mem::take(&mut finished.elevated.laid),
            }),
        });
    }
    if !finished.points.is_empty() {
        track.insert((
            Mesh3d(meshes.add(finished.mesh())),
            MeshMaterial3d(mat.clone()),
        ));
    }
    if let Some(mesh) = structure {
        let material = st.bridge_material.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                unlit: true,
                cull_mode: None,
                ..default()
            })
        });
        for group in piers.into_values() {
            track.with_child((
                piers::Group::new(group),
                Transform::default(),
                Visibility::Inherited,
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
            ));
        }
        track.with_child((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
        ));
    }
    if !cars.is_empty() {
        let material = materials.add(StandardMaterial {
            perceptual_roughness: 0.7,
            ..default()
        });
        let mut stock = HashMap::new();
        for car in cars {
            let (mesh, body) = stock.entry(car.kind).or_insert_with(|| {
                let mesh = car.mesh();
                let body = cable::body(&mesh);
                (meshes.add(mesh), body)
            });
            track.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                body.clone(),
                crate::scene::obstacles::mobile::TrackOrigin(st.center),
                Spottable::new(Find::cable_car(car.kind), 9.0),
                cable::Car(car),
                // The cable's hum and the grip's clatter ride with the car.
                crate::audio::SoundLoop {
                    voice: crate::audio::Voice::of(crate::audio::Cue::CableCar),
                    at_m: DVec3::INFINITY,
                },
                crate::audio::Carried,
            ));
        }
    }
    track.id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_texture_builds_with_all_mip_levels() {
        let img = track_texture();
        let atlas = track_atlas();
        assert_eq!(
            img.texture_descriptor.mip_level_count,
            atlas.mip_level_count
        );
        assert_eq!(img.data.as_ref().map(Vec::len), Some(atlas.data.len()));
    }

    #[test]
    fn no_cuts_is_the_terrains_empty_buffer() {
        let ours = ShaderBuffer::new(
            timefly_railways::mountain::Cuts::default().rows(DVec2::ZERO),
            RenderAssetUsages::RENDER_WORLD,
        );
        let terrain = crate::terrain::material::no_rail_cuts();
        assert_eq!(format!("{:?}", ours.data), format!("{:?}", terrain.data));
    }

    /// The rail tiles are not in the checkout, so the build holds the bridges' crossings only.
    #[test]
    fn sync_builds_round_the_fly_and_forgets_a_region_that_is_gone() {
        use crate::fly_camera::FlyState;
        use crate::terrain::tests::scene::{region, scene_app};
        // Beside the Williamsburg Bridge, which carried trains in 1929.
        let grid = region(40.7134, -73.9722, 1929, |_, _| 5.);
        let mut app = scene_app(&grid);
        crate::clock::add_load_clock(&mut app);
        app.init_resource::<RailReservations>()
            .init_asset::<Tile>()
            .init_asset_loader::<Loader>()
            .add_systems(Update, sync);
        app.update();
        assert!(
            app.world()
                .resource::<RailReservations>()
                .grid
                .strong_count()
                == 0,
            "no fly"
        );
        app.init_resource::<FlyState>();
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 300., 0.);
        let ready = (0..400).any(|_| {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
            app.world().resource::<RailReservations>().ready.is_some()
        });
        assert!(
            ready,
            "the missing tiles settle and the clearance is published"
        );
        let ready = app.world().resource::<RailReservations>();
        assert!(ready.grid.strong_count() > 0);
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        for _ in 0..4 {
            app.update();
        }
        let gone = app.world().resource::<RailReservations>();
        assert!(gone.ready.is_none() && gone.grid.strong_count() == 0);
    }

    #[test]
    fn tracks_are_collected_again_on_entry_on_moving_and_on_each_load() {
        let at = DVec2::new(100., 0.);
        assert!(rebuild_due(true, at, at, 3, 3));
        assert!(!rebuild_due(false, at, DVec2::ZERO, 3, 3));
        assert!(!rebuild_due(
            false,
            DVec2::new(REBUILD_M - 1., 0.),
            DVec2::ZERO,
            3,
            3
        ));
        assert!(rebuild_due(
            false,
            DVec2::new(REBUILD_M + 1., 0.),
            DVec2::ZERO,
            3,
            3
        ));
        assert!(rebuild_due(false, at, DVec2::ZERO, 4, 3));
    }

    /// A settlement tile streams in while its near edge is within the building range, and keeps
    /// the houses it is placed with. So the tracks known then cover its far corner, wherever the
    /// eye stands in its cell: until 2026-12-22 the dated stops' reached only 9 km.
    #[test]
    fn the_tracks_reach_past_the_far_corner_of_every_settlement_tile() {
        let reach =
            f64::from(crate::scene::BUILDING_BLOCK_RANGE_M) + crate::scene::SETTLEMENT_TILE_M;
        assert!(BUILDING_RADIUS >= reach);
        for (lat, lon) in [(51.5, -0.12), (55.75, 37.6), (40.7, -74.0), (0.03, 0.07)] {
            let cells = nearby(lat, lon, BUILDING_RADIUS);
            let km = |dlat: f64, dlon: f64| 111.195 * dlat.hypot(dlon * lat.to_radians().cos());
            // Every place within the reach lies in a listed cell (0.1° squares).
            for k in 0..360 {
                let (sin, cos) = f64::from(k).to_radians().sin_cos();
                let d = reach / 111_195.0;
                let (y, x) = (lat + d * sin, lon + d * cos / lat.to_radians().cos());
                let near = cells.iter().map(|c| km(c.lat - y, c.lon - x));
                assert!(
                    near.fold(f64::MAX, f64::min) < 7.9,
                    "{lat}, {lon} toward {k}°"
                );
            }
        }
    }

    #[test]
    #[ignore = "requires the worldwide railway bake"]
    fn shipped_network_spans_six_continents_and_both_eras() {
        let baked =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/railways");
        let root = if let Some(path) = std::env::var_os("TIMEFLY_STAGED_RAILWAYS") {
            let staged = std::path::PathBuf::from(path);
            for (id, &used) in INDEX.iter().enumerate() {
                if used == 0 {
                    continue;
                }
                let name = format!("{id}.rail");
                let frame = std::fs::read(staged.join(&name)).unwrap();
                assert!(frame.starts_with(&ZSTD_MAGIC), "{name}");
                let tile = RawTile::parse(frame).unwrap();
                assert_eq!(tile.1.len(), (tile.0.len() - HEADER) / 12, "{name}");
                assert!(
                    tile.1
                        .iter()
                        .all(|&class| { class & !traffic::MARKS <= traffic::SUSPENDED }),
                    "{name}"
                );
                assert!(
                    tile.0 == std::fs::read(baked.join(&name)).unwrap(),
                    "{name}"
                );
            }
            staged
        } else {
            baked
        };
        use traffic::{LIGHT_RAIL, STRADDLE, SUBWAY, SUSPENDED};
        use urban::Style::{Brick, Concrete, Monorail, Steel, Suspended};
        let mut tiles = HashMap::new();
        let junctions = [
            (41.79397, -87.73754, Steel, SUBWAY),
            (40.69173, -73.90135, Steel, SUBWAY),
            (49.26353, -123.07009, Concrete, SUBWAY),
        ];
        for (lat, lon, style, expected) in [
            (41.88574, -87.62783, Steel, SUBWAY),
            (40.74766, -73.88370, Steel, SUBWAY),
            (52.52258, 13.40227, Brick, 4),
            (49.25682, -123.06916, Concrete, SUBWAY),
            (49.25984, -123.03810, Concrete, SUBWAY),
            (49.17262, -123.13651, Concrete, SUBWAY),
            (3.15113, 101.71032, Monorail, STRADDLE),
            (3.14344, 101.70282, Concrete, LIGHT_RAIL),
            (3.09061, 101.74053, Concrete, SUBWAY),
            (47.61899, -122.34757, Monorail, STRADDLE),
            (29.55330, 106.54732, Monorail, STRADDLE),
            (51.25590, 7.14844, Suspended, SUSPENDED),
            (51.48587, 7.41639, Suspended, SUSPENDED),
            (51.28068, 6.77588, Suspended, SUSPENDED),
            (35.32857, 139.51611, Suspended, SUSPENDED),
            (35.61483, 140.11858, Suspended, SUSPENDED),
            (30.47144, 114.48962, Suspended, SUSPENDED),
            (6.24979, -75.56854, Concrete, SUBWAY),
            (8.98722, 38.76001, Concrete, LIGHT_RAIL),
            (22.15414, 113.55178, Concrete, LIGHT_RAIL),
            (51.50571, -0.08823, Concrete, 1),
            (-37.88656, 145.05973, Concrete, 1),
        ]
        .into_iter()
        .chain(junctions)
        {
            let mut found = false;
            let mut graph = timefly_railways::traffic::Networks::<false>::default();
            for c in nearby(lat, lon, 1000.)
                .into_iter()
                .filter(|c| INDEX[c.tile] != 0)
            {
                let t = tiles.entry(c.tile).or_insert_with(|| {
                    RawTile::parse(std::fs::read(root.join(format!("{}.rail", c.tile))).unwrap())
                        .unwrap()
                });
                let first = t.offset(c.slot) / 12;
                for (index, e) in t.0[HEADER + t.offset(c.slot)..HEADER + t.offset(c.slot + 1)]
                    .as_chunks::<12>()
                    .0
                    .iter()
                    .enumerate()
                {
                    let class = t.1[first + index] & !traffic::MARKS;
                    if class == 0 {
                        continue;
                    }
                    let word = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
                    let Some(deck) = urban::Survey::decode(word(8), word(10), class) else {
                        continue;
                    };
                    let point = |i| {
                        DVec2::new(
                            (c.lon - lon + f64::from(word(i) as i16) * 1e-5)
                                * lat.to_radians().cos(),
                            c.lat - lat + f64::from(word(i + 2) as i16) * 1e-5,
                        ) * 111_200.
                    };
                    let a = point(0);
                    let b = point(4);
                    let d = b - a;
                    let u = (-a.dot(d) / d.length_squared()).clamp(0., 1.);
                    found |= class == expected
                        && deck.style == style
                        && deck.at(u) >= 6.
                        && (a + u * d).length() < 10.;
                    if expected >= SUBWAY {
                        graph.add(
                            class,
                            vec![
                                Vec3::new(a.x as f32, deck.at(0.), a.y as f32),
                                Vec3::new(b.x as f32, deck.at(1.), b.y as f32),
                            ],
                        );
                    }
                }
            }
            assert!(found, "missing {style:?} service {expected} at {lat},{lon}");
            if expected >= SUBWAY {
                assert_eq!(
                    graph.nearby_service(expected, Vec3::Y * 10.),
                    Some(expected),
                    "no route at {lat},{lon}"
                );
                if junctions.contains(&(lat, lon, style, expected)) {
                    assert!(
                        matches!(graph.nearby_service(1, Vec3::Y * 10.), Some(1 | 3 | 4)),
                        "no concurrent mainline at {lat},{lon}"
                    );
                }
            }
        }
        for (lat, lon) in [
            (38.87, -99.32),
            (51.53, -0.12),
            (28.64, 77.22),
            (-33.87, 151.2),
            (-1.29, 36.82),
            (-34.6, -58.4),
        ] {
            let mut found = [false; 2];
            for c in nearby(lat, lon, RESERVE_RADIUS)
                .into_iter()
                .filter(|c| INDEX[c.tile] != 0)
            {
                let path = root.join(format!("{}.rail", c.tile));
                let t = RawTile::parse(std::fs::read(path).unwrap()).unwrap();
                for (i, edge) in t.0[HEADER + t.offset(c.slot)..HEADER + t.offset(c.slot + 1)]
                    .as_chunks::<12>()
                    .0
                    .iter()
                    .enumerate()
                {
                    if t.1[t.offset(c.slot) / 12 + i] == 0 {
                        continue;
                    }
                    let start = u16::from_le_bytes([edge[8], edge[9]]);
                    let end = u16::from_le_bytes([edge[10], edge[11]]);
                    found[0] |= active(start, end, CalendarYear::PRESENT);
                    found[1] |= active(start, end, CalendarYear(1950));
                }
            }
            assert_eq!(found, [true, true], "{lat},{lon}");
        }
        // New York's elevated lines in 1900: both tracks on Pearl Street, by the Brooklyn
        // Bridge, and the Bowery. The Long Island Rail Road's in Jamaica ran on the ground.
        // Chicago's Loop (mapped as one line) stood on columns too, and Berlin's Stadtbahn on
        // arches.
        for (lat, lon, tracks, mark) in [
            (40.7093, -74.0022, 2, traffic::ELEVATED),
            (40.7192, -73.9946, 2, traffic::ELEVATED),
            (40.6995, -73.8089, 2, 0),
            (41.8832, -87.6262, 1, traffic::ELEVATED),
            (52.5226, 13.4023, 1, traffic::ARCHES),
        ] {
            let mut marked = Vec::new();
            for c in nearby(lat, lon, 100.) {
                let t = tiles.entry(c.tile).or_insert_with(|| {
                    RawTile::parse(std::fs::read(root.join(format!("{}.rail", c.tile))).unwrap())
                        .unwrap()
                });
                let first = t.offset(c.slot) / 12;
                for (i, e) in t.0[HEADER + t.offset(c.slot)..HEADER + t.offset(c.slot + 1)]
                    .as_chunks::<12>()
                    .0
                    .iter()
                    .enumerate()
                {
                    let word = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
                    if !active(word(8), word(10), CalendarYear(1900)) {
                        continue;
                    }
                    let point = |i| {
                        DVec2::new(
                            (c.lon - lon + f64::from(word(i) as i16) * 1e-5)
                                * lat.to_radians().cos(),
                            c.lat - lat + f64::from(word(i + 2) as i16) * 1e-5,
                        ) * 111_200.
                    };
                    let (a, b) = (point(0), point(4));
                    let u = (-a.dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                    if a.lerp(b, u).length() < 30. {
                        marked.push(t.1[first + i] & (traffic::ELEVATED | traffic::ARCHES));
                    }
                }
            }
            assert!(marked.len() >= tracks, "{lat},{lon}: {marked:?}");
            assert!(marked.iter().all(|&m| m == mark), "{lat},{lon}: {marked:?}");
        }
    }

    #[test]
    fn original_rail_spans_follow_the_model_and_leave_adjacent_tracks_alone() {
        use crate::landmarks::{arches, bridges};
        use timefly_core::landmarks::params::Params;
        use timefly_core::landmarks::{standing_at, table::shipped};
        for (id, mid, half) in [
            ("williamsburg-bridge", 53., 1113.),
            ("manhattan-bridge", 48.6, 1044.5),
            ("hell-gate-bridge", 45., 450.),
        ] {
            let entry = shipped().entries.iter().find(|p| p.id == id).unwrap();
            let stage =
                standing_at(entry, timefly_core::deep_time::YearsBp::of_year(2026)).unwrap();
            let seat = crate::landmarks::Seat {
                approach_end_m: Some([4., 7.]),
                ground: None,
            };
            let profile: Box<dyn Fn(f32) -> f32> = match &stage.params {
                Params::ArchBridge(a) => Box::new(arches::rail_profile(a, &seat).unwrap()),
                Params::SuspensionBridge(b) => Box::new(bridges::rail_profile(b, &seat).unwrap()),
                other => panic!("{id}: {}", other.model()),
            };
            assert!((profile(0.) - mid).abs() < 0.01, "{id}");
            assert!((profile(-half) - 4.).abs() < 0.01);
            assert!((profile(half) - 7.).abs() < 0.01);
            assert!(crossing_track(id, 0., 3., -1.).is_some());
            assert!(crossing_track(id, 0., 3., 0.).is_none());
            assert!(crossing_track(id, 0., 95., 1.).is_none());
        }
        assert_eq!(
            crossing_track("forth-bridge", 40., 3., 1.),
            Some((2.4, 51.))
        );
        assert_eq!(
            crossing_track("paris-pont-de-bir-hakeim", 20., -1., -1.),
            Some((-2., 16.))
        );
    }
}
