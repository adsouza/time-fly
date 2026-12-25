//! Urban extents read from maps of their time: the Atlas of Urban Expansion's, which only the
//! 1929 stop uses, and those traced by hand from a dated plan (`traced_extents.json`). A period
//! describes when the ground was built up, not the age of a house.

use super::city::BlockSurvey;
use super::city::ModernCity;
use super::city::cell_centre;
use crate::culture::regions::SphericalPolygon;
use crate::deep_time::YearCe;
use crate::geo::{geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::frame::RegionFrame;
use std::sync::LazyLock;

pub(super) struct Survey {
    pub city: ModernCity,
    /// The calendar years it shows the city in.
    years: std::ops::Range<YearCe>,
    pub blocks: [Option<BlockSurvey>; 2],
}

impl Survey {
    pub(super) fn matches(&self, city: &super::recorded::RecordedCity) -> bool {
        self.city.name == city.name && self.city.at == [city.lat_deg, city.lon_deg]
    }
}

// The older cohort is the core. A mixed district takes its majority cohort.
const OLD: u8 = 216;
const NEW: u8 = 104;
pub(super) const MIDPOINT: u8 = 160;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    name: String,
    at: [f64; 2],
    years: [u16; 2],
    cell_m: u16,
    half: u32,
    blocks: [Option<BlockSurvey>; 2],
    runs: Vec<[u32; 4]>,
}

impl From<Raw> for Survey {
    fn from(raw: Raw) -> Self {
        let [first, last] = raw.years;
        assert!(first < last && (1925..=1929).contains(&last));
        let side = 2 * raw.half;
        let mut cells = vec![0; (side * side) as usize];
        for [row, start, end, cohort] in raw.runs {
            assert!(row < side && start < end && end <= side);
            let base = row * side;
            let run = &mut cells[(base + start) as usize..(base + end) as usize];
            assert!(run.iter().all(|&v| v == 0));
            run.fill(match cohort {
                1 => NEW,
                2 => OLD,
                _ => panic!("unknown Atlas cohort"),
            });
        }
        Self {
            city: ModernCity {
                name: raw.name,
                at: raw.at,
                cell_m: f64::from(raw.cell_m),
                half: raw.half,
                cells,
            },
            years: YearCe(1929.0)..YearCe(1930.0),
            blocks: raw.blocks,
        }
    }
}

/// A city's extent traced from a plan, as `[lat, lon]` rings: its core and the suburbs beyond.
#[derive(serde::Deserialize)]
struct Traced {
    city: String,
    at: [f64; 2],
    years: [u16; 2],
    core: Vec<(f64, f64)>,
    suburbs: Vec<Vec<(f64, f64)>>,
}

/// The side (m) of a traced extent's cells, the Atlas maps' own.
const TRACED_CELL_M: f64 = 100.0;

impl From<Traced> for Survey {
    fn from(raw: Traced) -> Self {
        let [lat, lon] = raw.at;
        let frame = RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis();
        let reach_m = std::iter::once(&raw.core)
            .chain(&raw.suburbs)
            .flatten()
            .map(|&(lat, lon)| {
                let (x, z) = frame
                    .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                    .expect("a traced ring near its city");
                x.abs().max(z.abs())
            })
            .fold(0.0, f64::max);
        let half = (reach_m / TRACED_CELL_M).ceil() as u32 + 1;
        let polygon = |ring: &Vec<_>| SphericalPolygon::new(ring).expect("a traced ring");
        let core = polygon(&raw.core);
        let suburbs: Vec<_> = raw.suburbs.iter().map(polygon).collect();
        let side = half * 2;
        let cells = (0..side * side)
            .map(|k| {
                let (x, z) = cell_centre(TRACED_CELL_M, half, k % side, k / side);
                let here = render_to_geo(frame.local_to_dir(x, z));
                if core.contains(here) {
                    OLD
                } else if suburbs.iter().any(|s| s.contains(here)) {
                    NEW
                } else {
                    0
                }
            })
            .collect();
        Self {
            city: ModernCity {
                name: raw.city,
                at: raw.at,
                cell_m: TRACED_CELL_M,
                half,
                cells,
            },
            years: YearCe(f64::from(raw.years[0]))..YearCe(f64::from(raw.years[1])),
            blocks: [None; 2],
        }
    }
}

/// The surveys that show their city in calendar `year`.
pub(super) fn surveys(year: YearCe) -> Vec<&'static Survey> {
    static SURVEYS: LazyLock<Vec<Survey>> = LazyLock::new(|| {
        let atlas = serde_json::from_str::<Vec<Raw>>(include_str!(
            "../../../../data/culture/cities/atlas_1929.json"
        ))
        .expect("the shipped Atlas maps");
        let traced = serde_json::from_str::<Vec<Traced>>(include_str!(
            "../../../../data/culture/cities/traced_extents.json"
        ))
        .expect("the traced city extents");
        atlas
            .into_iter()
            .map(Survey::from)
            .chain(traced.into_iter().map(Survey::from))
            .collect()
    });
    SURVEYS.iter().filter(|s| s.years.contains(&year)).collect()
}
