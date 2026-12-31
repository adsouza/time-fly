//! Wind turbines and windmills (Tony, 2026-12-29: "Let's add windmills, both the modern kind
//! used on wind farms and the traditional ones used to mill grain, to the game.").
//!
//! - **What really stands or stood** ([`standing_in`]): `data/industry/wind.bin`, baked by
//!   `tools/bakers/bake_wind.py`. Every turbine that OpenStreetMap and the national registers
//!   map today, the wind farms of 1991, and the windmills that Wikidata and OpenStreetMap know.
//! - **What a village had** ([`villages`]): `data/industry/windmills.json` says where and when
//!   grain was ground by the wind, and by which kind of mill.
//! - **What pumped water out in the country** ([`pumps`]): `data/industry/wind_pumps.json`.
//!
//! The settlement tiles (`timefly_settlement::wind`) put both on the ground.
pub mod pumps;
pub mod villages;

use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::frame::FrameBasis;
use crate::table_read::{Fault, ReadError, packed_rows};
use bevy_math::DVec2;
use std::sync::OnceLock;

const MAGIC: &str = "TFWD";
const ROW_BYTES: usize = 15;
/// The rows are filed under squares of this many hundred-thousandths of a degree.
const CELL_E5: i32 = 25_000;
const CELLS_ROUND: i32 = 36_000_000 / CELL_E5;
/// A turbine of no known date stands from this year on, and a windmill and a pump of none from
/// the others.
const TURBINES_FROM_CE: CalendarYear = CalendarYear(2010);
const MILLS_FROM_CE: CalendarYear = CalendarYear(1820);
const PUMPS_FROM_CE: CalendarYear = CalendarYear(1920);
const DEGREE_M: f64 = 111_195.0;

/// A kind of traditional windmill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub enum Mill {
    /// The whole wooden body turns on a post to face the wind.
    Post,
    /// A thatched or boarded tower of eight sides on a brick base, with a cap that turns.
    Smock,
    /// A tall round tower of brick, tarred or bare, with a cap that turns.
    Tower,
    /// A short round tower of whitewashed stone, with a cone of a roof and four lattice sails.
    Stone,
    /// The same with a ring of three-cornered cloth sails, as round the Aegean and in Portugal.
    Cloth,
    /// Upright vanes that spin between mud walls, over the millstones.
    Panemone,
    /// Pumps water from a borehole: a wheel of many steel blades on a lattice tower.
    FarmPump,
    /// An older one, of wooden slats on a wooden tower.
    WoodPump,
    /// A small one with white cloth sails, as on the Lasithi plateau.
    SailPump,
}

impl Mill {
    pub const ALL: [Mill; 9] = [
        Mill::Post,
        Mill::Smock,
        Mill::Tower,
        Mill::Stone,
        Mill::Cloth,
        Mill::Panemone,
        Mill::FarmPump,
        Mill::WoodPump,
        Mill::SailPump,
    ];

    /// Whether it is one of the small ones that only pump water.
    pub fn pumps(self) -> bool {
        matches!(self, Mill::FarmPump | Mill::WoodPump | Mill::SailPump)
    }
}

/// What turns in the wind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub enum Engine {
    /// Makes electricity, on a tube of a tower.
    Turbine,
    /// A small one of the 1980s, on a lattice tower.
    Lattice,
    Mill(Mill),
}

/// A turbine or a windmill at its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    /// Region-local `(x, z)` (m).
    pub at: DVec2,
    pub engine: Engine,
    /// A turbine's hub height and rotor diameter (m); 0 for a windmill.
    pub hub_m: f32,
    pub rotor_m: f32,
    pub seed: u32,
}

/// What the table says of a row's kind. `Any` is a windmill of a kind nobody recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Turbine,
    Lattice,
    Any,
    Mill(Mill),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    lat: i32,
    lon: i32,
    kind: Kind,
    hub_m: u8,
    rotor_m: u8,
    from: u16,
    until: u16,
}

impl Row {
    fn read(b: &[u8; ROW_BYTES]) -> Result<Row, Fault> {
        let long = |k: usize| i32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
        let short = |k: usize| u16::from_le_bytes([b[k], b[k + 1]]);
        let kind = match b[8] {
            0 => Kind::Turbine,
            1 => Kind::Lattice,
            2 => Kind::Any,
            3 => Kind::Mill(Mill::Post),
            4 => Kind::Mill(Mill::Smock),
            5 => Kind::Mill(Mill::Tower),
            6 => Kind::Mill(Mill::Panemone),
            7 => Kind::Mill(Mill::Stone),
            8 => Kind::Mill(Mill::Cloth),
            9 => Kind::Mill(Mill::FarmPump),
            10 => Kind::Mill(Mill::SailPump),
            k => return Err(Fault::rule(format!("kind {k}"))),
        };
        let row = Row {
            lat: long(0),
            lon: long(4),
            kind,
            hub_m: b[9],
            rotor_m: b[10],
            from: short(11),
            until: short(13),
        };
        if row.lat.abs() > 9_000_000 || row.lon.abs() > 18_000_000 {
            return Err(Fault::rule(format!("place {}, {}", row.lat, row.lon)));
        }
        let turbine = matches!(kind, Kind::Turbine | Kind::Lattice);
        if turbine && f32::from(row.hub_m) <= f32::from(row.rotor_m) / 2. {
            return Err(Fault::rule("a rotor that strikes the ground"));
        }
        if row.until != 0 && row.until <= row.from {
            return Err(Fault::rule("gone before it was built"));
        }
        Ok(row)
    }

    fn cell(&self) -> (i32, i32) {
        cell(self.lat, self.lon)
    }

    fn stands(&self, year: CalendarYear) -> bool {
        let from = match (self.from, self.kind) {
            (0, Kind::Turbine | Kind::Lattice) => TURBINES_FROM_CE,
            (0, Kind::Mill(mill)) if mill.pumps() => PUMPS_FROM_CE,
            (0, _) => MILLS_FROM_CE,
            (from, _) => CalendarYear(from.into()),
        };
        let year = year.get();
        year >= from && (self.until == 0 || year < i32::from(self.until))
    }

    fn degrees(&self) -> (f64, f64) {
        (f64::from(self.lat) * 1e-5, f64::from(self.lon) * 1e-5)
    }

    fn engine(&self, year: CalendarYear, seed: u32) -> Engine {
        match self.kind {
            Kind::Turbine => Engine::Turbine,
            Kind::Lattice => Engine::Lattice,
            Kind::Mill(mill) => Engine::Mill(mill),
            Kind::Any => {
                let (lat, lon) = self.degrees();
                Engine::Mill(villages::kind_at(year, lat, lon, seed))
            }
        }
    }
}

fn cell(lat: i32, lon: i32) -> (i32, i32) {
    let col = (lon + 18_000_000).div_euclid(CELL_E5);
    (
        (lat + 9_000_000).div_euclid(CELL_E5),
        col.rem_euclid(CELLS_ROUND),
    )
}

/// The rows of a `TFWD` table, which are sorted by their cell.
fn parse(bytes: &[u8]) -> Result<Vec<Row>, ReadError> {
    let rows = packed_rows::<ROW_BYTES>(bytes, MAGIC)?;
    let read = |(k, b): (usize, &[u8; ROW_BYTES])| Row::read(b).map_err(|e| e.at(k));
    let rows: Vec<Row> = rows
        .iter()
        .enumerate()
        .map(read)
        .collect::<Result<_, _>>()?;
    if !rows.is_sorted_by_key(Row::cell) {
        return Err(Fault::Order("the rows (cell)").into());
    }
    Ok(rows)
}

fn shipped() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| {
        parse(crate::packed::packed_bytes!("industry/wind.bin")).expect("the shipped wind table")
    })
}

/// The turbines and windmills that stand at `age` in the square from `lo` to `hi` (region-local
/// m, in the region of `basis`).
pub fn standing_in(basis: &FrameBasis, age: YearsBp, lo: DVec2, hi: DVec2) -> Vec<Standing> {
    let year = age.year();
    // No windmill of the table is older.
    if year.get() < 1000 {
        return Vec::new();
    }
    standing(shipped(), basis, year, lo, hi)
}

fn standing(
    rows: &[Row],
    basis: &FrameBasis,
    year: CalendarYear,
    lo: DVec2,
    hi: DVec2,
) -> Vec<Standing> {
    let middle = (lo + hi) / 2.;
    let reach = (hi - lo).length() / 2.;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(middle.x, middle.y)));
    let e5 = |degrees: f64| (degrees * 1e5) as i32;
    let up = reach / DEGREE_M;
    let across = up / lat.to_radians().cos().max(0.01);
    let (south, _) = cell(e5((lat - up).max(-90.)), 0);
    let (north, _) = cell(e5((lat + up).min(89.99)), 0);
    let west = (e5(lon - across) + 18_000_000).div_euclid(CELL_E5);
    let east = (e5(lon + across) + 18_000_000).div_euclid(CELL_E5);
    let mut out = Vec::new();
    for row in south..=north {
        for col in west..=east.min(west + CELLS_ROUND - 1) {
            let key = (row, col.rem_euclid(CELLS_ROUND));
            let first = rows.partition_point(|r| r.cell() < key);
            let filed = rows[first..].iter().take_while(|r| r.cell() == key);
            out.extend(filed.filter(|r| r.stands(year)).filter_map(|r| {
                let (lat, lon) = r.degrees();
                let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
                let at = DVec2::new(x, z);
                let seed = crate::region::noise::hash3([r.lat, r.lon, 0], 0x0077_494e);
                (at.cmpge(lo).all() && at.cmplt(hi).all()).then(|| Standing {
                    at,
                    engine: r.engine(year, seed),
                    hub_m: r.hub_m.into(),
                    rotor_m: r.rotor_m.into(),
                    seed,
                })
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;

    fn about(lat: f64, lon: f64, year: i32, reach: f64) -> Vec<Standing> {
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let basis = RegionFrame { center: centre }.basis();
        let age = YearsBp::of_year(year);
        standing_in(&basis, age, DVec2::splat(-reach), DVec2::splat(reach))
    }

    fn turbines(all: &[Standing]) -> usize {
        let of = |s: &&Standing| !matches!(s.engine, Engine::Mill(_));
        all.iter().filter(of).count()
    }

    #[test]
    fn the_shipped_table_reads() {
        assert!(shipped().len() > 450_000);
        let mills = shipped().iter().filter(|r| r.hub_m == 0).count();
        assert!(mills > 4_000, "{mills}");
    }

    #[test]
    fn californias_farms_stood_by_1991_and_have_grown() {
        // Altamont Pass, San Gorgonio Pass.
        for (lat, lon) in [(37.73, -121.65), (33.92, -116.6)] {
            assert_eq!(turbines(&about(lat, lon, 1974, 10_000.)), 0);
            let then = about(lat, lon, 1991, 10_000.);
            assert!(turbines(&then) > 500, "{}", then.len());
            assert!(then.iter().any(|t| t.engine == Engine::Lattice));
            assert!(then.iter().all(|t| t.rotor_m <= 40.));
            let now = about(lat, lon, 2026, 10_000.);
            let largest = |all: &[Standing]| all.iter().map(|t| t.rotor_m).fold(0., f32::max);
            assert!(largest(&now) > 80. && turbines(&now) > 50);
        }
    }

    #[test]
    fn the_great_farms_of_today_are_there() {
        // Gansu, Hornsea in the North Sea, the Changhua coast of Taiwan.
        for (lat, lon, least) in [(40.62, 96.9, 500), (53.89, 1.79, 100), (23.95, 120.2, 40)] {
            let there = turbines(&about(lat, lon, 2026, 15_000.));
            assert!(there >= least, "{lat} {lon}: {there}");
            assert_eq!(about(lat, lon, 1991, 15_000.), []);
        }
    }

    #[test]
    fn kinderdijks_mills_keep_their_dates() {
        let smocks = |year| {
            let there = about(51.883, 4.638, year, 1_500.).into_iter();
            there
                .filter(|m| matches!(m.engine, Engine::Mill(_)))
                .count()
        };
        assert!(smocks(2026) >= 17, "{}", smocks(2026));
        // Most were built in 1738 and 1740.
        assert!(smocks(1776) >= 12, "{}", smocks(1776));
        assert!(smocks(1600) < 6, "{}", smocks(1600));
    }

    #[test]
    fn a_square_across_the_date_line_is_whole() {
        let at = |lon: i32| Row {
            lat: 100_000,
            lon,
            kind: Kind::Turbine,
            hub_m: 80,
            rotor_m: 90,
            from: 0,
            until: 0,
        };
        let mut rows = [at(17_999_000), at(-17_999_000), at(17_000_000)];
        rows.sort_by_key(Row::cell);
        let centre = geo_to_render(latlon_to_geo(1., 180.));
        let basis = RegionFrame { center: centre }.basis();
        let reach = DVec2::splat(5_000.);
        assert_eq!(
            standing(&rows, &basis, CalendarYear::PRESENT, -reach, reach).len(),
            2
        );
    }

    #[test]
    fn a_broken_row_is_refused() {
        let row = |kind: u8, hub: u8, rotor: u8, from: u16, until: u16| {
            let mut b = [0; ROW_BYTES];
            (b[8], b[9], b[10]) = (kind, hub, rotor);
            b[11..13].copy_from_slice(&from.to_le_bytes());
            b[13..].copy_from_slice(&until.to_le_bytes());
            Row::read(&b)
        };
        assert!(row(0, 80, 90, 0, 0).is_ok());
        assert!(row(11, 80, 90, 0, 0).is_err());
        assert!(row(0, 40, 90, 0, 0).is_err());
        assert!(row(3, 0, 0, 1800, 1700).is_err());
    }
}
