//! Machines at work on the fields, and what the harvest leaves lying there (Tony, 2026-12-28:
//! "Can we add tractors and combine harvestors to modern farms?", "We should add bales of straw
//! and such lying around too.").
//!
//! - **What is there when** ([`practice`]): the tractors and combine harvesters of a place and
//!   date, the bales, stooks or cocks its straw and hay lie in: `data/ecology/farm_machines.json`.
//! - **Which fields** ([`Practice::on_crop`], [`Practice::on_pasture`]): a field's own hash
//!   decides. Of the ripe ones some are cut, with straw lying on them, and in a few a combine is
//!   at work; on a few of the tilled ones a tractor is. Farms' own fields are worked much more
//!   often than the parcels out in the country, so that the fly meets a machine at most farms
//!   and one or two a square kilometre elsewhere.
//! - **Where they drive** ([`rounds`]) and **where the bales lie** ([`bales`]).
//!
//! All of it is a function of the field's key, so the crop rows (`timefly_plants`) and the
//! machines (`timefly_settlement_scene`) agree about each field without asking one another.
pub mod bales;
pub mod fields;
pub mod rounds;

use crate::deep_time::YearsBp;
use crate::landuse::crops::Crop;
use crate::landuse::parcels::unit_hash;
use crate::ranges::{Area, any};
use serde::Deserialize;
use std::sync::LazyLock;

/// A tractor, by its day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Tractor {
    /// Bare steel wheels with lugs, and a seat in the open (the 1920s and 1930s).
    Steel,
    /// Rubber tires, still in the open.
    Open,
    /// A square cab (the 1970s on).
    Cab,
    /// A rounded cab, all glass, and big front wheels.
    Modern,
}

/// A combine harvester, by its day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Combine {
    /// The driver stands on a platform in the open.
    Open,
    Cab,
    Large,
    /// A small one on tracks, for rice.
    Paddy,
}

/// What a harvest leaves on the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Left {
    /// Sheaves stood up against one another to dry.
    Stook,
    /// Cut corn stood up in a tall bundle.
    Shock,
    /// Hay heaped by hand.
    Haycock,
    /// Bales one person can lift.
    Small,
    Round,
    /// Square bales as long as a person is tall, and longer.
    Big,
    /// Round bales of grass wrapped in plastic.
    Wrapped,
}

impl Left {
    pub const ALL: [Left; 7] = [
        Left::Stook,
        Left::Shock,
        Left::Haycock,
        Left::Small,
        Left::Round,
        Left::Big,
        Left::Wrapped,
    ];
}

/// Whose field it is: a parcel of the open country, or one of the fields round a farm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Holding {
    Parcel,
    Farm,
}

/// What goes on in a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Work {
    /// The crop stands, or the soil lies tilled.
    None,
    /// A tractor pulls a harrow or a plough up and down.
    Tillage(Tractor),
    /// A combine cuts the crop, leaving straw behind it if this holds.
    Harvest(Combine, bool),
    /// Cut, or mown.
    Cut(Left),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(rename = "about")]
    _about: String,
    machines: Vec<MachineRow>,
    paddy_combines: Vec<Area>,
    straw: Vec<LeftRow>,
    hay: Vec<LeftRow>,
    corn_shocks: Vec<Area>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MachineRow {
    region: String,
    #[serde(default = "one")]
    common: f32,
    #[serde(default)]
    tractors: Vec<Tractor>,
    #[serde(default)]
    combines: Vec<Combine>,
    areas: Vec<Area>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LeftRow {
    region: String,
    left: Vec<Left>,
    areas: Vec<Area>,
}

fn one() -> f32 {
    1.0
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    const NAME: &str = "data/ecology/farm_machines.json";
    let table: Table = serde_json::from_str(include_str!(
        "../../../../../data/ecology/farm_machines.json"
    ))
    .unwrap_or_else(|e| panic!("{NAME}: {e}"));
    let rows = (table.machines.iter().map(|r| (r.region.as_str(), &r.areas)))
        .chain((table.straw.iter().chain(&table.hay)).map(|r| (r.region.as_str(), &r.areas)))
        .chain([
            ("paddy_combines", &table.paddy_combines),
            ("corn_shocks", &table.corn_shocks),
        ]);
    for (region, areas) in rows {
        if let Some(e) = areas.iter().find_map(|a| a.check().err()) {
            panic!("{NAME}, {region}: {e}");
        }
    }
    table
});

/// How the fields of a place and date are worked.
#[derive(Clone, Copy, Debug, Default)]
pub struct Practice {
    /// Scales how many fields have a machine on them.
    common: f32,
    tractors: &'static [Tractor],
    combines: &'static [Combine],
    /// Whether small combines cut the rice.
    paddy: bool,
    straw: &'static [Left],
    hay: &'static [Left],
    /// Whether cut corn stands in shocks.
    shocks: bool,
}

/// The hash seeds of what goes on in a field, and of which kind of machine or bale it has.
const SEED_WORK: u32 = 0xfa_9301;
const SEED_KIND: u32 = 0xfa_9302;
const SEED_LEFT: u32 = 0xfa_9303;
const SEED_HAY: u32 = 0xfa_9304;
/// The seed and the shares of the paint's tilled soil and ripe crops (`terrain.wesl`).
const SEED_GROWTH: u32 = 0x51a7e9;
const TILLED: f32 = 0.33;
const RIPE: f32 = 0.66;
/// The shares of a parcel's and of a farm's fields: of the tilled ones those with a tractor, and
/// of the ripe ones those with a combine, and those cut.
const TRACTORS: [f32; 2] = [0.045, 0.5];
const COMBINES: [f32; 2] = [0.035, 0.3];
const CUT: [f32; 2] = [0.4, 0.45];
/// The share of the pasture parcels that are mown for hay.
const MOWN: f32 = 0.09;

/// How the fields at a present-day `lat`, `lon` (degrees) are worked at `age`; `None` where
/// there is neither a machine nor a bale to see.
pub fn practice(age: YearsBp, lat: f64, lon: f64) -> Option<Practice> {
    let table = &*TABLE;
    let machines = table.machines.iter().find(|r| any(&r.areas, age, lat, lon));
    let left = |rows: &'static [LeftRow]| -> &'static [Left] {
        rows.iter()
            .find(|r| any(&r.areas, age, lat, lon))
            .map_or(&[], |r| &r.left)
    };
    let practice = Practice {
        common: machines.map_or(0., |r| r.common),
        tractors: machines.map_or(&[], |r| &r.tractors),
        combines: machines.map_or(&[], |r| &r.combines),
        paddy: any(&table.paddy_combines, age, lat, lon),
        straw: left(&table.straw),
        hay: left(&table.hay),
        shocks: any(&table.corn_shocks, age, lat, lon),
    };
    let nothing = practice.tractors.is_empty()
        && practice.combines.is_empty()
        && practice.straw.is_empty()
        && practice.hay.is_empty()
        && !practice.paddy
        && !practice.shocks;
    (!nothing).then_some(practice)
}

fn pick<T: Copy>(kinds: &[T], key: [i32; 2], seed: u32) -> Option<T> {
    kinds
        .get((unit_hash(key, seed) * kinds.len() as f32) as usize)
        .copied()
}

impl Practice {
    /// What goes on in the crop field of this `key`, sown with `crop`.
    pub fn on_crop(&self, key: [i32; 2], crop: Crop, holding: Holding) -> Work {
        if crop == Crop::Orchard {
            return Work::None;
        }
        let growth = unit_hash(key, SEED_GROWTH);
        let roll = unit_hash(key, SEED_WORK);
        let of = usize::from(holding == Holding::Farm);
        if growth < TILLED {
            let tractor = pick(self.tractors, key, SEED_KIND);
            return match tractor {
                Some(tractor) if roll < TRACTORS[of] * self.common => Work::Tillage(tractor),
                _ => Work::None,
            };
        }
        // Flowers show in bloom, weeks before sunflowers are cut; the others are picked by hand.
        if growth < RIPE || crop.blooms() {
            return Work::None;
        }
        let left = match crop {
            Crop::Wheat => pick(self.straw, key, SEED_LEFT),
            Crop::Corn => self.shocks.then_some(Left::Shock),
            _ => None,
        };
        let combine = match crop {
            Crop::Rice => self.paddy.then_some(Combine::Paddy),
            _ => pick(self.combines, key, SEED_KIND),
        };
        let cutting = COMBINES[of] * self.common;
        match (combine, left) {
            (Some(combine), _) if roll < cutting => {
                Work::Harvest(combine, crop == Crop::Wheat && left.is_some())
            }
            (_, Some(left)) if (COMBINES[of]..COMBINES[of] + CUT[of]).contains(&roll) => {
                Work::Cut(left)
            }
            _ => Work::None,
        }
    }

    /// What goes on in the pasture parcel of this `key`.
    pub fn on_pasture(&self, key: [i32; 2]) -> Work {
        if unit_hash(key, SEED_HAY) >= MOWN {
            return Work::None;
        }
        pick(self.hay, key, SEED_LEFT).map_or(Work::None, Work::Cut)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearCe;

    fn at(lat: f64, lon: f64, year: i32) -> Practice {
        practice(YearsBp::of_year(year), lat, lon).unwrap_or_default()
    }

    const IOWA: (f64, f64) = (42., -93.5);
    const EAST_ANGLIA: (f64, f64) = (52.4, 0.8);
    const BEAUCE: (f64, f64) = (48.2, 1.6);
    const PUNJAB: (f64, f64) = (30.8, 75.8);

    #[test]
    fn every_row_offers_something_and_is_checked() {
        for row in &TABLE.machines {
            assert!((0. ..=1.).contains(&row.common), "{}", row.region);
            assert!(
                row.common == 0. || !row.tractors.is_empty(),
                "{}",
                row.region
            );
            assert!(!row.combines.contains(&Combine::Paddy), "{}", row.region);
        }
        for row in TABLE.straw.iter().chain(&TABLE.hay) {
            assert!(!row.left.is_empty(), "{}", row.region);
        }
    }

    #[test]
    fn machines_come_with_their_day() {
        let (lat, lon) = IOWA;
        assert!(at(lat, lon, 1900).tractors.is_empty());
        let steel = at(lat, lon, 1929);
        assert_eq!(steel.tractors, [Tractor::Steel]);
        assert!(steel.combines.is_empty());
        let open = at(lat, lon, 1950);
        assert_eq!(
            (open.tractors, open.combines),
            (&[Tractor::Open][..], &[Combine::Open][..])
        );
        assert!(at(lat, lon, 1991).combines.contains(&Combine::Cab));
        assert!(at(lat, lon, 2026).tractors.contains(&Tractor::Modern));

        let (lat, lon) = BEAUCE;
        assert!(at(lat, lon, 1950).tractors.is_empty());
        assert!(!at(lat, lon, 1974).combines.is_empty());
        let (lat, lon) = PUNJAB;
        assert!(at(lat, lon, 1950).tractors.is_empty());
        assert_eq!(at(lat, lon, 1974).tractors, [Tractor::Open]);
        assert!(at(lat, lon, 1974).combines.is_empty());
        assert!(!at(lat, lon, 2026).combines.is_empty());
    }

    #[test]
    fn borders_fall_between_their_countries() {
        // Sonora and Texas, Tijuana's side and California's.
        assert!(at(27.4, -109.9, 1950).tractors.is_empty());
        assert!(!at(31.5, -100.5, 1950).tractors.is_empty());
        assert!(!at(33.1, -115.5, 1950).tractors.is_empty());
        // Britain had combines before France did.
        let (lat, lon) = EAST_ANGLIA;
        assert!(!at(lat, lon, 1950).combines.is_empty());
        assert!(at(50.5, 2.5, 1950).combines.is_empty());
    }

    #[test]
    fn bales_change_shape_with_the_balers() {
        let (lat, lon) = EAST_ANGLIA;
        assert_eq!(at(lat, lon, 1857).straw, [Left::Stook]);
        assert_eq!(at(lat, lon, 1950).straw, [Left::Small]);
        assert!(at(lat, lon, 1991).straw.contains(&Left::Round));
        assert!(at(lat, lon, 1974).hay == [Left::Small]);
        assert!(at(lat, lon, 1991).hay.contains(&Left::Wrapped));
        assert!(practice(YearsBp::of_year(-3000), lat, lon).is_none());
        assert!(at(IOWA.0, IOWA.1, 1929).shocks);
        assert!(!at(IOWA.0, IOWA.1, 1974).shocks);
        // Nothing round or wrapped was made by machine before its machine.
        for row in TABLE.straw.iter().chain(&TABLE.hay) {
            let first = |kind| match kind {
                Left::Small => 1940.,
                Left::Round => 1972.,
                Left::Big => 1978.,
                Left::Wrapped => 1985.,
                _ => f64::NEG_INFINITY,
            };
            for (kind, area) in row
                .left
                .iter()
                .flat_map(|k| row.areas.iter().map(move |a| (k, a)))
            {
                let since = area.since_ce.expect("dated");
                assert!(
                    since >= YearCe(first(*kind)),
                    "{}: {kind:?} in {since}",
                    row.region
                );
            }
        }
    }

    #[test]
    fn rice_has_its_own_small_combine_and_leaves_no_bales() {
        let kansai = at(34.9, 136., 2026);
        let mut seen = 0;
        for i in 0..4_000 {
            match kansai.on_crop([i, 7], Crop::Rice, Holding::Farm) {
                Work::Harvest(kind, straw) => {
                    assert!(kind == Combine::Paddy && !straw);
                    seen += 1;
                }
                work => assert!(matches!(work, Work::None | Work::Tillage(_)), "{work:?}"),
            }
        }
        assert!(seen > 100, "{seen}");
    }

    #[test]
    fn the_fields_shares_follow_the_holding() {
        let iowa = at(IOWA.0, IOWA.1, 2026);
        for (holding, of) in [(Holding::Parcel, 0), (Holding::Farm, 1)] {
            let (mut tilled, mut tractors) = (0., 0.);
            let (mut ripe, mut combines, mut cut) = (0., 0., 0.);
            for i in 0..200 {
                for j in 0..200 {
                    let growth = unit_hash([i, j], SEED_GROWTH);
                    let work = iowa.on_crop([i, j], Crop::Wheat, holding);
                    let sunflowers = iowa.on_crop([i, j], Crop::Sunflower, holding);
                    assert!(
                        matches!(sunflowers, Work::None | Work::Tillage(_)),
                        "sunflowers in bloom are not cut"
                    );
                    if growth < TILLED {
                        tilled += 1.;
                        tractors += f32::from(matches!(work, Work::Tillage(_)));
                    } else if growth >= RIPE {
                        ripe += 1.;
                        combines += f32::from(matches!(work, Work::Harvest(_, true)));
                        cut += f32::from(matches!(work, Work::Cut(_)));
                    } else {
                        assert_eq!(work, Work::None, "a young crop is left alone");
                    }
                }
            }
            for (got, want) in [
                (tractors / tilled, TRACTORS[of]),
                (combines / ripe, COMBINES[of]),
                (cut / ripe, CUT[of]),
            ] {
                assert!((got - want).abs() < 0.02, "{holding:?}: {got}, not {want}");
            }
        }
    }

    #[test]
    fn some_meadows_are_mown_for_hay() {
        let vermont = at(44., -73., 1929);
        let mown = (0..10_000)
            .filter(|i| vermont.on_pasture([*i, 3]) == Work::Cut(Left::Haycock))
            .count();
        assert!((700..1_100).contains(&mown), "{mown}");
        // The steppe's grazing is not cut.
        assert_eq!(at(47., 105., 1950).on_pasture([1, 1]), Work::None);
    }
}
