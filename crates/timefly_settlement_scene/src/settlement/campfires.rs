//! The fires in the middle of the foragers' camps near the fly, and those who sit round them.
//!
//! Who is there, what they do and what they wear is [`timefly_homes::people::campfire`]'s. This
//! module finds the camps, has each fire's company made off the main thread, draws them on the
//! ground there is, and puts them out behind the fly. The people move as those at home do
//! ([`super::homes`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::discoveries::Find;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::world_parts::world_part;
use timefly_core::settlement::{Site, Tier};
use timefly_core::terrain::{LodSettings, blended_water, drawn_ground_m};
use timefly_homes::patch::Solid;
use timefly_homes::people::Doing;
use timefly_homes::people::campfire::{self, Campfire, campfire};
use timefly_homes::style::Place;
use timefly_settlement::reach::SITE_REACH_M;
use timefly_settlement::tiles::SettlementTileKey;
use timefly_shell::night::{Night, night_gain};
use timefly_shell::people::{PersonMaterial, daylit, lit};

use super::homes::people::{Looks, seat};
use super::homes::warmth;
use super::kits::shipped_kits;
use super::tiles::{SettlementTileSystems, SettlementTiles};
use crate::application::flight::FlyEye;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::{Body, Bounds};
use crate::scene::{PlantView, TERRAIN_LAYER};
use crate::spotting::Spottable;

/// How far (m) from the fly a camp's fire is lit, and how much farther it burns on.
const LIT_M: f64 = 170.0;
const KEEP_M: f64 = 25.0;
/// They fade out over the last of the way (m).
const FADE_M: std::ops::Range<f32> = 135.0..160.0;
/// The camps are looked through again once the fly has moved this far (m).
const LOOK_AGAIN_M: f64 = 8.0;
/// The company is lit anew once the night has come this much nearer or gone (0 to 1).
const DUSK: f32 = 0.15;
/// What a fire lights those about it with in the dark, and how much of that the ground gives back.
const FIRELIGHT: [f32; 3] = [1.0, 0.56, 0.27];
const GROUND: f32 = 0.5;

pub struct CampfiresPlugin;

impl Plugin for CampfiresPlugin {
    #[tracing::instrument(name = "CampfiresPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<Campfires>()
            .init_resource::<Assets<PersonMaterial>>()
            .add_systems(
                PostUpdate,
                (tend, burn)
                    .chain()
                    .after(SettlementTileSystems)
                    .before(RenderOriginSystems),
            );
    }
}

/// A camp: its tile, and its number among the tile's sites.
type Key = (SettlementTileKey, usize);

/// The fires burning near the fly.
#[derive(Resource, Default)]
pub struct Campfires {
    /// The settlements' generation they belong to.
    generation: u64,
    lit: BTreeMap<Key, Lit>,
    making: Option<Making>,
    /// Camps whose middle is no place for a fire.
    none: BTreeSet<Key>,
    looked: Option<(DVec2, u64)>,
    /// The camps to light a fire in, nearest first.
    wanted: Vec<Key>,
}

/// A fire that burns.
struct Lit {
    at: DVec3,
    root: Entity,
    tile: Entity,
    night: f32,
    people: Vec<Sight>,
}

/// Someone by a fire, for the pictures' tour: a place to see them at it from is before them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub doing: Doing,
    pub at: DVec3,
}

/// The fire being made.
struct Making {
    key: Key,
    tile: Entity,
    task: Task<Option<(DVec3, Campfire)>>,
}

impl Campfires {
    /// Everyone round the fires now.
    pub fn sights(&self) -> impl Iterator<Item = Sight> + '_ {
        self.lit.values().flat_map(|l| l.people.iter().copied())
    }

    fn clear(&mut self, commands: &mut Commands) {
        for (_, fire) in std::mem::take(&mut self.lit) {
            commands.entity(fire.root).despawn();
        }
        self.making = None;
        self.none.clear();
        self.looked = None;
        self.wanted.clear();
    }

    /// Puts out the fires that are far off, or lit for another hour, or whose tiles are gone.
    fn put_out(
        &mut self,
        commands: &mut Commands,
        tiles: &SettlementTiles,
        (fly, night): (DVec3, f32),
    ) {
        self.lit.retain(|key, fire| {
            let stands = tiles
                .shown
                .get(&key.0)
                .is_some_and(|t| t.entity == fire.tile);
            let near = fire.at.distance(fly) < LIT_M + KEEP_M;
            let keep = stands && near && (night - fire.night).abs() < DUSK;
            if !keep {
                commands.entity(fire.root).despawn();
            }
            keep
        });
    }

    /// Looks for the camps near the fly once it has moved or a tile has come or gone.
    fn look_round(&mut self, tiles: &SettlementTiles, grid: &RegionGrid, fly: DVec2) {
        let seen = tiles.shown_revision;
        let same = |(at, tiles): (DVec2, u64)| at.distance(fly) < LOOK_AGAIN_M && tiles == seen;
        if self.looked.is_some_and(same) {
            return;
        }
        self.looked = Some((fly, seen));
        let basis = grid.spec.frame().basis();
        let mut near: Vec<(f64, Key)> = Vec::new();
        for (key, tile) in &tiles.shown {
            if key.distance_m(fly) > LIT_M + SITE_REACH_M {
                continue;
            }
            for (k, (site, _)) in tile.layout.sites.iter().enumerate() {
                let at = basis.dir_to_local(site.centre).filter(|_| camps(site));
                let away = at.map(|(x, z)| DVec2::new(x, z).distance(fly));
                near.extend(away.filter(|d| *d < LIT_M).map(|d| (d, (*key, k))));
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        self.wanted = near.into_iter().map(|(_, key)| key).collect();
    }

    /// Has the nearest fire wanted made, one at a time.
    fn start(&mut self, tiles: &SettlementTiles, view: &PlantView) {
        if self.making.is_some() {
            return;
        }
        let next = (self.wanted.iter())
            .find(|key| !self.lit.contains_key(key) && !self.none.contains(key));
        let Some(&key) = next else { return };
        let Some(tile) = tiles.shown.get(&key.0) else {
            return;
        };
        let Some((site, layout)) = tile.layout.sites.get(key.1) else {
            return;
        };
        let (site, shelters) = (*site, layout.buildings.len());
        let (grid, settings) = (Arc::clone(&view.grid), view.settings);
        self.making = Some(Making {
            key,
            tile: tile.entity,
            task: AsyncComputeTaskPool::get()
                .spawn(async move { lay(&grid, &settings, &site, shelters) }),
        });
    }

    /// The fire that has been made since the last frame, if its camp still stands.
    fn made(&mut self, tiles: &SettlementTiles) -> Option<(Key, Entity, DVec3, Campfire)> {
        let done = block_on(poll_once(&mut self.making.as_mut()?.task))?;
        let Making { key, tile, .. } = self.making.take()?;
        let Some((at, fire)) = done else {
            self.none.insert(key);
            return None;
        };
        let stands = tiles.shown.get(&key.0).is_some_and(|t| t.entity == tile);
        stands.then_some((key, tile, at, fire))
    }
}

/// Whether `site` is a camp of the foragers' own kind of shelters.
fn camps(site: &Site) -> bool {
    site.tier == Tier::Camp && shipped_kits().family(site.kit).id == "camps"
}

/// Lays the fire of the camp `site`, if there is dry ground for one in its middle.
fn lay(
    grid: &RegionGrid,
    settings: &LodSettings,
    site: &Site,
    shelters: usize,
) -> Option<(DVec3, Campfire)> {
    let (x, z) = grid.spec.frame().basis().dir_to_local(site.centre)?;
    let ground = |x: f64, z: f64| drawn_ground_m(grid, settings, x, z, 0);
    let foot = ground(x, z);
    let water = blended_water(grid, x, z);
    if water.ribbon_m >= 0. && water.level_m > foot {
        return None;
    }
    let at = DVec3::new(x, f64::from(foot), z);
    let geo = render_to_geo(site.centre);
    let place = Place {
        kit: &shipped_kits().family(site.kit).id,
        form: "hide_tent",
        part: world_part(geo, grid.spec.snapshot),
        lat_lon: geo_to_latlon(geo).into(),
        year: grid.spec.snapshot.date(),
        warmth: warmth(grid, at, site.seed),
        flue: None,
    };
    let over = |p: Vec2| ground(x + f64::from(p.x), z + f64::from(p.y)) - foot;
    campfire::burns(&place).then(|| (at, campfire(&place, site.seed, shelters, &over)))
}

/// What the fires are drawn with.
#[derive(SystemParam)]
struct Drawing<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    people: ResMut<'w, Assets<PersonMaterial>>,
}

/// Lights the fires of the camps that the fly comes near and puts out those it has left.
fn tend(
    mut commands: Commands,
    (view, fly, night): (Option<Res<PlantView>>, FlyEye, Option<Res<Night>>),
    tiles: Res<SettlementTiles>,
    mut assets: Drawing,
    mut fires: ResMut<Campfires>,
) {
    if fires.generation != tiles.generation {
        fires.clear(&mut commands);
        fires.generation = tiles.generation;
    }
    let (Some(view), Some(fly)) = (view, fly.spot().map(|s| s.pos_m)) else {
        return;
    };
    let night = night.map_or(0.0, |n| n.0);
    fires.put_out(&mut commands, &tiles, (fly, night));
    fires.look_round(&tiles, &view.grid, fly.xz());
    if let Some((key, tile, at, fire)) = fires.made(&tiles) {
        let root = draw(&mut commands, &mut assets, at, &fire, night);
        let sight = |one: &timefly_homes::people::Person| Sight {
            doing: one.doing,
            at: at + Vec3::from(one.at.translation).as_dvec3(),
        };
        let lit = Lit {
            at,
            root,
            tile,
            night,
            people: fire.people.iter().map(|(one, _)| sight(one)).collect(),
        };
        fires.lit.insert(key, lit);
    }
    fires.start(&tiles, &view);
}

/// A tongue of flame, by its number.
#[derive(Component)]
struct Tongue(usize);

/// The light of a fire in the dark, on the ground it lies on. (A region's camera has no clustered
/// lights, so no lamp can do this.)
#[derive(Component)]
struct Glow {
    /// How bright it usually is, and what its company is drawn in by it.
    light: [f32; 3],
    paint: Handle<PersonMaterial>,
}

/// Has the flames leap, and their light on the ground and on the people with them.
fn burn(
    time: Res<Time<Virtual>>,
    mut flames: Query<(&Tongue, &mut Transform)>,
    glows: Query<(&Glow, &MeshMaterial3d<StandardMaterial>)>,
    mut assets: Drawing,
) {
    let t = time.elapsed_secs();
    for (tongue, mut at) in &mut flames {
        at.scale = campfire::flicker(tongue.0, t);
    }
    let now = campfire::glow(t);
    for (glow, ground) in &glows {
        let light = glow.light.map(|c| c * now);
        if let Some(mut paint) = assets.people.get_mut(&glow.paint) {
            *paint = lit(light);
        }
        if let Some(mut ground) = assets.materials.get_mut(&ground.0) {
            *ground = shine(light);
        }
    }
}

/// What a fire's `light` on the ground is drawn in: it adds to what is there.
fn shine(light: [f32; 3]) -> StandardMaterial {
    let [r, g, b] = light.map(|c| GROUND * c);
    StandardMaterial {
        base_color: Color::linear_rgb(r, g, b),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..default()
    }
}

/// Draws a fire whose middle is `at`, with its company.
fn draw(
    commands: &mut Commands,
    assets: &mut Drawing,
    at: DVec3,
    fire: &Campfire,
    night: f32,
) -> Entity {
    let gain = night_gain(night);
    let light = FIRELIGHT.map(|c| c * gain);
    let root = commands
        .spawn((
            Name::new("Campfire"),
            ScatterAnchor { local_m: at },
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();
    let looks = Looks {
        // By day the sun is all; in the dark the fire is.
        paint: if night < DUSK {
            daylit().0
        } else {
            assets.people.add(lit(light))
        },
        // Nobody reads here.
        words: Handle::default(),
        layers: RenderLayers::layer(TERRAIN_LAYER),
        range: VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: FADE_M,
            use_aabb: false,
        },
        hushed_db: 0.0,
        shaded: true,
    };
    let shared = (looks.layers.clone(), looks.range.clone(), ChildOf(root));
    commands.spawn((
        Mesh3d(assets.meshes.add(fire.hearth.clone())),
        MeshMaterial3d(looks.paint.clone()),
        shared.clone(),
    ));
    let glow = assets.materials.add(StandardMaterial {
        base_color: Color::linear_rgb(gain, gain, gain),
        unlit: true,
        alpha_mode: crate::scene::FADES,
        ..default()
    });
    for (k, (foot, mesh)) in fire.flames.iter().enumerate() {
        commands.spawn((
            Mesh3d(assets.meshes.add(mesh.clone())),
            MeshMaterial3d(glow.clone()),
            Transform::from_translation(*foot),
            Tongue(k),
            NotShadowCaster,
            shared.clone(),
        ));
    }
    if night >= DUSK {
        commands.spawn((
            Glow {
                light,
                paint: looks.paint.clone(),
            },
            Mesh3d(assets.meshes.add(fire.shine.clone())),
            MeshMaterial3d(assets.materials.add(shine(light))),
            NotShadowCaster,
            shared.clone(),
        ));
    }
    for one in &fire.people {
        let entity = seat(commands, &mut assets.meshes, root, one, looks.clone());
        if let Some(find) = Find::hominin(fire.kind) {
            commands.entity(entity).insert((
                Spottable::new(find, 1.6 * one.0.head.look.tall()),
                Name::new(fire.kind.name()),
            ));
        }
    }
    let solids = fire.people.iter().map(|(one, _)| one.solid);
    for solid in solids.chain([fire.solid]) {
        commands.spawn((body(&solid), ChildOf(root)));
    }
    root
}

/// What the fly can't pass of someone or something there.
fn body(solid: &Solid) -> impl Bundle {
    let turn = Quat::from_rotation_y((-solid.along.y).atan2(solid.along.x));
    let parts = [Bounds {
        centre: Vec3::ZERO,
        half: solid.half,
    }];
    (
        Transform::from_translation(solid.centre).with_rotation(turn),
        Body {
            parts: parts.into(),
            occupant: None,
            previous: None,
        },
    )
}

#[cfg(test)]
#[path = "campfires/tests.rs"]
mod tests;
