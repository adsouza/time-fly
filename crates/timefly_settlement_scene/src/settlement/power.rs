//! Power lines ([`timefly_settlement::power`]) of the settlement tiles shown: their pylons, the
//! wires between them, and the yards where they end.
//!
//! A pylon is drawn as far as its height lets it be made out, with fewer and thicker bars from afar.
//! Where there are more of them than [`MOST`] within that, all of them are drawn a shorter way.
//! The wires of a span are one mesh of ribbons (`wire.wesl`). Every yard has Megawatt Mogul's logo
//! ([`super::logo`]) over its gantry and on its transformer.

use std::collections::{HashMap, HashSet};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::discoveries::Find;
use timefly_core::settlement::power::Pylon;
use timefly_materials::wire::{WIRE_SHADER, WireLook, WireMaterial};
use timefly_settlement::power::{Placed, Yard};
use timefly_settlement::pylons::{self as models, Detail};
use timefly_settlement::wind_models::mean_colour;

use super::tiles::SettlementTiles;
use crate::scene::{PlantView, REGION_SUN_DIRECTION, TERRAIN_LAYER, full_sun_illumination};
use crate::spotting::Spottable;

/// At most this many are drawn...
const MOST: usize = 900;
/// ...and this many built in a frame.
const BUILT: usize = 24;
/// They are looked through again once the fly has gone this far (m).
const LOOK_AGAIN_M: f64 = 60.0;
/// How far (m) a pylon is drawn for each metre of its height, and the least and the most.
const REACH: f64 = 100.0;
const REACH_M: [f64; 2] = [1_800.0, 5_000.0];
/// From this share of the way on, a pylon has fewer bars.
const FAR_SHARE: f64 = 0.16;
/// Its wires are gone from this far (m) on.
const WIRES_M: f64 = 1_800.0;
/// They fade out over this last share of the way, and are kept a little past it.
const FADE: f32 = 0.08;
const KEPT: f64 = 1.05;
/// The reach is shortened by steps of this share of it.
const STEP: f64 = 0.05;
/// Weathered aluminium in the sun (linear), and how much of that is left in the shade.
const METAL: Vec3 = Vec3::new(0.30, 0.31, 0.32);
const SHADE: f32 = 0.22;
/// How a far wire shows by its share of a pixel: a little more than it fills.
const SHOWS: f32 = 0.72;

pub(super) struct WiresPlugin;

impl Plugin for WiresPlugin {
    #[tracing::instrument(name = "WiresPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(
                WIRE_SHADER.id(),
                Shader::from_wesl(
                    include_str!("../../../timefly/assets/shaders/wire.wesl"),
                    "embedded://timefly/wire.wesl",
                ),
            )
            .expect("fixed shader handle");
        timefly_materials::wire::register_wire_material(app);
    }
}

/// The power lines about the fly.
#[derive(Resource, Default)]
pub struct PowerDrawn {
    look: Option<Look>,
    drawn: HashMap<Id, Drawn>,
    /// Where the fly was, and which tiles were shown, when they were last looked through.
    looked: Option<(DVec2, usize)>,
    waiting: Vec<(Id, Placed)>,
    /// The share of their whole way that they are drawn.
    reach: f64,
}

/// A tile's entity, and the place in its list.
type Id = (Entity, usize);

struct Drawn {
    placed: Placed,
    root: Entity,
    /// What is drawn from near by, and from afar.
    parts: Vec<(Entity, Seen)>,
}

/// The stretch of the way over which a part is drawn.
#[derive(Clone, Copy)]
enum Seen {
    Near,
    Far,
    /// All of it.
    Whole,
}

type Painted = (Handle<Mesh>, Handle<StandardMaterial>);

/// What everything is drawn with.
struct Look {
    pylons: HashMap<(Pylon, Detail), Painted>,
    gantry: Painted,
    yard: Painted,
    /// The logos on each of the two.
    gantry_logos: Painted,
    yard_logos: Painted,
    wires: Handle<WireMaterial>,
}

type Stores<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<WireMaterial>>,
    ResMut<'w, Assets<Image>>,
);

fn painted(
    mesh: Mesh,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Painted {
    // The shade's light takes no notice of the vertices' colours.
    let [r, g, b] = mean_colour(&mesh).to_array();
    let material = StandardMaterial {
        perceptual_roughness: 0.7,
        reflectance: 0.3,
        emissive: crate::scene::shade_floor_emissive(Color::linear_rgb(r, g, b)),
        alpha_mode: crate::scene::FADES,
        ..default()
    };
    (meshes.add(mesh), materials.add(material))
}

fn wire_material() -> WireMaterial {
    WireMaterial {
        look: WireLook {
            metal: (METAL * full_sun_illumination()).extend(SHADE),
            sun: REGION_SUN_DIRECTION.normalize().extend(SHOWS),
            fades: Vec4::new(0.55 * WIRES_M as f32, 0.95 * WIRES_M as f32, 0., 0.),
        },
    }
}

impl Look {
    fn new((meshes, materials, wires, images): &mut Stores) -> Look {
        let logo = crate::signs::megawatt_mogul(materials, images);
        Look {
            gantry_logos: (meshes.add(models::gantry_logos()), logo.clone()),
            yard_logos: (meshes.add(models::yard_logos()), logo),
            pylons: HashMap::new(),
            gantry: painted(models::gantry(), meshes, materials),
            yard: painted(models::yard(), meshes, materials),
            wires: wires.add(wire_material()),
        }
    }

    fn pylon(&mut self, (meshes, materials, ..): &mut Stores, of: (Pylon, Detail)) -> Painted {
        let new = || painted(models::pylon(of.0, of.1), meshes, materials);
        self.pylons.entry(of).or_insert_with(new).clone()
    }
}

/// How far (m) one is drawn at most.
fn reach_m(placed: &Placed) -> f64 {
    let [least, most] = REACH_M;
    // A gantry is far lower than its line's pylons, and as wide.
    let tall = f64::from(placed.stood.height) * if placed.stood.gantry { 2. } else { 1. };
    (REACH * tall).clamp(least, most)
}

/// Where a part is drawn, of a whole way of `metres`.
fn range(seen: Seen, metres: f64) -> VisibilityRange {
    let whole = metres as f32;
    let turn = (metres * FAR_SHARE) as f32;
    let turn = turn * (1. - FADE)..turn;
    let end = whole * (1. - FADE)..whole;
    let (start_margin, end_margin) = match seen {
        Seen::Near => (0.0..0.0, turn),
        Seen::Far => (turn, end),
        Seen::Whole => (0.0..0.0, end),
    };
    VisibilityRange {
        start_margin,
        end_margin,
        use_aabb: false,
    }
}

/// Builds what stands near enough to be seen, nearest first, and takes away the rest.
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut stores: Stores,
    mut power: ResMut<PowerDrawn>,
) {
    let power = &mut *power;
    let Some(view) = view else {
        // Their tiles take them along.
        power.drawn.clear();
        power.waiting.clear();
        power.looked = None;
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let shown: HashSet<Entity> = tiles.shown().map(|(_, t)| t.entity).collect();
    let known = power.drawn.len() + power.waiting.len();
    power.drawn.retain(|(tile, _), _| shown.contains(tile));
    power.waiting.retain(|((tile, _), _)| shown.contains(tile));
    let changed = known != power.drawn.len() + power.waiting.len();
    let moved = power
        .looked
        .is_none_or(|(at, count)| at.distance(eye) > LOOK_AGAIN_M || count != shown.len());
    if moved || changed {
        power.looked = Some((eye, shown.len()));
        power.look_through(&mut commands, &tiles, eye);
    }
    let count = power.waiting.len().min(BUILT);
    if count == 0 {
        return;
    }
    let mut look = power.look.take().unwrap_or_else(|| Look::new(&mut stores));
    let origins: HashMap<Entity, DVec2> = tiles
        .shown()
        .map(|(key, t)| (t.entity, DVec2::from(key.rect().min_m)))
        .collect();
    for (id, placed) in power.waiting.drain(..count) {
        let origin = DVec3::new(origins[&id.0].x, 0., origins[&id.0].y);
        let mut site = Building {
            commands: &mut commands,
            stores: &mut stores,
            look: &mut look,
            whole: reach_m(&placed) * power.reach,
            parts: Vec::new(),
        };
        power.drawn.insert(id, site.build(id.0, origin, placed));
    }
    power.look = Some(look);
}

impl PowerDrawn {
    /// Everything that is drawn.
    pub fn standing(&self) -> impl Iterator<Item = &Placed> {
        self.drawn.values().map(|d| &d.placed)
    }

    /// Whether some are still to be built.
    pub fn building(&self) -> bool {
        !self.waiting.is_empty()
    }
}

fn near_pylons(tiles: &SettlementTiles, eye: DVec2) -> Vec<(f64, Id, Placed)> {
    let mut near: Vec<(f64, Id, Placed)> = Vec::new();
    for (key, tile) in tiles.shown() {
        let away = key.distance_m(eye);
        for (k, placed) in tile.layout.survey.power.iter().enumerate() {
            let whole = reach_m(placed) * KEPT;
            if away > whole {
                continue;
            }
            let share = placed.ground().distance(eye) / whole;
            if share < 1. {
                near.push((share, (tile.entity, k), *placed));
            }
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near
}

impl PowerDrawn {
    fn apply_reach(&mut self, commands: &mut Commands, reach: f64) {
        if reach == self.reach {
            return;
        }
        self.reach = reach;
        for d in self.drawn.values() {
            let whole = reach_m(&d.placed) * reach;
            for (part, seen) in &d.parts {
                commands.entity(*part).try_insert(range(*seen, whole));
            }
        }
    }

    fn look_through(&mut self, commands: &mut Commands, tiles: &SettlementTiles, eye: DVec2) {
        let mut near = near_pylons(tiles, eye);
        let reach = match near.get(MOST) {
            Some((share, ..)) => ((share / STEP).floor() * STEP).max(STEP),
            None => 1.,
        };
        near.retain(|(share, ..)| *share < reach);
        self.apply_reach(commands, reach);
        let wanted: HashSet<Id> = near.iter().map(|(_, id, _)| *id).collect();
        self.drawn.retain(|id, d| {
            let keep = wanted.contains(id);
            if !keep {
                commands.entity(d.root).try_despawn();
            }
            keep
        });
        let new = near.into_iter().map(|(_, id, placed)| (id, placed));
        self.waiting = new.filter(|(id, _)| !self.drawn.contains_key(id)).collect();
    }
}

/// One that is being built.
struct Building<'a, 'w, 's, 'st> {
    commands: &'a mut Commands<'w, 's>,
    stores: &'a mut Stores<'st>,
    look: &'a mut Look,
    /// How far (m) it is drawn.
    whole: f64,
    parts: Vec<(Entity, Seen)>,
}

impl Building<'_, '_, '_, '_> {
    fn yard_parts(&mut self, root: Entity, size: Vec3, yard: Yard) {
        let lies = Transform::from_rotation(Quat::from_rotation_y(yard.yaw)).with_scale(size);
        let gantry = [&self.look.gantry, &self.look.gantry_logos].map(Painted::clone);
        for part in gantry {
            self.part(root, part, lies, Seen::Whole);
        }
        if let Some(up) = yard.level {
            let yard = [&self.look.yard, &self.look.yard_logos].map(Painted::clone);
            let lies = lies.with_translation(Vec3::Y * up);
            for part in yard {
                self.part(root, part, lies, Seen::Whole);
            }
        }
    }

    fn build(&mut self, tile: Entity, origin: DVec3, placed: Placed) -> Drawn {
        let stood = placed.stood;
        let at = (stood.at.as_dvec3() - origin).as_vec3();
        let root = self
            .commands
            .spawn((
                ChildOf(tile),
                Transform::from_translation(at),
                Visibility::Inherited,
            ))
            .id();
        let size = Vec3::splat(stood.height);
        if !placed.shared {
            let kind = match placed.yard {
                Some(yard) => {
                    self.yard_parts(root, size, yard);
                    None
                }
                None => {
                    let kind = placed.line.pylon;
                    let lies =
                        Transform::from_rotation(Quat::from_rotation_y(stood.yaw)).with_scale(size);
                    for (detail, seen) in [(Detail::Near, Seen::Near), (Detail::Far, Seen::Far)] {
                        let model = self.look.pylon(self.stores, (kind, detail));
                        self.part(root, model, lies, seen);
                    }
                    Some(kind)
                }
            };
            let find = Spottable::new(Find::power_line(kind), stood.height);
            self.commands.entity(root).insert(find);
        }
        self.wires(root, &placed);
        Drawn {
            placed,
            root,
            parts: std::mem::take(&mut self.parts),
        }
    }

    fn part(&mut self, root: Entity, (mesh, material): Painted, at: Transform, seen: Seen) {
        let part = self
            .commands
            .spawn((
                ChildOf(root),
                Mesh3d(mesh),
                MeshMaterial3d(material),
                at,
                Visibility::Inherited,
                RenderLayers::layer(TERRAIN_LAYER),
                range(seen, self.whole),
            ))
            .id();
        self.parts.push((part, seen));
    }

    fn wires(&mut self, root: Entity, placed: &Placed) {
        let wires = placed.wires();
        if wires.is_empty() {
            return;
        }
        let mesh = models::wires(&wires, placed.line.voltage, placed.stood.at);
        self.commands.spawn((
            ChildOf(root),
            Mesh3d(self.stores.0.add(mesh)),
            MeshMaterial3d(self.look.wires.clone()),
            Transform::IDENTITY,
            Visibility::Inherited,
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::scene_tests::{region, shown_tile};
    use bevy::asset::AssetPlugin;
    use std::sync::Arc;
    use timefly_core::settlement::power::{Pylon, Voltage};
    use timefly_core::terrain::LodSettings;
    use timefly_settlement::power::{Line, Stood};
    use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

    fn test_line() -> Line {
        Line {
            pylon: Pylon::Barrel,
            voltage: Voltage::Kv200,
            one_side: false,
        }
    }

    fn pylon_at(x: f32, z: f32, shared: bool, yard: Option<Yard>, next: Option<Stood>) -> Placed {
        Placed {
            line: test_line(),
            stood: Stood {
                at: Vec3::new(x, 10.0, z),
                height: 30.0,
                yaw: 0.0,
                gantry: yard.is_some(),
            },
            next,
            yard,
            shared,
        }
    }

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<WireMaterial>()
            .init_resource::<SettlementTiles>()
            .init_resource::<PowerDrawn>()
            .add_systems(Update, draw);
        app
    }

    fn view(grid: &Arc<timefly_core::region::grid::RegionGrid>, x: f64) -> PlantView {
        PlantView {
            grid: grid.clone(),
            camera_local_m: DVec3::new(x, 20.0, 0.0),
            heading: DVec2::NEG_Y,
            settings: LodSettings::region(),
        }
    }

    #[test]
    fn builds_pylons_yards_shared_and_cleans_up() {
        let grid = region(40.76, -73.99, 2026, |_, _| 10.0);
        let mut app = test_app();
        app.update();

        let key = SettlementTileKey::containing(DVec2::ZERO);
        let next = Stood {
            at: Vec3::new(150.0, 10.0, 0.0),
            height: 30.0,
            yaw: 0.0,
            gantry: false,
        };
        let mut layout = TileLayout::default();
        layout.survey.power = vec![
            pylon_at(10.0, 0.0, false, None, Some(next)),
            pylon_at(
                30.0,
                0.0,
                false,
                Some(Yard {
                    yaw: 0.0,
                    level: Some(1.0),
                }),
                None,
            ),
            pylon_at(50.0, 0.0, true, None, Some(next)),
            pylon_at(200_000.0, 0.0, false, None, None),
        ];
        let tile = app.world_mut().spawn_empty().id();
        app.world_mut()
            .resource_mut::<SettlementTiles>()
            .shown
            .insert(key, shown_tile(key, tile, layout));
        app.insert_resource(view(&grid, 0.0));
        for _ in 0..4 {
            app.update();
            if !app.world().resource::<PowerDrawn>().building() {
                break;
            }
        }
        assert_eq!(app.world().resource::<PowerDrawn>().standing().count(), 3);

        app.insert_resource(view(&grid, 100_000.0));
        app.update();
        assert_eq!(app.world().resource::<PowerDrawn>().standing().count(), 0);

        app.world_mut().remove_resource::<PlantView>();
        app.update();
        assert!(!app.world().resource::<PowerDrawn>().building());
    }

    #[test]
    fn shortens_reach_when_more_than_most_pylons_are_in_range() {
        let grid = region(40.76, -73.99, 2026, |_, _| 10.0);
        let mut app = test_app();
        let key = SettlementTileKey::containing(DVec2::ZERO);
        let mut layout = TileLayout::default();
        layout.survey.power = (0..MOST + 10)
            .map(|i| pylon_at(i as f32, 0.0, false, None, None))
            .collect();
        let tile = app.world_mut().spawn_empty().id();
        app.world_mut()
            .resource_mut::<SettlementTiles>()
            .shown
            .insert(key, shown_tile(key, tile, layout));
        app.insert_resource(view(&grid, 0.0));
        app.update();
        assert!(app.world().resource::<PowerDrawn>().reach < 1.0);
        let drawn_before = app.world().resource::<PowerDrawn>().standing().count();
        assert!(drawn_before > 0);
        app.world_mut().resource_mut::<PowerDrawn>().reach = 1.0;
        app.insert_resource(view(&grid, 500.0));
        app.update();
        assert!(app.world().resource::<PowerDrawn>().reach < 1.0);
    }
}
