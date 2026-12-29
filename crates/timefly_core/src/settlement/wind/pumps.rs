//! The pumps that the wind drove out in the country (Tony, 2026-12-29: "Let's add the water
//! pumping ones too."): `data/industry/wind_pumps.json`.
use super::{Engine, Mill, Standing};
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::ranges::Area;
use crate::region::frame::FrameBasis;
use crate::settlement::sites::seed_unit_at;
use bevy_math::DVec2;
use serde::Deserialize;
use std::sync::LazyLock;

const STREAM_PLACE: u32 = 0x4d21;
const STREAM_KIND: u32 = 0x4d22;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(rename = "about")]
    _about: String,
    rows: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    region: String,
    /// One stands about this often (m) each way...
    every_m: f64,
    /// ...on ground no higher than this (m).
    #[serde(default)]
    below_m: Option<f32>,
    kinds: Vec<Mill>,
    areas: Vec<Area>,
}

impl Row {
    fn check(&self, table: &str) {
        let place = &self.region;
        assert!(
            (80. ..=20_000.).contains(&self.every_m) && !self.kinds.is_empty(),
            "{table}, {place}: a distance from 80 m to 20 km, and a kind"
        );
        for area in &self.areas {
            area.check()
                .unwrap_or_else(|e| panic!("{table}, {place}: {e}"));
        }
    }

    fn holds(&self, age: YearsBp, lat: f64, lon: f64) -> bool {
        self.areas.iter().any(|a| a.contains(age, lat, lon))
    }
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    const NAME: &str = "data/industry/wind_pumps.json";
    let table: Table =
        serde_json::from_str(include_str!("../../../../../data/industry/wind_pumps.json"))
            .unwrap_or_else(|e| panic!("{NAME}: {e}"));
    for row in &table.rows {
        row.check(NAME);
    }
    table
});

/// A place for a pump, if its ground will do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub pump: Standing,
    /// The highest ground (m) that it stands on.
    pub below_m: f32,
    /// How far (m) it is from the next one, about.
    pub apart_m: f64,
}

/// The places for pumps at `age` in the square from `lo` to `hi` (region-local m, in the region
/// of `basis`): one in each cell of a grid over the globe, so that every region has the same.
pub fn sites_in(basis: &FrameBasis, age: YearsBp, lo: DVec2, hi: DVec2) -> Vec<Site> {
    let middle = (lo + hi) / 2.;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(middle.x, middle.y)));
    let up = (hi - lo).length() / 2. / super::DEGREE_M;
    let mut out = Vec::new();
    for (k, row) in TABLE.rows.iter().enumerate() {
        let high = row.every_m / super::DEGREE_M;
        let [south, north] = [lat - up, lat + up].map(|v| (v / high).floor() as i32);
        for j in south..=north {
            let shrink = (f64::from(j) * high).to_radians().cos().max(0.05);
            let (wide, across) = (high / shrink, up / shrink);
            let [west, east] = [lon - across, lon + across].map(|v| (v / wide).floor() as i32);
            for i in west..=east {
                let seed = crate::region::noise::hash3([i, j, k as i32], 0x0070_756d);
                let within = |n: u64| 0.12 + 0.76 * seed_unit_at(seed, STREAM_PLACE, n);
                let lat = (f64::from(j) + within(0)) * high;
                let lon = (f64::from(i) + within(1)) * wide;
                let first = TABLE.rows.iter().position(|r| r.holds(age, lat, lon));
                if first != Some(k) {
                    continue;
                }
                let dir = geo_to_render(latlon_to_geo(lat, lon));
                let Some(at) = basis.dir_to_local(dir).map(DVec2::from) else {
                    continue;
                };
                if at.cmpge(lo).all() && at.cmplt(hi).all() {
                    out.push(row.site(at, seed));
                }
            }
        }
    }
    out
}

impl Row {
    fn site(&self, at: DVec2, seed: u32) -> Site {
        let roll = seed_unit_at(seed, STREAM_KIND, 0) * self.kinds.len() as f64;
        let kind = self.kinds[(roll as usize).min(self.kinds.len() - 1)];
        Site {
            pump: Standing {
                at,
                engine: Engine::Mill(kind),
                hub_m: 0.,
                rotor_m: 0.,
                seed,
            },
            below_m: self.below_m.unwrap_or(f32::MAX),
            apart_m: self.every_m,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;

    fn about(lat: f64, lon: f64, year: i32, reach: f64) -> Vec<Site> {
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let basis = RegionFrame { center: centre }.basis();
        let [lo, hi] = [-reach, reach].map(DVec2::splat);
        sites_in(&basis, YearsBp::of_year(year), lo, hi)
    }

    #[test]
    fn ranch_pumps_stand_a_few_kilometres_apart() {
        // The Nebraska Sandhills.
        let count = |year| about(42.2, -101., year, 10_000.).len();
        assert_eq!(count(1820), 0);
        // 20 km each way, at one to 2.2 km and to 3.4 km.
        assert!((70..95).contains(&count(1950)), "{}", count(1950));
        assert!((28..42).contains(&count(2026)), "{}", count(2026));
        assert!(
            about(42.2, -101., 1950, 10_000.)
                .iter()
                .all(|s| s.pump.engine == Engine::Mill(Mill::FarmPump) && s.below_m == f32::MAX)
        );
    }

    #[test]
    fn mills_drain_the_polders_only_in_their_time() {
        let count = |year| about(52.6, 4.8, year, 5_000.).len();
        assert_eq!([count(1200), count(1950), count(2026)], [0; 3]);
        assert!(count(1776) > 60);
        let low = about(52.6, 4.8, 1776, 5_000.);
        assert!(low.iter().all(|s| s.below_m == 1.5));
    }

    #[test]
    fn regions_that_overlap_have_the_same_ones() {
        let near = |lat: f64, lon: f64| -> Vec<u32> {
            let mut seeds: Vec<_> = about(lat, lon, 1950, 9_000.)
                .iter()
                .filter(|s| {
                    let centre = geo_to_render(latlon_to_geo(lat, lon));
                    let basis = RegionFrame { center: centre }.basis();
                    let dir = geo_to_render(latlon_to_geo(-35.5, -61.));
                    let middle = basis.dir_to_local(dir).map(DVec2::from).unwrap();
                    s.pump.at.distance(middle) < 5_000.
                })
                .map(|s| s.pump.seed)
                .collect();
            seeds.sort_unstable();
            seeds
        };
        let here = near(-35.5, -61.);
        assert!(here.len() > 5);
        assert_eq!(here, near(-35.52, -61.02));
    }
}
