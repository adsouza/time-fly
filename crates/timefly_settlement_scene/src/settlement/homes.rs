//! People's homes, open to the fly: near it, some of the buildings of a settlement stand with
//! windows open, and it can go in by one and leave by any other. What a home is like inside is
//! [`timefly_homes`]'s; this module picks the buildings, has their insides made off the main
//! thread, draws them, and tells the flight of their rooms ([`Underground::homes`]) and of what
//! is solid there ([`solid`]).
//!
//! **Nothing is kept of a home that has shut.** Its rooms come from its building's seed, place
//! and year alone, so the fly finds them as they were when it comes back.
//!
//! The building itself stays the settlements' entity ([`super::pools`]): only its mesh is
//! changed for one with the open windows cut through ([`swap_meshes`]).

mod mirror;
mod solid;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::math::{DQuat, DVec2, DVec3};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::deep_time::YearCe;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::flight::underground::Room;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::world_parts::{WorldPart, world_part};
use timefly_core::terrain::{LodSettings, drawn_ground_m};
use timefly_homes::build::{Hour, Inside, Space, habits, inside};
use timefly_homes::facade::pcg;
pub use timefly_homes::layout::Role;
use timefly_homes::patch::Surface;
use timefly_homes::plan::Site;
use timefly_homes::style::Place;
use timefly_homes::texture::{Texture, texture};
use timefly_settlement::tiles::{Band, PlacedBuilding, SettlementTileKey};
use timefly_shell::night::{Night, night_gain};

use super::finishes::Finish;
use super::kits::{Facade, shipped_kits};
use super::meshes::{MESHES, balconies};
use super::pools::SettlementAssets;
use super::tiles::{SettlementTileSystems, SettlementTiles};
use crate::application::flight::FlyEye;
use crate::application::view::Underground;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::BoxObstacles;
use crate::scene::{HOME_LAYER, PlantView, TERRAIN_LAYER};

/// How far (m) from the fly homes are opened.
const OPEN_M: f64 = 60.0;
/// An open home stays open this much farther (m), so that a fly on the line does not have its
/// windows come and go.
const KEEP_M: f64 = 15.0;
/// At most this many buildings stand open at once, the nearest.
const MOST: usize = if cfg!(target_arch = "wasm32") { 4 } else { 8 };
/// One building in this many has its windows open.
const ONE_IN: u32 = 2;
/// Within this far (m) of a home the fly meets its furniture and its inner walls too.
const INNER_M: f64 = 5.0;
/// The buildings near the fly are looked over again once it has moved this far (m).
const LOOK_AGAIN_M: f64 = 4.0;
/// A home is made anew once the night has come this much nearer or gone (0 to 1).
const DUSK: f32 = 0.15;

pub struct HomesPlugin;

impl Plugin for HomesPlugin {
    #[tracing::instrument(name = "HomesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<Underground>()
            .init_resource::<Homes>()
            .init_resource::<BoxObstacles>()
            .add_systems(
                PostUpdate,
                (open_homes, mirror::reflect)
                    .chain()
                    .after(SettlementTileSystems)
                    .before(RenderOriginSystems),
            );
    }
}

/// A building of a tile's layout.
type Key = (SettlementTileKey, usize);

/// Where a building stands: the way from its own axes to the region's.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stand {
    foot: DVec3,
    yaw: f64,
}

impl Stand {
    fn of(b: &PlacedBuilding) -> Self {
        let [x, z] = b.building.footprint.centre;
        Self {
            foot: DVec3::new(x, f64::from(b.ground_m), z),
            yaw: b.building.footprint.yaw,
        }
    }

    fn turn(&self) -> DQuat {
        DQuat::from_rotation_y(self.yaw)
    }

    fn region(&self, p: Vec3) -> DVec3 {
        self.foot + self.turn() * p.as_dvec3()
    }

    fn own(&self, p: DVec3) -> Vec3 {
        (self.turn().inverse() * (p - self.foot)).as_vec3()
    }

    /// How far (m) `p` is from a building here, of half the size `half` and `height_m` high; what
    /// is under its foot is level with it.
    fn away(&self, half: DVec2, height_m: f64, p: DVec3) -> f64 {
        let own = self.own(p).as_dvec3();
        let beside = (own.xz().abs() - half).max(DVec2::ZERO).length();
        beside.hypot((own.y - height_m).max(0.0))
    }
}

/// What an open home has, on the entity it is drawn under: for the pictures' tour.
#[derive(Component, Clone, Debug, Default)]
pub struct HomeRooms {
    pub rooms: Vec<(Role, Room)>,
    /// The middle of each looking glass and the way it faces, in the region.
    pub glasses: Vec<(DVec3, Vec3)>,
}

/// A building standing open.
struct Open {
    stand: Stand,
    /// Half its footprint, and its height (m).
    half: DVec2,
    height_m: f64,
    /// Its tile, which goes when the tile is dropped.
    tile: Entity,
    /// The mesh it is drawn with, and its own with no window open.
    cut: Handle<Mesh>,
    whole: Handle<Mesh>,
    root: Entity,
    rooms: Vec<Room>,
    /// The boxes its walls stand in for, and those instead.
    own: Vec<Obstacle>,
    outer: Vec<Obstacle>,
    inner: Vec<Obstacle>,
    glasses: Vec<mirror::Hung>,
    night: f32,
}

impl Open {
    /// How far (m) `p` is from it.
    fn away(&self, p: DVec3) -> f64 {
        self.stand.away(self.half, self.height_m, p)
    }
}

/// The home being made.
struct Making {
    key: Key,
    tile: Entity,
    night: f32,
    task: Task<Option<Inside>>,
}

/// The homes near the fly.
#[derive(Resource, Default)]
struct Homes {
    /// The settlements' generation they belong to.
    generation: u64,
    open: BTreeMap<Key, Open>,
    making: Option<Making>,
    /// Buildings that turned out to have no way in.
    shut: HashSet<Key>,
    looked: Option<(DVec3, u64)>,
    /// The buildings to open, nearest first.
    wanted: Vec<Key>,
    boxes: solid::Boxes,
    paints: Option<Paints>,
    /// The surfaces' textures, made once off the main thread, for `paints`.
    textures: Option<Task<Textures>>,
    mirror: mirror::Mirror,
}

/// Each surface's texture, if it has one.
type Textures = Vec<(Surface, Option<Texture>)>;

/// What the homes are drawn in.
struct Paints {
    surfaces: HashMap<Surface, Handle<StandardMaterial>>,
    outside: Handle<StandardMaterial>,
}

/// What the homes are drawn with.
#[derive(SystemParam)]
struct Drawing<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
}

/// Opens the homes the fly comes near and shuts those it has left.
fn open_homes(
    mut commands: Commands,
    (view, fly, night): (Option<Res<PlantView>>, FlyEye, Option<Res<Night>>),
    (tiles, kit): (Res<SettlementTiles>, Option<Res<SettlementAssets>>),
    mut assets: Drawing,
    (mut underground, mut boxes): (ResMut<Underground>, ResMut<BoxObstacles>),
    mut homes: ResMut<Homes>,
    mut drawn: Query<&mut Mesh3d>,
) {
    let homes = &mut *homes;
    let mut changed = false;
    if homes.generation != tiles.generation {
        changed = homes.shut_all(&mut commands);
        homes.generation = tiles.generation;
    }
    let spot = fly.spot().map(|s| s.pos_m);
    if let (Some(view), Some(kit), Some(fly)) = (view, kit, spot) {
        let night = night.map_or(0.0, |n| n.0);
        homes.look_round(&tiles, fly);
        changed |= homes.shut_far(&mut commands, &tiles, &mut drawn, (fly, night));
        changed |= homes.finish(&mut commands, &tiles, &kit, &mut assets);
        homes.start(&tiles, &kit, &assets.meshes, &view, night);
        homes.swap_meshes(&tiles, &mut drawn);
        homes.publish_boxes(&tiles, &mut boxes, fly, changed);
    }
    if changed {
        let rooms = homes.open.values().flat_map(|h| &h.rooms);
        underground.homes.0 = rooms.copied().collect();
    }
}

/// Whether the people of the building `b` have their windows open: only buildings drawn as their
/// own forms can.
fn airs(b: &PlacedBuilding) -> bool {
    b.band != Band::CityBlock
        && pcg(b.seed ^ 0x51a7_33c5).is_multiple_of(ONE_IN)
        && balconies::variant(b.mesh, &b.building, false).is_none()
}

fn away(b: &PlacedBuilding, p: DVec3) -> f64 {
    let half = DVec2::from(b.building.footprint.half);
    Stand::of(b).away(half, f64::from(b.building.height_m), p)
}

impl Homes {
    /// Shuts every home: the region is another. Whether any stood open.
    fn shut_all(&mut self, commands: &mut Commands) -> bool {
        let any = !self.open.is_empty();
        for (_, home) in std::mem::take(&mut self.open) {
            commands.entity(home.root).despawn();
        }
        self.making = None;
        self.shut.clear();
        self.looked = None;
        self.wanted.clear();
        any
    }

    /// Picks the buildings to open anew once the fly has moved or a tile has come or gone.
    fn look_round(&mut self, tiles: &SettlementTiles, fly: DVec3) {
        let seen = tiles.shown_revision;
        if self
            .looked
            .is_some_and(|(at, tiles)| at.distance(fly) < LOOK_AGAIN_M && tiles == seen)
        {
            return;
        }
        self.looked = Some((fly, seen));
        let mut near: Vec<(f64, Key)> = Vec::new();
        for (key, tile) in &tiles.shown {
            if key.distance_m(fly.xz()) > OPEN_M {
                continue;
            }
            for (k, b) in tile.layout.buildings.iter().enumerate() {
                // Few are near: the cheapest question first.
                let centre = DVec2::from(b.building.footprint.centre);
                if (centre - fly.xz()).abs().max_element() > OPEN_M + 60.0 || !airs(b) {
                    continue;
                }
                let (d, key) = (away(b, fly), (*key, k));
                if d < OPEN_M && !self.shut.contains(&key) {
                    near.push((d, key));
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(MOST);
        self.wanted = near.into_iter().map(|(_, key)| key).collect();
    }

    /// Shuts the homes that are far off, or are lit for another hour. Whether there were any.
    fn shut_far(
        &mut self,
        commands: &mut Commands,
        tiles: &SettlementTiles,
        drawn: &mut Query<&mut Mesh3d>,
        (fly, night): (DVec3, f32),
    ) -> bool {
        let full = self.open.len() >= MOST;
        let wanted = &self.wanted;
        let gone: Vec<Key> = self
            .open
            .iter()
            .filter(|(key, home)| {
                let away = home.away(fly);
                let shown = tiles.shown.get(&key.0);
                shown.is_none_or(|t| t.entity != home.tile)
                    || away > OPEN_M + KEEP_M
                    || (full && !wanted.contains(key))
                    || (away > 1.0 && (night - home.night).abs() > DUSK)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in &gone {
            let Some(home) = self.open.remove(key) else {
                continue;
            };
            commands.entity(home.root).despawn();
            if let Some(mut mesh) = drawn_as(tiles, *key).and_then(|e| drawn.get_mut(e).ok())
                && mesh.0 == home.cut
            {
                mesh.0 = home.whole;
            }
        }
        !gone.is_empty()
    }

    /// Has the inside of the nearest building wanted made, one at a time.
    fn start(
        &mut self,
        tiles: &SettlementTiles,
        kit: &SettlementAssets,
        meshes: &Assets<Mesh>,
        view: &PlantView,
        night: f32,
    ) {
        if self.making.is_some() || self.open.len() >= MOST {
            return;
        }
        if self.paints.is_none() && self.textures.is_none() && !self.wanted.is_empty() {
            let all = async { Surface::ALL.map(|s| (s, texture(s))).to_vec() };
            self.textures = Some(AsyncComputeTaskPool::get().spawn(all));
        }
        let next = self.wanted.iter().find(|key| {
            !self.open.contains_key(key)
                && !self.shut.contains(key)
                && drawn_as(tiles, **key).is_some()
        });
        let Some(&key) = next else { return };
        let Some(tile) = tiles.shown.get(&key.0) else {
            return;
        };
        let b = tile.layout.buildings[key.1];
        let Some(form) = meshes.get(&kit.forms[usize::from(b.mesh)]) else {
            self.shut.insert(key);
            return;
        };
        let spec = &view.grid.spec;
        let order = Order {
            form: form.clone(),
            part: world_part(render_to_geo(spec.center), spec.snapshot),
            year: spec.snapshot.date(),
            grid: Arc::clone(&view.grid),
            settings: view.settings,
            neighbours: neighbours(tiles, &b),
            hour: Hour {
                night,
                gain: night_gain(night),
            },
            b,
        };
        self.making = Some(Making {
            key,
            tile: tile.entity,
            night,
            task: AsyncComputeTaskPool::get().spawn(async move { order.make() }),
        });
    }

    /// Draws the home that has been made since the last frame. Whether there was one.
    fn finish(
        &mut self,
        commands: &mut Commands,
        tiles: &SettlementTiles,
        kit: &SettlementAssets,
        assets: &mut Drawing,
    ) -> bool {
        if self.paints.is_none() {
            let made = self.textures.as_mut();
            let Some(made) = made.and_then(|t| block_on(poll_once(t))) else {
                return false;
            };
            self.textures = None;
            self.paints = Some(Paints::new(&mut assets.materials, &mut assets.images, made));
        }
        let Some(done) = self
            .making
            .as_mut()
            .and_then(|m| block_on(poll_once(&mut m.task)))
        else {
            return false;
        };
        let Some(Making {
            key, tile, night, ..
        }) = self.making.take()
        else {
            return false;
        };
        let Some(inside) = done else {
            self.shut.insert(key);
            // Another may be opened in its place.
            self.looked = None;
            return false;
        };
        let shown = tiles.shown.get(&key.0).filter(|t| t.entity == tile);
        let (Some(shown), Some(paints)) = (shown, &self.paints) else {
            return false;
        };
        let b = &shown.layout.buildings[key.1];
        let stand = Stand::of(b);
        let own: Vec<Obstacle> = b.obstacles().collect();
        let (root, glasses) = spawn(commands, assets, paints, &mut self.mirror, stand, &inside);
        let home = Open {
            stand,
            half: DVec2::from(b.building.footprint.half),
            height_m: f64::from(b.building.height_m),
            tile,
            cut: assets.meshes.add(inside.cut),
            whole: kit.forms[usize::from(b.mesh)].clone(),
            root,
            rooms: inside.spaces.iter().map(|s| room(&stand, s)).collect(),
            outer: solid::outer(&stand, &own, &inside.hollow, &inside.outer),
            inner: solid::placed(&stand, &inside.inner),
            own,
            glasses,
            night,
        };
        self.open.insert(key, home);
        true
    }

    /// Draws every open building with its windows cut through. The settlements spawn a building's
    /// entity afresh when it comes back into its tier, so this is looked at each frame.
    fn swap_meshes(&self, tiles: &SettlementTiles, drawn: &mut Query<&mut Mesh3d>) {
        for (key, home) in &self.open {
            if let Some(mut mesh) = drawn_as(tiles, *key).and_then(|e| drawn.get_mut(e).ok())
                && mesh.0 != home.cut
            {
                mesh.0 = home.cut.clone();
            }
        }
    }

    /// Puts what is solid of the open homes in the settlements' boxes.
    fn publish_boxes(
        &mut self,
        tiles: &SettlementTiles,
        boxes: &mut BoxObstacles,
        fly: DVec3,
        changed: bool,
    ) {
        let near = |(key, home): (&Key, &Open)| (home.away(fly) < INNER_M).then_some(*key);
        let entered: Vec<Key> = self.open.iter().filter_map(near).collect();
        let homes: Vec<solid::Instead> = self
            .open
            .iter()
            .filter_map(|(key, home)| {
                Some(solid::Instead {
                    tile: &tiles.shown.get(&key.0)?.obstacles,
                    own: &home.own,
                    outer: &home.outer,
                    inner: if entered.contains(key) {
                        &home.inner
                    } else {
                        &[]
                    },
                })
            })
            .collect();
        self.boxes.publish(boxes, &homes, entered, changed);
    }
}

/// The entity a building is drawn in full as, if it is.
fn drawn_as(tiles: &SettlementTiles, (key, k): Key) -> Option<Entity> {
    tiles.shown.get(&key)?.full.get(k).copied().flatten()
}

/// The boxes of the buildings beside `b`, which may stand before its windows.
fn neighbours(tiles: &SettlementTiles, b: &PlacedBuilding) -> Vec<Obstacle> {
    let at = DVec2::from(b.building.footprint.centre);
    let reach = DVec2::from(b.building.footprint.half).length() + 2.0;
    let own: Vec<Obstacle> = b.obstacles().collect();
    let tiles = tiles.shown.iter().filter(|(k, _)| k.distance_m(at) < reach);
    tiles
        .flat_map(|(_, t)| t.obstacles.iter())
        .filter(|o| o.ground_distance_within(at, reach).is_some() && !own.contains(o))
        .copied()
        .collect()
}

/// All that the inside of a building is made from.
struct Order {
    b: PlacedBuilding,
    form: Mesh,
    part: WorldPart,
    year: YearCe,
    grid: Arc<RegionGrid>,
    settings: LodSettings,
    neighbours: Vec<Obstacle>,
    hour: Hour,
}

impl Order {
    fn make(&self) -> Option<Inside> {
        let b = &self.b;
        let stand = Stand::of(b);
        let family = shipped_kits().family(b.kit);
        let place = Place {
            kit: &family.id,
            form: MESHES[usize::from(b.mesh)],
            part: self.part,
            year: self.year,
        };
        // A finish of its own has no windows painted on (`settlement.wesl`).
        let plain = Design::from_form(b.building.form).and_then(|d| Finish::of(d, &family.id));
        let facade = match plain {
            Some(_) => Facade::Plain,
            None => family.material(b.building.material).facade,
        };
        let ground = |p: DVec3| f64::from(drawn_ground_m(&self.grid, &self.settings, p.x, p.z, 0));
        let half = DVec2::from(b.building.footprint.half).as_vec2();
        let edge = (0..16).map(|k| {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 16.0).sin_cos();
            // Out to the footprint's edge.
            let p = Vec2::new(s, c) / s.abs().max(c.abs()) * half;
            ground(stand.region(Vec3::new(p.x, 0.0, p.y))) - stand.foot.y
        });
        let (modern, bath) = habits(&place, b.seed);
        let site = Site {
            form: b.mesh,
            mesh: &self.form,
            scale: Vec3::new(2.0 * half.x, b.building.height_m, 2.0 * half.y),
            seed: b.seed,
            facade,
            rise_m: edge.fold(0.0, f64::max) as f32,
            modern,
            bath,
            clear: &|p| {
                let p = stand.region(p);
                p.y > ground(p) + 0.2 && !self.neighbours.iter().any(|o| o.holds(p, 0.25))
            },
        };
        inside(&site, &place, self.hour)
    }
}

/// The room of the flight's that `s` is, in the region: along its longer side.
fn room(stand: &Stand, s: &Space) -> Room {
    let (size, mid) = (s.plan.size(), s.plan.mid());
    let long = usize::from(size.y > size.x);
    let mut along = Vec2::ZERO;
    along[long] = size[long] / 2.0;
    let end = |p: Vec2| stand.region(Vec3::new(p.x, s.y[0], p.y));
    Room {
        ends: [end(mid - along), end(mid + along)],
        half_width_m: f64::from(size[1 - long]) / 2.0,
        height_m: f64::from(s.y[1] - s.y[0]),
    }
}

/// Draws a home at `stand`: its root, and its looking glasses.
fn spawn(
    commands: &mut Commands,
    assets: &mut Drawing,
    paints: &Paints,
    mirror: &mut mirror::Mirror,
    stand: Stand,
    inside: &Inside,
) -> (Entity, Vec<mirror::Hung>) {
    let root = commands
        .spawn((
            Name::new("Home"),
            ScatterAnchor {
                local_m: stand.foot,
            },
            Transform::from_rotation(stand.turn().as_quat()),
            Visibility::Inherited,
        ))
        .id();
    let indoors = RenderLayers::from_layers(&[TERRAIN_LAYER, HOME_LAYER]);
    for (surface, mesh) in &inside.meshes {
        commands.spawn((
            Mesh3d(assets.meshes.add(mesh.clone())),
            MeshMaterial3d(paints.surfaces[surface].clone()),
            indoors.clone(),
            NotShadowCaster,
            ChildOf(root),
        ));
    }
    if let Some(mesh) = &inside.outside {
        commands.spawn((
            Mesh3d(assets.meshes.add(mesh.clone())),
            MeshMaterial3d(paints.outside.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            NotShadowCaster,
            ChildOf(root),
        ));
    }
    let hang = |(m, space): &_| mirror.hang(commands, assets, root, (stand, m, space));
    let hung: Vec<mirror::Hung> = inside.mirrors.iter().map(hang).collect();
    let rooms = inside.spaces.iter().map(|s| (s.role, room(&stand, s)));
    commands.entity(root).insert(HomeRooms {
        rooms: rooms.collect(),
        glasses: hung.iter().map(mirror::Hung::place).collect(),
    });
    (root, hung)
}

impl Paints {
    fn new(
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
        textures: Textures,
    ) -> Self {
        // The rooms' light is worked out with them, in their colours.
        let mut paint = |(surface, texture): (Surface, Option<Texture>)| {
            let texture = texture.map(|t| images.add(pattern(t)));
            let material = StandardMaterial {
                base_color_texture: texture,
                unlit: true,
                ..default()
            };
            (surface, materials.add(material))
        };
        Self {
            surfaces: textures.into_iter().map(&mut paint).collect(),
            outside: materials.add(StandardMaterial {
                perceptual_roughness: 0.8,
                reflectance: 0.2,
                ..default()
            }),
        }
    }
}

/// A surface's pattern: its side, its sizes and their texels.
fn pattern((side, levels, data): (u32, u32, Vec<u8>)) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests;
