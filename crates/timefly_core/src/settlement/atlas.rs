//! Urban extents from the Atlas of Urban Expansion. Only the 1929 stop uses these
//! observations. A period describes when the ground was built up, not the age of a house.

use super::city::BlockSurvey;
use super::city::ModernCity;
use crate::deep_time::YearCe;
use std::sync::LazyLock;

pub(super) struct Survey {
    pub city: ModernCity,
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
            blocks: raw.blocks,
        }
    }
}

pub(super) fn surveys(year: YearCe) -> &'static [Survey] {
    static SURVEYS: LazyLock<Vec<Survey>> = LazyLock::new(|| {
        serde_json::from_str::<Vec<Raw>>(include_str!(
            "../../../../data/culture/cities/atlas_1929.json"
        ))
        .expect("the shipped Atlas maps")
        .into_iter()
        .map(Survey::from)
        .collect()
    });
    if (1929.0..1930.0).contains(&year) {
        &SURVEYS
    } else {
        &[]
    }
}
