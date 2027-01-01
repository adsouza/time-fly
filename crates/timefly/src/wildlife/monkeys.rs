//! The monkeys of the warm forests ([`timefly_core::fauna::monkeys`] says which live where, and
//! since when). Where a few climbable trees stand in line with nothing between them, those have side
//! branches under their crowns ([`timefly_wildlife::monkeys::boughs`]), and a troop swings from
//! branch to branch, leaps from tree to tree, rests at the end and comes back
//! ([`timefly_wildlife::monkeys::route`]). The ways are found once for each tile of trees and kept
//! on its entity, so they go with it.
use super::attention::{Response, Style};
use super::street_animals::{drawn_part, fur_or_feathers, point_at_swatches, put};
use super::*;
use crate::audio::SoundAt;
use crate::plants::meshes::{Climb, climb};
use std::collections::HashMap;
use timefly_core::cell_map::CellMap;
use timefly_core::fauna::monkeys::{Monkey, kinds_at};
use timefly_core::fauna::ranges::Spot;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::vegetation::continent::continent_of_present;
use timefly_core::vegetation::kinds::{PlantKind, plant_variant};
use timefly_core::vegetation::place::Plant;
use timefly_wildlife::monkeys::boughs::{HIGH_M, LONG_M, SPAN_M, Trunk, Way, long_m, string};
use timefly_wildlife::monkeys::route::Troop;
use timefly_wildlife::monkeys::{Coat, branches, build, parts, placed};

/// Monkeys are drawn within this distance (m) of the camera, and dropped past [`KEEP_M`].
const SPAWN_M: f64 = 120.0;
const KEEP_M: f64 = 132.0;
/// They fade out over this distance (m), and their branches after them.
const FADE_M: std::ops::Range<f32> = 92.0..116.0;
const BRANCHES_FADE_M: std::ops::Range<f32> = 98.0..130.0;
/// How far apart (m) two troops are at least.
const APART_M: f64 = 105.0;
/// How far (m) round a troop's first tree its trees stand, and the side of the cells they are
/// looked up in.
const ROUND_M: f64 = 32.0;
/// The least height (m) of a tree that is in a troop's way.
const IN_WAY_M: f32 = 3.0;
/// How many trees of a tile are tried for a way.
const TRIES: usize = 260;
/// How far (m) a monkey hangs under its branches, and rises over them in a leap.
const HANGS_M: f32 = 1.5;
const LEAPS_M: f32 = 0.6;
/// How far (m) from the line between two trunks a monkey reaches as it goes by them.
const BESIDE_M: f32 = 0.9;

pub(super) fn install(app: &mut App) {
    app.add_message::<SoundAt>()
        .add_systems(Startup, setup)
        .add_systems(
            PostUpdate,
            (find, draw.after(RenderOriginSystems))
                .chain()
                .after(PlantTileSystems)
                .before(TransformSystems::Propagate),
        );
}

#[derive(Resource)]
struct Looks {
    /// Those met so far.
    of: HashMap<Coat, Vec<Handle<Mesh>>>,
    paint: Handle<StandardMaterial>,
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Looks {
        of: HashMap::new(),
        paint: materials.add(fur_or_feathers(&mut images)),
    });
}

/// Holds every troop this long (s) past the middle of its leader's longest leap on the way out, for
/// a picture.
#[derive(Resource, Clone, Copy, Debug)]
pub struct HoldMonkeys(pub f32);

/// A troop with its trees' branches.
#[derive(Clone, Debug)]
pub struct Band {
    /// The first tree's foot (region-local, m): the way is about it.
    pub foot: DVec3,
    pub kind: Monkey,
    pub troop: Troop,
    /// A number (0 to 1) of its own.
    own: f32,
}

impl Band {
    /// Where its leader is (region-local, m) `past` seconds after the middle of its longest
    /// leap on the way out, and the way it goes: where a picture is taken.
    pub fn midway(&self, past: f32) -> (DVec3, Vec3) {
        let t = self.troop.leaps_s()[1] + past;
        let [now, soon] = [t, t + 1.5].map(|t| self.troop.pose(0, t).at);
        (self.foot + now.as_dvec3(), (soon - now).with_y(0.0))
    }

    fn clock(&self, clock: f32, held: Option<&HoldMonkeys>) -> f32 {
        match held {
            Some(HoldMonkeys(past)) => self.troop.leaps_s()[1] + past,
            None => clock + self.own * self.troop.round_s(),
        }
    }
}

/// A number (0 to 1) of a tree's own.
fn dice(seed: u32, salt: u32) -> f32 {
    crate::plants::material::pcg(seed ^ salt) as f32 / u32::MAX as f32
}

/// The trunk of `plant` at the height `y_m`, about `foot`, if it has room for branches there.
fn trunk(plant: &Plant, wood: &Climb, y_m: f64, foot: DVec3) -> Option<Trunk> {
    let high = plant.height_m;
    let up_m = (y_m - plant.local_m.y) as f32;
    let forks = wood.limbs.iter().map(|limb| limb.wood[0].y);
    let fork_m = forks.fold(f32::MAX, f32::min) * high;
    if up_m < HIGH_M[0] || up_m > 0.95 * fork_m {
        return None;
    }
    let y = up_m / high;
    let pair = wood
        .trunk
        .windows(2)
        .find(|p| (p[0].0.y..=p[1].0.y).contains(&y))?;
    let ([a, ra], [b, rb]) = (
        [pair[0].0, Vec3::splat(pair[0].1)],
        [pair[1].0, Vec3::splat(pair[1].1)],
    );
    let t = (y - a.y) / (b.y - a.y).max(1e-6);
    let yaw = Quat::from_rotation_y(plant.yaw);
    let at = yaw * a.lerp(b, t) * high;
    Some(Trunk {
        at: (plant.local_m - foot).as_vec3() + at,
        radius: ra.lerp(rb, t).x * high,
        lean: yaw * ((b - a) / (b.y - a.y).max(1e-6)).with_y(0.0),
    })
}

/// How far (m) round the middle of `plant` its wood or its leaves reach at a height that monkeys
/// on branches at `y_m` take up.
fn reach_m(plant: &Plant, y_m: f64) -> f32 {
    let high = plant.height_m;
    let up = |y: f32| ((y_m - plant.local_m.y) as f32 + y) / high;
    let (low, top) = (up(-HANGS_M), up(LEAPS_M));
    if top < 0.0 || low > 1.02 {
        return 0.0;
    }
    // Where its leaves begin, and how wide they are, of its height.
    let (leaves, wide) = match plant.kind {
        PlantKind::BroadleafTree | PlantKind::VineTree => (0.46, 0.36),
        PlantKind::ButtressTree => (0.68, 0.36),
        PlantKind::Palm | PlantKind::DatePalm | PlantKind::Papaya => (0.72, 0.3),
        PlantKind::TreeFern => (0.6, 0.45),
        PlantKind::Eucalyptus | PlantKind::Acacia => (0.5, 0.36),
        _ => (0.15, 0.36),
    };
    if top > leaves {
        wide * high
    } else {
        0.03 * high
    }
}

fn cell(p: DVec3, side_m: f64) -> (i32, i32) {
    let c = (p.xz() / side_m).floor();
    (c.x as i32, c.y as i32)
}

fn round_cell((x, z): (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    (x - 1..=x + 1).flat_map(move |x| (z - 1..=z + 1).map(move |z| (x, z)))
}

/// The trees on a way from the tree `first`, among the trees `beside` it.
fn trees_from(
    first: &Plant,
    beside: &[&Plant],
    woods: &HashMap<(PlantKind, usize), Climb>,
) -> Option<Vec<Trunk>> {
    let wood = |p: &Plant| woods.get(&(p.kind, plant_variant(p.seed)));
    let foot = first.local_m;
    let forks = wood(first)?.limbs.iter().map(|limb| limb.wood[0].y);
    let fork_m = forks.fold(f32::MAX, f32::min) * first.height_m;
    let y_m = foot.y + f64::from((0.84 * fork_m).min(HIGH_M[1]));
    let mut trees = vec![trunk(first, wood(first)?, y_m, foot)?];
    let mut plants = vec![first];
    for &plant in beside.iter().filter(|p| p.seed != first.seed) {
        if let Some(t) = wood(plant).and_then(|w| trunk(plant, w, y_m, foot)) {
            trees.push(t);
            plants.push(plant);
        }
    }
    if trees.len() < 3 {
        return None;
    }
    // Whether nothing stands between two trees, but for the two.
    let clear = |a: &Trunk, b: &Trunk| {
        let [from, to] = [a, b].map(|t| t.at.xz());
        let long = from.distance_squared(to).max(1e-6);
        beside.iter().all(|plant| {
            let at = (plant.local_m - foot).as_vec3().xz();
            let reach_m = reach_m(plant, y_m);
            if reach_m == 0.0 || [from, to].iter().any(|end| end.distance(at) < 1.2) {
                return true;
            }
            let on = ((at - from).dot(to - from) / long).clamp(0.0, 1.0);
            from.lerp(to, on).distance(at) > reach_m + BESIDE_M
        })
    };
    let way = string(0, &trees, clear);
    if way.len() < 3 {
        return None;
    }
    let way: Vec<Trunk> = way.into_iter().map(|k| trees[k]).collect();
    (long_m(&way) >= LONG_M[0]).then_some(way)
}

/// The troops among `plants`, of `kinds`: at least [`APART_M`] apart, the same each time.
pub fn bands(plants: &[Plant], kinds: &[Monkey]) -> Vec<Band> {
    if kinds.is_empty() {
        return Vec::new();
    }
    let mut woods: HashMap<(PlantKind, usize), Climb> = HashMap::new();
    let mut near: CellMap<(i32, i32), Vec<&Plant>> = CellMap::default();
    let mut trees = Vec::new();
    for plant in plants.iter().filter(|p| p.height_m >= IN_WAY_M) {
        near.entry(cell(plant.local_m, ROUND_M))
            .or_default()
            .push(plant);
        let variant = plant_variant(plant.seed);
        if let Some(wood) = climb(plant.kind, variant) {
            woods.entry((plant.kind, variant)).or_insert(wood);
            trees.push(plant);
        }
    }
    trees.sort_by_key(|p| crate::plants::material::pcg(p.seed));
    let mut out: Vec<Band> = Vec::new();
    let mut tries = 0;
    for plant in trees {
        let foot = plant.local_m;
        if out.iter().any(|band| band.foot.distance(foot) < APART_M) {
            continue;
        }
        tries += 1;
        if tries > TRIES {
            break;
        }
        let beside: Vec<&Plant> = round_cell(cell(foot, ROUND_M))
            .filter_map(|c| near.get(&c))
            .flatten()
            .copied()
            .filter(|p| p.local_m.distance(foot) < ROUND_M + f64::from(SPAN_M[1]))
            .collect();
        let Some(trees) = trees_from(plant, &beside, &woods) else {
            continue;
        };
        let kind = kinds[(dice(plant.seed, 1) * kinds.len() as f32) as usize % kinds.len()];
        let [few, many] = kind.troop();
        let count = few + (dice(plant.seed, 2) * (many - few + 1) as f32) as u32;
        let build = build(kind);
        let way = Way::new(trees, build.arm_m, plant.seed);
        let troop = way.and_then(|way| Troop::new(way, build, count.min(many) as usize));
        let Some(troop) = troop else {
            continue;
        };
        out.push(Band {
            foot,
            kind,
            troop,
            own: dice(plant.seed, 3),
        });
    }
    out
}

/// The troops of a tile of trees.
#[derive(Component)]
pub struct Bands(pub Vec<Band>);

/// The kinds that live round `middle` (region-local, m), where `plant` grows.
fn kinds_round(grid: &RegionGrid, plant: &Plant, middle: DVec2) -> Vec<Monkey> {
    let spec = &grid.spec;
    let (lat, lon) = geo_to_latlon(render_to_geo(spec.frame().local_to_dir(middle.x, middle.y)));
    kinds_at(Spot {
        age: spec.snapshot,
        continent: continent_of_present(lat, lon),
        lat,
        lon,
        biome: plant.biome,
        elevation: plant.local_m.y,
    })
}

/// Finds the troops of the tiles of trees that came near, a tile a frame.
fn find(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    plants: Option<Res<PlantTiles>>,
    known: Query<(), With<Bands>>,
) {
    let (Some(view), Some(plants)) = (view, plants) else {
        return;
    };
    let next = plants
        .placed()
        .find(|tile| tile.nearby_tree(&view, KEEP_M) && !known.contains(tile.entity));
    let Some(tile) = next else {
        return;
    };
    let middle = tile.key.centre();
    let kinds = tile.plants.iter().min_by(|a, b| {
        let off = |p: &Plant| p.local_m.xz().distance_squared(middle);
        off(a).total_cmp(&off(b))
    });
    let kinds = kinds.map_or_else(Vec::new, |plant| kinds_round(&view.grid, plant, middle));
    let found = bands(&tile.plants, &kinds);
    debug!(tile = ?tile.key, plants = tile.plants.len(), ?kinds, troops = found.len(), "troops");
    commands.entity(tile.entity).insert(Bands(found));
}

/// A part of a monkey, or the branches of its trees.
#[derive(Component, Clone, Copy)]
struct MonkeyPart;

/// A troop, by its tile and its place among the tile's.
type BandId = (Entity, usize);

/// A troop that is drawn.
struct Drawn {
    branches: Entity,
    /// Each one's parts, and what it makes of the fly.
    monkeys: Vec<(Vec<Entity>, Response)>,
}

impl Drawn {
    fn new(
        band: &Band,
        commands: &mut Commands,
        looks: &mut Looks,
        meshes: &mut Assets<Mesh>,
    ) -> Self {
        let Looks { of, paint } = looks;
        let mut add = |mut mesh: Mesh| {
            point_at_swatches(&mut mesh);
            meshes.add(mesh)
        };
        let wood = drawn_part(add(branches(&band.troop.way)), paint, BRANCHES_FADE_M);
        let branches = commands.spawn((MonkeyPart, wood)).id();
        let monkeys = (0..band.troop.count).map(|i| {
            let coat = Coat::of(band.kind, (band.own * 7.0 + 0.618 * i as f32).fract());
            let meshes = of
                .entry(coat)
                .or_insert_with(|| parts(coat).into_iter().map(&mut add).collect());
            let parts: Vec<Entity> = meshes
                .iter()
                .map(|mesh| {
                    let drawn = drawn_part(mesh.clone(), paint, FADE_M);
                    commands.spawn((MonkeyPart, drawn)).id()
                })
                .collect();
            let sight = Spottable::new(Find::monkey(band.kind), band.kind.body_m());
            commands
                .entity(parts[0])
                .insert((sight, Name::new(format!("{:?} monkey", band.kind))));
            (parts, Response::default())
        });
        Self {
            monkeys: monkeys.collect(),
            branches,
        }
    }

    fn despawn(&self, commands: &mut Commands) {
        let parts = self.monkeys.iter().flat_map(|(parts, _)| parts);
        for part in parts.chain([&self.branches]) {
            commands.entity(*part).try_despawn();
        }
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    looks: Option<ResMut<Looks>>,
    tiles: Query<(Entity, &Bands)>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    held: Option<Res<HoldMonkeys>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<HashMap<BandId, Drawn>>,
    mut calls: MessageWriter<SoundAt>,
    mut parts: Query<&mut Transform, With<MonkeyPart>>,
) {
    let eye = view.as_deref().map(|view| view.camera_local_m);
    let band_of = |(tile, k): &BandId| tiles.get(*tile).ok()?.1.0.get(*k);
    drawn.retain(|id, troop| {
        let off = |band: &Band| eye.map(|eye| band.foot.distance(eye));
        let keep = band_of(id).and_then(off).is_some_and(|off| off <= KEEP_M);
        if !keep {
            troop.despawn(&mut commands);
        }
        keep
    });
    let (Some(eye), Some(mut looks)) = (eye, looks) else {
        return;
    };
    for (tile, bands) in &tiles {
        for (k, band) in bands.0.iter().enumerate() {
            if band.foot.distance(eye) <= SPAWN_M {
                (drawn.entry((tile, k)))
                    .or_insert_with(|| Drawn::new(band, &mut commands, &mut looks, &mut meshes));
            }
        }
    }
    let fly = origin.to_render(eye);
    let (clock, dt) = (time.elapsed_secs_wrapped(), time.delta_secs());
    for (id, troop) in drawn.iter_mut() {
        let Some(band) = band_of(id) else {
            continue;
        };
        let foot = origin.to_render(band.foot);
        let whole = Transform::from_translation(foot);
        put(&mut commands, &mut parts, troop.branches, whole);
        let t = band.clock(clock, held.as_deref());
        for (i, (monkey, response)) in troop.monkeys.iter_mut().enumerate() {
            let pose = band.troop.pose(i, t);
            let to_fly = pose.turn.inverse() * (fly - foot - pose.at);
            let noticed = response.step(Style::Arboreal, to_fly, dt);
            // Only one that rests looks round.
            let looks = if pose.rests {
                response.turn(Style::Arboreal)
            } else {
                Quat::IDENTITY.slerp(response.turn(Style::Arboreal), 0.4)
            };
            for (part, to) in monkey.iter().zip(placed(band.kind, &pose, looks)) {
                put(&mut commands, &mut parts, *part, whole * to);
            }
            if noticed && i == 0 {
                calls.write(SoundAt {
                    voice: voices::of_monkey(band.kind),
                    at_m: band.foot + pose.at.as_dvec3(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::region::biome::{BiomeClass, VegetationEra};

    fn tree(kind: PlantKind, x: f64, z: f64, height_m: f32, seed: u32) -> Plant {
        Plant {
            kind,
            local_m: DVec3::new(x, 40.0, z),
            height_m,
            yaw: seed as f32,
            seed: seed.wrapping_mul(2_654_435_761),
            biome: BiomeClass::TropicalRainforest,
            era: VegetationEra::Modern,
        }
    }

    /// A forest: a tree every 7 m or so, one in four a palm.
    fn forest() -> Vec<Plant> {
        let at = |i: u32| {
            let jitter = |salt| f64::from(dice(i, salt)) * 4.0;
            let (x, z) = (f64::from(i % 30) * 7.0, f64::from(i / 30) * 7.0);
            let kind = if i.is_multiple_of(4) {
                PlantKind::Palm
            } else {
                PlantKind::BroadleafTree
            };
            tree(
                kind,
                x + jitter(5),
                z + jitter(6),
                18.0 + 14.0 * dice(i, 7),
                i,
            )
        };
        (0..900).map(at).collect()
    }

    #[test]
    fn a_forest_has_troops_well_apart_that_pass_tree_after_tree() {
        let bands = bands(&forest(), &[Monkey::Spider, Monkey::BlackSpider]);
        assert!((2..=9).contains(&bands.len()), "{}", bands.len());
        for (i, band) in bands.iter().enumerate() {
            assert!(band.troop.count >= 2, "{}", band.troop.count);
            assert!(band.troop.way.trees.len() >= 3);
            for other in &bands[..i] {
                assert!(other.foot.distance(band.foot) >= APART_M);
            }
        }
        // The same each time.
        let again = super::bands(&forest(), &[Monkey::Spider, Monkey::BlackSpider]);
        assert_eq!(again.len(), bands.len());
        assert!(
            again
                .iter()
                .zip(&bands)
                .all(|(a, b)| a.foot == b.foot && a.kind == b.kind)
        );
    }

    #[test]
    fn they_swing_clear_of_every_trunk_and_over_the_ground() {
        let forest = forest();
        for band in bands(&forest, &[Monkey::LarGibbon]) {
            for k in 0..200 {
                let at = band.foot + band.troop.pose(0, 0.2 * k as f32).at.as_dvec3();
                assert!(at.y > 40.0 + 2.5, "{at}");
                for plant in &forest {
                    let off = (plant.local_m - at).xz().length();
                    assert!(off > 0.3, "{off} m from the middle of a trunk");
                }
            }
        }
    }

    #[test]
    fn a_plain_with_a_few_trees_or_without_monkeys_has_none() {
        assert!(bands(&forest(), &[]).is_empty());
        let few: Vec<Plant> = forest().into_iter().step_by(37).collect();
        assert!(bands(&few, &[Monkey::Guereza]).is_empty());
    }

    #[test]
    fn draw_spawns_poses_calls_and_despawns_troops() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let forest = forest();
        let sample = bands(&forest, &[Monkey::Spider]);
        assert!(!sample.is_empty());
        let foot = sample[0].foot;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<RenderOrigin>()
            .add_message::<SoundAt>()
            .add_systems(Startup, setup)
            .add_systems(Update, draw);

        app.world_mut().spawn(Bands(sample));
        // Missing PlantView -> early return.
        app.update();
        let count_parts = |w: &mut World| {
            w.query_filtered::<Entity, With<MonkeyPart>>()
                .iter(w)
                .count()
        };
        assert_eq!(count_parts(app.world_mut()), 0);

        let view = PlantView {
            camera_local_m: foot + DVec3::new(1.0, 2.0, 1.0),
            ..super::super::bank(0.0, 0.08, false)
        };
        app.insert_resource(view);
        for t in 0..8 {
            app.insert_resource(HoldMonkeys(t as f32 * 0.4));
            app.update();
        }
        assert!(count_parts(app.world_mut()) > 0);

        // Move past KEEP_M -> despawns troops.
        app.insert_resource(PlantView {
            camera_local_m: foot + DVec3::new(10_000.0, 0.0, 0.0),
            ..super::super::bank(0.0, 0.08, false)
        });
        app.update();
        assert_eq!(count_parts(app.world_mut()), 0);
    }
}
