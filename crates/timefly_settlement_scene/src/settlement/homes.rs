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
//! changed for one with the open windows cut through ([`Homes::swap_meshes`]). A mapped building
//! is part of its chunk's mesh, and is taken out of it for a mesh of its own ([`mapped`]).

pub(super) mod fires;
mod half_doors;
mod mapped;
mod mirror;
pub(super) mod people;
mod solid;
mod stalls;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::{DQuat, DVec2, DVec3};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::deep_time::YearCe;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::flight::underground::Room;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::biome_at;
use timefly_core::settlement::city::street_detail::{KERB_M, SIDEWALKS_FROM_CE};
use timefly_core::settlement::world_parts::{WorldPart, world_part};
use timefly_core::terrain::{LodSettings, drawn_ground_m};
use timefly_homes::broadcast::Programme;
use timefly_homes::build::{Hour, Inside, Space, habits, inside};
use timefly_homes::facade::{Rect, pcg};
pub use timefly_homes::layout::Role;
use timefly_homes::market;
use timefly_homes::patch::Surface;
pub use timefly_homes::people::Doing;
use timefly_homes::plan::Site;
use timefly_homes::saloon;
use timefly_homes::shell::{balconied, shell};
pub use timefly_homes::stock::Piece as Fitting;
use timefly_homes::style::{Place, Warmth};
use timefly_homes::texture::{Textures, textures};
use timefly_materials::firelight::FirelightMaterial;
use timefly_settlement::reach::SITE_REACH_M;
use timefly_settlement::roads::paved_m;
use timefly_settlement::street_detail::Piece;
use timefly_settlement::tiles::{Band, PlacedBuilding, SettlementTileKey};
use timefly_shell::night::{Night, night_gain};
use timefly_shell::people::PersonMaterial;

use self::stalls::Stall;
use super::darks::{OpenShops, ShopKey, darken};
use super::finishes::Finish;
use super::kits::{Facade, shipped_kits};
use super::meshes::{MESHES, balconies};
use super::patterns::{self, Patterns, TvPicture};
use super::pools::SettlementAssets;
use super::tiles::{SettlementTileSystems, SettlementTiles};
use crate::application::flight::FlyEye;
use crate::application::view::Underground;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::BoxObstacles;
use crate::scene::{HOME_LAYER, PlantView, PrintedPage, TERRAIN_LAYER};

/// How far (m) from the fly homes are opened.
const OPEN_M: f64 = 60.0;
/// As [`OPEN_M`] for a saloon, whose doorway shows what is in it from down the street.
const SALOON_OPEN_M: f64 = 120.0;
/// An open home stays open this much farther (m), so that a fly on the line does not have its
/// windows come and go.
const KEEP_M: f64 = 15.0;
/// At most this many buildings stand open at once, the nearest.
const MOST: usize = if cfg!(target_arch = "wasm32") { 4 } else { 8 };
/// As [`MOST`] for buildings with shops that have no glass, which open besides the homes.
const MOST_SHOPS: usize = if cfg!(target_arch = "wasm32") { 4 } else { 10 };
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
        fires::register(app);
        app.init_resource::<Underground>()
            .init_resource::<Homes>()
            .init_resource::<BoxObstacles>()
            .init_resource::<Patterns>()
            .init_resource::<OpenShops>()
            .init_resource::<Assets<PersonMaterial>>()
            .add_systems(Update, patterns::broadcast)
            .add_systems(
                PostUpdate,
                (
                    open_homes,
                    darken,
                    mirror::reflect,
                    half_doors::swing,
                    fires::burn,
                    people::live,
                    people::work,
                )
                    .chain()
                    .after(SettlementTileSystems)
                    .before(RenderOriginSystems),
            );
    }
}

/// A building of a tile's layout.
type Key = (SettlementTileKey, Slot);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Slot {
    /// One of the settlement's own, by its number.
    Built(usize),
    /// A mapped one, by its number in a chunk of the survey.
    Mapped((i32, i32), usize),
}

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
    /// A place before each bathtub, toilet and towel rack, and what to look at from there.
    pub fittings: Vec<(Fitting, DVec3, DVec3)>,
    /// A place in the open air before each open window, and the window.
    pub windows: Vec<(DVec3, DVec3)>,
    /// A place in each furnished room that shows most of it, and what to look at from there.
    pub views: Vec<(Role, DVec3, DVec3)>,
    /// What each of those who are in is doing, and a place to see them at it from.
    pub people: Vec<(Doing, DVec3, DVec3)>,
}

/// A building standing open.
struct Open {
    stand: Stand,
    /// Half its footprint, and its height (m).
    half: DVec2,
    height_m: f64,
    /// Its tile, which goes when the tile is dropped.
    tile: Entity,
    drawn: Drawn,
    root: Entity,
    rooms: Vec<Room>,
    /// The boxes its walls stand in for, and those instead.
    own: Vec<Obstacle>,
    outer: Vec<Obstacle>,
    inner: Vec<Obstacle>,
    glasses: Vec<mirror::Hung>,
    night: f32,
    /// How near the fly was to be for it to open (m).
    opens_m: f64,
    /// The shops open in it.
    shops: Vec<ShopKey>,
}

impl Open {
    /// How far (m) `p` is from it.
    fn away(&self, p: DVec3) -> f64 {
        self.stand.away(self.half, self.height_m, p)
    }
}

/// How an open building is drawn in the place of the whole one.
enum Drawn {
    /// With this mesh, for its own with no window open.
    Built {
        cut: Handle<Mesh>,
        whole: Handle<Mesh>,
    },
    /// Under the home's root, its walls hidden where they were.
    Mapped(mapped::Hidden),
}

/// The home being made.
struct Making {
    key: Key,
    tile: Entity,
    night: f32,
    /// The building's own boxes.
    own: Vec<Obstacle>,
    task: Task<Option<(Made, Textures)>>,
}

/// A building's homes, made.
struct Made {
    inside: Inside,
    stand: Stand,
    /// Half its footprint round where it stands, and its height (m).
    half: DVec2,
    height_m: f64,
    /// The parts of a mapped building its homes take, each up to so high (m).
    taken: Option<Vec<(Rect, f32)>>,
    /// The shops with a room open to the street, if those are what is in it.
    shops: Vec<ShopKey>,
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
    /// Those near the fly with open shopfronts, and how far (m) they are.
    stalls: BTreeMap<Key, (f64, Vec<Stall>)>,
    boxes: solid::Boxes,
    paints: Paints,
    mirror: mirror::Mirror,
}

/// What the homes are drawn in, each made for the first home that has it.
#[derive(Default)]
struct Paints {
    surfaces: HashMap<Surface, Handle<StandardMaterial>>,
    /// Those of the homes with a fire, for each way that fires flicker.
    firelit: HashMap<(Surface, usize), Handle<FirelightMaterial>>,
    outside: Option<Handle<StandardMaterial>>,
    tongues: Option<fires::Tongues>,
}

/// What the homes are drawn with.
#[derive(SystemParam)]
struct Drawing<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    firelit: ResMut<'w, Assets<FirelightMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    patterns: ResMut<'w, Patterns>,
    people: ResMut<'w, Assets<PersonMaterial>>,
}

/// Opens the homes the fly comes near and shuts those it has left.
fn open_homes(
    mut commands: Commands,
    (view, fly, night): (Option<Res<PlantView>>, FlyEye, Option<Res<Night>>),
    (tiles, kit): (Res<SettlementTiles>, Option<Res<SettlementAssets>>),
    mut assets: Drawing,
    (mut underground, mut boxes, mut open): (
        ResMut<Underground>,
        ResMut<BoxObstacles>,
        ResMut<OpenShops>,
    ),
    mut homes: ResMut<Homes>,
    (mut drawn, mut chunks): (Query<(&mut Mesh3d, Option<&Visibility>)>, mapped::Chunks),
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
        let far = homes.far(&tiles, (&drawn, &chunks), (fly, night));
        changed |= !far.is_empty();
        for key in far {
            homes.shut(
                &mut commands,
                &tiles,
                &mut assets,
                (&mut drawn, &mut chunks),
                key,
            );
        }
        changed |= homes.finish(
            &mut commands,
            &tiles,
            &kit,
            &mut assets,
            (&drawn, &mut chunks),
        );
        let from = (&*kit, &*assets.meshes, &*assets.patterns);
        homes.start(&tiles, from, (&drawn, &chunks), &view, night);
        homes.swap_meshes(&tiles, &mut drawn);
        homes.publish_boxes(&tiles, &mut boxes, fly, changed);
    }
    if changed {
        let rooms = homes.open.values().flat_map(|h| &h.rooms);
        underground.homes.0 = rooms.copied().collect();
        let shops = homes.open.values().flat_map(|h| &h.shops);
        open.set_if_neq(OpenShops(shops.copied().collect()));
    }
}

/// Whether the people of the building `b` have their windows open: only buildings drawn as their
/// own forms can, and (except saloons) within `Solid::homely()`'s footprint and height caps.
fn airs(b: &PlacedBuilding) -> bool {
    if is_saloon(b) {
        return true;
    }
    let area_m2 = 4.0 * b.building.footprint.half[0] * b.building.footprint.half[1];
    b.band != Band::CityBlock
        && area_m2 <= 900.0
        && b.building.height_m <= 40.0
        && pcg(b.seed ^ 0x51a7_33c5).is_multiple_of(ONE_IN)
}

/// Whether it is a saloon, which always stands open.
fn is_saloon(b: &PlacedBuilding) -> bool {
    Design::from_form(b.building.form) == Some(Design::Saloon)
}

/// How near (m) the fly is when the building opens.
fn opens_m(b: &PlacedBuilding) -> f64 {
    if is_saloon(b) { SALOON_OPEN_M } else { OPEN_M }
}

/// The mesh the building `b` is drawn with near by, its windows shut.
fn whole<'a>(kit: &'a SettlementAssets, b: &PlacedBuilding) -> &'a Handle<Mesh> {
    let balconies = balconies::variant(b.mesh, &b.building, false);
    let balconies = balconies.and_then(|k| kit.balconies.get(k));
    balconies.unwrap_or(&kit.forms[usize::from(b.mesh)])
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
        self.stalls.clear();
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
            if key.distance_m(fly.xz()) > SALOON_OPEN_M + SITE_REACH_M {
                continue;
            }
            for (k, b) in tile.layout.buildings.iter().enumerate() {
                // Few are near: the cheapest question first.
                let centre = DVec2::from(b.building.footprint.centre);
                let reach = opens_m(b);
                if (centre - fly.xz()).abs().max_element() > reach + 60.0 || !airs(b) {
                    continue;
                }
                let d = away(b, fly);
                if d < reach {
                    // As far through its own reach as a home would be through its.
                    near.push((d * OPEN_M / reach, (*key, Slot::Built(k))));
                }
            }
        }
        near.extend(mapped::near(tiles, fly));
        self.stalls = stalls::near(tiles, fly);
        near.retain(|(_, key)| !self.stalls.contains_key(key));
        let mut shops: Vec<_> = self.stalls.iter().map(|(key, s)| (s.0, *key)).collect();
        for (near, most) in [(&mut near, MOST), (&mut shops, MOST_SHOPS)] {
            near.retain(|(_, key)| !self.shut.contains(key));
            near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            near.truncate(most);
        }
        near.extend(shops);
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        self.wanted = near.into_iter().map(|(_, key)| key).collect();
    }

    /// Whether as many buildings stand open as may, of those with shops or of the others.
    fn full(&self, shops: bool) -> bool {
        let alike = self.open.values().filter(|h| h.shops.is_empty() != shops);
        alike.count() >= if shops { MOST_SHOPS } else { MOST }
    }

    /// The homes that are far off, or are lit for another hour, or whose buildings are gone.
    fn far(
        &self,
        tiles: &SettlementTiles,
        (drawn, chunks): (&Query<(&mut Mesh3d, Option<&Visibility>)>, &mapped::Chunks),
        (fly, night): (DVec3, f32),
    ) -> Vec<Key> {
        let full = [false, true].map(|shops| self.full(shops));
        let wanted = &self.wanted;
        self.open
            .iter()
            .filter(|(key, home)| {
                let away = home.away(fly);
                let shown = tiles.shown.get(&key.0);
                let gone = match &home.drawn {
                    Drawn::Built { .. } => !built_visible(tiles, **key, drawn),
                    Drawn::Mapped(hidden) => !mapped::stands(chunks, hidden),
                };
                gone || shown.is_none_or(|t| t.entity != home.tile)
                    || away > home.opens_m + KEEP_M
                    || (full[usize::from(!home.shops.is_empty())] && !wanted.contains(key))
                    || (away > 1.0 && (night - home.night).abs() > DUSK)
            })
            .map(|(key, _)| *key)
            .collect()
    }

    /// Shuts a home, and draws its building whole again.
    fn shut(
        &mut self,
        commands: &mut Commands,
        tiles: &SettlementTiles,
        assets: &mut Drawing,
        (drawn, chunks): (
            &mut Query<(&mut Mesh3d, Option<&Visibility>)>,
            &mut mapped::Chunks,
        ),
        key: Key,
    ) {
        let Some(home) = self.open.remove(&key) else {
            return;
        };
        commands.entity(home.root).despawn();
        match home.drawn {
            Drawn::Built { cut, whole } => {
                if let Some((mut mesh, _)) =
                    drawn_as(tiles, key).and_then(|e| drawn.get_mut(e).ok())
                    && mesh.0 == cut
                {
                    mesh.0 = whole;
                }
            }
            Drawn::Mapped(hidden) => {
                mapped::show(chunks, &mut assets.meshes, &hidden, &home.own);
            }
        }
    }

    /// Has the inside of the nearest building wanted made, one at a time.
    fn start(
        &mut self,
        tiles: &SettlementTiles,
        (kit, meshes, patterns): (&SettlementAssets, &Assets<Mesh>, &Patterns),
        (drawn, chunks): (&Query<(&mut Mesh3d, Option<&Visibility>)>, &mapped::Chunks),
        view: &PlantView,
        night: f32,
    ) {
        if self.making.is_some() {
            return;
        }
        let full = [false, true].map(|shops| self.full(shops));
        let next = self.wanted.iter().find(|key| {
            !self.open.contains_key(key)
                && !self.shut.contains(key)
                && !full[usize::from(self.stalls.contains_key(key))]
                && (built_visible(tiles, **key, drawn) || mapped::drawn(tiles, chunks, **key))
        });
        let Some(&key) = next else { return };
        let Some(tile) = tiles.shown.get(&key.0) else {
            return;
        };
        let ordered = match key.1 {
            Slot::Built(k) => {
                let b = tile.layout.buildings[k];
                let form = meshes.get(whole(kit, &b));
                form.map(|form| Building::Built(b, form.clone()))
            }
            Slot::Mapped(..) => mapped::solid(tiles, key).and_then(|(s, origin)| {
                Some(Building::Mapped(mapped::Mapped {
                    solid: s.clone(),
                    origin,
                    alone: s.alone(origin)?,
                }))
            }),
        };
        let Some(building) = ordered else {
            self.shut.insert(key);
            return;
        };
        let own = building.obstacles();
        let (at, reach) = building.round();
        let spec = &view.grid.spec;
        let geo = render_to_geo(spec.frame().local_to_dir(at.x, at.y));
        let order = Order {
            building,
            part: world_part(geo, spec.snapshot),
            lat_lon: geo_to_latlon(geo).into(),
            year: spec.snapshot.date(),
            grid: Arc::clone(&view.grid),
            settings: view.settings,
            neighbours: self.neighbours(tiles, chunks, (at, reach), &own),
            shops: shops(tiles, at, reach),
            stalls: self.stalls.get(&key).map_or(Vec::new(), |s| s.1.clone()),
            hour: Hour {
                night,
                gain: night_gain(night),
            },
        };
        let painted = patterns.made();
        self.making = Some(Making {
            key,
            tile: tile.entity,
            night,
            own,
            task: AsyncComputeTaskPool::get()
                .spawn(async move { order.make_with_textures(&painted) }),
        });
    }

    /// The boxes of the buildings within `reach` (m) of `at` but for its `own`, which may stand
    /// before its windows.
    fn neighbours(
        &self,
        tiles: &SettlementTiles,
        chunks: &mapped::Chunks,
        (at, reach): (DVec2, f64),
        own: &[Obstacle],
    ) -> Vec<Obstacle> {
        let within = reach + SITE_REACH_M;
        let tiles = (tiles.shown.iter()).filter(|(k, _)| k.distance_m(at) < within);
        let surveyed = chunks.iter().filter_map(|c| c.2.filter(|o| o.near(at)));
        // An open mapped building's are out of its chunk.
        let open = self.open.iter();
        let open = open.filter(|(key, _)| matches!(key.1, Slot::Mapped(..)));
        tiles
            .flat_map(|(_, t)| t.obstacles.iter())
            .chain(surveyed.flat_map(|o| &o.obstacles))
            .chain(open.flat_map(|(_, home)| &home.own))
            .filter(|o| o.ground_distance_within(at, reach).is_some() && !own.contains(o))
            .copied()
            .collect()
    }

    /// Draws the home that has been made since the last frame. Whether there was one.
    fn finish(
        &mut self,
        commands: &mut Commands,
        tiles: &SettlementTiles,
        kit: &SettlementAssets,
        assets: &mut Drawing,
        (drawn_q, chunks): (
            &Query<(&mut Mesh3d, Option<&Visibility>)>,
            &mut mapped::Chunks,
        ),
    ) -> bool {
        let Some(done) = self
            .making
            .as_mut()
            .and_then(|m| block_on(poll_once(&mut m.task)))
        else {
            return false;
        };
        let Some(Making {
            key,
            tile,
            night,
            own,
            ..
        }) = self.making.take()
        else {
            return false;
        };
        let Some((made, textures)) = done else {
            self.shut.insert(key);
            // Another may be opened in its place.
            self.looked = None;
            return false;
        };
        let shown = tiles.shown.get(&key.0).filter(|t| t.entity == tile);
        let Some(shown) = shown else {
            return false;
        };
        let cut = assets.meshes.add(made.inside.cut.clone());
        let drawn = match key.1 {
            Slot::Built(k) => built_visible(tiles, key, drawn_q).then(|| Drawn::Built {
                cut: cut.clone(),
                whole: whole(kit, &shown.layout.buildings[k]).clone(),
            }),
            Slot::Mapped(..) => {
                mapped::hide(tiles, chunks, &mut assets.meshes, key, &own).map(Drawn::Mapped)
            }
        };
        let Some(drawn) = drawn else {
            return false;
        };
        let (stand, inside) = (made.stand, &made.inside);
        assets.patterns.add(&mut assets.images, textures);
        self.paints.mix(assets, inside);
        let paints = &self.paints;
        let (root, glasses) = spawn(commands, assets, paints, &mut self.mirror, stand, inside);
        if let Some(tongues) = &paints.tongues {
            let flames = (&inside.flames[..], night_gain(night));
            tongues.light(commands, &mut assets.materials, (root, &indoors()), flames);
        }
        if let Drawn::Mapped(hidden) = &drawn {
            let mut walls = commands.spawn((
                Mesh3d(cut),
                RenderLayers::layer(TERRAIN_LAYER),
                // The mesh is along the region's axes.
                Transform::from_rotation(stand.turn().inverse().as_quat()),
                ChildOf(root),
            ));
            if let Some(paint) = &hidden.paint {
                walls.insert(MeshMaterial3d(paint.clone()));
            } else if let Some(own_kit) = mapped::kit(tiles, key) {
                walls.insert(MeshMaterial3d(kit.material(own_kit).clone()));
            }
        }
        let saloon = !inside.leaves.is_empty();
        let home = Open {
            stand,
            opens_m: if saloon { SALOON_OPEN_M } else { OPEN_M },
            half: made.half,
            height_m: made.height_m,
            tile,
            drawn,
            root,
            rooms: inside.spaces.iter().map(|s| room(&stand, s)).collect(),
            outer: match made.taken {
                // Its own boxes leave its room and its doorway open.
                None if saloon => own.clone(),
                None => solid::outer(&stand, &own, inside),
                Some(taken) => solid::mapped_outer(&stand, &own, &taken, &inside.outer),
            },
            inner: solid::placed(&stand, &inside.inner),
            own,
            glasses,
            night,
            shops: made.shops,
        };
        self.open.insert(key, home);
        true
    }

    /// Draws every open building with its windows cut through. The settlements spawn a building's
    /// entity afresh when it comes back into its tier, so this is looked at each frame.
    fn swap_meshes(
        &self,
        tiles: &SettlementTiles,
        drawn: &mut Query<(&mut Mesh3d, Option<&Visibility>)>,
    ) {
        for (key, home) in &self.open {
            if let Drawn::Built { cut, .. } = &home.drawn
                && let Some((mut mesh, _)) =
                    drawn_as(tiles, *key).and_then(|e| drawn.get_mut(e).ok())
                && mesh.0 != *cut
            {
                mesh.0 = cut.clone();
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
                let tile = &tiles.shown.get(&key.0)?.obstacles;
                Some(solid::Instead {
                    tile: matches!(key.1, Slot::Built(_)).then_some(tile),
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

/// How warm those who live at `at` must keep, `seed` picking a side where two climates meet.
pub(super) fn warmth(grid: &RegionGrid, at: DVec3, seed: u32) -> Warmth {
    let biome = biome_at(grid, grid.spec.snapshot, at.x, at.z, seed);
    let (north, _) = geo_to_latlon(render_to_geo(grid.spec.center));
    Warmth::of(biome, north, at.y as f32)
}

/// The entity a building of the settlement's own is drawn in full as, if it is.
fn drawn_as(tiles: &SettlementTiles, (key, slot): Key) -> Option<Entity> {
    let Slot::Built(k) = slot else { return None };
    tiles.shown.get(&key)?.full.get(k).copied().flatten()
}

/// Whether a `Slot::Built` building's exterior entity exists and is not hidden.
fn built_visible(
    tiles: &SettlementTiles,
    key: Key,
    drawn: &Query<(&mut Mesh3d, Option<&Visibility>)>,
) -> bool {
    drawn_as(tiles, key)
        .and_then(|e| drawn.get(e).ok())
        .is_some_and(|(_, v)| !matches!(v, Some(Visibility::Hidden)))
}

/// The shopfronts within `reach` (m) of `at`: their middles at the ground, half their widths and
/// their heights. They stand before the windows of the ground floor.
fn shops(tiles: &SettlementTiles, at: DVec2, reach: f64) -> Vec<(DVec3, f64, f64)> {
    tiles
        .street_near(at, reach)
        .filter_map(|p| match *p {
            Piece::Shopfront {
                at, width, height, ..
            } => Some((at.as_dvec3(), f64::from(width) / 2.0, f64::from(height))),
            _ => None,
        })
        .filter(|(p, ..)| p.xz().distance(at) < reach)
        .collect()
}

/// A building whose homes are to be made.
enum Building {
    /// A settlement's own, and its form's mesh.
    Built(PlacedBuilding, Mesh),
    Mapped(mapped::Mapped),
}

impl Building {
    fn obstacles(&self) -> Vec<Obstacle> {
        match self {
            Building::Built(b, _) => b.obstacles().collect(),
            Building::Mapped(m) => m.alone.obstacles.clone(),
        }
    }

    /// Where it is, and how far (m) from there its neighbours matter.
    fn round(&self) -> (DVec2, f64) {
        match self {
            Building::Built(b, _) => (
                DVec2::from(b.building.footprint.centre),
                DVec2::from(b.building.footprint.half).length() + 2.0,
            ),
            Building::Mapped(m) => {
                let ring = &m.solid.rings()[0];
                let mid = ring.iter().sum::<DVec2>() / ring.len() as f64;
                let far = ring.iter().map(|p| p.distance(mid)).fold(0.0, f64::max);
                (mid, far + 2.0)
            }
        }
    }
}

/// All that the inside of a building is made from.
struct Order {
    building: Building,
    part: WorldPart,
    /// Where the region is (degrees north and east).
    lat_lon: [f64; 2],
    year: YearCe,
    grid: Arc<RegionGrid>,
    settings: LodSettings,
    neighbours: Vec<Obstacle>,
    shops: Vec<(DVec3, f64, f64)>,
    /// The shops without glass on its walls.
    stalls: Vec<Stall>,
    hour: Hour,
}

impl Order {
    fn make(&self) -> Option<Made> {
        match &self.building {
            Building::Built(b, form) => self.built(b, form),
            Building::Mapped(m) => self.mapped(m),
        }
    }

    /// Makes it, with the textures it needs besides the `painted` ones.
    fn make_with_textures(&self, painted: &[Surface]) -> Option<(Made, Textures)> {
        let made = self.make()?;
        let surfaces = made.inside.meshes.iter().map(|(s, _)| *s);
        let textures = textures(surfaces, painted);
        Some((made, textures))
    }

    fn ground(&self, p: DVec3) -> f64 {
        f64::from(drawn_ground_m(&self.grid, &self.settings, p.x, p.z, 0))
    }

    /// How far (m) the ground, and any pavement over it, climbs over the foot of a building here,
    /// half this size.
    fn rise_m(&self, stand: &Stand, half: Vec2) -> f32 {
        self.climb_m(stand, Rect::around(Vec2::ZERO, 2.0 * half))
    }

    /// As [`Self::rise_m`] under a part of its plan.
    fn climb_m(&self, stand: &Stand, plan: Rect) -> f32 {
        /// Steps from its middle to its edge.
        const STEPS: i32 = 4;
        // A pavement is laid past a mapped building's walls in places.
        let paved = self.year >= SIDEWALKS_FROM_CE;
        let under = (-STEPS..=STEPS).flat_map(|x| (-STEPS..=STEPS).map(move |z| (x, z)));
        let climb = under.map(|(x, z)| {
            let p = plan.mid() + Vec2::new(x as f32, z as f32) / STEPS as f32 * plan.size() / 2.0;
            let p = stand.region(Vec3::new(p.x, 0.0, p.y));
            let top = if paved {
                f64::from(paved_m(&self.grid, &self.settings, p.xz())) + KERB_M + 0.02
            } else {
                self.ground(p)
            };
            top - stand.foot.y
        });
        climb.fold(0.0, f64::max) as f32
    }

    /// Whether there is open air at `p`, past the building's own walls.
    fn free(&self, p: DVec3) -> bool {
        let shop = |&(at, half, height): &(DVec3, f64, f64)| {
            p.xz().distance(at.xz()) < half + 0.6 && p.y < at.y + height + 0.3
        };
        p.y > self.ground(p) + 0.2
            && !self.neighbours.iter().any(|o| o.holds(p, 0.25))
            && !self.shops.iter().any(shop)
    }

    fn built(&self, b: &PlacedBuilding, form: &Mesh) -> Option<Made> {
        let mut stand = Stand::of(b);
        let family = shipped_kits().family(b.kit);
        let place = Place {
            kit: &family.id,
            form: MESHES[usize::from(b.mesh)],
            part: self.part,
            lat_lon: self.lat_lon,
            year: self.year,
            warmth: warmth(&self.grid, stand.foot, b.seed),
            flue: fires::flue(&self.grid, b.chimney.is_some()),
        };
        // A finish of its own has no windows painted on (`settlement.wesl`).
        let plain = Design::from_form(b.building.form).and_then(|d| Finish::of(d, &family.id));
        let facade = match plain {
            Some(_) => Facade::Plain,
            None => family.material(b.building.material).facade,
        };
        let mut half = DVec2::from(b.building.footprint.half);
        if is_saloon(b) {
            return Some(Made {
                inside: saloon::inside(form, &place, b.seed, self.hour),
                stand,
                half,
                height_m: f64::from(b.building.height_m),
                taken: None,
                shops: Vec::new(),
            });
        }
        let balconies = balconies::variant(b.mesh, &b.building, false);
        if balconies.is_some() && half.y > half.x {
            // The balconies are drawn along the longer walls (`spawn_building`).
            half = half.yx();
            stand.yaw += std::f64::consts::FRAC_PI_2;
        }
        let (across, height) = (half.as_vec2(), b.building.height_m);
        if !self.stalls.is_empty() {
            let shops = self.row(&stand, (form, across, height), &place);
            if shops.is_some() || !airs(b) {
                return shops;
            }
        }
        let (modern, bath) = habits(&place, b.seed);
        let scale = Vec3::new(2.0 * across.x, height, 2.0 * across.y);
        let site = Site {
            shell: match balconies {
                Some(variant) => balconied(variant, scale)?,
                None => shell(b.mesh, scale)?,
            },
            mesh: form,
            scale,
            seed: b.seed,
            facade,
            rise_m: self.rise_m(&stand, across),
            modern,
            bath,
            clear: &|p| self.free(stand.region(p)),
        };
        Some(Made {
            inside: inside(&site, &place, self.hour)?,
            stand,
            half,
            height_m: f64::from(height),
            taken: None,
            shops: Vec::new(),
        })
    }

    /// The rooms of the shops on the walls of the building at `stand`, half the size `across`.
    fn row(
        &self,
        stand: &Stand,
        (form, across, height): (&Mesh, Vec2, f32),
        place: &Place,
    ) -> Option<Made> {
        let on = |s: &Stall| Some((s.key, s.on(stand, across)?));
        let (keys, fronts): (Vec<_>, Vec<_>) = self.stalls.iter().filter_map(on).unzip();
        let scale = Vec3::new(2.0 * across.x, height, 2.0 * across.y);
        let climb = |plan| self.climb_m(stand, plan);
        let row = market::inside((form, scale), &fronts, place, self.hour, climb)?;
        Some(Made {
            inside: row.inside,
            stand: *stand,
            half: across.as_dvec2(),
            height_m: f64::from(height),
            taken: None,
            shops: row.open.into_iter().map(|k| keys[k]).collect(),
        })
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

/// The layers of what is inside a home.
fn indoors() -> RenderLayers {
    RenderLayers::from_layers(&[TERRAIN_LAYER, HOME_LAYER])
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
    let indoors = indoors();
    for (surface, mesh) in &inside.meshes {
        let mut part = commands.spawn((
            Mesh3d(assets.meshes.add(mesh.clone())),
            indoors.clone(),
            NotShadowCaster,
            ChildOf(root),
        ));
        match fires::way(inside).and_then(|way| paints.firelit.get(&(*surface, way))) {
            Some(paint) => part.insert(MeshMaterial3d(paint.clone())),
            None => part.insert(MeshMaterial3d(paints.surfaces[surface].clone())),
        };
        if let Some(programme) = Programme::on(*surface) {
            part.insert(TvPicture(programme));
        }
        if let Surface::Printed(print) = *surface {
            part.insert(PrintedPage(print));
        }
    }
    if let (Some(mesh), Some(paint)) = (&inside.outside, &paints.outside) {
        commands.spawn((
            Mesh3d(assets.meshes.add(mesh.clone())),
            MeshMaterial3d(paint.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            NotShadowCaster,
            ChildOf(root),
        ));
    }
    let leaves = inside.leaves.iter().zip(paints.outside.iter().cycle());
    for (leaf, paint) in leaves {
        commands.spawn((
            Mesh3d(assets.meshes.add(leaf.mesh.clone())),
            MeshMaterial3d(paint.clone()),
            RenderLayers::from_layers(&[TERRAIN_LAYER, HOME_LAYER]),
            Transform::from_translation(leaf.hinge),
            half_doors::HalfDoor::new(stand, leaf),
            ChildOf(root),
        ));
    }
    for one in &inside.people {
        let looks = people::at_home(&mut assets.people, &one.0, indoors.clone());
        let entity = people::seat(commands, &mut assets.meshes, root, one, looks);
        if let Some(find) = timefly_core::discoveries::Find::hominin(one.0.head.look.kind) {
            commands.entity(entity).insert((
                crate::spotting::Spottable::new(find, 1.6 * one.0.head.look.tall()),
                Name::new(one.0.head.look.kind.name()),
            ));
        }
    }
    let hang = |(m, space): &_| mirror.hang(commands, assets, root, (stand, m, space));
    let hung: Vec<mirror::Hung> = inside.mirrors.iter().map(hang).collect();
    let rooms = inside.spaces.iter().map(|s| (s.role, room(&stand, s)));
    commands.entity(root).insert(HomeRooms {
        rooms: rooms.collect(),
        glasses: hung.iter().map(mirror::Hung::place).collect(),
        fittings: (inside.fittings.iter())
            .map(|(what, [eye, to])| (*what, stand.region(*eye), stand.region(*to)))
            .collect(),
        windows: (inside.ways.iter())
            .map(|w| (stand.region(w.middle(4.5)), stand.region(w.middle(0.0))))
            .collect(),
        views: (inside.views.iter())
            .map(|(role, [eye, to])| (*role, stand.region(*eye), stand.region(*to)))
            .collect(),
        people: (inside.people.iter().zip(&inside.sights))
            .map(|((one, _), [eye, to])| (one.doing, stand.region(*eye), stand.region(*to)))
            .collect(),
    });
    (root, hung)
}

impl Paints {
    /// Mixes what `inside` is painted with and no home before it was.
    fn mix(&mut self, assets: &mut Drawing, inside: &Inside) {
        let fire = inside.flames.first();
        for (surface, _) in &inside.meshes {
            if matches!(surface, Surface::Printed(_)) && !self.surfaces.contains_key(surface) {
                // Nobody has books of two regions open, and their sheets are large.
                self.surfaces
                    .retain(|s, _| !matches!(s, Surface::Printed(_)));
            }
            let paint = || assets.patterns.lit_paint(*surface);
            // The alpha of what light comes through says how much, not how steady its light is.
            if let Some(fire) = fire.filter(|_| surface.opacity() == 1.0) {
                let mixed = || assets.firelit.add(fires::firelit(paint(), fire));
                let key = (*surface, fire.kind);
                self.firelit.entry(key).or_insert_with(mixed);
            } else {
                let mixed = || assets.materials.add(paint());
                self.surfaces.entry(*surface).or_insert_with(mixed);
            }
        }
        if fire.is_some() {
            let new = || fires::Tongues::new(&mut assets.meshes);
            self.tongues.get_or_insert_with(new);
        }
        self.outside.get_or_insert_with(|| {
            assets.materials.add(StandardMaterial {
                perceptual_roughness: 0.8,
                reflectance: 0.2,
                ..default()
            })
        });
    }
}

#[cfg(test)]
mod tests;
