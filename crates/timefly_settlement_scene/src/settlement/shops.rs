//! What is behind the shop windows near the eye: a room for each shop whose trade has one
//! ([`timefly_homes::shop`]), stocked for its place and year.
//!
//! Nothing is cut out of the building. A room is drawn within it by `shop_window.wesl`, which
//! keeps only what a line of sight through the glass meets. Rooms are made off the main thread,
//! the nearest first, and fade out before the nearest shop that has none yet, so that none is
//! seen to appear.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use bevy::transform::TransformSystems;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::settlement::city::shopfronts::shop;
use timefly_core::settlement::world_parts::world_part;
use timefly_homes::broadcast::Programme;
use timefly_homes::build::Hour;
use timefly_homes::facade::pcg;
use timefly_homes::jokes::Joke;
use timefly_homes::patch::Surface;
pub use timefly_homes::shop::Trade;
use timefly_homes::shop::{SHOPS_FROM, Shop, ShopRoom, WINDOW_Y, shop_room, window};
use timefly_homes::texture::{Textures, textures};
use timefly_materials::settlement::{
    ShopWindowExtension, ShopWindowLook, ShopWindowMaterial, register_shop_window_material,
};
use timefly_settlement::street_detail::{Piece, dark_of};
use timefly_shell::night::{Night, night_gain};
use timefly_shell::people::{Glass, PersonMaterial, lit};

use super::darks::{ShopKey, shop_key};
use super::homes::people::{Looks, seat};
use super::patterns::{Patterns, TvPicture};
use super::tiles::{SettlementTileSystems, SettlementTiles};
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::{PlantView, PrintedPage, TERRAIN_LAYER};

/// How far (m) from the eye there are rooms in the shops.
const REACH_M: f32 = 44.0;
/// Over how many metres they fade.
const FADE_M: f32 = 8.0;
/// At most this many shops have their rooms at once, the nearest.
const MOST: usize = if cfg!(target_arch = "wasm32") { 6 } else { 16 };
/// A room is kept until this many more shops are nearer, so that an eye between two does not have
/// theirs made over and over.
const SPARE: usize = 4;
/// Rooms made at the same time.
const AT_ONCE: usize = 2;
/// How fast (m/s) the rooms come into view once they are made.
const COMING_M_S: f32 = 24.0;
/// How far (m) the outer face of the glass is before the middle of a shopfront
/// (`modern_shopfront_model`).
const GLASS_M: f32 = 0.06;
/// How much (dB) of the noise of work in a shop gets through its glass.
const BEHIND_GLASS_DB: f32 = -8.0;
/// Between how near and how far (m) those in the shops fade.
const PEOPLE_FADE_M: std::ops::Range<f32> = 26.0..32.0;
/// A room is made anew once the night has come this much nearer or gone (0 to 1).
const DUSK: f32 = 0.15;

pub struct ShopsPlugin;

impl Plugin for ShopsPlugin {
    #[tracing::instrument(name = "ShopsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        register_shop_window_material(
            app,
            include_str!("../../../timefly/assets/shaders/shop_window.wesl"),
        );
        add_shops(app);
    }
}

/// The shops without their shader, for tests too.
fn add_shops(app: &mut App) {
    app.init_resource::<Shops>()
        .init_resource::<Patterns>()
        .add_systems(
            PostUpdate,
            fill_shops
                .after(SettlementTileSystems)
                .before(RenderOriginSystems),
        )
        .add_systems(PostUpdate, frame_people.after(TransformSystems::Propagate));
}

/// A shop whose room is drawn, on the entity it is drawn under: for the pictures' tour.
#[derive(Component, Clone, Copy, Debug)]
pub struct ShopWindow {
    pub trade: Trade,
    /// The middle of its glass, and the way it faces, in the region.
    pub glass: DVec3,
    pub front: Vec3,
    /// Whether it has no glass, and the fly can go in.
    pub open: bool,
}

impl ShopWindow {
    /// Every shop with a room on the streets that are up, near or far: for the pictures' tour.
    /// One without glass has the middle of its opening instead.
    pub fn all(tiles: &SettlementTiles) -> Vec<Self> {
        let chunks = tiles.shown.values().map(|t| &t.layout.survey.chunks);
        let pieces = chunks.flat_map(|c| c.values()).flat_map(|c| &c.street);
        let glazed = |p| Front::of(p).map(|f| f.window());
        pieces
            .filter_map(|p| glazed(p).or_else(|| Self::opening(p)))
            .collect()
    }

    fn opening(piece: &Piece) -> Option<Self> {
        let (middle, facing, _) = dark_of(piece)?;
        let Piece::Shopfront { shop_id, .. } = *piece else {
            return None;
        };
        Some(Self {
            trade: Trade::of(shop(shop_id).prop)?,
            glass: middle.as_dvec3(),
            front: Quat::from_rotation_y(facing) * Vec3::X,
            open: true,
        })
    }
}

/// A glazed shopfront on the street.
#[derive(Clone, Copy, Debug)]
struct Front {
    key: ShopKey,
    at: Vec3,
    facing: f32,
    width: f32,
    trade: Trade,
}

impl Front {
    fn of(piece: &Piece) -> Option<Self> {
        let Piece::Shopfront {
            at,
            facing,
            width,
            shop_id,
            era,
            ..
        } = *piece
        else {
            return None;
        };
        if era.is_open() {
            return None;
        }
        Some(Self {
            key: shop_key(at, shop_id),
            at,
            facing,
            width,
            trade: Trade::of(shop(shop_id).prop)?,
        })
    }

    /// The way from the room's axes to the region's: it lies behind the front, whose own x axis
    /// points out to the street.
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.facing + FRAC_PI_2)
    }

    /// Where the room's axes meet: at the ground, on the outer face of the glass.
    fn foot(&self) -> DVec3 {
        self.at.as_dvec3() + (self.turn() * Vec3::Z * GLASS_M).as_dvec3()
    }

    /// Its glass.
    fn window(&self) -> ShopWindow {
        let [aside, _] = window(self.width);
        let middle = Vec3::new(aside, (WINDOW_Y[0] + WINDOW_Y[1]) / 2.0, 0.0);
        ShopWindow {
            trade: self.trade,
            glass: self.foot() + (self.turn() * middle).as_dvec3(),
            front: self.turn() * Vec3::Z,
            open: false,
        }
    }

    fn seed(&self) -> u32 {
        let [x, y, z] = self.key.0.map(|v| v as u32);
        pcg(pcg(pcg(x) ^ y) ^ z)
    }
}

/// Those in a room that is drawn, on its root: they are seen only through its window, whose place
/// their paint has.
#[derive(Component)]
struct Behind {
    /// As the room's vertices have it: the middle of the glass and half its width.
    window: [f32; 2],
    paints: Vec<Handle<PersonMaterial>>,
    glass: Glass,
}

/// The glass of a room that stands at `at`, when rooms are seen as far as `reach`.
fn glass(at: &GlobalTransform, [middle, half]: [f32; 2], reach: f32) -> Glass {
    let across = at.affine().matrix3.x_axis;
    Glass {
        foot: at.translation().extend(middle),
        front: Vec4::new(across.x, across.z, half, 0.0),
        rect: look(reach).rect,
    }
}

/// Tells the paint of those in the shops where their window is, when it moves (the origin does
/// now and then) or is seen from another distance.
fn frame_people(
    shops: Res<Shops>,
    mut rooms: Query<(&GlobalTransform, &mut Behind)>,
    mut paints: ResMut<Assets<PersonMaterial>>,
) {
    for (at, mut room) in &mut rooms {
        let now = glass(at, room.window, shops.drawn_reach);
        if room.glass == now {
            continue;
        }
        room.glass = now;
        for paint in &room.paints {
            if let Some(mut paint) = paints.get_mut(paint) {
                paint.extension.glass = now;
            }
        }
    }
}

/// A room that is drawn.
struct Filled {
    root: Entity,
    night: f32,
}

/// A room being made.
struct Making {
    front: Front,
    night: f32,
    /// The room, with the textures it needs that were not there yet.
    task: Task<(ShopRoom, Textures)>,
}

/// The shops near the eye.
#[derive(Resource, Default)]
struct Shops {
    /// The settlements' generation they belong to.
    generation: u64,
    filled: BTreeMap<ShopKey, Filled>,
    making: Vec<Making>,
    /// What the rooms are drawn in, each made for the first room that has it.
    paints: BTreeMap<Surface, Handle<ShopWindowMaterial>>,
    /// How far (m) from the eye rooms are seen now, and as the materials have it.
    reach: f32,
    drawn_reach: f32,
}

/// What the shops are drawn with.
#[derive(SystemParam)]
struct Drawing<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<ShopWindowMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    patterns: ResMut<'w, Patterns>,
    people: ResMut<'w, Assets<PersonMaterial>>,
}

/// Has rooms in the shops the eye comes near, and none in those it has left.
fn fill_shops(
    mut commands: Commands,
    (view, night, time): (Option<Res<PlantView>>, Option<Res<Night>>, Res<Time>),
    tiles: Res<SettlementTiles>,
    mut assets: Drawing,
    mut shops: ResMut<Shops>,
) {
    let shops = &mut *shops;
    if shops.generation != tiles.generation {
        shops.empty(&mut commands, |_| false);
        shops.making.clear();
        shops.reach = 0.0;
        shops.generation = tiles.generation;
    }
    let Some(view) = view.filter(|v| v.grid.spec.snapshot.date() >= SHOPS_FROM) else {
        shops.empty(&mut commands, |_| false);
        return;
    };
    let near = near(&tiles, view.camera_local_m);
    if near.is_empty() && shops.filled.is_empty() {
        return;
    }
    let night = night.map_or(0.0, |n| n.0);
    let kept = &near[..near.len().min(MOST + SPARE)];
    shops.empty(&mut commands, |key| kept.iter().any(|(_, f)| f.key == *key));
    shops.finish(&mut commands, &mut assets);
    shops.start(&near, &view, night, &assets.patterns);
    shops.show(&near, time.delta_secs(), &mut assets.materials);
}

/// The shops within reach of `eye` that have rooms, the nearest first, with how far they are.
fn near(tiles: &SettlementTiles, eye: DVec3) -> Vec<(f32, Front)> {
    let away = |f: Front| ((f.foot().distance(eye)) as f32, f);
    let mut near: Vec<(f32, Front)> = tiles
        .street_near(eye.xz(), REACH_M.into())
        .filter_map(Front::of)
        .map(away)
        .filter(|(d, _)| *d < REACH_M)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.key.cmp(&b.1.key)));
    near
}

impl Shops {
    /// Takes away the rooms that `stays` does not hold for.
    fn empty(&mut self, commands: &mut Commands, stays: impl Fn(&ShopKey) -> bool) {
        self.filled.retain(|key, filled| {
            let stays = stays(key);
            if !stays {
                commands.entity(filled.root).despawn();
            }
            stays
        });
    }

    /// Mixes what `room` is painted with and no room before it was.
    fn mix(&mut self, assets: &mut Drawing, room: &ShopRoom) {
        let look = look(self.drawn_reach);
        for (surface, _) in &room.meshes {
            if matches!(surface, Surface::Printed(_)) && !self.paints.contains_key(surface) {
                // No street has books of two regions, and their sheets are large.
                self.paints.retain(|s, _| !matches!(s, Surface::Printed(_)));
            }
            self.paints.entry(*surface).or_insert_with(|| {
                assets.materials.add(ShopWindowMaterial {
                    base: assets.patterns.lit_paint(*surface),
                    extension: ShopWindowExtension { look },
                })
            });
        }
    }

    /// Draws the rooms made since the last frame, in the place of any they had.
    fn finish(&mut self, commands: &mut Commands, assets: &mut Drawing) {
        let mut making = std::mem::take(&mut self.making);
        making.retain_mut(|m| {
            let Some((room, textures)) = block_on(poll_once(&mut m.task)) else {
                return true;
            };
            assets.patterns.add(&mut assets.images, textures);
            self.mix(assets, &room);
            let root = self.spawn(commands, assets, &m.front, room);
            let night = m.night;
            if let Some(old) = self.filled.insert(m.front.key, Filled { root, night }) {
                commands.entity(old.root).despawn();
            }
            false
        });
        self.making = making;
    }

    /// Draws a room behind its shopfront.
    fn spawn(
        &self,
        commands: &mut Commands,
        assets: &mut Drawing,
        front: &Front,
        room: ShopRoom,
    ) -> Entity {
        let root = commands
            .spawn((
                Name::new("Shop"),
                ScatterAnchor {
                    local_m: front.foot(),
                },
                Transform::from_rotation(front.turn()),
                Visibility::Inherited,
                front.window(),
            ))
            .id();
        for (surface, mesh) in room.meshes {
            let mut part = commands.spawn((
                Mesh3d(assets.meshes.add(mesh)),
                MeshMaterial3d(self.paints[&surface].clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                ChildOf(root),
            ));
            if let Some(programme) = Programme::on(surface) {
                part.insert(TvPicture(programme));
            }
            if let Surface::Printed(print) = surface {
                part.insert(PrintedPage(print));
            }
        }
        let window = window(front.width);
        let at = GlobalTransform::from(Transform::from_rotation(front.turn()));
        let glass = glass(&at, window, self.drawn_reach);
        let mut paints = Vec::new();
        for one in &room.people {
            let mut paint = lit(one.0.light);
            paint.extension.glass = glass;
            let [paint, words] = [paint.clone(), paint].map(|p| assets.people.add(p));
            paints.extend([paint.clone(), words.clone()]);
            let looks = Looks {
                paint,
                words,
                layers: RenderLayers::layer(TERRAIN_LAYER),
                range: VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: PEOPLE_FADE_M,
                    use_aabb: false,
                },
                hushed_db: BEHIND_GLASS_DB,
                shaded: false,
            };
            seat(commands, &mut assets.meshes, root, one, looks);
        }
        commands.entity(root).insert(Behind {
            window,
            paints,
            glass,
        });
        root
    }

    /// Has the rooms of the nearest shops without one made, and those lit for another hour anew.
    fn start(&mut self, near: &[(f32, Front)], view: &PlantView, night: f32, patterns: &Patterns) {
        for (_, front) in near.iter().take(MOST) {
            if self.making.len() >= AT_ONCE {
                return;
            }
            let lit = self.filled.get(&front.key);
            if lit.is_some_and(|f| (f.night - night).abs() <= DUSK)
                || self.making.iter().any(|m| m.front.key == front.key)
            {
                continue;
            }
            let spec = &view.grid.spec;
            let geo = render_to_geo(spec.center);
            let ordered = Shop {
                trade: front.trade,
                width: front.width,
                part: world_part(geo, spec.snapshot),
                lat_lon: geo_to_latlon(geo).into(),
                year: spec.snapshot.date(),
                seed: front.seed(),
                joke: Joke::of(shop(front.key.1).name),
            };
            let hour = Hour {
                night,
                gain: night_gain(night),
            };
            let made = patterns.made();
            self.making.push(Making {
                front: *front,
                night,
                task: AsyncComputeTaskPool::get().spawn(async move {
                    let room = shop_room(&ordered, hour);
                    let surfaces = room.meshes.iter().map(|(surface, _)| *surface);
                    let textures = textures(surfaces, &made);
                    (room, textures)
                }),
            });
        }
    }

    /// Lets the eye see as far as there are rooms in all the shops.
    fn show(
        &mut self,
        near: &[(f32, Front)],
        seconds: f32,
        materials: &mut Assets<ShopWindowMaterial>,
    ) {
        let bare = near.iter().find(|(_, f)| !self.filled.contains_key(&f.key));
        // The near end of its window is nearer than its middle.
        let to = bare.map_or(REACH_M, |(d, f)| (d - f.width / 2.0).max(0.0));
        self.reach = to.min(self.reach + COMING_M_S * seconds);
        if (self.reach - self.drawn_reach).abs() < 0.2 {
            return;
        }
        self.drawn_reach = self.reach;
        for paint in self.paints.values() {
            if let Some(mut material) = materials.get_mut(paint) {
                material.extension.look = look(self.reach);
            }
        }
    }
}

/// What the shader reads when rooms are seen as far as `reach`.
fn look(reach: f32) -> ShopWindowLook {
    ShopWindowLook {
        rect: Vec4::new(WINDOW_Y[0], WINDOW_Y[1], reach, FADE_M),
    }
}

#[cfg(test)]
mod tests;
