//! The stick nests in the treetops ([`timefly_wildlife::nests`]). One in some of the trees where an
//! eagle or a hawk perches ([`super::birds`]) holds its nest, if it is tall and, for the bald
//! eagle, near water. In the tallest trees of a city, and of its landmark parks ([`ParkTrees`]), the
//! crows of the country ([`wire_birds`]) nest. Each nest lies where the leaves over the trunk end.
//! The nests of a tile of trees or of a park are found once and kept on its entity, so they go
//! with it.
use super::attention::Response;
use super::birds::{Perch, raptor};
use super::street_animals::{Drawn, drawn_part, fur_or_feathers, point_at_swatches, put};
use super::wire_birds as crows;
use super::*;
use crate::application::dive::Waters;
use crate::audio::SoundAt;
use crate::landmarks::ParkTrees;
use crate::plants::material::{SWAY_AMPLITUDE, pcg, sway_offset};
use crate::plants::meshes::{Climb, LEAVES_END, climb};
use crate::plants::thinning::{drawn_reach_m, thin_start_m};
use crate::plants::tiles::PlantAssets;
use crate::settlement::SettlementTiles;
use std::collections::HashMap;
use timefly_core::fauna::ranges::PerchedAnimal;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::wire_birds::{WireBird, wire_birds};
use timefly_core::vegetation::kinds::{PlantKind, plant_variant};
use timefly_core::vegetation::place::Plant;
use timefly_settlement::street_detail::wire_birds::Perched;
use timefly_wildlife::nests::{CROWS_APART_M, CROWS_AT_HOME, HELD, NEAR_WATER_M, Nest, fork};

/// How far off (m) a raptor's nest and a crow's are drawn at most.
const RAPTORS_M: f32 = 260.0;
const CROWS_M: f32 = 150.0;
/// A nest is gone before its tree can be, which thins out with distance: by this share of the
/// tree's reach.
const BEFORE_TREE: f32 = 0.85;
/// The least height (m) of a tree with a raptor's nest, and with a crow's.
const RAPTOR_TREE_M: f32 = 14.0;
const CROW_TREE_M: f32 = 8.0;
/// One in this many of the raptors' perches in such trees has a nest.
const ONE_PERCH_IN: u32 = 6;
/// How much of a nest's depth stands out of the leaves.
const OUT_OF_LEAVES: f32 = 0.4;
/// The crows' share of a country's flocks at which they nest as thickly as they do in Vienna.
const MANY_CROWS: f64 = 0.4;

pub(super) fn install(app: &mut App) {
    app.add_message::<SoundAt>()
        .add_systems(Startup, setup)
        .add_systems(
            PostUpdate,
            (
                (find_raptors, find_crows).after(PlantTileSystems),
                draw.after(RenderOriginSystems),
            )
                .chain()
                .before(TransformSystems::Propagate),
        );
}

#[derive(Resource)]
struct Looks {
    of: HashMap<(Nest, bool), Handle<Mesh>>,
    fork: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let looks = [true, false].into_iter().flat_map(|in_use| {
        Nest::ALL.map(|nest| {
            let mut mesh = nest.model(in_use);
            point_at_swatches(&mut mesh);
            ((nest, in_use), mesh)
        })
    });
    let mut fork = fork();
    point_at_swatches(&mut fork);
    commands.insert_resource(Looks {
        of: looks.map(|(of, mesh)| (of, meshes.add(mesh))).collect(),
        fork: meshes.add(fork),
        paint: materials.add(fur_or_feathers(&mut images)),
    });
}

/// A nest in a tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub nest: Nest,
    /// The middle of its rim (region-local, m).
    pub at: DVec3,
    /// It fades out just before this distance (m).
    until_m: f32,
    /// How it is turned, and its tree's seed and sway (m) for the wind.
    yaw: f32,
    seed: u32,
    sway: f32,
    /// How far (m) under its rim the tree's wood ends, if a fork of it holds the nest.
    wood_m: Option<f32>,
    /// The crow that is at home.
    crow: Option<WireBird>,
}

impl Site {
    fn in_use(&self) -> bool {
        self.nest != Nest::Crow || self.crow.is_some()
    }

    /// The crow on the rim of the nest, when the wind has moved that to `at`.
    fn perched(&self, at: DVec3) -> Option<Perched> {
        let out = Quat::from_rotation_y(self.yaw) * Vec3::X * (0.40 * self.nest.across_m());
        Some(Perched {
            bird: self.crow?,
            at: at.as_vec3() + out,
            // In over the eggs.
            yaw: self.yaw + std::f32::consts::PI * 0.8,
            own: dice(self.seed, 3),
            leads: true,
        })
    }
}

/// A number (0 to 1) of a tree's own.
fn dice(seed: u32, salt: u32) -> f32 {
    pcg(seed ^ salt.wrapping_mul(0x9e37_79b9)) as f32 / u32::MAX as f32
}

/// Whether there is water within [`NEAR_WATER_M`] of `p`.
fn near_water(grid: &RegionGrid, p: DVec2) -> bool {
    const WAYS: u32 = 16;
    let waters = Waters::new(grid, None, p);
    [0.05, 0.15, 0.3, 0.5, 0.75, 1.0].into_iter().any(|far| {
        (0..WAYS).any(|k| {
            let round = std::f64::consts::TAU * (f64::from(k) + far) / f64::from(WAYS);
            waters.is_open(p + DVec2::from_angle(round) * far * NEAR_WATER_M)
        })
    })
}

/// Whether `p` is one of the trees that an eagle or a hawk nests in, if it perches there.
fn holds_a_raptors(p: &Plant) -> bool {
    p.height_m >= RAPTOR_TREE_M
        && raptor::eligible(p)
        && (p.seed / raptor::ONE_IN).is_multiple_of(ONE_PERCH_IN)
}

/// The nest of the raptor that perches on `perch`, on the top of `p`.
pub(crate) fn raptors_nest(p: &Plant, perch: &Perch, grid: &RegionGrid) -> Option<Site> {
    let (bird, feet, sway) = perch.raptor()?;
    let nest = match bird {
        PerchedAnimal::BaldEagle => Nest::Eagle,
        _ => Nest::Hawk,
    };
    if nest == Nest::Eagle && !near_water(grid, p.local_m.xz()) {
        return None;
    }
    // Beside what stands up through the leaves there: the wood that the bird's feet are on.
    let yaw = std::f32::consts::TAU * dice(p.seed, 1);
    let beside = Quat::from_rotation_y(yaw) * Vec3::X * (0.28 * nest.across_m());
    let at = feet.with_y(p.local_m.y + f64::from(rim_m(nest, p.height_m))) + beside.as_dvec3();
    Some(Site {
        nest,
        at,
        until_m: RAPTORS_M,
        yaw,
        seed: p.seed,
        sway: sway * LEAVES_END.powi(2),
        wood_m: None,
        crow: None,
    })
}

/// How high (m) the rim of `nest` is over the foot of a tree `height_m` tall.
fn rim_m(nest: Nest, height_m: f32) -> f32 {
    LEAVES_END * height_m + OUT_OF_LEAVES * nest.deep_m()
}

/// A tree that a crow may nest in.
#[derive(Clone, Copy, Debug)]
pub struct CityTree {
    pub kind: PlantKind,
    /// Its foot (region-local, m).
    pub foot: DVec3,
    pub height_m: f32,
    pub yaw: f32,
    pub seed: u32,
}

impl From<&Plant> for CityTree {
    fn from(p: &Plant) -> Self {
        Self {
            kind: p.kind,
            foot: p.local_m,
            height_m: p.height_m,
            yaw: p.yaw,
            seed: p.seed,
        }
    }
}

impl CityTree {
    fn of_park(park: &ParkTrees) -> impl Iterator<Item = Self> {
        park.instances.iter().map(|t| Self {
            kind: PlantKind::BroadleafTree,
            foot: park.anchor + t.offset_m.as_dvec3(),
            height_m: t.height_m,
            yaw: t.yaw(),
            seed: t.seed,
        })
    }

    /// The nest in it, of a `crow` if one is at home.
    fn nest(&self, crow: WireBird) -> Option<Site> {
        let wood = climb(self.kind, plant_variant(self.seed))?;
        let tips = wood.limbs.iter().map(|limb| limb.wood[2]);
        let tip = tips.max_by(|a, b| a.y.total_cmp(&b.y))?;
        let over = Quat::from_rotation_y(self.yaw) * tip.with_y(0.0) * self.height_m;
        let up = rim_m(Nest::Crow, self.height_m);
        Some(Site {
            nest: Nest::Crow,
            at: self.foot + over.as_dvec3() + DVec3::Y * f64::from(up),
            wood_m: Some(up - tip.y * self.height_m),
            until_m: CROWS_M,
            yaw: std::f32::consts::TAU * dice(self.seed, 1),
            seed: self.seed,
            sway: Climb::sway(tip) * self.height_m,
            crow: (dice(self.seed, 2) < CROWS_AT_HOME).then_some(crow),
        })
    }
}

/// The nests of the `crow`s in the tallest of `trees` that are far enough apart; `share` (0 to 1)
/// of what there is room for.
pub fn crows_nests(trees: impl Iterator<Item = CityTree>, crow: WireBird, share: f32) -> Vec<Site> {
    let mut trees: Vec<CityTree> = trees.filter(|t| t.height_m >= CROW_TREE_M).collect();
    trees.sort_by(|a, b| {
        let taller = b.height_m.total_cmp(&a.height_m);
        taller.then(a.seed.cmp(&b.seed))
    });
    let mut taken: Vec<DVec3> = Vec::new();
    let mut out = Vec::new();
    for tree in trees {
        if taken.iter().any(|t| t.distance(tree.foot) < CROWS_APART_M) {
            continue;
        }
        let Some(nest) = tree.nest(crow) else {
            continue;
        };
        taken.push(tree.foot);
        if dice(tree.seed, 4) < share {
            out.push(nest);
        }
    }
    out
}

/// The raptors' nests in a tile of trees.
#[derive(Component)]
struct Raptors(Vec<Site>);

/// The crows' nests in one.
#[derive(Component)]
struct Crows(Vec<Site>);

/// Finds the raptors' nests in the tiles of trees that came near.
fn find_raptors(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    settings: Option<Res<crate::plants::tiles::PlantSettings>>,
    assets: Option<Res<PlantAssets>>,
    meshes: Res<Assets<Mesh>>,
    known: Query<(), With<Raptors>>,
) {
    let (Some(view), Some(tiles), Some(settings), Some(assets)) = (view, tiles, settings, assets)
    else {
        return;
    };
    let tier = settings.tier;
    let thins_m = thin_start_m(tier, SizeClass::Tree);
    for tile in tiles.placed() {
        if !tile.nearby_tree(&view, f64::from(RAPTORS_M)) || known.contains(tile.entity) {
            continue;
        }
        let trees = tile.plants.iter().filter(|p| holds_a_raptors(p));
        let nests = trees.filter_map(|p| {
            let perch = Perch::new(p, &view.grid, &assets, &meshes)?;
            let nest = raptors_nest(p, &perch, &view.grid)?;
            let until_m = nest
                .until_m
                .min(BEFORE_TREE * drawn_reach_m(p.seed, thins_m));
            Some(Site { until_m, ..nest })
        });
        let nests = Raptors(nests.collect());
        commands.entity(tile.entity).insert(nests);
    }
}

/// The nests of the crows that live about `at` in `trees`.
fn crows_about(grid: &RegionGrid, at: DVec2, trees: impl Iterator<Item = CityTree>) -> Crows {
    let geo = render_to_geo(grid.spec.frame().local_to_dir(at.x, at.y));
    let birds = wire_birds(geo, grid.spec.snapshot.date());
    let share = (birds.crow_share / MANY_CROWS) as f32;
    let nests = birds.crow.map(|crow| crows_nests(trees, crow, share));
    Crows(nests.unwrap_or_default())
}

/// Finds the crows' nests in the tiles of trees that came near, once streets are laid in detail
/// there, and in the landmark parks.
fn find_crows(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    settlements: Option<Res<SettlementTiles>>,
    parks: Query<(Entity, &ParkTrees), Without<Crows>>,
    known: Query<(), With<Crows>>,
) {
    let (Some(view), Some(tiles), Some(settlements)) = (view, tiles, settlements) else {
        return;
    };
    for (park, trees) in &parks {
        let nests = crows_about(&view.grid, trees.anchor.xz(), CityTree::of_park(trees));
        commands.entity(park).insert(nests);
    }
    for tile in tiles.placed() {
        if !tile.nearby_tree(&view, f64::from(CROWS_M)) || known.contains(tile.entity) {
            continue;
        }
        let rect = tile.key.rect();
        if settlements.streets_over(&rect).next().is_none() {
            continue;
        }
        let trees = tile.plants.iter().map(CityTree::from);
        let nests = crows_about(&view.grid, tile.key.centre(), trees);
        commands.entity(tile.entity).insert(nests);
    }
}

/// A nest that is drawn.
#[derive(Component, Clone, Copy)]
struct NestPart;

/// A nest by its tile, its bird and its place among that bird's in the tile.
type NestId = (Entity, bool, usize);

/// A nest's entity, and its crow's.
struct Built {
    nest: Entity,
    crow: Option<Drawn>,
}

fn build(
    commands: &mut Commands,
    looks: &Looks,
    crows: Option<&crows::Looks>,
    site: &Site,
) -> Built {
    let mesh = looks.of[&(site.nest, site.in_use())].clone();
    let fade = 0.85 * site.until_m..site.until_m;
    // For region_tour's `--beside`.
    let old = if site.in_use() { "" } else { "Old " };
    let name = Name::new(format!("{old}{:?} nest", site.nest));
    let nest = (NestPart, name, drawn_part(mesh, &looks.paint, fade.clone()));
    let nest = commands.spawn(nest).id();
    if let Some(wood_m) = site.wood_m {
        let held_m = HELD * site.nest.deep_m();
        let stretched =
            Transform::from_xyz(0.0, -held_m, 0.0).with_scale(Vec3::new(1.0, wood_m - held_m, 1.0));
        let fork = drawn_part(looks.fork.clone(), &looks.paint, fade);
        let fork = commands.spawn(fork).insert(stretched).id();
        commands.entity(nest).add_child(fork);
    }
    let crow = site.perched(site.at).zip(crows);
    Built {
        nest,
        crow: crow.map(|(bird, looks)| crows::spawn(commands, looks, &bird)),
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    looks: Option<Res<Looks>>,
    crow_looks: Option<Res<crows::Looks>>,
    raptors: Query<(Entity, &Raptors)>,
    crows_in: Query<(Entity, &Crows)>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    mut built: Local<HashMap<NestId, Built>>,
    mut calls: MessageWriter<SoundAt>,
    mut nests: Query<&mut Transform, (With<NestPart>, Without<crows::WireBirdPart>)>,
    mut birds: Query<&mut Transform, With<crows::WireBirdPart>>,
) {
    let eye = view.as_deref().map(|view| view.camera_local_m);
    let site_of = |&(tile, of_crows, i): &NestId| -> Option<Site> {
        let sites = if of_crows {
            &crows_in.get(tile).ok()?.1.0
        } else {
            &raptors.get(tile).ok()?.1.0
        };
        sites.get(i).copied()
    };
    let near = |site: &Site, slack: f64| {
        let off = |eye: DVec3| site.at.distance(eye) < f64::from(site.until_m) + slack;
        eye.is_some_and(off)
    };
    built.retain(|id, built| {
        let keep = site_of(id).is_some_and(|site| near(&site, 10.0));
        if !keep {
            commands.entity(built.nest).try_despawn();
            if let Some(crow) = &built.crow {
                crow.despawn(&mut commands);
            }
        }
        keep
    });
    let (Some(eye), Some(looks)) = (eye, looks) else {
        return;
    };
    let of_raptors = raptors.iter().map(|(tile, sites)| (tile, false, &sites.0));
    let of_crows = crows_in.iter().map(|(tile, sites)| (tile, true, &sites.0));
    for (tile, of_crow, sites) in of_raptors.chain(of_crows) {
        for (i, site) in sites.iter().enumerate().filter(|(_, site)| near(site, 0.0)) {
            built
                .entry((tile, of_crow, i))
                .or_insert_with(|| build(&mut commands, &looks, crow_looks.as_deref(), site));
        }
    }
    let fly = origin.to_render(eye);
    let now = (time.elapsed_secs_wrapped(), time.delta_secs());
    for (id, built) in built.iter_mut() {
        let Some(site) = site_of(id) else {
            continue;
        };
        let bend = sway_offset(
            now.0,
            site.seed & 0xff_ffff,
            1.0,
            SWAY_AMPLITUDE * site.sway,
        );
        let bend = Quat::from_rotation_y(site.yaw) * Vec3::new(bend.x, 0.0, bend.y);
        let at = site.at + bend.as_dvec3();
        let to = Transform::from_translation(origin.to_render(at))
            .with_rotation(Quat::from_rotation_y(site.yaw));
        put(&mut commands, &mut nests, built.nest, to);
        let (Some(crow), Some(looks)) = (&mut built.crow, &crow_looks) else {
            continue;
        };
        let Some(perched) = site.perched(at) else {
            continue;
        };
        let root = origin.to_render(perched.at.as_dvec3());
        let neck = looks.neck(&perched);
        let response: &mut Response = &mut crow.response;
        let (poses, noticed) = crows::pose(&perched, neck, (root, fly), now, response);
        for (part, to) in crow.parts.into_iter().zip(poses) {
            put(&mut commands, &mut birds, part, to);
        }
        if noticed {
            calls.write(SoundAt {
                voice: voices::of_wire_bird(perched.bird),
                at_m: perched.at.as_dvec3(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::region::biome::{BiomeClass, VegetationEra};

    fn tree(kind: PlantKind, x: f64, z: f64, height_m: f32, i: u32) -> Plant {
        Plant {
            kind,
            local_m: DVec3::new(x, 40.0, z),
            height_m,
            yaw: i as f32,
            seed: i.wrapping_mul(2_654_435_761),
            biome: BiomeClass::TemperateBroadleaf,
            era: VegetationEra::Modern,
        }
    }

    /// A square kilometre of trees every 12 m or so.
    fn wood(kind: PlantKind) -> Vec<Plant> {
        let at = |i: u32| {
            let away = |k: u32, salt| f64::from(k) * 12.0 + f64::from(dice(i, salt)) * 4.0;
            let height_m = 6.0 + 9.0 * dice(i, 7);
            tree(kind, away(i % 83, 5), away(i / 83, 6), height_m, i)
        };
        (0..83 * 83).map(at).collect()
    }

    fn nests_in(plants: &[Plant], share: f32) -> Vec<Site> {
        crows_nests(plants.iter().map(CityTree::from), WireBird::Crow, share)
    }

    #[test]
    fn crows_nest_apart_in_the_tallest_trees() {
        let wood = wood(PlantKind::BroadleafTree);
        let nests = nests_in(&wood, 1.0);
        // Vienna had 59 to a square kilometre.
        assert!((40..=75).contains(&nests.len()), "{}", nests.len());
        for (i, a) in nests.iter().enumerate() {
            for b in &nests[..i] {
                // A nest is over a bough, a few metres from the middle of its tree at most.
                assert!(a.at.xz().distance(b.at.xz()) > CROWS_APART_M - 5.0);
            }
            let up = (a.at.y - 40.0) as f32;
            assert!((CROW_TREE_M * 0.9..14.2).contains(&up), "{up}");
            assert!(a.wood_m.unwrap() > HELD * Nest::Crow.deep_m() + 0.2);
        }
        let high = nests.iter().filter(|n| n.at.y > 40.0 + 12.0);
        assert!(high.count() * 2 > nests.len());
        let home = nests.iter().filter(|n| n.in_use()).count() as f32 / nests.len() as f32;
        assert!((0.2..0.65).contains(&home), "{home}");
        assert_eq!(nests, nests_in(&wood, 1.0));
        let few = nests_in(&wood, 0.4);
        assert!(few.len() < nests.len() * 2 / 3 && few.iter().all(|n| nests.contains(n)));
    }

    #[test]
    fn no_crow_nests_in_low_trees_or_conifers() {
        let mut low = wood(PlantKind::BroadleafTree);
        low.iter_mut()
            .for_each(|p| p.height_m = p.height_m.min(CROW_TREE_M - 0.1));
        assert!(nests_in(&low, 1.0).is_empty());
        assert!(nests_in(&wood(PlantKind::ConiferTree), 1.0).is_empty());
    }

    #[test]
    fn a_crow_stands_on_the_rim_and_looks_in() {
        let nests = nests_in(&wood(PlantKind::BroadleafTree), 1.0);
        for site in nests {
            let Some(crow) = site.perched(site.at) else {
                assert!(site.crow.is_none());
                continue;
            };
            let off = crow.at - site.at.as_vec3();
            assert!(off.y.abs() < 0.01 && (off.length() - 0.184).abs() < 0.01);
            // The models face along +X.
            let looks = Quat::from_rotation_y(crow.yaw) * Vec3::X;
            assert!(looks.dot(off) < 0.0);
        }
    }

    #[test]
    fn few_of_the_raptors_trees_hold_a_nest() {
        let plants: Vec<Plant> = (0..200_000)
            .map(|i| tree(PlantKind::ConiferTree, 0.0, 0.0, 20.0, i))
            .collect();
        let count = |is: fn(&Plant) -> bool| plants.iter().filter(|p| is(p)).count();
        let [perches, nests] = [count(raptor::eligible), count(holds_a_raptors)];
        assert!(nests > 0);
        assert!((3..=12).contains(&(perches / nests)), "{perches} {nests}");
    }
}
