//! The squirrels in the cities' trees ([`timefly_core::settlement::city::squirrels`] says which,
//! and since when). Where two broad trees stand near enough by a city's streets, one or two run
//! round through both and leap from the one to the other ([`timefly_wildlife::squirrels::route`]).
//! The pairs are found once for each tile of trees and kept on its entity, so they go with it.
use super::attention::{Response, Style};
use super::street_animals::{drawn_part, fur_or_feathers, point_at_swatches, put};
use super::*;
use crate::audio::SoundAt;
use crate::plants::material::{SWAY_AMPLITUDE, sway_offset};
use crate::plants::meshes::{Climb, Limb, climb};
use crate::settlement::SettlementTiles;
use std::collections::HashMap;
use timefly_core::cell_map::CellMap;
use timefly_core::geo::render_to_geo;
use timefly_core::settlement::city::squirrels::{Squirrel, squirrels};
use timefly_core::vegetation::kinds::plant_variant;
use timefly_core::vegetation::place::Plant;
use timefly_wildlife::squirrels::route::{CHASE_S, Gait, Knot, LEAP_M, Pose, RISE_M, Route};
use timefly_wildlife::squirrels::{Coat, model};

/// Squirrels are drawn within this distance (m) of the camera, and dropped past [`KEEP_M`].
const SPAWN_M: f64 = 80.0;
const KEEP_M: f64 = 90.0;
/// They fade out over this distance (m).
const FADE_M: std::ops::Range<f32> = 62.0..78.0;

/// The least height (m) of a tree with squirrels.
const TREE_M: f32 = 5.0;
/// How far apart (m) at most two trees are looked at for a leap, and how far apart two rounds are
/// at least: about as many squirrels as Central Park has (2,373 in 2018, seven to a hectare).
const PAIR_M: f64 = 15.0;
const APART_M: f64 = 32.0;
/// How high (m) up the trunk a squirrel rests.
const REST_M: f32 = 1.9;
/// How far into the leaves at a limb's end the last twig reaches, of their radius, and how far the
/// leaves themselves do.
const TWIG: f32 = 0.85;
const LEAVES: f32 = 1.3;
/// The least open air (m) between two trees' leaves for a leap to be seen in.
const OPEN_M: f32 = 0.6;
/// Of ten rounds, how many are a chase of two.
const CHASES: f32 = 0.3;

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

/// One coat's meshes.
struct Look {
    bodies: [Handle<Mesh>; 2],
    head: Handle<Mesh>,
    tails: [Handle<Mesh>; 2],
    necks: [Vec3; 2],
    rumps: [Vec3; 2],
    length_m: f32,
}

#[derive(Resource)]
struct Looks {
    of: HashMap<Coat, Look>,
    paint: Handle<StandardMaterial>,
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut add = |mut mesh: Mesh| {
        point_at_swatches(&mut mesh);
        meshes.add(mesh)
    };
    let of = Coat::all().map(|coat| {
        let squirrel = model(coat);
        let look = Look {
            bodies: squirrel.bodies.map(&mut add),
            head: add(squirrel.head),
            tails: squirrel.tails.map(&mut add),
            necks: squirrel.necks,
            rumps: squirrel.rumps,
            length_m: squirrel.length_m,
        };
        (coat, look)
    });
    let of = of.collect();
    commands.insert_resource(Looks {
        of,
        paint: materials.add(fur_or_feathers(&mut images)),
    });
}

/// Holds every squirrel this long (s) past the middle of its leap, for a picture.
#[derive(Resource, Clone, Copy, Debug)]
pub struct HoldSquirrels(pub f32);

/// Two trees that squirrels run round.
#[derive(Clone, Debug)]
pub struct Round {
    /// The first tree's foot (region-local, m): the routes are about it.
    pub foot: DVec3,
    /// One squirrel's way, or two's.
    pub routes: Vec<Route>,
    pub kind: Squirrel,
    /// Each tree's turn and seed, for the wind.
    trees: [(f32, u32); 2],
    coats: Vec<Coat>,
    /// A number (0 to 1) of its own.
    own: f32,
}

impl Round {
    /// The middle of the first leap (region-local, m), and the way it goes: where a picture is
    /// taken.
    pub fn leap(&self) -> (DVec3, Vec3) {
        let pose = self.routes[0].pose(self.routes[0].leap_s());
        (self.foot + pose.at.as_dvec3(), pose.ahead)
    }

    /// Its clock when the region's is at `clock` (s).
    fn clock(&self, clock: f32, held: Option<&HoldSquirrels>) -> f32 {
        match held {
            Some(HoldSquirrels(past)) => self.routes[0].leap_s() + past,
            None => clock + self.own * 60.0,
        }
    }

    /// The wind's push on squirrel `i` in `pose`.
    fn sway(&self, pose: &Pose, clock: f32) -> Vec3 {
        let of = |((yaw, seed), sway): ((f32, u32), f32)| {
            let to = sway_offset(clock, seed & 0xff_ffff, 1.0, sway);
            Quat::from_rotation_y(yaw) * Vec3::new(to.x, 0.0, to.y)
        };
        self.trees.into_iter().zip(pose.sway).map(of).sum()
    }
}

/// A tree's wood as it stands, about `foot`.
struct Tree<'a> {
    plant: &'a Plant,
    foot: Vec3,
    wood: &'a Climb,
}

impl<'a> Tree<'a> {
    fn new(plant: &'a Plant, about: DVec3, woods: &'a HashMap<usize, Climb>) -> Option<Self> {
        Some(Self {
            plant,
            foot: (plant.local_m - about).as_vec3(),
            wood: woods.get(&plant_variant(plant.seed))?,
        })
    }

    fn at(&self, p: Vec3) -> Vec3 {
        let turned = Quat::from_rotation_y(self.plant.yaw) * p;
        self.foot + turned * self.plant.height_m
    }

    /// Whether its leaves are round `p`.
    fn shades(&self, p: Vec3) -> bool {
        let round = |l: &Limb| {
            let reach = LEAVES * l.leaves * self.plant.height_m + 0.3;
            self.at(l.wood[2]).distance_squared(p) < reach * reach
        };
        self.wood.limbs.iter().any(round)
    }

    /// The end of the outermost twig of `limb` toward `to`.
    fn twig(&self, limb: &Limb, to: Vec3) -> Vec3 {
        let heart = self.at(limb.wood[2]);
        let toward = (to - heart).with_y(0.0).normalize_or_zero();
        heart + toward * limb.leaves * TWIG * self.plant.height_m
    }

    /// The way from [`REST_M`] up the trunk and along `limb` to `twig`.
    fn knots(&self, limb: &Limb, twig: Vec3) -> Vec<Knot> {
        let high = self.plant.height_m;
        let knot = |p: Vec3, radius: f32, trunk: bool| Knot {
            at: self.at(p),
            radius: radius * high,
            sway: Climb::sway(p).powi(2) * SWAY_AMPLITUDE * high,
            trunk,
        };
        let fork = limb.wood[0];
        let low = (REST_M / high).min(fork.y * 0.5);
        let mut knots = Vec::new();
        let mut trunk_r = 0.0;
        for pair in self.wood.trunk.windows(2) {
            let ([a, b], [ra, rb]) = ([pair[0].0, pair[1].0], [pair[0].1, pair[1].1]);
            let on = |y: f32| {
                let t = (y - a.y) / (b.y - a.y);
                knot(a.lerp(b, t), ra + (rb - ra) * t, true)
            };
            if (a.y..b.y).contains(&low) {
                knots.push(on(low));
            }
            if b.y > low + 0.03 && b.y < fork.y - 0.03 {
                knots.push(on(b.y));
            }
            trunk_r = rb;
        }
        let [r0, r1] = limb.radius;
        knots.push(knot(fork, trunk_r, true));
        knots.push(knot(limb.wood[1], f32::midpoint(r0, r1), false));
        knots.push(knot(limb.wood[2], r1, false));
        let heart = *knots.last().expect("just pushed");
        knots.push(Knot {
            at: twig,
            radius: 0.01,
            ..heart
        });
        knots
    }
}

/// The two trees' twigs that are nearest to each other, if a squirrel leaps between them: the gap
/// and each tree's way to its twig.
fn leap_between(a: &Tree, b: &Tree) -> Option<(f32, [Vec<Knot>; 2])> {
    let mut best: Option<(f32, [(&Limb, Vec3); 2])> = None;
    for la in &a.wood.limbs {
        for lb in &b.wood.limbs {
            let from = a.twig(la, b.at(lb.wood[2]));
            let to = b.twig(lb, a.at(la.wood[2]));
            // Crowns that meet leave nothing to leap over.
            let hearts = (b.at(lb.wood[2]) - a.at(la.wood[2])).with_y(0.0).length();
            let leaves = |t: &Tree, l: &Limb| LEAVES * l.leaves * t.plant.height_m;
            let open = hearts - leaves(a, la) - leaves(b, lb);
            let gap = (to - from).length();
            let fits = open >= OPEN_M && gap <= LEAP_M && (to.y - from.y).abs() <= RISE_M;
            // A limb that a squirrel runs along, not the crown's top.
            let level = |t: &Tree, l: &Limb| {
                let run = t.at(l.wood[2]) - t.at(l.wood[0]);
                run.y < 2.2 * run.with_y(0.0).length()
            };
            if fits && level(a, la) && level(b, lb) && best.is_none_or(|(g, _)| gap < g) {
                best = Some((gap, [(la, from), (lb, to)]));
            }
        }
    }
    let (gap, [(la, from), (lb, to)]) = best?;
    Some((gap, [a.knots(la, from), b.knots(lb, to)]))
}

fn cell(p: DVec3, side_m: f64) -> (i32, i32) {
    let c = (p.xz() / side_m).floor();
    (c.x as i32, c.y as i32)
}

fn round_cell((x, z): (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    (x - 1..=x + 1).flat_map(move |x| (z - 1..=z + 1).map(move |z| (x, z)))
}

/// A number (0 to 1) of a tree's own.
fn dice(seed: u32, salt: u32) -> f32 {
    crate::plants::material::pcg(seed ^ salt) as f32 / u32::MAX as f32
}

/// The rounds among `plants`, for squirrels of `kind` of which `black` (0 to 1) are black: at
/// least [`APART_M`] apart, the same each time.
pub fn rounds(plants: &[Plant], kind: Squirrel, black: f64) -> Vec<Round> {
    let mut woods: HashMap<usize, Climb> = HashMap::new();
    let mut near: CellMap<(i32, i32), Vec<&Plant>> = CellMap::default();
    let mut trees = Vec::new();
    for plant in plants.iter().filter(|p| p.height_m >= TREE_M) {
        let variant = plant_variant(plant.seed);
        let Some(wood) = climb(plant.kind, variant) else {
            continue;
        };
        woods.entry(variant).or_insert(wood);
        near.entry(cell(plant.local_m, PAIR_M))
            .or_default()
            .push(plant);
        trees.push(plant);
    }
    trees.sort_by_key(|p| crate::plants::material::pcg(p.seed));
    let mut taken: CellMap<(i32, i32), Vec<DVec3>> = CellMap::default();
    let mut out = Vec::new();
    for plant in trees {
        let foot = plant.local_m;
        let mut others = round_cell(cell(foot, APART_M)).filter_map(|c| taken.get(&c));
        if others.any(|o| o.iter().any(|p| p.distance(foot) < APART_M)) {
            continue;
        }
        let Some(a) = Tree::new(plant, foot, &woods) else {
            continue;
        };
        let beside = round_cell(cell(foot, PAIR_M))
            .filter_map(|c| near.get(&c))
            .flatten()
            .filter(|p| (3.0..PAIR_M).contains(&p.local_m.distance(foot)));
        let beside: Vec<Tree> = beside
            .filter_map(|other| Tree::new(other, foot, &woods))
            .collect();
        let leaps = beside.iter().filter_map(|b| {
            let leap = leap_between(&a, b)?;
            // Not through a third tree.
            let [from, to] = leap.1.each_ref().map(|way| way.last().map(|k| k.at));
            let middle = (from? + to?) * 0.5;
            let clear = !beside.iter().any(|tree| tree.shades(middle));
            clear.then_some((leap, b.plant))
        });
        let widest = leaps.max_by(|((a, _), _), ((b, _), _)| a.total_cmp(b));
        let Some(((_, ways), other)) = widest else {
            continue;
        };
        let count = 1 + usize::from(dice(plant.seed, 1) < CHASES);
        let ways = ways.each_ref().map(Vec::as_slice);
        let routes: Vec<Route> = (0..count).filter_map(|i| Route::new(ways, i > 0)).collect();
        if routes.is_empty() {
            continue;
        }
        let coat = |i: u32| match f64::from(dice(plant.seed, 2 + i)) < black {
            true => Coat::Black,
            false => Coat::Usual(kind),
        };
        taken.entry(cell(foot, APART_M)).or_default().push(foot);
        out.push(Round {
            foot,
            kind,
            trees: [plant, other].map(|p| (p.yaw, p.seed)),
            coats: (0..routes.len() as u32).map(coat).collect(),
            routes,
            own: dice(plant.seed, 9),
        });
    }
    out
}

/// The rounds of a tile of trees.
#[derive(Component)]
pub struct Rounds(pub Vec<Round>);

/// Finds the rounds of the tiles of trees that came near, once streets are laid in detail there.
fn find(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    plants: Option<Res<PlantTiles>>,
    settlements: Option<Res<SettlementTiles>>,
    known: Query<(), With<Rounds>>,
) {
    let (Some(view), Some(plants), Some(settlements)) = (view, plants, settlements) else {
        return;
    };
    for tile in plants.placed() {
        if !tile.nearby_tree(&view, KEEP_M) || known.contains(tile.entity) {
            continue;
        }
        let rect = tile.key.rect();
        if settlements.streets_over(&rect).next().is_none() {
            continue;
        }
        let spec = &view.grid.spec;
        let middle = tile.key.centre();
        let geo = render_to_geo(spec.frame().local_to_dir(middle.x, middle.y));
        let found = squirrels(geo, spec.snapshot.date())
            .map(|s| rounds(&tile.plants, s.kind, s.black_share))
            .unwrap_or_default();
        commands.entity(tile.entity).insert(Rounds(found));
    }
}

/// A squirrel's body, head or tail.
#[derive(Component, Clone, Copy)]
struct SquirrelPart;

/// The squirrel `i` of a round of a tile's.
type SquirrelId = (Entity, usize, usize);

/// A squirrel that is drawn.
struct Drawn {
    /// Its body, its head and its tail.
    parts: [Entity; 3],
    response: Response,
    /// Whether it is drawn stretched out.
    stretched: bool,
}

/// How a squirrel's three parts stand, whether it is stretched out, and whether it has just
/// noticed the fly.
struct Stood {
    parts: [Transform; 3],
    stretched: bool,
    noticed: bool,
}

/// Poses a squirrel whose feet are at `root` (render space).
fn stand(
    pose: &Pose,
    look: &Look,
    (root, fly): (Vec3, Vec3),
    (clock, dt): (f32, f32),
    response: &mut Response,
) -> Stood {
    let wave = |rate: f32| (clock * rate).sin();
    let (stretched, hop, nod, tail) = match pose.gait {
        Gait::Rest => {
            // A few quick flicks of the tail, and a pause.
            let flicks = wave(1.1).max(0.0).powi(2) * wave(21.0);
            (false, 0.0, 0.0, Quat::from_rotation_z(0.28 * flicks))
        }
        Gait::Run(bound) => {
            let up = (std::f32::consts::PI * bound).sin();
            let nod = 0.16 * (std::f32::consts::TAU * bound).cos();
            let stretched = (0.2..0.7).contains(&bound);
            (
                stretched,
                0.035 * up,
                nod,
                Quat::from_rotation_z(0.3 * up - 0.05),
            )
        }
        // Its tail trails, and comes up as it lands.
        Gait::Leap(share) => {
            let lift = 0.25 - 0.5 * (share - 0.75).max(0.0);
            (true, 0.0, 0.0, Quat::from_rotation_z(-lift))
        }
    };
    let turned = pose.rotation() * Quat::from_rotation_z(nod);
    let body = Transform::from_translation(root + pose.up * hop).with_rotation(turned);
    let k = usize::from(stretched);
    let to_fly = turned.inverse() * (fly - body.translation) - look.necks[k];
    let noticed = response.step(Style::Squirrel, to_fly, dt);
    // Only one that sits looks round.
    let still = f32::from(u8::from(pose.gait == Gait::Rest));
    let idle = Quat::from_rotation_y(0.6 * wave(2.3).powi(3) * still);
    let looks = response.turn(Style::Squirrel) * idle.slerp(Quat::IDENTITY, response.weight);
    let looks = Quat::from_rotation_z(-nod) * Quat::IDENTITY.slerp(looks, still);
    let on = |joint: Vec3, turn: Quat| {
        let mut part = body;
        part.translation += turned * joint;
        part.rotation *= turn;
        part
    };
    Stood {
        parts: [body, on(look.necks[k], looks), on(look.rumps[k], tail)],
        stretched,
        noticed,
    }
}

fn spawn(commands: &mut Commands, looks: &Looks, round: &Round, i: usize) -> Drawn {
    let look = &looks.of[&round.coats[i]];
    let parts = [&look.bodies[0], &look.head, &look.tails[0]].map(|mesh| {
        let drawn = drawn_part(mesh.clone(), &looks.paint, FADE_M);
        commands.spawn((SquirrelPart, drawn)).id()
    });
    let sight = Spottable::new(Find::squirrel(round.kind), look.length_m);
    commands.entity(parts[0]).insert(sight);
    Drawn {
        parts,
        response: Response::default(),
        stretched: false,
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    looks: Option<Res<Looks>>,
    tiles: Query<(Entity, &Rounds)>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    held: Option<Res<HoldSquirrels>>,
    mut drawn: Local<HashMap<SquirrelId, Drawn>>,
    mut calls: MessageWriter<SoundAt>,
    mut parts: Query<&mut Transform, With<SquirrelPart>>,
) {
    let eye = view.as_deref().map(|view| view.camera_local_m);
    let round_of = |(tile, k, _): &SquirrelId| tiles.get(*tile).ok()?.1.0.get(*k);
    drawn.retain(|id, squirrel| {
        let off = |round: &Round| eye.map(|eye| round.foot.distance(eye));
        let keep = round_of(id).and_then(off).is_some_and(|off| off <= KEEP_M);
        if !keep {
            for part in squirrel.parts {
                commands.entity(part).try_despawn();
            }
        }
        keep
    });
    let (Some(eye), Some(looks)) = (eye, looks) else {
        return;
    };
    for (tile, rounds) in &tiles {
        for (k, round) in rounds.0.iter().enumerate() {
            if round.foot.distance(eye) > SPAWN_M {
                continue;
            }
            for i in 0..round.routes.len() {
                let squirrel = drawn.entry((tile, k, i));
                squirrel.or_insert_with(|| spawn(&mut commands, &looks, round, i));
            }
        }
    }
    let fly = origin.to_render(eye);
    let (clock, dt) = (time.elapsed_secs_wrapped(), time.delta_secs());
    for (id, squirrel) in drawn.iter_mut() {
        let Some(round) = round_of(id) else {
            continue;
        };
        let i = id.2;
        let look = &looks.of[&round.coats[i]];
        let own = round.clock(clock, held.as_deref()) - CHASE_S * i as f32;
        let pose = round.routes[i].pose(own);
        let at_m = round.foot + (pose.at + round.sway(&pose, clock)).as_dvec3();
        let at = (origin.to_render(at_m), fly);
        let stood = stand(&pose, look, at, (own, dt), &mut squirrel.response);
        for (part, to) in squirrel.parts.into_iter().zip(stood.parts) {
            put(&mut commands, &mut parts, part, to);
        }
        if stood.stretched != squirrel.stretched {
            squirrel.stretched = stood.stretched;
            let k = usize::from(stood.stretched);
            let [body, _, tail] = squirrel.parts;
            commands.entity(body).insert(Mesh3d(look.bodies[k].clone()));
            commands.entity(tail).insert(Mesh3d(look.tails[k].clone()));
        }
        if stood.noticed && i == 0 {
            let voice = voices::of_squirrel(round.kind);
            calls.write(SoundAt { voice, at_m });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::region::biome::{BiomeClass, VegetationEra};
    use timefly_core::vegetation::kinds::PlantKind;

    fn tree(x: f64, z: f64, height_m: f32, seed: u32) -> Plant {
        Plant {
            kind: PlantKind::BroadleafTree,
            local_m: DVec3::new(x, 40.0, z),
            height_m,
            yaw: seed as f32,
            seed: seed.wrapping_mul(2_654_435_761),
            biome: BiomeClass::TemperateBroadleaf,
            era: VegetationEra::Modern,
        }
    }

    /// A park: trees every 8 m or so.
    fn park() -> Vec<Plant> {
        let at = |i: u32| {
            let jitter = |salt| f64::from(dice(i, salt)) * 3.0;
            let (x, z) = (f64::from(i % 20) * 8.0, f64::from(i / 20) * 8.0);
            tree(x + jitter(5), z + jitter(6), 7.0 + 3.0 * dice(i, 7), i)
        };
        (0..400).map(at).collect()
    }

    #[test]
    fn a_park_has_rounds_well_apart_with_gaps_a_squirrel_leaps() {
        let plants = park();
        let found = rounds(&plants, Squirrel::Grey, 0.5);
        assert!((8..=36).contains(&found.len()), "{}", found.len());
        for (i, round) in found.iter().enumerate() {
            for other in &found[..i] {
                assert!(round.foot.distance(other.foot) >= APART_M);
            }
            let route = &round.routes[0];
            let mut leapt = 0.0_f32;
            let mut last: Option<Pose> = None;
            for k in 0..4000 {
                let pose = route.pose(route.round_s() * k as f32 / 4000.0);
                assert!(pose.at.y > 0.5, "over the ground");
                if let (Gait::Leap(_), Some(last)) = (pose.gait, last) {
                    leapt += pose.at.distance(last.at) * 0.5;
                }
                last = Some(pose);
            }
            assert!((0.5..LEAP_M * 1.5).contains(&leapt), "leaps {leapt} m");
        }
        assert!(found.iter().any(|r| r.routes.len() == 2));
        let coats = found.iter().flat_map(|r| &r.coats);
        assert!(coats.clone().any(|c| *c == Coat::Black));
        assert!(coats.into_iter().any(|c| *c == Coat::Usual(Squirrel::Grey)));
        let again = rounds(&plants, Squirrel::Grey, 0.5);
        assert!(again.iter().zip(&found).all(|(a, b)| a.foot == b.foot));
    }

    #[test]
    fn trees_too_far_apart_too_small_or_without_limbs_have_none() {
        let count = |plants: &[Plant]| rounds(plants, Squirrel::Red, 0.0).len();
        assert_eq!(count(&[tree(0.0, 0.0, 8.0, 1), tree(14.5, 0.0, 8.0, 2)]), 0);
        assert_eq!(count(&[tree(0.0, 0.0, 4.0, 1), tree(4.0, 0.0, 4.0, 2)]), 0);
        let palms: Vec<Plant> = (park().into_iter())
            .map(|p| Plant {
                kind: PlantKind::Palm,
                ..p
            })
            .collect();
        assert_eq!(count(&palms), 0);
    }

    #[test]
    fn a_leaping_squirrel_is_stretched_out_and_a_resting_one_looks_at_the_fly() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, setup);
        app.update();
        let looks = app.world().resource::<Looks>();
        assert_eq!(looks.of.len(), Squirrel::ALL.len() + 1);
        let look = &looks.of[&Coat::Usual(Squirrel::Grey)];
        let round = rounds(&park(), Squirrel::Grey, 0.0).remove(0);
        let route = &round.routes[0];
        let far = (Vec3::ZERO, Vec3::X * 100.0);
        let leap = route.pose(route.leap_s());
        let stood = stand(&leap, look, far, (0.0, 0.05), &mut Response::default());
        assert!(stood.stretched && !stood.noticed);

        let rest = route.pose(0.1);
        assert_eq!(rest.gait, Gait::Rest);
        let fly = rest.up * 2.0;
        let mut response = Response::default();
        let mut last = None;
        for i in 0..40 {
            let now = (i as f32 * 0.05, 0.05);
            last = Some(stand(&rest, look, (Vec3::ZERO, fly), now, &mut response));
        }
        let last = last.unwrap();
        assert!(!last.stretched);
        let looks = last.parts[1].rotation * Vec3::X;
        assert!(
            looks.dot(rest.up) > 0.5,
            "it looks {looks}, out is {}",
            rest.up
        );
    }

    #[test]
    fn draw_spawns_swaps_stretched_meshes_calls_and_despawns() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let near = rounds(&park(), Squirrel::Grey, 0.0).remove(0);
        let leap_s = near.routes[0].leap_s();
        let rest_at = near.foot + near.routes[0].pose(0.1).at.as_dvec3();
        let mut far = near.clone();
        far.foot = near.foot + DVec3::new(SPAWN_M + 100.0, 0.0, 0.0);

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<RenderOrigin>()
            .add_message::<SoundAt>()
            .add_systems(Startup, setup)
            .add_systems(Update, draw);

        app.world_mut().spawn(Rounds(vec![far, near.clone()]));
        // Missing PlantView -> early return.
        app.update();
        let count_parts = |w: &mut World| {
            w.query_filtered::<Entity, With<SquirrelPart>>()
                .iter(w)
                .count()
        };
        assert_eq!(count_parts(app.world_mut()), 0);

        let near_view = PlantView {
            camera_local_m: rest_at + DVec3::new(0.5, 0.5, 0.5),
            ..super::super::bank(0.0, 0.08, false)
        };
        app.insert_resource(near_view);
        // Mid-leap -> stretched flips true.
        app.insert_resource(HoldSquirrels(leap_s));
        app.update();
        assert!(count_parts(app.world_mut()) > 0);

        // Switch to resting pose and step so stretched flips false and squirrel notices fly.
        app.insert_resource(HoldSquirrels(0.1));
        for _ in 0..40 {
            app.update();
        }
        // Move past KEEP_M -> despawns.
        app.insert_resource(PlantView {
            camera_local_m: near.foot + DVec3::new(10_000.0, 0.0, 0.0),
            ..super::super::bank(0.0, 0.08, false)
        });
        app.update();
        assert_eq!(count_parts(app.world_mut()), 0);
    }
}
