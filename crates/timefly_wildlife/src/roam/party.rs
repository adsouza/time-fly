//! What sets out from the animal a survey places: a grazer or a hunter that walks about on its
//! own, or a hunt round the prey of that hunter's time; or a herd, of horses or of the animals a
//! survey stood together; or a snake.

use super::gait::{Figure, Ground};
use super::{
    Build, Cast, Dice, Herd, Hunt, Mover, Placed, Range, Slither, Wander, horse_herd, paces,
    room_for,
};
use crate::limbs::Limb;
use crate::{BROWSER, HORNED, PLATED, animal_scale, on_foot, snakes, zebras};
use bevy_math::{DVec2, DVec3, Quat, Vec3Swizzles};
use timefly_core::deep_time::YearsBp;
use timefly_core::fauna::ancient::{Ancient, Realm, hunt};
use timefly_core::vegetation::place::Plant;

/// How often a hunter the survey places is hunting rather than walking about.
const HUNTS: f64 = 0.75;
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
    /// Whether it is marked from the air, so that a hunter is surely hunting.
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
    kind == zebras::ZEBRA || paces::pace(on_foot::walking(kind).unwrap_or(kind)).is_some()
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
    Slither(Box<Slither>),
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
        let hunts = hunts(start.kind) && (start.marked || dice.chance(HUNTS));
        if hunts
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

    /// The herd of horses round the one of `start`, on `range`, with legs like `limbs`; `None`
    /// where there is no room for it.
    pub fn herd(range: Range, limbs: &[Limb], start: Start) -> Option<Self> {
        let heading = f64::from(-start.yaw);
        let herd = horse_herd::gather(limbs, range, start.at, heading, start.seed)?;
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

    /// The snake of `start`, on `range`; `None` for any other animal.
    pub fn slither(range: Range, start: Start) -> Option<Self> {
        let snake = snakes::of(start.kind)?;
        // Few are as long as the longest.
        let scale = 0.8 + 0.3 * Dice::new(start.seed ^ 0x2f1b_90c7).unit() as f32;
        let it = Slither::new(start.kind, snake, scale, range, start.at, start.seed);
        Some(Self(Act::Slither(Box::new(it))))
    }

    pub fn is_hunt(&self) -> bool {
        matches!(self.0, Act::Hunt(_))
    }

    pub fn is_herd(&self) -> bool {
        matches!(self.0, Act::Herd(_))
    }

    /// Its animals: the prey first and then its hunters, the leader and then its herd, or the
    /// one.
    pub fn beasts(&self) -> Vec<Beast> {
        let beast = |b: &Build| Beast {
            kind: b.kind,
            scale: b.scale,
        };
        match &self.0 {
            Act::Alone(w) => vec![beast(w.build())],
            Act::Hunt(h) => {
                let cast = h.cast();
                let hunters = std::iter::repeat_n(beast(&cast.hunter), h.hunters().count());
                std::iter::once(beast(&cast.prey)).chain(hunters).collect()
            }
            Act::Herd(h) => (h.animals())
                .map(|(kind, scale)| Beast { kind, scale })
                .collect(),
            Act::Slither(s) => vec![Beast {
                kind: s.kind(),
                scale: s.scale(),
            }],
        }
    }

    /// Where each that walks is, in the order of [`Party::beasts`].
    pub fn movers(&self) -> Vec<&Mover> {
        match &self.0 {
            Act::Alone(w) => vec![w.mover()],
            Act::Hunt(h) => std::iter::once(h.prey()).chain(h.hunters()).collect(),
            Act::Herd(h) => h.movers().collect(),
            Act::Slither(_) => Vec::new(),
        }
    }

    /// How each stands on `ground`, in the order of [`Party::beasts`].
    pub fn figures(&self, ground: &Ground) -> Vec<Figure> {
        match &self.0 {
            Act::Alone(w) => vec![w.figure(ground)],
            Act::Hunt(h) => h.figures(ground),
            Act::Herd(h) => h.figures(ground),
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
                Act::Hunt(h) => calls.extend(h.advance(dt / steps).into_iter().map(|i| i + 1)),
                Act::Herd(h) => h.advance(dt / steps),
                Act::Slither(s) => s.advance(dt / steps),
            }
        }
        calls
    }

    /// The ground it is on.
    pub fn range(&self) -> &Range {
        match &self.0 {
            Act::Alone(w) => w.range(),
            Act::Hunt(h) => h.range(),
            Act::Herd(h) => h.range(),
            Act::Slither(s) => s.range(),
        }
    }

    pub fn range_mut(&mut self) -> &mut Range {
        match &mut self.0 {
            Act::Alone(w) => w.range_mut(),
            Act::Hunt(h) => h.range_mut(),
            Act::Herd(h) => h.range_mut(),
            Act::Slither(s) => s.range_mut(),
        }
    }
}

/// Whether `kind` is one of the older stops' hunters.
fn hunts(kind: usize) -> bool {
    Ancient::ALL.get(kind).is_some_and(|a| a.hunts())
}

/// Who takes part in the hunt of `hunter`.
fn cast(stage: &Stage, hunter: &Build, seed: u32) -> Option<Cast> {
    let who = hunt(stage.age, stage.realm);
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
        HORNED | PLATED => 0.2..1.65,
        k if hunts(k) || paces::eats_meat(k) => return Vec::new(),
        k if k >= crate::cenozoic::BASE => paces::browse(k),
        _ => 0.0..1.2,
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
    use super::*;
    use crate::limbs::limbs;
    use crate::{early, grazers, theropods};
    use bevy_math::DVec3;
    use timefly_core::region::biome::{BiomeClass, VegetationEra};
    use timefly_core::vegetation::kinds::PlantKind;

    fn legs(kind: usize) -> Vec<Limb> {
        let model = match kind {
            BROWSER => crate::browser(),
            HORNED => grazers::horned(),
            PLATED => grazers::plated(),
            k if theropods::ALL.contains(&k) => theropods::model(k),
            _ => return Vec::new(),
        };
        limbs(model.iter().map(|(_, m)| *m))
    }

    fn party(kind: usize, marked: bool, trees: &[(DVec2, f64)], seed: u32) -> Option<Party> {
        let plant = |i: u32| Plant {
            kind: PlantKind::Shrub,
            local_m: DVec3::new(f64::from(i % 9) * 6. - 24., 0., f64::from(i / 9) * 5. - 24.),
            height_m: 0.4 + 0.1 * (i % 30) as f32,
            yaw: 0.,
            seed: i,
            biome: BiomeClass::TemperateRainforest,
            era: VegetationEra::Modern,
        };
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
    fn a_marked_hunter_hunts_the_prey_of_its_time() {
        for seed in 0..20 {
            let p = party(theropods::TYRANNOSAUR, true, &[], seed * 131).unwrap();
            assert!(p.is_hunt());
            let beasts = p.beasts();
            assert_eq!(beasts[0].kind, HORNED);
            assert!((2..=3).contains(&beasts.len()), "{beasts:?}");
            assert!((beasts[1..].iter()).all(|b| b.kind == theropods::TYRANNOSAUR));
            assert_eq!(p.movers().len(), beasts.len());
            assert_eq!(p.figures(&|_| 0.).len(), beasts.len());
        }
        let lone = (0..100)
            .filter(|s| !(party(theropods::TYRANNOSAUR, false, &[], s * 131).unwrap()).is_hunt())
            .count();
        assert!((15..45).contains(&lone), "{lone}");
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
