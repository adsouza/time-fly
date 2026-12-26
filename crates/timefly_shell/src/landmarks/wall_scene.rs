//! The Great Wall in region worlds (landmark plan Task 10): the pieces that
//! [`timefly_core::landmarks::lines::for_region`] cuts from the shipped course, drawn from
//! [`walls::piece_model`] in tiers by distance, seated on the drawn ground, with colliders.
//!
//! - **Gather:** the terrain scene's grid and the fly's position.
//! - **Decide:** [`cell_tier`]: near cells ([`CELL_M`] squares holding a piece within the mid
//!   range) draw each piece on its own, Full within the full range, Mid beyond; farther cells,
//!   out to [`FAR_RANGE_M`], draw their pieces merged into one far mesh, so hundreds of
//!   kilometres of wall cost a few hundred draws.
//! - **Apply:** one entity per drawn piece or far cell, anchored at its origin
//!   ([`ScatterAnchor`]) and lowered by the Earth's curvature as seen from the fly, as the
//!   footprint landmarks are; a child per colour.
//!
//! Far cells are built a few a frame ([`CELLS_PER_FRAME`]), nearest first, so arriving in a
//! region of wall doesn't stall a frame.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Weak};

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::camera::visibility::RenderLayers;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::landmarks::lines::{self, Piece, Sections};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, curvature_drop_m, drawn_ground_m};

use super::models::{FULL_RANGE_M, Lod, MID_RANGE_M, Model};
use super::walls::piece_model;
use super::{COLLIDER_RANGE_M, material};
use crate::application::flight::FlyEye;
use crate::asset_retry::LateLoads;
use crate::scatter::ScatterAnchor;
use crate::scene::ModelLodScale;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::LandmarkObstacles;
use crate::terrain::TerrainScene;

/// The side (m) of the square cells the far wall merges into.
pub const CELL_M: f64 = 2_000.0;
/// How far (m) the wall draws at all: past this a 7 m wall is under a pixel.
pub const FAR_RANGE_M: f64 = 40_000.0;
/// The most far cells built in one frame.
pub const CELLS_PER_FRAME: usize = 6;

/// The baked Great Wall (`TFL1`, [`Sections::parse`]): a separate ODbL database from
/// OpenStreetMap (`data/README.md`).
pub const WALL_PATH: &str = "landmarks/great_wall.tfl";

/// The wall's sections, loaded from [`WALL_PATH`].
#[derive(Asset, TypePath)]
pub struct WallAsset(pub Sections);

#[derive(Default, TypePath)]
pub(super) struct WallLoader;

impl AssetLoader for WallLoader {
    type Asset = WallAsset;
    type Settings = ();
    type Error = io::Error;
    #[tracing::instrument(level = "debug", skip_all, fields(path = %load_context.path()), err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        load_context: &mut LoadContext<'_>,
    ) -> io::Result<WallAsset> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Sections::parse(&bytes)
            .map(|walls| WallAsset(walls.with_hadrians_wall()))
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{e:?}")))
    }
    fn extensions(&self) -> &[&str] {
        &["tfl"]
    }
}

/// The handle of the loaded wall.
#[derive(Resource)]
pub struct GreatWall(pub Handle<WallAsset>);

/// The loaded wall, for the systems that read it (the scene, captions and settlements).
#[derive(bevy::ecs::system::SystemParam)]
pub struct WallData<'w> {
    wall: Option<Res<'w, GreatWall>>,
    assets: Option<Res<'w, Assets<WallAsset>>>,
}

impl WallData<'_> {
    /// The wall's sections, once loaded.
    pub fn sections(&self) -> Option<&Sections> {
        let (wall, assets) = (self.wall.as_deref()?, self.assets.as_deref()?);
        assets.get(&wall.0).map(|a| &a.0)
    }
}

pub(super) fn load_wall(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(GreatWall(server.load(WALL_PATH)));
}

/// Asks again for the wall where its load failed for a passing reason.
pub(super) fn retry_wall(
    wall: Option<Res<GreatWall>>,
    server: Res<AssetServer>,
    time: Res<Time<Real>>,
    mut late: Local<LateLoads>,
) {
    late.retry(
        &server,
        wall.iter().map(|wall| &wall.0),
        time.elapsed_secs_f64(),
    );
}

/// How a cell draws at the fly's distance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellTier {
    /// Each piece on its own, Full or Mid.
    Pieces,
    /// Its pieces merged into one far mesh.
    Far,
    Hidden,
}

/// The tier of a cell whose nearest piece lies `d` m from the fly, with the piece-vs-far threshold
/// scaled by `lod_scale` (clamped to `[0, 1]`).
pub fn cell_tier_scaled(d: f64, lod_scale: f64) -> CellTier {
    let s = lod_scale.clamp(0.0, 1.0);
    if d <= MID_RANGE_M * s {
        CellTier::Pieces
    } else if d <= FAR_RANGE_M {
        CellTier::Far
    } else {
        CellTier::Hidden
    }
}

/// The tier of a cell whose nearest piece lies `d` m from the fly.
pub fn cell_tier(d: f64) -> CellTier {
    cell_tier_scaled(d, 1.0)
}

/// The tier of one piece of a near cell, `d` m from the fly, with the full-vs-mid threshold
/// scaled by `lod_scale` (clamped to `[0, 1]`).
pub fn piece_lod_scaled(d: f64, lod_scale: f64) -> Lod {
    let s = lod_scale.clamp(0.0, 1.0);
    if d <= FULL_RANGE_M * s {
        Lod::Full
    } else {
        Lod::Mid
    }
}

/// The tier of one piece of a near cell, `d` m from the fly.
pub fn piece_lod(d: f64) -> Lod {
    piece_lod_scaled(d, 1.0)
}

/// The distance (m) from `p` to the square `(lo, hi)`; 0 inside.
fn box_distance((lo, hi): (DVec2, DVec2), p: DVec2) -> f64 {
    (lo - p).max(p - hi).max(DVec2::ZERO).length()
}

/// The cell holding region-local `p`.
pub fn cell_of(p: DVec2) -> (i32, i32) {
    ((p.x / CELL_M).floor() as i32, (p.y / CELL_M).floor() as i32)
}

/// The merged far model of `pieces`, in mesh space less `origin`.
pub fn far_model(pieces: &[&Piece], origin: DVec3, ground: &dyn Fn(DVec2) -> f64) -> Model {
    let mut out = Model::default();
    for piece in pieces {
        out.extend(piece_model(piece, Lod::Far, origin, ground).0);
    }
    out
}

struct ShownPiece {
    piece: Piece,
    bounds: (DVec2, DVec2),
    origin: DVec3,
    drawn: Option<(Lod, Entity)>,
    /// The boxes of its full model, once built.
    boxes: Option<Arc<Vec<Obstacle>>>,
}

#[derive(Default)]
struct Cell {
    pieces: Vec<usize>,
    origin: DVec3,
    far: Option<Entity>,
}

/// A model's meshes, one per colour (sRGB).
type ColourMeshes = Vec<([u8; 3], Handle<Mesh>)>;

#[derive(Default)]
pub(super) struct WallScene {
    grid: Weak<RegionGrid>,
    pieces: Vec<ShownPiece>,
    cells: HashMap<(i32, i32), Cell>,
    meshes: HashMap<(usize, Lod), ColourMeshes>,
    far_meshes: HashMap<(i32, i32), ColourMeshes>,
    materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
}

impl WallScene {
    fn clear(&mut self, commands: &mut Commands) {
        let drawn = self.pieces.iter().filter_map(|p| p.drawn.map(|d| d.1));
        let far = self.cells.values().filter_map(|c| c.far);
        for e in drawn.chain(far).collect::<Vec<_>>() {
            commands.entity(e).despawn();
        }
        *self = WallScene {
            materials: std::mem::take(&mut self.materials),
            ..default()
        };
    }
}

/// The drawn ground (m) at region-local `p`.
fn ground_at(grid: &RegionGrid, settings: &LodSettings, p: DVec2) -> f64 {
    f64::from(drawn_ground_m(grid, settings, p.x, p.y, 0))
}

/// Spawn one anchored entity with a child per colour.
fn spawn(
    commands: &mut Commands,
    parts: &ColourMeshes,
    materials: &mut HashMap<[u8; 3], Handle<StandardMaterial>>,
    assets: &mut Assets<StandardMaterial>,
    name: String,
) -> Entity {
    let e = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            ScatterAnchor::default(),
            Name::new(name),
        ))
        .id();
    for (colour, mesh) in parts {
        let look = materials
            .entry(*colour)
            .or_insert_with(|| assets.add(material(*colour)))
            .clone();
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(look),
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(e),
        ));
    }
    e
}

/// Anchor `e` at region-local `origin`, lowered and tilted by the curvature as the fly sees it.
fn place(commands: &mut Commands, e: Entity, origin: DVec3, eye: DVec2) {
    let r = timefly_core::region::frame::EARTH_RADIUS_M;
    let off = origin.xz() - eye;
    let tilt = off / r;
    commands.entity(e).insert((
        ScatterAnchor {
            local_m: DVec3::new(
                origin.x,
                origin.y - curvature_drop_m(off.length()),
                origin.z,
            ),
        },
        Transform::from_rotation(
            Quat::from_rotation_z(-tilt.x as f32) * Quat::from_rotation_x(tilt.y as f32),
        ),
    ));
}

fn upload(model: &Model, meshes: &mut Assets<Mesh>) -> ColourMeshes {
    model
        .meshes()
        .into_iter()
        .map(|(c, m)| (c, meshes.add(m)))
        .collect()
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut state: Local<WallScene>,
    mut obstacles_out: ResMut<LandmarkObstacles>,
    wall: WallData,
    lod_scale: Option<Res<ModelLodScale>>,
) {
    let scale = f64::from(lod_scale.as_deref().map_or(1.0, ModelLodScale::scale));
    let fly = fly.spot();
    let s = &mut *state;
    // The region's pieces are cut once the wall has loaded.
    let Some(sections) = wall.sections() else {
        return;
    };
    let current = scene.as_ref().map(|v| Arc::downgrade(&v.grid));
    if current.as_ref().is_none_or(|g| !s.grid.ptr_eq(g)) {
        s.clear(&mut commands);
        if let Some(v) = scene.as_deref() {
            s.enter(v, sections);
        }
    }
    let (Some(fly), Some(v)) = (fly, scene) else {
        return;
    };
    if s.pieces.is_empty() {
        return;
    }
    let ground = |p: DVec2| ground_at(&v.grid, &v.settings, p);
    let mut out = WallOut {
        commands: &mut commands,
        meshes: &mut meshes,
        materials: &mut materials,
        obstacles: &mut obstacles_out.0,
        eye: fly.pos_m.xz(),
        ground: &ground,
        far_built: 0,
        lod_scale: scale,
    };
    for (key, d) in s.cells_by_distance(out.eye) {
        s.update_cell(key, cell_tier_scaled(d, scale), &mut out);
    }
}

/// What the wall's sync writes this frame, the fly's place and the drawn ground.
struct WallOut<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
    obstacles: &'a mut Vec<Obstacle>,
    eye: DVec2,
    ground: &'a dyn Fn(DVec2) -> f64,
    /// Far cells built so far this frame.
    far_built: usize,
    lod_scale: f64,
}

impl WallScene {
    /// Cuts the region's pieces (the Great Wall, then its city walls) into cells.
    fn enter(&mut self, v: &TerrainScene, sections: &Sections) {
        self.grid = Arc::downgrade(&v.grid);
        // The Great Wall, then the region's city walls (`settlement::walls`).
        let city_walls = timefly_core::settlement::city::walls::region_walls(&v.grid);
        for (i, piece) in lines::for_region(sections, &v.grid.spec)
            .into_iter()
            .chain(lines::for_region(&city_walls, &v.grid.spec))
            .enumerate()
        {
            let Some(&first) = piece.points.first() else {
                continue;
            };
            let origin = DVec3::new(first.x, ground_at(&v.grid, &v.settings, first), first.y);
            let cell = self.cells.entry(cell_of(first)).or_default();
            if cell.pieces.is_empty() {
                let (cx, cz) = cell_of(first);
                let c = DVec2::new(
                    (f64::from(cx) + 0.5) * CELL_M,
                    (f64::from(cz) + 0.5) * CELL_M,
                );
                cell.origin = DVec3::new(c.x, origin.y, c.y);
            }
            cell.pieces.push(i);
            self.pieces.push(ShownPiece {
                bounds: piece.bounds(0.0),
                piece,
                origin,
                drawn: None,
                boxes: None,
            });
        }
    }

    /// The cells with the distance (m) from `eye` to their nearest piece, nearest first.
    fn cells_by_distance(&self, eye: DVec2) -> Vec<((i32, i32), f64)> {
        let mut keys: Vec<((i32, i32), f64)> = self
            .cells
            .iter()
            .map(|(k, c)| {
                let d = c
                    .pieces
                    .iter()
                    .map(|&i| box_distance(self.pieces[i].bounds, eye))
                    .fold(f64::INFINITY, f64::min);
                (*k, d)
            })
            .collect();
        keys.sort_by(|a, b| a.1.total_cmp(&b.1));
        keys
    }

    /// Draws cell `key` in `tier`: its far mesh, or its pieces on their own.
    fn update_cell(&mut self, key: (i32, i32), tier: CellTier, out: &mut WallOut) {
        let WallScene {
            pieces,
            cells,
            meshes,
            far_meshes,
            materials,
            ..
        } = self;
        let cell = cells.get_mut(&key).expect("listed");
        // The far mesh: drawn only in the far tier, built nearest first, a few a frame.
        if tier == CellTier::Far {
            show_far(cell, key, pieces, far_meshes, materials, out);
        } else if let Some(e) = cell.far.take() {
            out.commands.entity(e).despawn();
        }
        // The pieces: each on its own in the near tier. While a far cell waits to be built
        // they stay as they were, so no stretch blinks out.
        let waiting = tier == CellTier::Far && cell.far.is_none();
        for &i in &cell.pieces {
            let shown = &mut pieces[i];
            let pd = box_distance(shown.bounds, out.eye);
            let want = match tier {
                CellTier::Pieces => Some(piece_lod_scaled(pd, out.lod_scale)),
                _ if waiting => shown.drawn.map(|x| x.0),
                _ => None,
            };
            if shown.drawn.map(|x| x.0) != want {
                redraw(i, shown, want, meshes, materials, out);
            }
            if let Some((_, e)) = shown.drawn {
                place(out.commands, e, shown.origin, out.eye);
            }
            if pd < COLLIDER_RANGE_M {
                let boxes = shown.boxes.get_or_insert_with(|| {
                    Arc::new(piece_model(&shown.piece, Lod::Full, shown.origin, out.ground).1)
                });
                out.obstacles.extend(boxes.iter().copied());
            }
        }
    }
}

/// Shows `cell`'s far mesh, building it if this frame still has room.
fn show_far(
    cell: &mut Cell,
    key: (i32, i32),
    pieces: &[ShownPiece],
    far_meshes: &mut HashMap<(i32, i32), ColourMeshes>,
    materials: &mut HashMap<[u8; 3], Handle<StandardMaterial>>,
    out: &mut WallOut,
) {
    if cell.far.is_none() {
        let parts = match far_meshes.get(&key) {
            Some(parts) => Some(parts.clone()),
            None if out.far_built < CELLS_PER_FRAME => {
                out.far_built += 1;
                let pieces: Vec<&Piece> = cell.pieces.iter().map(|&i| &pieces[i].piece).collect();
                let parts = upload(&far_model(&pieces, cell.origin, out.ground), out.meshes);
                far_meshes.insert(key, parts.clone());
                Some(parts)
            }
            None => None,
        };
        if let Some(parts) = parts {
            let name = format!("great wall cell {},{}", key.0, key.1);
            cell.far = Some(spawn(out.commands, &parts, materials, out.materials, name));
        }
    }
    if let Some(e) = cell.far {
        place(out.commands, e, cell.origin, out.eye);
    }
}

/// Replaces piece `i`'s entity with one drawn at `want` (none when hidden).
fn redraw(
    i: usize,
    shown: &mut ShownPiece,
    want: Option<Lod>,
    meshes: &mut HashMap<(usize, Lod), ColourMeshes>,
    materials: &mut HashMap<[u8; 3], Handle<StandardMaterial>>,
    out: &mut WallOut,
) {
    if let Some((_, e)) = shown.drawn.take() {
        out.commands.entity(e).despawn();
    }
    let Some(lod) = want else {
        return;
    };
    let parts = meshes.entry((i, lod)).or_insert_with(|| {
        let (model, boxes) = piece_model(&shown.piece, lod, shown.origin, out.ground);
        if lod == Lod::Full {
            shown.boxes = Some(Arc::new(boxes));
        }
        upload(&model, out.meshes)
    });
    let name = format!(
        "great wall {} {:.0}",
        shown.piece.section, shown.piece.start_m
    );
    let e = spawn(out.commands, parts, materials, out.materials, name);
    shown.drawn = Some((lod, e));
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::lines::{Build, Condition, Era, Look};

    #[test]
    fn the_shipped_wall_reaches_badaling() {
        use timefly_core::deep_time::YearsBp;
        let path = format!(
            "{}/../timefly/assets/{WALL_PATH}",
            env!("CARGO_MANIFEST_DIR")
        );
        let wall = Sections::parse(&std::fs::read(path).expect("the baked wall")).expect("TFL1");
        assert!(wall.sections().len() > 1_000);
        let caption = |year: i32| {
            lines::near(&wall, [40.354, 116.008], YearsBp::of_year(year), 1_000.0)
                .map(|(look, _)| lines::caption_text(&look))
        };
        assert_eq!(
            caption(2026).as_deref(),
            Some("Great Wall · Badaling, restored 1952–1957")
        );
        assert!(caption(1600).is_some_and(|c| c.starts_with("Great Wall · Ming wall")));
        assert_eq!(caption(1400), None);
    }

    /// Badaling in a headless app: near pieces drawn with colliders, far cells a few a frame.
    #[test]
    fn sync_draws_near_pieces_and_far_cells_round_the_fly() {
        use crate::fly_camera::FlyState;
        use crate::terrain::tests::scene::{region, scene_app};
        let path = format!(
            "{}/../timefly/assets/{WALL_PATH}",
            env!("CARGO_MANIFEST_DIR")
        );
        let wall = Sections::parse(&std::fs::read(path).expect("the baked wall")).expect("TFL1");
        let grid = region(40.354, 116.008, 2026, |_, _| 700.);
        let mut app = scene_app(&grid);
        app.init_asset::<WallAsset>();
        let handle = app
            .world_mut()
            .resource_mut::<Assets<WallAsset>>()
            .add(WallAsset(wall.with_hadrians_wall()));
        app.insert_resource(GreatWall(handle))
            .init_resource::<LandmarkObstacles>()
            .add_systems(Update, sync);
        app.update();
        let first = {
            let wall = &app
                .world()
                .resource::<Assets<WallAsset>>()
                .iter()
                .next()
                .unwrap()
                .1
                .0;
            lines::for_region(wall, &grid.spec)[0].points[0]
        };
        let named = |app: &mut App, prefix: &str| {
            app.world_mut()
                .query::<&Name>()
                .iter(app.world())
                .filter(|n| n.as_str().starts_with(prefix))
                .count()
        };
        app.init_resource::<FlyState>();
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(first.x, 900., first.y);
        app.update();
        let pieces = |app: &mut App| named(app, "great wall ") - named(app, "great wall cell");
        let near = pieces(&mut app);
        assert!(near > 0);
        // Far cells are built a few a frame.
        assert!((1..=CELLS_PER_FRAME).contains(&named(&mut app, "great wall cell")));
        assert!(!app.world().resource::<LandmarkObstacles>().0.is_empty());
        // From 20 km the wall near the start is far cells; its pieces go once they are built.
        app.world_mut().resource_mut::<FlyState>().pos_m =
            DVec3::new(first.x + 20_000., 900., first.y);
        for _ in 0..30 {
            app.update();
        }
        assert!(named(&mut app, "great wall cell") > 0);
        assert!(pieces(&mut app) < near);
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(named(&mut app, "great wall"), 0);
    }

    #[test]
    fn tiers_by_distance() {
        assert_eq!(cell_tier(0.0), CellTier::Pieces);
        assert_eq!(cell_tier(MID_RANGE_M + 1.0), CellTier::Far);
        assert_eq!(cell_tier(FAR_RANGE_M + 1.0), CellTier::Hidden);
        assert_eq!(piece_lod(100.0), Lod::Full);
        assert_eq!(piece_lod(FULL_RANGE_M + 1.0), Lod::Mid);

        assert_eq!(
            cell_tier_scaled(MID_RANGE_M * 0.5 + 1.0, 0.5),
            CellTier::Far
        );
        assert_eq!(cell_tier_scaled(FAR_RANGE_M, 0.3), CellTier::Far);
        assert_eq!(cell_tier_scaled(FAR_RANGE_M + 1.0, 0.3), CellTier::Hidden);
        assert_eq!(piece_lod_scaled(FULL_RANGE_M * 0.5 + 1.0, 0.5), Lod::Mid);
        assert_eq!(piece_lod_scaled(FULL_RANGE_M * 0.5, 0.5), Lod::Full);
    }

    #[test]
    fn cells_and_box_distance() {
        assert_eq!(cell_of(DVec2::new(1_999.0, -1.0)), (0, -1));
        let b = (DVec2::new(0.0, 0.0), DVec2::new(10.0, 10.0));
        assert_eq!(box_distance(b, DVec2::new(5.0, 5.0)), 0.0);
        assert_eq!(box_distance(b, DVec2::new(13.0, 14.0)), 5.0);
    }

    #[test]
    fn far_cells_merge_their_pieces() {
        let piece = |x0: f64| Piece {
            section: 0,
            era: Era::Ming,
            build: Build::Masonry,
            look: Look {
                era: Era::Ming,
                condition: Condition::Standing,
                towers: true,
                caption: String::new(),
            },
            points: (0..=10)
                .map(|i| DVec2::new(x0 + 20.0 * f64::from(i), 0.0))
                .collect(),
            start_m: x0,
            before: None,
            after: None,
            inside: None,
        };
        let (a, b) = (piece(0.0), piece(200.0));
        let flat = |_: DVec2| 10.0;
        let one = far_model(&[&a], DVec3::ZERO, &flat).triangles().count();
        let two = far_model(&[&a, &b], DVec3::ZERO, &flat);
        assert!(one > 0);
        let other = far_model(&[&b], DVec3::ZERO, &flat).triangles().count();
        assert_eq!(two.triangles().count(), one + other);
        // One mesh per colour, however many pieces.
        assert_eq!(
            two.meshes().len(),
            far_model(&[&a], DVec3::ZERO, &flat).meshes().len()
        );
    }
}
