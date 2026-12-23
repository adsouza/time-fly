//! Where the sea is at every stop, for a nymph that travels through time in it (nymph mode): the
//! sea is one water, so it comes out at the nearest place the sea covers then. That needs to be
//! known before the other year's region is built, and only roughly: the region settles on the
//! water itself. So the table ([`SeaMap`], `data/hydrology/open_sea.bin`) only tells which
//! degree squares hold any sea.
//!
//! The `same_water` example (`crates/timefly/examples/same_water.rs`) bakes it.

use std::sync::OnceLock;

use super::EraHydrology;
use super::same_water::{Bytes, put};
use crate::deep_time::YearsBp;
use crate::geo::{
    EARTH_RADIUS_KM, RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo,
};
use crate::table_read::{Fault, ReadError};

const COLS: usize = 360;
const ROWS: usize = 180;
/// Each square is looked at in this many places a side.
const SAMPLES: usize = 4;
/// A region round the nymph's own place holds sea near enough (km) if a square that does has its
/// middle within this: a region reaches 150 km from its centre, and a square's corners lie 80 km
/// from its middle.
const IN_REGION_KM: f64 = 90.0;

const MAGIC: &[u8; 8] = b"TFSEA001";

/// The squares that hold sea at one stop.
#[derive(Clone, Debug, PartialEq)]
struct Sea {
    age: YearsBp,
    /// By row from the south pole, then by column from 180° W.
    wet: Vec<bool>,
}

/// The squares that hold sea at every stop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeaMap(Vec<Sea>);

/// The middle of square `k`, or the place `(x, y)` of the way across it from its south-west
/// corner.
fn place(k: usize, (x, y): (f64, f64)) -> RenderDir {
    let (row, col) = (k / COLS, k % COLS);
    geo_to_render(latlon_to_geo(row as f64 + y - 90.0, col as f64 + x - 180.0))
}

impl SeaMap {
    /// Adds the sea of a stop's rivers' pass.
    pub fn add(&mut self, hydro: &EraHydrology) {
        self.gather(hydro.age, |dir| hydro.is_ocean(hydro.lattice.nearest(dir)));
    }

    fn gather(&mut self, age: YearsBp, is_sea: impl Fn(RenderDir) -> bool) {
        let at = |i: usize| (i as f64 + 0.5) / SAMPLES as f64;
        let holds_sea = |k| {
            (0..SAMPLES * SAMPLES).any(|i| is_sea(place(k, (at(i % SAMPLES), at(i / SAMPLES)))))
        };
        self.0.push(Sea {
            age,
            wet: (0..COLS * ROWS).map(holds_sea).collect(),
        });
    }

    /// Where a region is to be built at the stop `age` for a nymph that was in the sea at `p`:
    /// round `p` itself if the sea is near enough, else where the nearest is. `None` for a stop
    /// the table lacks.
    pub fn near(&self, p: RenderDir, age: YearsBp) -> Option<RenderDir> {
        let sea = self.0.iter().find(|s| (s.age.0 - age.0).abs() < 0.5)?;
        let p = p.0.normalize();
        let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(p)));
        let row = ((lat + 90.0) as usize).min(ROWS - 1);
        let col = ((lon + 180.0) as usize).min(COLS - 1);
        if sea.wet[row * COLS + col] {
            return Some(RenderDir(p));
        }
        let nearest = (0..COLS * ROWS)
            .filter(|&k| sea.wet[k])
            .map(|k| place(k, (0.5, 0.5)))
            .max_by(|a, b| a.0.dot(p).total_cmp(&b.0.dot(p)))?;
        let km = nearest.0.angle_between(p) * EARTH_RADIUS_KM;
        Some(if km <= IN_REGION_KM {
            RenderDir(p)
        } else {
            nearest
        })
    }

    /// The table as a file: the magic, the count of stops, and for each its age (years before the
    /// present, `u32`) and the lengths of its runs of squares without and with sea in turn, in
    /// LEB128 numbers.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.push(self.0.len() as u8);
        for sea in &self.0 {
            out.extend((sea.age.0.round() as u32).to_le_bytes());
            let (mut wet, mut run) = (false, 0);
            for &w in &sea.wet {
                if w != wet {
                    put(&mut out, run);
                    (wet, run) = (w, 0);
                }
                run += 1;
            }
            put(&mut out, run);
        }
        out
    }

    pub fn parse(bytes: &[u8]) -> Result<SeaMap, ReadError> {
        SeaMap::read(bytes).map_err(|fault| ReadError::from(fault).within("open_sea.bin"))
    }

    fn read(bytes: &[u8]) -> Result<SeaMap, Fault> {
        let mut from =
            Bytes::after(MAGIC, bytes).ok_or_else(|| Fault::rule("not a table of the sea"))?;
        let count = from.take()?;
        let stop = |_| {
            let age = YearsBp(f64::from(from.word()?));
            let mut wet = Vec::with_capacity(COLS * ROWS);
            let mut value = false;
            while wet.len() < COLS * ROWS {
                let run = from.number()? as usize;
                if run > COLS * ROWS - wet.len() {
                    return Err(Fault::rule("a run off the map"));
                }
                wet.extend(std::iter::repeat_n(value, run));
                value = !value;
            }
            Ok(Sea { age, wet })
        };
        (0..count).map(stop).collect::<Result<_, _>>().map(SeaMap)
    }
}

/// The shipped table.
pub fn shipped_sea() -> &'static SeaMap {
    static TABLE: OnceLock<SeaMap> = OnceLock::new();
    TABLE.get_or_init(|| {
        SeaMap::parse(include_bytes!("../../../../data/hydrology/open_sea.bin"))
            .expect("the shipped table of the sea parses")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: YearsBp = YearsBp(0.0);

    fn at(lat: f64, lon: f64) -> RenderDir {
        geo_to_render(latlon_to_geo(lat, lon))
    }

    /// Sea west of 10° E, and none anywhere at 1 ka.
    fn map() -> SeaMap {
        let mut map = SeaMap::default();
        map.gather(NOW, |d| geo_to_latlon(render_to_geo(d)).1 < 10.0);
        map.gather(YearsBp(1_000.0), |_| false);
        map
    }

    #[test]
    fn the_nymph_stays_where_the_sea_is_near_and_else_goes_to_the_nearest() {
        let map = map();
        for p in [at(0.0, -30.0), at(0.4, 10.1)] {
            let to = map.near(p, NOW).unwrap();
            assert!(to.0.angle_between(p.0) < 1e-9, "{to:?}");
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(map.near(at(20.2, 40.0), NOW).unwrap()));
        assert!(
            (9.0..10.0).contains(&lon) && (15.0..25.0).contains(&lat),
            "{lat} {lon}"
        );
        assert_eq!(map.near(at(0.0, 0.0), YearsBp(1_000.0)), None);
        assert_eq!(map.near(at(0.0, 0.0), YearsBp(5.0e6)), None);
    }

    #[test]
    fn the_poles_and_the_date_line_have_squares() {
        let map = map();
        for p in [
            at(90.0, 0.0),
            at(-90.0, 0.0),
            at(3.0, 180.0),
            at(3.0, -180.0),
        ] {
            assert!(map.near(p, NOW).is_some());
        }
    }

    #[test]
    fn the_table_survives_its_file() {
        let bytes = map().to_bytes();
        assert_eq!(SeaMap::parse(&bytes).unwrap(), map());
        assert!(SeaMap::parse(&bytes[..bytes.len() - 1]).is_err());
        assert!(SeaMap::parse(b"TFSEA000").is_err());
    }
}
