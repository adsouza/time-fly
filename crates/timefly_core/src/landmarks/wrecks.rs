//! Famous shipwrecks the nymph can dive to: where each lies, how, and since when
//! (`data/landmarks/wrecks.json`). A wreck is there from the year it sank until it was raised, and
//! gives way over the years between ([`State`]).
//!
//! Every one lies within the nymph's reach ([`crate::flight::dive::MAX_DEPTH_M`]), at least in part.
//! The height map is too coarse for the ground they lie on: under a headland's cliff it can be out
//! by a hundred metres. So the bed under each is set to its charted depth ([`beds`]), and where the
//! map has land or an abyss at the wreck's own place, the wreck is moved to the nearest water of
//! about the right depth (`moved` in the table says so).
//!
//! Two of them are towns the sea took ([`Ship::town`]): the ruins of a landmark that is gone. Until
//! then their ground was dry, so their beds are laid only from the year they sank.
//!
//! Others were put there on purpose: sculptures for divers ([`Ship::is_art`]). They have a statue
//! for their mark, not a ship.

use std::sync::OnceLock;

use bevy_math::DVec2;
use serde::Deserialize;

use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{EARTH_RADIUS_KM, GeoDir, RenderDir, geo_to_render, latlon_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::fine_relief::FINE_RELIEF_MAX_YEARS;
use crate::region::grid::RegionSpec;
use crate::region::ground_feature::{GroundFeature, GroundShape};

/// The wrecks, each with its own model.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Ship {
    /// A Bronze Age merchant ship with ten tons of copper.
    Uluburun,
    /// A Roman freighter of Greek statues, and of the geared mechanism.
    Antikythera,
    /// A Song junk packed with porcelain.
    NanhaiOne,
    MaryRose,
    /// A silver galleon of the Spanish treasure fleet.
    Atocha,
    Vasa,
    /// The Dutch East Indiaman whose crew mutinied on the reef she struck.
    Batavia,
    /// Blackbeard's ship.
    QueenAnnesRevenge,
    Rhone,
    /// A steamer with sails, on the way to India with gold.
    Carnatic,
    Yongala,
    EmpressOfIreland,
    /// A cruiser of the German fleet that sank itself.
    Karlsruhe,
    Thistlegorm,
    Arizona,
    PresidentCoolidge,
    /// A freighter with fighters in her hold.
    FujikawaMaru,
    /// The freighter a volcano shook off its beach.
    Liberty,
    Zenobia,
    CedarPride,
    /// A landing ship sunk as a reef.
    SpiegelGrove,
    /// The temple of a port at the Nile's mouth, and a ship under its stones.
    ThonisHeracleion,
    /// The sanctuary of Serapis in the town next to it.
    Canopus,
    /// Galletti's bronze, its arms raised to the light.
    ChristOfTheAbyss,
    /// A bronze from the same mould, on the reef off Key Largo.
    ChristOfKeyLargo,
    /// Troy Lewis's copy of Grenada's bronze, which itself stands on the quay of St George's.
    ChristOfMolinere,
    /// DeCaires Taylor's girl who bears the sea on her back.
    OceanAtlas,
    /// The deep gallery of Cancún's underwater museum: the crowd of the Silent Evolution.
    MusaManchones,
    /// Its shallow gallery, for snorkellers.
    MusaNizuc,
}

impl Ship {
    /// The landmark it is the ruins of, if it is no ship but a town that sank.
    pub fn town(self) -> Option<&'static str> {
        match self {
            Ship::ThonisHeracleion => Some("thonis-heracleion"),
            Ship::Canopus => Some("canopus"),
            _ => None,
        }
    }

    /// Whether it is no wreck but sculpture, put on the bed for divers.
    pub fn is_art(self) -> bool {
        use Ship::*;
        matches!(
            self,
            ChristOfTheAbyss
                | ChristOfKeyLargo
                | ChristOfMolinere
                | OceanAtlas
                | MusaManchones
                | MusaNizuc
        )
    }
}

/// What the sea has left of a wreck.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The hull stands much as it sank.
    Whole,
    /// The upper works have fallen in and the hull is open.
    Broken,
    /// A mound of cargo, ballast and guns, with a few timbers.
    Mound,
    /// What was left when the finds had been raised.
    Dug,
}

/// A wreck's state from a year on.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Stage {
    #[serde(with = "crate::deep_time::chronology_year")]
    pub from: CalendarYear,
    pub state: State,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Wreck {
    pub ship: Ship,
    pub name: String,
    /// The middle of the hull as the game places it (degrees north and east).
    pub anchor: [f64; 2],
    /// How far (m) that is from the real place, if the map's coast made it move.
    #[serde(default)]
    pub moved_m: f64,
    /// The bearing (degrees from north) of its bow.
    pub bow_deg: f64,
    /// How far (degrees) it leans to starboard; to port under 0.
    pub list_deg: f64,
    /// The charted depth (m) of the bed under its middle.
    pub depth_m: f64,
    /// How much deeper (m) its stern lies than its bow (less than 0: how much higher).
    #[serde(default)]
    pub falls_m: f64,
    /// How far (m) round the hull its bed is laid flat.
    #[serde(default = "least_room_m")]
    pub room_m: f64,
    pub length_m: f64,
    pub beam_m: f64,
    /// Its states, oldest first. The first begins with the sinking.
    pub stages: Vec<Stage>,
    /// The year it was raised, or the last of it dug up.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub raised: Option<CalendarYear>,
    /// Where the facts come from, and what is the game's own choice.
    pub source: String,
}

impl Wreck {
    /// The year it sank, or was put there.
    pub fn sank(&self) -> CalendarYear {
        self.stages[0].from
    }

    /// What lies there in `year`, if anything.
    pub fn state_in(&self, year: CalendarYear) -> Option<State> {
        if self.raised.is_some_and(|raised| year >= raised) {
            return None;
        }
        self.stages
            .iter()
            .rev()
            .find(|s| s.from <= year)
            .map(|s| s.state)
    }

    /// Its caption: the name, and when it sank.
    pub fn caption(&self) -> String {
        let sank = self.sank();
        if self.ship.is_art() {
            return format!("{} · placed in {sank}", self.name);
        }
        // No one wrote down when the oldest went under.
        let when = if sank < CalendarYear(1300) {
            "around"
        } else {
            "in"
        };
        format!("{} · sank {when} {sank}", self.name)
    }

    pub fn direction(&self) -> RenderDir {
        geo_to_render(latlon_to_geo(self.anchor[0], self.anchor[1]))
    }

    /// The unit vector toward its bow, in a region's `x` (east) and `z` (south).
    pub fn ahead(&self) -> DVec2 {
        let (east, north) = self.bow_deg.to_radians().sin_cos();
        DVec2::new(east, -north)
    }

    /// The charted height (m over the sea) of the bed `along_m` ahead of its middle.
    pub fn bed_m(&self, along_m: f64) -> f64 {
        -self.depth_m + self.falls_m * along_m / self.length_m
    }
}

#[derive(Deserialize)]
struct Table {
    wrecks: Vec<Wreck>,
}

/// Every wreck, by the year it sank.
pub fn shipped() -> &'static [Wreck] {
    static WRECKS: OnceLock<Vec<Wreck>> = OnceLock::new();
    WRECKS.get_or_init(|| {
        let json = include_str!("../../../../data/landmarks/wrecks.json");
        let table: Table = serde_json::from_str(json).expect("the shipped wrecks");
        table.wrecks
    })
}

/// The wrecks that lie on the bed at `age`.
pub fn lying(age: YearsBp) -> impl Iterator<Item = (&'static Wreck, State)> {
    let year = age.year();
    shipped()
        .iter()
        .filter_map(move |w| Some((w, w.state_in(year)?)))
}

/// It captions within this distance (m) of its middle.
pub const CAPTION_RADIUS_M: f64 = 600.0;

/// The wrecks on the bed at `age` within `radius_m` of `geo`, and how far off each is (m).
pub fn near(
    geo: GeoDir,
    age: YearsBp,
    radius_m: f64,
) -> impl Iterator<Item = (&'static Wreck, f64)> {
    let away_m = move |w: &Wreck| {
        let at = latlon_to_geo(w.anchor[0], w.anchor[1]);
        geo.0.distance(at.0) * EARTH_RADIUS_KM * 1_000.0
    };
    lying(age)
        .map(move |(wreck, _)| (wreck, away_m(wreck)))
        .filter(move |(_, m)| *m < radius_m)
}

/// Where in the region of `spec` the wreck's middle is, if it is there.
pub fn place(wreck: &Wreck, spec: &RegionSpec) -> Option<DVec2> {
    let (x, z) = spec.frame().dir_to_local(wreck.direction())?;
    (x.abs().max(z.abs()) < REGION_SIZE_M * 0.5).then_some(DVec2::new(x, z))
}

/// The ground a wreck covers in a region, where nothing grows from the bed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    middle: DVec2,
    ahead: DVec2,
    half_m: DVec2,
}

impl Footprint {
    pub fn holds(&self, p: DVec2) -> bool {
        let d = p - self.middle;
        let across = DVec2::new(d.dot(self.ahead), d.dot(self.ahead.perp()));
        across.abs().cmplt(self.half_m).all()
    }
}

/// What the region's wrecks cover of its bed.
pub fn footprints(spec: &RegionSpec) -> Vec<Footprint> {
    let covered = lying(spec.snapshot).filter_map(|(wreck, _)| {
        Some(Footprint {
            middle: place(wreck, spec)?,
            ahead: wreck.ahead(),
            half_m: 0.5 * DVec2::new(wreck.length_m, wreck.beam_m) + 1.0,
        })
    });
    covered.collect()
}

/// Room (m) round a hull on its bed, if nothing lies beside it.
fn least_room_m() -> f64 {
    12.0
}

/// How gently a wreck's bed meets the ground round it: so many metres out for each up or down...
const SHOULDER_RUN: f64 = 5.0;
/// ...within these limits (m).
const SHOULDER_M: [f64; 2] = [30.0, 320.0];
/// The most (m) the ground of a sloping bed falls from one of its broad steps to the next, and then
/// from one stretch of its ramp to the next.
const STEP_FALL_M: f64 = 12.0;
const RAMP_FALL_M: f64 = 3.0;

/// The beds of the region's wrecks, each at its charted depth: always there, so that the ground
/// doesn't change when a ship sinks onto it, but a town's only once it is under the sea.
/// `ground_m` is the ground's height without them.
pub fn beds(spec: &RegionSpec, ground_m: impl Fn(DVec2) -> f64) -> Vec<GroundFeature> {
    if spec.snapshot.0 > FINE_RELIEF_MAX_YEARS {
        return Vec::new();
    }
    let year = spec.snapshot.year();
    let here = shipped()
        .iter()
        .filter(|w| w.ship.town().is_none() || w.state_in(year).is_some())
        .filter_map(|w| Some((w, place(w, spec)?)));
    here.flat_map(|(wreck, middle)| bed_of(wreck, middle, &ground_m))
        .collect()
}

/// The bed of `wreck` about `middle`: a broad step or a few that meet the ground gently, and a ramp
/// under the keel if it lies on a slope.
fn bed_of(wreck: &Wreck, middle: DVec2, ground_m: impl Fn(DVec2) -> f64) -> Vec<GroundFeature> {
    let ahead = wreck.ahead();
    let reach_m = wreck.length_m / 2.0 + wreck.room_m;
    let bank = |along_m: f64, half_m: f64, height_m: f64, shoulder_m: f64| GroundFeature {
        centre: (middle + ahead * along_m).as_vec2().to_array(),
        half_span_m: half_m as f32,
        elevation_m: height_m as f32,
        shape: GroundShape::Bank {
            yaw_rad: ahead.to_angle() as f32,
            shoulder_m: shoulder_m as f32,
            half_width_m: (wreck.beam_m + wreck.room_m) as f32,
        },
    };
    // The middles of so many equal stretches from stern to bow, and their half length.
    let stretches = |fall_m: f64| {
        let count = (wreck.falls_m.abs() / fall_m).ceil().max(1.0) as usize;
        let half_m = reach_m / count as f64;
        let along = move |k: usize| (2 * k + 1) as f64 * half_m - reach_m;
        (count, half_m, along)
    };
    let (count, half_m, along) = stretches(STEP_FALL_M);
    // From both ends in to the middle, each laid over the last one's shoulder.
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|k| std::cmp::Reverse((2 * k + 1).abs_diff(count)));
    let steps = order.into_iter().map(|k| {
        let at = middle + ahead * along(k);
        let height_m = wreck.bed_m(along(k));
        let off_m = (ground_m(at) - height_m).abs();
        let shoulder_m = (SHOULDER_RUN * off_m).clamp(SHOULDER_M[0], SHOULDER_M[1]);
        bank(along(k), half_m, height_m, shoulder_m)
    });
    // Each stretch of the ramp is laid at the height of its own stern end, and the next one's
    // shoulder lifts or lowers it to the height of its bow end. The last is a sill before the bow.
    let (count, half_m, along) = stretches(RAMP_FALL_M);
    let ramp = (0..=count).filter(|_| wreck.falls_m != 0.0).map(|k| {
        let from_m = along(k) - half_m;
        let height_m = wreck.bed_m(from_m);
        let half_long_m = if k < count { half_m } else { 1.0 };
        bank(from_m + half_long_m, half_long_m, height_m, 2.0 * half_m)
    });
    steps.chain(ramp).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::dive::MAX_DEPTH_M;
    use crate::region::APRON_SIZE_M;
    use crate::region::grid::{Field, RegionGrid};
    use crate::terrain::blended_height_m;

    fn lying_in(year: i32) -> Vec<Ship> {
        let year = CalendarYear::from_chronology(year).unwrap();
        lying(year.age()).map(|(w, _)| w.ship).collect()
    }

    fn wreck(ship: Ship) -> &'static Wreck {
        shipped().iter().find(|w| w.ship == ship).unwrap()
    }

    #[test]
    fn the_table_is_in_order_and_within_the_nymphs_reach() {
        let all = shipped();
        assert!(all.is_sorted_by_key(Wreck::sank));
        for w in all {
            assert!(w.stages.is_sorted_by_key(|s| s.from), "{}", w.name);
            assert!(w.raised.is_none_or(|r| r > w.sank()), "{}", w.name);
            assert!((4.0..MAX_DEPTH_M + 1.0).contains(&w.depth_m), "{}", w.name);
            assert!(w.beam_m < w.length_m, "{}", w.name);
            assert!(w.ship.town().is_none() || !w.ship.is_art(), "{}", w.name);
            if w.ship.town().is_none() && !w.ship.is_art() {
                // Those that stand upright are wider than the water is deep.
                let upright = w.list_deg.abs() < 30.0;
                assert!(upright || w.beam_m < w.depth_m + 12.0, "{}", w.name);
            }
            // Laid on the bed, no hull stands out of the water.
            assert!(-w.bed_m(w.length_m / 2.0) >= 4.0, "{}", w.name);
            assert!(-w.bed_m(-w.length_m / 2.0) >= 4.0, "{}", w.name);
            assert!(!w.source.is_empty());
        }
        let ships: std::collections::HashSet<_> = all.iter().map(|w| w.ship).collect();
        assert_eq!(ships.len(), all.len());
    }

    #[test]
    fn a_wreck_lies_from_its_sinking_till_it_is_raised() {
        use Ship::*;
        assert_eq!(lying_in(-3500), []);
        assert_eq!(lying_in(-1200), [Uluburun]);
        assert_eq!(
            lying_in(1655),
            [
                Uluburun,
                Antikythera,
                Canopus,
                ThonisHeracleion,
                NanhaiOne,
                MaryRose,
                Atocha,
                Vasa,
                Batavia
            ]
        );
        assert_eq!(
            lying_in(2026),
            [
                Antikythera,
                Canopus,
                ThonisHeracleion,
                Atocha,
                Batavia,
                QueenAnnesRevenge,
                Rhone,
                Carnatic,
                Yongala,
                EmpressOfIreland,
                Karlsruhe,
                Thistlegorm,
                Arizona,
                PresidentCoolidge,
                FujikawaMaru,
                ChristOfTheAbyss,
                Liberty,
                ChristOfKeyLargo,
                Zenobia,
                CedarPride,
                SpiegelGrove,
                MusaNizuc,
                MusaManchones,
                ChristOfMolinere,
                OceanAtlas
            ]
        );
        assert!(!lying_in(1950).contains(&ChristOfTheAbyss));
        assert!(lying_in(1974).contains(&ChristOfTheAbyss));
        assert!(!lying_in(1991).contains(&MusaNizuc));
        let state = |ship, year| wreck(ship).state_in(CalendarYear::from_chronology(year).unwrap());
        assert_eq!(state(MaryRose, 1544), None);
        assert_eq!(state(MaryRose, 1600), Some(State::Whole));
        assert_eq!(state(MaryRose, 1776), Some(State::Broken));
        assert_eq!(state(MaryRose, 1982), None);
        assert_eq!(state(QueenAnnesRevenge, 2026), Some(State::Mound));
        assert_eq!(state(Batavia, 1929), Some(State::Mound));
        assert_eq!(state(Batavia, 2026), Some(State::Dug));
        // It lay on the beach for twenty years before it was a wreck to dive to.
        assert_eq!(state(Liberty, 1950), None);
        assert_eq!(state(Karlsruhe, 1929), Some(State::Whole));
        assert_eq!(state(Karlsruhe, 1991), Some(State::Broken));
    }

    /// Along its keel each wreck's bed is at its charted depth, whatever the map has there.
    #[test]
    fn the_beds_are_at_their_charted_depths() {
        for map_m in [-250.0, -6.0] {
            for w in shipped() {
                let field = |size| Field::dry(3, size, vec![map_m; 9], vec![[0; 4]; 9]);
                let mut grid = RegionGrid {
                    spec: RegionSpec::new(w.direction(), YearsBp(0.0), 1),
                    inner: field(REGION_SIZE_M),
                    apron: field(APRON_SIZE_M),
                    boulders: Vec::new(),
                };
                let beds = beds(&grid.spec, |_| f64::from(map_m));
                grid.inner.ground_features_mut().extend(beds);
                let middle = place(w, &grid.spec).unwrap();
                for k in -5..=5 {
                    let along_m = 0.1 * f64::from(k) * w.length_m;
                    let at = middle + w.ahead() * along_m;
                    let off = f64::from(blended_height_m(&grid, at.x, at.y)) - w.bed_m(along_m);
                    assert!(off.abs() < 1.3, "{} {along_m} m along: {off} m out", w.name);
                }
                let far = middle + w.ahead().perp() * 1_500.0;
                assert_eq!(blended_height_m(&grid, far.x, far.y), map_m, "{}", w.name);
            }
        }
        let old = RegionSpec::new(wreck(Ship::Rhone).direction(), YearsBp(50_000.0), 1);
        assert_eq!(beds(&old, |_| -20.0), []);
    }

    #[test]
    fn a_sunken_town_is_a_landmark_till_the_sea_takes_it_and_its_bed_is_laid_then() {
        use crate::landmarks::table;
        for w in shipped() {
            let Some(town) = w.ship.town() else {
                continue;
            };
            let entries = &table::shipped().entries;
            let entry = entries.iter().find(|e| e.id == town).expect("a landmark");
            assert_eq!(entry.name, w.name);
            let last = entry.stages.last().unwrap();
            assert!(!last.state.has_footprint(), "{town} still stands");
            assert_eq!(last.from, w.sank(), "{town}");
            let beds_in = |year: CalendarYear| {
                let spec = RegionSpec::new(w.direction(), year.age(), 1);
                let middle = place(w, &spec).unwrap().as_vec2().to_array();
                let beds = beds(&spec, |_| 1.0);
                beds.iter().filter(|b| b.centre == middle).count()
            };
            let before = CalendarYear(w.sank().0 - 1);
            assert_eq!([before, w.sank()].map(beds_in), [0, 1], "{town}");
        }
    }

    #[test]
    fn a_footprint_runs_along_the_hull() {
        let empress = wreck(Ship::EmpressOfIreland);
        let spec = |year| {
            let year = CalendarYear::from_chronology(year).unwrap();
            RegionSpec::new(empress.direction(), year.age(), 1)
        };
        assert_eq!(footprints(&spec(1900)), []);
        let under = footprints(&spec(1929))[0];
        let ahead = empress.ahead();
        assert!(under.holds(ahead * 80.0) && under.holds(ahead.perp() * 9.0));
        assert!(!under.holds(ahead * 95.0) && !under.holds(ahead.perp() * 20.0));
    }

    #[test]
    fn a_bow_that_heads_west_of_north_points_to_minus_x_and_minus_z() {
        let ahead = wreck(Ship::PresidentCoolidge).ahead();
        assert!(ahead.x < -0.4 && ahead.y < -0.8, "{ahead}");
    }
}
