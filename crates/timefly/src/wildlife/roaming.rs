//! The animals on the move: each one that the survey places sets out from there as a [`Party`]
//! ([`timefly_wildlife::roam`]) if its model can walk: a dinosaur alone or as a hunt, a cat, a
//! bear, an ape or another big animal of later times alone, or with those the survey stands it
//! together with ([`gather`]), some of them at a kill, and Iceland's horses and Laramidia's
//! duckbills with their herds, and camels in a caravan ([`march`]); and so do the python and the
//! boa. A spinosaur fishes along its
//! bank. [`advance`] plays the parties near the fly forward, tells the big ones' steps as they fall
//! ([`Footfall`]), and [`super::animate`] draws their
//! animals as they then stand; [`bend`] lays a snake's body along
//! its joints.

use super::*;
use crate::audio::{Footfall, SoundAt, Tread};
use timefly_core::shore_walk::drawn_spot;
use timefly_core::vegetation::place::near_drawn_water;
use timefly_wildlife::limbs;
use timefly_wildlife::roam::{
    self, Beast, DEEPEST_M, Figure, MARCH_M, Party, Range, Soundings, Stage, Start, Stood,
    goes_in_herds, home_m,
};
use timefly_wildlife::snakes;

/// How far off (m) a party goes on moving: a little farther than its animals are drawn.
const NEAR_M: f64 = 300.0;
/// The longest a party goes on for in one frame (s): after a hitch it takes up where it was.
const LONGEST_S: f64 = 0.25;
/// Half the side (m) of the ground one that fishes keeps to.
const BANK_M: f64 = 44.;
/// Water deeper than this (m) splashes underfoot.
pub(super) const SPLASHES_M: f64 = 0.03;
/// Every so many of a snake's joints there is a box to bump into.
const BOX_EVERY: usize = 2;

/// A party of animals in the tile it is a child of.
#[derive(Component)]
pub(crate) struct Roaming {
    party: Party,
    /// How each stands now, and its size and [`Attention`].
    figures: Vec<Figure>,
    beasts: Vec<(f32, Option<Entity>)>,
    /// A snake's joints and how each lies now ([`Party::spine`]).
    joints: Vec<Entity>,
    spine: Vec<(DVec3, Quat)>,
    /// What stays where it is in its tile, to go round: one of its kind that drinks, say.
    fixed: Vec<(DVec2, f64)>,
    /// How many of the tiles with trunks and rocks round it are known: they come in one by one.
    known: usize,
}

impl Roaming {
    pub(super) fn figure(&self, i: usize) -> Option<&Figure> {
        self.figures.get(i)
    }

    /// If it is the herd or the caravan met at `spot`: each animal's model, where it stands and its
    /// heading.
    pub(crate) fn herd_at(&self, spot: DVec2) -> Option<Vec<(usize, DVec3, f32)>> {
        // A caravan's camels stand about their spot, not evenly.
        let near = if self.party.is_caravan() { 8. } else { 1. };
        let here = self.party.range().centre().distance(spot) < near;
        here.then(|| self.herd()).flatten()
    }

    /// If it is a herd or a caravan: each animal's model, where it stands and its heading.
    pub(crate) fn herd(&self) -> Option<Vec<(usize, DVec3, f32)>> {
        (self.party.is_herd() || self.party.is_caravan()).then(|| {
            let beasts = self.party.beasts().into_iter().zip(&self.figures);
            let mark = |(beast, f): (Beast, &Figure)| {
                let ahead = f.turn * Vec3::X;
                (beast.kind, f.at, (-ahead.z).atan2(ahead.x))
            };
            beasts.map(mark).collect()
        })
    }

    /// Each animal's model and where it stands.
    #[cfg(test)]
    pub(crate) fn stand(&self) -> Vec<(usize, DVec3)> {
        let beasts = self.party.beasts().into_iter().zip(&self.figures);
        beasts.map(|(beast, f)| (beast.kind, f.at)).collect()
    }

    /// Has it go round the trunks and rocks as they become known.
    fn look_for_solids(&mut self, tiles: &PlantTiles) {
        let range = self.party.range();
        let (centre, half) = (range.centre(), range.half());
        let known = known(tiles, centre, half);
        if known > self.known {
            let mut solids = crate::plants::solids(tiles, centre, half);
            solids.extend(&self.fixed);
            self.party.range_mut().stand(solids);
            self.known = known;
        }
    }
}

/// How many of the tiles with trunks and rocks within `half` of `centre`, a tile's side at most,
/// are there: looked for in the middle and the corners.
fn known(tiles: &PlantTiles, centre: DVec2, half: f64) -> usize {
    let corners = [(0., 0.), (-1., -1.), (1., -1.), (-1., 1.), (1., 1.)];
    [SizeClass::Tree, SizeClass::Boulder]
        .into_iter()
        .flat_map(|class| corners.map(|(x, z)| (class, centre + DVec2::new(x, z) * half)))
        .filter(|(class, p)| tiles.tile_at(*class, *p).is_some())
        .count()
}

/// The tile a party sets out in.
pub(super) struct Setting<'a, 'w> {
    pub view: &'a PlantView,
    pub tiles: &'a PlantTiles,
    pub models: std::cell::RefCell<(&'a mut Models, &'a mut ModelAssets<'w>)>,
    pub tile: Entity,
    pub centre: DVec2,
    pub half: f64,
    pub plants: &'a [timefly_core::vegetation::place::Plant],
    /// Where a settlement has cleared the ground.
    pub cleared: &'a dyn Fn(f64, f64) -> bool,
}

impl Setting<'_, '_> {
    fn ground(&self, p: DVec2) -> f64 {
        height(self.view, p)
    }

    /// Where a party of this tile may go.
    fn range(&self) -> Range {
        Range::new(
            self.centre,
            self.half,
            crate::plants::solids(self.tiles, self.centre, self.half),
            |p| self.ground(p),
            |p| near_drawn_water(&self.view.grid, p.x, p.y) || (self.cleared)(p.x, p.y),
        )
    }

    /// Where the herd met at `spot` may go: up to `half` a side off, but not into a village.
    fn home(&self, spot: DVec2, half: f64) -> Range {
        Range::new(
            spot,
            half,
            crate::plants::solids(self.tiles, spot, half),
            |p| self.ground(p),
            |p| near_drawn_water(&self.view.grid, p.x, p.y) || (self.cleared)(p.x, p.y),
        )
    }

    /// Where the one that fishes from the bank at `spot` may go, up to `half` a side off, and the
    /// water there.
    fn shore(&self, spot: DVec2, half: f64) -> (Range, Soundings) {
        let at = |p: DVec2| {
            let here = drawn_spot(&self.view.grid, &self.view.settings, p);
            (here.ground_m, here.depth_m())
        };
        let range = Range::along_water(
            spot,
            half,
            crate::plants::solids(self.tiles, spot, half),
            |p| at(p).0,
            |p| at(p).1 > DEEPEST_M || (self.cleared)(p.x, p.y),
        );
        (range, Soundings::new(spot, half, at))
    }

    fn limbs(&self, kind: usize) -> Vec<limbs::Limb> {
        let mut access = self.models.borrow_mut();
        let (models, assets) = &mut *access;
        limbs::limbs(models.ensure(kind, assets).iter().map(|p| p.motion))
    }

    /// The tile as those that set out on `range` find it; `None` where nothing grows.
    fn stage<'s>(
        &'s self,
        range: Range,
        limbs: &'s dyn Fn(usize) -> Vec<limbs::Limb>,
    ) -> Option<Stage<'s>> {
        let first = self.plants.first()?;
        Some(Stage {
            age: self.view.grid.spec.snapshot,
            realm: timefly_wildlife::realm(&land(self.view), first),
            range,
            plants: self.plants,
            limbs,
        })
    }
}

fn height(view: &PlantView, p: DVec2) -> f64 {
    f64::from(drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0))
}

/// What sets out from `start`, if it doesn't stay where it is.
fn party(setting: &Setting, start: Start) -> Option<Party> {
    if let Some(half) = home_m(start.kind) {
        let limbs = setting.limbs(start.kind);
        return Party::herd(setting.home(start.at, half), &limbs, start);
    }
    if start.kind == spinosaur::SPINOSAUR {
        let (range, water) = setting.shore(start.at, BANK_M);
        return Party::wade(range, water, setting.limbs(start.kind), start);
    }
    if snakes::of(start.kind).is_some() {
        return Party::slither(setting.range(), start);
    }
    if setting.limbs(start.kind).is_empty() {
        return None;
    }
    let limbs = |kind| setting.limbs(kind);
    Party::new(setting.stage(setting.range(), &limbs)?, start)
}

/// What the picture tool calls an animal of `kind`.
fn name(kind: usize) -> String {
    match kind {
        herds::LIONESS => "Lioness".to_owned(),
        k if k == desert::BASE => "Dromedary".to_owned(),
        k if desert::is_camel(k) => "Bactrian".to_owned(),
        k if k >= modern::BASE => format!("{:?}", modern::ALL[k - modern::BASE]),
        k if k >= cenozoic::BASE => format!("{:?}", cenozoic::ALL[k - cenozoic::BASE]),
        k => format!("{:?}", Ancient::ALL[k]),
    }
}

/// Sends the animal of `placement` on its way, with those it hunts with and their prey, or with
/// its herd. False for one that stays where it is.
pub(super) fn set_out(
    commands: &mut Commands,
    setting: &Setting,
    placement: &survey::Placement,
    marked: bool,
    stays: bool,
) -> bool {
    let survey::Placement::Whole {
        kind,
        at,
        yaw,
        seed,
        ..
    } = *placement
    else {
        return false;
    };
    // A snake can't be drawn but by its joints, so it always sets out.
    let walks = kind < cenozoic::BASE || kind == horses::HORSE || snakes::of(kind).is_some();
    if stays && !walks {
        return false;
    }
    let start = Start {
        kind: on_foot::up(kind, seed),
        at: at.xz(),
        yaw,
        seed,
        marked,
    };
    let Some(party) = party(setting, start) else {
        return false;
    };
    send(commands, setting, party, Vec::new(), seed);
    true
}

/// How much room (m) one that stays at the water takes up.
const DRINKER_M: f64 = 1.2;

/// Sends the camels of the `placements` on the march as one caravan, out over the dunes round their
/// tile.
pub(super) fn march(
    commands: &mut Commands,
    setting: &Setting,
    placements: &mut Vec<survey::Placement>,
) {
    let mut camels = Vec::new();
    let mut first = None;
    placements.retain(|placement| match *placement {
        survey::Placement::Whole {
            kind,
            at,
            yaw,
            scale,
            seed,
        } if desert::is_camel(kind) => {
            first.get_or_insert(seed);
            camels.push(Stood {
                kind,
                at: at.xz(),
                yaw,
                scale,
            });
            false
        }
        _ => true,
    });
    let Some(seed) = first else {
        return;
    };
    let spot = camels.iter().map(|c| c.at).sum::<DVec2>() / camels.len() as f64;
    let limbs = |kind| setting.limbs(kind);
    let range = setting.home(spot, MARCH_M);
    if let Some(party) = Party::caravan(range, &limbs, &camels, seed) {
        send(commands, setting, party, Vec::new(), seed);
    }
}

/// Sends those of the `placements` that a survey stood together on their way as one herd, and
/// leaves the rest: one on its own, or cats and bears that rest.
pub(super) fn gather(
    commands: &mut Commands,
    setting: &Setting,
    placements: &mut Vec<survey::Placement>,
) {
    let mut stood = Vec::new();
    let mut fixed = Vec::new();
    let mut first = None;
    for placement in placements.iter() {
        match *placement {
            survey::Placement::Whole {
                kind,
                at,
                yaw,
                scale,
                seed,
            } if goes_in_herds(kind) => {
                // They are all up, or none is.
                let kind = on_foot::up(kind, *first.get_or_insert(seed));
                stood.push(Stood {
                    kind,
                    at: at.xz(),
                    yaw,
                    scale,
                });
            }
            survey::Placement::Whole { .. } => {}
            survey::Placement::Dipped { at, .. } => fixed.push((at.xz(), DRINKER_M)),
        }
    }
    let Some(seed) = first.filter(|_| stood.len() > 1) else {
        return;
    };
    let mut range = setting.home(setting.centre, setting.half);
    let mut solids = crate::plants::solids(setting.tiles, setting.centre, setting.half);
    solids.extend(&fixed);
    range.stand(solids);
    let limbs = |kind| setting.limbs(kind);
    let at_kill = setting
        .stage(range.clone(), &limbs)
        .and_then(|stage| Party::at_kill(&stage, &stood, seed));
    let Some(party) = at_kill.or_else(|| Party::group(range, &limbs, &stood, seed)) else {
        return;
    };
    send(commands, setting, party, fixed, seed);
    placements
        .retain(|p| !matches!(p, survey::Placement::Whole { kind, .. } if goes_in_herds(*kind)));
}

/// Spawns `party` in its tile, with what is `fixed` there.
fn send(
    commands: &mut Commands,
    setting: &Setting,
    party: Party,
    fixed: Vec<(DVec2, f64)>,
    seed: u32,
) {
    let id = commands.spawn(ChildOf(setting.tile)).id();
    let figures = party.figures(&|p| setting.ground(p));
    let spine = party.spine(&|p| setting.ground(p)).unwrap_or_default();
    let joints = joints(commands, setting.tile, &party, spine.len());
    let mut beasts = Vec::new();
    for (i, (beast, figure)) in party.beasts().iter().zip(&figures).enumerate() {
        let mut access = setting.models.borrow_mut();
        let (models, assets) = &mut *access;
        let parts = models.ensure(beast.kind, assets);
        let watcher = spawn_parts(
            commands,
            setting.tile,
            parts,
            beast.kind,
            figure.at,
            0.,
            beast.scale,
            seed.wrapping_add(i as u32 * 7919),
            [0.; 2],
            Some((id, i)),
            &joints,
        );
        beasts.push((beast.scale, watcher));
    }
    // The name the picture tool finds it by.
    let kind = on_foot::resting(party.beasts()[0].kind);
    let name = if party.is_hunt() {
        "Hunt".to_owned()
    } else if party.is_feast() {
        let hunter = party.beasts().get(1).map_or(kind, |b| b.kind);
        format!("{} feast", name(on_foot::resting(hunter)))
    } else if party.is_caravan() {
        format!("{} caravan", name(kind))
    } else if party.is_herd() && horses::is_horse(kind) {
        "Horse herd".to_owned()
    } else if party.is_herd() {
        format!("{} herd", name(kind))
    } else {
        format!("{} roaming", name(kind))
    };
    commands.entity(id).insert((
        Name::new(name),
        Transform::default(),
        Visibility::default(),
        Roaming {
            party,
            figures,
            beasts,
            joints,
            spine,
            fixed,
            known: 0,
        },
    ));
}

/// Puts up the `count` joints that the body of the snake of `party` bends at.
fn joints(commands: &mut Commands, tile: Entity, party: &Party, count: usize) -> Vec<Entity> {
    let beast = party.beasts()[0];
    let Some(snake) = snakes::of(beast.kind) else {
        return Vec::new();
    };
    let apart = snake.spacing_m();
    let joint = |i: usize| {
        let scale = Transform::from_scale(Vec3::splat(beast.scale));
        let mut joint = commands.spawn((ChildOf(tile), scale, Visibility::default()));
        if i.is_multiple_of(BOX_EVERY) {
            let round = snake.radius_m(i as f32 * apart);
            let long = 0.5 * BOX_EVERY as f32 * apart;
            joint.insert(Body::boxes([Vec3::new(long, round, round)]));
        }
        joint.id()
    };
    (0..count).map(joint).collect()
}

/// Lays the snakes' bodies along their joints.
pub(super) fn bend(
    origin: Option<Res<RenderOrigin>>,
    parties: Query<&Roaming>,
    mut places: Query<&mut Transform, Without<Roaming>>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    for roaming in &parties {
        for (id, &(at, turn)) in roaming.joints.iter().zip(&roaming.spine) {
            if let Ok(mut place) = places.get_mut(*id) {
                let scale = place.scale;
                place.set_if_neq(Transform {
                    translation: origin.to_render(at),
                    rotation: turn,
                    scale,
                });
            }
        }
    }
}

/// The step `fall` as it is heard: it splashes where the ground is under water.
fn footfall(view: &PlantView, fall: roam::Footfall) -> Footfall {
    let spot = drawn_spot(&view.grid, &view.settings, fall.at);
    Footfall {
        at_m: DVec3::new(fall.at.x, spot.ground_m + spot.depth_m(), fall.at.y),
        tread: match fall.tread {
            roam::Tread::Pillar => Tread::Pillar,
            roam::Tread::Hoof => Tread::Hoof,
            roam::Tread::Pad => Tread::Pad,
            roam::Tread::Claw => Tread::Claw,
        },
        load_kg: fall.load_kg,
        brisk: fall.brisk,
        wet: spot.depth_m() > SPLASHES_M,
    }
}

/// Plays the parties near the fly forward.
pub(super) fn advance(
    time: Res<Time>,
    origin: Option<Res<RenderOrigin>>,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    mut parties: Query<(&mut Roaming, &mut Transform)>,
    mut animals: Query<&mut Attention>,
    (mut calls, mut steps): (MessageWriter<SoundAt>, MessageWriter<Footfall>),
) {
    let (Some(view), Some(tiles)) = (view, tiles) else {
        return;
    };
    let origin = origin.as_deref().copied().unwrap_or_default();
    let dt = time.delta_secs_f64().min(LONGEST_S);
    for (mut roaming, mut place) in &mut parties {
        let centre = roaming.party.range().centre();
        if centre.distance(view.camera_local_m.xz()) <= NEAR_M {
            roaming.look_for_solids(&tiles);
            let bellows = if dt > 0. {
                roaming.party.advance(dt)
            } else {
                Vec::new()
            };
            let falls = roaming.party.take_footfalls();
            steps.write_batch(falls.into_iter().map(|fall| footfall(&view, fall)));
            roaming.figures = roaming.party.figures(&|p| height(&view, p));
            roaming.spine = roaming
                .party
                .spine(&|p| height(&view, p))
                .unwrap_or_default();
            for (figure, &(scale, watcher)) in roaming.figures.iter().zip(&roaming.beasts) {
                if let Some(mut animal) = watcher.and_then(|id| animals.get_mut(id).ok()) {
                    animal.follow(figure, scale);
                }
            }
            for i in bellows {
                let watcher = roaming.beasts[i].1;
                if let Some(call) = watcher.and_then(|id| animals.get(id).ok()?.call()) {
                    calls.write(call);
                }
            }
        }
        if let Some(first) = roaming.figures.first() {
            place.set_if_neq(
                Transform::from_translation(origin.to_render(first.at)).with_rotation(first.turn),
            );
        }
    }
}
