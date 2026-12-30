//! What sets out from the animal a survey places: a grazer or a hunter that walks about on its
//! own, a hunt round the prey of that hunter's time, or hunters at a kill; or a herd, of horses,
//! duckbills or the animals a survey stood together; or a caravan of camels; or a snake, or a spinosaur by its water.

use super::caravan::Caravan;
use super::gait::{Figure, Ground};
use super::{
    Build, Carcass, Cast, Dice, Feast, Footfall, Herd, Hunt, Mover, Placed, Range, Slither,
    Soundings, Wade, Wander, muster, paces, room_for,
};
use crate::carcass::Kill;
use crate::cenozoic::{self, Species};
use crate::herds;
use crate::limbs::Limb;
use crate::modern::{self, Animal};
use crate::{BROWSER, animal_scale, desert, low_browse, on_foot, snakes, zebras};
use bevy_math::{DVec2, DVec3, Quat, Vec3Swizzles};
use timefly_core::deep_time::YearsBp;
use timefly_core::fauna::ancient::{self, Ancient, Realm, quarry};
use timefly_core::region::biome::BiomeClass;
use timefly_core::vegetation::place::Plant;

/// How often a hunter of the older stops that the survey places is hunting, and how often it is
/// feeding at a kill rather than walking about.
const HUNTS: f64 = 0.5;
const FEASTS: f64 = 0.3;
/// How often a cat or a bear that is up is feeding.
const FEEDS: f64 = 0.4;
/// How much of the round a hunt needs clear.
const ENOUGH: f64 = 0.7;
/// The most plants one animal remembers.
const MOST_FOOD: usize = 40;

/// The place an animal sets out in.
pub struct Stage<'a> {
    pub age: YearsBp,
    pub realm: Realm,
    pub range: Range,
    pub plants: &'a [Plant],
    /// The legs of each kind's model.
    pub limbs: &'a dyn Fn(usize) -> Vec<Limb>,
}

/// The animal the survey placed.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub kind: usize,
    pub at: DVec2,
    /// Its turn about +y (radians), as the survey gives it.
    pub yaw: f32,
    pub seed: u32,
    /// Whether it is marked from the air, so that a hunter is surely hunting or feeding.
    pub marked: bool,
}

/// One of the animals a survey stood together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stood {
    pub kind: usize,
    pub at: DVec2,
    /// Its turn about +y (radians), as the survey gives it.
    pub yaw: f32,
    pub scale: f32,
}

/// Whether the animals of `kind` that a survey stands together walk about as a herd.
pub fn goes_in_herds(kind: usize) -> bool {
    let walks = |kind| kind == zebras::ZEBRA || paces::pace(kind).is_some();
    walks(on_foot::walking(kind).unwrap_or(kind)) && !desert::is_camel(kind)
}

/// An animal this much smaller than the biggest of its herd is a young one, beside its dam.
const YOUNG: f32 = 0.75;

/// One animal of a [`Party`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beast {
    pub kind: usize,
    pub scale: f32,
}

#[derive(Clone, Debug)]
enum Act {
    Alone(Box<Wander>),
    Hunt(Box<Hunt>),
    Herd(Box<Herd>),
    Caravan(Box<Caravan>),
    Slither(Box<Slither>),
    Feast(Box<Feast>),
    Wade(Box<Wade>),
}

/// Animals on the move together, or one alone.
#[derive(Clone, Debug)]
pub struct Party(Act);

impl Party {
    /// What sets out from `start`; `None` for an animal that stays where it is.
    pub fn new(stage: Stage, start: Start) -> Option<Self> {
        let scale = animal_scale(start.kind);
        let build = Build::new(start.kind, (stage.limbs)(start.kind), scale)?;
        let mut dice = Dice::new(start.seed ^ 0x51ed_270b);
        let (hunting, feasting) = match hunts(start.kind) {
            true if start.marked => (HUNTS / (HUNTS + FEASTS), 1.),
            true => (HUNTS, HUNTS + FEASTS),
            false => (0., FEEDS),
        };
        let roll = dice.unit();
        if (hunting..feasting).contains(&roll)
            && let Some(feast) = feast(&stage, &build, &start, &mut dice)
        {
            return Some(Self(Act::Feast(Box::new(feast))));
        }
        if hunts(start.kind)
            && (start.marked || roll < feasting)
            && let Some(cast) = cast(&stage, &build, start.seed)
            && let Some(at) = spot(&cast, &stage.range, start.at, &mut dice)
        {
            let hunt = Hunt::new(cast, stage.range, at, start.seed);
            return Some(Self(Act::Hunt(Box::new(hunt))));
        }
        let food = food(start.kind, stage.plants);
        let heading = f64::from(-start.yaw);
        let alone = Wander::new(build, stage.range, start.at, heading, food, start.seed);
        Some(Self(Act::Alone(Box::new(alone))))
    }

    /// The lions or others that `stood` together, at a kill of theirs, now and then; `None` if
    /// they aren't feeding or there is no room.
    pub fn at_kill(stage: &Stage, stood: &[Stood], seed: u32) -> Option<Self> {
        let mut dice = Dice::new(seed ^ 0x2f8a_61c3);
        let first = stood.first().filter(|_| dice.chance(FEEDS))?;
        let (kill, size) = kill(first.kind, stage, seed)?;
        let builds: Vec<_> = (stood.iter())
            .map(|s| Build::new(s.kind, (stage.limbs)(s.kind), s.scale))
            .collect::<Option<_>>()?;
        let laid = lay(stage, kill, size, first.at, &builds, seed, &mut dice)?;
        Some(Self(Act::Feast(Box::new(laid))))
    }

    /// The herd of horses or duckbills round the one of `start`, on `range`, with legs like
    /// `limbs`; `None` where there is no room for it, or for a kind that isn't met so.
    pub fn herd(range: Range, limbs: &[Limb], start: Start) -> Option<Self> {
        let heading = f64::from(-start.yaw);
        let of = muster::Muster::of(start.kind)?;
        let herd = muster::gather(of, limbs, range, start.at, heading, start.seed)?;
        Some(Self(Act::Herd(Box::new(herd))))
    }

    /// The herd of those that `stood` together on `range`, each with the legs `limbs` gives for
    /// its kind; `None` where fewer than two of them walk.
    pub fn group(
        range: Range,
        limbs: &dyn Fn(usize) -> Vec<Limb>,
        stood: &[Stood],
        seed: u32,
    ) -> Option<Self> {
        let biggest = stood.iter().map(|s| s.scale).fold(0., f32::max);
        let (young, grown): (Vec<&Stood>, Vec<&Stood>) =
            stood.iter().partition(|s| s.scale < YOUNG * biggest);
        let dam = |s: &Stood| {
            // The one at the head of the herd goes alone, if it has others.
            let first = usize::from(grown.len() > 1);
            (first..grown.len()).min_by(|a, b| {
                let off = |i: usize| grown[i].at.distance_squared(s.at);
                off(*a).total_cmp(&off(*b))
            })
        };
        let place = |s: &Stood, dam| {
            Some(Placed {
                kind: s.kind,
                build: Build::new(s.kind, limbs(s.kind), s.scale)?,
                at: s.at,
                heading: f64::from(-s.yaw),
                dam,
            })
        };
        let members: Vec<_> = (grown.iter().map(|s| place(s, None)))
            .chain(young.iter().map(|s| place(s, dam(s))))
            .collect::<Option<_>>()?;
        let herd = (members.len() > 1).then(|| Herd::new(range, members, seed))?;
        Some(Self(Act::Herd(Box::new(herd))))
    }

    /// The camels that `stood` strung out on `range`, on the march, each with the legs `limbs`
    /// gives for its kind; `None` where there are none.
    pub fn caravan(
        range: Range,
        limbs: &dyn Fn(usize) -> Vec<Limb>,
        stood: &[Stood],
        seed: u32,
    ) -> Option<Self> {
        let place = |s: &Stood| {
            Some(Placed {
                kind: s.kind,
                build: Build::new(s.kind, limbs(s.kind), s.scale)?,
                at: s.at,
                heading: f64::from(-s.yaw),
                dam: None,
            })
        };
        let camels: Vec<_> = stood.iter().map(place).collect::<Option<_>>()?;
        let caravan = (!camels.is_empty()).then(|| Caravan::new(range, camels, seed))?;
        Some(Self(Act::Caravan(Box::new(caravan))))
    }

    /// The snake of `start`, on `range`; `None` for any other animal.
    pub fn slither(range: Range, start: Start) -> Option<Self> {
        let snake = snakes::of(start.kind)?;
        // Few are as long as the longest.
        let scale = 0.8 + 0.3 * Dice::new(start.seed ^ 0x2f1b_90c7).unit() as f32;
        let it = Slither::new(start.kind, snake, scale, range, start.at, start.seed);
        Some(Self(Act::Slither(Box::new(it))))
    }

    /// The spinosaur of `start` with legs like `limbs`, on `range` and in its `water`.
    pub fn wade(range: Range, water: Soundings, limbs: Vec<Limb>, start: Start) -> Option<Self> {
        let build = Build::new(start.kind, limbs, animal_scale(start.kind))?;
        let heading = f64::from(-start.yaw);
        let it = Wade::new(build, range, water, start.at, heading, start.seed);
        Some(Self(Act::Wade(Box::new(it))))
    }

    pub fn is_hunt(&self) -> bool {
        matches!(self.0, Act::Hunt(_))
    }

    /// Whether it is hunters at a kill.
    pub fn is_feast(&self) -> bool {
        matches!(self.0, Act::Feast(_))
    }

    pub fn is_herd(&self) -> bool {
        matches!(self.0, Act::Herd(_))
    }

    pub fn is_caravan(&self) -> bool {
        matches!(self.0, Act::Caravan(_))
    }

    /// Its animals: the prey, or the kill, first and then its hunters, the leader and then its herd, or the
    /// one.
    pub fn beasts(&self) -> Vec<Beast> {
        let beast = |b: &Build| Beast {
            kind: b.kind,
            scale: b.scale,
        };
        match &self.0 {
            Act::Alone(w) => vec![beast(w.build())],
            Act::Wade(w) => vec![beast(w.build())],
            Act::Hunt(h) => {
                let cast = h.cast();
                let hunters = std::iter::repeat_n(beast(&cast.hunter), h.hunters().count());
                std::iter::once(beast(&cast.prey)).chain(hunters).collect()
            }
            Act::Herd(h) => (h.animals())
                .map(|(kind, scale)| Beast { kind, scale })
                .collect(),
            Act::Caravan(c) => (c.animals())
                .map(|(kind, scale)| Beast { kind, scale })
                .collect(),
            Act::Slither(s) => vec![Beast {
                kind: s.kind(),
                scale: s.scale(),
            }],
            Act::Feast(f) => {
                let carcass = f.carcass();
                let kill = Beast {
                    kind: carcass.kill.kind(),
                    scale: carcass.scale,
                };
                std::iter::once(kill)
                    .chain(f.feeders().map(|(build, _)| beast(build)))
                    .collect()
            }
        }
    }

    /// Where each is, in the order of [`Party::beasts`] less a kill.
    pub fn movers(&self) -> Vec<&Mover> {
        match &self.0 {
            Act::Alone(w) => vec![w.mover()],
            Act::Wade(w) => vec![w.mover()],
            Act::Hunt(h) => std::iter::once(h.prey()).chain(h.hunters()).collect(),
            Act::Herd(h) => h.movers().collect(),
            Act::Caravan(c) => c.movers().collect(),
            Act::Slither(_) => Vec::new(),
            Act::Feast(f) => f.feeders().map(|(_, m)| m).collect(),
        }
    }

    /// How each stands on `ground`, in the order of [`Party::beasts`].
    pub fn figures(&self, ground: &Ground) -> Vec<Figure> {
        match &self.0 {
            Act::Alone(w) => vec![w.figure(ground)],
            Act::Wade(w) => vec![w.figure(ground)],
            Act::Hunt(h) => h.figures(ground),
            Act::Herd(h) => h.figures(ground),
            Act::Caravan(c) => c.figures(ground),
            Act::Feast(f) => f.figures(ground),
            Act::Slither(s) => vec![s.figure(ground)],
        }
    }

    /// Where a snake's body is on `ground` at each of its joints, from the neck to the tail, and
    /// how it is turned there; `None` for any other animal.
    pub fn spine(&self, ground: &Ground) -> Option<Vec<(DVec3, Quat)>> {
        match &self.0 {
            Act::Slither(s) => Some(s.spine(ground)),
            _ => None,
        }
    }

    /// Goes on for `dt` seconds, in steps of [`super::STEP_S`] at most. Which of its animals
    /// have begun to bellow.
    pub fn advance(&mut self, dt: f64) -> Vec<usize> {
        let steps = (dt / super::STEP_S).ceil().max(1.);
        let mut calls = Vec::new();
        for _ in 0..steps as usize {
            match &mut self.0 {
                Act::Alone(w) => w.advance(dt / steps),
                Act::Wade(w) => w.advance(dt / steps),
                Act::Hunt(h) => calls.extend(h.advance(dt / steps).into_iter().map(|i| i + 1)),
                Act::Herd(h) => h.advance(dt / steps),
                Act::Caravan(c) => c.advance(dt / steps),
                Act::Slither(s) => s.advance(dt / steps),
                Act::Feast(f) => calls.extend(f.advance(dt / steps).into_iter().map(|i| i + 1)),
            }
        }
        calls
    }

    /// The steps that its big animals have taken since it was last asked.
    pub fn take_footfalls(&mut self) -> Vec<Footfall> {
        fn of<'a>(walkers: impl Iterator<Item = (&'a Build, &'a mut Mover)>) -> Vec<Footfall> {
            walkers.flat_map(|(b, m)| m.take_footfalls(b)).collect()
        }
        match &mut self.0 {
            Act::Alone(w) => of(w.walkers()),
            Act::Wade(w) => of(w.walkers()),
            Act::Hunt(h) => of(h.walkers()),
            Act::Herd(h) => of(h.walkers()),
            Act::Caravan(c) => of(c.walkers()),
            Act::Feast(f) => of(f.walkers()),
            Act::Slither(_) => Vec::new(),
        }
    }

    /// The ground it is on.
    pub fn range(&self) -> &Range {
        match &self.0 {
            Act::Alone(w) => w.range(),
            Act::Wade(w) => w.range(),
            Act::Hunt(h) => h.range(),
            Act::Herd(h) => h.range(),
            Act::Caravan(c) => c.range(),
            Act::Slither(s) => s.range(),
            Act::Feast(f) => f.range(),
        }
    }

    pub fn range_mut(&mut self) -> &mut Range {
        match &mut self.0 {
            Act::Alone(w) => w.range_mut(),
            Act::Wade(w) => w.range_mut(),
            Act::Hunt(h) => h.range_mut(),
            Act::Herd(h) => h.range_mut(),
            Act::Caravan(c) => c.range_mut(),
            Act::Slither(s) => s.range_mut(),
            Act::Feast(f) => f.range_mut(),
        }
    }
}

/// Whether `kind` is one of the older stops' hunters.
fn hunts(kind: usize) -> bool {
    Ancient::ALL.get(kind).is_some_and(|a| a.hunts())
}

/// Whom the hunter of `kind` is after where and when `stage` is, this time.
fn prey_of(kind: usize, stage: &Stage, seed: u32) -> ancient::Hunt {
    quarry(Ancient::ALL[kind], stage.age, stage.realm, seed)
}

/// What the hunter of `kind` eats where and when `stage` is, and its size over its model's;
/// `None` for one that isn't seen at a kill.
fn kill(kind: usize, stage: &Stage, seed: u32) -> Option<(Kill, f32)> {
    const RECENT_YEARS: f64 = 200_000.;
    if hunts(kind) {
        let who = prey_of(kind, stage, seed);
        let size = who.prey_size * animal_scale(who.prey as usize);
        return Some((Kill::of(who.prey)?, size));
    }
    let resting = on_foot::resting(kind);
    if resting == kind {
        return None;
    }
    // Lions eat zebras on Africa's plains, and deer round the Mediterranean and in Asia.
    let dry = |b| matches!(b, BiomeClass::MonsoonSavanna | BiomeClass::Steppe);
    let plains = stage.plants.first().is_some_and(|p| dry(p.biome));
    if resting == herds::LIONESS {
        return Some(lions(stage.realm, plains));
    }
    if let Some(animal) = (resting.checked_sub(modern::BASE)).and_then(|i| modern::ALL.get(i)) {
        return Some(match animal {
            Animal::Lion => lions(stage.realm, plains),
            // Red deer, sambar.
            Animal::Tiger => (Kill::Hind, 1.15),
            // Impala, chital; the blue sheep of the mountains.
            Animal::Leopard => (Kill::Hind, 0.85),
            Animal::SnowLeopard => (Kill::Hind, 0.8),
            // Wapiti.
            Animal::Grizzly => (Kill::Hind, 1.3),
            Animal::Polar => (Kill::Seal, 1.),
            _ => return None,
        });
    }
    // Bison came to North America less than 200,000 years ago (Froese et al. 2017).
    let bison = stage.realm == Realm::NorthAmerica && stage.age.0 < RECENT_YEARS;
    match cenozoic::ALL[resting - cenozoic::BASE] {
        Species::Smilodon | Species::CaveLion if bison => Some((Kill::Bison, 0.85)),
        Species::Smilodon => Some((Kill::Llama, 1.2)),
        // Reindeer above all (Bocherens et al. 2011).
        Species::CaveLion => Some((Kill::Hind, 1.05)),
        Species::MarsupialLion => Some((Kill::Kangaroo, 1.15)),
        _ => None,
    }
}

fn lions(realm: Realm, plains: bool) -> (Kill, f32) {
    match realm {
        Realm::South if plains => (Kill::Zebra, 0.97),
        _ => (Kill::Hind, 1.1),
    }
}

/// How many of the hunters of `kind` feed together, the fewest and the most.
fn table(kind: usize, stage: &Stage, seed: u32) -> [u32; 2] {
    let own = on_foot::resting(kind);
    let is = |s: Species| own == cenozoic::BASE + s as usize;
    if hunts(kind) {
        prey_of(kind, stage, seed).pack
    } else if is(Species::Smilodon) || is(Species::CaveLion) {
        [1, 3]
    } else {
        [1, 1]
    }
}

/// The hunter of `build` at a kill, with its pack if it has one.
fn feast(stage: &Stage, build: &Build, start: &Start, dice: &mut Dice) -> Option<Feast> {
    let (kill, size) = kill(start.kind, stage, start.seed)?;
    let [few, most] = table(start.kind, stage, start.seed);
    let count = few + (start.seed / 89) % (most - few + 1);
    let builds = vec![build.clone(); count as usize];
    lay(stage, kill, size, start.at, &builds, start.seed, dice)
}

/// `builds` at a `kill` that lies near `at`, at the first of a few places with room for them.
fn lay(
    stage: &Stage,
    kill: Kill,
    size: f32,
    at: DVec2,
    builds: &[Build],
    seed: u32,
    dice: &mut Dice,
) -> Option<Feast> {
    let far = 0.7 * stage.range.half();
    (0..24).find_map(|i| {
        // Farther from there each time.
        let reach = far * f64::from(i) / 24.;
        let aside = DVec2::new(dice.between(-reach, reach), dice.between(-reach, reach));
        let edge = DVec2::splat(far);
        let centre = stage.range.centre();
        let carcass = Carcass {
            kill,
            scale: size * dice.between(0.93, 1.05) as f32,
            at: (at + aside).clamp(centre - edge, centre + edge),
            heading: dice.between(-std::f64::consts::PI, std::f64::consts::PI),
        };
        Feast::new(stage.range.clone(), carcass, builds.to_vec(), seed)
    })
}

/// Who takes part in the hunt of `hunter`.
fn cast(stage: &Stage, hunter: &Build, seed: u32) -> Option<Cast> {
    let who = prey_of(hunter.kind, stage, seed);
    let prey = who.prey as usize;
    // No two are of quite the same size.
    let size = who.prey_size * (0.94 + 0.12 * (seed % 97) as f32 / 96.);
    let [few, most] = who.pack;
    Some(Cast {
        prey: Build::new(prey, (stage.limbs)(prey), size * animal_scale(prey))?,
        hunter: hunter.clone(),
        hunters: (few + (seed / 97) % (most - few + 1)) as usize,
    })
}

/// Where in `range` the prey stands: at `at` if there is room there, else the roomiest of a few
/// places.
fn spot(cast: &Cast, range: &Range, at: DVec2, dice: &mut Dice) -> Option<DVec2> {
    let far = (range.half() - cast.round_m()).max(0.);
    let mut best = (room_for(cast, range, at), at);
    for _ in 0..30 {
        if best.0 > 0.97 {
            break;
        }
        let aside = DVec2::new(dice.between(-far, far), dice.between(-far, far));
        let place = range.centre() + aside;
        let room = room_for(cast, range, place);
        if room > best.0 {
            best = (room, place);
        }
    }
    (best.0 >= ENOUGH).then_some(best.1)
}

/// The `plants` an animal of `kind` feeds at: those its mouth reaches.
fn food(kind: usize, plants: &[Plant]) -> Vec<DVec2> {
    let tall = match kind {
        BROWSER => 1.08 * animal_scale(kind)..f32::MAX,
        k if hunts(k) || paces::eats_meat(k) => return Vec::new(),
        k if k >= crate::cenozoic::BASE => paces::browse(k),
        _ => low_browse(kind).unwrap_or(0.0..1.2),
    };
    let mut all: Vec<_> = plants
        .iter()
        .filter(|p| tall.contains(&p.height_m))
        .map(|p| p.local_m.xz())
        .collect();
    // An even share of them all.
    let every = all.len().div_ceil(MOST_FOOD).max(1);
    let mut i = 0;
    all.retain(|_| {
        i += 1;
        (i - 1) % every == 0
    });
    all
}

#[cfg(test)]
mod tests {
    use super::super::herds_tests::legs_of;
    use super::*;
    use crate::limbs::limbs;
    use crate::{HORNED, PLATED, early, grazers, ornithischians, theropods};
    use bevy_math::DVec3;
    use timefly_core::region::biome::VegetationEra;
    use timefly_core::vegetation::kinds::PlantKind;

    fn legs(kind: usize) -> Vec<Limb> {
        let model = match kind {
            BROWSER => crate::browser(),
            HORNED => grazers::horned(),
            PLATED => grazers::plated(),
            k => match crate::dinosaur(k) {
                Some(model) => model,
                None => return Vec::new(),
            },
        };
        limbs(model.iter().map(|(_, m)| *m))
    }

    fn plant(i: u32) -> Plant {
        Plant {
            kind: PlantKind::Shrub,
            local_m: DVec3::new(f64::from(i % 9) * 6. - 24., 0., f64::from(i / 9) * 5. - 24.),
            height_m: 0.4 + 0.1 * (i % 30) as f32,
            yaw: 0.,
            seed: i,
            biome: BiomeClass::TemperateRainforest,
            era: VegetationEra::Modern,
        }
    }

    fn party(kind: usize, marked: bool, trees: &[(DVec2, f64)], seed: u32) -> Option<Party> {
        let plants: Vec<_> = (0..81).map(plant).collect();
        let stage = Stage {
            age: YearsBp::from_myr(66.),
            realm: Realm::NorthAmerica,
            range: Range::new(DVec2::ZERO, 32., trees.to_vec(), |_| 0., |_| false),
            plants: &plants,
            limbs: &legs,
        };
        let start = Start {
            kind,
            at: DVec2::new(4., -3.),
            yaw: 0.7,
            seed,
            marked,
        };
        Party::new(stage, start)
    }

    #[test]
    fn a_marked_hunter_hunts_or_eats_the_prey_of_its_time() {
        let (mut feasts, mut after) = (0, [0; 2]);
        for seed in 0..40 {
            let p = party(theropods::TYRANNOSAUR, true, &[], seed * 131).unwrap();
            assert!(p.is_hunt() != p.is_feast());
            feasts += usize::from(p.is_feast());
            let beasts = p.beasts();
            let prey = if p.is_feast() {
                [Kill::Horned.kind(), Kill::Duckbill.kind()]
            } else {
                [HORNED, ornithischians::EDMONTOSAUR]
            };
            let which = prey.iter().position(|k| *k == beasts[0].kind);
            after[which.expect("prey of its time")] += 1;
            assert!((2..=3).contains(&beasts.len()), "{beasts:?}");
            assert!((beasts[1..].iter()).all(|b| b.kind == theropods::TYRANNOSAUR));
            assert_eq!(p.movers().len() + usize::from(p.is_feast()), beasts.len());
            assert_eq!(p.figures(&|_| 0.).len(), beasts.len());
        }
        assert!((8..24).contains(&feasts), "{feasts}");
        assert!(after.iter().all(|n| *n > 8), "{after:?}");
        let lone = (0..100)
            .map(|s| party(theropods::TYRANNOSAUR, false, &[], s * 131).unwrap())
            .filter(|p| !p.is_hunt() && !p.is_feast())
            .count();
        assert!((10..32).contains(&lone), "{lone}");
    }

    #[test]
    fn zebras_a_survey_stands_together_go_as_one_herd() {
        let legs = |kind| match kind {
            zebras::ZEBRA => limbs(zebras::model().iter().map(|(_, m)| *m)),
            _ => Vec::new(),
        };
        let one = |x: f64, scale| Stood {
            kind: zebras::ZEBRA,
            at: DVec2::new(x, 0.),
            yaw: 0.5,
            scale,
        };
        let range = || Range::new(DVec2::ZERO, 32., Vec::new(), |_| 0., |_| false);
        let stood = [one(0., 0.9), one(5., 0.65), one(9., 0.95), one(14., 1.)];
        let mut p = Party::group(range(), &legs, &stood, 7).unwrap();
        assert!(p.is_herd() && goes_in_herds(zebras::ZEBRA));
        // The grown ones first, each where it stood.
        let scales: Vec<f32> = p.beasts().iter().map(|b| b.scale).collect();
        assert_eq!(scales, [0.9, 0.95, 1., 0.65]);
        assert_eq!(p.movers()[3].at, stood[1].at);
        assert_eq!(p.movers()[0].heading, -0.5);
        for _ in 0..180 {
            p.advance(1.);
        }
        // The foal has kept beside the one it stood by, not the leader.
        let at: Vec<DVec2> = p.movers().iter().map(|m| m.at).collect();
        assert!(at[3].distance(stood[1].at) > 1.);
        assert!(at[3].distance(at[1]) < 12., "{at:?}");
        assert!(Party::group(range(), &legs, &stood[..1], 7).is_none());
        let still = [HORNED; 2].map(|kind| Stood { kind, ..stood[0] });
        assert!(Party::group(range(), &legs, &still, 7).is_none());
    }

    #[test]
    fn cats_and_bears_eat_the_prey_of_their_land_and_time() {
        let up = |kind| on_foot::walking(kind).unwrap();
        let living = |a: Animal| up(modern::BASE + a as usize);
        let fossil = |s: Species| up(cenozoic::BASE + s as usize);
        let eats = |kind, years, realm, biome| {
            let plants = [Plant { biome, ..plant(0) }];
            let stage = Stage {
                age: YearsBp(years),
                realm,
                range: Range::new(DVec2::ZERO, 32., Vec::new(), |_| 0., |_| false),
                plants: &plants,
                limbs: &legs,
            };
            kill(kind, &stage, 0).map(|(kill, _)| kill)
        };
        use BiomeClass::{Mediterranean, MonsoonSavanna as Savanna, Tundra};
        use Realm::{Asia, NorthAmerica, South};
        for lion in [up(herds::LIONESS), living(Animal::Lion)] {
            assert_eq!(eats(lion, 0., South, Savanna), Some(Kill::Zebra));
            assert_eq!(eats(lion, 1900., South, Mediterranean), Some(Kill::Hind));
            assert_eq!(eats(lion, 0., Asia, Savanna), Some(Kill::Hind));
        }
        let polar = living(Animal::Polar);
        assert_eq!(eats(polar, 0., NorthAmerica, Tundra), Some(Kill::Seal));
        let smilodon = fossil(Species::Smilodon);
        for (years, realm, prey) in [
            (21_000., NorthAmerica, Kill::Bison),
            (500_000., NorthAmerica, Kill::Llama),
            (21_000., South, Kill::Llama),
        ] {
            assert_eq!(eats(smilodon, years, realm, Savanna), Some(prey));
        }
        // The cave bear lived on plants, and a cat that lies down isn't feeding.
        assert_eq!(eats(fossil(Species::CaveBear), 50_000., Asia, Tundra), None);
        assert_eq!(eats(herds::LIONESS, 0., South, Savanna), None);
    }

    #[test]
    fn a_pride_that_a_survey_stands_together_feeds_together_now_and_then() {
        let lion = on_foot::walking(herds::LIONESS).unwrap();
        let male = on_foot::walking(modern::BASE + Animal::Lion as usize).unwrap();
        let limbs = [lion, male].map(legs_of);
        let legs = |kind| limbs[usize::from(kind == male)].clone();
        let plants = [plant(0)];
        let stage = Stage {
            age: YearsBp(0.),
            realm: Realm::South,
            range: Range::new(DVec2::ZERO, 32., Vec::new(), |_| 0., |_| false),
            plants: &plants,
            limbs: &legs,
        };
        let stood = [0.95, 0.9, 0.65, 1.].map(|scale| Stood {
            kind: if scale == 0.95 { male } else { lion },
            at: DVec2::new(4. * f64::from(scale), 2.),
            yaw: 0.,
            scale,
        });
        let feasts: Vec<_> = (0..100)
            .filter_map(|seed| Party::at_kill(&stage, &stood, seed * 131))
            .collect();
        assert!((25..55).contains(&feasts.len()), "{}", feasts.len());
        for party in feasts {
            assert!(party.is_feast() && !party.is_herd());
            let scales: Vec<f32> = party.beasts()[1..].iter().map(|b| b.scale).collect();
            assert_eq!(scales, stood.map(|s| s.scale));
        }
    }

    #[test]
    fn a_hunter_with_no_room_to_hunt_walks_alone() {
        let trees: Vec<_> = (0..100)
            .map(|i| {
                (
                    DVec2::new(f64::from(i % 10), f64::from(i / 10)) * 5. - 22.,
                    0.4,
                )
            })
            .collect();
        let p = party(theropods::TYRANNOSAUR, true, &trees, 3).unwrap();
        assert!(!p.is_hunt());
        assert_eq!(p.beasts().len(), 1);
    }

    #[test]
    fn grazers_set_out_from_where_the_survey_put_them_and_the_rest_stay() {
        let mut p = party(HORNED, false, &[], 9).unwrap();
        assert!(!p.is_hunt());
        let m = p.movers()[0].clone();
        assert_eq!(m.at, DVec2::new(4., -3.));
        let figure = p.figures(&|_| 0.)[0];
        let yaw = bevy_math::Quat::from_rotation_y(0.7);
        assert!(figure.turn.angle_between(yaw) < 0.02);
        for _ in 0..60 {
            assert!(p.advance(1.).is_empty());
        }
        assert!(p.movers()[0].at.distance(m.at) > 1.);
        for kind in [crate::SLEEPER, crate::BONES, early::ARTHRO] {
            assert!(party(kind, false, &[], 9).is_none());
        }
    }

    #[test]
    fn a_snake_slithers_and_nothing_else_does() {
        use crate::modern::{self, Animal};
        let start = |kind| Start {
            kind,
            at: DVec2::new(4., -3.),
            yaw: 0.7,
            seed: 9,
            marked: false,
        };
        let range = || Range::new(DVec2::ZERO, 32., Vec::new(), |_| 0., |_| false);
        for snake in [Animal::Python, Animal::Boa] {
            let kind = modern::BASE + snake as usize;
            let mut p = Party::slither(range(), start(kind)).unwrap();
            let beast = p.beasts()[0];
            assert_eq!((beast.kind, p.beasts().len()), (kind, 1));
            assert!((0.8..=1.1).contains(&beast.scale));
            let at = p.spine(&|_| 0.).unwrap()[0].0;
            for _ in 0..90 {
                assert!(p.advance(1.).is_empty());
            }
            assert!(p.spine(&|_| 0.).unwrap()[0].0.distance(at) > 1.);
            assert_eq!(p.figures(&|_| 0.).len(), 1);
        }
        assert!(Party::slither(range(), start(HORNED)).is_none());
        assert!(
            party(HORNED, false, &[], 9)
                .unwrap()
                .spine(&|_| 0.)
                .is_none()
        );
    }

    #[test]
    fn each_eats_what_it_can_reach() {
        let count = |kind| {
            let plant = |h| Plant {
                kind: PlantKind::Shrub,
                local_m: DVec3::ZERO,
                height_m: h,
                yaw: 0.,
                seed: 0,
                biome: BiomeClass::TemperateRainforest,
                era: VegetationEra::Modern,
            };
            food(kind, &[plant(0.1), plant(1.), plant(1.5), plant(3.)]).len()
        };
        assert_eq!(count(BROWSER), 1);
        assert_eq!(count(HORNED), 2);
        assert_eq!(count(early::LYSTRO), 2);
        assert_eq!(count(theropods::ALLOSAUR), 0);
    }
}
