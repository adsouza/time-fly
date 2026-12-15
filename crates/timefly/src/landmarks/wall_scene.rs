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
use crate::scatter::ScatterAnchor;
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

/// How a cell draws at the fly's distance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellTier {
    /// Each piece on its own, Full or Mid.
    Pieces,
    /// Its pieces merged into one far mesh.
    Far,
    Hidden,
}

/// The tier of a cell whose nearest piece lies `d` m from the fly.
pub fn cell_tier(d: f64) -> CellTier {
    if d <= MID_RANGE_M {
        CellTier::Pieces
    } else if d <= FAR_RANGE_M {
        CellTier::Far
    } else {
        CellTier::Hidden
    }
}

/// The tier of one piece of a near cell, `d` m from the fly.
pub fn piece_lod(d: f64) -> Lod {
    if d <= FULL_RANGE_M {
        Lod::Full
    } else {
        Lod::Mid
    }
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

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut state: Local<WallScene>,
    mut obstacles_out: ResMut<LandmarkObstacles>,
    wall: WallData,
) {
    let fly = fly.spot();
    let s = &mut *state;
    // The region's pieces are cut once the wall has loaded.
    let Some(sections) = wall.sections() else {
        return;
    };
    let current = scene.as_ref().map(|v| Arc::downgrade(&v.grid));
    if current.as_ref().is_none_or(|g| !s.grid.ptr_eq(g)) {
        s.clear(&mut commands);
        if let Some(v) = scene.as_ref() {
            s.grid = Arc::downgrade(&v.grid);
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
                let cell = s.cells.entry(cell_of(first)).or_default();
                if cell.pieces.is_empty() {
                    let (cx, cz) = cell_of(first);
                    let c = DVec2::new(
                        (f64::from(cx) + 0.5) * CELL_M,
                        (f64::from(cz) + 0.5) * CELL_M,
                    );
                    cell.origin = DVec3::new(c.x, origin.y, c.y);
                }
                cell.pieces.push(i);
                s.pieces.push(ShownPiece {
                    bounds: piece.bounds(0.0),
                    piece,
                    origin,
                    drawn: None,
                    boxes: None,
                });
            }
        }
    }
    let (Some(fly), Some(v)) = (fly, scene) else {
        return;
    };
    if s.pieces.is_empty() {
        return;
    }
    let eye = fly.pos_m.xz();
    let ground = |p: DVec2| ground_at(&v.grid, &v.settings, p);
    let mut far_built = 0;
    let mut keys: Vec<((i32, i32), f64)> = s
        .cells
        .iter()
        .map(|(k, c)| {
            let d = c
                .pieces
                .iter()
                .map(|&i| box_distance(s.pieces[i].bounds, eye))
                .fold(f64::INFINITY, f64::min);
            (*k, d)
        })
        .collect();
    keys.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (key, d) in keys {
        let tier = cell_tier(d);
        let cell = s.cells.get_mut(&key).expect("listed");
        // The far mesh: drawn only in the far tier, built nearest first, a few a frame.
        if tier == CellTier::Far {
            if cell.far.is_none() {
                let parts = match s.far_meshes.get(&key) {
                    Some(parts) => Some(parts.clone()),
                    None if far_built < CELLS_PER_FRAME => {
                        far_built += 1;
                        let pieces: Vec<&Piece> =
                            cell.pieces.iter().map(|&i| &s.pieces[i].piece).collect();
                        let parts = upload(&far_model(&pieces, cell.origin, &ground), &mut meshes);
                        s.far_meshes.insert(key, parts.clone());
                        Some(parts)
                    }
                    None => None,
                };
                if let Some(parts) = parts {
                    let name = format!("great wall cell {},{}", key.0, key.1);
                    cell.far = Some(spawn(
                        &mut commands,
                        &parts,
                        &mut s.materials,
                        &mut materials,
                        name,
                    ));
                }
            }
            if let Some(e) = cell.far {
                place(&mut commands, e, cell.origin, eye);
            }
        } else if let Some(e) = cell.far.take() {
            commands.entity(e).despawn();
        }
        // The pieces: each on its own in the near tier. While a far cell waits to be built
        // they stay as they were, so no stretch blinks out.
        for &i in &cell.pieces {
            let shown = &mut s.pieces[i];
            let pd = box_distance(shown.bounds, eye);
            let want = match tier {
                CellTier::Pieces => Some(piece_lod(pd)),
                CellTier::Far if cell.far.is_none() => shown.drawn.map(|x| x.0),
                _ => None,
            };
            if shown.drawn.map(|x| x.0) != want {
                if let Some((_, e)) = shown.drawn.take() {
                    commands.entity(e).despawn();
                }
                if let Some(lod) = want {
                    let parts = s.meshes.entry((i, lod)).or_insert_with(|| {
                        let (model, boxes) = piece_model(&shown.piece, lod, shown.origin, &ground);
                        if lod == Lod::Full {
                            shown.boxes = Some(Arc::new(boxes));
                        }
                        upload(&model, &mut meshes)
                    });
                    let name = format!(
                        "great wall {} {:.0}",
                        shown.piece.section, shown.piece.start_m
                    );
                    let e = spawn(&mut commands, parts, &mut s.materials, &mut materials, name);
                    shown.drawn = Some((lod, e));
                }
            }
            if let Some((_, e)) = shown.drawn {
                place(&mut commands, e, shown.origin, eye);
            }
            if pd < COLLIDER_RANGE_M {
                let boxes = shown.boxes.get_or_insert_with(|| {
                    Arc::new(piece_model(&shown.piece, Lod::Full, shown.origin, &ground).1)
                });
                obstacles_out.0.extend(boxes.iter().copied());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::lines::{Build, Condition, Era, Look};

    #[test]
    fn the_shipped_wall_reaches_badaling() {
        use timefly_core::deep_time::YearsBp;
        let path = format!("{}/assets/{WALL_PATH}", env!("CARGO_MANIFEST_DIR"));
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

    #[test]
    fn tiers_by_distance() {
        assert_eq!(cell_tier(0.0), CellTier::Pieces);
        assert_eq!(cell_tier(MID_RANGE_M + 1.0), CellTier::Far);
        assert_eq!(cell_tier(FAR_RANGE_M + 1.0), CellTier::Hidden);
        assert_eq!(piece_lod(100.0), Lod::Full);
        assert_eq!(piece_lod(FULL_RANGE_M + 1.0), Lod::Mid);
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
