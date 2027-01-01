//! Wildlife encounters: the shell's half. The models, the rosters and the survey that decides
//! what a shrub tile shows are in [`timefly_wildlife`]; this module spawns them over the plant
//! tiles, animates and sounds them, and turns their coats into materials. Ground and tree
//! animals follow vegetation tiles; aquatic animals follow the ship systems and share their
//! water surface and wakes.
pub(crate) mod aquatic;
mod attention;
pub(crate) mod birds;
use attention::Attention;
mod basking;
mod bears;
pub(crate) mod coat;
pub(crate) mod colonies;
mod desert;
pub mod ducks;
pub(crate) mod great_herds;
pub mod hippos;
pub mod hominins;
mod llama;
pub(crate) mod marks;
mod monitor;
pub mod monkeys;
pub mod nests;
mod raccoons;
pub(crate) mod roamers;
pub(crate) mod roaming;
mod scales;
pub(crate) mod sightings;
pub mod squirrels;
mod street_animals;
mod voices;
pub mod walkers;
mod wire_birds;
use crate::plants::PlantTiles;
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::mobile::{Body, animal_body};
use crate::scene::tail;
use crate::scene::{PlantTileSystems, PlantView};
use crate::spotting::Spottable;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use timefly_core::discoveries::Find;
use timefly_core::discoveries::kinds::Phenomenon;
use timefly_core::fauna::ancient::Ancient;
use timefly_core::fauna::{Camel, Creature};
use timefly_core::terrain::drawn_ground_m;
use timefly_core::vegetation::{kinds::SizeClass, place::class_tile_m};
use timefly_wildlife::limbs::Swing;
use timefly_wildlife::*;
use timefly_wildlife::{
    bamboo, boughs, carcass, cenozoic, drinking, early, grazers, herds, horses, modern, on_foot,
    ornithischians, spinosaur, survey, theropods, zebras,
};

/// The animals as they stand on the plant view's ground, browsing the plant meshes' leaves.
pub(crate) fn land(view: &PlantView) -> Land<'_> {
    Land {
        grid: &view.grid,
        settings: &view.settings,
        leaves: crate::plants::meshes::browse_leaves,
    }
}

/// The animals: their coat material, the land and air animals over the plant tiles, and the sea
/// animals beside the boats. Added after the plants and the ships, whose tiles and boats they
/// follow (their systems order by those plugins' sets).
pub struct WildlifePlugin;

impl Plugin for WildlifePlugin {
    #[tracing::instrument(name = "WildlifePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        coat::register(app);
        install(app);
        aquatic::install(app);
    }
}

pub(super) fn install(app: &mut App) {
    birds::install(app);
    nests::install(app);
    desert::install(app);
    wire_birds::install(app);
    raccoons::install(app);
    ducks::install(app);
    hippos::install(app);
    squirrels::install(app);
    monkeys::install(app);
    hominins::install(app);
    app.init_resource::<colonies::Colonies>();
    app.init_resource::<great_herds::GreatHerds>();
    // The sound plugin reads these; register them here too for launches that make no sound.
    app.add_message::<crate::audio::SoundAt>();
    app.add_message::<crate::audio::Footfall>();
    app.init_resource::<sightings::Sightings>();
    app.init_resource::<roamers::Roamers>();
    app.init_resource::<crate::scene::RegionAssetTurn>();
    app.add_systems(
        Startup,
        setup.run_if(not(resource_exists::<crate::scene::GlobeRenderStatus>)),
    )
    .add_systems(
        Update,
        setup
            .run_if(resource_exists::<crate::scene::GlobeRenderStatus>)
            .run_if(not(resource_exists::<Models>))
            .run_if(crate::scene::region_assets_due),
    )
    .add_systems(
        PostUpdate,
        (
            colonies::update.after(PlantTileSystems),
            great_herds::update,
            great_herds::place.after(RenderOriginSystems),
            sightings::update,
            roamers::seek,
            populate.after(PlantTileSystems),
            roaming::advance,
            attention::update,
            llama::animate_spit.after(RenderOriginSystems),
            bears::scratch,
            basking::settle,
            basking::settle_on_boulders.after(PlantTileSystems),
            roaming::bend.after(RenderOriginSystems),
            animate.after(RenderOriginSystems),
        )
            .chain()
            .before(TransformSystems::Propagate),
    );
}

/// About how wide (m) a drawn grove of bamboo is.
const GROVE_M: f32 = 5.0;

#[derive(Component)]
struct Surveyed;

#[derive(Component)]
pub(super) struct Pose {
    at: DVec3,
    yaw: f32,
    /// How far (rad) it leans down the bank it drinks from.
    lean: f32,
    scale: f32,
    phase: f32,
    motion: Motion,
    attention: Option<Entity>,
    /// Who moves it about, and which of that one's animals it is ([`roaming`]).
    roams: Option<(Entity, usize)>,
}

#[derive(Resource)]
pub(super) struct Models {
    parts: Vec<Vec<Part>>,
    land_marks: Vec<marks::Look>,
}

struct Part {
    body: Body,
    mesh: Handle<Mesh>,
    paint: Handle<coat::CoatMaterial>,
    motion: Motion,
    /// The whole model's size, shared by all its parts.
    size: Size,
    /// Where the joints lie that a snake's body bends at ([`Motion::Spine`]).
    binds: Option<Handle<SkinnedMeshInverseBindposes>>,
}
/// Every land model by name with its parts' meshes and coat materials, at rest (the
/// `animal_sheet` example). An ape also shows as `<name>_feeding`: the hand at its mouth and
/// the jaw open on the leaves.
pub fn sheet() -> Vec<(String, Vec<(Mesh, coat::CoatMaterial)>)> {
    let mut all = named_models();
    let feeding: Vec<_> = all
        .iter()
        .filter(|(_, m)| {
            m.iter()
                .any(|(_, motion)| matches!(motion, Motion::Feed(..)))
        })
        .map(|(name, model)| (format!("{name}_feeding"), feeding_pose(model)))
        .collect();
    all.extend(feeding);
    all.into_iter()
        .map(|(name, model)| {
            let height = if name.starts_with("x_") {
                0.
            } else {
                model_height(&model)
            };
            let parts = model
                .into_iter()
                .filter(|(_, motion)| motion.shows_at_rest())
                .map(|(Painted(mesh, colour, coat), _)| {
                    (mesh, coat::material(colour, coat, height))
                })
                .collect();
            (name, parts)
        })
        .collect()
}

/// The parts of `model`, whose main colour joins the `colours`. The coat's gradients follow
/// `height`, by default the whole model's own (0: the groves, which take none).
fn build_parts(
    model: Model,
    height: Option<f32>,
    colours: &mut Vec<Color>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<coat::CoatMaterial>,
    mut binds: Option<&mut Assets<SkinnedMeshInverseBindposes>>,
) -> Vec<Part> {
    colours.push(main_colour(&model).unwrap_or(Color::WHITE));
    let height = height.unwrap_or_else(|| model_height(&model));
    model
        .into_iter()
        .map(|(Painted(mesh, colour, coat), motion)| {
            let snake = match motion {
                Motion::Spine(snake) => Some(snake),
                _ => None,
            };
            Part {
                size: Size::Body(0.),
                body: animal_body(&mesh),
                mesh: meshes.add(match snake {
                    Some(snake) => snake.rig(mesh),
                    None => mesh,
                }),
                paint: materials.add(coat::material(colour, coat, height)),
                motion,
                // The headless tests draw nothing and do without.
                binds: snake
                    .zip(binds.as_deref_mut())
                    .map(|(snake, binds)| binds.add(snake.inverse_binds())),
            }
        })
        .collect()
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<coat::CoatMaterial>>,
    mut binds: Option<ResMut<Assets<SkinnedMeshInverseBindposes>>>,
    mut turn: Option<ResMut<crate::scene::RegionAssetTurn>>,
    frame: Option<Res<bevy::diagnostic::FrameCount>>,
) {
    if !crate::scene::claim_region_asset_turn(turn.as_deref_mut(), frame.map(|f| f.0)) {
        return;
    }
    use Motion::*;
    let mut colours = Vec::new();
    let mut build = |model: Model, height: Option<f32>| {
        let binds = binds.as_deref_mut();
        build_parts(
            model,
            height,
            &mut colours,
            &mut meshes,
            &mut materials,
            binds,
        )
    };
    let mut parts: Vec<Vec<Part>> = [
        browser(),
        sleeper(),
        vec![(bones(), Still)],
        grazers::horned(),
        grazers::plated(),
    ]
    .into_iter()
    .map(|m| build(m, None))
    .collect();
    assert_eq!(parts.len(), PLATED + 1);
    assert_eq!(parts.len(), early::LYSTRO);
    parts.extend(early::models().map(|m| build(m, None)));
    let dinosaurs = (theropods::TYRANNOSAUR..cenozoic::BASE).filter_map(dinosaur);
    parts.extend(dinosaurs.map(|m| build(m, None)));
    assert_eq!(parts.len(), cenozoic::BASE);
    parts.extend(
        cenozoic::ALL
            .iter()
            .map(|&s| build(cenozoic::model(s), None)),
    );
    assert_eq!(parts.len(), modern::BASE);
    parts.extend(modern::ALL.iter().map(|&s| build(modern::model(s), None)));
    assert_eq!(parts.len(), drinking::BASE);
    let standing = modern::model(modern::Animal::Elephant);
    let mut elephant = build(
        vec![(
            modern::drinking_trunk(drinking::TRUNK),
            Drink(drinking::TRUNK, 0.),
        )],
        Some(model_height(&standing)),
    );
    elephant.extend(
        parts[modern::BASE + modern::Animal::Elephant as usize]
            .iter()
            .filter(|p| !matches!(p.motion, Swing(_)))
            .map(|p| Part {
                size: p.size,
                body: p.body.clone(),
                mesh: p.mesh.clone(),
                paint: p.paint.clone(),
                motion: match p.motion {
                    Head(..) => p.motion,
                    _ => Still,
                },
                binds: None,
            }),
    );
    parts.push(elephant);
    let zebra = model_height(&modern::model(modern::Animal::Zebra));
    parts.push(build(zebras::drinking(), Some(zebra)));
    assert_eq!(parts.len(), bamboo::GROVE);
    parts.push(build(bamboo::grove(), Some(0.)));
    parts.push(build(modern::lioness(), None));
    parts.push(build(desert::camel(false), None));
    parts.push(build(desert::camel(true), None));
    assert_eq!(parts.len(), bears::CLAWING);
    parts.push(build(modern::clawing_bear(modern::Animal::Grizzly), None));
    parts.push(build(modern::clawing_bear(modern::Animal::SunBear), None));
    assert_eq!(parts.len(), boughs::DRAPED);
    parts.push(build(modern::draped_leopard(), None));
    // The horse's other coats, on the same meshes.
    assert_eq!(parts.len(), horses::OTHER_COATS);
    for coat in 1..horses::COATS.len() {
        let model = horses::model(coat);
        colours.push(main_colour(&model).unwrap_or(Color::WHITE));
        let height = model_height(&model);
        let mut paints: Vec<(Color, timefly_wildlife::coat::Coat, Handle<_>)> = Vec::new();
        let mut horse = Vec::with_capacity(model.len());
        for ((Painted(_, colour, coat), motion), shape) in
            model.into_iter().zip(&parts[horses::HORSE])
        {
            let known = paints.iter().find(|(c, k, _)| (*c, *k) == (colour, coat));
            let paint = known.map(|(.., paint)| paint.clone()).unwrap_or_else(|| {
                let paint = materials.add(coat::material(colour, coat, height));
                paints.push((colour, coat, paint.clone()));
                paint
            });
            horse.push(Part {
                size: shape.size,
                body: shape.body.clone(),
                mesh: shape.mesh.clone(),
                paint,
                motion,
                binds: None,
            });
        }
        parts.push(horse);
    }
    assert_eq!(parts.len(), on_foot::BASE);
    for model in on_foot::models() {
        parts.push(build_parts(
            model,
            None,
            &mut colours,
            &mut meshes,
            &mut materials,
            None,
        ));
    }
    assert_eq!(parts.len(), carcass::BASE);
    for model in carcass::models() {
        parts.push(build_parts(
            model,
            None,
            &mut colours,
            &mut meshes,
            &mut materials,
            None,
        ));
    }
    let mut land_marks = Vec::with_capacity(parts.len());
    for (kind, model) in parts.iter_mut().enumerate() {
        let size = if kind == bamboo::GROVE {
            // It is never marked: any look keeps the places in line.
            land_marks.push(sightings::WALRUSES);
            Size::Plant
        } else {
            let (lo, hi) = model
                .iter()
                .filter_map(|p| meshes.get(&p.mesh)?.attribute(Mesh::ATTRIBUTE_POSITION))
                .filter_map(|a| a.as_float3())
                .flatten()
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &v| {
                    (lo.min(v.into()), hi.max(v.into()))
                });
            let extent = hi - lo;
            land_marks.push(sightings::model_look(kind, extent, colours[kind]));
            Size::Body(extent.max_element().max(0.))
        };
        for p in model {
            p.size = size;
        }
    }
    commands.insert_resource(Models { parts, land_marks });
}

/// Shrub tiles surveyed for encounters in one frame, nearest first.
const SURVEYS_PER_FRAME: usize = 2;
fn populate(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    models: Option<Res<Models>>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
    surveyed: Query<(), With<Surveyed>>,
    (colonies, herds, mut sightings): (
        Res<colonies::Colonies>,
        Res<great_herds::GreatHerds>,
        ResMut<sightings::Sightings>,
    ),
) {
    let (Some(view), Some(tiles), Some(models)) = (view, tiles, models) else {
        return;
    };
    if !timefly_core::fauna::has_land_fauna(view.grid.spec.snapshot)
        || !tiles
            .grid()
            .is_some_and(|g| std::sync::Arc::ptr_eq(g, &view.grid))
        // A tile is surveyed once, so its haulout must be known first.
        || !colonies.settled()
    {
        return;
    }
    // Survey the nearest new tiles first, a few per frame: a dive or a date
    // change shows dozens at once, and each survey samples the ground
    // thousands of times.
    let mut waiting: Vec<_> = tiles
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Shrub && !surveyed.contains(t.entity))
        .collect();
    waiting.sort_unstable_by(|a, b| a.distance_m.total_cmp(&b.distance_m));
    let survey_shores = timefly_core::fauna::survey_shores(view.grid.spec.snapshot);
    let settled = timefly_core::fauna::is_cenozoic(view.grid.spec.snapshot);
    let mut budget = SURVEYS_PER_FRAME;
    for tile in waiting {
        if budget == 0 {
            break;
        }
        // A shrub tile fits within one tree tile. Wait for its actual trunks
        // and keep the whole encounter inside the shrub tile with a buffer.
        let centre = tile.key.centre();
        let half = class_tile_m(SizeClass::Shrub) * 0.5;
        let Some(forest) = tiles.tile_at(SizeClass::Tree, centre) else {
            continue;
        };
        // Wait too for a great herd whose animals are still to be put on their ground.
        let Some(herd) = herds.in_tile(centre, half) else {
            continue;
        };
        // A herd that is met here roams past the tile, and so does a caravan.
        let seed = survey::tile_seed(tile.key.ix, tile.key.iz);
        let caravan = || desert::may_have_caravan(&view.grid, centre, seed);
        let mut rect = tile.key.rect();
        if let Some(home_m) = (sightings.herd_in(centre, half))
            .or_else(|| caravan().then_some(timefly_wildlife::roam::MARCH_M))
        {
            rect.min_m = rect.min_m.map(|m| m - home_m);
            rect.size_m += 2. * home_m;
        }
        // Like the plants, wait while a settlement tile that reaches this one
        // is not placed: an answer of "none" now would let an animal stand in
        // a village for good.
        let field = match settlements
            .as_ref()
            .filter(|_| settled)
            .map(|s| s.field_for(rect, &view.grid))
        {
            None => None,
            Some(Some(field)) => field,
            Some(None) => continue,
        };
        commands.entity(tile.entity).insert(Surveyed);
        budget -= 1;
        let trees = trunks(&forest.plants, centre, half);
        let cleared = |x, z| field.as_ref().is_some_and(|f| f.cleared(x, z));
        let ground = land(&view);
        let habitat = herds::Habitat {
            view: &ground,
            centre,
            forest: &forest.plants,
            trees: &trees,
            cleared: &cleared,
        };
        let marked = sightings.in_tile(&habitat);
        let setting = roaming::Setting {
            view: &view,
            tiles: &tiles,
            models: &models,
            tile: tile.entity,
            centre,
            half,
            plants: &tile.plants,
            cleared: &cleared,
        };
        let survey = survey::Survey {
            half,
            seed,
            plants: &tile.plants,
            field: field.as_deref(),
            marked,
            colony: colonies.in_tile(centre, half),
            penned: [colonies.penned_in_tile(centre, half), herd].concat(),
            haulout: colonies.hauled_out_in_tile(centre, half),
            survey_shores,
            habitat,
        };
        let mut placements = survey::decide(&survey);
        let penned = !survey.penned.is_empty();
        roaming::march(&mut commands, &setting, &mut placements);
        if !penned {
            roaming::gather(&mut commands, &setting, &mut placements);
        }
        let animals =
            |p: &&_| !matches!(p, survey::Placement::Whole { kind, .. } if *kind == bamboo::GROVE);
        // A paddock's animals stay in it, and those of a group that rests where they lie.
        let stays = penned || placements.iter().filter(animals).count() > 1;
        for placement in placements {
            if let Some(walker) = nesting(&survey.habitat, &tiles, &placement) {
                commands.spawn((ChildOf(tile.entity), walker));
                continue;
            }
            if roaming::set_out(
                &mut commands,
                &setting,
                &placement,
                survey.marked.is_some(),
                stays,
            ) {
                continue;
            }
            match placement {
                survey::Placement::Whole {
                    kind,
                    at,
                    yaw,
                    scale,
                    seed,
                } => spawn(
                    &mut commands,
                    &models,
                    tile.entity,
                    kind,
                    at,
                    yaw,
                    scale,
                    seed,
                ),
                survey::Placement::Dipped {
                    kind,
                    at,
                    yaw,
                    seed,
                    lean,
                    angle,
                } => {
                    spawn_parts(
                        &mut commands,
                        tile.entity,
                        &models.parts[kind],
                        kind,
                        at,
                        yaw,
                        1.,
                        seed,
                        [lean, angle],
                        None,
                        &[],
                    );
                }
            }
        }
    }
}

/// The turtle of `placement` on its walk, if it is one and has a way to the water. One without
/// stays where it lies.
fn nesting(
    habitat: &herds::Habitat,
    tiles: &PlantTiles,
    placement: &survey::Placement,
) -> Option<walkers::Walker> {
    let survey::Placement::Whole { kind, at, seed, .. } = *placement else {
        return None;
    };
    if kind != modern::BASE + modern::Animal::Turtle as usize {
        return None;
    }
    let reach_m = timefly_core::shore_walk::SEA_TURTLE.reach_m;
    let solids = walkers::solids(tiles, at.xz(), reach_m);
    let (kind, walk) = walkers::turtle_walk(habitat, &solids, at.xz())?;
    Some(walkers::Walker {
        kind,
        walk,
        seed,
        scale: 0.85 + (seed % 26) as f32 * 0.01,
    })
}

/// The trunks within `half` of `centre` that animals keep clear of: centre and radius (m).
/// Baobabs' swollen trunks count at their full girth.
fn trunks(
    forest: &[timefly_core::vegetation::place::Plant],
    centre: DVec2,
    half: f64,
) -> Vec<(DVec2, f64)> {
    use timefly_core::vegetation::kinds::{foot_share, plant_variant};
    forest
        .iter()
        .filter(|t| (t.local_m.xz() - centre).abs().max_element() <= half)
        .map(|t| {
            let radius = foot_share(t.kind, plant_variant(t.seed));
            (t.local_m.xz(), f64::from(t.height_m * radius))
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    commands: &mut Commands,
    models: &Models,
    parent: Entity,
    kind: usize,
    at: DVec3,
    yaw: f32,
    scale: f32,
    seed: u32,
) {
    spawn_parts(
        commands,
        parent,
        &models.parts[kind],
        kind,
        at,
        yaw,
        scale,
        seed,
        [0.; 2],
        None,
        &[],
    );
}
/// What seeing the model `kind` counts as.
fn find_of(kind: usize) -> Find {
    use modern::Animal::*;
    let living = |a| Find::creature(Creature::Living(a));
    match on_foot::resting(kind) {
        herds::LIONESS => living(Lion),
        bears::CLAWING => living(Grizzly),
        bears::SUN_CLAWING => living(SunBear),
        boughs::DRAPED => living(Leopard),
        bamboo::GROVE => Find::phenomenon(Phenomenon::BambooGrove),
        k if k == drinking::BASE => living(Elephant),
        k if k == drinking::BASE + 1 => living(Zebra),
        k if k == desert::BASE => Find::camel(Camel::Dromedary),
        k if k == desert::BASE + 1 => Find::camel(Camel::Bactrian),
        k if horses::is_horse(k) => living(IcelandicHorse),
        k if k >= modern::BASE => living(modern::ALL[k - modern::BASE]),
        k if k >= cenozoic::BASE => {
            Find::creature(Creature::Fossil(cenozoic::ALL[k - cenozoic::BASE]))
        }
        k => Find::creature(Creature::Ancient(Ancient::ALL[k])),
    }
}

/// Puts up an animal's parts; what minds the fly for it, if it has a head that turns. A snake's
/// body, bound to its `joints`, is only put up with them.
#[allow(clippy::too_many_arguments)]
fn spawn_parts(
    commands: &mut Commands,
    parent: Entity,
    parts: &[Part],
    kind: usize,
    at: DVec3,
    yaw: f32,
    scale: f32,
    seed: u32,
    [lean, dip]: [f32; 2],
    roams: Option<(Entity, usize)>,
    joints: &[Entity],
) -> Option<Entity> {
    let watcher = Attention::new(parts, at, yaw, scale, voices::of_kind(kind))
        .map(|a| commands.spawn((ChildOf(parent), a)).id());
    let size = parts.first().map_or(Size::Body(0.), |p| p.size);
    let (fade, end) = size.fade(scale);
    // The first part drawn stands for the whole in the tally, but for what lies dead.
    let mut spottable = carcass::kill(kind).is_none().then(|| {
        Spottable::new(
            find_of(kind),
            match size {
                Size::Body(m) => m * scale,
                Size::Plant => GROVE_M,
            },
        )
    });
    let breathes = parts.iter().any(|p| matches!(p.motion, Motion::Breathe));
    for part in parts {
        if matches!(part.motion, Motion::Spit) {
            if let Some(id) = watcher
                && llama::spits(seed)
            {
                commands.spawn((
                    ChildOf(parent),
                    Mesh3d(part.mesh.clone()),
                    MeshMaterial3d(part.paint.clone()),
                    RenderLayers::layer(TERRAIN_LAYER),
                    Visibility::Hidden,
                    NotShadowCaster,
                    llama::Spit::new(id, scale),
                ));
            }
            continue;
        }
        let spine = matches!(part.motion, Motion::Spine(_));
        if spine && joints.is_empty() {
            continue;
        }
        let mut entity = commands.spawn((
            ChildOf(parent),
            Mesh3d(part.mesh.clone()),
            MeshMaterial3d(part.paint.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: fade..end,
                use_aabb: false,
            },
            Pose {
                at,
                yaw,
                lean,
                scale,
                phase: (seed % 631) as f32 * 0.01 + (scale - 1.) * 5.,
                attention: if matches!(
                    part.motion,
                    Motion::Still
                        | Motion::Breathe
                        | Motion::Heave(_)
                        | Motion::Forelimbs(_)
                        | Motion::Swish(..)
                        | Motion::Claw(..)
                        | Motion::Leg(..)
                        | Motion::Sway(_)
                        | Motion::Spine(_)
                        | Motion::Bitten(..)
                ) {
                    None
                } else {
                    watcher
                },
                roams,
                motion: match part.motion {
                    Motion::Drink(p, _) => Motion::Drink(p, dip),
                    Motion::Swish(root, _) => Motion::Swish(root, breathes),
                    other => other,
                },
            },
        ));
        if let Some(spottable) = spottable.take() {
            entity.insert(spottable);
        }
        if spine {
            // The skin is where its joints are, and so is what it bumps into ([`roaming`]).
            entity.insert((
                SkinnedMesh {
                    inverse_bindposes: part.binds.clone().unwrap_or_default(),
                    joints: joints.to_vec(),
                },
                NoFrustumCulling,
            ));
        } else if matches!(size, Size::Body(_)) {
            entity.insert(part.body.clone());
        }
        if !size.casts_shadow(scale) {
            entity.insert(NotShadowCaster);
        }
    }
    watcher
}
/// Shrinks a part, placed as `t`, that shows only at times: eyes that open, the skin and the holes
/// of a carcass, and the meat in a hunter's jaws.
fn hide(t: &mut Transform, pose: &Pose, figure: Option<&roam::Figure>, alert: f32) {
    let (middle, left) = match pose.motion {
        // The eyes retract into the skull.
        Motion::Wake(eye) => (eye, alert),
        Motion::Bitten(site, level, inside) => {
            let gone = figure.map_or(0, |f| f.eaten[usize::from(site)]);
            (inside, f32::from(gone == level))
        }
        Motion::Morsel(at) => (at, figure.map_or(0., |f| f.holds) * (1. - alert)),
        _ => return,
    };
    // Never to nothing, which would leave its matrix singular.
    let left = left.max(0.01);
    t.scale *= left;
    t.translation += t.rotation * (middle * pose.scale * (1. - left));
}
/// How much a breathing body stretches up at `clock` (s), as a share of its height.
fn breath(clock: f32, phase: f32) -> f32 {
    0.036 * (clock * 1.45 + phase).sin()
}
fn apply_nod(
    t: &mut Transform,
    pose: &Pose,
    figure: Option<&timefly_wildlife::roam::Figure>,
    alert: f32,
) {
    let Some([neck, head]) = figure.and_then(|f| f.nod(alert)) else {
        return;
    };
    let swing = match pose.motion {
        Motion::Neck => neck,
        Motion::Head(..) | Motion::Blink(_) | Motion::Ear(..) | Motion::Chew(_) => head,
        _ => Swing::REST,
    };
    t.translation += t.rotation * swing.shift * pose.scale;
    t.rotation *= swing.turn;
}

fn hinge_turn(
    motion: Motion,
    clock: f32,
    phase: f32,
    alert: f32,
    still: f32,
) -> Option<(Vec3, Quat)> {
    let (pivot, turn) = match motion {
        Motion::Drink(pivot, angle) => {
            // Pause at the water, lift, then take another sip.
            let lift = (clock * 1.17 + phase).sin().max(0.).powi(2);
            (
                pivot,
                Quat::from_rotation_z((angle + 0.24 * lift) * (1. - alert)),
            )
        }
        Motion::Nod(pivot, amplitude) => (
            pivot,
            Quat::from_rotation_z(
                -amplitude * (1. - alert) * still * (0.5 + 0.5 * (clock * 0.82 + phase).sin()),
            ),
        ),
        Motion::Swing(pivot) => (
            pivot,
            Quat::from_rotation_x(0.16 * (clock * 1.18 + phase).sin()),
        ),
        Motion::Munch(pivot, _) => {
            let chew = modern::feed_chew(modern::feed_cycle(clock, phase));
            (
                pivot,
                Quat::from_rotation_z(
                    -0.08 * chew * (1. - alert) * still * (1. + (clock * 6. + phase).sin()),
                ),
            )
        }
        Motion::Chew(pivot) => (
            pivot,
            Quat::from_rotation_z(-0.11 * (1. - alert) * (1. + (clock * 5. + phase).sin())),
        ),
        _ => return None,
    };
    Some((pivot, turn))
}

fn apply_motion(
    t: &mut Transform,
    pose: &Pose,
    figure: Option<&timefly_wildlife::roam::Figure>,
    clock: f32,
    alert: f32,
    still: f32,
) {
    if let Some((pivot, turn)) = hinge_turn(pose.motion, clock, pose.phase, alert, still) {
        let hinge = pivot * pose.scale;
        t.translation += t.rotation * (hinge - turn * hinge);
        t.rotation *= turn;
        return;
    }
    match pose.motion {
        Motion::Leg(limb, bone) => {
            if let Some(figure) = figure {
                let swing = figure.swing(&limb, bone);
                t.translation += t.rotation * swing.shift * pose.scale;
                t.rotation *= swing.turn;
            }
        }
        Motion::Sway(root) => {
            let (aside, up) = figure.map_or((0., 0.), |f| (f.tail, f.tail_up));
            let turn = Quat::from_rotation_y(aside) * Quat::from_rotation_z(-up);
            t.translation += t.rotation * (root - turn * root) * pose.scale;
            t.rotation *= turn;
        }
        Motion::Wake(_) | Motion::Bitten(..) | Motion::Morsel(_) => {
            hide(t, pose, figure, alert);
        }
        Motion::Claw(shoulder, offset) => {
            let turn = Quat::from_rotation_z(-0.3 * modern::rake(clock, pose.phase, offset));
            t.translation += t.rotation * (shoulder - turn * shoulder) * pose.scale;
            t.rotation *= turn;
        }
        Motion::Forelimbs(pivot) => {
            let idle = -0.115 * (1. + (clock * 0.82 + pose.phase).sin());
            let turn = Quat::from_rotation_z(idle * still + figure.map_or(0., |f| f.arms));
            t.translation += t.rotation * (pivot - turn * pivot) * pose.scale;
            t.rotation *= turn;
        }
        Motion::Breathe => t.scale.y += breath(clock, pose.phase),
        Motion::Heave(middle) => {
            let deeper = breath(clock, pose.phase);
            t.scale.y += deeper;
            t.translation -= t.rotation * Vec3::Y * middle * deeper;
        }
        Motion::Swish(root, breathes) => {
            if breathes {
                t.scale.y += breath(clock, pose.phase);
            }
            let turn = tail::swish(clock, pose.phase, tail::SWISH_RAD);
            t.translation += t.rotation * (t.scale * tail::shift(root, turn));
            t.rotation *= turn;
        }
        Motion::Tusks(root) => {
            // Short juvenile tusks stay seated at the upper jaw.
            if pose.scale < 0.7 {
                let shrink = Vec3::new(0.29, 0.47, 0.75);
                t.translation += t.rotation * (root * (Vec3::ONE - shrink) * pose.scale);
                t.scale *= shrink;
            }
        }
        Motion::Feed(arm, limb) => {
            let reach = modern::feed_reach(modern::feed_cycle(clock, pose.phase));
            let foot = figure.map_or(Swing::REST, |f| f.swing(&limb, arm.bone()));
            let swing = modern::fed(arm, reach * (1. - alert) * still, foot);
            t.translation += t.rotation * swing.shift * pose.scale;
            t.rotation *= swing.turn;
            if arm == modern::Arm::Leaves {
                t.scale *= still.max(0.01);
            }
        }
        _ => {}
    }
}

fn animate(
    time: Res<Time>,
    origin: Option<Res<RenderOrigin>>,
    animals: Query<&Attention>,
    roaming: Query<&roaming::Roaming>,
    mut parts: Query<(&Pose, &mut Transform)>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (pose, mut transform) in &mut parts {
        let figure = (pose.roams).and_then(|(id, i)| roaming.get(id).ok()?.figure(i));
        let (at, turn) = figure.map_or_else(
            || {
                let lean = Quat::from_rotation_z(-pose.lean);
                (pose.at, Quat::from_rotation_y(pose.yaw) * lean)
            },
            |f| (f.at, f.turn),
        );
        let mut t = Transform::from_translation(origin.to_render(at))
            .with_rotation(turn)
            .with_scale(Vec3::splat(pose.scale));
        let clock = time.elapsed_secs();
        let watch = pose.attention.and_then(|id| animals.get(id).ok());
        let alert = watch.map_or(0., Attention::weight);
        // One on the move doesn't feed.
        let still = figure.map_or(1., |f| 1. - f.going);
        // A grazer's neck and head go down to the grass.
        apply_nod(&mut t, pose, figure, alert);
        apply_motion(&mut t, pose, figure, clock, alert, still);
        if let Some(a) = watch {
            a.apply(pose, &mut t, origin.to_render(at));
        }
        transform.set_if_neq(t);
    }
}

/// The flat river bank of [`timefly_wildlife::test_support::bank`] as a plant view, the camera
/// at its origin.
#[cfg(test)]
pub(crate) fn bank(level: f32, slope: f32, river: bool) -> PlantView {
    let b = timefly_wildlife::test_support::bank(level, slope, river);
    PlantView {
        grid: b.grid,
        settings: b.settings,
        camera_local_m: DVec3::ZERO,
        heading: DVec2::Y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plants::meshes::browse_leaves;
    use Vec3 as V;
    use modern::{Animal::Giraffe, approaches};
    use timefly_core::region::biome::BiomeClass::*;

    #[test]
    fn painted_geometry() {
        for (Painted(mesh, colour, _), _) in browser()
            .into_iter()
            .chain(sleeper())
            .chain([(bones(), Motion::Still)])
        {
            assert!(mesh.count_vertices() > 0);
            assert!(crate::scene::shade_floor_emissive(colour).red > 0.);
        }
    }

    #[test]
    fn giraffe_muzzle_meets_rotated_canopy() {
        use timefly_core::{
            region::biome::VegetationEra,
            vegetation::{
                kinds::{PlantKind, plant_variant},
                place::Plant,
            },
        };
        for kind in [PlantKind::Acacia, PlantKind::BroadleafTree] {
            for seed in [0, 4096, 8192] {
                let mut tree = Plant {
                    kind,
                    seed,
                    local_m: DVec3::new(32., 1., -12.),
                    yaw: 1.23,
                    height_m: 6.,
                    biome: MonsoonSavanna,
                    era: VegetationEra::Modern,
                };
                // Different crowns carry their first leaves at different heights.
                // Sweep the savanna tree range and check every reachable height.
                let mut reachable = 0;
                for decimetres in 40..=140 {
                    tree.height_m = decimetres as f32 / 10.;
                    let Some((at, yaw)) = approaches(browse_leaves, &tree, Giraffe)
                        .find(|(p, _)| (p.y - tree.local_m.y).abs() < 0.18)
                    else {
                        continue;
                    };
                    reachable += 1;
                    let mouth =
                        at + (Quat::from_rotation_y(yaw) * V::new(2.30, 4.74, 0.)).as_dvec3();
                    assert!(
                        browse_leaves(tree.kind, plant_variant(seed))
                            .iter()
                            .any(|leaf| (tree.local_m
                                + (Quat::from_rotation_y(tree.yaw) * *leaf * tree.height_m)
                                    .as_dvec3())
                            .distance(mouth)
                                < 0.001)
                    );
                }
                assert!(
                    reachable >= 5,
                    "variant {seed} has {reachable} reachable heights"
                );
                for h in [2., 25.] {
                    tree.height_m = h;
                    assert!(approaches(browse_leaves, &tree, Giraffe).next().is_none());
                }
            }
        }
    }

    #[test]
    fn animate_moves_every_motion_variant() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                500,
            )))
            .insert_resource(RenderOrigin::default())
            .add_systems(Update, animate);

        let pivot = Vec3::new(0.2, 0.8, 0.0);
        let limb = timefly_wildlife::limbs::Limb {
            hip: Vec3::new(0.0, 1.0, 0.0),
            knee: Vec3::new(0.0, 0.6, 0.1),
            ankle: Vec3::new(0.0, 0.2, -0.05),
            ball: Vec3::new(0.0, 0.0, 0.05),
        };
        let motions = [
            (Motion::Forelimbs(pivot), 1.0),
            (Motion::Swish(pivot, true), 1.0),
            (Motion::Swish(pivot, false), 1.0),
            (Motion::Drink(pivot, -0.5), 1.0),
            (Motion::Nod(pivot, 0.3), 1.0),
            (Motion::Swing(pivot), 1.0),
            (Motion::Feed(modern::Arm::Leaves, limb), 1.0),
            (Motion::Feed(modern::Arm::Upper, limb), 1.0),
            (Motion::Munch(pivot, 0.2), 1.0),
            (Motion::Chew(pivot), 1.0),
            (Motion::Leg(limb, timefly_wildlife::limbs::Bone::Thigh), 1.0),
            (Motion::Tusks(pivot), 0.5),
            (Motion::Heave(0.3), 1.0),
            (Motion::Breathe, 1.0),
            (Motion::Claw(pivot, 0.1), 1.0),
            (Motion::Sway(pivot), 1.0),
            (Motion::Wake(pivot), 1.0),
        ];
        let entities: Vec<Entity> = motions
            .iter()
            .enumerate()
            .map(|(i, &(motion, scale))| {
                app.world_mut()
                    .spawn((
                        Pose {
                            at: DVec3::new(i as f64, 0.0, 0.0),
                            yaw: 0.0,
                            lean: 0.0,
                            scale,
                            phase: 0.3,
                            motion,
                            attention: None,
                            roams: None,
                        },
                        Transform::default(),
                    ))
                    .id()
            })
            .collect();
        app.update();
        app.update();
        for (i, e) in entities.into_iter().enumerate() {
            let t = app.world().get::<Transform>(e).unwrap();
            assert!(t.translation.is_finite(), "variant {i}");
        }
        // Tusks on a juvenile (scale 0.5) shrink below uniform scale.
        let tusks_e = app
            .world_mut()
            .query::<(&Pose, &Transform)>()
            .iter(app.world())
            .find(|(p, _)| matches!(p.motion, Motion::Tusks(_)))
            .map(|(_, t)| *t)
            .unwrap();
        assert!(tusks_e.scale.x < 0.5);
    }
}
